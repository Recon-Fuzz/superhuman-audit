//! Foundry-compatible VM cheatcode handler.
//!
//! When solc compiles `vm.prank(addr)`, it becomes an external call to the
//! standard Hevm address `0x7109709ECfa91a80626fF3989D68f67F5b1DD12D`.
//! This handler decodes the selector and applies the cheatcode effect to `ExecCtx`.

use std::cell::RefCell;

use alloy_primitives::{keccak256, Address, U256};
use k256::ecdsa::{SigningKey, signature::hazmat::PrehashSigner};
use rustc_hash::FxHashMap;

use crate::calls::{CallHandler, CallKind, CallResult};
use crate::context::{ExecCtx, PrankInfo};
use crate::errors::{EngineResult, Revert};

// ── Key Registry ──────────────────────────────────────────────────────────

thread_local! {
    static KEY_REGISTRY: RefCell<FxHashMap<Address, U256>> = RefCell::new(FxHashMap::default());
}

/// Register a private key for an address (called automatically by `make_addr`).
pub fn register_key(addr: Address, pk: U256) {
    KEY_REGISTRY.with(|r| r.borrow_mut().insert(addr, pk));
}

/// Look up the private key for an address previously created via `make_addr`.
pub fn lookup_key(addr: Address) -> Option<U256> {
    KEY_REGISTRY.with(|r| r.borrow().get(&addr).copied())
}

// ── Signing API ───────────────────────────────────────────────────────────

/// Sign a 32-byte digest with a secp256k1 private key.
/// Returns `(v, r, s)` matching Foundry's `vm.sign(pk, digest)`.
pub fn sign(private_key: U256, digest: [u8; 32]) -> (u8, U256, U256) {
    let signing_key = SigningKey::from_bytes((&private_key.to_be_bytes::<32>()).into())
        .expect("invalid private key");
    let (sig, recid) = signing_key
        .sign_prehash(&digest)
        .expect("signing failed");
    let r = U256::from_be_slice(&sig.r().to_bytes());
    let s = U256::from_be_slice(&sig.s().to_bytes());
    let v = recid.to_byte() + 27;
    (v, r, s)
}

/// A named signer with a deterministic address and private key.
///
/// ```ignore
/// let alice = Signer::new("alice");
/// let (v, r, s) = alice.sign(digest);
/// ```
pub struct Signer {
    pub address: Address,
    pub private_key: U256,
}

impl Signer {
    /// Create a signer from a name (wraps `make_addr`).
    pub fn new(name: &str) -> Self {
        let (address, private_key) = make_addr(name);
        Self { address, private_key }
    }

    /// Sign a 32-byte digest. Returns `(v, r, s)`.
    pub fn sign(&self, digest: [u8; 32]) -> (u8, U256, U256) {
        sign(self.private_key, digest)
    }

    /// Sign EIP-712 typed data. Returns `(v, r, s)`.
    pub fn sign_typed_data(
        &self,
        domain_separator: [u8; 32],
        struct_hash: [u8; 32],
    ) -> (u8, U256, U256) {
        let mut buf = [0u8; 66];
        buf[0] = 0x19;
        buf[1] = 0x01;
        buf[2..34].copy_from_slice(&domain_separator);
        buf[34..66].copy_from_slice(&struct_hash);
        let digest = keccak256(&buf);
        sign(self.private_key, digest.0)
    }
}

/// Sign a digest using the key registered for `addr` (via `make_addr`).
/// Panics if the address has no registered key.
pub fn sign_with_addr(addr: Address, digest: [u8; 32]) -> (u8, U256, U256) {
    let pk = lookup_key(addr).unwrap_or_else(|| {
        panic!("No private key registered for address {addr}. Use make_addr() first.")
    });
    sign(pk, digest)
}

/// The standard Hevm cheatcode address used by Foundry/Chimera.
pub const HEVM_ADDRESS: Address = Address::new([
    0x71, 0x09, 0x70, 0x9E, 0xCf, 0xa9, 0x1a, 0x80, 0x62, 0x6f,
    0xF3, 0x98, 0x9D, 0x68, 0xf6, 0x7F, 0x5b, 0x1D, 0xD1, 0x2D,
]);

