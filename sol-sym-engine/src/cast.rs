use alloy_primitives::{Address, U256, I256};
use crate::errors::{EngineResult, Revert};
use crate::value::{Value, mask_uint, mask_int};

/// Cast to unsigned int of target bits.
/// For FixedBytes → uint: Solidity right-shifts the left-aligned bytes to get the integer value.
/// e.g., bytes4(0x12345678) → uint32 = 0x12345678, → uint256 = 0x12345678 << 224.
pub fn cast_uint(v: &Value, target_bits: u16) -> EngineResult<Value> {
    let raw = match v {
        Value::FixedBytes { val, size } => {
            // FixedBytes is left-aligned: val = [0x12,0x34,0x56,0x78,0,...,0]
            // to_u256() gives 0x12345678 << 224 (full 32-byte big-endian interpretation).
            // For uint conversion, Solidity right-shifts by (32-size)*8 bits to extract
            // the numeric value, then truncates to target_bits.
            let full = U256::from_be_bytes::<32>(*val);
            let shift = (32 - *size as u32) * 8;
            full >> shift as usize
        }
        _ => v.to_u256(),
    };
    Ok(Value::Uint {
        bits: target_bits,
        val: mask_uint(raw, target_bits),
    })
}

/// Cast to signed int of target bits.
/// For FixedBytes → int: same right-shift as uint conversion, then sign-extend.
pub fn cast_int(v: &Value, target_bits: u16) -> EngineResult<Value> {
    let raw = match v {
        Value::FixedBytes { val, size } => {
            let full = U256::from_be_bytes::<32>(*val);
            let shift = (32 - *size as u32) * 8;
            full >> shift as usize
        }
        _ => v.to_u256(),
    };
    Ok(Value::Int {
        bits: target_bits,
        val: mask_int(I256::from_raw(raw), target_bits),
    })
}

/// Cast unsigned to signed (same bit width).
pub fn uint_to_int(v: &Value, bits: u16) -> EngineResult<Value> {
    let raw = v.to_u256();
    Ok(Value::Int {
        bits,
        val: mask_int(I256::from_raw(raw), bits),
    })
}

/// Cast signed to unsigned (same bit width).
pub fn int_to_uint(v: &Value, bits: u16) -> EngineResult<Value> {
    let raw = v.to_i256().into_raw();
    Ok(Value::Uint {
        bits,
        val: mask_uint(raw, bits),
    })
}

/// Cast uint160 ↔ address.
pub fn uint_to_address(v: &Value) -> EngineResult<Value> {
    let raw = v.to_u256();
    let bytes = raw.to_be_bytes::<32>();
    Ok(Value::Address(Address::from_slice(&bytes[12..])))
}

/// Cast address → uint160.
pub fn address_to_uint(v: &Value) -> EngineResult<Value> {
    match v {
        Value::Address(a) => Ok(Value::Uint {
            bits: 160,
            val: U256::from_be_slice(a.as_slice()),
        }),
        _ => Ok(Value::Uint {
            bits: 160,
            val: mask_uint(v.to_u256(), 160),
        }),
    }
}

/// Cast bytesN → uintN. Delegates to cast_uint which handles FixedBytes correctly.
pub fn fixed_bytes_to_uint(v: &Value, target_bits: u16) -> EngineResult<Value> {
    cast_uint(v, target_bits)
}

/// Cast uintN → bytesN.
pub fn uint_to_fixed_bytes(v: &Value, target_size: u8) -> EngineResult<Value> {
    let raw = v.to_u256();
    let bytes = raw.to_be_bytes::<32>();
    let mut val = [0u8; 32];
    // For bytesN, the value is left-aligned
    // uint → bytesN: shift left to fill high bytes
    let byte_count = target_size as usize;
    let src_start = 32 - byte_count;
    val[..byte_count].copy_from_slice(&bytes[src_start..]);
    Ok(Value::FixedBytes {
        size: target_size,
        val,
    })
}

/// Cast between fixed bytes sizes (truncate or zero-pad on the right).
pub fn cast_fixed_bytes(v: &Value, target_size: u8) -> EngineResult<Value> {
    match v {
        Value::FixedBytes { val, .. } => {
            let mut new_val = [0u8; 32];
            let copy_len = (target_size as usize).min(32);
            new_val[..copy_len].copy_from_slice(&val[..copy_len]);
            Ok(Value::FixedBytes {
                size: target_size,
                val: new_val,
            })
        }
        Value::Bytes(b) => {
            // Dynamic bytes → fixed bytesN: copy first N bytes (left-aligned)
            let mut new_val = [0u8; 32];
            let copy_len = (target_size as usize).min(b.len()).min(32);
            new_val[..copy_len].copy_from_slice(&b[..copy_len]);
            Ok(Value::FixedBytes {
                size: target_size,
                val: new_val,
            })
        }
        _ => {
            // From uint: treat as right-aligned → left-aligned
            uint_to_fixed_bytes(v, target_size)
        }
    }
}

/// Cast to bool.
pub fn cast_bool(v: &Value) -> EngineResult<Value> {
    Ok(Value::Bool(v.is_true()))
}

