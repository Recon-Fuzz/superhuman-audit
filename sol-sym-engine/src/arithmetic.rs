use alloy_primitives::{U256, I256};
use crate::context::{ExecCtx, ArithMode};
use crate::errors::{EngineResult, Revert};
use crate::value::{Value, mask_uint, mask_int};

// --- Unsigned helpers ---

fn uint_max(bits: u16) -> U256 {
    if bits >= 256 {
        U256::MAX
    } else {
        (U256::from(1) << bits) - U256::from(1)
    }
}

fn int_min(bits: u16) -> I256 {
    if bits >= 256 {
        I256::MIN
    } else {
        // -(2^(bits-1))
        let raw = U256::from(1) << (bits - 1);
        I256::from_raw(U256::ZERO.wrapping_sub(raw))
    }
}

/// Check if a U256 value fits in the given unsigned bit width.
fn uint_in_range(val: U256, bits: u16) -> bool {
    val <= uint_max(bits)
}

// --- Core arithmetic operations ---

/// Addition: a + b
pub fn add(ctx: &ExecCtx, a: &Value, b: &Value, bits: u16, signed: bool) -> EngineResult<Value> {
    if signed {
        let av = a.to_i256();
        let bv = b.to_i256();
        // Wrapping add on raw bits, then mask to target bit width
        let raw = av.into_raw().wrapping_add(bv.into_raw());
        let result = mask_int(I256::from_raw(raw), bits);
        // Overflow: same-sign operands but result has different sign
        if ctx.arith_mode == ArithMode::Checked {
            let a_neg = av.is_negative();
            let b_neg = bv.is_negative();
            let r_neg = result.is_negative();
            if (!a_neg && !b_neg && r_neg) || (a_neg && b_neg && !r_neg) {
                return Err(Revert::overflow());
            }
        }
        Ok(Value::Int { bits, val: result })
    } else {
        let av = a.to_u256();
        let bv = b.to_u256();
        let result = av.wrapping_add(bv);
        let masked = mask_uint(result, bits);
        // Overflow: a + b > max for the target bit width
        if ctx.arith_mode == ArithMode::Checked {
            let max = uint_max(bits);
            if av > max.wrapping_sub(bv) {
                return Err(Revert::overflow());
            }
        }
        Ok(Value::Uint { bits, val: masked })
    }
}

/// Subtraction: a - b
pub fn sub(ctx: &ExecCtx, a: &Value, b: &Value, bits: u16, signed: bool) -> EngineResult<Value> {
    if signed {
        let av = a.to_i256();
        let bv = b.to_i256();
        let raw = av.into_raw().wrapping_sub(bv.into_raw());
        let result = mask_int(I256::from_raw(raw), bits);
        if ctx.arith_mode == ArithMode::Checked {
            let a_neg = av.is_negative();
            let b_neg = bv.is_negative();
            let r_neg = result.is_negative();
            // Overflow: a>=0, b<0, result<0 (positive - negative = should be positive)
            // Underflow: a<0, b>=0, result>=0 (negative - positive = should be negative)
            if (!a_neg && b_neg && r_neg) || (a_neg && !b_neg && !r_neg) {
                return Err(Revert::overflow());
            }
        }
        Ok(Value::Int { bits, val: result })
    } else {
        let av = a.to_u256();
        let bv = b.to_u256();
        if ctx.arith_mode == ArithMode::Checked && bv > av {
            return Err(Revert::overflow());
        }
        let result = mask_uint(av.wrapping_sub(bv), bits);
        Ok(Value::Uint { bits, val: result })
    }
}

