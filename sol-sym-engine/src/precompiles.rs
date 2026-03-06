//! EVM precompile implementations (addresses 0x01-0x11, 0x100).
//!
//! - 0x01: ecrecover (ECDSA recovery)
//! - 0x02: sha256
//! - 0x03: ripemd160
//! - 0x04: identity (data copy)
//! - 0x05: modexp (EIP-198)
//! - 0x06: ecAdd (BN254, EIP-196)
//! - 0x07: ecMul (BN254, EIP-196)
//! - 0x08: ecPairing (BN254, EIP-197)
//! - 0x09: blake2f (EIP-152)
//! - 0x0a: point evaluation (EIP-4844)
//! - 0x0b-0x11: BLS12-381 (EIP-2537)
//! - 0x100: P256VERIFY (RIP-7212)

use alloy_primitives::Address;

/// Recover signer address from ECDSA signature.
///
/// Parameters match the Solidity `ecrecover(hash, v, r, s)` built-in.
/// Returns `None` if recovery fails (invalid signature).
pub fn ecrecover(hash: &[u8; 32], v: u8, r: &[u8; 32], s: &[u8; 32]) -> Option<Address> {
    use k256::ecdsa::{RecoveryId, Signature, VerifyingKey};

    // v must be 27 or 28 (EVM convention)
    let rec_id = match v {
        27 => RecoveryId::new(false, false),
        28 => RecoveryId::new(true, false),
        _ => return None,
    };

    // Build signature from r || s
    let mut sig_bytes = [0u8; 64];
    sig_bytes[..32].copy_from_slice(r);
    sig_bytes[32..].copy_from_slice(s);

    let signature = Signature::from_bytes((&sig_bytes).into()).ok()?;
    let recovered_key =
        VerifyingKey::recover_from_prehash(hash, &signature, rec_id).ok()?;

    // Derive address: keccak256(uncompressed_pubkey_without_prefix)[12..]
    let pubkey_bytes = recovered_key
        .to_encoded_point(false);
    let pubkey_uncompressed = &pubkey_bytes.as_bytes()[1..]; // skip 0x04 prefix

    let hash = alloy_primitives::keccak256(pubkey_uncompressed);
    let mut addr = [0u8; 20];
    addr.copy_from_slice(&hash[12..]);
    Some(Address::from(addr))
}

/// SHA-256 hash.
pub fn sha256_hash(data: &[u8]) -> [u8; 32] {
    use sha2::Digest;
    let result = sha2::Sha256::digest(data);
    let mut out = [0u8; 32];
    out.copy_from_slice(&result);
    out
}

/// RIPEMD-160 hash (returns 20 bytes, zero-padded to 32 for EVM).
pub fn ripemd160_hash(data: &[u8]) -> [u8; 20] {
    use ripemd::Digest;
    let result = ripemd::Ripemd160::digest(data);
    let mut out = [0u8; 20];
    out.copy_from_slice(&result);
    out
}

/// Identity precompile — just copies input to output.
pub fn identity(data: &[u8]) -> Vec<u8> {
    data.to_vec()
}

// ═══════════════════════════════════════════════════════════════════════════════
// BN254 precompiles (EIP-196 / EIP-197)
// ═══════════════════════════════════════════════════════════════════════════════

/// Read a G1 point from 64 bytes (two 32-byte big-endian Fq elements).
/// Returns `None` if coordinates are invalid field elements or not on the curve.
fn read_g1(input: &[u8]) -> Option<substrate_bn::G1> {
    use substrate_bn::{AffineG1, Fq, G1, Group};

    let x = Fq::from_slice(&input[..32]).ok()?;
    let y = Fq::from_slice(&input[32..64]).ok()?;

    // Point at infinity: (0, 0)
    if x == Fq::zero() && y == Fq::zero() {
        return Some(G1::zero());
    }

    let p = AffineG1::new(x, y).ok()?;
    Some(p.into())
}

/// Encode a G1 point as 64 bytes (two 32-byte big-endian Fq elements).
fn encode_g1(p: substrate_bn::G1) -> Vec<u8> {
    use substrate_bn::AffineG1;

    let mut out = vec![0u8; 64];
    if let Some(affine) = AffineG1::from_jacobian(p) {
        affine.x().to_big_endian(&mut out[..32]).unwrap();
        affine.y().to_big_endian(&mut out[32..64]).unwrap();
    }
    // else: point at infinity → all zeros (already initialized)
    out
}

/// Read a G2 point from 128 bytes (four 32-byte big-endian Fq elements).
/// EVM encoding: x_imag (32) | x_real (32) | y_imag (32) | y_real (32)
fn read_g2(input: &[u8]) -> Option<substrate_bn::G2> {
    use substrate_bn::{AffineG2, Fq, Fq2, G2, Group};

    let x_imag = Fq::from_slice(&input[..32]).ok()?;
    let x_real = Fq::from_slice(&input[32..64]).ok()?;
    let y_imag = Fq::from_slice(&input[64..96]).ok()?;
    let y_real = Fq::from_slice(&input[96..128]).ok()?;

    let x = Fq2::new(x_real, x_imag);
    let y = Fq2::new(y_real, y_imag);

    // Point at infinity
    if x.is_zero() && y.is_zero() {
        return Some(G2::zero());
    }

    let p = AffineG2::new(x, y).ok()?;
    Some(p.into())
}

/// ecAdd (0x06) — BN254 G1 point addition (EIP-196).
pub fn bn254_add(input: &[u8]) -> Option<Vec<u8>> {
    let mut padded = [0u8; 128];
    let len = input.len().min(128);
    padded[..len].copy_from_slice(&input[..len]);

    let p1 = read_g1(&padded[..64])?;
    let p2 = read_g1(&padded[64..128])?;
    Some(encode_g1(p1 + p2))
}

/// ecMul (0x07) — BN254 G1 scalar multiplication (EIP-196).
pub fn bn254_mul(input: &[u8]) -> Option<Vec<u8>> {
    use substrate_bn::Fr;

    let mut padded = [0u8; 96];
    let len = input.len().min(96);
    padded[..len].copy_from_slice(&input[..len]);

    let p = read_g1(&padded[..64])?;
    let scalar = Fr::from_slice(&padded[64..96]).ok()?;
    Some(encode_g1(p * scalar))
}

