use alloy_primitives::U256;
use crate::errors::{EngineResult, Revert};
use crate::keccak;
use crate::memory::Memory;
use crate::storage::Storage;
use crate::value::Value;

// --- Dynamic array in storage ---
// Layout: slot holds length, elements at keccak256(slot) + index

/// Get the length of a dynamic storage array.
pub fn storage_array_length(storage: &Storage, slot: U256) -> U256 {
    storage.sload(slot)
}

/// Compute the base slot for dynamic array elements.
pub fn storage_array_base(slot: U256) -> U256 {
    keccak::keccak256_u256(slot)
}

/// Get element at index from a dynamic storage array.
pub fn storage_array_get(storage: &Storage, slot: U256, index: U256) -> EngineResult<Value> {
    let len = storage_array_length(storage, slot);
    if index >= len {
        return Err(Revert::out_of_bounds());
    }
    let base = storage_array_base(slot);
    let elem_slot = base.wrapping_add(index);
    Ok(storage.load_value(elem_slot))
}

/// Set element at index in a dynamic storage array.
pub fn storage_array_set(
    storage: &mut Storage,
    slot: U256,
    index: U256,
    val: &Value,
) -> EngineResult<()> {
    let len = storage_array_length(storage, slot);
    if index >= len {
        return Err(Revert::out_of_bounds());
    }
    let base = storage_array_base(slot);
    let elem_slot = base.wrapping_add(index);
    storage.store_value(elem_slot, val);
    Ok(())
}

/// Push element to dynamic storage array.
pub fn storage_array_push(storage: &mut Storage, slot: U256, val: &Value) {
    let len = storage_array_length(storage, slot);
    let base = storage_array_base(slot);
    let elem_slot = base.wrapping_add(len);
    storage.store_value(elem_slot, val);
    // Increment length
    storage.sstore(slot, len.wrapping_add(U256::from(1)));
}

/// Pop element from dynamic storage array.
pub fn storage_array_pop(storage: &mut Storage, slot: U256) -> EngineResult<Value> {
    let len = storage_array_length(storage, slot);
    if len.is_zero() {
        return Err(Revert::pop_empty());
    }
    let new_len = len.wrapping_sub(U256::from(1));
    let base = storage_array_base(slot);
    let elem_slot = base.wrapping_add(new_len);
    let val = storage.load_value(elem_slot);
    // Clear element and decrement length
    storage.sstore(elem_slot, U256::ZERO);
    storage.sstore(slot, new_len);
    Ok(val)
}

// --- Fixed array in storage ---
// Layout: elements at slot, slot+1, slot+2, ...

/// Get element from fixed-size storage array.
pub fn fixed_array_get(storage: &Storage, base_slot: U256, index: U256, length: U256) -> EngineResult<Value> {
    if index >= length {
        return Err(Revert::out_of_bounds());
    }
    let elem_slot = base_slot.wrapping_add(index);
    Ok(storage.load_value(elem_slot))
}

/// Set element in fixed-size storage array.
pub fn fixed_array_set(
    storage: &mut Storage,
    base_slot: U256,
    index: U256,
    length: U256,
    val: &Value,
) -> EngineResult<()> {
    if index >= length {
        return Err(Revert::out_of_bounds());
    }
    let elem_slot = base_slot.wrapping_add(index);
    storage.store_value(elem_slot, val);
    Ok(())
}

// --- Memory array helpers ---

/// Get element from memory array (Vec<Value>).
pub fn memory_array_get(arr: &[Value], index: &Value) -> EngineResult<Value> {
    let i = index.to_u256();
    if i >= U256::from(arr.len()) {
        return Err(Revert::out_of_bounds());
    }
    let idx: usize = i.to::<u64>() as usize;
    Ok(arr[idx].clone())
}

/// Set element in memory array.
pub fn memory_array_set(arr: &mut Vec<Value>, index: &Value, val: Value) -> EngineResult<()> {
    let i = index.to_u256();
    if i >= U256::from(arr.len()) {
        return Err(Revert::out_of_bounds());
    }
    let idx: usize = i.to::<u64>() as usize;
    arr[idx] = val;
    Ok(())
}

/// Push to memory array.
pub fn memory_array_push(arr: &mut Vec<Value>, val: Value) {
    arr.push(val);
}

