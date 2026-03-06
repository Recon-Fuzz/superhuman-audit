pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::bytes::Bytes;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::math::math::Math;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::math::safecast::SafeCast;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::math::signedmath::SignedMath;
use crate::*;
pub mod Strings {
    use super::*;
    #[allow(non_snake_case)]
    pub fn HEX_DIGITS() -> Value {
        (|| -> EngineResult<Value> {
            Ok({
                let __v = Value::String("0123456789abcdef".to_string());
                match &__v {
                    Value::FixedBytes { .. } => __v,
                    _ => {
                        let __b = __v.to_u256().to_be_bytes::<32>();
                        Value::fixed_bytes(16u8, &__b[..16u8 as usize])
                    }
                }
            })
        })()
        .expect("constant evaluation failed")
    }
    #[allow(non_snake_case)]
    pub fn ADDRESS_LENGTH() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(256u16, {
                let __s: &str = "20";
                if __s.starts_with('-') {
                    let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                } else if let Ok(__v) = __s.parse::<i128>() {
                    I256::try_from(__v).unwrap()
                } else {
                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                    I256::from_raw(__u)
                }
            }))
        })()
        .expect("constant evaluation failed")
    }
    #[allow(non_snake_case)]
    pub fn SPECIAL_CHARS_LOOKUP() -> Value {
        (|| -> EngineResult<Value> {
            Ok(bitwise::or(
                &bitwise::or(
                    &Value::int(
                        256u16,
                        I256::from_raw(U256::from_str_radix("ffffffff", 16).unwrap()),
                    ),
                    &bitwise::shl(
                        &Value::int(256u16, {
                            let __s: &str = "1";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        }),
                        &Value::int(
                            256u16,
                            I256::from_raw(U256::from_str_radix("22", 16).unwrap()),
                        ),
                        256u16,
                    ),
                    256u16,
                ),
                &bitwise::shl(
                    &Value::int(256u16, {
                        let __s: &str = "1";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    }),
                    &Value::int(
                        256u16,
                        I256::from_raw(U256::from_str_radix("5c", 16).unwrap()),
                    ),
                    256u16,
                ),
                256u16,
            ))
        })()
        .expect("constant evaluation failed")
    }
    #[allow(non_snake_case)]
    pub fn ABS_MIN_INT256() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(
                256u16,
                I256::from_raw(
                    (Value::int(256u16, {
                        let __s: &str = "2";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    }))
                    .to_u256()
                    .wrapping_pow(
                        (Value::int(256u16, {
                            let __s: &str = "255";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        }))
                        .to_u256(),
                    ),
                ),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn ERROR_STRINGSINSUFFICIENTHEXLENGTH() -> [u8; 4] {
        abi::function_selector("StringsInsufficientHexLength(uint256,uint256)")
    }
    pub fn ERROR_STRINGSINVALIDCHAR() -> [u8; 4] {
        abi::function_selector("StringsInvalidChar()")
    }
    pub fn ERROR_STRINGSINVALIDADDRESSFORMAT() -> [u8; 4] {
        abi::function_selector("StringsInvalidAddressFormat()")
    }
    pub fn to_string_45203(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                let mut length: Value = {
                    let __l = {
                        let __arg_0 = value.clone();
                        Math::log10_48124(ctx, __arg_0)?
                    };
                    let __r = Value::int(256u16, {
                        let __s: &str = "1";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    });
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let mut buffer: Value =
                    Value::Bytes(vec![0u8; (length.clone()).to_u256().as_limbs()[0] as usize]);
                let mut ptr: Value = Value::uint(256u16, U256::ZERO);
                {
                    let mut __mem = std::mem::take(&mut ctx.mem);
                    buffer = match &buffer {
                        Value::Uint { .. } => buffer.clone(),
                        _ => {
                            let __bytes_data = buffer.to_bytes();
                            let __ptr = yul_ops::mload(&mut __mem, U256::from(0x40u64));
                            let __ptr = if __ptr.is_zero() {
                                U256::from(0x80u64)
                            } else {
                                __ptr
                            };
                            yul_ops::mstore(&mut __mem, __ptr, U256::from(__bytes_data.len()));
                            __mem.write_bytes(
                                (__ptr + U256::from(32u64)).to::<u64>() as usize,
                                &__bytes_data,
                            );
                            let __new_fp = __ptr
                                + U256::from(32u64)
                                + U256::from((__bytes_data.len() + 31) / 32 * 32);
                            yul_ops::mstore(&mut __mem, U256::from(0x40u64), __new_fp);
                            Value::uint(256u16, __ptr)
                        }
                    };
                    {
                        ptr = Value::uint(
                            256u16,
                            yul_ops::add(
                                yul_ops::add(
                                    buffer.to_u256(),
                                    U256::from_str_radix("20", 16).unwrap(),
                                ),
                                length.to_u256(),
                            ),
                        );
                    }
                    ctx.mem = __mem;
                }
                while {
                    let __c = Value::Bool(true);
                    __c.is_true()
                }  {
                    {
                        let __old_val = ptr.clone();
                        let __new_val = arithmetic::decrement(ctx, &__old_val, 256u16, false)?;
                        ptr = __new_val;
                        __old_val
                    };
                    {
                        let mut __mem = std::mem::take(&mut ctx.mem);
                        {
                            {
                                let __yul_arg_0 = ptr.to_u256();
                                let __yul_arg_1 = yul_ops::byte(
                                    yul_ops::r#mod(
                                        value.to_u256(),
                                        U256::from_str_radix("10", 10).unwrap_or(U256::ZERO),
                                    ),
                                    HEX_DIGITS().to_u256(),
                                );
                                yul_ops::mstore8(&mut __mem, __yul_arg_0, __yul_arg_1)
                            };
                        }
                        ctx.mem = __mem;
                    }
                    value = {
                        let __lhs = value.clone();
                        let __rhs = Value::int(256u16, {
                            let __s: &str = "10";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        });
                        arithmetic::div(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    if (comparison::eq(
                        &value.clone(),
                        &Value::int(256u16, {
                            let __s: &str = "0";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        }),
                    ))
                    .is_true()
                    {
                        break;
                    }
                }
                return Ok({
                    let __ptr = buffer.to_u256();
                    let __len = yul_ops::mload(&mut ctx.mem, __ptr).to::<u64>() as usize;
                    let __data = ctx
                        .mem
                        .read_bytes((__ptr + U256::from(32u64)).to::<u64>() as usize, __len);
                    Value::String(String::from_utf8_lossy(&__data).to_string())
                });
            }
        }
        Ok(Value::Default)
    }
    pub fn to_string_signed_45229(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let mut __result = Vec::new();
                __result.extend_from_slice(
                    &(if (comparison::lt(
                        &value.clone(),
                        &Value::int(256u16, {
                            let __s: &str = "0";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        }),
                        true,
                    ))
                    .is_true()
                    {
                        Value::String("-".to_string())
                    } else {
                        Value::String("".to_string())
                    })
                    .to_bytes(),
                );
                __result.extend_from_slice(
                    &({
                        let __arg_0 = {
                            let __arg_0 = value.clone();
                            SignedMath::abs_50221(ctx, __arg_0)?
                        };
                        to_string_45203(ctx, __arg_0)?
                    })
                    .to_bytes(),
                );
                Value::Bytes(__result)
            });
        }
        Ok(Value::Default)
    }
    pub fn to_hex_string_45249(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                return Ok({
                    let __arg_0 = value.clone();
                    let __arg_1 = {
                        let __l = {
                            let __arg_0 = value.clone();
                            Math::log256_48235(ctx, __arg_0)?
                        };
                        let __r = Value::int(256u16, {
                            let __s: &str = "1";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        });
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    };
                    to_hex_string_45332(ctx, __arg_0, __arg_1)?
                });
            }
        }
        Ok(Value::Default)
    }
    pub fn to_hex_string_45332(
        ctx: &mut ExecCtx,
        mut value: Value,
        mut length: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut localValue: Value = value.clone();
            let mut buffer: Value = Value::Bytes(vec![
                0u8;
                ({
                    let __l = {
                        let __l = Value::int(256u16, {
                            let __s: &str = "2";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        });
                        let __r = length.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = Value::int(256u16, {
                        let __s: &str = "2";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    });
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                })
                .to_u256()
                .as_limbs()[0] as usize
            ]);
            {
                let __val = Value::String("0".to_string());
                array::value_array_set(
                    &mut buffer,
                    &Value::int(256u16, {
                        let __s: &str = "0";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    }),
                    __val.clone(),
                    &mut ctx.mem,
                )?;
            };
            {
                let __val = Value::String("x".to_string());
                array::value_array_set(
                    &mut buffer,
                    &Value::int(256u16, {
                        let __s: &str = "1";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    }),
                    __val.clone(),
                    &mut ctx.mem,
                )?;
            };
            {
                let mut i: Value = {
                    let __l = {
                        let __l = Value::int(256u16, {
                            let __s: &str = "2";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        });
                        let __r = length.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = Value::int(256u16, {
                        let __s: &str = "1";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    });
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                '__for_loop_0: loop {
                    if !({
                        let __c = comparison::gt(
                            &i.clone(),
                            &Value::int(256u16, {
                                let __s: &str = "1";
                                if __s.starts_with('-') {
                                    let __abs =
                                        U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                } else if let Ok(__v) = __s.parse::<i128>() {
                                    I256::try_from(__v).unwrap()
                                } else {
                                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(__u)
                                }
                            }),
                            false,
                        );
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            {
                                let __val = {
                                    let __raw = (HEX_DIGITS()).to_fixed_bytes_raw();
                                    let __i = (bitwise::and(
                                        &localValue.clone(),
                                        &Value::int(
                                            256u16,
                                            I256::from_raw(U256::from_str_radix("f", 16).unwrap()),
                                        ),
                                        256u16,
                                    ))
                                    .to_u256()
                                    .as_limbs()[0]
                                        as usize;
                                    if __i < 16usize {
                                        Value::FixedBytes {
                                            size: 1,
                                            val: {
                                                let mut __a = [0u8; 32];
                                                __a[0] = __raw[__i];
                                                __a
                                            },
                                        }
                                    } else {
                                        Value::Default
                                    }
                                };
                                array::value_array_set(
                                    &mut buffer,
                                    &i.clone(),
                                    __val.clone(),
                                    &mut ctx.mem,
                                )?;
                            };
                            localValue = bitwise::shr(
                                &localValue.clone(),
                                &Value::int(256u16, {
                                    let __s: &str = "4";
                                    if __s.starts_with('-') {
                                        let __abs = U256::from_str_radix(&__s[1..], 10)
                                            .unwrap_or(U256::ZERO);
                                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                        I256::try_from(__v).unwrap()
                                    } else {
                                        let __u =
                                            U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                        I256::from_raw(__u)
                                    }
                                }),
                                256u16,
                            );
                        }
                    }
                    {
                        let __new_val = arithmetic::decrement(ctx, &i.clone(), 256u16, false)?;
                        i = __new_val.clone();
                        __new_val
                    };
                }
            }
            if (comparison::ne(
                &localValue.clone(),
                &Value::int(256u16, {
                    let __s: &str = "0";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                }),
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "StringsInsufficientHexLength",
                    &[value.clone(), length.clone()],
                ));
            }
            return Ok(buffer.clone());
        }
        Ok(Value::Default)
    }
    pub fn to_hex_string_45352(ctx: &mut ExecCtx, mut addr: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 =
                    cast::cast_uint(&(cast::cast_uint(&(addr.clone()), 160u16)?), 256u16)?;
                let __arg_1 = ADDRESS_LENGTH();
                to_hex_string_45332(ctx, __arg_0, __arg_1)?
            });
        }
        Ok(Value::Default)
    }
    pub fn to_checksum_hex_string_45417(ctx: &mut ExecCtx, mut addr: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut buffer: Value = {
                let __arg_0 = addr.clone();
                to_hex_string_45352(ctx, __arg_0)?
            };
            let mut hashValue: Value = Value::uint(256u16, U256::ZERO);
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                buffer = match &buffer {
                    Value::Uint { .. } => buffer.clone(),
                    _ => {
                        let __bytes_data = buffer.to_bytes();
                        let __ptr = yul_ops::mload(&mut __mem, U256::from(0x40u64));
                        let __ptr = if __ptr.is_zero() {
                            U256::from(0x80u64)
                        } else {
                            __ptr
                        };
                        yul_ops::mstore(&mut __mem, __ptr, U256::from(__bytes_data.len()));
                        __mem.write_bytes(
                            (__ptr + U256::from(32u64)).to::<u64>() as usize,
                            &__bytes_data,
                        );
                        let __new_fp = __ptr
                            + U256::from(32u64)
                            + U256::from((__bytes_data.len() + 31) / 32 * 32);
                        yul_ops::mstore(&mut __mem, U256::from(0x40u64), __new_fp);
                        Value::uint(256u16, __ptr)
                    }
                };
                {
                    hashValue = Value::uint(
                        256u16,
                        yul_ops::shr(U256::from_str_radix("96", 10).unwrap_or(U256::ZERO), {
                            let __yul_arg_0 = yul_ops::add(
                                buffer.to_u256(),
                                U256::from_str_radix("22", 16).unwrap(),
                            );
                            let __yul_arg_1 = U256::from_str_radix("40", 10).unwrap_or(U256::ZERO);
                            yul_ops::yul_keccak256(ctx, &mut __mem, __yul_arg_0, __yul_arg_1)
                        }),
                    );
                }
                ctx.mem = __mem;
            }
            {
                let mut i: Value = Value::int(256u16, {
                    let __s: &str = "41";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                '__for_loop_0: loop {
                    if !({
                        let __c = comparison::gt(
                            &i.clone(),
                            &Value::int(256u16, {
                                let __s: &str = "1";
                                if __s.starts_with('-') {
                                    let __abs =
                                        U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                } else if let Ok(__v) = __s.parse::<i128>() {
                                    I256::try_from(__v).unwrap()
                                } else {
                                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(__u)
                                }
                            }),
                            false,
                        );
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            if (Value::Bool(
                                (comparison::gt(
                                    &bitwise::and(
                                        &hashValue.clone(),
                                        &Value::int(
                                            256u16,
                                            I256::from_raw(U256::from_str_radix("f", 16).unwrap()),
                                        ),
                                        256u16,
                                    ),
                                    &Value::int(256u16, {
                                        let __s: &str = "7";
                                        if __s.starts_with('-') {
                                            let __abs = U256::from_str_radix(&__s[1..], 10)
                                                .unwrap_or(U256::ZERO);
                                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                        } else if let Ok(__v) = __s.parse::<i128>() {
                                            I256::try_from(__v).unwrap()
                                        } else {
                                            let __u =
                                                U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                            I256::from_raw(__u)
                                        }
                                    }),
                                    false,
                                ))
                                .is_true()
                                    && (comparison::gt(
                                        &cast::cast_uint(
                                            &(array::value_array_get(
                                                &buffer.clone(),
                                                &i.clone(),
                                                &mut ctx.mem,
                                            )?),
                                            8u16,
                                        )?,
                                        &Value::int(256u16, {
                                            let __s: &str = "96";
                                            if __s.starts_with('-') {
                                                let __abs = U256::from_str_radix(&__s[1..], 10)
                                                    .unwrap_or(U256::ZERO);
                                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                            } else if let Ok(__v) = __s.parse::<i128>() {
                                                I256::try_from(__v).unwrap()
                                            } else {
                                                let __u = U256::from_str_radix(__s, 10)
                                                    .unwrap_or(U256::ZERO);
                                                I256::from_raw(__u)
                                            }
                                        }),
                                        false,
                                    ))
                                    .is_true(),
                            ))
                            .is_true()
                            {
                                {
                                    let __val = bitwise::xor(
                                        &array::value_array_get(
                                            &buffer.clone(),
                                            &i.clone(),
                                            &mut ctx.mem,
                                        )?,
                                        &Value::int(
                                            256u16,
                                            I256::from_raw(U256::from_str_radix("20", 16).unwrap()),
                                        ),
                                        8u16,
                                    );
                                    array::value_array_set(
                                        &mut buffer,
                                        &i.clone(),
                                        __val.clone(),
                                        &mut ctx.mem,
                                    )?;
                                };
                            }
                            hashValue = bitwise::shr(
                                &hashValue.clone(),
                                &Value::int(256u16, {
                                    let __s: &str = "4";
                                    if __s.starts_with('-') {
                                        let __abs = U256::from_str_radix(&__s[1..], 10)
                                            .unwrap_or(U256::ZERO);
                                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                        I256::try_from(__v).unwrap()
                                    } else {
                                        let __u =
                                            U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                        I256::from_raw(__u)
                                    }
                                }),
                                256u16,
                            );
                        }
                    }
                    {
                        let __new_val = arithmetic::decrement(ctx, &i.clone(), 256u16, false)?;
                        i = __new_val.clone();
                        __new_val
                    };
                }
            }
            return Ok({
                let __ptr = buffer.to_u256();
                let __len = yul_ops::mload(&mut ctx.mem, __ptr).to::<u64>() as usize;
                let __data = ctx
                    .mem
                    .read_bytes((__ptr + U256::from(32u64)).to::<u64>() as usize, __len);
                Value::Bytes(__data)
            });
        }
        Ok(Value::Default)
    }
    pub fn to_hex_string_45506(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                let mut buffer: Value = Value::Bytes(vec![
                    0u8;
                    ({
                        let __l = {
                            let __l = Value::int(256u16, {
                                let __s: &str = "2";
                                if __s.starts_with('-') {
                                    let __abs =
                                        U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                } else if let Ok(__v) = __s.parse::<i128>() {
                                    I256::try_from(__v).unwrap()
                                } else {
                                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(__u)
                                }
                            });
                            let __r = match &input.clone() {
                                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                                Value::String(s) => Value::uint(256, U256::from(s.len())),
                                Value::Uint { val, .. } if !val.is_zero() => {
                                    Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                                }
                                _ => Value::uint(256, U256::ZERO),
                            };
                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                        };
                        let __r = Value::int(256u16, {
                            let __s: &str = "2";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        });
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    })
                    .to_u256()
                    .as_limbs()[0]
                        as usize
                ]);
                {
                    let __val = Value::String("0".to_string());
                    array::value_array_set(
                        &mut buffer,
                        &Value::int(256u16, {
                            let __s: &str = "0";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        }),
                        __val.clone(),
                        &mut ctx.mem,
                    )?;
                };
                {
                    let __val = Value::String("x".to_string());
                    array::value_array_set(
                        &mut buffer,
                        &Value::int(256u16, {
                            let __s: &str = "1";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        }),
                        __val.clone(),
                        &mut ctx.mem,
                    )?;
                };
                {
                    let mut i: Value = Value::int(256u16, {
                        let __s: &str = "0";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    });
                    '__for_loop_0: loop {
                        if !({
                            let __c = comparison::lt(
                                &i.clone(),
                                &match &input.clone() {
                                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                                    Value::Uint { val, .. } if !val.is_zero() => {
                                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                                    }
                                    _ => Value::uint(256, U256::ZERO),
                                },
                                false,
                            );
                            __c.is_true()
                        }) {
                            break;
                        }
                        '__for_body_0: {
                            {
                                let mut v: Value = cast::cast_uint(
                                    &(array::value_array_get(
                                        &input.clone(),
                                        &i.clone(),
                                        &mut ctx.mem,
                                    )?),
                                    8u16,
                                )?;
                                {
                                    let __val = {
                                        let __raw = (HEX_DIGITS()).to_fixed_bytes_raw();
                                        let __i = (bitwise::shr(
                                            &v.clone(),
                                            &Value::int(256u16, {
                                                let __s: &str = "4";
                                                if __s.starts_with('-') {
                                                    let __abs = U256::from_str_radix(&__s[1..], 10)
                                                        .unwrap_or(U256::ZERO);
                                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                                } else if let Ok(__v) = __s.parse::<i128>() {
                                                    I256::try_from(__v).unwrap()
                                                } else {
                                                    let __u = U256::from_str_radix(__s, 10)
                                                        .unwrap_or(U256::ZERO);
                                                    I256::from_raw(__u)
                                                }
                                            }),
                                            8u16,
                                        ))
                                        .to_u256()
                                        .as_limbs()[0]
                                            as usize;
                                        if __i < 16usize {
                                            Value::FixedBytes {
                                                size: 1,
                                                val: {
                                                    let mut __a = [0u8; 32];
                                                    __a[0] = __raw[__i];
                                                    __a
                                                },
                                            }
                                        } else {
                                            Value::Default
                                        }
                                    };
                                    array::value_array_set(
                                        &mut buffer,
                                        &{
                                            let __l = {
                                                let __l = Value::int(256u16, {
                                                    let __s: &str = "2";
                                                    if __s.starts_with('-') {
                                                        let __abs =
                                                            U256::from_str_radix(&__s[1..], 10)
                                                                .unwrap_or(U256::ZERO);
                                                        I256::from_raw(
                                                            U256::ZERO.wrapping_sub(__abs),
                                                        )
                                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                                        I256::try_from(__v).unwrap()
                                                    } else {
                                                        let __u = U256::from_str_radix(__s, 10)
                                                            .unwrap_or(U256::ZERO);
                                                        I256::from_raw(__u)
                                                    }
                                                });
                                                let __r = i.clone();
                                                arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                                            };
                                            let __r = Value::int(256u16, {
                                                let __s: &str = "2";
                                                if __s.starts_with('-') {
                                                    let __abs = U256::from_str_radix(&__s[1..], 10)
                                                        .unwrap_or(U256::ZERO);
                                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                                } else if let Ok(__v) = __s.parse::<i128>() {
                                                    I256::try_from(__v).unwrap()
                                                } else {
                                                    let __u = U256::from_str_radix(__s, 10)
                                                        .unwrap_or(U256::ZERO);
                                                    I256::from_raw(__u)
                                                }
                                            });
                                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                                        },
                                        __val.clone(),
                                        &mut ctx.mem,
                                    )?;
                                };
                                {
                                    let __val = {
                                        let __raw = (HEX_DIGITS()).to_fixed_bytes_raw();
                                        let __i = (bitwise::and(
                                            &v.clone(),
                                            &Value::int(
                                                256u16,
                                                I256::from_raw(
                                                    U256::from_str_radix("f", 16).unwrap(),
                                                ),
                                            ),
                                            8u16,
                                        ))
                                        .to_u256()
                                        .as_limbs()[0]
                                            as usize;
                                        if __i < 16usize {
                                            Value::FixedBytes {
                                                size: 1,
                                                val: {
                                                    let mut __a = [0u8; 32];
                                                    __a[0] = __raw[__i];
                                                    __a
                                                },
                                            }
                                        } else {
                                            Value::Default
                                        }
                                    };
                                    array::value_array_set(
                                        &mut buffer,
                                        &{
                                            let __l = {
                                                let __l = Value::int(256u16, {
                                                    let __s: &str = "2";
                                                    if __s.starts_with('-') {
                                                        let __abs =
                                                            U256::from_str_radix(&__s[1..], 10)
                                                                .unwrap_or(U256::ZERO);
                                                        I256::from_raw(
                                                            U256::ZERO.wrapping_sub(__abs),
                                                        )
                                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                                        I256::try_from(__v).unwrap()
                                                    } else {
                                                        let __u = U256::from_str_radix(__s, 10)
                                                            .unwrap_or(U256::ZERO);
                                                        I256::from_raw(__u)
                                                    }
                                                });
                                                let __r = i.clone();
                                                arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                                            };
                                            let __r = Value::int(256u16, {
                                                let __s: &str = "3";
                                                if __s.starts_with('-') {
                                                    let __abs = U256::from_str_radix(&__s[1..], 10)
                                                        .unwrap_or(U256::ZERO);
                                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                                } else if let Ok(__v) = __s.parse::<i128>() {
                                                    I256::try_from(__v).unwrap()
                                                } else {
                                                    let __u = U256::from_str_radix(__s, 10)
                                                        .unwrap_or(U256::ZERO);
                                                    I256::from_raw(__u)
                                                }
                                            });
                                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                                        },
                                        __val.clone(),
                                        &mut ctx.mem,
                                    )?;
                                };
                            }
                        }
                        {
                            let __new_val = arithmetic::increment(ctx, &i.clone(), 256u16, false)?;
                            i = __new_val.clone();
                            __new_val
                        };
                    }
                }
                return Ok(buffer.clone());
            }
        }
        Ok(Value::Default)
    }
    pub fn equal_45529(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = a.clone();
                let __arg_1 = b.clone();
                Bytes::equal_43933(ctx, __arg_0, __arg_1)?
            });
        }
        Ok(Value::Default)
    }
    pub fn parse_uint_45548(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 = Value::int(256u16, {
                    let __s: &str = "0";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_2 = match &input.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                parse_uint_45579(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Default)
    }
    pub fn parse_uint_45579(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let __tup_151 = {
                let __arg_0 = input.clone();
                let __arg_1 = begin.clone();
                let __arg_2 = end.clone();
                try_parse_uint_45637(ctx, __arg_0, __arg_1, __arg_2)?
            };
            let mut success = __tup_151.tuple_get(0usize);
            let mut value = __tup_151.tuple_get(1usize);
            if (Value::Bool(!(success.clone()).is_true())).is_true() {
                return Err(abi::encode_custom_error("StringsInvalidChar", &[]));
            }
            return Ok(value.clone());
        }
        Ok(Value::Default)
    }
    pub fn try_parse_uint_45600(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut value = Value::uint(256u16, U256::ZERO);
        {
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 = Value::int(256u16, {
                    let __s: &str = "0";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_2 = match &input.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                _try_parse_uint_unchecked_bounds_45707(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn try_parse_uint_45637(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut value = Value::uint(256u16, U256::ZERO);
        {
            if (Value::Bool(
                (comparison::gt(
                    &end.clone(),
                    &match &input.clone() {
                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                        Value::Uint { val, .. } if !val.is_zero() => {
                            Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                        }
                        _ => Value::uint(256, U256::ZERO),
                    },
                    false,
                ))
                .is_true()
                    || (comparison::gt(&begin.clone(), &end.clone(), false)).is_true(),
            ))
            .is_true()
            {
                return Ok(Value::Tuple(vec![
                    Value::Bool(false),
                    Value::int(256u16, {
                        let __s: &str = "0";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    }),
                ]));
            }
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 = begin.clone();
                let __arg_2 = end.clone();
                _try_parse_uint_unchecked_bounds_45707(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn _try_parse_uint_unchecked_bounds_45707(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut value = Value::uint(256u16, U256::ZERO);
        {
            let mut buffer: Value = input.clone();
            let mut result: Value = Value::int(256u16, {
                let __s: &str = "0";
                if __s.starts_with('-') {
                    let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                } else if let Ok(__v) = __s.parse::<i128>() {
                    I256::try_from(__v).unwrap()
                } else {
                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                    I256::from_raw(__u)
                }
            });
            {
                let mut i: Value = begin.clone();
                '__for_loop_0: loop {
                    if !({
                        let __c = comparison::lt(&i.clone(), &end.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            let mut chr: Value = {
                                let __arg_0 = cast::cast_fixed_bytes(
                                    &({
                                        let __arg_0 = buffer.clone();
                                        let __arg_1 = i.clone();
                                        _unsafe_read_bytes_offset_46607(ctx, __arg_0, __arg_1)?
                                    }),
                                    1u8,
                                )?;
                                _try_parse_chr_46387(ctx, __arg_0)?
                            };
                            if (comparison::gt(
                                &chr.clone(),
                                &Value::int(256u16, {
                                    let __s: &str = "9";
                                    if __s.starts_with('-') {
                                        let __abs = U256::from_str_radix(&__s[1..], 10)
                                            .unwrap_or(U256::ZERO);
                                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                        I256::try_from(__v).unwrap()
                                    } else {
                                        let __u =
                                            U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                        I256::from_raw(__u)
                                    }
                                }),
                                false,
                            ))
                            .is_true()
                            {
                                return Ok(Value::Tuple(vec![
                                    Value::Bool(false),
                                    Value::int(256u16, {
                                        let __s: &str = "0";
                                        if __s.starts_with('-') {
                                            let __abs = U256::from_str_radix(&__s[1..], 10)
                                                .unwrap_or(U256::ZERO);
                                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                        } else if let Ok(__v) = __s.parse::<i128>() {
                                            I256::try_from(__v).unwrap()
                                        } else {
                                            let __u =
                                                U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                            I256::from_raw(__u)
                                        }
                                    }),
                                ]));
                            }
                            result = {
                                let __lhs = result.clone();
                                let __rhs = Value::int(256u16, {
                                    let __s: &str = "10";
                                    if __s.starts_with('-') {
                                        let __abs = U256::from_str_radix(&__s[1..], 10)
                                            .unwrap_or(U256::ZERO);
                                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                        I256::try_from(__v).unwrap()
                                    } else {
                                        let __u =
                                            U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                        I256::from_raw(__u)
                                    }
                                });
                                arithmetic::mul(ctx, &__lhs, &__rhs, 256u16, false)?
                            };
                            result = {
                                let __lhs = result.clone();
                                let __rhs = chr.clone();
                                arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                            };
                        }
                    }
                    {
                        let __new_val = arithmetic::increment(ctx, &i.clone(), 256u16, false)?;
                        i = __new_val.clone();
                        __new_val
                    };
                }
            }
            return Ok(Value::Tuple(vec![Value::Bool(true), result.clone()]));
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn parse_int_45726(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 = Value::int(256u16, {
                    let __s: &str = "0";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_2 = match &input.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                parse_int_45757(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Default)
    }
    pub fn parse_int_45757(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let __tup_152 = {
                let __arg_0 = input.clone();
                let __arg_1 = begin.clone();
                let __arg_2 = end.clone();
                try_parse_int_45820(ctx, __arg_0, __arg_1, __arg_2)?
            };
            let mut success = __tup_152.tuple_get(0usize);
            let mut value = __tup_152.tuple_get(1usize);
            if (Value::Bool(!(success.clone()).is_true())).is_true() {
                return Err(abi::encode_custom_error("StringsInvalidChar", &[]));
            }
            return Ok(value.clone());
        }
        Ok(Value::Default)
    }
    pub fn try_parse_int_45778(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut value = Value::int(256u16, I256::ZERO);
        {
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 = Value::int(256u16, {
                    let __s: &str = "0";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_2 = match &input.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                _try_parse_int_unchecked_bounds_45941(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn try_parse_int_45820(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut value = Value::int(256u16, I256::ZERO);
        {
            if (Value::Bool(
                (comparison::gt(
                    &end.clone(),
                    &match &input.clone() {
                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                        Value::Uint { val, .. } if !val.is_zero() => {
                            Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                        }
                        _ => Value::uint(256, U256::ZERO),
                    },
                    false,
                ))
                .is_true()
                    || (comparison::gt(&begin.clone(), &end.clone(), false)).is_true(),
            ))
            .is_true()
            {
                return Ok(Value::Tuple(vec![
                    Value::Bool(false),
                    Value::int(256u16, {
                        let __s: &str = "0";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    }),
                ]));
            }
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 = begin.clone();
                let __arg_2 = end.clone();
                _try_parse_int_unchecked_bounds_45941(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn _try_parse_int_unchecked_bounds_45941(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut value = Value::int(256u16, I256::ZERO);
        {
            let mut buffer: Value = input.clone();
            let mut sign: Value = if (comparison::eq(&begin.clone(), &end.clone())).is_true() {
                cast::cast_fixed_bytes(
                    &(Value::int(256u16, {
                        let __s: &str = "0";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    })),
                    1u8,
                )?
            } else {
                cast::cast_fixed_bytes(
                    &({
                        let __arg_0 = buffer.clone();
                        let __arg_1 = begin.clone();
                        _unsafe_read_bytes_offset_46607(ctx, __arg_0, __arg_1)?
                    }),
                    1u8,
                )?
            };
            let mut positiveSign: Value = comparison::eq(
                &sign.clone(),
                &cast::cast_fixed_bytes(&(Value::String("+".to_string())), 1u8)?,
            );
            let mut negativeSign: Value = comparison::eq(
                &sign.clone(),
                &cast::cast_fixed_bytes(&(Value::String("-".to_string())), 1u8)?,
            );
            let mut offset: Value = {
                let __arg_0 = Value::Bool(
                    (positiveSign.clone()).is_true() || (negativeSign.clone()).is_true(),
                );
                SafeCast::to_uint_50077(ctx, __arg_0)?
            };
            let __tup_153 = {
                let __arg_0 = input.clone();
                let __arg_1 = {
                    let __l = begin.clone();
                    let __r = offset.clone();
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_2 = end.clone();
                try_parse_uint_45637(ctx, __arg_0, __arg_1, __arg_2)?
            };
            let mut absSuccess = __tup_153.tuple_get(0usize);
            let mut absValue = __tup_153.tuple_get(1usize);
            if (Value::Bool(
                (absSuccess.clone()).is_true()
                    && (comparison::lt(&absValue.clone(), &ABS_MIN_INT256(), false)).is_true(),
            ))
            .is_true()
            {
                return Ok(Value::Tuple(vec![
                    Value::Bool(true),
                    if (negativeSign.clone()).is_true() {
                        {
                            let __neg_val = cast::cast_int(&(absValue.clone()), 256u16)?;
                            arithmetic::neg(ctx, &__neg_val, 256u16)?
                        }
                    } else {
                        cast::cast_int(&(absValue.clone()), 256u16)?
                    },
                ]));
            } else {
                if (Value::Bool(
                    (Value::Bool(
                        (absSuccess.clone()).is_true() && (negativeSign.clone()).is_true(),
                    ))
                    .is_true()
                        && (comparison::eq(&absValue.clone(), &ABS_MIN_INT256())).is_true(),
                ))
                .is_true()
                {
                    return Ok(Value::Tuple(vec![
                        Value::Bool(true),
                        Value::int(
                            256u16,
                            I256::from_raw(U256::from(1u64) << (256u16 - 1)).wrapping_neg(),
                        ),
                    ]));
                } else {
                    return Ok(Value::Tuple(vec![
                        Value::Bool(false),
                        Value::int(256u16, {
                            let __s: &str = "0";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        }),
                    ]));
                }
            }
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn parse_hex_uint_45960(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 = Value::int(256u16, {
                    let __s: &str = "0";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_2 = match &input.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                parse_hex_uint_45991(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Default)
    }
    pub fn parse_hex_uint_45991(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let __tup_154 = {
                let __arg_0 = input.clone();
                let __arg_1 = begin.clone();
                let __arg_2 = end.clone();
                try_parse_hex_uint_46049(ctx, __arg_0, __arg_1, __arg_2)?
            };
            let mut success = __tup_154.tuple_get(0usize);
            let mut value = __tup_154.tuple_get(1usize);
            if (Value::Bool(!(success.clone()).is_true())).is_true() {
                return Err(abi::encode_custom_error("StringsInvalidChar", &[]));
            }
            return Ok(value.clone());
        }
        Ok(Value::Default)
    }
    pub fn try_parse_hex_uint_46012(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut value = Value::uint(256u16, U256::ZERO);
        {
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 = Value::int(256u16, {
                    let __s: &str = "0";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_2 = match &input.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                _try_parse_hex_uint_unchecked_bounds_46152(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn try_parse_hex_uint_46049(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut value = Value::uint(256u16, U256::ZERO);
        {
            if (Value::Bool(
                (comparison::gt(
                    &end.clone(),
                    &match &input.clone() {
                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                        Value::Uint { val, .. } if !val.is_zero() => {
                            Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                        }
                        _ => Value::uint(256, U256::ZERO),
                    },
                    false,
                ))
                .is_true()
                    || (comparison::gt(&begin.clone(), &end.clone(), false)).is_true(),
            ))
            .is_true()
            {
                return Ok(Value::Tuple(vec![
                    Value::Bool(false),
                    Value::int(256u16, {
                        let __s: &str = "0";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    }),
                ]));
            }
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 = begin.clone();
                let __arg_2 = end.clone();
                _try_parse_hex_uint_unchecked_bounds_46152(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn _try_parse_hex_uint_unchecked_bounds_46152(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut value = Value::uint(256u16, U256::ZERO);
        {
            let mut buffer: Value = input.clone();
            let mut hasPrefix: Value = Value::Bool(
                (comparison::gt(
                    &end.clone(),
                    &{
                        let __l = begin.clone();
                        let __r = Value::int(256u16, {
                            let __s: &str = "1";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        });
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    },
                    false,
                ))
                .is_true()
                    && (comparison::eq(
                        &cast::cast_fixed_bytes(
                            &({
                                let __arg_0 = buffer.clone();
                                let __arg_1 = begin.clone();
                                _unsafe_read_bytes_offset_46607(ctx, __arg_0, __arg_1)?
                            }),
                            2u8,
                        )?,
                        &cast::cast_fixed_bytes(&(Value::String("0x".to_string())), 2u8)?,
                    ))
                    .is_true(),
            );
            let mut offset: Value = {
                let __l = {
                    let __arg_0 = hasPrefix.clone();
                    SafeCast::to_uint_50077(ctx, __arg_0)?
                };
                let __r = Value::int(256u16, {
                    let __s: &str = "2";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
            };
            let mut result: Value = Value::int(256u16, {
                let __s: &str = "0";
                if __s.starts_with('-') {
                    let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                } else if let Ok(__v) = __s.parse::<i128>() {
                    I256::try_from(__v).unwrap()
                } else {
                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                    I256::from_raw(__u)
                }
            });
            {
                let mut i: Value = {
                    let __l = begin.clone();
                    let __r = offset.clone();
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                '__for_loop_0: loop {
                    if !({
                        let __c = comparison::lt(&i.clone(), &end.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            let mut chr: Value = {
                                let __arg_0 = cast::cast_fixed_bytes(
                                    &({
                                        let __arg_0 = buffer.clone();
                                        let __arg_1 = i.clone();
                                        _unsafe_read_bytes_offset_46607(ctx, __arg_0, __arg_1)?
                                    }),
                                    1u8,
                                )?;
                                _try_parse_chr_46387(ctx, __arg_0)?
                            };
                            if (comparison::gt(
                                &chr.clone(),
                                &Value::int(256u16, {
                                    let __s: &str = "15";
                                    if __s.starts_with('-') {
                                        let __abs = U256::from_str_radix(&__s[1..], 10)
                                            .unwrap_or(U256::ZERO);
                                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                        I256::try_from(__v).unwrap()
                                    } else {
                                        let __u =
                                            U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                        I256::from_raw(__u)
                                    }
                                }),
                                false,
                            ))
                            .is_true()
                            {
                                return Ok(Value::Tuple(vec![
                                    Value::Bool(false),
                                    Value::int(256u16, {
                                        let __s: &str = "0";
                                        if __s.starts_with('-') {
                                            let __abs = U256::from_str_radix(&__s[1..], 10)
                                                .unwrap_or(U256::ZERO);
                                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                        } else if let Ok(__v) = __s.parse::<i128>() {
                                            I256::try_from(__v).unwrap()
                                        } else {
                                            let __u =
                                                U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                            I256::from_raw(__u)
                                        }
                                    }),
                                ]));
                            }
                            result = {
                                let __lhs = result.clone();
                                let __rhs = Value::int(256u16, {
                                    let __s: &str = "16";
                                    if __s.starts_with('-') {
                                        let __abs = U256::from_str_radix(&__s[1..], 10)
                                            .unwrap_or(U256::ZERO);
                                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                        I256::try_from(__v).unwrap()
                                    } else {
                                        let __u =
                                            U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                        I256::from_raw(__u)
                                    }
                                });
                                arithmetic::mul(ctx, &__lhs, &__rhs, 256u16, false)?
                            };
                            {
                                let __arith_guard =
                                    unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                                result = {
                                    let __lhs = result.clone();
                                    let __rhs = chr.clone();
                                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                                };
                            }
                        }
                    }
                    {
                        let __new_val = arithmetic::increment(ctx, &i.clone(), 256u16, false)?;
                        i = __new_val.clone();
                        __new_val
                    };
                }
            }
            return Ok(Value::Tuple(vec![Value::Bool(true), result.clone()]));
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn parse_address_46171(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 = Value::int(256u16, {
                    let __s: &str = "0";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_2 = match &input.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                parse_address_46202(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Default)
    }
    pub fn parse_address_46202(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let __tup_155 = {
                let __arg_0 = input.clone();
                let __arg_1 = begin.clone();
                let __arg_2 = end.clone();
                try_parse_address_46327(ctx, __arg_0, __arg_1, __arg_2)?
            };
            let mut success = __tup_155.tuple_get(0usize);
            let mut value = __tup_155.tuple_get(1usize);
            if (Value::Bool(!(success.clone()).is_true())).is_true() {
                return Err(abi::encode_custom_error("StringsInvalidAddressFormat", &[]));
            }
            return Ok(value.clone());
        }
        Ok(Value::Default)
    }
    pub fn try_parse_address_46223(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut value = Value::Address(alloy_primitives::Address::ZERO);
        {
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 = Value::int(256u16, {
                    let __s: &str = "0";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_2 = match &input.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                try_parse_address_46327(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn try_parse_address_46327(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut value = Value::Address(alloy_primitives::Address::ZERO);
        {
            if (Value::Bool(
                (comparison::gt(
                    &end.clone(),
                    &match &input.clone() {
                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                        Value::Uint { val, .. } if !val.is_zero() => {
                            Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                        }
                        _ => Value::uint(256, U256::ZERO),
                    },
                    false,
                ))
                .is_true()
                    || (comparison::gt(&begin.clone(), &end.clone(), false)).is_true(),
            ))
            .is_true()
            {
                return Ok(Value::Tuple(vec![
                    Value::Bool(false),
                    cast::uint_to_address(
                        &(Value::int(256u16, {
                            let __s: &str = "0";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        })),
                    )?,
                ]));
            }
            let mut hasPrefix: Value = Value::Bool(
                (comparison::gt(
                    &end.clone(),
                    &{
                        let __l = begin.clone();
                        let __r = Value::int(256u16, {
                            let __s: &str = "1";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        });
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    },
                    false,
                ))
                .is_true()
                    && (comparison::eq(
                        &cast::cast_fixed_bytes(
                            &({
                                let __arg_0 = input.clone();
                                let __arg_1 = begin.clone();
                                _unsafe_read_bytes_offset_46607(ctx, __arg_0, __arg_1)?
                            }),
                            2u8,
                        )?,
                        &cast::cast_fixed_bytes(&(Value::String("0x".to_string())), 2u8)?,
                    ))
                    .is_true(),
            );
            let mut expectedLength: Value = {
                let __l = Value::int(256u16, {
                    let __s: &str = "40";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __r = {
                    let __l = {
                        let __arg_0 = hasPrefix.clone();
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    };
                    let __r = Value::int(256u16, {
                        let __s: &str = "2";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    });
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                };
                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
            };
            if (comparison::eq(
                &{
                    let __l = end.clone();
                    let __r = begin.clone();
                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                },
                &expectedLength.clone(),
            ))
            .is_true()
            {
                let __tup_156 = {
                    let __arg_0 = input.clone();
                    let __arg_1 = begin.clone();
                    let __arg_2 = end.clone();
                    _try_parse_hex_uint_unchecked_bounds_46152(ctx, __arg_0, __arg_1, __arg_2)?
                };
                let mut s = __tup_156.tuple_get(0usize);
                let mut v = __tup_156.tuple_get(1usize);
                return Ok(Value::Tuple(vec![
                    s.clone(),
                    cast::uint_to_address(&(cast::cast_uint(&(v.clone()), 160u16)?))?,
                ]));
            } else {
                return Ok(Value::Tuple(vec![
                    Value::Bool(false),
                    cast::uint_to_address(
                        &(Value::int(256u16, {
                            let __s: &str = "0";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        })),
                    )?,
                ]));
            }
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn _try_parse_chr_46387(ctx: &mut ExecCtx, mut chr: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut value: Value = cast::cast_uint(&(chr.clone()), 8u16)?;
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                if (Value::Bool(
                    (comparison::gt(
                        &value.clone(),
                        &Value::int(256u16, {
                            let __s: &str = "47";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        }),
                        false,
                    ))
                    .is_true()
                        && (comparison::lt(
                            &value.clone(),
                            &Value::int(256u16, {
                                let __s: &str = "58";
                                if __s.starts_with('-') {
                                    let __abs =
                                        U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                } else if let Ok(__v) = __s.parse::<i128>() {
                                    I256::try_from(__v).unwrap()
                                } else {
                                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(__u)
                                }
                            }),
                            false,
                        ))
                        .is_true(),
                ))
                .is_true()
                {
                    value = {
                        let __lhs = value.clone();
                        let __rhs = Value::int(256u16, {
                            let __s: &str = "48";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        });
                        arithmetic::sub(ctx, &__lhs, &__rhs, 8u16, false)?
                    };
                } else {
                    if (Value::Bool(
                        (comparison::gt(
                            &value.clone(),
                            &Value::int(256u16, {
                                let __s: &str = "96";
                                if __s.starts_with('-') {
                                    let __abs =
                                        U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                } else if let Ok(__v) = __s.parse::<i128>() {
                                    I256::try_from(__v).unwrap()
                                } else {
                                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(__u)
                                }
                            }),
                            false,
                        ))
                        .is_true()
                            && (comparison::lt(
                                &value.clone(),
                                &Value::int(256u16, {
                                    let __s: &str = "103";
                                    if __s.starts_with('-') {
                                        let __abs = U256::from_str_radix(&__s[1..], 10)
                                            .unwrap_or(U256::ZERO);
                                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                        I256::try_from(__v).unwrap()
                                    } else {
                                        let __u =
                                            U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                        I256::from_raw(__u)
                                    }
                                }),
                                false,
                            ))
                            .is_true(),
                    ))
                    .is_true()
                    {
                        value = {
                            let __lhs = value.clone();
                            let __rhs = Value::int(256u16, {
                                let __s: &str = "87";
                                if __s.starts_with('-') {
                                    let __abs =
                                        U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                } else if let Ok(__v) = __s.parse::<i128>() {
                                    I256::try_from(__v).unwrap()
                                } else {
                                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(__u)
                                }
                            });
                            arithmetic::sub(ctx, &__lhs, &__rhs, 8u16, false)?
                        };
                    } else {
                        if (Value::Bool(
                            (comparison::gt(
                                &value.clone(),
                                &Value::int(256u16, {
                                    let __s: &str = "64";
                                    if __s.starts_with('-') {
                                        let __abs = U256::from_str_radix(&__s[1..], 10)
                                            .unwrap_or(U256::ZERO);
                                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                        I256::try_from(__v).unwrap()
                                    } else {
                                        let __u =
                                            U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                        I256::from_raw(__u)
                                    }
                                }),
                                false,
                            ))
                            .is_true()
                                && (comparison::lt(
                                    &value.clone(),
                                    &Value::int(256u16, {
                                        let __s: &str = "71";
                                        if __s.starts_with('-') {
                                            let __abs = U256::from_str_radix(&__s[1..], 10)
                                                .unwrap_or(U256::ZERO);
                                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                        } else if let Ok(__v) = __s.parse::<i128>() {
                                            I256::try_from(__v).unwrap()
                                        } else {
                                            let __u =
                                                U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                            I256::from_raw(__u)
                                        }
                                    }),
                                    false,
                                ))
                                .is_true(),
                        ))
                        .is_true()
                        {
                            value = {
                                let __lhs = value.clone();
                                let __rhs = Value::int(256u16, {
                                    let __s: &str = "55";
                                    if __s.starts_with('-') {
                                        let __abs = U256::from_str_radix(&__s[1..], 10)
                                            .unwrap_or(U256::ZERO);
                                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                        I256::try_from(__v).unwrap()
                                    } else {
                                        let __u =
                                            U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                        I256::from_raw(__u)
                                    }
                                });
                                arithmetic::sub(ctx, &__lhs, &__rhs, 8u16, false)?
                            };
                        } else {
                            return Ok(Value::uint(
                                8u16,
                                (U256::from(1u64) << 8u16) - U256::from(1u64),
                            ));
                        }
                    }
                }
            }
            return Ok(value.clone());
        }
        Ok(Value::Default)
    }
    pub fn escape_json_46595(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut buffer: Value = input.clone();
            let mut output: Value = Value::Bytes(Vec::new());
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                output = match &output {
                    Value::Uint { .. } => output.clone(),
                    _ => {
                        let __bytes_data = output.to_bytes();
                        let __ptr = yul_ops::mload(&mut __mem, U256::from(0x40u64));
                        let __ptr = if __ptr.is_zero() {
                            U256::from(0x80u64)
                        } else {
                            __ptr
                        };
                        yul_ops::mstore(&mut __mem, __ptr, U256::from(__bytes_data.len()));
                        __mem.write_bytes(
                            (__ptr + U256::from(32u64)).to::<u64>() as usize,
                            &__bytes_data,
                        );
                        let __new_fp = __ptr
                            + U256::from(32u64)
                            + U256::from((__bytes_data.len() + 31) / 32 * 32);
                        yul_ops::mstore(&mut __mem, U256::from(0x40u64), __new_fp);
                        Value::uint(256u16, __ptr)
                    }
                };
                {
                    output = Value::uint(256u16, {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    });
                }
                ctx.mem = __mem;
            }
            let mut outputLength: Value = Value::int(256u16, {
                let __s: &str = "0";
                if __s.starts_with('-') {
                    let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                } else if let Ok(__v) = __s.parse::<i128>() {
                    I256::try_from(__v).unwrap()
                } else {
                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                    I256::from_raw(__u)
                }
            });
            {
                let mut i: Value = Value::int(256u16, {
                    let __s: &str = "0";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                '__for_loop_0: loop {
                    if !({
                        let __c = comparison::lt(
                            &i.clone(),
                            &match &buffer.clone() {
                                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                                Value::String(s) => Value::uint(256, U256::from(s.len())),
                                Value::Uint { val, .. } if !val.is_zero() => {
                                    Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                                }
                                _ => Value::uint(256, U256::ZERO),
                            },
                            false,
                        );
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            let mut char: Value = cast::cast_uint(
                                &(cast::cast_fixed_bytes(
                                    &({
                                        let __arg_0 = buffer.clone();
                                        let __arg_1 = i.clone();
                                        _unsafe_read_bytes_offset_46607(ctx, __arg_0, __arg_1)?
                                    }),
                                    1u8,
                                )?),
                                8u16,
                            )?;
                            if (comparison::ne(
                                &bitwise::and(
                                    &SPECIAL_CHARS_LOOKUP(),
                                    &bitwise::shl(
                                        &Value::int(256u16, {
                                            let __s: &str = "1";
                                            if __s.starts_with('-') {
                                                let __abs = U256::from_str_radix(&__s[1..], 10)
                                                    .unwrap_or(U256::ZERO);
                                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                            } else if let Ok(__v) = __s.parse::<i128>() {
                                                I256::try_from(__v).unwrap()
                                            } else {
                                                let __u = U256::from_str_radix(__s, 10)
                                                    .unwrap_or(U256::ZERO);
                                                I256::from_raw(__u)
                                            }
                                        }),
                                        &char.clone(),
                                        256u16,
                                    ),
                                    256u16,
                                ),
                                &Value::int(256u16, {
                                    let __s: &str = "0";
                                    if __s.starts_with('-') {
                                        let __abs = U256::from_str_radix(&__s[1..], 10)
                                            .unwrap_or(U256::ZERO);
                                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                        I256::try_from(__v).unwrap()
                                    } else {
                                        let __u =
                                            U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                        I256::from_raw(__u)
                                    }
                                }),
                            ))
                            .is_true()
                            {
                                {
                                    let __arg_0 = output.clone();
                                    let __arg_1 = {
                                        let __old_val = outputLength.clone();
                                        let __new_val =
                                            arithmetic::increment(ctx, &__old_val, 256u16, false)?;
                                        outputLength = __new_val;
                                        __old_val
                                    };
                                    let __arg_2 = Value::String("\\".to_string());
                                    _unsafe_write_bytes_offset_46619(
                                        ctx, __arg_0, __arg_1, __arg_2,
                                    )?
                                };
                                if (comparison::eq(
                                    &char.clone(),
                                    &Value::int(
                                        256u16,
                                        I256::from_raw(U256::from_str_radix("08", 16).unwrap()),
                                    ),
                                ))
                                .is_true()
                                {
                                    {
                                        let __arg_0 = output.clone();
                                        let __arg_1 = {
                                            let __old_val = outputLength.clone();
                                            let __new_val = arithmetic::increment(
                                                ctx, &__old_val, 256u16, false,
                                            )?;
                                            outputLength = __new_val;
                                            __old_val
                                        };
                                        let __arg_2 = Value::String("b".to_string());
                                        _unsafe_write_bytes_offset_46619(
                                            ctx, __arg_0, __arg_1, __arg_2,
                                        )?
                                    };
                                } else {
                                    if (comparison::eq(
                                        &char.clone(),
                                        &Value::int(
                                            256u16,
                                            I256::from_raw(U256::from_str_radix("09", 16).unwrap()),
                                        ),
                                    ))
                                    .is_true()
                                    {
                                        {
                                            let __arg_0 = output.clone();
                                            let __arg_1 = {
                                                let __old_val = outputLength.clone();
                                                let __new_val = arithmetic::increment(
                                                    ctx, &__old_val, 256u16, false,
                                                )?;
                                                outputLength = __new_val;
                                                __old_val
                                            };
                                            let __arg_2 = Value::String("t".to_string());
                                            _unsafe_write_bytes_offset_46619(
                                                ctx, __arg_0, __arg_1, __arg_2,
                                            )?
                                        };
                                    } else {
                                        if (comparison::eq(
                                            &char.clone(),
                                            &Value::int(
                                                256u16,
                                                I256::from_raw(
                                                    U256::from_str_radix("0a", 16).unwrap(),
                                                ),
                                            ),
                                        ))
                                        .is_true()
                                        {
                                            {
                                                let __arg_0 = output.clone();
                                                let __arg_1 = {
                                                    let __old_val = outputLength.clone();
                                                    let __new_val = arithmetic::increment(
                                                        ctx, &__old_val, 256u16, false,
                                                    )?;
                                                    outputLength = __new_val;
                                                    __old_val
                                                };
                                                let __arg_2 = Value::String("n".to_string());
                                                _unsafe_write_bytes_offset_46619(
                                                    ctx, __arg_0, __arg_1, __arg_2,
                                                )?
                                            };
                                        } else {
                                            if (comparison::eq(
                                                &char.clone(),
                                                &Value::int(
                                                    256u16,
                                                    I256::from_raw(
                                                        U256::from_str_radix("0c", 16).unwrap(),
                                                    ),
                                                ),
                                            ))
                                            .is_true()
                                            {
                                                {
                                                    let __arg_0 = output.clone();
                                                    let __arg_1 = {
                                                        let __old_val = outputLength.clone();
                                                        let __new_val = arithmetic::increment(
                                                            ctx, &__old_val, 256u16, false,
                                                        )?;
                                                        outputLength = __new_val;
                                                        __old_val
                                                    };
                                                    let __arg_2 = Value::String("f".to_string());
                                                    _unsafe_write_bytes_offset_46619(
                                                        ctx, __arg_0, __arg_1, __arg_2,
                                                    )?
                                                };
                                            } else {
                                                if (comparison::eq(
                                                    &char.clone(),
                                                    &Value::int(
                                                        256u16,
                                                        I256::from_raw(
                                                            U256::from_str_radix("0d", 16).unwrap(),
                                                        ),
                                                    ),
                                                ))
                                                .is_true()
                                                {
                                                    {
                                                        let __arg_0 = output.clone();
                                                        let __arg_1 = {
                                                            let __old_val = outputLength.clone();
                                                            let __new_val = arithmetic::increment(
                                                                ctx, &__old_val, 256u16, false,
                                                            )?;
                                                            outputLength = __new_val;
                                                            __old_val
                                                        };
                                                        let __arg_2 =
                                                            Value::String("r".to_string());
                                                        _unsafe_write_bytes_offset_46619(
                                                            ctx, __arg_0, __arg_1, __arg_2,
                                                        )?
                                                    };
                                                } else {
                                                    if (comparison::eq(
                                                        &char.clone(),
                                                        &Value::int(
                                                            256u16,
                                                            I256::from_raw(
                                                                U256::from_str_radix("5c", 16)
                                                                    .unwrap(),
                                                            ),
                                                        ),
                                                    ))
                                                    .is_true()
                                                    {
                                                        {
                                                            let __arg_0 = output.clone();
                                                            let __arg_1 = {
                                                                let __old_val =
                                                                    outputLength.clone();
                                                                let __new_val =
                                                                    arithmetic::increment(
                                                                        ctx, &__old_val, 256u16,
                                                                        false,
                                                                    )?;
                                                                outputLength = __new_val;
                                                                __old_val
                                                            };
                                                            let __arg_2 =
                                                                Value::String("\\".to_string());
                                                            _unsafe_write_bytes_offset_46619(
                                                                ctx, __arg_0, __arg_1, __arg_2,
                                                            )?
                                                        };
                                                    } else {
                                                        if (comparison::eq(
                                                            &char.clone(),
                                                            &Value::int(
                                                                256u16,
                                                                I256::from_raw(
                                                                    U256::from_str_radix("22", 16)
                                                                        .unwrap(),
                                                                ),
                                                            ),
                                                        ))
                                                        .is_true()
                                                        {
                                                            {
                                                                let __arg_0 = output.clone();
                                                                let __arg_1 = {
                                                                    let __old_val =
                                                                        outputLength.clone();
                                                                    let __new_val =
                                                                        arithmetic::increment(
                                                                            ctx, &__old_val,
                                                                            256u16, false,
                                                                        )?;
                                                                    outputLength = __new_val;
                                                                    __old_val
                                                                };
                                                                let __arg_2 =
                                                                    Value::String("\"".to_string());
                                                                _unsafe_write_bytes_offset_46619(
                                                                    ctx, __arg_0, __arg_1, __arg_2,
                                                                )?
                                                            };
                                                        } else {
                                                            {
                                                                let __arg_0 = output.clone();
                                                                let __arg_1 = {
                                                                    let __old_val =
                                                                        outputLength.clone();
                                                                    let __new_val =
                                                                        arithmetic::increment(
                                                                            ctx, &__old_val,
                                                                            256u16, false,
                                                                        )?;
                                                                    outputLength = __new_val;
                                                                    __old_val
                                                                };
                                                                let __arg_2 =
                                                                    Value::String("u".to_string());
                                                                _unsafe_write_bytes_offset_46619(
                                                                    ctx, __arg_0, __arg_1, __arg_2,
                                                                )?
                                                            };
                                                            {
                                                                let __arg_0 = output.clone();
                                                                let __arg_1 = {
                                                                    let __old_val =
                                                                        outputLength.clone();
                                                                    let __new_val =
                                                                        arithmetic::increment(
                                                                            ctx, &__old_val,
                                                                            256u16, false,
                                                                        )?;
                                                                    outputLength = __new_val;
                                                                    __old_val
                                                                };
                                                                let __arg_2 =
                                                                    Value::String("0".to_string());
                                                                _unsafe_write_bytes_offset_46619(
                                                                    ctx, __arg_0, __arg_1, __arg_2,
                                                                )?
                                                            };
                                                            {
                                                                let __arg_0 = output.clone();
                                                                let __arg_1 = {
                                                                    let __old_val =
                                                                        outputLength.clone();
                                                                    let __new_val =
                                                                        arithmetic::increment(
                                                                            ctx, &__old_val,
                                                                            256u16, false,
                                                                        )?;
                                                                    outputLength = __new_val;
                                                                    __old_val
                                                                };
                                                                let __arg_2 =
                                                                    Value::String("0".to_string());
                                                                _unsafe_write_bytes_offset_46619(
                                                                    ctx, __arg_0, __arg_1, __arg_2,
                                                                )?
                                                            };
                                                            {
                                                                let __arg_0 = output.clone();
                                                                let __arg_1 = {
                                                                    let __old_val =
                                                                        outputLength.clone();
                                                                    let __new_val =
                                                                        arithmetic::increment(
                                                                            ctx, &__old_val,
                                                                            256u16, false,
                                                                        )?;
                                                                    outputLength = __new_val;
                                                                    __old_val
                                                                };
                                                                let __arg_2 = {
                                                                    let __raw = (HEX_DIGITS())
                                                                        .to_fixed_bytes_raw();
                                                                    let __i = (bitwise :: shr (& char . clone () , & Value :: int (256u16 , { let __s : & str = "4" ; if __s . starts_with ('-') { let __abs = U256 :: from_str_radix (& __s [1 ..] , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (U256 :: ZERO . wrapping_sub (__abs)) } else if let Ok (__v) = __s . parse :: < i128 > () { I256 :: try_from (__v) . unwrap () } else { let __u = U256 :: from_str_radix (__s , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (__u) } }) , 8u16)) . to_u256 () . as_limbs () [0] as usize ;
                                                                    if __i < 16usize {
                                                                        Value::FixedBytes {
                                                                            size: 1,
                                                                            val: {
                                                                                let mut __a =
                                                                                    [0u8; 32];
                                                                                __a[0] = __raw[__i];
                                                                                __a
                                                                            },
                                                                        }
                                                                    } else {
                                                                        Value::Default
                                                                    }
                                                                };
                                                                _unsafe_write_bytes_offset_46619(
                                                                    ctx, __arg_0, __arg_1, __arg_2,
                                                                )?
                                                            };
                                                            {
                                                                let __arg_0 = output.clone();
                                                                let __arg_1 = {
                                                                    let __old_val =
                                                                        outputLength.clone();
                                                                    let __new_val =
                                                                        arithmetic::increment(
                                                                            ctx, &__old_val,
                                                                            256u16, false,
                                                                        )?;
                                                                    outputLength = __new_val;
                                                                    __old_val
                                                                };
                                                                let __arg_2 = {
                                                                    let __raw = (HEX_DIGITS())
                                                                        .to_fixed_bytes_raw();
                                                                    let __i = (bitwise :: and (& char . clone () , & Value :: int (256u16 , I256 :: from_raw (U256 :: from_str_radix ("0f" , 16) . unwrap ())) , 8u16)) . to_u256 () . as_limbs () [0] as usize ;
                                                                    if __i < 16usize {
                                                                        Value::FixedBytes {
                                                                            size: 1,
                                                                            val: {
                                                                                let mut __a =
                                                                                    [0u8; 32];
                                                                                __a[0] = __raw[__i];
                                                                                __a
                                                                            },
                                                                        }
                                                                    } else {
                                                                        Value::Default
                                                                    }
                                                                };
                                                                _unsafe_write_bytes_offset_46619(
                                                                    ctx, __arg_0, __arg_1, __arg_2,
                                                                )?
                                                            };
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                {
                                    let __arg_0 = output.clone();
                                    let __arg_1 = {
                                        let __old_val = outputLength.clone();
                                        let __new_val =
                                            arithmetic::increment(ctx, &__old_val, 256u16, false)?;
                                        outputLength = __new_val;
                                        __old_val
                                    };
                                    let __arg_2 = cast::cast_fixed_bytes(&(char.clone()), 1u8)?;
                                    _unsafe_write_bytes_offset_46619(
                                        ctx, __arg_0, __arg_1, __arg_2,
                                    )?
                                };
                            }
                        }
                    }
                    {
                        let __new_val = arithmetic::increment(ctx, &i.clone(), 256u16, false)?;
                        i = __new_val.clone();
                        __new_val
                    };
                }
            }
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                output = match &output {
                    Value::Uint { .. } => output.clone(),
                    _ => {
                        let __bytes_data = output.to_bytes();
                        let __ptr = yul_ops::mload(&mut __mem, U256::from(0x40u64));
                        let __ptr = if __ptr.is_zero() {
                            U256::from(0x80u64)
                        } else {
                            __ptr
                        };
                        yul_ops::mstore(&mut __mem, __ptr, U256::from(__bytes_data.len()));
                        __mem.write_bytes(
                            (__ptr + U256::from(32u64)).to::<u64>() as usize,
                            &__bytes_data,
                        );
                        let __new_fp = __ptr
                            + U256::from(32u64)
                            + U256::from((__bytes_data.len() + 31) / 32 * 32);
                        yul_ops::mstore(&mut __mem, U256::from(0x40u64), __new_fp);
                        Value::uint(256u16, __ptr)
                    }
                };
                {
                    {
                        let __yul_arg_0 = output.to_u256();
                        let __yul_arg_1 = outputLength.to_u256();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        let __yul_arg_1 = yul_ops::add(
                            output.to_u256(),
                            yul_ops::add(
                                outputLength.to_u256(),
                                U256::from_str_radix("20", 16).unwrap(),
                            ),
                        );
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                }
                ctx.mem = __mem;
            }
            return Ok({
                let __ptr = output.to_u256();
                let __len = yul_ops::mload(&mut ctx.mem, __ptr).to::<u64>() as usize;
                let __data = ctx
                    .mem
                    .read_bytes((__ptr + U256::from(32u64)).to::<u64>() as usize, __len);
                Value::Bytes(__data)
            });
        }
        Ok(Value::Default)
    }
    pub fn _unsafe_read_bytes_offset_46607(
        ctx: &mut ExecCtx,
        mut buffer: Value,
        mut offset: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut value = Value::fixed_bytes(32u8, &[]);
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                buffer = match &buffer {
                    Value::Uint { .. } => buffer.clone(),
                    _ => {
                        let __bytes_data = buffer.to_bytes();
                        let __ptr = yul_ops::mload(&mut __mem, U256::from(0x40u64));
                        let __ptr = if __ptr.is_zero() {
                            U256::from(0x80u64)
                        } else {
                            __ptr
                        };
                        yul_ops::mstore(&mut __mem, __ptr, U256::from(__bytes_data.len()));
                        __mem.write_bytes(
                            (__ptr + U256::from(32u64)).to::<u64>() as usize,
                            &__bytes_data,
                        );
                        let __new_fp = __ptr
                            + U256::from(32u64)
                            + U256::from((__bytes_data.len() + 31) / 32 * 32);
                        yul_ops::mstore(&mut __mem, U256::from(0x40u64), __new_fp);
                        Value::uint(256u16, __ptr)
                    }
                };
                {
                    value = Value::uint(256u16, {
                        let __yul_arg_0 = yul_ops::add(
                            yul_ops::add(buffer.to_u256(), U256::from_str_radix("20", 16).unwrap()),
                            offset.to_u256(),
                        );
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    });
                }
                if let Value::Uint { val: __v, .. } = &value {
                    let __be = __v.to_be_bytes::<32>();
                    value = Value::FixedBytes {
                        size: 32,
                        val: __be,
                    };
                }
                ctx.mem = __mem;
            }
        }
        Ok(value)
    }
    pub fn _unsafe_write_bytes_offset_46619(
        ctx: &mut ExecCtx,
        mut buffer: Value,
        mut offset: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                buffer = match &buffer {
                    Value::Uint { .. } => buffer.clone(),
                    _ => {
                        let __bytes_data = buffer.to_bytes();
                        let __ptr = yul_ops::mload(&mut __mem, U256::from(0x40u64));
                        let __ptr = if __ptr.is_zero() {
                            U256::from(0x80u64)
                        } else {
                            __ptr
                        };
                        yul_ops::mstore(&mut __mem, __ptr, U256::from(__bytes_data.len()));
                        __mem.write_bytes(
                            (__ptr + U256::from(32u64)).to::<u64>() as usize,
                            &__bytes_data,
                        );
                        let __new_fp = __ptr
                            + U256::from(32u64)
                            + U256::from((__bytes_data.len() + 31) / 32 * 32);
                        yul_ops::mstore(&mut __mem, U256::from(0x40u64), __new_fp);
                        Value::uint(256u16, __ptr)
                    }
                };
                {
                    {
                        let __yul_arg_0 = yul_ops::add(
                            yul_ops::add(buffer.to_u256(), U256::from_str_radix("20", 16).unwrap()),
                            offset.to_u256(),
                        );
                        let __yul_arg_1 = yul_ops::shr(
                            U256::from_str_radix("248", 10).unwrap_or(U256::ZERO),
                            value.to_u256(),
                        );
                        yul_ops::mstore8(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                }
                if let Value::Uint { val: __v, .. } = &value {
                    let __be = __v.to_be_bytes::<32>();
                    value = Value::FixedBytes { size: 1, val: __be };
                }
                ctx.mem = __mem;
            }
        }
        Ok(())
    }
}