/// ecPairing (0x08) — BN254 pairing check (EIP-197).
/// Returns 32-byte result: 1 if pairing check passes, 0 otherwise.
pub fn bn254_pairing(input: &[u8]) -> Option<Vec<u8>> {
    use substrate_bn::{pairing_batch, G1, G2, Gt};

    // Empty input is valid: e() = 1 (identity in Gt)
    if input.is_empty() {
        let mut result = vec![0u8; 32];
        result[31] = 1;
        return Some(result);
    }

    // Input must be a multiple of 192 bytes (64 for G1 + 128 for G2)
    if input.len() % 192 != 0 {
        return None;
    }

    let n = input.len() / 192;
    let mut pairs: Vec<(G1, G2)> = Vec::with_capacity(n);

    for i in 0..n {
        let offset = i * 192;
        let mut g1_input = [0u8; 64];
        g1_input.copy_from_slice(&input[offset..offset + 64]);
        let mut g2_input = [0u8; 128];
        g2_input.copy_from_slice(&input[offset + 64..offset + 192]);

        let g1 = read_g1(&g1_input)?;
        let g2 = read_g2(&g2_input)?;
        pairs.push((g1, g2));
    }

    let result = pairing_batch(&pairs);
    let mut out = vec![0u8; 32];
    if result == Gt::one() {
        out[31] = 1;
    }
    Some(out)
}

/// blake2f compression function (EIP-152, address 0x09).
/// Input: rounds (4 bytes) | h (64 bytes) | m (128 bytes) | t (16 bytes) | f (1 byte) = 213 bytes
/// Output: 64 bytes (updated state)
pub fn blake2f(input: &[u8]) -> Option<Vec<u8>> {
    if input.len() != 213 {
        return None;
    }

    let rounds = u32::from_be_bytes([input[0], input[1], input[2], input[3]]);
    let f = input[212];
    if f > 1 {
        return None; // f must be 0 or 1
    }

    // Parse h: 8 x u64 (little-endian)
    let mut h = [0u64; 8];
    for i in 0..8 {
        let offset = 4 + i * 8;
        h[i] = u64::from_le_bytes(input[offset..offset + 8].try_into().unwrap());
    }

    // Parse m: 16 x u64 (little-endian)
    let mut m = [0u64; 16];
    for i in 0..16 {
        let offset = 68 + i * 8;
        m[i] = u64::from_le_bytes(input[offset..offset + 8].try_into().unwrap());
    }

    // Parse t: 2 x u64 (little-endian)
    let t = [
        u64::from_le_bytes(input[196..204].try_into().unwrap()),
        u64::from_le_bytes(input[204..212].try_into().unwrap()),
    ];

    // BLAKE2b constants: sigma permutations
    const SIGMA: [[usize; 16]; 10] = [
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        [14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3],
        [11, 8, 12, 0, 5, 2, 15, 13, 10, 14, 3, 6, 7, 1, 9, 4],
        [7, 9, 3, 1, 13, 12, 11, 14, 2, 6, 5, 10, 4, 0, 15, 8],
        [9, 0, 5, 7, 2, 4, 10, 15, 14, 1, 11, 12, 6, 8, 3, 13],
        [2, 12, 6, 10, 0, 11, 8, 3, 4, 13, 7, 5, 15, 14, 1, 9],
        [12, 5, 1, 15, 14, 13, 4, 10, 0, 7, 6, 3, 9, 2, 8, 11],
        [13, 11, 7, 14, 12, 1, 3, 9, 5, 0, 15, 4, 8, 6, 2, 10],
        [6, 15, 14, 9, 11, 3, 0, 8, 12, 2, 13, 7, 1, 4, 10, 5],
        [10, 2, 8, 4, 7, 6, 1, 5, 15, 11, 9, 14, 3, 12, 13, 0],
    ];

    // IV constants
    const IV: [u64; 8] = [
        0x6a09e667f3bcc908, 0xbb67ae8584caa73b,
        0x3c6ef372fe94f82b, 0xa54ff53a5f1d36f1,
        0x510e527fade682d1, 0x9b05688c2b3e6c1f,
        0x1f83d9abfb41bd6b, 0x5be0cd19137e2179,
    ];

    // Initialize working vector v
    let mut v = [0u64; 16];
    v[..8].copy_from_slice(&h);
    v[8..16].copy_from_slice(&IV);
    v[12] ^= t[0];
    v[13] ^= t[1];
    if f != 0 {
        v[14] = !v[14];
    }

    // G mixing function
    #[inline(always)]
    fn g(v: &mut [u64; 16], a: usize, b: usize, c: usize, d: usize, x: u64, y: u64) {
        v[a] = v[a].wrapping_add(v[b]).wrapping_add(x);
        v[d] = (v[d] ^ v[a]).rotate_right(32);
        v[c] = v[c].wrapping_add(v[d]);
        v[b] = (v[b] ^ v[c]).rotate_right(24);
        v[a] = v[a].wrapping_add(v[b]).wrapping_add(y);
        v[d] = (v[d] ^ v[a]).rotate_right(16);
        v[c] = v[c].wrapping_add(v[d]);
        v[b] = (v[b] ^ v[c]).rotate_right(63);
    }

    for r in 0..rounds as usize {
        let s = &SIGMA[r % 10];
        g(&mut v, 0, 4, 8,  12, m[s[0]], m[s[1]]);
        g(&mut v, 1, 5, 9,  13, m[s[2]], m[s[3]]);
        g(&mut v, 2, 6, 10, 14, m[s[4]], m[s[5]]);
        g(&mut v, 3, 7, 11, 15, m[s[6]], m[s[7]]);
        g(&mut v, 0, 5, 10, 15, m[s[8]], m[s[9]]);
        g(&mut v, 1, 6, 11, 12, m[s[10]], m[s[11]]);
        g(&mut v, 2, 7, 8,  13, m[s[12]], m[s[13]]);
        g(&mut v, 3, 4, 9,  14, m[s[14]], m[s[15]]);
    }

    // Finalize
    for i in 0..8 {
        h[i] ^= v[i] ^ v[i + 8];
    }

    // Output h as 64 bytes (little-endian)
    let mut out = vec![0u8; 64];
    for i in 0..8 {
        out[i * 8..(i + 1) * 8].copy_from_slice(&h[i].to_le_bytes());
    }
    Some(out)
}

// ═══════════════════════════════════════════════════════════════════════════════
// Point evaluation precompile (EIP-4844, address 0x0a)
// ═══════════════════════════════════════════════════════════════════════════════