/// Cast enum to uint8.
pub fn enum_to_uint(v: &Value) -> EngineResult<Value> {
    match v {
        Value::Enum(e) => Ok(Value::Uint {
            bits: 8,
            val: U256::from(*e),
        }),
        _ => cast_uint(v, 8),
    }
}

/// Cast uint8 to enum (with bounds check).
pub fn uint_to_enum(v: &Value, max_members: u8) -> EngineResult<Value> {
    let raw = v.to_u256();
    if raw >= U256::from(max_members) {
        return Err(Revert::enum_out_of_range());
    }
    Ok(Value::Enum(raw.to::<u64>() as u8))
}

/// UDVT wrap (identity at runtime).
pub fn udvt_wrap(v: Value) -> Value {
    v
}

/// UDVT unwrap (identity at runtime).
pub fn udvt_unwrap(v: Value) -> Value {
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cast_uint_truncate() {
        let v = Value::uint(256, U256::from(0x1FF));
        let r = cast_uint(&v, 8).unwrap();
        assert_eq!(r.to_u256(), U256::from(0xFF));
    }

    #[test]
    fn test_cast_uint_widen() {
        let v = Value::uint(8, U256::from(0xFF));
        let r = cast_uint(&v, 256).unwrap();
        assert_eq!(r.to_u256(), U256::from(0xFF));
    }

    #[test]
    fn test_uint_to_int() {
        let v = Value::uint(8, U256::from(0xFF));
        let r = uint_to_int(&v, 8).unwrap();
        assert_eq!(r.to_i256(), I256::MINUS_ONE);
    }

    #[test]
    fn test_int_to_uint() {
        let v = Value::int(8, I256::MINUS_ONE);
        let r = int_to_uint(&v, 8).unwrap();
        assert_eq!(r.to_u256(), U256::from(0xFF));
    }

    #[test]
    fn test_address_roundtrip() {
        let addr = Address::from([0xAB; 20]);
        let v = Value::Address(addr);
        let as_uint = address_to_uint(&v).unwrap();
        let back = uint_to_address(&as_uint).unwrap();
        match back {
            Value::Address(a) => assert_eq!(a, addr),
            _ => panic!("expected address"),
        }
    }

    #[test]
    fn test_uint_to_enum_bounds() {
        let v = Value::uint(8, U256::from(5));
        assert!(uint_to_enum(&v, 3).is_err()); // out of range
        assert!(uint_to_enum(&v, 6).is_ok());
    }

    #[test]
    fn test_udvt_identity() {
        let v = Value::uint(128, U256::from(42));
        let wrapped = udvt_wrap(v.clone());
        let unwrapped = udvt_unwrap(wrapped);
        assert_eq!(unwrapped.to_u256(), U256::from(42));
    }

    // --- FixedBytes ↔ uint conversion tests ---

    #[test]
    fn test_bytes4_to_uint32() {
        // bytes4(0x12345678) → uint32 = 0x12345678
        let v = Value::fixed_bytes(4, &[0x12, 0x34, 0x56, 0x78]);
        let r = cast_uint(&v, 32).unwrap();
        assert_eq!(r.to_u256(), U256::from(0x12345678u64));
    }

    #[test]
    fn test_bytes4_to_uint256() {
        // bytes4(0x12345678) → uint256 = 0x12345678 (right-shifted value, same numeric)
        let v = Value::fixed_bytes(4, &[0x12, 0x34, 0x56, 0x78]);
        let r = cast_uint(&v, 256).unwrap();
        assert_eq!(r.to_u256(), U256::from(0x12345678u64));
    }

    #[test]
    fn test_bytes1_to_uint8() {
        // bytes1(0xAB) → uint8 = 0xAB
        let v = Value::fixed_bytes(1, &[0xAB]);
        let r = cast_uint(&v, 8).unwrap();
        assert_eq!(r.to_u256(), U256::from(0xABu64));
    }

    #[test]
    fn test_bytes32_to_uint256() {
        // bytes32(all 0xFF) → uint256 = U256::MAX
        let v = Value::fixed_bytes(32, &[0xFF; 32]);
        let r = cast_uint(&v, 256).unwrap();
        assert_eq!(r.to_u256(), U256::MAX);
    }

    #[test]
    fn test_uint32_to_bytes4_roundtrip() {
        // uint32(0x12345678) → bytes4 → uint32 should roundtrip
        let v = Value::uint(32, U256::from(0x12345678u64));
        let as_bytes = uint_to_fixed_bytes(&v, 4).unwrap();
        let back = cast_uint(&as_bytes, 32).unwrap();
        assert_eq!(back.to_u256(), U256::from(0x12345678u64));
    }

    #[test]
    fn test_bytes4_to_int32() {
        // bytes4(0xFF000000) → int32 = -16777216 (sign-extended)
        let v = Value::fixed_bytes(4, &[0xFF, 0x00, 0x00, 0x00]);
        let r = cast_int(&v, 32).unwrap();
        assert_eq!(r.to_i256(), I256::try_from(-16777216i64).unwrap());
    }
}
