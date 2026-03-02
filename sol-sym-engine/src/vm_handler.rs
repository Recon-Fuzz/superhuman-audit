//! Foundry-compatible VM cheatcode handler.
//!
//! When solc compiles `vm.prank(addr)`, it becomes an external call to the
//! standard Hevm address `0x7109709ECfa91a80626fF3989D68f67F5b1DD12D`.
//! This handler decodes the selector and applies the cheatcode effect to `ExecCtx`.

use alloy_primitives::{keccak256, Address, U256};

use crate::calls::{CallHandler, CallKind, CallResult};
use crate::context::{ExecCtx, PrankInfo};
use crate::errors::{EngineResult, Revert};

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

/// Derive a deterministic address from a name string (mirrors Foundry's makeAddr).
/// Returns (address, private_key).
pub fn make_addr(name: &str) -> (Address, U256) {
    let pk = U256::from_be_slice(keccak256(name.as_bytes()).as_slice());
    let hash = keccak256(pk.to_be_bytes::<32>().as_slice());
    let addr = Address::from_slice(&hash[12..]);
    (addr, pk)
}

/// VM cheatcode handler implementing `CallHandler`.
pub struct VmHandler;

impl CallHandler for VmHandler {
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
                ctx.storage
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
                // addr(uint256) -> address
                let pk = decode_uint256(data)?;
                let hash = keccak256(&pk.to_be_bytes::<32>());
                let addr = Address::from_slice(&hash[12..]);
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
        // Verify it matches our derivation
        let hash = alloy_primitives::keccak256(&pk.to_be_bytes::<32>());
        let expected = Address::from_slice(&hash[12..]);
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
}