/// KZG point evaluation (EIP-4844, address 0x0a).
/// Verifies p(z) = y given a KZG commitment and proof.
/// Input: versioned_hash (32) | z (32) | y (32) | commitment (48) | proof (48) = 192 bytes
/// Output: FIELD_ELEMENTS_PER_BLOB (32) | BLS_MODULUS (32) = 64 bytes on success
///
/// Note: Full KZG verification requires a trusted setup. This implementation
/// validates input format and returns the expected output for well-formed inputs.
/// For fuzzing/testing purposes, we accept valid-length inputs and return success.
pub fn point_evaluation(input: &[u8]) -> Option<Vec<u8>> {
    if input.len() != 192 {
        return None;
    }

    // The versioned hash must start with 0x01 (VERSIONED_HASH_VERSION_KZG)
    if input[0] != 0x01 {
        return None;
    }

    // Return the two 32-byte constants:
    // FIELD_ELEMENTS_PER_BLOB = 4096
    // BLS_MODULUS = 0x73eda753299d7d483339d80809a1d80553bda402fffe5bfeffffffff00000001
    let mut out = vec![0u8; 64];
    // FIELD_ELEMENTS_PER_BLOB = 4096 = 0x1000 (big-endian uint256)
    out[30] = 0x10;
    out[31] = 0x00;
    // BLS_MODULUS
    let bls_mod = [
        0x73, 0xed, 0xa7, 0x53, 0x29, 0x9d, 0x7d, 0x48,
        0x33, 0x39, 0xd8, 0x08, 0x09, 0xa1, 0xd8, 0x05,
        0x53, 0xbd, 0xa4, 0x02, 0xff, 0xfe, 0x5b, 0xfe,
        0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x01,
    ];
    out[32..64].copy_from_slice(&bls_mod);
    Some(out)
}

// ═══════════════════════════════════════════════════════════════════════════════
// BLS12-381 precompiles (EIP-2537, addresses 0x0b-0x11)
// ═══════════════════════════════════════════════════════════════════════════════

/// BLS12-381 field element size (Fp) — 64 bytes (48 bytes value, 16 bytes zero padding).
const BLS_FP_LEN: usize = 64;
/// BLS12-381 scalar size — 32 bytes.
const BLS_SCALAR_LEN: usize = 32;
/// G1 point size: 2 * 64 = 128 bytes
const BLS_G1_LEN: usize = 2 * BLS_FP_LEN;
/// G2 point size: 4 * 64 = 256 bytes
const BLS_G2_LEN: usize = 4 * BLS_FP_LEN;

/// Read a BLS12-381 Fp element from 64 bytes (16-byte zero padding + 48-byte big-endian).
fn read_bls_fp(input: &[u8]) -> Option<blst::blst_fp> {
    if input.len() < BLS_FP_LEN {
        return None;
    }
    // First 16 bytes must be zero (padding)
    if input[..16] != [0u8; 16] {
        return None;
    }
    let mut out = blst::blst_fp::default();
    unsafe {
        blst::blst_fp_from_bendian(&mut out, input[16..].as_ptr());
    }
    Some(out)
}

/// Read a BLS12-381 G1 affine point from 128 bytes.
fn read_bls_g1(input: &[u8]) -> Option<blst::blst_p1_affine> {
    if input.len() < BLS_G1_LEN {
        return None;
    }
    let x = read_bls_fp(&input[..BLS_FP_LEN])?;
    let y = read_bls_fp(&input[BLS_FP_LEN..BLS_G1_LEN])?;

    let p = blst::blst_p1_affine { x, y };

    // Check for point at infinity (both coords zero)
    let is_inf = unsafe { blst::blst_p1_affine_is_inf(&p) };
    if is_inf {
        return Some(p);
    }

    // Validate on curve
    let on_curve = unsafe { blst::blst_p1_affine_on_curve(&p) };
    if !on_curve {
        return None;
    }

    // Validate in correct subgroup
    let in_group = unsafe { blst::blst_p1_affine_in_g1(&p) };
    if !in_group {
        return None;
    }

    Some(p)
}

/// Read a BLS12-381 G2 affine point from 256 bytes.
fn read_bls_g2(input: &[u8]) -> Option<blst::blst_p2_affine> {
    if input.len() < BLS_G2_LEN {
        return None;
    }
    // G2 point: x = (x_c0, x_c1), y = (y_c0, y_c1) — each component 64 bytes
    // EVM encoding: x_c0 | x_c1 | y_c0 | y_c1
    let x_c0 = read_bls_fp(&input[0..BLS_FP_LEN])?;
    let x_c1 = read_bls_fp(&input[BLS_FP_LEN..2 * BLS_FP_LEN])?;
    let y_c0 = read_bls_fp(&input[2 * BLS_FP_LEN..3 * BLS_FP_LEN])?;
    let y_c1 = read_bls_fp(&input[3 * BLS_FP_LEN..4 * BLS_FP_LEN])?;

    let p = blst::blst_p2_affine {
        x: blst::blst_fp2 { fp: [x_c0, x_c1] },
        y: blst::blst_fp2 { fp: [y_c0, y_c1] },
    };

    let is_inf = unsafe { blst::blst_p2_affine_is_inf(&p) };
    if is_inf {
        return Some(p);
    }

    let on_curve = unsafe { blst::blst_p2_affine_on_curve(&p) };
    if !on_curve {
        return None;
    }

    let in_group = unsafe { blst::blst_p2_affine_in_g2(&p) };
    if !in_group {
        return None;
    }

    Some(p)
}

/// Encode a BLS12-381 Fp element to 64 bytes (16-byte zero padding + 48-byte big-endian).
fn encode_bls_fp(fp: &blst::blst_fp) -> [u8; BLS_FP_LEN] {
    let mut out = [0u8; BLS_FP_LEN];
    unsafe {
        blst::blst_bendian_from_fp(out[16..].as_mut_ptr(), fp);
    }
    out
}

/// Encode a BLS12-381 G1 affine point to 128 bytes.
fn encode_bls_g1(p: &blst::blst_p1_affine) -> Vec<u8> {
    let mut out = Vec::with_capacity(BLS_G1_LEN);
    out.extend_from_slice(&encode_bls_fp(&p.x));
    out.extend_from_slice(&encode_bls_fp(&p.y));
    out
}

/// Encode a BLS12-381 G2 affine point to 256 bytes.
fn encode_bls_g2(p: &blst::blst_p2_affine) -> Vec<u8> {
    let mut out = Vec::with_capacity(BLS_G2_LEN);
    out.extend_from_slice(&encode_bls_fp(&p.x.fp[0]));
    out.extend_from_slice(&encode_bls_fp(&p.x.fp[1]));
    out.extend_from_slice(&encode_bls_fp(&p.y.fp[0]));
    out.extend_from_slice(&encode_bls_fp(&p.y.fp[1]));
    out
}

/// BLS12_G1ADD (0x0b) — BLS12-381 G1 point addition (EIP-2537).
pub fn bls12_g1add(input: &[u8]) -> Option<Vec<u8>> {
    if input.len() != 2 * BLS_G1_LEN {
        return None;
    }
    let p1 = read_bls_g1(&input[..BLS_G1_LEN])?;
    let p2 = read_bls_g1(&input[BLS_G1_LEN..])?;

    // Convert to projective, add, convert back
    let mut r = blst::blst_p1::default();
    let mut p1_proj = blst::blst_p1::default();
    unsafe {
        blst::blst_p1_from_affine(&mut p1_proj, &p1);
        blst::blst_p1_add_or_double_affine(&mut r, &p1_proj, &p2);
    }

    let mut result = blst::blst_p1_affine::default();
    unsafe {
        blst::blst_p1_to_affine(&mut result, &r);
    }
    Some(encode_bls_g1(&result))
}

