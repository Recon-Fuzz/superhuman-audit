//! Yul built-in opcode implementations.
//! All arithmetic is ALWAYS wrapping (no checked mode in Yul).

use alloy_primitives::{keccak256, Address, U256, I256};
use crate::context::ExecCtx;
use crate::errors::Revert;
use crate::memory::Memory;

// ═══════════════════════════════════════════════════════════════════════════════
// Arithmetic (11)
// ═══════════════════════════════════════════════════════════════════════════════

/// add(x, y) → x + y (wrapping)
pub fn add(x: U256, y: U256) -> U256 {
    x.wrapping_add(y)
}

/// sub(x, y) → x - y (wrapping)
pub fn sub(x: U256, y: U256) -> U256 {
    x.wrapping_sub(y)
}

/// mul(x, y) → x * y (wrapping)
pub fn mul(x: U256, y: U256) -> U256 {
    x.wrapping_mul(y)
}

/// div(x, y) → x / y (0 if y == 0)
pub fn div(x: U256, y: U256) -> U256 {
    if y.is_zero() {
        U256::ZERO
    } else {
        x / y
    }
}

/// sdiv(x, y) → signed division (0 if y == 0)
pub fn sdiv(x: U256, y: U256) -> U256 {
    let a = I256::from_raw(x);
    let b = I256::from_raw(y);
    if b.is_zero() {
        U256::ZERO
    } else if a == I256::MIN && b == I256::MINUS_ONE {
        // Special case: INT_MIN / -1 = INT_MIN in EVM
        a.into_raw()
    } else {
        a.wrapping_div(b).into_raw()
    }
}

/// mod(x, y) → x % y (0 if y == 0)
pub fn r#mod(x: U256, y: U256) -> U256 {
    if y.is_zero() {
        U256::ZERO
    } else {
        x % y
    }
}

/// smod(x, y) → signed modulo (0 if y == 0)
pub fn smod(x: U256, y: U256) -> U256 {
    let a = I256::from_raw(x);
    let b = I256::from_raw(y);
    if b.is_zero() {
        U256::ZERO
    } else {
        a.wrapping_rem(b).into_raw()
    }
}

/// exp(x, y) → x ** y (wrapping)
pub fn exp(base: U256, exponent: U256) -> U256 {
    if exponent.is_zero() {
        return U256::from(1);
    }
    if base.is_zero() {
        return U256::ZERO;
    }
    let mut result = U256::from(1);
    let mut b = base;
    let mut e = exponent;
    while !e.is_zero() {
        if e & U256::from(1) != U256::ZERO {
            result = result.wrapping_mul(b);
        }
        e >>= 1;
        if !e.is_zero() {
            b = b.wrapping_mul(b);
        }
    }
    result
}

/// addmod(x, y, m) → (x + y) % m (0 if m == 0), full 512-bit intermediate
pub fn addmod(x: U256, y: U256, m: U256) -> U256 {
    if m.is_zero() {
        return U256::ZERO;
    }
    x.add_mod(y, m)
}

/// mulmod(x, y, m) → (x * y) % m (0 if m == 0), full 512-bit intermediate
pub fn mulmod(x: U256, y: U256, m: U256) -> U256 {
    if m.is_zero() {
        return U256::ZERO;
    }
    x.mul_mod(y, m)
}