// Function selectors (keccak256 of signature, first 4 bytes).
// Computed via: keccak256("prank(address)")[:4] etc.
const PRANK_SEL: [u8; 4] = [0xca, 0x66, 0x9f, 0xa7];           // prank(address)
const START_PRANK_SEL: [u8; 4] = [0x06, 0x44, 0x7d, 0x56];     // startPrank(address)
const STOP_PRANK_SEL: [u8; 4] = [0x90, 0xc5, 0x01, 0x3b];      // stopPrank()
const WARP_SEL: [u8; 4] = [0xe5, 0xd6, 0xbf, 0x02];            // warp(uint256)
const ROLL_SEL: [u8; 4] = [0x1f, 0x7b, 0x4f, 0x30];            // roll(uint256)
const DEAL_SEL: [u8; 4] = [0xc8, 0x8a, 0x5e, 0x6d];            // deal(address,uint256)
const ASSUME_SEL: [u8; 4] = [0x4c, 0x63, 0xe5, 0x62];          // assume(bool)
const STORE_SEL: [u8; 4] = [0x70, 0xca, 0x10, 0xbb];           // store(address,bytes32,bytes32)
const LOAD_SEL: [u8; 4] = [0x66, 0x7f, 0x9d, 0x70];            // load(address,bytes32)
const FEE_SEL: [u8; 4] = [0x39, 0xb3, 0x7a, 0xb0];             // fee(uint256)
const CHAIN_ID_SEL: [u8; 4] = [0x40, 0x49, 0xdd, 0xd2];        // chainId(uint256)
const COINBASE_SEL: [u8; 4] = [0xff, 0x48, 0x3c, 0x54];        // coinbase(address)
const LABEL_SEL: [u8; 4] = [0xc6, 0x57, 0xc7, 0x18];           // label(address,string)
const MAKE_ADDR_SEL: [u8; 4] = [0x83, 0xd2, 0xbd, 0x50];      // makeAddr(string)
const ADDR_SEL: [u8; 4] = [0xff, 0xa1, 0x86, 0x49];            // addr(uint256)

/// Decode an ABI-encoded address from calldata (32-byte padded, left-padded with zeros).
fn decode_address(data: &[u8]) -> Result<Address, Revert> {
    if data.len() < 32 {
        return Err(Revert::error("vm: address arg too short"));
    }
    Ok(Address::from_slice(&data[12..32]))
}

/// Decode an ABI-encoded uint256 from calldata.
fn decode_uint256(data: &[u8]) -> Result<U256, Revert> {
    if data.len() < 32 {
        return Err(Revert::error("vm: uint256 arg too short"));
    }
    Ok(U256::from_be_slice(&data[..32]))
}

/// Decode an ABI-encoded bool from calldata.
fn decode_bool(data: &[u8]) -> Result<bool, Revert> {
    if data.len() < 32 {
        return Err(Revert::error("vm: bool arg too short"));
    }
    Ok(data[31] != 0)
}

/// Decode an ABI-encoded string from calldata.
/// ABI layout: [offset (32 bytes)] [length (32 bytes)] [data...]
fn decode_string(data: &[u8]) -> Result<String, Revert> {
    if data.len() < 64 {
        return Err(Revert::error("vm: string arg too short"));
    }
    let offset = U256::from_be_slice(&data[..32]);
    let off = offset.to::<usize>();
    if off + 32 > data.len() {
        return Err(Revert::error("vm: string offset out of bounds"));
    }
    let len = U256::from_be_slice(&data[off..off + 32]).to::<usize>();
    let str_start = off + 32;
    if str_start + len > data.len() {
        return Err(Revert::error("vm: string data out of bounds"));
    }
    String::from_utf8(data[str_start..str_start + len].to_vec())
        .map_err(|_| Revert::error("vm: invalid UTF-8 in string"))
}

/// Derive an Ethereum address from a secp256k1 private key.
/// This is the standard derivation: pubkey → keccak256(uncompressed[1..]) → last 20 bytes.
pub fn addr_from_pk(pk: U256) -> Address {
    let signing_key =
        k256::ecdsa::SigningKey::from_bytes((&pk.to_be_bytes::<32>()).into())
            .expect("invalid private key");
    let vk = signing_key.verifying_key();
    let pubkey = vk.to_encoded_point(false);
    let hash = keccak256(&pubkey.as_bytes()[1..]); // skip 0x04 prefix
    Address::from_slice(&hash[12..])
}

