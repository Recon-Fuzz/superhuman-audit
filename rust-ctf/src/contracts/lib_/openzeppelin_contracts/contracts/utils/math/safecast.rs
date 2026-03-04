use crate::*;
pub mod SafeCast {
    use super::*;
    pub fn ERROR_SAFECASTOVERFLOWEDUINTDOWNCAST() -> [u8; 4] {
        abi::function_selector("SafeCastOverflowedUintDowncast(uint8,uint256)")
    }
    pub fn ERROR_SAFECASTOVERFLOWEDINTTOUINT() -> [u8; 4] {
        abi::function_selector("SafeCastOverflowedIntToUint(int256)")
    }
    pub fn ERROR_SAFECASTOVERFLOWEDINTDOWNCAST() -> [u8; 4] {
        abi::function_selector("SafeCastOverflowedIntDowncast(uint8,int256)")
    }
    pub fn ERROR_SAFECASTOVERFLOWEDUINTTOINT() -> [u8; 4] {
        abi::function_selector("SafeCastOverflowedUintToInt(uint256)")
    }
    pub fn to_uint248_46596(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(248u16, (U256::from(1u64) << 248u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("248", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 248u16)?);
        }
    }
    pub fn to_uint240_46624(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(240u16, (U256::from(1u64) << 240u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("240", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 240u16)?);
        }
    }
    pub fn to_uint232_46652(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(232u16, (U256::from(1u64) << 232u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("232", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 232u16)?);
        }
    }
    pub fn to_uint224_46680(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(224u16, (U256::from(1u64) << 224u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("224", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 224u16)?);
        }
    }
    pub fn to_uint216_46708(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(216u16, (U256::from(1u64) << 216u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("216", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 216u16)?);
        }
    }
    pub fn to_uint208_46736(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(208u16, (U256::from(1u64) << 208u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("208", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 208u16)?);
        }
    }
    pub fn to_uint200_46764(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(200u16, (U256::from(1u64) << 200u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("200", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 200u16)?);
        }
    }
    pub fn to_uint192_46792(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(192u16, (U256::from(1u64) << 192u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("192", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 192u16)?);
        }
    }
    pub fn to_uint184_46820(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(184u16, (U256::from(1u64) << 184u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("184", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 184u16)?);
        }
    }
    pub fn to_uint176_46848(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(176u16, (U256::from(1u64) << 176u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("176", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 176u16)?);
        }
    }
    pub fn to_uint168_46876(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(168u16, (U256::from(1u64) << 168u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("168", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 168u16)?);
        }
    }
    pub fn to_uint160_46904(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(160u16, (U256::from(1u64) << 160u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("160", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 160u16)?);
        }
    }
    pub fn to_uint152_46932(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(152u16, (U256::from(1u64) << 152u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("152", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 152u16)?);
        }
    }
    pub fn to_uint144_46960(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(144u16, (U256::from(1u64) << 144u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("144", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 144u16)?);
        }
    }
    pub fn to_uint136_46988(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(136u16, (U256::from(1u64) << 136u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("136", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 136u16)?);
        }
    }
    pub fn to_uint128_47016(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(128u16, (U256::from(1u64) << 128u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("128", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 128u16)?);
        }
    }
    pub fn to_uint120_47044(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(120u16, (U256::from(1u64) << 120u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("120", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 120u16)?);
        }
    }
    pub fn to_uint112_47072(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(112u16, (U256::from(1u64) << 112u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("112", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 112u16)?);
        }
    }
    pub fn to_uint104_47100(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(104u16, (U256::from(1u64) << 104u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("104", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 104u16)?);
        }
    }
    pub fn to_uint96_47128(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(96u16, (U256::from(1u64) << 96u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("96", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 96u16)?);
        }
    }
    pub fn to_uint88_47156(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(88u16, (U256::from(1u64) << 88u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("88", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 88u16)?);
        }
    }
    pub fn to_uint80_47184(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(80u16, (U256::from(1u64) << 80u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("80", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 80u16)?);
        }
    }
    pub fn to_uint72_47212(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(72u16, (U256::from(1u64) << 72u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("72", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 72u16)?);
        }
    }
    pub fn to_uint64_47240(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(64u16, (U256::from(1u64) << 64u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("64", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 64u16)?);
        }
    }
    pub fn to_uint56_47268(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(56u16, (U256::from(1u64) << 56u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("56", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 56u16)?);
        }
    }
    pub fn to_uint48_47296(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(48u16, (U256::from(1u64) << 48u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("48", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 48u16)?);
        }
    }
    pub fn to_uint40_47324(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(40u16, (U256::from(1u64) << 40u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("40", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 40u16)?);
        }
    }
    pub fn to_uint32_47352(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(32u16, (U256::from(1u64) << 32u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("32", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 32u16)?);
        }
    }
    pub fn to_uint24_47380(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(24u16, (U256::from(1u64) << 24u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("24", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 24u16)?);
        }
    }
    pub fn to_uint16_47408(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(16u16, (U256::from(1u64) << 16u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("16", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 16u16)?);
        }
    }
    pub fn to_uint8_47436(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &Value::uint(8u16, (U256::from(1u64) << 8u16) - U256::from(1u64)),
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("8", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 8u16)?);
        }
    }
    pub fn to_uint256_47459(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::lt(
                &value.clone(),
                &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                true,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntToUint",
                    &[value.clone()],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 256u16)?);
        }
    }
    pub fn to_int248_47485(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(248u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 248u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("248", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int240_47511(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(240u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 240u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("240", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int232_47537(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(232u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 232u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("232", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int224_47563(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(224u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 224u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("224", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int216_47589(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(216u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 216u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("216", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int208_47615(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(208u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 208u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("208", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int200_47641(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(200u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 200u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("200", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int192_47667(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(192u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 192u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("192", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int184_47693(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(184u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 184u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("184", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int176_47719(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(176u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 176u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("176", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int168_47745(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(168u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 168u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("168", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int160_47771(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(160u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 160u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("160", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int152_47797(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(152u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 152u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("152", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int144_47823(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(144u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 144u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("144", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int136_47849(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(136u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 136u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("136", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int128_47875(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(128u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 128u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("128", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int120_47901(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(120u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 120u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("120", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int112_47927(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(112u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 112u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("112", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int104_47953(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(104u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 104u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(
                            256u16,
                            U256::from_str_radix("104", 10).unwrap_or(U256::ZERO),
                        ),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int96_47979(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(96u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 96u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("96", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int88_48005(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(88u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 88u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("88", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int80_48031(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(80u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 80u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("80", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int72_48057(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(72u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 72u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("72", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int64_48083(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(64u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 64u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("64", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int56_48109(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(56u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 56u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("56", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int48_48135(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(48u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 48u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("48", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int40_48161(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(40u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 40u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("40", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int32_48187(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(32u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 32u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("32", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int24_48213(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(24u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 24u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("24", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int16_48239(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(16u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 16u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("16", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int8_48265(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut downcasted = Value::int(8u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 8u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::uint(256u16, U256::from_str_radix("8", 10).unwrap_or(U256::ZERO)),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int256_48295(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        {
            if (comparison::gt(
                &value.clone(),
                &cast::cast_uint(
                    &(Value::int(
                        256u16,
                        I256::from_raw((U256::from(1u64) << (256u16 - 1)) - U256::from(1u64)),
                    )),
                    256u16,
                )?,
                false,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedUintToInt",
                    &[value.clone()],
                ));
            }
            return Ok(cast::cast_int(&(value.clone()), 256u16)?);
        }
    }
    pub fn to_uint_48305(ctx: &mut ExecCtx, mut b: Value) -> EngineResult<Value> {
        let mut __mem = sol_sym_engine::memory::Memory::new();
        let mut u = Value::uint(256u16, U256::ZERO);
        {
            {
                u = Value::uint(256u16, yul_ops::iszero(yul_ops::iszero(b.to_u256())));
            }
        }
        Ok(u)
    }
}
