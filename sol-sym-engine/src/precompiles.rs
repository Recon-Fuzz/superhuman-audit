//! EVM precompile implementations (addresses 0x01-0x09).
//!
//! - 0x01: ecrecover (ECDSA recovery)
//! - 0x02: sha256
//! - 0x03: ripemd160
//! - 0x04: identity (data copy)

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

/// Dispatch a call to a precompile by address (0x01-0x09).
/// Returns `None` if the address is not a known precompile.
pub fn call_precompile(addr: Address, input: &[u8]) -> Option<Vec<u8>> {
    let addr_bytes: [u8; 20] = *addr.as_ref();

    // Check if this is a precompile address (0x01-0x09, high bytes all zero)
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
            // ecAdd (BN254): stub — returns identity point (point at infinity)
            Some(vec![0u8; 64])
        }
        0x07 => {
            // ecMul (BN254): stub — returns identity point
            Some(vec![0u8; 64])
        }
        0x08 => {
            // ecPairing (BN254): stub — returns success (1) for empty input, 0 otherwise
            let mut result = vec![0u8; 32];
            if input.is_empty() {
                result[31] = 1; // pairing check succeeds for empty input
            }
            Some(result)
        }
        0x09 => {
            // blake2f: not supported (requires specialized implementation)
            None
        }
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
    fn test_precompile_stubs() {
        // ecAdd stub
        let addr6 = Address::from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6]);
        assert_eq!(call_precompile(addr6, b"").unwrap().len(), 64);

        // ecMul stub
        let addr7 = Address::from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7]);
        assert_eq!(call_precompile(addr7, b"").unwrap().len(), 64);

        // ecPairing stub — empty input returns success
        let addr8 = Address::from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8]);
        let result = call_precompile(addr8, b"").unwrap();
        assert_eq!(result.len(), 32);
        assert_eq!(result[31], 1); // success

        // blake2f stub — not supported
        let addr9 = Address::from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9]);
        assert!(call_precompile(addr9, b"").is_none());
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