/// Derive a deterministic address from a name string (mirrors Foundry's makeAddr).
/// Returns (address, private_key).
///
/// The private key is `keccak256(name)` and the address is derived via secp256k1
/// public key recovery, matching Foundry's `vm.addr(uint256(keccak256(name)))`.
pub fn make_addr(name: &str) -> (Address, U256) {
    let pk = U256::from_be_slice(keccak256(name.as_bytes()).as_slice());
    let addr = addr_from_pk(pk);
    register_key(addr, pk);
    (addr, pk)
}

/// VM cheatcode handler implementing `CallHandler`.
pub struct VmHandler;

impl CallHandler for VmHandler {
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }

    fn handle_call(
        &mut self,
        ctx: &mut ExecCtx,
        _kind: CallKind,
        _value: U256,
        calldata: &[u8],
    ) -> EngineResult<CallResult> {
        if calldata.len() < 4 {
            return Err(Revert::error("vm: missing selector"));
        }

        let sel = [calldata[0], calldata[1], calldata[2], calldata[3]];
        let data = &calldata[4..];

        match sel {
            PRANK_SEL => {
                let sender = decode_address(data)?;
                ctx.vm_state.prank = Some(PrankInfo {
                    sender,
                    persistent: false,
                });
                Ok(CallResult { success: true, return_data: vec![] })
            }
            START_PRANK_SEL => {
                let sender = decode_address(data)?;
                ctx.vm_state.prank = Some(PrankInfo {
                    sender,
                    persistent: true,
                });
                Ok(CallResult { success: true, return_data: vec![] })
            }
            STOP_PRANK_SEL => {
                ctx.vm_state.prank = None;
                Ok(CallResult { success: true, return_data: vec![] })
            }
            WARP_SEL => {
                let ts = decode_uint256(data)?;
                ctx.block.timestamp = ts;
                Ok(CallResult { success: true, return_data: vec![] })
            }
            ROLL_SEL => {
                let num = decode_uint256(data)?;
                ctx.block.number = num;
                Ok(CallResult { success: true, return_data: vec![] })
            }
            DEAL_SEL => {
                // deal(address, uint256)
                let addr = decode_address(data)?;
                let amount = decode_uint256(&data[32..])?;
                ctx.set_balance(addr, amount);
                Ok(CallResult { success: true, return_data: vec![] })
            }
            ASSUME_SEL => {
                let cond = decode_bool(data)?;
                if !cond {
                    ctx.vm_state.assume_failed = true;
                }
                Ok(CallResult { success: true, return_data: vec![] })
            }
            STORE_SEL => {
                // store(address, bytes32, bytes32)
                let addr = decode_address(data)?;
                let slot = decode_uint256(&data[32..])?;
                let value = decode_uint256(&data[64..])?;
                std::rc::Rc::make_mut(&mut ctx.storage)
                    .entry(addr)
                    .or_default()
                    .slots
                    .insert(slot, value);
                Ok(CallResult { success: true, return_data: vec![] })
            }
            LOAD_SEL => {
                // load(address, bytes32) -> bytes32
                let addr = decode_address(data)?;
                let slot = decode_uint256(&data[32..])?;
                let value = ctx
                    .storage
                    .get(&addr)
                    .and_then(|s| s.slots.get(&slot))
                    .copied()
                    .unwrap_or(U256::ZERO);
                let mut ret = vec![0u8; 32];
                ret.copy_from_slice(&value.to_be_bytes::<32>());
                Ok(CallResult { success: true, return_data: ret })
            }
            FEE_SEL => {
                let fee = decode_uint256(data)?;
                ctx.block.basefee = fee;
                Ok(CallResult { success: true, return_data: vec![] })
            }
            CHAIN_ID_SEL => {
                let id = decode_uint256(data)?;
                ctx.block.chainid = id;
                Ok(CallResult { success: true, return_data: vec![] })
            }
            COINBASE_SEL => {
                let addr = decode_address(data)?;
                ctx.block.coinbase = addr;
                Ok(CallResult { success: true, return_data: vec![] })
            }
            LABEL_SEL => {
                // label(address, string) — no-op in engine, labels are informational
                Ok(CallResult { success: true, return_data: vec![] })
            }
            MAKE_ADDR_SEL => {
                // makeAddr(string) -> (address, uint256)
                let name = decode_string(data)?;
                let (addr, pk) = make_addr(&name);
                // ABI-encode the return: (address, uint256)
                let mut ret = vec![0u8; 64];
                ret[12..32].copy_from_slice(addr.as_slice());
                ret[32..64].copy_from_slice(&pk.to_be_bytes::<32>());
                Ok(CallResult { success: true, return_data: ret })
            }
            ADDR_SEL => {
                // addr(uint256) -> address — secp256k1 public key derivation
                let pk = decode_uint256(data)?;
                let addr = addr_from_pk(pk);
                let mut ret = vec![0u8; 32];
                ret[12..32].copy_from_slice(addr.as_slice());
                Ok(CallResult { success: true, return_data: ret })
            }
            _ => {
                // Unknown cheatcode: succeed silently (forward compatibility)
                Ok(CallResult { success: true, return_data: vec![] })
            }
        }
    }

    fn clone_handler(&self) -> Option<Box<dyn CallHandler>> {
        Some(Box::new(VmHandler))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::ExecCtx;

    fn make_calldata(sel: [u8; 4], args: &[&[u8; 32]]) -> Vec<u8> {
        let mut cd = sel.to_vec();
        for arg in args {
            cd.extend_from_slice(&arg[..]);
        }
        cd
    }

    fn addr_to_word(addr: Address) -> [u8; 32] {
        let mut word = [0u8; 32];
        word[12..32].copy_from_slice(addr.as_slice());
        word
    }

    fn u256_to_word(v: U256) -> [u8; 32] {
        v.to_be_bytes::<32>()
    }

    #[test]
    fn test_prank() {
        let mut ctx = ExecCtx::new();
        let mut handler = VmHandler;
        let target = Address::from([0x42; 20]);

        let cd = make_calldata(PRANK_SEL, &[&addr_to_word(target)]);
        let result = handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd).unwrap();
        assert!(result.success);
        assert!(ctx.vm_state.prank.is_some());
        assert_eq!(ctx.vm_state.prank.as_ref().unwrap().sender, target);
        assert!(!ctx.vm_state.prank.as_ref().unwrap().persistent);
    }

    #[test]
    fn test_start_stop_prank() {
        let mut ctx = ExecCtx::new();
        let mut handler = VmHandler;
        let target = Address::from([0x42; 20]);

        let cd = make_calldata(START_PRANK_SEL, &[&addr_to_word(target)]);
        handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd).unwrap();
        assert!(ctx.vm_state.prank.as_ref().unwrap().persistent);

        let cd = make_calldata(STOP_PRANK_SEL, &[]);
        handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd).unwrap();
        assert!(ctx.vm_state.prank.is_none());
    }

    #[test]
    fn test_warp() {
        let mut ctx = ExecCtx::new();
        let mut handler = VmHandler;
        let ts = U256::from(2_000_000_000u64);
        let cd = make_calldata(WARP_SEL, &[&u256_to_word(ts)]);
        handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd).unwrap();
        assert_eq!(ctx.block.timestamp, ts);
    }

    #[test]
    fn test_roll() {
        let mut ctx = ExecCtx::new();
        let mut handler = VmHandler;
        let num = U256::from(99_999u64);
        let cd = make_calldata(ROLL_SEL, &[&u256_to_word(num)]);
        handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd).unwrap();
        assert_eq!(ctx.block.number, num);
    }

    #[test]
    fn test_deal() {
        let mut ctx = ExecCtx::new();
        let mut handler = VmHandler;
        let target = Address::from([0x55; 20]);
        let amount = U256::from(1_000_000u64);
        let cd = make_calldata(DEAL_SEL, &[&addr_to_word(target), &u256_to_word(amount)]);
        handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd).unwrap();
        assert_eq!(ctx.get_balance(target), amount);
    }

    #[test]
    fn test_assume_true() {
        let mut ctx = ExecCtx::new();
        let mut handler = VmHandler;
        let mut word = [0u8; 32];
        word[31] = 1; // true
        let cd = make_calldata(ASSUME_SEL, &[&word]);
        handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd).unwrap();
        assert!(!ctx.vm_state.assume_failed);
    }

    #[test]
    fn test_assume_false() {
        let mut ctx = ExecCtx::new();
        let mut handler = VmHandler;
        let word = [0u8; 32]; // false
        let cd = make_calldata(ASSUME_SEL, &[&word]);
        handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd).unwrap();
        assert!(ctx.vm_state.assume_failed);
    }

    #[test]
    fn test_store_and_load() {
        let mut ctx = ExecCtx::new();
        let mut handler = VmHandler;
        let addr = Address::from([0xAA; 20]);
        let slot = U256::from(7u64);
        let value = U256::from(42u64);

        // store
        let cd = make_calldata(
            STORE_SEL,
            &[&addr_to_word(addr), &u256_to_word(slot), &u256_to_word(value)],
        );
        handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd).unwrap();

        // load
        let cd = make_calldata(LOAD_SEL, &[&addr_to_word(addr), &u256_to_word(slot)]);
        let result = handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd).unwrap();
        assert!(result.success);
        let loaded = U256::from_be_slice(&result.return_data);
        assert_eq!(loaded, value);
    }

    #[test]
    fn test_fee() {
        let mut ctx = ExecCtx::new();
        let mut handler = VmHandler;
        let fee = U256::from(50_000_000_000u64);
        let cd = make_calldata(FEE_SEL, &[&u256_to_word(fee)]);
        handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd).unwrap();
        assert_eq!(ctx.block.basefee, fee);
    }

    #[test]
    fn test_chain_id() {
        let mut ctx = ExecCtx::new();
        let mut handler = VmHandler;
        let id = U256::from(137u64);
        let cd = make_calldata(CHAIN_ID_SEL, &[&u256_to_word(id)]);
        handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd).unwrap();
        assert_eq!(ctx.block.chainid, id);
    }

    #[test]
    fn test_coinbase() {
        let mut ctx = ExecCtx::new();
        let mut handler = VmHandler;
        let addr = Address::from([0xCB; 20]);
        let cd = make_calldata(COINBASE_SEL, &[&addr_to_word(addr)]);
        handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd).unwrap();
        assert_eq!(ctx.block.coinbase, addr);
    }

    #[test]
    fn test_label_noop() {
        let mut ctx = ExecCtx::new();
        let mut handler = VmHandler;
        // label(address, string) — just needs to succeed
        let mut cd = LABEL_SEL.to_vec();
        cd.extend_from_slice(&[0u8; 96]); // enough padding
        let result = handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd).unwrap();
        assert!(result.success);
    }

    #[test]
    fn test_unknown_selector() {
        let mut ctx = ExecCtx::new();
        let mut handler = VmHandler;
        let cd = vec![0xDE, 0xAD, 0xBE, 0xEF];
        let result = handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd).unwrap();
        assert!(result.success);
    }

    #[test]
    fn test_missing_selector() {
        let mut ctx = ExecCtx::new();
        let mut handler = VmHandler;
        let cd = vec![0x01, 0x02]; // too short
        let result = handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd);
        assert!(result.is_err());
    }

    #[test]
    fn test_make_addr() {
        let mut ctx = ExecCtx::new();
        let mut handler = VmHandler;

        // Build ABI-encoded makeAddr("attacker")
        let name = "attacker";
        let name_bytes = name.as_bytes();
        // ABI: offset(32) + length(32) + data(padded to 32)
        let mut data = vec![0u8; 32]; // offset = 0x20
        data[31] = 0x20;
        let mut len_word = [0u8; 32];
        len_word[31] = name_bytes.len() as u8;
        data.extend_from_slice(&len_word);
        let mut padded = name_bytes.to_vec();
        while padded.len() % 32 != 0 {
            padded.push(0);
        }
        data.extend_from_slice(&padded);

        let mut full_cd = MAKE_ADDR_SEL.to_vec();
        full_cd.extend_from_slice(&data);

        let result = handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &full_cd).unwrap();
        assert!(result.success);
        assert_eq!(result.return_data.len(), 64);

        // Verify address matches make_addr helper
        let (expected_addr, expected_pk) = make_addr("attacker");
        let ret_addr = Address::from_slice(&result.return_data[12..32]);
        let ret_pk = U256::from_be_slice(&result.return_data[32..64]);
        assert_eq!(ret_addr, expected_addr);
        assert_eq!(ret_pk, expected_pk);
    }

    #[test]
    fn test_addr_cheatcode() {
        let mut ctx = ExecCtx::new();
        let mut handler = VmHandler;
        let pk = U256::from(12345u64);
        let cd = make_calldata(ADDR_SEL, &[&u256_to_word(pk)]);
        let result = handler.handle_call(&mut ctx, CallKind::Call, U256::ZERO, &cd).unwrap();
        assert!(result.success);
        assert_eq!(result.return_data.len(), 32);
        // Verify it matches secp256k1 derivation
        let expected = addr_from_pk(pk);
        let got = Address::from_slice(&result.return_data[12..32]);
        assert_eq!(got, expected);
    }

    #[test]
    fn test_make_addr_deterministic() {
        let (addr1, pk1) = make_addr("attacker");
        let (addr2, pk2) = make_addr("attacker");
        assert_eq!(addr1, addr2);
        assert_eq!(pk1, pk2);

        let (addr3, _) = make_addr("defender");
        assert_ne!(addr1, addr3);
    }

    #[test]
    fn test_selectors_match_keccak() {
        use crate::abi::function_selector;
        let checks: &[(&str, [u8; 4])] = &[
            ("prank(address)", PRANK_SEL),
            ("startPrank(address)", START_PRANK_SEL),
            ("stopPrank()", STOP_PRANK_SEL),
            ("warp(uint256)", WARP_SEL),
            ("roll(uint256)", ROLL_SEL),
            ("deal(address,uint256)", DEAL_SEL),
            ("assume(bool)", ASSUME_SEL),
            ("store(address,bytes32,bytes32)", STORE_SEL),
            ("load(address,bytes32)", LOAD_SEL),
            ("fee(uint256)", FEE_SEL),
            ("chainId(uint256)", CHAIN_ID_SEL),
            ("coinbase(address)", COINBASE_SEL),
            ("label(address,string)", LABEL_SEL),
            ("makeAddr(string)", MAKE_ADDR_SEL),
            ("addr(uint256)", ADDR_SEL),
        ];
        for (sig, expected) in checks {
            let actual = function_selector(sig);
            assert_eq!(actual, *expected,
                "selector mismatch for {}: actual=[0x{:02x}, 0x{:02x}, 0x{:02x}, 0x{:02x}]",
                sig, actual[0], actual[1], actual[2], actual[3]);
        }
    }

    #[test]
    fn test_clone_handler() {
        let handler = VmHandler;
        let cloned = handler.clone_handler();
        assert!(cloned.is_some());
    }

    #[test]
    fn test_make_addr_foundry_compatible() {
        // Foundry's makeAddr("alice") produces this address and key
        let (addr, pk) = make_addr("alice");
        let expected_addr: Address = "0x328809Bc894f92807417D2dAD6b7C998c1aFdac6"
            .parse()
            .unwrap();
        let expected_pk = U256::from_str_radix(
            "70564938991660933374592024341600875602376452319261984317470407481576058979585",
            10,
        )
        .unwrap();
        assert_eq!(pk, expected_pk, "private key mismatch");
        assert_eq!(addr, expected_addr, "address mismatch");
    }

    #[test]
    fn test_sign_roundtrip() {
        // Sign a digest and verify via ecrecover
        let (addr, pk) = make_addr("signer");
        let digest = keccak256(b"test message");
        let (v, r, s) = sign(pk, digest.0);

        // ecrecover: recover address from (v, r, s, digest)
        let recid = k256::ecdsa::RecoveryId::from_byte(v - 27).unwrap();
        let mut sig_bytes = [0u8; 64];
        sig_bytes[..32].copy_from_slice(&r.to_be_bytes::<32>());
        sig_bytes[32..].copy_from_slice(&s.to_be_bytes::<32>());
        let sig = k256::ecdsa::Signature::from_bytes((&sig_bytes).into()).unwrap();
        let vk = k256::ecdsa::VerifyingKey::recover_from_prehash(&digest.0, &sig, recid).unwrap();
        let pubkey = vk.to_encoded_point(false);
        let recovered_hash = keccak256(&pubkey.as_bytes()[1..]);
        let recovered_addr = Address::from_slice(&recovered_hash[12..]);
        assert_eq!(recovered_addr, addr);
    }

    #[test]
    fn test_sign_with_addr() {
        let (addr, _) = make_addr("registry_test");
        let digest = [0xABu8; 32];
        let (v, r, s) = sign_with_addr(addr, digest);
        assert!(v == 27 || v == 28);
        assert!(r > U256::ZERO);
        assert!(s > U256::ZERO);
    }

    #[test]
    fn test_signer_struct() {
        let signer = Signer::new("test_signer");
        let digest = keccak256(b"hello");
        let (v, r, s) = signer.sign(digest.0);
        assert!(v == 27 || v == 28);
        assert!(r > U256::ZERO);
        assert!(s > U256::ZERO);
    }
}