/// signextend(b, x) → sign extend x from (b+1)*8 bits
pub fn signextend(b: U256, x: U256) -> U256 {
    if b >= U256::from(31) {
        return x;
    }
    let byte_pos: usize = b.to::<u64>() as usize;
    let bit_pos = byte_pos * 8 + 7;
    let sign_bit = (x >> bit_pos) & U256::from(1);
    if sign_bit != U256::ZERO {
        let mask = U256::MAX << (bit_pos + 1);
        x | mask
    } else {
        let mask = (U256::from(1) << (bit_pos + 1)) - U256::from(1);
        x & mask
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Comparison (6)
// ═══════════════════════════════════════════════════════════════════════════════

/// lt(x, y) → 1 if x < y, else 0
pub fn lt(x: U256, y: U256) -> U256 {
    if x < y { U256::from(1) } else { U256::ZERO }
}

/// gt(x, y) → 1 if x > y, else 0
pub fn gt(x: U256, y: U256) -> U256 {
    if x > y { U256::from(1) } else { U256::ZERO }
}

/// slt(x, y) → 1 if signed x < signed y, else 0
pub fn slt(x: U256, y: U256) -> U256 {
    if I256::from_raw(x) < I256::from_raw(y) {
        U256::from(1)
    } else {
        U256::ZERO
    }
}

/// sgt(x, y) → 1 if signed x > signed y, else 0
pub fn sgt(x: U256, y: U256) -> U256 {
    if I256::from_raw(x) > I256::from_raw(y) {
        U256::from(1)
    } else {
        U256::ZERO
    }
}

/// eq(x, y) → 1 if x == y, else 0
pub fn eq(x: U256, y: U256) -> U256 {
    if x == y { U256::from(1) } else { U256::ZERO }
}

/// iszero(x) → 1 if x == 0, else 0
pub fn iszero(x: U256) -> U256 {
    if x.is_zero() { U256::from(1) } else { U256::ZERO }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Bitwise (8)
// ═══════════════════════════════════════════════════════════════════════════════

/// and(x, y) → bitwise AND
pub fn and(x: U256, y: U256) -> U256 { x & y }

/// or(x, y) → bitwise OR
pub fn or(x: U256, y: U256) -> U256 { x | y }

/// xor(x, y) → bitwise XOR
pub fn xor(x: U256, y: U256) -> U256 { x ^ y }

/// not(x) → bitwise NOT
pub fn not(x: U256) -> U256 { !x }

/// shl(shift, value) → value << shift (EVM order: shift is first arg!)
pub fn shl(shift: U256, value: U256) -> U256 {
    if shift >= U256::from(256) {
        U256::ZERO
    } else {
        value << shift.to::<usize>()
    }
}

/// shr(shift, value) → value >> shift (logical)
pub fn shr(shift: U256, value: U256) -> U256 {
    if shift >= U256::from(256) {
        U256::ZERO
    } else {
        value >> shift.to::<usize>()
    }
}

/// sar(shift, value) → arithmetic right shift (sign-extending)
pub fn sar(shift: U256, value: U256) -> U256 {
    let val = I256::from_raw(value);
    if shift >= U256::from(256) {
        return if val.is_negative() {
            U256::MAX // -1 in two's complement
        } else {
            U256::ZERO
        };
    }
    let s = shift.to::<usize>();
    let raw = value >> s;
    if val.is_negative() {
        let fill = U256::MAX << (256 - s);
        raw | fill
    } else {
        raw
    }
}

/// byte(n, x) → n-th byte of x (0-indexed from MSB)
pub fn byte(n: U256, x: U256) -> U256 {
    if n >= U256::from(32) {
        return U256::ZERO;
    }
    let bytes = x.to_be_bytes::<32>();
    U256::from(bytes[n.to::<usize>()])
}

// ═══════════════════════════════════════════════════════════════════════════════
// Memory (4)
// ═══════════════════════════════════════════════════════════════════════════════

/// mload(offset) → value at memory[offset..offset+32]
pub fn mload(mem: &mut Memory, offset: U256) -> U256 {
    mem.mload(offset)
}

/// mstore(offset, value) → store 32 bytes at memory[offset]
pub fn mstore(mem: &mut Memory, offset: U256, value: U256) {
    mem.mstore(offset, value)
}

/// mstore8(offset, value) → store single byte at memory[offset]
pub fn mstore8(mem: &mut Memory, offset: U256, value: U256) {
    mem.mstore8(offset, value)
}

/// msize() → current memory size in bytes
pub fn msize(mem: &Memory) -> U256 {
    mem.msize()
}

/// mcopy(dest, src, len) → copy len bytes within memory (EIP-5656, handles overlap)
pub fn mcopy(mem: &mut Memory, dest: U256, src: U256, len: U256) {
    let d = dest.to::<u64>() as usize;
    let s = src.to::<u64>() as usize;
    let l = len.to::<u64>() as usize;
    if l == 0 {
        return;
    }
    // Read source bytes first (handles overlapping regions like memmove)
    let data = mem.read_bytes(s, l);
    mem.write_bytes(d, &data);
}

// ═══════════════════════════════════════════════════════════════════════════════
// Storage (2)
// ═══════════════════════════════════════════════════════════════════════════════

/// sload(key) → storage[key]
pub fn sload(ctx: &ExecCtx, key: U256) -> U256 {
    ctx.sload(key)
}

/// sstore(key, value) → storage[key] = value
pub fn sstore(ctx: &mut ExecCtx, key: U256, value: U256) -> crate::errors::EngineResult<()> {
    ctx.sstore(key, value)
}

// ═══════════════════════════════════════════════════════════════════════════════
// Transient Storage — EIP-1153 (2)
// ═══════════════════════════════════════════════════════════════════════════════

/// tload(key) → transient_storage[key]
pub fn tload(ctx: &ExecCtx, key: U256) -> U256 {
    ctx.tload(key)
}

/// tstore(key, value) → transient_storage[key] = value
pub fn tstore(ctx: &mut ExecCtx, key: U256, value: U256) -> crate::errors::EngineResult<()> {
    ctx.tstore(key, value)
}

// ═══════════════════════════════════════════════════════════════════════════════
// Halt (4)
// ═══════════════════════════════════════════════════════════════════════════════

/// return(offset, size) → return memory[offset..offset+size]
pub fn yul_return(mem: &mut Memory, offset: U256, size: U256) -> Vec<u8> {
    mem.read_bytes(offset.to::<u64>() as usize, size.to::<u64>() as usize)
}

/// revert(offset, size) → revert with memory[offset..offset+size]
pub fn yul_revert(mem: &mut Memory, offset: U256, size: U256) -> Revert {
    let data = mem.read_bytes(offset.to::<u64>() as usize, size.to::<u64>() as usize);
    Revert::Raw { data }
}

/// stop() → halt execution (success, no return data)
pub fn stop() -> Vec<u8> {
    vec![]
}

/// invalid() → consume all gas, revert
pub fn invalid() -> Revert {
    Revert::Panic { code: 0x00 }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Block info (12)
// ═══════════════════════════════════════════════════════════════════════════════

pub fn address(ctx: &ExecCtx) -> U256 { U256::from_be_slice(ctx.this.as_slice()) }
pub fn balance(ctx: &ExecCtx, addr: U256) -> U256 {
    let a = Address::from_slice(&addr.to_be_bytes::<32>()[12..]);
    ctx.get_balance(a)
}
pub fn origin(ctx: &ExecCtx) -> U256 { U256::from_be_slice(ctx.tx.origin.as_slice()) }
pub fn caller(ctx: &ExecCtx) -> U256 { U256::from_be_slice(ctx.msg.sender.as_slice()) }
pub fn callvalue(ctx: &ExecCtx) -> U256 { ctx.msg.value }
pub fn timestamp(ctx: &ExecCtx) -> U256 { ctx.block.timestamp }
pub fn number(ctx: &ExecCtx) -> U256 { ctx.block.number }
pub fn coinbase(ctx: &ExecCtx) -> U256 { U256::from_be_slice(ctx.block.coinbase.as_slice()) }
pub fn gaslimit(ctx: &ExecCtx) -> U256 { ctx.block.gaslimit }
pub fn chainid(ctx: &ExecCtx) -> U256 { ctx.block.chainid }
pub fn basefee(ctx: &ExecCtx) -> U256 { ctx.block.basefee }
pub fn prevrandao(ctx: &ExecCtx) -> U256 { ctx.block.prevrandao }
/// selfbalance() → balance of the current contract
pub fn selfbalance(ctx: &ExecCtx) -> U256 { ctx.get_balance(ctx.this) }
/// difficulty() → pre-merge alias for prevrandao
pub fn difficulty(ctx: &ExecCtx) -> U256 { ctx.block.prevrandao }

/// blockhash(blockNumber) → keccak256-based deterministic hash (stub: no real chain history)
pub fn blockhash(ctx: &ExecCtx, block_num: U256) -> U256 {
    let current = ctx.block.number;
    // Only valid for last 256 blocks; return 0 if out of range or future
    if block_num >= current || current.wrapping_sub(block_num) > U256::from(256) {
        return U256::ZERO;
    }
    U256::from_be_bytes(keccak256(&block_num.to_be_bytes::<32>()).0)
}

/// blobhash(index) → versioned hash of blob at index (EIP-4844 stub: returns zero)
pub fn blobhash(_ctx: &ExecCtx, _index: U256) -> U256 { U256::ZERO }

/// blobbasefee() → current blob base fee from block context (EIP-7516)
pub fn blobbasefee(ctx: &ExecCtx) -> U256 { ctx.block.blobbasefee }

// ═══════════════════════════════════════════════════════════════════════════════
// Yul Object System Stubs (3)
// ═══════════════════════════════════════════════════════════════════════════════

/// datasize(name) → stub, returns 0 (only used in standalone Yul compilation)
pub fn datasize(_name: U256) -> U256 { U256::ZERO }

/// dataoffset(name) → stub, returns 0 (only used in standalone Yul compilation)
pub fn dataoffset(_name: U256) -> U256 { U256::ZERO }

/// datacopy(dest, offset, size) → stub, zeroes memory (only used in standalone Yul compilation)
pub fn datacopy(mem: &mut Memory, dest: U256, _offset: U256, size: U256) {
    let d = dest.to::<u64>() as usize;
    let s = size.to::<u64>() as usize;
    if s > 0 {
        mem.write_bytes(d, &vec![0u8; s]);
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Calldata (3)
// ═══════════════════════════════════════════════════════════════════════════════

/// calldataload(offset) → 32 bytes from calldata starting at offset
pub fn calldataload(ctx: &ExecCtx, offset: U256) -> U256 {
    let off = offset.to::<u64>() as usize;
    let mut bytes = [0u8; 32];
    for i in 0..32 {
        if off + i < ctx.msg.data.len() {
            bytes[i] = ctx.msg.data[off + i];
        }
    }
    U256::from_be_bytes(bytes)
}

/// calldatasize() → length of calldata
pub fn calldatasize(ctx: &ExecCtx) -> U256 {
    U256::from(ctx.msg.data.len())
}

/// calldatacopy(destOffset, offset, size) → copy calldata to memory
pub fn calldatacopy(ctx: &ExecCtx, mem: &mut Memory, dest: U256, offset: U256, size: U256) {
    mem.copy_from_slice(
        dest.to::<u64>() as usize,
        &ctx.msg.data,
        offset.to::<u64>() as usize,
        size.to::<u64>() as usize,
    );
}

// ═══════════════════════════════════════════════════════════════════════════════
// Returndata (2)
// ═══════════════════════════════════════════════════════════════════════════════

pub fn returndatasize(ctx: &ExecCtx) -> U256 {
    U256::from(ctx.returndata.len())
}

pub fn returndatacopy(ctx: &ExecCtx, mem: &mut Memory, dest: U256, offset: U256, size: U256) -> crate::errors::EngineResult<()> {
    let off = offset.to::<u64>() as usize;
    let sz = size.to::<u64>() as usize;
    // EIP-211: revert if offset + size > returndatasize
    if off.saturating_add(sz) > ctx.returndata.len() {
        return Err(crate::errors::Revert::error("returndatacopy out of bounds"));
    }
    mem.copy_from_slice(
        dest.to::<u64>() as usize,
        &ctx.returndata,
        off,
        sz,
    );
    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════════════
// Hash (1)
// ═══════════════════════════════════════════════════════════════════════════════

/// keccak256(offset, size) → hash of memory[offset..offset+size]
/// When ctx.keccak_log is active (during assembly blocks), records the input/output
/// so that reconcile can reverse-map derived slots.
pub fn yul_keccak256(ctx: &mut ExecCtx, mem: &mut Memory, offset: U256, size: U256) -> U256 {
    let data = mem.read_bytes(offset.to::<u64>() as usize, size.to::<u64>() as usize);
    let hash = keccak256(&data);
    let result = U256::from_be_bytes(hash.0);
    if let Some(ref mut log) = ctx.keccak_log {
        log.record(&data, result);
    }
    result
}

// ═══════════════════════════════════════════════════════════════════════════════
// Log (5)
// ═══════════════════════════════════════════════════════════════════════════════

pub fn log0(ctx: &mut ExecCtx, mem: &mut Memory, offset: U256, size: U256) -> crate::errors::EngineResult<()> {
    let data = mem.read_bytes(offset.to::<u64>() as usize, size.to::<u64>() as usize);
    ctx.emit(vec![], data)
}

pub fn log1(ctx: &mut ExecCtx, mem: &mut Memory, offset: U256, size: U256, t1: U256) -> crate::errors::EngineResult<()> {
    let data = mem.read_bytes(offset.to::<u64>() as usize, size.to::<u64>() as usize);
    ctx.emit(vec![t1.to_be_bytes::<32>()], data)
}

pub fn log2(ctx: &mut ExecCtx, mem: &mut Memory, offset: U256, size: U256, t1: U256, t2: U256) -> crate::errors::EngineResult<()> {
    let data = mem.read_bytes(offset.to::<u64>() as usize, size.to::<u64>() as usize);
    ctx.emit(vec![t1.to_be_bytes::<32>(), t2.to_be_bytes::<32>()], data)
}

pub fn log3(ctx: &mut ExecCtx, mem: &mut Memory, offset: U256, size: U256, t1: U256, t2: U256, t3: U256) -> crate::errors::EngineResult<()> {
    let data = mem.read_bytes(offset.to::<u64>() as usize, size.to::<u64>() as usize);
    ctx.emit(
        vec![t1.to_be_bytes::<32>(), t2.to_be_bytes::<32>(), t3.to_be_bytes::<32>()],
        data,
    )
}

pub fn log4(ctx: &mut ExecCtx, mem: &mut Memory, offset: U256, size: U256, t1: U256, t2: U256, t3: U256, t4: U256) -> crate::errors::EngineResult<()> {
    let data = mem.read_bytes(offset.to::<u64>() as usize, size.to::<u64>() as usize);
    ctx.emit(
        vec![
            t1.to_be_bytes::<32>(),
            t2.to_be_bytes::<32>(),
            t3.to_be_bytes::<32>(),
            t4.to_be_bytes::<32>(),
        ],
        data,
    )
}

// ═══════════════════════════════════════════════════════════════════════════════
// Calls (4)
// ═══════════════════════════════════════════════════════════════════════════════

/// call(gas, addr, value, argsOffset, argsLength, retOffset, retLength) → success
pub fn yul_call(
    ctx: &mut ExecCtx,
    mem: &mut Memory,
    _gas: U256,
    addr: U256,
    value: U256,
    args_offset: U256,
    args_length: U256,
    ret_offset: U256,
    ret_length: U256,
) -> U256 {
    let calldata = mem.read_bytes(args_offset.to::<u64>() as usize, args_length.to::<u64>() as usize);
    let target = Address::from_slice(&addr.to_be_bytes::<32>()[12..]);
    match crate::calls::external_call(ctx, crate::calls::CallKind::Call, target, value, calldata) {
        Ok(result) => {
            let ret_len = ret_length.to::<u64>() as usize;
            let ret_off = ret_offset.to::<u64>() as usize;
            let copy_len = ret_len.min(result.return_data.len());
            if copy_len > 0 {
                mem.write_bytes(ret_off, &result.return_data[..copy_len]);
            }
            if result.success { U256::from(1) } else { U256::ZERO }
        }
        Err(_) => U256::ZERO,
    }
}

/// delegatecall(gas, addr, argsOffset, argsLength, retOffset, retLength) → success
pub fn yul_delegatecall(
    ctx: &mut ExecCtx,
    mem: &mut Memory,
    _gas: U256,
    addr: U256,
    args_offset: U256,
    args_length: U256,
    ret_offset: U256,
    ret_length: U256,
) -> U256 {
    let calldata = mem.read_bytes(args_offset.to::<u64>() as usize, args_length.to::<u64>() as usize);
    let target = Address::from_slice(&addr.to_be_bytes::<32>()[12..]);
    match crate::calls::external_call(ctx, crate::calls::CallKind::DelegateCall, target, U256::ZERO, calldata) {
        Ok(result) => {
            let ret_len = ret_length.to::<u64>() as usize;
            let ret_off = ret_offset.to::<u64>() as usize;
            let copy_len = ret_len.min(result.return_data.len());
            if copy_len > 0 {
                mem.write_bytes(ret_off, &result.return_data[..copy_len]);
            }
            if result.success { U256::from(1) } else { U256::ZERO }
        }
        Err(_) => U256::ZERO,
    }
}

/// staticcall(gas, addr, argsOffset, argsLength, retOffset, retLength) → success
pub fn yul_staticcall(
    ctx: &mut ExecCtx,
    mem: &mut Memory,
    _gas: U256,
    addr: U256,
    args_offset: U256,
    args_length: U256,
    ret_offset: U256,
    ret_length: U256,
) -> U256 {
    let calldata = mem.read_bytes(args_offset.to::<u64>() as usize, args_length.to::<u64>() as usize);
    let target = Address::from_slice(&addr.to_be_bytes::<32>()[12..]);
    match crate::calls::external_call(ctx, crate::calls::CallKind::StaticCall, target, U256::ZERO, calldata) {
        Ok(result) => {
            let ret_len = ret_length.to::<u64>() as usize;
            let ret_off = ret_offset.to::<u64>() as usize;
            let copy_len = ret_len.min(result.return_data.len());
            if copy_len > 0 {
                mem.write_bytes(ret_off, &result.return_data[..copy_len]);
            }
            if result.success { U256::from(1) } else { U256::ZERO }
        }
        Err(_) => U256::ZERO,
    }
}

/// callcode — like delegatecall but with value transfer.
/// Code executes in caller's storage context, but `value` wei is transferred to callee.
pub fn yul_callcode(
    ctx: &mut ExecCtx,
    mem: &mut Memory,
    gas: U256,
    addr: U256,
    value: U256,
    args_offset: U256,
    args_length: U256,
    ret_offset: U256,
    ret_length: U256,
) -> U256 {
    // Transfer value before delegating (CALLCODE semantics)
    if !value.is_zero() {
        let target = Address::from_slice(&addr.to_be_bytes::<32>()[12..]);
        match ctx.transfer_balance(ctx.this, target, value) {
            Ok(false) | Err(_) => return U256::ZERO,
            _ => {}
        }
    }
    yul_delegatecall(ctx, mem, gas, addr, args_offset, args_length, ret_offset, ret_length)
}

// ═══════════════════════════════════════════════════════════════════════════════
// Code/ext (4)
// ═══════════════════════════════════════════════════════════════════════════════

/// codesize() → size of current contract's bytecode
pub fn codesize(ctx: &ExecCtx) -> U256 {
    U256::from(ctx.code_size(ctx.this))
}

/// codecopy(destOffset, offset, size) → copy current contract's code to memory
pub fn codecopy(ctx: &ExecCtx, mem: &mut Memory, dest: U256, offset: U256, size: U256) {
    let code = ctx.code_bytes(ctx.this);
    mem.copy_from_slice(
        dest.to::<u64>() as usize,
        code,
        offset.to::<u64>() as usize,
        size.to::<u64>() as usize,
    );
}

/// extcodesize(addr) → size of code at address (0 for EOA)
pub fn extcodesize(ctx: &ExecCtx, addr: U256) -> U256 {
    let a = Address::from_slice(&addr.to_be_bytes::<32>()[12..]);
    U256::from(ctx.code_size(a))
}

/// extcodecopy(addr, destOffset, offset, size) → copy external contract's code to memory
pub fn extcodecopy(ctx: &ExecCtx, mem: &mut Memory, addr: U256, dest: U256, offset: U256, size: U256) {
    let a = Address::from_slice(&addr.to_be_bytes::<32>()[12..]);
    let code = ctx.code_bytes(a);
    mem.copy_from_slice(
        dest.to::<u64>() as usize,
        code,
        offset.to::<u64>() as usize,
        size.to::<u64>() as usize,
    );
}

/// extcodehash(addr) → keccak256 of code at address, or 0 for non-existent account
pub fn extcodehash(ctx: &ExecCtx, addr: U256) -> U256 {
    let a = Address::from_slice(&addr.to_be_bytes::<32>()[12..]);
    let code = ctx.code_bytes(a);
    if code.is_empty() {
        // Per EIP-1052: non-existent account → 0, EOA with balance → keccak256("")
        if ctx.get_balance(a).is_zero() && ctx.nonces.get(&a).is_none() {
            U256::ZERO
        } else {
            // EOA (has balance or nonce but no code): keccak256 of empty
            U256::from_be_bytes(keccak256(&[]).0)
        }
    } else {
        U256::from_be_bytes(keccak256(code).0)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Create (2)
// ═══════════════════════════════════════════════════════════════════════════════

/// create(value, offset, size) → address of new contract (RLP(sender, nonce))
pub fn create(ctx: &mut ExecCtx, mem: &mut Memory, value: U256, offset: U256, size: U256) -> U256 {
    // CREATE is forbidden in STATICCALL context
    if ctx.read_only {
        return U256::ZERO;
    }

    let init_code = mem.read_bytes(offset.to::<u64>() as usize, size.to::<u64>() as usize);
    let sender = ctx.this;
    let nonce = ctx.get_and_increment_nonce(sender);

    // Address = keccak256(RLP([sender, nonce]))[12..]
    // For nonce < 0x80 and 20-byte address, the RLP encoding is:
    // [0xd6, 0x94, <20 bytes address>, <nonce encoding>]
    let new_addr = create_address(sender, nonce);

    // Transfer value
    if !value.is_zero() {
        match ctx.transfer_balance(sender, new_addr, value) {
            Ok(false) | Err(_) => return U256::ZERO, // insufficient balance or read_only
            _ => {}
        }
    }

    // Register the init code as deployed code (simplified: in real EVM, init code runs and returns runtime code)
    ctx.deploy_code(new_addr, init_code);
    U256::from_be_slice(new_addr.as_slice())
}

/// create2(value, offset, size, salt) → address = keccak256(0xff ++ sender ++ salt ++ keccak256(init_code))[12..]
pub fn create2(ctx: &mut ExecCtx, mem: &mut Memory, value: U256, offset: U256, size: U256, salt: U256) -> U256 {
    // CREATE2 is forbidden in STATICCALL context
    if ctx.read_only {
        return U256::ZERO;
    }

    let init_code = mem.read_bytes(offset.to::<u64>() as usize, size.to::<u64>() as usize);
    let sender = ctx.this;

    // Deterministic address per EIP-1014
    let code_hash = keccak256(&init_code);
    let mut buf = Vec::with_capacity(1 + 20 + 32 + 32);
    buf.push(0xff);
    buf.extend_from_slice(sender.as_slice());
    buf.extend_from_slice(&salt.to_be_bytes::<32>());
    buf.extend_from_slice(code_hash.as_slice());
    let hash = keccak256(&buf);
    let new_addr = Address::from_slice(&hash[12..]);

    // Transfer value
    if !value.is_zero() {
        match ctx.transfer_balance(sender, new_addr, value) {
            Ok(false) | Err(_) => return U256::ZERO,
            _ => {}
        }
    }

    ctx.deploy_code(new_addr, init_code);
    U256::from_be_slice(new_addr.as_slice())
}

/// Compute CREATE address: keccak256(RLP([sender, nonce]))[12..]
pub fn create_address(sender: Address, nonce: u64) -> Address {
    // RLP encode [sender, nonce]
    let mut rlp = Vec::with_capacity(64);
    // For a list, we need: list_prefix + items
    // sender: 0x94 prefix (20 bytes string), then 20 bytes
    // nonce: single byte if < 0x80, else length-prefixed
    let sender_encoded_len = 1 + 20; // 0x94 + 20 bytes
    let nonce_encoded_len = if nonce == 0 {
        1 // 0x80 (empty string = nonce 0)
    } else if nonce < 0x80 {
        1 // single byte
    } else if nonce < 0x100 {
        2 // 0x81 + 1 byte
    } else {
        // For larger nonces, calculate byte length
        let byte_len = ((64 - nonce.leading_zeros()) + 7) / 8;
        1 + byte_len as usize
    };
    let total_len = sender_encoded_len + nonce_encoded_len;

    // List prefix
    if total_len < 56 {
        rlp.push(0xc0 + total_len as u8);
    } else {
        let len_bytes = ((64 - (total_len as u64).leading_zeros()) + 7) / 8;
        rlp.push(0xf7 + len_bytes as u8);
        for i in (0..len_bytes).rev() {
            rlp.push(((total_len as u64 >> (i * 8)) & 0xFF) as u8);
        }
    }

    // Sender (20 bytes string)
    rlp.push(0x80 + 20);
    rlp.extend_from_slice(sender.as_slice());

    // Nonce
    if nonce == 0 {
        rlp.push(0x80);
    } else if nonce < 0x80 {
        rlp.push(nonce as u8);
    } else {
        let byte_len = ((64 - nonce.leading_zeros()) + 7) / 8;
        rlp.push(0x80 + byte_len as u8);
        for i in (0..byte_len).rev() {
            rlp.push(((nonce >> (i * 8)) & 0xFF) as u8);
        }
    }

    let hash = keccak256(&rlp);
    Address::from_slice(&hash[12..])
}

// ═══════════════════════════════════════════════════════════════════════════════
// Misc (3)
// ═══════════════════════════════════════════════════════════════════════════════

/// gas() → remaining gas
pub fn gas(ctx: &ExecCtx) -> U256 { U256::from(ctx.gas_remaining) }
pub fn pop(_x: U256) {} // discard value
/// selfdestruct(addr) → transfer all balance to addr, mark as destroyed
pub fn selfdestruct(ctx: &mut ExecCtx, addr: U256) -> crate::errors::EngineResult<()> {
    let beneficiary = Address::from_slice(&addr.to_be_bytes::<32>()[12..]);
    ctx.self_destruct(ctx.this, beneficiary)
}

// ═══════════════════════════════════════════════════════════════════════════════
// Dispatch table — resolve opcode name to function
// ═══════════════════════════════════════════════════════════════════════════════

/// Dispatch a Yul built-in by name. Returns the number of stack arguments and results.
/// Used by codegen to map Yul function calls to the right runtime function.
pub fn opcode_info(name: &str) -> Option<(usize, usize)> {
    // (args, results)
    match name {
        // Arithmetic
        "add" | "sub" | "mul" | "div" | "sdiv" | "mod" | "smod" | "exp" => Some((2, 1)),
        "addmod" | "mulmod" => Some((3, 1)),
        "signextend" => Some((2, 1)),
        // Comparison
        "lt" | "gt" | "slt" | "sgt" | "eq" => Some((2, 1)),
        "iszero" => Some((1, 1)),
        // Bitwise
        "and" | "or" | "xor" => Some((2, 1)),
        "not" => Some((1, 1)),
        "shl" | "shr" | "sar" => Some((2, 1)),
        "byte" => Some((2, 1)),
        // Memory
        "mload" => Some((1, 1)),
        "mstore" => Some((2, 0)),
        "mstore8" => Some((2, 0)),
        "msize" => Some((0, 1)),
        "mcopy" => Some((3, 0)),
        // Storage
        "sload" | "tload" => Some((1, 1)),
        "sstore" | "tstore" => Some((2, 0)),
        // Hash
        "keccak256" => Some((2, 1)),
        // Calls
        "call" => Some((7, 1)),
        "delegatecall" | "staticcall" => Some((6, 1)),
        "callcode" => Some((7, 1)),
        // Halt
        "return" | "revert" => Some((2, 0)),
        "stop" | "invalid" => Some((0, 0)),
        // Block info
        "address" | "origin" | "caller" | "callvalue" | "timestamp" | "number"
        | "coinbase" | "gaslimit" | "chainid" | "basefee" | "prevrandao" | "gas"
        | "codesize" | "returndatasize" | "calldatasize"
        | "selfbalance" | "difficulty" => Some((0, 1)),
        "balance" | "extcodesize" | "extcodehash" | "blockhash" | "blobhash" => Some((1, 1)),
        "blobbasefee" => Some((0, 1)),
        // Calldata
        "calldataload" => Some((1, 1)),
        "calldatacopy" | "returndatacopy" | "codecopy" => Some((3, 0)),
        "extcodecopy" => Some((4, 0)),
        // Log
        "log0" => Some((2, 0)),
        "log1" => Some((3, 0)),
        "log2" => Some((4, 0)),
        "log3" => Some((5, 0)),
        "log4" => Some((6, 0)),
        // Create
        "create" => Some((3, 1)),
        "create2" => Some((4, 1)),
        // Misc
        "pop" => Some((1, 0)),
        "selfdestruct" => Some((1, 0)),
        // Yul object system stubs
        "datasize" | "dataoffset" => Some((1, 1)),
        "datacopy" => Some((3, 0)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_wrapping() {
        assert_eq!(add(U256::MAX, U256::from(1)), U256::ZERO);
    }

    #[test]
    fn test_sub_wrapping() {
        assert_eq!(sub(U256::ZERO, U256::from(1)), U256::MAX);
    }

    #[test]
    fn test_mul_wrapping() {
        assert_eq!(mul(U256::MAX, U256::from(2)), U256::MAX.wrapping_sub(U256::from(1)));
    }

    #[test]
    fn test_div_by_zero() {
        assert_eq!(div(U256::from(10), U256::ZERO), U256::ZERO);
    }

    #[test]
    fn test_sdiv() {
        // -10 / 2 = -5
        let neg10 = I256::try_from(-10i64).unwrap().into_raw();
        let two = U256::from(2);
        let result = I256::from_raw(sdiv(neg10, two));
        assert_eq!(result, I256::try_from(-5i64).unwrap());
    }

    #[test]
    fn test_smod() {
        // -10 % 3 = -1
        let neg10 = I256::try_from(-10i64).unwrap().into_raw();
        let three = U256::from(3);
        let result = I256::from_raw(smod(neg10, three));
        assert_eq!(result, I256::try_from(-1i64).unwrap());
    }

    #[test]
    fn test_exp_basic() {
        assert_eq!(exp(U256::from(2), U256::from(10)), U256::from(1024));
    }

    #[test]
    fn test_addmod() {
        // (10 + 10) % 8 = 4
        assert_eq!(addmod(U256::from(10), U256::from(10), U256::from(8)), U256::from(4));
    }

    #[test]
    fn test_mulmod() {
        // (10 * 10) % 8 = 4
        assert_eq!(mulmod(U256::from(10), U256::from(10), U256::from(8)), U256::from(4));
    }

    #[test]
    fn test_signextend_yul() {
        // signextend(0, 0xFF) → all ones (sign bit is 1)
        assert_eq!(signextend(U256::from(0), U256::from(0xFF)), U256::MAX);
        // signextend(0, 0x7F) → 0x7F (sign bit is 0)
        assert_eq!(signextend(U256::from(0), U256::from(0x7F)), U256::from(0x7F));
    }

    #[test]
    fn test_comparison_ops() {
        assert_eq!(lt(U256::from(1), U256::from(2)), U256::from(1));
        assert_eq!(gt(U256::from(2), U256::from(1)), U256::from(1));
        assert_eq!(eq(U256::from(5), U256::from(5)), U256::from(1));
        assert_eq!(iszero(U256::ZERO), U256::from(1));
        assert_eq!(iszero(U256::from(1)), U256::ZERO);
    }

    #[test]
    fn test_bitwise_ops() {
        assert_eq!(and(U256::from(0xFF), U256::from(0x0F)), U256::from(0x0F));
        assert_eq!(or(U256::from(0xF0), U256::from(0x0F)), U256::from(0xFF));
        assert_eq!(xor(U256::from(0xFF), U256::from(0x0F)), U256::from(0xF0));
    }

    #[test]
    fn test_shl_shr() {
        assert_eq!(shl(U256::from(8), U256::from(1)), U256::from(256));
        assert_eq!(shr(U256::from(8), U256::from(256)), U256::from(1));
    }

    #[test]
    fn test_sar_yul() {
        // sar(4, -256) = -16
        let neg256 = I256::try_from(-256i64).unwrap().into_raw();
        let result = I256::from_raw(sar(U256::from(4), neg256));
        assert_eq!(result, I256::try_from(-16i64).unwrap());
    }

    #[test]
    fn test_byte_op() {
        let val = U256::from(0xFF00u64);
        assert_eq!(byte(U256::from(30), val), U256::from(0xFF));
        assert_eq!(byte(U256::from(31), val), U256::ZERO);
    }

    #[test]
    fn test_memory_ops() {
        let mut mem = Memory::new();
        mstore(&mut mem, U256::from(0), U256::from(42));
        assert_eq!(mload(&mut mem, U256::from(0)), U256::from(42));
        // Memory starts at 0x80 (EVM free memory pointer init), mstore at 0 doesn't extend
        assert_eq!(msize(&mem), U256::from(0x80));
    }

    #[test]
    fn test_storage_ops() {
        let mut ctx = ExecCtx::new();
        sstore(&mut ctx, U256::from(0), U256::from(99)).unwrap();
        assert_eq!(sload(&ctx, U256::from(0)), U256::from(99));
    }

    #[test]
    fn test_keccak256_yul() {
        let mut ctx = ExecCtx::new();
        let mut mem = Memory::new();
        mstore(&mut mem, U256::from(0), U256::from(1));
        let hash = yul_keccak256(&mut ctx, &mut mem, U256::from(0), U256::from(32));
        assert_ne!(hash, U256::ZERO);
    }

    #[test]
    fn test_tstore_tload() {
        let mut ctx = ExecCtx::new();
        // Initially zero
        assert_eq!(tload(&ctx, U256::from(42)), U256::ZERO);
        // Store and load
        tstore(&mut ctx, U256::from(42), U256::from(999)).unwrap();
        assert_eq!(tload(&ctx, U256::from(42)), U256::from(999));
        // Different slot still zero
        assert_eq!(tload(&ctx, U256::from(43)), U256::ZERO);
    }

    #[test]
    fn test_tstore_per_address() {
        let mut ctx = ExecCtx::new();
        let addr1 = Address::from_slice(&[0x01; 20]);
        let addr2 = Address::from_slice(&[0x02; 20]);
        // Store as addr1
        ctx.this = addr1;
        tstore(&mut ctx, U256::from(0), U256::from(111)).unwrap();
        // Store as addr2
        ctx.this = addr2;
        tstore(&mut ctx, U256::from(0), U256::from(222)).unwrap();
        // Each address has its own transient storage
        ctx.this = addr1;
        assert_eq!(tload(&ctx, U256::from(0)), U256::from(111));
        ctx.this = addr2;
        assert_eq!(tload(&ctx, U256::from(0)), U256::from(222));
    }

    #[test]
    fn test_mcopy() {
        let mut mem = Memory::new();
        // Store value at offset 0
        mstore(&mut mem, U256::from(0), U256::from(0xDEADBEEF_u64));
        // Copy 32 bytes from offset 0 to offset 64
        mcopy(&mut mem, U256::from(64), U256::from(0), U256::from(32));
        assert_eq!(mload(&mut mem, U256::from(64)), U256::from(0xDEADBEEF_u64));
        // Original still intact
        assert_eq!(mload(&mut mem, U256::from(0)), U256::from(0xDEADBEEF_u64));
    }

    #[test]
    fn test_mcopy_zero_length() {
        let mut mem = Memory::new();
        mstore(&mut mem, U256::from(0), U256::from(42));
        // Zero-length copy should be a no-op
        mcopy(&mut mem, U256::from(32), U256::from(0), U256::ZERO);
        assert_eq!(mload(&mut mem, U256::from(0)), U256::from(42));
    }

    #[test]
    fn test_opcode_info() {
        assert_eq!(opcode_info("add"), Some((2, 1)));
        assert_eq!(opcode_info("mstore"), Some((2, 0)));
        assert_eq!(opcode_info("call"), Some((7, 1)));
        assert_eq!(opcode_info("nonexistent"), None);
    }

    #[test]
    fn test_balance() {
        let mut ctx = ExecCtx::new();
        let addr = Address::from_slice(&[0x01; 20]);
        let addr_u256 = U256::from_be_slice(addr.as_slice());
        // Initially zero
        assert_eq!(balance(&ctx, addr_u256), U256::ZERO);
        // Set balance and query
        ctx.set_balance(addr, U256::from(1_000_000));
        assert_eq!(balance(&ctx, addr_u256), U256::from(1_000_000));
    }

    #[test]
    fn test_gas_returns_remaining() {
        let ctx = ExecCtx::new();
        assert_eq!(gas(&ctx), U256::from(30_000_000u64));
    }

    #[test]
    fn test_selfdestruct_transfers_balance() {
        let mut ctx = ExecCtx::new();
        let contract = Address::from_slice(&[0x01; 20]);
        let beneficiary = Address::from_slice(&[0x02; 20]);
        ctx.this = contract;
        ctx.set_balance(contract, U256::from(500));
        let ben_u256 = U256::from_be_slice(beneficiary.as_slice());
        selfdestruct(&mut ctx, ben_u256).unwrap();
        assert_eq!(ctx.get_balance(contract), U256::ZERO);
        assert_eq!(ctx.get_balance(beneficiary), U256::from(500));
        assert!(ctx.destroyed.contains(&contract));
    }

    #[test]
    fn test_codesize_and_extcodesize() {
        let mut ctx = ExecCtx::new();
        let contract = Address::from_slice(&[0x01; 20]);
        ctx.this = contract;
        // No code initially
        assert_eq!(codesize(&ctx), U256::ZERO);
        // Deploy some bytecode
        ctx.deploy_code(contract, vec![0x60, 0x00, 0x60, 0x00, 0xf3]); // 5 bytes
        assert_eq!(codesize(&ctx), U256::from(5));
        // extcodesize for same address
        let addr_u256 = U256::from_be_slice(contract.as_slice());
        assert_eq!(extcodesize(&ctx, addr_u256), U256::from(5));
        // extcodesize for EOA
        let eoa = U256::from_be_slice(&[0x02; 20]);
        assert_eq!(extcodesize(&ctx, eoa), U256::ZERO);
    }

    #[test]
    fn test_codecopy_to_memory() {
        let mut ctx = ExecCtx::new();
        let mut mem = Memory::new();
        let contract = Address::from_slice(&[0x01; 20]);
        ctx.this = contract;
        ctx.deploy_code(contract, vec![0xAA, 0xBB, 0xCC, 0xDD]);
        // Copy 4 bytes to memory offset 0
        codecopy(&ctx, &mut mem, U256::from(0), U256::from(0), U256::from(4));
        // Read back: first 4 bytes of the 32-byte word
        let word = mload(&mut mem, U256::from(0));
        let bytes = word.to_be_bytes::<32>();
        assert_eq!(bytes[0], 0xAA);
        assert_eq!(bytes[1], 0xBB);
        assert_eq!(bytes[2], 0xCC);
        assert_eq!(bytes[3], 0xDD);
    }

    #[test]
    fn test_extcodehash() {
        let mut ctx = ExecCtx::new();
        let contract = Address::from_slice(&[0x01; 20]);
        let eoa = Address::from_slice(&[0x02; 20]);
        let nonexistent = Address::from_slice(&[0x03; 20]);
        // Contract with code
        ctx.deploy_code(contract, vec![0x60, 0x00]);
        let contract_hash = extcodehash(&ctx, U256::from_be_slice(contract.as_slice()));
        let expected = U256::from_be_bytes(keccak256(&[0x60, 0x00]).0);
        assert_eq!(contract_hash, expected);
        // EOA with balance (keccak256 of empty)
        ctx.set_balance(eoa, U256::from(1));
        let eoa_hash = extcodehash(&ctx, U256::from_be_slice(eoa.as_slice()));
        let empty_hash = U256::from_be_bytes(keccak256(&[]).0);
        assert_eq!(eoa_hash, empty_hash);
        // Non-existent account → 0
        assert_eq!(extcodehash(&ctx, U256::from_be_slice(nonexistent.as_slice())), U256::ZERO);
    }

    #[test]
    fn test_create_deterministic_address() {
        let mut ctx = ExecCtx::new();
        let sender = Address::from_slice(&[0x01; 20]);
        ctx.this = sender;
        ctx.set_balance(sender, U256::from(10_000));
        let mut mem = Memory::new();
        // Store init code in memory
        mstore(&mut mem, U256::from(0), U256::from(0x6000_6000_f3u64)); // simple init code
        let addr = create(&mut ctx, &mut mem, U256::from(100), U256::from(0), U256::from(32));
        // Should return a nonzero address
        assert_ne!(addr, U256::ZERO);
        // Balance should be transferred
        let new_addr = Address::from_slice(&addr.to_be_bytes::<32>()[12..]);
        assert_eq!(ctx.get_balance(new_addr), U256::from(100));
        // Code should be registered
        assert!(ctx.code_size(new_addr) > 0);
    }

    #[test]
    fn test_create2_deterministic_address() {
        let mut ctx = ExecCtx::new();
        let sender = Address::from_slice(&[0x01; 20]);
        ctx.this = sender;
        let mut mem = Memory::new();
        // Store init code
        mstore(&mut mem, U256::from(0), U256::from(0xFF));
        let salt = U256::from(42);
        let addr = create2(&mut ctx, &mut mem, U256::ZERO, U256::from(0), U256::from(32), salt);
        assert_ne!(addr, U256::ZERO);
        // Verify determinism: same inputs → same address
        let mut ctx2 = ExecCtx::new();
        ctx2.this = sender;
        let mut mem2 = Memory::new();
        mstore(&mut mem2, U256::from(0), U256::from(0xFF));
        let addr2 = create2(&mut ctx2, &mut mem2, U256::ZERO, U256::from(0), U256::from(32), salt);
        assert_eq!(addr, addr2);
        // Different salt → different address
        let addr3 = create2(&mut ctx2, &mut mem2, U256::ZERO, U256::from(0), U256::from(32), U256::from(99));
        assert_ne!(addr, addr3);
    }

    #[test]
    fn test_create_insufficient_balance() {
        let mut ctx = ExecCtx::new();
        let sender = Address::from_slice(&[0x01; 20]);
        ctx.this = sender;
        // No balance
        let mut mem = Memory::new();
        mstore(&mut mem, U256::from(0), U256::from(0xFF));
        let addr = create(&mut ctx, &mut mem, U256::from(100), U256::from(0), U256::from(32));
        assert_eq!(addr, U256::ZERO); // fails due to insufficient balance
    }

    #[test]
    fn test_extcodecopy() {
        let mut ctx = ExecCtx::new();
        let mut mem = Memory::new();
        let contract = Address::from_slice(&[0x01; 20]);
        ctx.deploy_code(contract, vec![0xAA, 0xBB, 0xCC, 0xDD, 0xEE]);
        let addr_u256 = U256::from_be_slice(contract.as_slice());
        // Copy 4 bytes from offset 1 to memory offset 0
        extcodecopy(&ctx, &mut mem, addr_u256, U256::from(0), U256::from(1), U256::from(4));
        let word = mload(&mut mem, U256::from(0));
        let bytes = word.to_be_bytes::<32>();
        assert_eq!(bytes[0], 0xBB);
        assert_eq!(bytes[1], 0xCC);
        assert_eq!(bytes[2], 0xDD);
        assert_eq!(bytes[3], 0xEE);
    }

    #[test]
    fn test_blockhash() {
        let mut ctx = ExecCtx::new();
        ctx.block.number = U256::from(1000);
        // In-range block (last 256): should return nonzero deterministic hash
        let hash = blockhash(&ctx, U256::from(999));
        assert_ne!(hash, U256::ZERO);
        // Same input → same output (deterministic)
        assert_eq!(hash, blockhash(&ctx, U256::from(999)));
        // Out of range (> 256 blocks ago): returns zero
        assert_eq!(blockhash(&ctx, U256::from(700)), U256::ZERO);
        // Future block: returns zero
        assert_eq!(blockhash(&ctx, U256::from(1000)), U256::ZERO);
        assert_eq!(blockhash(&ctx, U256::from(1001)), U256::ZERO);
    }

    #[test]
    fn test_blobhash_stub() {
        let ctx = ExecCtx::new();
        assert_eq!(blobhash(&ctx, U256::ZERO), U256::ZERO);
        assert_eq!(blobhash(&ctx, U256::from(42)), U256::ZERO);
    }

    #[test]
    fn test_blobbasefee() {
        let mut ctx = ExecCtx::new();
        ctx.block.blobbasefee = U256::from(12345);
        assert_eq!(blobbasefee(&ctx), U256::from(12345));
    }

    #[test]
    fn test_datasize_dataoffset_stubs() {
        assert_eq!(datasize(U256::from(0)), U256::ZERO);
        assert_eq!(dataoffset(U256::from(0)), U256::ZERO);
    }

    #[test]
    fn test_datacopy_stub() {
        let mut mem = Memory::new();
        // Store something first, then datacopy should zero-fill
        mstore(&mut mem, U256::from(0), U256::from(0xFFFF_u64));
        datacopy(&mut mem, U256::from(0), U256::from(0), U256::from(4));
        let word = mload(&mut mem, U256::from(0));
        let bytes = word.to_be_bytes::<32>();
        // First 4 bytes should be zeroed
        assert_eq!(bytes[0], 0);
        assert_eq!(bytes[1], 0);
        assert_eq!(bytes[2], 0);
        assert_eq!(bytes[3], 0);
    }

    #[test]
    fn test_opcode_info_new_opcodes() {
        assert_eq!(opcode_info("extcodecopy"), Some((4, 0)));
        assert_eq!(opcode_info("blockhash"), Some((1, 1)));
        assert_eq!(opcode_info("blobhash"), Some((1, 1)));
        assert_eq!(opcode_info("blobbasefee"), Some((0, 1)));
        assert_eq!(opcode_info("datasize"), Some((1, 1)));
        assert_eq!(opcode_info("dataoffset"), Some((1, 1)));
        assert_eq!(opcode_info("datacopy"), Some((3, 0)));
    }
}