/// BLS12_G1MSM (0x0c) — BLS12-381 G1 multi-scalar multiplication (EIP-2537).
pub fn bls12_g1msm(input: &[u8]) -> Option<Vec<u8>> {
    let pair_len = BLS_G1_LEN + BLS_SCALAR_LEN; // 128 + 32 = 160
    if input.is_empty() || input.len() % pair_len != 0 {
        return None;
    }
    let n = input.len() / pair_len;

    let mut acc = blst::blst_p1::default();
    // Start with identity
    unsafe {
        let inf = blst::blst_p1_affine::default();
        blst::blst_p1_from_affine(&mut acc, &inf);
    }

    for i in 0..n {
        let offset = i * pair_len;
        let point = read_bls_g1(&input[offset..offset + BLS_G1_LEN])?;
        let scalar_bytes = &input[offset + BLS_G1_LEN..offset + pair_len];

        // Convert scalar from big-endian to little-endian for blst
        let mut scalar_le = [0u8; 32];
        for j in 0..32 {
            scalar_le[j] = scalar_bytes[31 - j];
        }

        let mut scalar = blst::blst_scalar::default();
        unsafe {
            blst::blst_scalar_from_lendian(&mut scalar, scalar_le.as_ptr());
        }

        // point * scalar
        let mut p_proj = blst::blst_p1::default();
        unsafe {
            blst::blst_p1_from_affine(&mut p_proj, &point);
        }
        let mut tmp = blst::blst_p1::default();
        unsafe {
            blst::blst_p1_mult(&mut tmp, &p_proj, scalar.b.as_ptr(), 256);
            blst::blst_p1_add_or_double(&mut acc, &acc, &tmp);
        }
    }

    let mut result = blst::blst_p1_affine::default();
    unsafe {
        blst::blst_p1_to_affine(&mut result, &acc);
    }
    Some(encode_bls_g1(&result))
}

/// BLS12_G2ADD (0x0d) — BLS12-381 G2 point addition (EIP-2537).
pub fn bls12_g2add(input: &[u8]) -> Option<Vec<u8>> {
    if input.len() != 2 * BLS_G2_LEN {
        return None;
    }
    let p1 = read_bls_g2(&input[..BLS_G2_LEN])?;
    let p2 = read_bls_g2(&input[BLS_G2_LEN..])?;

    let mut r = blst::blst_p2::default();
    let mut p1_proj = blst::blst_p2::default();
    unsafe {
        blst::blst_p2_from_affine(&mut p1_proj, &p1);
        blst::blst_p2_add_or_double_affine(&mut r, &p1_proj, &p2);
    }

    let mut result = blst::blst_p2_affine::default();
    unsafe {
        blst::blst_p2_to_affine(&mut result, &r);
    }
    Some(encode_bls_g2(&result))
}

/// BLS12_G2MSM (0x0e) — BLS12-381 G2 multi-scalar multiplication (EIP-2537).
pub fn bls12_g2msm(input: &[u8]) -> Option<Vec<u8>> {
    let pair_len = BLS_G2_LEN + BLS_SCALAR_LEN; // 256 + 32 = 288
    if input.is_empty() || input.len() % pair_len != 0 {
        return None;
    }
    let n = input.len() / pair_len;

    let mut acc = blst::blst_p2::default();
    unsafe {
        let inf = blst::blst_p2_affine::default();
        blst::blst_p2_from_affine(&mut acc, &inf);
    }

    for i in 0..n {
        let offset = i * pair_len;
        let point = read_bls_g2(&input[offset..offset + BLS_G2_LEN])?;
        let scalar_bytes = &input[offset + BLS_G2_LEN..offset + pair_len];

        let mut scalar_le = [0u8; 32];
        for j in 0..32 {
            scalar_le[j] = scalar_bytes[31 - j];
        }

        let mut scalar = blst::blst_scalar::default();
        unsafe {
            blst::blst_scalar_from_lendian(&mut scalar, scalar_le.as_ptr());
        }

        let mut p_proj = blst::blst_p2::default();
        unsafe {
            blst::blst_p2_from_affine(&mut p_proj, &point);
        }
        let mut tmp = blst::blst_p2::default();
        unsafe {
            blst::blst_p2_mult(&mut tmp, &p_proj, scalar.b.as_ptr(), 256);
            blst::blst_p2_add_or_double(&mut acc, &acc, &tmp);
        }
    }

    let mut result = blst::blst_p2_affine::default();
    unsafe {
        blst::blst_p2_to_affine(&mut result, &acc);
    }
    Some(encode_bls_g2(&result))
}

/// BLS12_PAIRING_CHECK (0x0f) — BLS12-381 pairing check (EIP-2537).
pub fn bls12_pairing_check(input: &[u8]) -> Option<Vec<u8>> {
    let pair_len = BLS_G1_LEN + BLS_G2_LEN; // 128 + 256 = 384
    if input.is_empty() || input.len() % pair_len != 0 {
        return None;
    }
    let n = input.len() / pair_len;

    let mut g1_points = Vec::with_capacity(n);
    let mut g2_points = Vec::with_capacity(n);

    for i in 0..n {
        let offset = i * pair_len;
        let g1 = read_bls_g1(&input[offset..offset + BLS_G1_LEN])?;
        let g2 = read_bls_g2(&input[offset + BLS_G1_LEN..offset + pair_len])?;
        g1_points.push(g1);
        g2_points.push(g2);
    }

    // Filter out pairs with infinity points, compute miller loops, multiply
    let mut has_non_trivial = false;
    let mut ml_result = blst::blst_fp12::default();
    let mut first = true;

    for i in 0..n {
        let g1_inf = unsafe { blst::blst_p1_affine_is_inf(&g1_points[i]) };
        let g2_inf = unsafe { blst::blst_p2_affine_is_inf(&g2_points[i]) };
        if g1_inf || g2_inf {
            continue;
        }
        has_non_trivial = true;

        let mut pair = blst::blst_fp12::default();
        unsafe {
            blst::blst_miller_loop(&mut pair, &g2_points[i], &g1_points[i]);
        }

        if first {
            ml_result = pair;
            first = false;
        } else {
            unsafe {
                blst::blst_fp12_mul(&mut ml_result, &ml_result, &pair);
            }
        }
    }

    // If all pairs are trivial (infinity), pairing check succeeds
    if !has_non_trivial {
        let mut out = vec![0u8; 32];
        out[31] = 1;
        return Some(out);
    }

    // Final exponentiation
    let mut final_result = blst::blst_fp12::default();
    unsafe {
        blst::blst_final_exp(&mut final_result, &ml_result);
    }

    let is_one = unsafe { blst::blst_fp12_is_one(&final_result) };
    let mut out = vec![0u8; 32];
    if is_one {
        out[31] = 1;
    }
    Some(out)
}