/// Multiplication: a * b
pub fn mul(ctx: &ExecCtx, a: &Value, b: &Value, bits: u16, signed: bool) -> EngineResult<Value> {
    if signed {
        let av = a.to_i256();
        let bv = b.to_i256();
        if ctx.arith_mode == ArithMode::Checked && !bv.is_zero() {
            // Special cases: int_min * -1 overflows
            if av == int_min(bits) && bv == I256::MINUS_ONE {
                return Err(Revert::overflow());
            }
            if bv == int_min(bits) && av == I256::MINUS_ONE {
                return Err(Revert::overflow());
            }
            // General overflow check: compute full-width product using I256,
            // then verify result / b == a BEFORE masking to bit width.
            // This catches cases like int8(64) * int8(4) = 256 which would
            // mask back to 0 and incorrectly pass range checks.
            let raw = av.into_raw().wrapping_mul(bv.into_raw());
            let full_result = I256::from_raw(raw);
            // Verify: full_result / bv == av (standard Solidity overflow check)
            let check = full_result.wrapping_div(bv);
            if check != av {
                return Err(Revert::overflow());
            }
            // Also check that the result fits in the target bit width
            let result = mask_int(full_result, bits);
            if result != full_result {
                return Err(Revert::overflow());
            }
            return Ok(Value::Int { bits, val: result });
        }
        let raw = av.into_raw().wrapping_mul(bv.into_raw());
        let result = mask_int(I256::from_raw(raw), bits);
        Ok(Value::Int { bits, val: result })
    } else {
        let av = a.to_u256();
        let bv = b.to_u256();
        let result = av.wrapping_mul(bv);
        let masked = mask_uint(result, bits);
        if ctx.arith_mode == ArithMode::Checked {
            // Check: if b != 0 and result / b != a
            if !bv.is_zero() && masked.wrapping_div(bv) != av {
                return Err(Revert::overflow());
            }
            if !uint_in_range(result, bits) {
                return Err(Revert::overflow());
            }
        }
        Ok(Value::Uint { bits, val: masked })
    }
}

/// Division: a / b (reverts on div by zero always, even unchecked)
pub fn div(ctx: &ExecCtx, a: &Value, b: &Value, bits: u16, signed: bool) -> EngineResult<Value> {
    if signed {
        let av = a.to_i256();
        let bv = b.to_i256();
        if bv.is_zero() {
            return Err(Revert::div_by_zero());
        }
        // int_min / -1 overflows in checked mode
        if ctx.arith_mode == ArithMode::Checked && av == int_min(bits) && bv == I256::MINUS_ONE {
            return Err(Revert::overflow());
        }
        // In unchecked, int_min / -1 wraps to int_min (EVM behavior)
        if av == int_min(bits) && bv == I256::MINUS_ONE {
            return Ok(Value::Int {
                bits,
                val: int_min(bits),
            });
        }
        let result = av.wrapping_div(bv);
        Ok(Value::Int {
            bits,
            val: mask_int(result, bits),
        })
    } else {
        let bv = b.to_u256();
        if bv.is_zero() {
            return Err(Revert::div_by_zero());
        }
        let av = a.to_u256();
        let result = av / bv;
        Ok(Value::Uint {
            bits,
            val: mask_uint(result, bits),
        })
    }
}

/// Modulo: a % b (reverts on mod by zero always)
pub fn modulo(
    _ctx: &ExecCtx,
    a: &Value,
    b: &Value,
    bits: u16,
    signed: bool,
) -> EngineResult<Value> {
    if signed {
        let av = a.to_i256();
        let bv = b.to_i256();
        if bv.is_zero() {
            return Err(Revert::div_by_zero());
        }
        let result = av.wrapping_rem(bv);
        Ok(Value::Int {
            bits,
            val: mask_int(result, bits),
        })
    } else {
        let bv = b.to_u256();
        if bv.is_zero() {
            return Err(Revert::div_by_zero());
        }
        let av = a.to_u256();
        let result = av % bv;
        Ok(Value::Uint {
            bits,
            val: mask_uint(result, bits),
        })
    }
}

