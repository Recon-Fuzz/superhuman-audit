pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::math::math::Math;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::math::safecast::SafeCast;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::math::signedmath::SignedMath;
use crate::*;
pub mod Strings {
    use super::*;
    #[allow(non_snake_case)]
    pub fn HEX_DIGITS() -> Value {
        (|| -> EngineResult<Value> { Ok(Value::String("0123456789abcdef".to_string())) })()
            .expect("constant evaluation failed")
    }
    #[allow(non_snake_case)]
    pub fn ADDRESS_LENGTH() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::uint(
                256u16,
                U256::from_str_radix("20", 10).unwrap_or(U256::ZERO),
            ))
        })()
        .expect("constant evaluation failed")
    }
    #[allow(non_snake_case)]
    pub fn SPECIAL_CHARS_LOOKUP() -> Value {
        (|| -> EngineResult<Value> {
            Ok(bitwise::or(
                &bitwise::or(
                    &bitwise::or(
                        &bitwise::or(
                            &bitwise::or(
                                &bitwise::or(
                                    &bitwise::shl(
                                        &Value::uint(
                                            256u16,
                                            U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                                        ),
                                        &Value::uint(
                                            256u16,
                                            U256::from_str_radix("08", 16).unwrap(),
                                        ),
                                        256u16,
                                    ),
                                    &bitwise::shl(
                                        &Value::uint(
                                            256u16,
                                            U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                                        ),
                                        &Value::uint(
                                            256u16,
                                            U256::from_str_radix("09", 16).unwrap(),
                                        ),
                                        256u16,
                                    ),
                                    256u16,
                                ),
                                &bitwise::shl(
                                    &Value::uint(
                                        256u16,
                                        U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                                    ),
                                    &Value::uint(256u16, U256::from_str_radix("0a", 16).unwrap()),
                                    256u16,
                                ),
                                256u16,
                            ),
                            &bitwise::shl(
                                &Value::uint(
                                    256u16,
                                    U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                                ),
                                &Value::uint(256u16, U256::from_str_radix("0c", 16).unwrap()),
                                256u16,
                            ),
                            256u16,
                        ),
                        &bitwise::shl(
                            &Value::uint(
                                256u16,
                                U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                            ),
                            &Value::uint(256u16, U256::from_str_radix("0d", 16).unwrap()),
                            256u16,
                        ),
                        256u16,
                    ),
                    &bitwise::shl(
                        &Value::uint(256u16, U256::from_str_radix("1", 10).unwrap_or(U256::ZERO)),
                        &Value::uint(256u16, U256::from_str_radix("22", 16).unwrap()),
                        256u16,
                    ),
                    256u16,
                ),
                &bitwise::shl(
                    &Value::uint(256u16, U256::from_str_radix("1", 10).unwrap_or(U256::ZERO)),
                    &Value::uint(256u16, U256::from_str_radix("5c", 16).unwrap()),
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
            Ok(Value::uint(
                256u16,
                (Value::uint(256u16, U256::from_str_radix("2", 10).unwrap_or(U256::ZERO)))
                    .to_u256()
                    .wrapping_pow(
                        (Value::uint(
                            256u16,
                            U256::from_str_radix("255", 10).unwrap_or(U256::ZERO),
                        ))
                        .to_u256(),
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
    pub fn to_string_43596(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut __mem = sol_sym_engine::memory::Memory::new();
        {
            {
                let __saved_arith = ctx.arith_mode;
                ctx.arith_mode = ArithMode::Unchecked;
                let mut length: Value = {
                    let __l = {
                        let __arg_0 = value.clone();
                        Math::log10_46373(ctx, __arg_0)?
                    };
                    let __r =
                        Value::uint(256u16, U256::from_str_radix("1", 10).unwrap_or(U256::ZERO));
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let mut buffer: Value = Value::Array(vec![
                    Value::Default;
                    (length.clone()).to_u256().as_limbs()[0]
                        as usize
                ]);
                let mut ptr: Value = Value::uint(256u16, U256::ZERO);
                {
                    let mut buffer: U256 = {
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
                        __ptr
                    };
                    {
                        ptr = Value::uint(
                            256u16,
                            yul_ops::add(
                                buffer,
                                yul_ops::add(
                                    U256::from_str_radix("32", 10).unwrap_or(U256::ZERO),
                                    length.to_u256(),
                                ),
                            ),
                        );
                    }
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
                    value = {
                        let __rhs = Value::uint(
                            256u16,
                            U256::from_str_radix("10", 10).unwrap_or(U256::ZERO),
                        );
                        arithmetic::div(ctx, &value.clone(), &__rhs, 256u16, false)?
                    };
                    if (comparison::eq(
                        &value.clone(),
                        &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    ))
                    .is_true()
                    {
                        break;
                    }
                }
                return Ok(buffer.clone());
                ctx.arith_mode = __saved_arith;
            }
        }
    }
    pub fn to_string_signed_43622(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            return Ok({
                let mut __result = Vec::new();
                __result.extend_from_slice(
                    &(if (comparison::lt(
                        &value.clone(),
                        &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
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
                            SignedMath::abs_48449(ctx, __arg_0)?
                        };
                        to_string_43596(ctx, __arg_0)?
                    })
                    .to_bytes(),
                );
                Value::Bytes(__result)
            });
        }
    }
    pub fn to_hex_string_43642(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            {
                let __saved_arith = ctx.arith_mode;
                ctx.arith_mode = ArithMode::Unchecked;
                return Ok({
                    let __arg_0 = value.clone();
                    let __arg_1 = {
                        let __l = {
                            let __arg_0 = value.clone();
                            Math::log256_46484(ctx, __arg_0)?
                        };
                        let __r = Value::uint(
                            256u16,
                            U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                        );
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    };
                    to_hex_string_43725(ctx, __arg_0, __arg_1)?
                });
                ctx.arith_mode = __saved_arith;
            }
        }
    }
    pub fn to_hex_string_43725(
        ctx: &mut ExecCtx,
        mut value: Value,
        mut length: Value,
    ) -> EngineResult<Value> {
        {
            let mut localValue: Value = value.clone();
            let mut buffer: Value = Value::Bytes(vec![
                0u8;
                ({
                    let __l = {
                        let __l = Value::uint(
                            256u16,
                            U256::from_str_radix("2", 10).unwrap_or(U256::ZERO),
                        );
                        let __r = length.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r =
                        Value::uint(256u16, U256::from_str_radix("2", 10).unwrap_or(U256::ZERO));
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                })
                .to_u256()
                .as_limbs()[0] as usize
            ]);
            {
                let __val = Value::String("0".to_string());
                array::value_array_set(
                    &mut buffer,
                    &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    __val.clone(),
                )?;
            };
            {
                let __val = Value::String("x".to_string());
                array::value_array_set(
                    &mut buffer,
                    &Value::uint(256u16, U256::from_str_radix("1", 10).unwrap_or(U256::ZERO)),
                    __val.clone(),
                )?;
            };
            {
                let mut i: Value = {
                    let __l = {
                        let __l = Value::uint(
                            256u16,
                            U256::from_str_radix("2", 10).unwrap_or(U256::ZERO),
                        );
                        let __r = length.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r =
                        Value::uint(256u16, U256::from_str_radix("1", 10).unwrap_or(U256::ZERO));
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                loop {
                    if !({
                        let __c = comparison::gt(
                            &i.clone(),
                            &Value::uint(
                                256u16,
                                U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                            ),
                            false,
                        );
                        __c.is_true()
                    }) {
                        break;
                    }
                    {
                        {
                            let __val = {
                                let __raw = (HEX_DIGITS()).to_fixed_bytes_raw();
                                let __i = (bitwise::and(
                                    &localValue.clone(),
                                    &Value::uint(256u16, U256::from_str_radix("f", 16).unwrap()),
                                    256u16,
                                ))
                                .to_u256()
                                .as_limbs()[0] as usize;
                                if __i < 16usize {
                                    Value::FixedBytes {
                                        size: 1,
                                        val: {
                                            let mut __a = [0u8; 32];
                                            __a[31] = __raw[__i];
                                            __a
                                        },
                                    }
                                } else {
                                    Value::Default
                                }
                            };
                            array::value_array_set(&mut buffer, &i.clone(), __val.clone())?;
                        };
                        localValue = bitwise::shr(
                            &localValue.clone(),
                            &Value::uint(
                                256u16,
                                U256::from_str_radix("4", 10).unwrap_or(U256::ZERO),
                            ),
                            256u16,
                        );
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
                &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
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
    }
    pub fn to_hex_string_43745(ctx: &mut ExecCtx, mut addr: Value) -> EngineResult<Value> {
        {
            return Ok({
                let __arg_0 =
                    cast::cast_uint(&(cast::cast_uint(&(addr.clone()), 160u16)?), 256u16)?;
                let __arg_1 = ADDRESS_LENGTH();
                to_hex_string_43725(ctx, __arg_0, __arg_1)?
            });
        }
    }
    pub fn to_checksum_hex_string_43810(ctx: &mut ExecCtx, mut addr: Value) -> EngineResult<Value> {
        let mut __mem = sol_sym_engine::memory::Memory::new();
        {
            let mut buffer: Value = {
                let __arg_0 = addr.clone();
                to_hex_string_43745(ctx, __arg_0)?
            };
            let mut hashValue: Value = Value::uint(256u16, U256::ZERO);
            {
                let mut buffer: U256 = {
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
                    let __new_fp =
                        __ptr + U256::from(32u64) + U256::from((__bytes_data.len() + 31) / 32 * 32);
                    yul_ops::mstore(&mut __mem, U256::from(0x40u64), __new_fp);
                    __ptr
                };
                {
                    hashValue = Value::uint(
                        256u16,
                        yul_ops::shr(U256::from_str_radix("96", 10).unwrap_or(U256::ZERO), {
                            let __yul_arg_0 =
                                yul_ops::add(buffer, U256::from_str_radix("22", 16).unwrap());
                            let __yul_arg_1 = U256::from_str_radix("40", 10).unwrap_or(U256::ZERO);
                            yul_ops::yul_keccak256(&mut __mem, __yul_arg_0, __yul_arg_1)
                        }),
                    );
                }
            }
            {
                let mut i: Value =
                    Value::uint(256u16, U256::from_str_radix("41", 10).unwrap_or(U256::ZERO));
                loop {
                    if !({
                        let __c = comparison::gt(
                            &i.clone(),
                            &Value::uint(
                                256u16,
                                U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                            ),
                            false,
                        );
                        __c.is_true()
                    }) {
                        break;
                    }
                    {
                        if (Value::Bool(
                            (comparison::gt(
                                &bitwise::and(
                                    &hashValue.clone(),
                                    &Value::uint(256u16, U256::from_str_radix("f", 16).unwrap()),
                                    256u16,
                                ),
                                &Value::uint(
                                    256u16,
                                    U256::from_str_radix("7", 10).unwrap_or(U256::ZERO),
                                ),
                                false,
                            ))
                            .is_true()
                                && (comparison::gt(
                                    &cast::cast_uint(
                                        &(array::value_array_get(&buffer.clone(), &i.clone())?),
                                        8u16,
                                    )?,
                                    &Value::uint(
                                        256u16,
                                        U256::from_str_radix("96", 10).unwrap_or(U256::ZERO),
                                    ),
                                    false,
                                ))
                                .is_true(),
                        ))
                        .is_true()
                        {
                            {
                                let __val = bitwise::xor(
                                    &array::value_array_get(&buffer.clone(), &i.clone())?,
                                    &Value::uint(256u16, U256::from_str_radix("20", 16).unwrap()),
                                    8u16,
                                );
                                array::value_array_set(&mut buffer, &i.clone(), __val.clone())?;
                            };
                        }
                        hashValue = bitwise::shr(
                            &hashValue.clone(),
                            &Value::uint(
                                256u16,
                                U256::from_str_radix("4", 10).unwrap_or(U256::ZERO),
                            ),
                            256u16,
                        );
                    }
                    {
                        let __new_val = arithmetic::decrement(ctx, &i.clone(), 256u16, false)?;
                        i = __new_val.clone();
                        __new_val
                    };
                }
            }
            return Ok(buffer.clone());
        }
    }
    pub fn equal_43847(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        {
            return Ok(Value::Bool(
                (comparison::eq(
                    &match &a.clone() {
                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                        _ => Value::uint(256, U256::ZERO),
                    },
                    &match &b.clone() {
                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                        _ => Value::uint(256, U256::ZERO),
                    },
                ))
                .is_true()
                    && (comparison::eq(
                        &Value::FixedBytes {
                            size: 32,
                            val: alloy_primitives::keccak256(&a.clone().to_bytes()).0,
                        },
                        &Value::FixedBytes {
                            size: 32,
                            val: alloy_primitives::keccak256(&b.clone().to_bytes()).0,
                        },
                    ))
                    .is_true(),
            ));
        }
    }
    pub fn parse_uint_43866(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        {
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 =
                    Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO));
                let __arg_2 = match &input.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    _ => Value::uint(256, U256::ZERO),
                };
                parse_uint_43897(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
    }
    pub fn parse_uint_43897(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        {
            let __tup_108 = {
                let __arg_0 = input.clone();
                let __arg_1 = begin.clone();
                let __arg_2 = end.clone();
                try_parse_uint_43955(ctx, __arg_0, __arg_1, __arg_2)?
            };
            let mut success = __tup_108.tuple_get(0usize);
            let mut value = __tup_108.tuple_get(1usize);
            if (Value::Bool(!(success.clone()).is_true())).is_true() {
                return Err(abi::encode_custom_error("StringsInvalidChar", &[]));
            }
            return Ok(value.clone());
        }
    }
    pub fn try_parse_uint_43918(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        let mut success = Value::Bool(false);
        let mut value = Value::uint(256u16, U256::ZERO);
        {
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 =
                    Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO));
                let __arg_2 = match &input.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    _ => Value::uint(256, U256::ZERO),
                };
                _try_parse_uint_unchecked_bounds_44025(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn try_parse_uint_43955(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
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
                    Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                ]));
            }
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 = begin.clone();
                let __arg_2 = end.clone();
                _try_parse_uint_unchecked_bounds_44025(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn _try_parse_uint_unchecked_bounds_44025(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let mut success = Value::Bool(false);
        let mut value = Value::uint(256u16, U256::ZERO);
        {
            let mut buffer: Value = input.clone();
            let mut result: Value =
                Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO));
            {
                let mut i: Value = begin.clone();
                loop {
                    if !({
                        let __c = comparison::lt(&i.clone(), &end.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    {
                        let mut chr: Value = {
                            let __arg_0 = cast::cast_fixed_bytes(
                                &({
                                    let __arg_0 = buffer.clone();
                                    let __arg_1 = i.clone();
                                    _unsafe_read_bytes_offset_44883(ctx, __arg_0, __arg_1)?
                                }),
                                1u8,
                            )?;
                            _try_parse_chr_44705(ctx, __arg_0)?
                        };
                        if (comparison::gt(
                            &chr.clone(),
                            &Value::uint(
                                256u16,
                                U256::from_str_radix("9", 10).unwrap_or(U256::ZERO),
                            ),
                            false,
                        ))
                        .is_true()
                        {
                            return Ok(Value::Tuple(vec![
                                Value::Bool(false),
                                Value::uint(
                                    256u16,
                                    U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                ),
                            ]));
                        }
                        result = {
                            let __rhs = Value::uint(
                                256u16,
                                U256::from_str_radix("10", 10).unwrap_or(U256::ZERO),
                            );
                            arithmetic::mul(ctx, &result.clone(), &__rhs, 256u16, false)?
                        };
                        result = {
                            let __rhs = chr.clone();
                            arithmetic::add(ctx, &result.clone(), &__rhs, 256u16, false)?
                        };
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
    pub fn parse_int_44044(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        {
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 =
                    Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO));
                let __arg_2 = match &input.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    _ => Value::uint(256, U256::ZERO),
                };
                parse_int_44075(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
    }
    pub fn parse_int_44075(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        {
            let __tup_109 = {
                let __arg_0 = input.clone();
                let __arg_1 = begin.clone();
                let __arg_2 = end.clone();
                try_parse_int_44138(ctx, __arg_0, __arg_1, __arg_2)?
            };
            let mut success = __tup_109.tuple_get(0usize);
            let mut value = __tup_109.tuple_get(1usize);
            if (Value::Bool(!(success.clone()).is_true())).is_true() {
                return Err(abi::encode_custom_error("StringsInvalidChar", &[]));
            }
            return Ok(value.clone());
        }
    }
    pub fn try_parse_int_44096(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        let mut success = Value::Bool(false);
        let mut value = Value::int(256u16, I256::ZERO);
        {
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 =
                    Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO));
                let __arg_2 = match &input.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    _ => Value::uint(256, U256::ZERO),
                };
                _try_parse_int_unchecked_bounds_44259(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn try_parse_int_44138(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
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
                    Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                ]));
            }
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 = begin.clone();
                let __arg_2 = end.clone();
                _try_parse_int_unchecked_bounds_44259(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn _try_parse_int_unchecked_bounds_44259(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let mut success = Value::Bool(false);
        let mut value = Value::int(256u16, I256::ZERO);
        {
            let mut buffer: Value = input.clone();
            let mut sign: Value = if (comparison::eq(&begin.clone(), &end.clone())).is_true() {
                cast::cast_fixed_bytes(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    1u8,
                )?
            } else {
                cast::cast_fixed_bytes(
                    &({
                        let __arg_0 = buffer.clone();
                        let __arg_1 = begin.clone();
                        _unsafe_read_bytes_offset_44883(ctx, __arg_0, __arg_1)?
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
                SafeCast::to_uint_48305(ctx, __arg_0)?
            };
            let __tup_110 = {
                let __arg_0 = input.clone();
                let __arg_1 = {
                    let __l = begin.clone();
                    let __r = offset.clone();
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_2 = end.clone();
                try_parse_uint_43955(ctx, __arg_0, __arg_1, __arg_2)?
            };
            let mut absSuccess = __tup_110.tuple_get(0usize);
            let mut absValue = __tup_110.tuple_get(1usize);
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
                        Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    ]));
                }
            }
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn parse_hex_uint_44278(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        {
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 =
                    Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO));
                let __arg_2 = match &input.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    _ => Value::uint(256, U256::ZERO),
                };
                parse_hex_uint_44309(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
    }
    pub fn parse_hex_uint_44309(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        {
            let __tup_111 = {
                let __arg_0 = input.clone();
                let __arg_1 = begin.clone();
                let __arg_2 = end.clone();
                try_parse_hex_uint_44367(ctx, __arg_0, __arg_1, __arg_2)?
            };
            let mut success = __tup_111.tuple_get(0usize);
            let mut value = __tup_111.tuple_get(1usize);
            if (Value::Bool(!(success.clone()).is_true())).is_true() {
                return Err(abi::encode_custom_error("StringsInvalidChar", &[]));
            }
            return Ok(value.clone());
        }
    }
    pub fn try_parse_hex_uint_44330(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        let mut success = Value::Bool(false);
        let mut value = Value::uint(256u16, U256::ZERO);
        {
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 =
                    Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO));
                let __arg_2 = match &input.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    _ => Value::uint(256, U256::ZERO),
                };
                _try_parse_hex_uint_unchecked_bounds_44470(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn try_parse_hex_uint_44367(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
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
                    Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                ]));
            }
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 = begin.clone();
                let __arg_2 = end.clone();
                _try_parse_hex_uint_unchecked_bounds_44470(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn _try_parse_hex_uint_unchecked_bounds_44470(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let mut success = Value::Bool(false);
        let mut value = Value::uint(256u16, U256::ZERO);
        {
            let mut buffer: Value = input.clone();
            let mut hasPrefix: Value = Value::Bool(
                (comparison::gt(
                    &end.clone(),
                    &{
                        let __l = begin.clone();
                        let __r = Value::uint(
                            256u16,
                            U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                        );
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
                                _unsafe_read_bytes_offset_44883(ctx, __arg_0, __arg_1)?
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
                    SafeCast::to_uint_48305(ctx, __arg_0)?
                };
                let __r = Value::uint(256u16, U256::from_str_radix("2", 10).unwrap_or(U256::ZERO));
                arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
            };
            let mut result: Value =
                Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO));
            {
                let mut i: Value = {
                    let __l = begin.clone();
                    let __r = offset.clone();
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                loop {
                    if !({
                        let __c = comparison::lt(&i.clone(), &end.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    {
                        let mut chr: Value = {
                            let __arg_0 = cast::cast_fixed_bytes(
                                &({
                                    let __arg_0 = buffer.clone();
                                    let __arg_1 = i.clone();
                                    _unsafe_read_bytes_offset_44883(ctx, __arg_0, __arg_1)?
                                }),
                                1u8,
                            )?;
                            _try_parse_chr_44705(ctx, __arg_0)?
                        };
                        if (comparison::gt(
                            &chr.clone(),
                            &Value::uint(
                                256u16,
                                U256::from_str_radix("15", 10).unwrap_or(U256::ZERO),
                            ),
                            false,
                        ))
                        .is_true()
                        {
                            return Ok(Value::Tuple(vec![
                                Value::Bool(false),
                                Value::uint(
                                    256u16,
                                    U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                ),
                            ]));
                        }
                        result = {
                            let __rhs = Value::uint(
                                256u16,
                                U256::from_str_radix("16", 10).unwrap_or(U256::ZERO),
                            );
                            arithmetic::mul(ctx, &result.clone(), &__rhs, 256u16, false)?
                        };
                        {
                            let __saved_arith = ctx.arith_mode;
                            ctx.arith_mode = ArithMode::Unchecked;
                            result = {
                                let __rhs = chr.clone();
                                arithmetic::add(ctx, &result.clone(), &__rhs, 256u16, false)?
                            };
                            ctx.arith_mode = __saved_arith;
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
    pub fn parse_address_44489(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        {
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 =
                    Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO));
                let __arg_2 = match &input.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    _ => Value::uint(256, U256::ZERO),
                };
                parse_address_44520(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
    }
    pub fn parse_address_44520(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        {
            let __tup_112 = {
                let __arg_0 = input.clone();
                let __arg_1 = begin.clone();
                let __arg_2 = end.clone();
                try_parse_address_44645(ctx, __arg_0, __arg_1, __arg_2)?
            };
            let mut success = __tup_112.tuple_get(0usize);
            let mut value = __tup_112.tuple_get(1usize);
            if (Value::Bool(!(success.clone()).is_true())).is_true() {
                return Err(abi::encode_custom_error("StringsInvalidAddressFormat", &[]));
            }
            return Ok(value.clone());
        }
    }
    pub fn try_parse_address_44541(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        let mut success = Value::Bool(false);
        let mut value = Value::Address(Address::ZERO);
        {
            return Ok({
                let __arg_0 = input.clone();
                let __arg_1 =
                    Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO));
                let __arg_2 = match &input.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    _ => Value::uint(256, U256::ZERO),
                };
                try_parse_address_44645(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn try_parse_address_44645(
        ctx: &mut ExecCtx,
        mut input: Value,
        mut begin: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let mut success = Value::Bool(false);
        let mut value = Value::Address(Address::ZERO);
        {
            if (Value::Bool(
                (comparison::gt(
                    &end.clone(),
                    &match &input.clone() {
                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                        Value::String(s) => Value::uint(256, U256::from(s.len())),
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
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?,
                ]));
            }
            let mut hasPrefix: Value = Value::Bool(
                (comparison::gt(
                    &end.clone(),
                    &{
                        let __l = begin.clone();
                        let __r = Value::uint(
                            256u16,
                            U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                        );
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
                                _unsafe_read_bytes_offset_44883(ctx, __arg_0, __arg_1)?
                            }),
                            2u8,
                        )?,
                        &cast::cast_fixed_bytes(&(Value::String("0x".to_string())), 2u8)?,
                    ))
                    .is_true(),
            );
            let mut expectedLength: Value = {
                let __l = Value::uint(256u16, U256::from_str_radix("40", 10).unwrap_or(U256::ZERO));
                let __r = {
                    let __l = {
                        let __arg_0 = hasPrefix.clone();
                        SafeCast::to_uint_48305(ctx, __arg_0)?
                    };
                    let __r =
                        Value::uint(256u16, U256::from_str_radix("2", 10).unwrap_or(U256::ZERO));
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
                let __tup_113 = {
                    let __arg_0 = input.clone();
                    let __arg_1 = begin.clone();
                    let __arg_2 = end.clone();
                    _try_parse_hex_uint_unchecked_bounds_44470(ctx, __arg_0, __arg_1, __arg_2)?
                };
                let mut s = __tup_113.tuple_get(0usize);
                let mut v = __tup_113.tuple_get(1usize);
                return Ok(Value::Tuple(vec![
                    s.clone(),
                    cast::uint_to_address(&(cast::cast_uint(&(v.clone()), 160u16)?))?,
                ]));
            } else {
                return Ok(Value::Tuple(vec![
                    Value::Bool(false),
                    cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?,
                ]));
            }
        }
        Ok(Value::Tuple(vec![success, value]))
    }
    pub fn _try_parse_chr_44705(ctx: &mut ExecCtx, mut chr: Value) -> EngineResult<Value> {
        {
            let mut value: Value = cast::cast_uint(&(chr.clone()), 8u16)?;
            {
                let __saved_arith = ctx.arith_mode;
                ctx.arith_mode = ArithMode::Unchecked;
                if (Value::Bool(
                    (comparison::gt(
                        &value.clone(),
                        &Value::uint(256u16, U256::from_str_radix("47", 10).unwrap_or(U256::ZERO)),
                        false,
                    ))
                    .is_true()
                        && (comparison::lt(
                            &value.clone(),
                            &Value::uint(
                                256u16,
                                U256::from_str_radix("58", 10).unwrap_or(U256::ZERO),
                            ),
                            false,
                        ))
                        .is_true(),
                ))
                .is_true()
                {
                    value = {
                        let __rhs = Value::uint(
                            256u16,
                            U256::from_str_radix("48", 10).unwrap_or(U256::ZERO),
                        );
                        arithmetic::sub(ctx, &value.clone(), &__rhs, 8u16, false)?
                    };
                } else {
                    if (Value::Bool(
                        (comparison::gt(
                            &value.clone(),
                            &Value::uint(
                                256u16,
                                U256::from_str_radix("96", 10).unwrap_or(U256::ZERO),
                            ),
                            false,
                        ))
                        .is_true()
                            && (comparison::lt(
                                &value.clone(),
                                &Value::uint(
                                    256u16,
                                    U256::from_str_radix("103", 10).unwrap_or(U256::ZERO),
                                ),
                                false,
                            ))
                            .is_true(),
                    ))
                    .is_true()
                    {
                        value = {
                            let __rhs = Value::uint(
                                256u16,
                                U256::from_str_radix("87", 10).unwrap_or(U256::ZERO),
                            );
                            arithmetic::sub(ctx, &value.clone(), &__rhs, 8u16, false)?
                        };
                    } else {
                        if (Value::Bool(
                            (comparison::gt(
                                &value.clone(),
                                &Value::uint(
                                    256u16,
                                    U256::from_str_radix("64", 10).unwrap_or(U256::ZERO),
                                ),
                                false,
                            ))
                            .is_true()
                                && (comparison::lt(
                                    &value.clone(),
                                    &Value::uint(
                                        256u16,
                                        U256::from_str_radix("71", 10).unwrap_or(U256::ZERO),
                                    ),
                                    false,
                                ))
                                .is_true(),
                        ))
                        .is_true()
                        {
                            value = {
                                let __rhs = Value::uint(
                                    256u16,
                                    U256::from_str_radix("55", 10).unwrap_or(U256::ZERO),
                                );
                                arithmetic::sub(ctx, &value.clone(), &__rhs, 8u16, false)?
                            };
                        } else {
                            return Ok(Value::uint(
                                8u16,
                                (U256::from(1u64) << 8u16) - U256::from(1u64),
                            ));
                        }
                    }
                }
                ctx.arith_mode = __saved_arith;
            }
            return Ok(value.clone());
        }
    }
    pub fn escape_json_44871(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        let mut __mem = sol_sym_engine::memory::Memory::new();
        {
            let mut buffer: Value = input.clone();
            let mut output: Value = Value::Bytes(vec![
                0u8;
                ({
                    let __l =
                        Value::uint(256u16, U256::from_str_radix("2", 10).unwrap_or(U256::ZERO));
                    let __r = match &buffer.clone() {
                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                        _ => Value::uint(256, U256::ZERO),
                    };
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                })
                .to_u256()
                .as_limbs()[0] as usize
            ]);
            let mut outputLength: Value =
                Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO));
            {
                let mut i: Value = Value::uint(256u16, U256::ZERO);
                loop {
                    if !({
                        let __c = comparison::lt(
                            &i.clone(),
                            &match &buffer.clone() {
                                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                                Value::String(s) => Value::uint(256, U256::from(s.len())),
                                _ => Value::uint(256, U256::ZERO),
                            },
                            false,
                        );
                        __c.is_true()
                    }) {
                        break;
                    }
                    {
                        let mut char: Value = cast::cast_fixed_bytes(
                            &({
                                let __arg_0 = buffer.clone();
                                let __arg_1 = i.clone();
                                _unsafe_read_bytes_offset_44883(ctx, __arg_0, __arg_1)?
                            }),
                            1u8,
                        )?;
                        if (comparison::ne(
                            &bitwise::and(
                                &SPECIAL_CHARS_LOOKUP(),
                                &bitwise::shl(
                                    &Value::uint(
                                        256u16,
                                        U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                                    ),
                                    &cast::cast_uint(&(char.clone()), 8u16)?,
                                    256u16,
                                ),
                                256u16,
                            ),
                            &Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            ),
                        ))
                        .is_true()
                        {
                            {
                                let __val = Value::String("\\".to_string());
                                array::value_array_set(
                                    &mut output,
                                    &{
                                        let __old_val = outputLength.clone();
                                        let __new_val =
                                            arithmetic::increment(ctx, &__old_val, 256u16, false)?;
                                        outputLength = __new_val;
                                        __old_val
                                    },
                                    __val.clone(),
                                )?;
                            };
                            if (comparison::eq(
                                &char.clone(),
                                &Value::uint(256u16, U256::from_str_radix("08", 16).unwrap()),
                            ))
                            .is_true()
                            {
                                {
                                    let __val = Value::String("b".to_string());
                                    array::value_array_set(
                                        &mut output,
                                        &{
                                            let __old_val = outputLength.clone();
                                            let __new_val = arithmetic::increment(
                                                ctx, &__old_val, 256u16, false,
                                            )?;
                                            outputLength = __new_val;
                                            __old_val
                                        },
                                        __val.clone(),
                                    )?;
                                };
                            } else {
                                if (comparison::eq(
                                    &char.clone(),
                                    &Value::uint(256u16, U256::from_str_radix("09", 16).unwrap()),
                                ))
                                .is_true()
                                {
                                    {
                                        let __val = Value::String("t".to_string());
                                        array::value_array_set(
                                            &mut output,
                                            &{
                                                let __old_val = outputLength.clone();
                                                let __new_val = arithmetic::increment(
                                                    ctx, &__old_val, 256u16, false,
                                                )?;
                                                outputLength = __new_val;
                                                __old_val
                                            },
                                            __val.clone(),
                                        )?;
                                    };
                                } else {
                                    if (comparison::eq(
                                        &char.clone(),
                                        &Value::uint(
                                            256u16,
                                            U256::from_str_radix("0a", 16).unwrap(),
                                        ),
                                    ))
                                    .is_true()
                                    {
                                        {
                                            let __val = Value::String("n".to_string());
                                            array::value_array_set(
                                                &mut output,
                                                &{
                                                    let __old_val = outputLength.clone();
                                                    let __new_val = arithmetic::increment(
                                                        ctx, &__old_val, 256u16, false,
                                                    )?;
                                                    outputLength = __new_val;
                                                    __old_val
                                                },
                                                __val.clone(),
                                            )?;
                                        };
                                    } else {
                                        if (comparison::eq(
                                            &char.clone(),
                                            &Value::uint(
                                                256u16,
                                                U256::from_str_radix("0c", 16).unwrap(),
                                            ),
                                        ))
                                        .is_true()
                                        {
                                            {
                                                let __val = Value::String("f".to_string());
                                                array::value_array_set(
                                                    &mut output,
                                                    &{
                                                        let __old_val = outputLength.clone();
                                                        let __new_val = arithmetic::increment(
                                                            ctx, &__old_val, 256u16, false,
                                                        )?;
                                                        outputLength = __new_val;
                                                        __old_val
                                                    },
                                                    __val.clone(),
                                                )?;
                                            };
                                        } else {
                                            if (comparison::eq(
                                                &char.clone(),
                                                &Value::uint(
                                                    256u16,
                                                    U256::from_str_radix("0d", 16).unwrap(),
                                                ),
                                            ))
                                            .is_true()
                                            {
                                                {
                                                    let __val = Value::String("r".to_string());
                                                    array::value_array_set(
                                                        &mut output,
                                                        &{
                                                            let __old_val = outputLength.clone();
                                                            let __new_val = arithmetic::increment(
                                                                ctx, &__old_val, 256u16, false,
                                                            )?;
                                                            outputLength = __new_val;
                                                            __old_val
                                                        },
                                                        __val.clone(),
                                                    )?;
                                                };
                                            } else {
                                                if (comparison::eq(
                                                    &char.clone(),
                                                    &Value::uint(
                                                        256u16,
                                                        U256::from_str_radix("5c", 16).unwrap(),
                                                    ),
                                                ))
                                                .is_true()
                                                {
                                                    {
                                                        let __val = Value::String("\\".to_string());
                                                        array::value_array_set(
                                                            &mut output,
                                                            &{
                                                                let __old_val =
                                                                    outputLength.clone();
                                                                let __new_val =
                                                                    arithmetic::increment(
                                                                        ctx, &__old_val, 256u16,
                                                                        false,
                                                                    )?;
                                                                outputLength = __new_val;
                                                                __old_val
                                                            },
                                                            __val.clone(),
                                                        )?;
                                                    };
                                                } else {
                                                    if (comparison::eq(
                                                        &char.clone(),
                                                        &Value::uint(
                                                            256u16,
                                                            U256::from_str_radix("22", 16).unwrap(),
                                                        ),
                                                    ))
                                                    .is_true()
                                                    {
                                                        {
                                                            let __val =
                                                                Value::String("\"".to_string());
                                                            array::value_array_set(
                                                                &mut output,
                                                                &{
                                                                    let __old_val =
                                                                        outputLength.clone();
                                                                    let __new_val =
                                                                        arithmetic::increment(
                                                                            ctx, &__old_val,
                                                                            256u16, false,
                                                                        )?;
                                                                    outputLength = __new_val;
                                                                    __old_val
                                                                },
                                                                __val.clone(),
                                                            )?;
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
                                let __val = char.clone();
                                array::value_array_set(
                                    &mut output,
                                    &{
                                        let __old_val = outputLength.clone();
                                        let __new_val =
                                            arithmetic::increment(ctx, &__old_val, 256u16, false)?;
                                        outputLength = __new_val;
                                        __old_val
                                    },
                                    __val.clone(),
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
            {
                let mut output: U256 = {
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
                    let __new_fp =
                        __ptr + U256::from(32u64) + U256::from((__bytes_data.len() + 31) / 32 * 32);
                    yul_ops::mstore(&mut __mem, U256::from(0x40u64), __new_fp);
                    __ptr
                };
                {
                    {
                        let __yul_arg_0 = output;
                        let __yul_arg_1 = outputLength.to_u256();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        let __yul_arg_1 = yul_ops::add(
                            output,
                            yul_ops::shl(
                                U256::from_str_radix("5", 10).unwrap_or(U256::ZERO),
                                yul_ops::shr(
                                    U256::from_str_radix("5", 10).unwrap_or(U256::ZERO),
                                    yul_ops::add(
                                        outputLength.to_u256(),
                                        U256::from_str_radix("63", 10).unwrap_or(U256::ZERO),
                                    ),
                                ),
                            ),
                        );
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                }
            }
            return Ok(output.clone());
        }
    }
    pub fn _unsafe_read_bytes_offset_44883(
        ctx: &mut ExecCtx,
        mut buffer: Value,
        mut offset: Value,
    ) -> EngineResult<Value> {
        let mut __mem = sol_sym_engine::memory::Memory::new();
        let mut value = Value::fixed_bytes(32u8, &[]);
        {
            {
                let mut buffer: U256 = {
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
                    let __new_fp =
                        __ptr + U256::from(32u64) + U256::from((__bytes_data.len() + 31) / 32 * 32);
                    yul_ops::mstore(&mut __mem, U256::from(0x40u64), __new_fp);
                    __ptr
                };
                {
                    value = Value::uint(256u16, {
                        let __yul_arg_0 = yul_ops::add(
                            buffer,
                            yul_ops::add(U256::from_str_radix("20", 16).unwrap(), offset.to_u256()),
                        );
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    });
                }
            }
        }
        Ok(value)
    }
}