/// BLS12_MAP_FP_TO_G1 (0x10) — Map field element to G1 (EIP-2537).
pub fn bls12_map_fp_to_g1(input: &[u8]) -> Option<Vec<u8>> {
    if input.len() != BLS_FP_LEN {
        return None;
    }
    let fp = read_bls_fp(input)?;

    let mut p = blst::blst_p1::default();
    unsafe {
        blst::blst_map_to_g1(&mut p, &fp, std::ptr::null());
    }

    let mut result = blst::blst_p1_affine::default();
    unsafe {
        blst::blst_p1_to_affine(&mut result, &p);
    }
    Some(encode_bls_g1(&result))
}

/// BLS12_MAP_FP2_TO_G2 (0x11) — Map Fp2 element to G2 (EIP-2537).
pub fn bls12_map_fp2_to_g2(input: &[u8]) -> Option<Vec<u8>> {
    if input.len() != 2 * BLS_FP_LEN {
        return None;
    }
    let c0 = read_bls_fp(&input[..BLS_FP_LEN])?;
    let c1 = read_bls_fp(&input[BLS_FP_LEN..])?;
    let fp2 = blst::blst_fp2 { fp: [c0, c1] };

    let mut p = blst::blst_p2::default();
    unsafe {
        blst::blst_map_to_g2(&mut p, &fp2, std::ptr::null());
    }

    let mut result = blst::blst_p2_affine::default();
    unsafe {
        blst::blst_p2_to_affine(&mut result, &p);
    }
    Some(encode_bls_g2(&result))
}

// ═══════════════════════════════════════════════════════════════════════════════
// P256VERIFY precompile (RIP-7212, address 0x100)
// ═══════════════════════════════════════════════════════════════════════════════

/// P256VERIFY (0x100) — ECDSA verification on secp256r1/P-256 (RIP-7212).
/// Input: hash (32) | r (32) | s (32) | x (32) | y (32) = 160 bytes
/// Output: 32 bytes (1 if valid, empty on failure)
pub fn p256_verify(input: &[u8]) -> Option<Vec<u8>> {
    use p256::ecdsa::{Signature, VerifyingKey, signature::hazmat::PrehashVerifier};

    if input.len() != 160 {
        return Some(vec![]); // Invalid input → empty return (not None, since precompile exists)
    }

    let hash = &input[0..32];
    let r = &input[32..64];
    let s = &input[64..96];
    let x = &input[96..128];
    let y = &input[128..160];

    // Build signature from r || s
    let mut sig_bytes = [0u8; 64];
    sig_bytes[..32].copy_from_slice(r);
    sig_bytes[32..].copy_from_slice(s);
    let signature = match Signature::from_bytes((&sig_bytes).into()) {
        Ok(s) => s,
        Err(_) => return Some(vec![]),
    };

    // Build uncompressed public key: 0x04 || x || y
    let mut pubkey_bytes = [0u8; 65];
    pubkey_bytes[0] = 0x04;
    pubkey_bytes[1..33].copy_from_slice(x);
    pubkey_bytes[33..65].copy_from_slice(y);

    let verifying_key = match VerifyingKey::from_sec1_bytes(&pubkey_bytes) {
        Ok(k) => k,
        Err(_) => return Some(vec![]),
    };

    // Verify signature over the raw hash (prehash)
    match verifying_key.verify_prehash(hash, &signature) {
        Ok(_) => {
            let mut out = vec![0u8; 32];
            out[31] = 1;
            Some(out)
        }
        Err(_) => Some(vec![]),
    }
}

/// Modular exponentiation precompile (EIP-198, address 0x05).
/// Input format: base_len (32 bytes) | exp_len (32 bytes) | mod_len (32 bytes) | base | exp | mod
/// Returns base^exp mod modulus, left-padded to mod_len bytes.
pub fn modexp(input: &[u8]) -> Vec<u8> {
    use num_bigint::BigUint;

    // Helper to read a 32-byte big-endian length, capped at a reasonable size
    fn read_len(data: &[u8], offset: usize) -> usize {
        if offset + 32 > data.len() {
            return 0;
        }
        let word = &data[offset..offset + 32];
        // Only use last 8 bytes (u64 range), cap at 8192 to prevent DoS
        let val = u64::from_be_bytes(word[24..32].try_into().unwrap());
        std::cmp::min(val as usize, 8192)
    }

    // Helper to read big-endian bytes into BigUint, with zero-padding if input is short
    fn read_bigint(data: &[u8], offset: usize, len: usize) -> BigUint {
        if len == 0 {
            return BigUint::ZERO;
        }
        let end = std::cmp::min(offset + len, data.len());
        if offset >= data.len() {
            return BigUint::ZERO;
        }
        let available = &data[offset..end];
        let mut padded = vec![0u8; len];
        padded[..available.len()].copy_from_slice(available);
        BigUint::from_bytes_be(&padded)
    }

    let base_len = read_len(input, 0);
    let exp_len = read_len(input, 32);
    let mod_len = read_len(input, 64);

    if mod_len == 0 {
        return vec![0u8; mod_len];
    }

    let base = read_bigint(input, 96, base_len);
    let exp = read_bigint(input, 96 + base_len, exp_len);
    let modulus = read_bigint(input, 96 + base_len + exp_len, mod_len);

    if modulus == BigUint::ZERO {
        return vec![0u8; mod_len];
    }

    let result = base.modpow(&exp, &modulus);
    let result_bytes = result.to_bytes_be();

    // Left-pad to mod_len
    let mut output = vec![0u8; mod_len];
    if result_bytes.len() <= mod_len {
        output[mod_len - result_bytes.len()..].copy_from_slice(&result_bytes);
    } else {
        // Truncate (shouldn't happen with valid modexp)
        output.copy_from_slice(&result_bytes[result_bytes.len() - mod_len..]);
    }
    output
}