/// Pop from memory array.
pub fn memory_array_pop(arr: &mut Vec<Value>) -> EngineResult<Value> {
    arr.pop().ok_or_else(Revert::pop_empty)
}

/// Memory array length.
pub fn memory_array_length(arr: &[Value]) -> Value {
    Value::Uint {
        bits: 256,
        val: U256::from(arr.len()),
    }
}

// --- Value-level array helpers (operate on Value::Array directly) ---

/// Get element from a Value::Array by index.
/// When `arr` is a `Value::Uint` (non-zero memory pointer), reads the element
/// from EVM memory at `ptr + 32 + index * 32` (skipping the length word).
pub fn value_array_get(arr: &Value, index: &Value, mem: &mut Memory) -> EngineResult<Value> {
    match arr {
        Value::Array(a) => memory_array_get(a, index),
        Value::Bytes(b) => {
            let i = index.to_u256();
            if i >= U256::from(b.len()) {
                return Err(Revert::out_of_bounds());
            }
            let idx = i.to::<u64>() as usize;
            Ok(Value::Uint { bits: 8, val: U256::from(b[idx]) })
        }
        Value::String(s) => {
            let bytes = s.as_bytes();
            let i = index.to_u256();
            if i >= U256::from(bytes.len()) {
                return Err(Revert::out_of_bounds());
            }
            let idx = i.to::<u64>() as usize;
            // String indexing returns bytes1 in Solidity (same as bytes indexing)
            let mut val = [0u8; 32];
            val[0] = bytes[idx];
            Ok(Value::FixedBytes { size: 1, val })
        }
        Value::Uint { val, .. } if !val.is_zero() => {
            let i = index.to_u256();
            let len = mem.mload(*val);
            if i >= len {
                return Err(Revert::out_of_bounds());
            }
            let elem_ptr = *val + U256::from(32) + i * U256::from(32);
            Ok(Value::uint(256, mem.mload(elem_ptr)))
        }
        Value::Default => Err(Revert::out_of_bounds()),
        _ => Ok(Value::Default),
    }
}

