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
    pub fn to_uint248_48368(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "248";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 248u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint240_48396(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "240";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 240u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint232_48424(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "232";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 232u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint224_48452(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "224";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 224u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint216_48480(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "216";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 216u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint208_48508(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "208";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 208u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint200_48536(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "200";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 200u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint192_48564(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "192";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 192u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint184_48592(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "184";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 184u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint176_48620(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "176";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 176u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint168_48648(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "168";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 168u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint160_48676(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "160";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 160u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint152_48704(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "152";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 152u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint144_48732(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "144";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 144u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint136_48760(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "136";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 136u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint128_48788(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "128";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 128u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint120_48816(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "120";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 120u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint112_48844(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "112";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 112u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint104_48872(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "104";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 104u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint96_48900(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 96u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint88_48928(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "88";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 88u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint80_48956(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "80";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 80u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint72_48984(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "72";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 72u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint64_49012(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "64";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 64u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint56_49040(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "56";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 56u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint48_49068(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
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
                        }),
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 48u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint40_49096(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "40";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 40u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint32_49124(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "32";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 32u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint24_49152(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "24";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 24u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint16_49180(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "16";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 16u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint8_49208(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        Value::int(256u16, {
                            let __s: &str = "8";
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
                        value.clone(),
                    ],
                ));
            }
            return Ok(cast::cast_uint(&(value.clone()), 8u16)?);
        }
        Ok(Value::Default)
    }
    pub fn to_uint256_49231(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::lt(
                &value.clone(),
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
        Ok(Value::Default)
    }
    pub fn to_int248_49257(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(248u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 248u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "248";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int240_49283(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(240u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 240u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "240";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int232_49309(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(232u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 232u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "232";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int224_49335(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(224u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 224u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "224";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int216_49361(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(216u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 216u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "216";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int208_49387(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(208u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 208u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "208";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int200_49413(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(200u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 200u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "200";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int192_49439(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(192u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 192u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "192";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int184_49465(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(184u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 184u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "184";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int176_49491(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(176u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 176u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "176";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int168_49517(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(168u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 168u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "168";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int160_49543(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(160u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 160u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "160";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int152_49569(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(152u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 152u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "152";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int144_49595(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(144u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 144u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "144";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int136_49621(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(136u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 136u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "136";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int128_49647(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(128u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 128u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "128";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int120_49673(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(120u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 120u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "120";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int112_49699(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(112u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 112u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "112";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int104_49725(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(104u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 104u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "104";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int96_49751(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(96u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 96u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int88_49777(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(88u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 88u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "88";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int80_49803(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(80u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 80u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "80";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int72_49829(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(72u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 72u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "72";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int64_49855(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(64u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 64u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "64";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int56_49881(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(56u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 56u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "56";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int48_49907(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(48u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 48u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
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
                        }),
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int40_49933(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(40u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 40u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "40";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int32_49959(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(32u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 32u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "32";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int24_49985(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(24u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 24u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "24";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int16_50011(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(16u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 16u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "16";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int8_50037(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut downcasted = Value::int(8u16, I256::ZERO);
        {
            downcasted = cast::cast_int(&(value.clone()), 8u16)?;
            if (comparison::ne(&downcasted.clone(), &value.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "SafeCastOverflowedIntDowncast",
                    &[
                        Value::int(256u16, {
                            let __s: &str = "8";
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
                        value.clone(),
                    ],
                ));
            }
        }
        Ok(downcasted)
    }
    pub fn to_int256_50067(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
        Ok(Value::Default)
    }
    pub fn to_uint_50077(ctx: &mut ExecCtx, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut u = Value::uint(256u16, U256::ZERO);
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    u = Value::uint(256u16, yul_ops::iszero(yul_ops::iszero(b.to_u256())));
                }
                ctx.mem = __mem;
            }
        }
        Ok(u)
    }
}