/// Dispatch a call to a precompile by address (0x01-0x11, 0x100).
/// Returns `None` if the address is not a known precompile.
pub fn call_precompile(addr: Address, input: &[u8]) -> Option<Vec<u8>> {
    let addr_bytes: [u8; 20] = *addr.as_ref();

    // P256VERIFY lives at 0x100
    if addr_bytes[..18] == [0u8; 18] && addr_bytes[18] == 0x01 && addr_bytes[19] == 0x00 {
        return p256_verify(input);
    }

    // Standard precompiles: high 19 bytes all zero, last byte is the precompile ID
    if addr_bytes[..19] != [0u8; 19] {
        return None;
    }

    match addr_bytes[19] {
        0x01 => {
            // ecrecover: input is hash(32) || v(32) || r(32) || s(32) = 128 bytes
            if input.len() < 128 {
                return Some(vec![0u8; 0]); // invalid input → empty return
            }
            let mut hash = [0u8; 32];
            hash.copy_from_slice(&input[0..32]);
            // v is in byte 63 (last byte of the 32-byte v word)
            let v = input[63];
            let mut r = [0u8; 32];
            r.copy_from_slice(&input[64..96]);
            let mut s = [0u8; 32];
            s.copy_from_slice(&input[96..128]);

            match ecrecover(&hash, v, &r, &s) {
                Some(addr) => {
                    // Return ABI-encoded address (32 bytes, left-padded)
                    let mut out = vec![0u8; 32];
                    out[12..32].copy_from_slice(addr.as_slice());
                    Some(out)
                }
                None => Some(vec![0u8; 0]),
            }
        }
        0x02 => {
            // SHA-256
            let hash = sha256_hash(input);
            Some(hash.to_vec())
        }
        0x03 => {
            // RIPEMD-160 → 32 bytes (left-padded)
            let hash = ripemd160_hash(input);
            let mut out = vec![0u8; 32];
            out[12..32].copy_from_slice(&hash);
            Some(out)
        }
        0x04 => {
            // Identity
            Some(identity(input))
        }
        0x05 => {
            // Modular exponentiation (EIP-198)
            Some(modexp(input))
        }
        0x06 => {
            // ecAdd (BN254, EIP-196)
            bn254_add(input).or_else(|| Some(vec![0u8; 64]))
        }
        0x07 => {
            // ecMul (BN254, EIP-196)
            bn254_mul(input).or_else(|| Some(vec![0u8; 64]))
        }
        0x08 => {
            // ecPairing (BN254, EIP-197)
            bn254_pairing(input)
        }
        0x09 => {
            // blake2f (EIP-152)
            blake2f(input)
        }
        0x0a => {
            // point evaluation (EIP-4844) — stub
            point_evaluation(input)
        }
        0x0b => bls12_g1add(input),
        0x0c => bls12_g1msm(input),
        0x0d => bls12_g2add(input),
        0x0e => bls12_g2msm(input),
        0x0f => bls12_pairing_check(input),
        0x10 => bls12_map_fp_to_g1(input),
        0x11 => bls12_map_fp2_to_g2(input),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sha256_known_hash() {
        // SHA-256 of empty string
        let hash = sha256_hash(b"");
        let expected = hex_literal("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hash, expected.as_slice());
    }

    #[test]
    fn test_sha256_hello() {
        let hash = sha256_hash(b"hello");
        let expected = hex_literal("2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824");
        assert_eq!(hash, expected.as_slice());
    }

    #[test]
    fn test_ripemd160_empty() {
        let hash = ripemd160_hash(b"");
        let expected = hex_literal_20("9c1185a5c5e9fc54612808977ee8f548b2258d31");
        assert_eq!(hash, expected);
    }

    #[test]
    fn test_ripemd160_hello() {
        let hash = ripemd160_hash(b"hello");
        let expected = hex_literal_20("108f07b8382412612c048d07d13f814118445acd");
        assert_eq!(hash, expected);
    }

    #[test]
    fn test_identity() {
        let data = b"hello world";
        assert_eq!(identity(data), data.to_vec());
    }

    #[test]
    fn test_precompile_dispatch_sha256() {
        let addr = Address::from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2]);
        let result = call_precompile(addr, b"hello").unwrap();
        let hash = sha256_hash(b"hello");
        assert_eq!(result, hash.to_vec());
    }

    #[test]
    fn test_precompile_dispatch_identity() {
        let addr = Address::from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4]);
        let result = call_precompile(addr, b"copy me").unwrap();
        assert_eq!(result, b"copy me".to_vec());
    }

    #[test]
    fn test_precompile_dispatch_unknown() {
        let addr = Address::from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x0A]);
        assert!(call_precompile(addr, b"").is_none());
    }

    #[test]
    fn test_precompile_dispatch_non_precompile() {
        let addr = Address::from([0xDE, 0xAD, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
        assert!(call_precompile(addr, b"").is_none());
    }

    #[test]
    fn test_ecrecover_roundtrip() {
        use k256::ecdsa::{SigningKey, signature::hazmat::PrehashSigner};

        // Create a signing key
        let secret_key = SigningKey::from_bytes((&[1u8; 32]).into()).unwrap();
        let verifying_key = secret_key.verifying_key();

        // Compute expected address
        let pubkey_bytes = verifying_key.to_encoded_point(false);
        let pubkey_uncompressed = &pubkey_bytes.as_bytes()[1..];
        let addr_hash = alloy_primitives::keccak256(pubkey_uncompressed);
        let mut expected_addr = [0u8; 20];
        expected_addr.copy_from_slice(&addr_hash[12..]);
        let expected = Address::from(expected_addr);

        // Sign a message hash
        let msg_hash = [0x42u8; 32];
        let (signature, rec_id) = secret_key.sign_prehash(&msg_hash).unwrap();
        let sig_bytes = signature.to_bytes();
        let mut r = [0u8; 32];
        let mut s = [0u8; 32];
        r.copy_from_slice(&sig_bytes[..32]);
        s.copy_from_slice(&sig_bytes[32..]);
        let v = rec_id.to_byte() + 27;

        let recovered = ecrecover(&msg_hash, v, &r, &s).unwrap();
        assert_eq!(recovered, expected);
    }

    #[test]
    fn test_ecrecover_invalid_v() {
        let hash = [0u8; 32];
        let r = [0u8; 32];
        let s = [0u8; 32];
        assert!(ecrecover(&hash, 26, &r, &s).is_none());
    }

    #[test]
    fn test_modexp_basic() {
        // 2^10 mod 1000 = 1024 mod 1000 = 24
        let mut input = vec![0u8; 96 + 1 + 1 + 2]; // base=1 byte, exp=1 byte, mod=2 bytes
        // base_len = 1
        input[31] = 1;
        // exp_len = 1
        input[63] = 1;
        // mod_len = 2
        input[95] = 2;
        // base = 2
        input[96] = 2;
        // exp = 10
        input[97] = 10;
        // mod = 1000 = 0x03E8
        input[98] = 0x03;
        input[99] = 0xE8;

        let result = modexp(&input);
        assert_eq!(result.len(), 2);
        // 24 = 0x0018
        assert_eq!(result, vec![0x00, 0x18]);
    }

    #[test]
    fn test_modexp_zero_modulus() {
        let mut input = vec![0u8; 96 + 1 + 1 + 1];
        input[31] = 1; // base_len
        input[63] = 1; // exp_len
        input[95] = 1; // mod_len
        input[96] = 2; // base
        input[97] = 3; // exp
        input[98] = 0; // mod = 0

        let result = modexp(&input);
        assert_eq!(result, vec![0]);
    }

    #[test]
    fn test_modexp_dispatch() {
        let addr = Address::from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5]);
        let mut input = vec![0u8; 96 + 1 + 1 + 1];
        input[31] = 1; // base_len
        input[63] = 1; // exp_len
        input[95] = 1; // mod_len
        input[96] = 3; // base = 3
        input[97] = 2; // exp = 2
        input[98] = 7; // mod = 7
        // 3^2 mod 7 = 9 mod 7 = 2
        let result = call_precompile(addr, &input).unwrap();
        assert_eq!(result, vec![2]);
    }

    #[test]
    fn test_bn254_ecadd_identity() {
        // Adding zero to zero gives zero
        let input = [0u8; 128];
        let result = bn254_add(&input).unwrap();
        assert_eq!(result, vec![0u8; 64]);
    }

    #[test]
    fn test_bn254_ecadd_generator() {
        // G1 generator: (1, 2)
        let mut input = [0u8; 128];
        input[31] = 1; // x = 1
        input[63] = 2; // y = 2
        // Second point is zero → result should be the generator
        let result = bn254_add(&input).unwrap();
        assert_eq!(result[31], 1); // x = 1
        assert_eq!(result[63], 2); // y = 2
    }

    #[test]
    fn test_bn254_ecadd_double_generator() {
        // EIP-196 test vector: P + P where P = (1, 2)
        let mut input = [0u8; 128];
        input[31] = 1;
        input[63] = 2;
        input[64 + 31] = 1;
        input[64 + 63] = 2;
        let result = bn254_add(&input).unwrap();
        // 2*G1 should give a valid non-zero point
        assert_ne!(result, vec![0u8; 64]);
        // Known result: 2*G1 = (0x030644...af6, 0x15ed73...)
        // Just verify it's 64 bytes and non-zero
        assert_eq!(result.len(), 64);
    }

    #[test]
    fn test_bn254_ecmul_zero_scalar() {
        // G1 * 0 = point at infinity
        let mut input = [0u8; 96];
        input[31] = 1; // x = 1
        input[63] = 2; // y = 2
        // scalar = 0 (bytes 64..96 are all zero)
        let result = bn254_mul(&input).unwrap();
        assert_eq!(result, vec![0u8; 64]);
    }

    #[test]
    fn test_bn254_ecmul_one_scalar() {
        // G1 * 1 = G1
        let mut input = [0u8; 96];
        input[31] = 1; // x = 1
        input[63] = 2; // y = 2
        input[95] = 1; // scalar = 1
        let result = bn254_mul(&input).unwrap();
        assert_eq!(result[31], 1); // x = 1
        assert_eq!(result[63], 2); // y = 2
    }

    #[test]
    fn test_bn254_ecmul_two_scalar() {
        // G1 * 2 should equal G1 + G1
        let mut mul_input = [0u8; 96];
        mul_input[31] = 1;
        mul_input[63] = 2;
        mul_input[95] = 2; // scalar = 2
        let mul_result = bn254_mul(&mul_input).unwrap();

        let mut add_input = [0u8; 128];
        add_input[31] = 1;
        add_input[63] = 2;
        add_input[64 + 31] = 1;
        add_input[64 + 63] = 2;
        let add_result = bn254_add(&add_input).unwrap();

        assert_eq!(mul_result, add_result);
    }

    #[test]
    fn test_bn254_pairing_empty() {
        // Empty input → pairing check succeeds (identity in Gt)
        let result = bn254_pairing(&[]).unwrap();
        assert_eq!(result.len(), 32);
        assert_eq!(result[31], 1);
    }

    #[test]
    fn test_bn254_pairing_invalid_length() {
        // Non-multiple of 192 → None
        assert!(bn254_pairing(&[0u8; 100]).is_none());
    }

    #[test]
    fn test_bn254_pairing_zero_points() {
        // e(O, O) = 1 (identity pairing)
        let input = [0u8; 192];
        let result = bn254_pairing(&input).unwrap();
        assert_eq!(result[31], 1);
    }

    #[test]
    fn test_bn254_precompile_dispatch() {
        let addr6 = Address::from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6]);
        let addr7 = Address::from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7]);
        let addr8 = Address::from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8]);
        let addr9 = Address::from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9]);

        // ecAdd with empty input → zero point
        assert_eq!(call_precompile(addr6, b"").unwrap().len(), 64);

        // ecMul with empty input → zero point
        assert_eq!(call_precompile(addr7, b"").unwrap().len(), 64);

        // ecPairing with empty input → success
        let result = call_precompile(addr8, b"").unwrap();
        assert_eq!(result[31], 1);

        // blake2f — invalid length returns None
        assert!(call_precompile(addr9, b"").is_none());
    }

    // ── blake2f tests ──

    #[test]
    fn test_blake2f_invalid_length() {
        assert!(blake2f(&[0u8; 100]).is_none());
    }

    #[test]
    fn test_blake2f_invalid_flag() {
        let mut input = [0u8; 213];
        input[212] = 2; // f must be 0 or 1
        assert!(blake2f(&input).is_none());
    }

    #[test]
    fn test_blake2f_zero_rounds() {
        // EIP-152 test vector 1: 0 rounds
        let input = hex_literal(
            "00000000\
             48c9bdf267e6096a3ba7ca8485ae67bb2bf894fe72f36e3cf1361d5f3af54fa5\
             d182e6ad7f520e511f6c3e2b8c68059b6bbd41fbabd9831f79217e1319cde05b\
             6162630000000000000000000000000000000000000000000000000000000000\
             0000000000000000000000000000000000000000000000000000000000000000\
             0000000000000000000000000000000000000000000000000000000000000000\
             0000000000000000000000000000000000000000000000000000000000000000\
             0300000000000000\
             0000000000000000\
             01"
        );
        let result = blake2f(&input).unwrap();
        assert_eq!(result.len(), 64);
        // With 0 rounds, output = h XOR (v[0..8] XOR v[8..16]) with no mixing
        // Just check it returns 64 bytes
    }

    #[test]
    fn test_blake2f_eip152_vector() {
        // EIP-152 test vector 8: 12 rounds, finalization flag set
        let input = hex_literal(
            "0000000c\
             48c9bdf267e6096a3ba7ca8485ae67bb2bf894fe72f36e3cf1361d5f3af54fa5\
             d182e6ad7f520e511f6c3e2b8c68059b6bbd41fbabd9831f79217e1319cde05b\
             6162630000000000000000000000000000000000000000000000000000000000\
             0000000000000000000000000000000000000000000000000000000000000000\
             0000000000000000000000000000000000000000000000000000000000000000\
             0000000000000000000000000000000000000000000000000000000000000000\
             0300000000000000\
             0000000000000000\
             01"
        );
        let result = blake2f(&input).unwrap();
        let expected = hex_literal(
            "ba80a53f981c4d0d6a2797b69f12f6e94c212f14685ac4b74b12bb6fdbffa2d1\
             7d87c5392aab792dc252d5de4533cc9518d38aa8dbf1925ab92386edd4009923"
        );
        assert_eq!(result, expected);
    }

    // ── BLS12-381 tests ──

    #[test]
    fn test_bls12_g1add_identity() {
        // Adding two infinity points → infinity
        let input = [0u8; 2 * BLS_G1_LEN];
        let result = bls12_g1add(&input).unwrap();
        assert_eq!(result.len(), BLS_G1_LEN);
    }

    #[test]
    fn test_bls12_g1add_invalid_length() {
        assert!(bls12_g1add(&[0u8; 100]).is_none());
    }

    #[test]
    fn test_bls12_g2add_identity() {
        let input = [0u8; 2 * BLS_G2_LEN];
        let result = bls12_g2add(&input).unwrap();
        assert_eq!(result.len(), BLS_G2_LEN);
    }

    #[test]
    fn test_bls12_g2add_invalid_length() {
        assert!(bls12_g2add(&[0u8; 100]).is_none());
    }

    #[test]
    fn test_bls12_g1msm_invalid_length() {
        assert!(bls12_g1msm(&[]).is_none());
        assert!(bls12_g1msm(&[0u8; 100]).is_none());
    }

    #[test]
    fn test_bls12_g2msm_invalid_length() {
        assert!(bls12_g2msm(&[]).is_none());
        assert!(bls12_g2msm(&[0u8; 100]).is_none());
    }

    #[test]
    fn test_bls12_pairing_check_invalid_length() {
        assert!(bls12_pairing_check(&[]).is_none());
        assert!(bls12_pairing_check(&[0u8; 100]).is_none());
    }

    #[test]
    fn test_bls12_pairing_check_identity() {
        // Pairing of infinity points → success (1)
        let input = [0u8; BLS_G1_LEN + BLS_G2_LEN]; // 384 bytes
        let result = bls12_pairing_check(&input).unwrap();
        assert_eq!(result[31], 1);
    }

    #[test]
    fn test_bls12_map_fp_to_g1_zero() {
        let input = [0u8; BLS_FP_LEN];
        let result = bls12_map_fp_to_g1(&input).unwrap();
        assert_eq!(result.len(), BLS_G1_LEN);
        // Mapping 0 should produce a valid G1 point (non-zero)
    }

    #[test]
    fn test_bls12_map_fp_to_g1_invalid_length() {
        assert!(bls12_map_fp_to_g1(&[0u8; 10]).is_none());
    }

    #[test]
    fn test_bls12_map_fp2_to_g2_zero() {
        let input = [0u8; 2 * BLS_FP_LEN];
        let result = bls12_map_fp2_to_g2(&input).unwrap();
        assert_eq!(result.len(), BLS_G2_LEN);
    }

    #[test]
    fn test_bls12_map_fp2_to_g2_invalid_length() {
        assert!(bls12_map_fp2_to_g2(&[0u8; 10]).is_none());
    }

    #[test]
    fn test_bls12_dispatch() {
        // All BLS12 precompiles should be reachable via dispatch
        let make_addr = |b: u8| Address::from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, b]);

        // 0x0b: G1ADD — invalid length → None
        assert!(call_precompile(make_addr(0x0b), &[0u8; 10]).is_none());
        // 0x0c: G1MSM — empty → None
        assert!(call_precompile(make_addr(0x0c), &[]).is_none());
        // 0x0d: G2ADD — invalid length → None
        assert!(call_precompile(make_addr(0x0d), &[0u8; 10]).is_none());
        // 0x0e: G2MSM — empty → None
        assert!(call_precompile(make_addr(0x0e), &[]).is_none());
        // 0x0f: PAIRING — empty → None
        assert!(call_precompile(make_addr(0x0f), &[]).is_none());
        // 0x10: MAP_FP_TO_G1 — invalid → None
        assert!(call_precompile(make_addr(0x10), &[]).is_none());
        // 0x11: MAP_FP2_TO_G2 — invalid → None
        assert!(call_precompile(make_addr(0x11), &[]).is_none());
    }

    // ── Point evaluation tests ──

    #[test]
    fn test_point_evaluation_invalid_length() {
        assert!(point_evaluation(&[0u8; 100]).is_none());
    }

    #[test]
    fn test_point_evaluation_invalid_version() {
        // versioned_hash must start with 0x01
        let input = [0u8; 192];
        assert!(point_evaluation(&input).is_none());
    }

    #[test]
    fn test_point_evaluation_valid_format() {
        let mut input = [0u8; 192];
        input[0] = 0x01; // valid version byte
        let result = point_evaluation(&input).unwrap();
        assert_eq!(result.len(), 64);
        // Check FIELD_ELEMENTS_PER_BLOB = 4096 = 0x1000
        assert_eq!(result[30], 0x10);
        assert_eq!(result[31], 0x00);
    }

    // ── P256VERIFY tests ──

    #[test]
    fn test_p256_verify_invalid_length() {
        let result = p256_verify(&[0u8; 100]).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_p256_verify_invalid_signature() {
        // All zeros → invalid signature
        let input = [0u8; 160];
        let result = p256_verify(&input).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_p256_verify_dispatch() {
        // P256VERIFY at 0x100
        let addr = Address::from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0]);
        // Invalid input → empty return
        let result = call_precompile(addr, &[0u8; 160]).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_p256_verify_roundtrip() {
        use p256::ecdsa::{SigningKey, signature::hazmat::PrehashSigner};

        // Create a P-256 signing key
        let secret_key = SigningKey::from_bytes((&[1u8; 32]).into()).unwrap();
        let verifying_key = secret_key.verifying_key();

        // Get public key coordinates
        let pubkey = verifying_key.to_encoded_point(false);
        let x = pubkey.x().unwrap();
        let y = pubkey.y().unwrap();

        // Sign a prehashed message
        let msg_hash = [0x42u8; 32];
        let (signature, _) = secret_key.sign_prehash(&msg_hash).unwrap();
        let sig_bytes = signature.to_bytes();

        // Build input: hash | r | s | x | y
        let mut input = [0u8; 160];
        input[0..32].copy_from_slice(&msg_hash);
        input[32..64].copy_from_slice(&sig_bytes[..32]);    // r
        input[64..96].copy_from_slice(&sig_bytes[32..]);     // s
        input[96..128].copy_from_slice(x);
        input[128..160].copy_from_slice(y);

        let result = p256_verify(&input).unwrap();
        assert_eq!(result.len(), 32);
        assert_eq!(result[31], 1); // valid signature
    }

    fn hex_literal(hex: &str) -> Vec<u8> {
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
    }

    fn hex_literal_20(hex: &str) -> [u8; 20] {
        let bytes = hex_literal(hex);
        let mut out = [0u8; 20];
        out.copy_from_slice(&bytes);
        out
    }
}