/// Set element in a Value::Array or Value::Bytes by index.
/// When `arr` is a `Value::Uint` (non-zero memory pointer), writes the element
/// to EVM memory at `ptr + 32 + index * 32` (skipping the length word).
pub fn value_array_set(arr: &mut Value, index: &Value, val: Value, mem: &mut Memory) -> EngineResult<()> {
    match arr {
        Value::Array(ref mut a) => memory_array_set(a, index, val),
        Value::Bytes(ref mut b) => {
            let i = index.to_u256();
            if i >= U256::from(b.len()) {
                return Err(Revert::out_of_bounds());
            }
            let idx = i.to::<u64>() as usize;
            // Convert the value to a single byte
            b[idx] = match &val {
                Value::Uint { val: v, .. } => v.to::<u64>() as u8,
                Value::String(s) => s.as_bytes().first().copied().unwrap_or(0),
                Value::FixedBytes { val: v, .. } => v[0],
                _ => val.to_u256().to::<u64>() as u8,
            };
            Ok(())
        }
        Value::Uint { val: ptr, .. } if !ptr.is_zero() => {
            let i = index.to_u256();
            let len = mem.mload(*ptr);
            if i >= len {
                return Err(Revert::out_of_bounds());
            }
            let elem_ptr = *ptr + U256::from(32) + i * U256::from(32);
            mem.mstore(elem_ptr, val.to_u256());
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Push element to a Value::Array. Returns the index of the pushed element.
pub fn value_array_push(arr: &mut Value, val: Value) -> usize {
    if matches!(arr, Value::Default) {
        *arr = Value::Array(Vec::new());
    }
    if let Value::Array(ref mut a) = arr {
        let idx = a.len();
        memory_array_push(a, val);
        idx
    } else {
        0
    }
}

/// Push element to a Value::Array and return a clone of the pushed element.
/// Used for Solidity's zero-arg `arr.push()` which returns a storage reference.
pub fn value_array_push_default(arr: &mut Value) -> Value {
    if matches!(arr, Value::Default) {
        *arr = Value::Array(Vec::new());
    }
    if let Value::Array(ref mut a) = arr {
        a.push(Value::Default);
        a.last().cloned().unwrap_or(Value::Default)
    } else {
        Value::Default
    }
}

/// Pop element from a Value::Array.
pub fn value_array_pop(arr: &mut Value) -> EngineResult<Value> {
    if let Value::Array(ref mut a) = arr {
        memory_array_pop(a)
    } else {
        Err(Revert::pop_empty())
    }
}

/// Full synchronize a Value::Array to EVM storage.
/// Writes ALL elements + length. Use targeted sync functions when possible.
pub fn sync_array_to_storage(ctx: &mut crate::context::ExecCtx, arr: &Value, slot: U256) -> EngineResult<()> {
    if let Value::Array(elems) = arr {
        let base = keccak::keccak256_u256(slot);
        for (i, elem) in elems.iter().enumerate() {
            ctx.sstore(base + U256::from(i), elem.to_u256())?;
        }
        ctx.sstore(slot, U256::from(elems.len()))?;
    }
    Ok(())
}

/// Sync after push: update the length AND write the newly pushed element to storage.
/// Struct elements are skipped (they span multiple slots and need reconcile).
/// Only the LAST element is written — existing elements are NOT overwritten,
/// preserving any sstore modifications (e.g., from _sift_up swaps).
pub fn sync_push_to_storage(ctx: &mut crate::context::ExecCtx, arr: &Value, slot: U256) -> EngineResult<()> {
    if let Value::Array(elems) = arr {
        let new_len = elems.len();
        ctx.sstore(slot, U256::from(new_len))?;
        if new_len > 0 {
            let last_elem = &elems[new_len - 1];
            // Only write primitive (single-slot) elements.
            // Struct elements span multiple slots; reconcile handles them.
            if !matches!(last_elem, Value::Struct(_)) {
                let base = keccak::keccak256_u256(slot);
                ctx.sstore(base + U256::from(new_len - 1), last_elem.to_u256())?;
            }
        }
    }
    Ok(())
}

/// Sync after pop: update ONLY the storage length.
/// Element positions are NOT overwritten, preserving sstore modifications
/// (e.g., from _swap / _sift_down that ran before the pop).
pub fn sync_pop_to_storage(ctx: &mut crate::context::ExecCtx, arr: &Value, slot: U256) -> EngineResult<()> {
    if let Value::Array(elems) = arr {
        ctx.sstore(slot, U256::from(elems.len()))?;
    }
    Ok(())
}

/// Reverse sync: read array data from storage back into a Value::Array.
/// This ensures the Value::Array reflects any changes made via sstore (e.g., swaps).
pub fn sync_storage_to_array(ctx: &crate::context::ExecCtx, arr: &mut Value, slot: U256) {
    let len = ctx.sload(slot);
    if len.is_zero() {
        *arr = Value::Array(Vec::new());
        return;
    }
    let n = len.to::<u64>() as usize;
    let base = keccak::keccak256_u256(slot);
    let mut elems = Vec::with_capacity(n);
    for i in 0..n {
        elems.push(Value::uint(256, ctx.sload(base + U256::from(i))));
    }
    *arr = Value::Array(elems);
}

/// Get length of a Value::Array.
pub fn value_array_length(arr: &Value) -> Value {
    match arr {
        Value::Array(a) => memory_array_length(a),
        Value::Bytes(b) => Value::Uint { bits: 256, val: U256::from(b.len()) },
        Value::String(s) => Value::Uint { bits: 256, val: U256::from(s.len()) },
        _ => Value::Uint { bits: 256, val: U256::ZERO },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_storage_array_push_pop() {
        let mut storage = Storage::new();
        let slot = U256::from(10);

        // Push 3 elements
        storage_array_push(&mut storage, slot, &Value::uint(256, U256::from(100)));
        storage_array_push(&mut storage, slot, &Value::uint(256, U256::from(200)));
        storage_array_push(&mut storage, slot, &Value::uint(256, U256::from(300)));

        assert_eq!(storage_array_length(&storage, slot), U256::from(3));

        // Get elements
        assert_eq!(
            storage_array_get(&storage, slot, U256::from(0))
                .unwrap()
                .to_u256(),
            U256::from(100)
        );
        assert_eq!(
            storage_array_get(&storage, slot, U256::from(2))
                .unwrap()
                .to_u256(),
            U256::from(300)
        );

        // Out of bounds
        assert!(storage_array_get(&storage, slot, U256::from(3)).is_err());

        // Pop
        let popped = storage_array_pop(&mut storage, slot).unwrap();
        assert_eq!(popped.to_u256(), U256::from(300));
        assert_eq!(storage_array_length(&storage, slot), U256::from(2));
    }

    #[test]
    fn test_storage_array_pop_empty() {
        let mut storage = Storage::new();
        assert!(storage_array_pop(&mut storage, U256::from(0)).is_err());
    }

    #[test]
    fn test_memory_array() {
        let mut arr: Vec<Value> = Vec::new();
        memory_array_push(&mut arr, Value::uint(256, U256::from(10)));
        memory_array_push(&mut arr, Value::uint(256, U256::from(20)));

        assert_eq!(
            memory_array_get(&arr, &Value::uint(256, U256::from(0)))
                .unwrap()
                .to_u256(),
            U256::from(10)
        );

        memory_array_set(&mut arr, &Value::uint(256, U256::from(1)), Value::uint(256, U256::from(99))).unwrap();
        assert_eq!(
            memory_array_get(&arr, &Value::uint(256, U256::from(1)))
                .unwrap()
                .to_u256(),
            U256::from(99)
        );

        // Out of bounds
        assert!(memory_array_get(&arr, &Value::uint(256, U256::from(5))).is_err());
    }

    #[test]
    fn test_value_array_get_set() {
        let mut mem = Memory::new();
        let mut arr = Value::Array(vec![
            Value::uint(256, U256::from(10)),
            Value::uint(256, U256::from(20)),
        ]);
        assert_eq!(
            value_array_get(&arr, &Value::uint(256, U256::from(0)), &mut mem).unwrap().to_u256(),
            U256::from(10)
        );
        value_array_set(&mut arr, &Value::uint(256, U256::from(1)), Value::uint(256, U256::from(99)), &mut mem).unwrap();
        assert_eq!(
            value_array_get(&arr, &Value::uint(256, U256::from(1)), &mut mem).unwrap().to_u256(),
            U256::from(99)
        );
    }

    #[test]
    fn test_value_array_push_pop() {
        let mut arr = Value::Array(Vec::new());
        value_array_push(&mut arr, Value::uint(256, U256::from(42)));
        assert_eq!(value_array_length(&arr).to_u256(), U256::from(1));
        let popped = value_array_pop(&mut arr).unwrap();
        assert_eq!(popped.to_u256(), U256::from(42));
        assert_eq!(value_array_length(&arr).to_u256(), U256::ZERO);
    }

    #[test]
    fn test_value_array_get_set_memory_pointer() {
        let mut mem = Memory::new();
        // Simulate a memory array at pointer 0x100:
        // mem[0x100] = length (3)
        // mem[0x120] = element 0 (100)
        // mem[0x140] = element 1 (200)
        // mem[0x160] = element 2 (300)
        let ptr = U256::from(0x100);
        mem.mstore(ptr, U256::from(3)); // length
        mem.mstore(ptr + U256::from(32), U256::from(100));
        mem.mstore(ptr + U256::from(64), U256::from(200));
        mem.mstore(ptr + U256::from(96), U256::from(300));

        let arr = Value::uint(256, ptr);

        // Read elements
        assert_eq!(
            value_array_get(&arr, &Value::uint(256, U256::from(0)), &mut mem).unwrap().to_u256(),
            U256::from(100)
        );
        assert_eq!(
            value_array_get(&arr, &Value::uint(256, U256::from(2)), &mut mem).unwrap().to_u256(),
            U256::from(300)
        );

        // Out of bounds
        assert!(value_array_get(&arr, &Value::uint(256, U256::from(3)), &mut mem).is_err());

        // Write element
        let mut arr_mut = arr.clone();
        value_array_set(&mut arr_mut, &Value::uint(256, U256::from(1)), Value::uint(256, U256::from(999)), &mut mem).unwrap();
        assert_eq!(
            value_array_get(&arr, &Value::uint(256, U256::from(1)), &mut mem).unwrap().to_u256(),
            U256::from(999)
        );

        // Out of bounds write
        assert!(value_array_set(&mut arr_mut, &Value::uint(256, U256::from(3)), Value::uint(256, U256::from(0)), &mut mem).is_err());
    }
}