/// Exponentiation: a ** b
pub fn exp(ctx: &ExecCtx, a: &Value, b: &Value, bits: u16, signed: bool) -> EngineResult<Value> {
    if signed {
        // Signed exponentiation: base^exp
        let base = a.to_i256();
        let exp_val = b.to_u256(); // exponent is always unsigned in Solidity

        if exp_val.is_zero() {
            return Ok(Value::Int {
                bits,
                val: I256::try_from(1i64).unwrap(),
            });
        }
        if base.is_zero() {
            return Ok(Value::Int {
                bits,
                val: I256::ZERO,
            });
        }

        // Iterative exponentiation with overflow checking
        let mut result = I256::try_from(1i64).unwrap();
        let mut b_remaining = exp_val;
        let mut current_base = base;

        while !b_remaining.is_zero() {
            if b_remaining & U256::from(1) != U256::ZERO {
                let raw = result.into_raw().wrapping_mul(current_base.into_raw());
                let full_result = I256::from_raw(raw);
                if ctx.arith_mode == ArithMode::Checked {
                    // Check overflow BEFORE masking: full_result / base must equal prev result
                    if !current_base.is_zero() {
                        let check = full_result.wrapping_div(current_base);
                        if check != result {
                            return Err(Revert::overflow());
                        }
                    }
                    let masked = mask_int(full_result, bits);
                    if masked != full_result {
                        return Err(Revert::overflow());
                    }
                    result = masked;
                } else {
                    result = mask_int(full_result, bits);
                }
            }
            b_remaining >>= 1;
            if !b_remaining.is_zero() {
                let raw = current_base
                    .into_raw()
                    .wrapping_mul(current_base.into_raw());
                let full_sq = I256::from_raw(raw);
                if ctx.arith_mode == ArithMode::Checked {
                    if !current_base.is_zero() {
                        let check = full_sq.wrapping_div(current_base);
                        if check != current_base {
                            return Err(Revert::overflow());
                        }
                    }
                    let masked = mask_int(full_sq, bits);
                    if masked != full_sq {
                        return Err(Revert::overflow());
                    }
                    current_base = masked;
                } else {
                    current_base = mask_int(full_sq, bits);
                }
            }
        }

        Ok(Value::Int { bits, val: result })
    } else {
        let base = a.to_u256();
        let exp_val = b.to_u256();

        if exp_val.is_zero() {
            return Ok(Value::Uint {
                bits,
                val: U256::from(1),
            });
        }
        if base.is_zero() {
            return Ok(Value::Uint {
                bits,
                val: U256::ZERO,
            });
        }

        let max = uint_max(bits);
        let mut result = U256::from(1);
        let mut b_remaining = exp_val;
        let mut current_base = base;

        while !b_remaining.is_zero() {
            if b_remaining & U256::from(1) != U256::ZERO {
                if ctx.arith_mode == ArithMode::Checked {
                    // Check overflow BEFORE masking: unmasked mul result / base != prev
                    let unmasked = result.wrapping_mul(current_base);
                    if !current_base.is_zero() && unmasked / current_base != result {
                        return Err(Revert::overflow());
                    }
                    result = mask_uint(unmasked, bits);
                    if result > max {
                        return Err(Revert::overflow());
                    }
                } else {
                    result = mask_uint(result.wrapping_mul(current_base), bits);
                }
            }
            b_remaining >>= 1;
            if !b_remaining.is_zero() {
                if ctx.arith_mode == ArithMode::Checked {
                    let unmasked = current_base.wrapping_mul(current_base);
                    if !current_base.is_zero() && unmasked / current_base != current_base {
                        return Err(Revert::overflow());
                    }
                    current_base = mask_uint(unmasked, bits);
                } else {
                    current_base = mask_uint(current_base.wrapping_mul(current_base), bits);
                }
            }
        }

        Ok(Value::Uint { bits, val: result })
    }
}

/// Unary negation: -a
pub fn neg(ctx: &ExecCtx, a: &Value, bits: u16) -> EngineResult<Value> {
    let av = a.to_i256();
    if ctx.arith_mode == ArithMode::Checked && av == int_min(bits) {
        return Err(Revert::overflow());
    }
    let result = I256::from_raw(U256::ZERO.wrapping_sub(av.into_raw()));
    Ok(Value::Int {
        bits,
        val: mask_int(result, bits),
    })
}

