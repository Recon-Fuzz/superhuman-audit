use alloy_primitives::{U256, I256};
use crate::value::{Value, mask_uint};

/// Bitwise AND.
pub fn and(a: &Value, b: &Value, bits: u16) -> Value {
    let result = a.to_u256() & b.to_u256();
    Value::Uint {
        bits,
        val: mask_uint(result, bits),
    }
}

/// Bitwise OR.
pub fn or(a: &Value, b: &Value, bits: u16) -> Value {
    let result = a.to_u256() | b.to_u256();
    Value::Uint {
        bits,
        val: mask_uint(result, bits),
    }
}

/// Bitwise XOR.
pub fn xor(a: &Value, b: &Value, bits: u16) -> Value {
    let result = a.to_u256() ^ b.to_u256();
    Value::Uint {
        bits,
        val: mask_uint(result, bits),
    }
}

/// Bitwise NOT (complement within bit width).
pub fn not(a: &Value, bits: u16) -> Value {
    let result = !a.to_u256();
    Value::Uint {
        bits,
        val: mask_uint(result, bits),
    }
}

/// Shift left: a << b
pub fn shl(a: &Value, b: &Value, bits: u16) -> Value {
    let shift = b.to_u256();
    if shift >= U256::from(bits) {
        return Value::Uint {
            bits,
            val: U256::ZERO,
        };
    }
    let shift_amount: usize = shift.to::<u64>() as usize;
    let result = a.to_u256() << shift_amount;
    Value::Uint {
        bits,
        val: mask_uint(result, bits),
    }
}

/// Shift right (logical for unsigned): a >> b
pub fn shr(a: &Value, b: &Value, bits: u16) -> Value {
    let shift = b.to_u256();
    if shift >= U256::from(bits) {
        return Value::Uint {
            bits,
            val: U256::ZERO,
        };
    }
    let shift_amount: usize = shift.to::<u64>() as usize;
    let result = a.to_u256() >> shift_amount;
    Value::Uint {
        bits,
        val: mask_uint(result, bits),
    }
}

/// Arithmetic shift right (for signed): a >> b (sign-extending)
pub fn sar(a: &Value, b: &Value, bits: u16) -> Value {
    let shift = b.to_u256();
    let val = a.to_i256();
    if shift >= U256::from(bits) {
        // All bits shifted out: result is 0 (positive) or -1 (negative)
        return if val.is_negative() {
            Value::Int {
                bits,
                val: I256::MINUS_ONE,
            }
        } else {
            Value::Int {
                bits,
                val: I256::ZERO,
            }
        };
    }
    let shift_amount: usize = shift.to::<u64>() as usize;
    // I256 arithmetic shift right: manually implement sign-extending shift
    let raw = val.into_raw();
    let shifted = raw >> shift_amount;
    if val.is_negative() {
        // Fill high bits with 1s for sign extension
        let fill = U256::MAX << (256 - shift_amount);
        let result = I256::from_raw(shifted | fill);
        Value::Int {
            bits,
            val: crate::value::mask_int(result, bits),
        }
    } else {
        Value::Int {
            bits,
            val: crate::value::mask_int(I256::from_raw(shifted), bits),
        }
    }
}

/// Extract single byte: byte(i, x) — returns the i-th byte (big-endian) from x.
pub fn byte_op(index: &Value, x: &Value) -> Value {
    let i = index.to_u256();
    if i >= U256::from(32) {
        return Value::Uint {
            bits: 256,
            val: U256::ZERO,
        };
    }
    let i_usize: usize = i.to::<u64>() as usize;
    let x_bytes = x.to_u256().to_be_bytes::<32>();
    Value::Uint {
        bits: 256,
        val: U256::from(x_bytes[i_usize]),
    }
}

/// Sign extend: signextend(b, x) — sign extend x from (b+1)*8 bits
pub fn signextend(b: &Value, x: &Value) -> Value {
    let b_val = b.to_u256();
    if b_val >= U256::from(31) {
        // No extension needed for 256-bit
        return Value::Uint {
            bits: 256,
            val: x.to_u256(),
        };
    }
    let byte_pos: usize = b_val.to::<u64>() as usize;
    let bit_pos = byte_pos * 8 + 7;
    let x_val = x.to_u256();
    let sign_bit = (x_val >> bit_pos) & U256::from(1);
    if sign_bit != U256::ZERO {
        // Negative: set all high bits
        let mask = U256::MAX << (bit_pos + 1);
        Value::Uint {
            bits: 256,
            val: x_val | mask,
        }
    } else {
        // Positive: clear all high bits
        let mask = (U256::from(1) << (bit_pos + 1)) - U256::from(1);
        Value::Uint {
            bits: 256,
            val: x_val & mask,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_and() {
        let a = Value::uint(256, U256::from(0xFF));
        let b = Value::uint(256, U256::from(0x0F));
        assert_eq!(and(&a, &b, 256).to_u256(), U256::from(0x0F));
    }

    #[test]
    fn test_or() {
        let a = Value::uint(256, U256::from(0xF0));
        let b = Value::uint(256, U256::from(0x0F));
        assert_eq!(or(&a, &b, 256).to_u256(), U256::from(0xFF));
    }

    #[test]
    fn test_xor() {
        let a = Value::uint(256, U256::from(0xFF));
        let b = Value::uint(256, U256::from(0x0F));
        assert_eq!(xor(&a, &b, 256).to_u256(), U256::from(0xF0));
    }

    #[test]
    fn test_not_uint8() {
        let a = Value::uint(8, U256::from(0));
        assert_eq!(not(&a, 8).to_u256(), U256::from(255));
    }

    #[test]
    fn test_shl() {
        let a = Value::uint(256, U256::from(1));
        let b = Value::uint(256, U256::from(8));
        assert_eq!(shl(&a, &b, 256).to_u256(), U256::from(256));
    }

    #[test]
    fn test_shr() {
        let a = Value::uint(256, U256::from(256));
        let b = Value::uint(256, U256::from(8));
        assert_eq!(shr(&a, &b, 256).to_u256(), U256::from(1));
    }

    #[test]
    fn test_sar_negative() {
        let a = Value::int(256, I256::try_from(-256i64).unwrap());
        let b = Value::uint(256, U256::from(4));
        let r = sar(&a, &b, 256);
        assert_eq!(r.to_i256(), I256::try_from(-16i64).unwrap());
    }

    #[test]
    fn test_byte_op() {
        let x = Value::uint(256, U256::from(0xFF00u64));
        // byte 30 of 0xFF00 (big-endian: last 2 bytes are FF 00)
        let r = byte_op(&Value::uint(256, U256::from(30)), &x);
        assert_eq!(r.to_u256(), U256::from(0xFF));
    }

    #[test]
    fn test_signextend() {
        // signextend(0, 0xFF) — extend from 8 bits: 0xFF has sign bit set → all ones
        let r = signextend(
            &Value::uint(256, U256::from(0)),
            &Value::uint(256, U256::from(0xFF)),
        );
        assert_eq!(r.to_u256(), U256::MAX);

        // signextend(0, 0x7F) — extend from 8 bits: positive → stays
        let r2 = signextend(
            &Value::uint(256, U256::from(0)),
            &Value::uint(256, U256::from(0x7F)),
        );
        assert_eq!(r2.to_u256(), U256::from(0x7F));
    }
}