/// Increment: ++a (pre) or a++ (post) — returns new value
pub fn increment(
    ctx: &ExecCtx,
    a: &Value,
    bits: u16,
    signed: bool,
) -> EngineResult<Value> {
    let one = if signed {
        Value::Int {
            bits,
            val: I256::try_from(1i64).unwrap(),
        }
    } else {
        Value::Uint {
            bits,
            val: U256::from(1),
        }
    };
    add(ctx, a, &one, bits, signed)
}

/// Decrement: --a or a--
pub fn decrement(
    ctx: &ExecCtx,
    a: &Value,
    bits: u16,
    signed: bool,
) -> EngineResult<Value> {
    let one = if signed {
        Value::Int {
            bits,
            val: I256::try_from(1i64).unwrap(),
        }
    } else {
        Value::Uint {
            bits,
            val: U256::from(1),
        }
    };
    sub(ctx, a, &one, bits, signed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checked() -> ExecCtx {
        ExecCtx::checked()
    }

    fn unchecked() -> ExecCtx {
        ExecCtx::unchecked()
    }

    // --- uint256 add ---
    #[test]
    fn test_add_uint256_basic() {
        let ctx = checked();
        let a = Value::uint(256, U256::from(100));
        let b = Value::uint(256, U256::from(200));
        let r = add(&ctx, &a, &b, 256, false).unwrap();
        assert_eq!(r.to_u256(), U256::from(300));
    }

    #[test]
    fn test_add_uint256_overflow_checked() {
        let ctx = checked();
        let a = Value::uint(256, U256::MAX);
        let b = Value::uint(256, U256::from(1));
        assert!(add(&ctx, &a, &b, 256, false).is_err());
    }

    #[test]
    fn test_add_uint256_overflow_unchecked() {
        let ctx = unchecked();
        let a = Value::uint(256, U256::MAX);
        let b = Value::uint(256, U256::from(1));
        let r = add(&ctx, &a, &b, 256, false).unwrap();
        assert_eq!(r.to_u256(), U256::ZERO);
    }

    // --- uint8 add ---
    #[test]
    fn test_add_uint8_overflow_checked() {
        let ctx = checked();
        let a = Value::uint(8, U256::from(255));
        let b = Value::uint(8, U256::from(1));
        assert!(add(&ctx, &a, &b, 8, false).is_err());
    }

    #[test]
    fn test_add_uint8_overflow_unchecked() {
        let ctx = unchecked();
        let a = Value::uint(8, U256::from(255));
        let b = Value::uint(8, U256::from(1));
        let r = add(&ctx, &a, &b, 8, false).unwrap();
        assert_eq!(r.to_u256(), U256::ZERO);
    }

    // --- sub ---
    #[test]
    fn test_sub_uint256_underflow_checked() {
        let ctx = checked();
        let a = Value::uint(256, U256::ZERO);
        let b = Value::uint(256, U256::from(1));
        assert!(sub(&ctx, &a, &b, 256, false).is_err());
    }

    #[test]
    fn test_sub_uint256_underflow_unchecked() {
        let ctx = unchecked();
        let a = Value::uint(256, U256::ZERO);
        let b = Value::uint(256, U256::from(1));
        let r = sub(&ctx, &a, &b, 256, false).unwrap();
        assert_eq!(r.to_u256(), U256::MAX);
    }

    // --- mul ---
    #[test]
    fn test_mul_uint256_basic() {
        let ctx = checked();
        let a = Value::uint(256, U256::from(100));
        let b = Value::uint(256, U256::from(200));
        let r = mul(&ctx, &a, &b, 256, false).unwrap();
        assert_eq!(r.to_u256(), U256::from(20000));
    }

    #[test]
    fn test_mul_uint256_overflow_checked() {
        let ctx = checked();
        let a = Value::uint(256, U256::MAX);
        let b = Value::uint(256, U256::from(2));
        assert!(mul(&ctx, &a, &b, 256, false).is_err());
    }

    // --- div ---
    #[test]
    fn test_div_by_zero() {
        let ctx = checked();
        let a = Value::uint(256, U256::from(100));
        let b = Value::uint(256, U256::ZERO);
        assert!(div(&ctx, &a, &b, 256, false).is_err());
    }

    #[test]
    fn test_div_by_zero_unchecked() {
        let ctx = unchecked();
        let a = Value::uint(256, U256::from(100));
        let b = Value::uint(256, U256::ZERO);
        // Division by zero ALWAYS reverts
        assert!(div(&ctx, &a, &b, 256, false).is_err());
    }

    #[test]
    fn test_div_basic() {
        let ctx = checked();
        let a = Value::uint(256, U256::from(100));
        let b = Value::uint(256, U256::from(3));
        let r = div(&ctx, &a, &b, 256, false).unwrap();
        assert_eq!(r.to_u256(), U256::from(33));
    }

    // --- signed int8 ---
    #[test]
    fn test_int8_mul_overflow_64_times_4() {
        // Bug 3: int8(64) * int8(4) = 256 overflows int8 range [-128, 127]
        let ctx = checked();
        let a = Value::int(8, I256::try_from(64i64).unwrap());
        let b = Value::int(8, I256::try_from(4i64).unwrap());
        assert!(mul(&ctx, &a, &b, 8, true).is_err(), "int8(64)*int8(4) should overflow");
    }

    #[test]
    fn test_int8_mul_overflow_neg64_times_4() {
        let ctx = checked();
        let a = Value::int(8, I256::try_from(-64i64).unwrap());
        let b = Value::int(8, I256::try_from(4i64).unwrap());
        // -64 * 4 = -256, overflows int8
        assert!(mul(&ctx, &a, &b, 8, true).is_err(), "int8(-64)*int8(4) should overflow");
    }

    #[test]
    fn test_int8_mul_no_overflow() {
        let ctx = checked();
        let a = Value::int(8, I256::try_from(10i64).unwrap());
        let b = Value::int(8, I256::try_from(12i64).unwrap());
        let r = mul(&ctx, &a, &b, 8, true).unwrap();
        assert_eq!(r.to_i256(), I256::try_from(120i64).unwrap());
    }

    #[test]
    fn test_int8_neg128_times_neg1_checked() {
        let ctx = checked();
        let a = Value::int(8, I256::try_from(-128i64).unwrap());
        let b = Value::int(8, I256::MINUS_ONE);
        assert!(mul(&ctx, &a, &b, 8, true).is_err());
    }

    #[test]
    fn test_int8_add_overflow() {
        let ctx = checked();
        let a = Value::int(8, I256::try_from(127i64).unwrap());
        let b = Value::int(8, I256::try_from(1i64).unwrap());
        assert!(add(&ctx, &a, &b, 8, true).is_err());
    }

    #[test]
    fn test_int8_sub_underflow() {
        let ctx = checked();
        let a = Value::int(8, I256::try_from(-128i64).unwrap());
        let b = Value::int(8, I256::try_from(1i64).unwrap());
        assert!(sub(&ctx, &a, &b, 8, true).is_err());
    }

    // --- exp ---
    #[test]
    fn test_exp_basic() {
        let ctx = checked();
        let a = Value::uint(256, U256::from(2));
        let b = Value::uint(256, U256::from(10));
        let r = exp(&ctx, &a, &b, 256, false).unwrap();
        assert_eq!(r.to_u256(), U256::from(1024));
    }

    #[test]
    fn test_exp_zero() {
        let ctx = checked();
        let a = Value::uint(256, U256::from(999));
        let b = Value::uint(256, U256::ZERO);
        let r = exp(&ctx, &a, &b, 256, false).unwrap();
        assert_eq!(r.to_u256(), U256::from(1));
    }

    // --- modulo ---
    #[test]
    fn test_mod_basic() {
        let ctx = checked();
        let a = Value::uint(256, U256::from(10));
        let b = Value::uint(256, U256::from(3));
        let r = modulo(&ctx, &a, &b, 256, false).unwrap();
        assert_eq!(r.to_u256(), U256::from(1));
    }

    #[test]
    fn test_mod_by_zero() {
        let ctx = checked();
        let a = Value::uint(256, U256::from(10));
        let b = Value::uint(256, U256::ZERO);
        assert!(modulo(&ctx, &a, &b, 256, false).is_err());
    }

    // --- negation ---
    #[test]
    fn test_neg_basic() {
        let ctx = checked();
        let a = Value::int(256, I256::try_from(42i64).unwrap());
        let r = neg(&ctx, &a, 256).unwrap();
        assert_eq!(r.to_i256(), I256::try_from(-42i64).unwrap());
    }

    #[test]
    fn test_neg_int8_min_checked() {
        let ctx = checked();
        let a = Value::int(8, I256::try_from(-128i64).unwrap());
        assert!(neg(&ctx, &a, 8).is_err());
    }

    // --- boundary tests across multiple bit widths ---
    #[test]
    fn test_add_all_uint_sizes_max() {
        let ctx = checked();
        for bits in (8..=256).step_by(8) {
            let max = uint_max(bits);
            let a = Value::uint(bits, max);
            let b = Value::uint(bits, U256::from(1));
            assert!(
                add(&ctx, &a, &b, bits, false).is_err(),
                "uint{bits} MAX+1 should overflow"
            );
        }
    }

    #[test]
    fn test_sub_all_uint_sizes_zero() {
        let ctx = checked();
        for bits in (8..=256).step_by(8) {
            let a = Value::uint(bits, U256::ZERO);
            let b = Value::uint(bits, U256::from(1));
            assert!(
                sub(&ctx, &a, &b, bits, false).is_err(),
                "uint{bits} 0-1 should underflow"
            );
        }
    }

    // --- Signed exponentiation overflow tests ---

    #[test]
    fn test_int8_exp_overflow() {
        // int8(2) ** 7 = 128 → overflows int8 range [-128, 127]
        let ctx = checked();
        let a = Value::int(8, I256::try_from(2i64).unwrap());
        let b = Value::uint(8, U256::from(7));
        assert!(exp(&ctx, &a, &b, 8, true).is_err(), "int8(2)**7=128 should overflow");
    }

    #[test]
    fn test_int8_exp_no_overflow() {
        // int8(2) ** 6 = 64 → fits in int8
        let ctx = checked();
        let a = Value::int(8, I256::try_from(2i64).unwrap());
        let b = Value::uint(8, U256::from(6));
        let r = exp(&ctx, &a, &b, 8, true).unwrap();
        assert_eq!(r.to_i256(), I256::try_from(64i64).unwrap());
    }

    #[test]
    fn test_int8_exp_neg_base_overflow() {
        // int8(-2) ** 8 = 256 → overflows int8
        let ctx = checked();
        let a = Value::int(8, I256::try_from(-2i64).unwrap());
        let b = Value::uint(8, U256::from(8));
        assert!(exp(&ctx, &a, &b, 8, true).is_err(), "int8(-2)**8=256 should overflow");
    }

    #[test]
    fn test_int8_exp_neg_base_fits() {
        // int8(-2) ** 7 = -128 → fits exactly at int8 min
        let ctx = checked();
        let a = Value::int(8, I256::try_from(-2i64).unwrap());
        let b = Value::uint(8, U256::from(7));
        let r = exp(&ctx, &a, &b, 8, true).unwrap();
        assert_eq!(r.to_i256(), I256::try_from(-128i64).unwrap());
    }

    #[test]
    fn test_int16_exp_overflow() {
        // int16(10) ** 5 = 100000 → overflows int16 max 32767
        let ctx = checked();
        let a = Value::int(16, I256::try_from(10i64).unwrap());
        let b = Value::uint(16, U256::from(5));
        assert!(exp(&ctx, &a, &b, 16, true).is_err(), "int16(10)**5=100000 should overflow");
    }

    #[test]
    fn test_int256_exp_unchecked_wraps() {
        // In unchecked mode, overflow should wrap, not revert
        let ctx = unchecked();
        let a = Value::int(8, I256::try_from(2i64).unwrap());
        let b = Value::uint(8, U256::from(7));
        let r = exp(&ctx, &a, &b, 8, true).unwrap();
        // 128 masked to int8 = -128 (wraps)
        assert_eq!(r.to_i256(), I256::try_from(-128i64).unwrap());
    }
}
