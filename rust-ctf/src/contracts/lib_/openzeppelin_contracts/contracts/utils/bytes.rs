pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::math::math::Math;
use crate::*;
pub mod Bytes {
    use super::*;
    pub fn index_of_43504(
        ctx: &mut ExecCtx,
        mut buffer: Value,
        mut s: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = buffer.clone();
                let __arg_1 = s.clone();
                let __arg_2 = Value::int(256u16, {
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
                index_of_43553(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Default)
    }
    pub fn index_of_43553(
        ctx: &mut ExecCtx,
        mut buffer: Value,
        mut s: Value,
        mut pos: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut length: Value = match &buffer.clone() {
                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                Value::String(s) => Value::uint(256, U256::from(s.len())),
                Value::Uint { val, .. } if !val.is_zero() => {
                    Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                }
                _ => Value::uint(256, U256::ZERO),
            };
            {
                let mut i: Value = pos.clone();
                '__for_loop_0: loop {
                    if !({
                        let __c = comparison::lt(&i.clone(), &length.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            if (comparison::eq(
                                &cast::cast_fixed_bytes(
                                    &({
                                        let __arg_0 = buffer.clone();
                                        let __arg_1 = i.clone();
                                        _unsafe_read_bytes_offset_44282(ctx, __arg_0, __arg_1)?
                                    }),
                                    1u8,
                                )?,
                                &s.clone(),
                            ))
                            .is_true()
                            {
                                return Ok(i.clone());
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
            return Ok(Value::uint(256, U256::MAX));
        }
        Ok(Value::Default)
    }
    pub fn last_index_of_43574(
        ctx: &mut ExecCtx,
        mut buffer: Value,
        mut s: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = buffer.clone();
                let __arg_1 = s.clone();
                let __arg_2 = Value::uint(256, U256::MAX);
                last_index_of_43636(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Default)
    }
    pub fn last_index_of_43636(
        ctx: &mut ExecCtx,
        mut buffer: Value,
        mut s: Value,
        mut pos: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                let mut length: Value = match &buffer.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                {
                    let mut i: Value = {
                        let __arg_0 = {
                            let __arg_0 = pos.clone();
                            let __arg_1 = Value::int(256u16, {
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
                            Math::saturating_add_46868(ctx, __arg_0, __arg_1)?
                        };
                        let __arg_1 = length.clone();
                        Math::min_46983(ctx, __arg_0, __arg_1)?
                    };
                    '__for_loop_0: loop {
                        if !({
                            let __c = comparison::gt(
                                &i.clone(),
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
                                false,
                            );
                            __c.is_true()
                        }) {
                            break;
                        }
                        '__for_body_0: {
                            {
                                if (comparison::eq(
                                    &cast::cast_fixed_bytes(
                                        &({
                                            let __arg_0 = buffer.clone();
                                            let __arg_1 = {
                                                let __l = i.clone();
                                                let __r = Value::int(256u16, {
                                                    let __s: &str = "1";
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
                                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                            };
                                            _unsafe_read_bytes_offset_44282(ctx, __arg_0, __arg_1)?
                                        }),
                                        1u8,
                                    )?,
                                    &s.clone(),
                                ))
                                .is_true()
                                {
                                    return Ok({
                                        let __l = i.clone();
                                        let __r = Value::int(256u16, {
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
                                        });
                                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                    });
                                }
                            }
                        }
                        {
                            let __new_val = arithmetic::decrement(ctx, &i.clone(), 256u16, false)?;
                            i = __new_val.clone();
                            __new_val
                        };
                    }
                }
                return Ok(Value::uint(256, U256::MAX));
            }
        }
        Ok(Value::Default)
    }
    pub fn slice_43654(
        ctx: &mut ExecCtx,
        mut buffer: Value,
        mut start: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = buffer.clone();
                let __arg_1 = start.clone();
                let __arg_2 = match &buffer.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                slice_43696(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Default)
    }
    pub fn slice_43696(
        ctx: &mut ExecCtx,
        mut buffer: Value,
        mut start: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            end = {
                let __arg_0 = end.clone();
                let __arg_1 = match &buffer.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                Math::min_46983(ctx, __arg_0, __arg_1)?
            };
            start = {
                let __arg_0 = start.clone();
                let __arg_1 = end.clone();
                Math::min_46983(ctx, __arg_0, __arg_1)?
            };
            let mut result: Value = Value::Bytes(vec![
                0u8;
                ({
                    let __l = end.clone();
                    let __r = start.clone();
                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                })
                .to_u256()
                .as_limbs()[0] as usize
            ]);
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
                result = match &result {
                    Value::Uint { .. } => result.clone(),
                    _ => {
                        let __bytes_data = result.to_bytes();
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
                        let __yul_arg_0 =
                            yul_ops::add(result.to_u256(), U256::from_str_radix("20", 16).unwrap());
                        let __yul_arg_1 = yul_ops::add(
                            yul_ops::add(buffer.to_u256(), U256::from_str_radix("20", 16).unwrap()),
                            start.to_u256(),
                        );
                        let __yul_arg_2 = yul_ops::sub(end.to_u256(), start.to_u256());
                        yul_ops::mcopy(&mut __mem, __yul_arg_0, __yul_arg_1, __yul_arg_2)
                    };
                }
                ctx.mem = __mem;
            }
            return Ok({
                let __ptr = result.to_u256();
                let __len = yul_ops::mload(&mut ctx.mem, __ptr).to::<u64>() as usize;
                let __data = ctx
                    .mem
                    .read_bytes((__ptr + U256::from(32u64)).to::<u64>() as usize, __len);
                Value::Bytes(__data)
            });
        }
        Ok(Value::Default)
    }
    pub fn splice_43714(
        ctx: &mut ExecCtx,
        mut buffer: Value,
        mut start: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = buffer.clone();
                let __arg_1 = start.clone();
                let __arg_2 = match &buffer.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                splice_43747(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Default)
    }
    pub fn splice_43747(
        ctx: &mut ExecCtx,
        mut buffer: Value,
        mut start: Value,
        mut end: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            end = {
                let __arg_0 = end.clone();
                let __arg_1 = match &buffer.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                Math::min_46983(ctx, __arg_0, __arg_1)?
            };
            start = {
                let __arg_0 = start.clone();
                let __arg_1 = end.clone();
                Math::min_46983(ctx, __arg_0, __arg_1)?
            };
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
                        let __yul_arg_0 =
                            yul_ops::add(buffer.to_u256(), U256::from_str_radix("20", 16).unwrap());
                        let __yul_arg_1 = yul_ops::add(
                            yul_ops::add(buffer.to_u256(), U256::from_str_radix("20", 16).unwrap()),
                            start.to_u256(),
                        );
                        let __yul_arg_2 = yul_ops::sub(end.to_u256(), start.to_u256());
                        yul_ops::mcopy(&mut __mem, __yul_arg_0, __yul_arg_1, __yul_arg_2)
                    };
                    {
                        let __yul_arg_0 = buffer.to_u256();
                        let __yul_arg_1 = yul_ops::sub(end.to_u256(), start.to_u256());
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                }
                ctx.mem = __mem;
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
    pub fn replace_43769(
        ctx: &mut ExecCtx,
        mut buffer: Value,
        mut pos: Value,
        mut replacement: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = buffer.clone();
                let __arg_1 = pos.clone();
                let __arg_2 = replacement.clone();
                let __arg_3 = Value::int(256u16, {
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
                let __arg_4 = match &replacement.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                replace_43825(ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4)?
            });
        }
        Ok(Value::Default)
    }
    pub fn replace_43825(
        ctx: &mut ExecCtx,
        mut buffer: Value,
        mut pos: Value,
        mut replacement: Value,
        mut offset: Value,
        mut length: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            pos = {
                let __arg_0 = pos.clone();
                let __arg_1 = match &buffer.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                Math::min_46983(ctx, __arg_0, __arg_1)?
            };
            offset = {
                let __arg_0 = offset.clone();
                let __arg_1 = match &replacement.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                Math::min_46983(ctx, __arg_0, __arg_1)?
            };
            length = {
                let __arg_0 = length.clone();
                let __arg_1 = {
                    let __arg_0 = {
                        let __l = match &replacement.clone() {
                            Value::Array(a) => Value::uint(256, U256::from(a.len())),
                            Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                            Value::String(s) => Value::uint(256, U256::from(s.len())),
                            Value::Uint { val, .. } if !val.is_zero() => {
                                Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                            }
                            _ => Value::uint(256, U256::ZERO),
                        };
                        let __r = offset.clone();
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __arg_1 = {
                        let __l = match &buffer.clone() {
                            Value::Array(a) => Value::uint(256, U256::from(a.len())),
                            Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                            Value::String(s) => Value::uint(256, U256::from(s.len())),
                            Value::Uint { val, .. } if !val.is_zero() => {
                                Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                            }
                            _ => Value::uint(256, U256::ZERO),
                        };
                        let __r = pos.clone();
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    Math::min_46983(ctx, __arg_0, __arg_1)?
                };
                Math::min_46983(ctx, __arg_0, __arg_1)?
            };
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
                replacement = match &replacement {
                    Value::Uint { .. } => replacement.clone(),
                    _ => {
                        let __bytes_data = replacement.to_bytes();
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
                            pos.to_u256(),
                        );
                        let __yul_arg_1 = yul_ops::add(
                            yul_ops::add(
                                replacement.to_u256(),
                                U256::from_str_radix("20", 16).unwrap(),
                            ),
                            offset.to_u256(),
                        );
                        let __yul_arg_2 = length.to_u256();
                        yul_ops::mcopy(&mut __mem, __yul_arg_0, __yul_arg_1, __yul_arg_2)
                    };
                }
                ctx.mem = __mem;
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
    pub fn concat_43898(ctx: &mut ExecCtx, mut buffers: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        buffers = if let Value::Array(ref __arr_elems) = buffers {
            let __ptr = {
                let __fp = yul_ops::mload(&mut ctx.mem, U256::from(0x40u64));
                if __fp.is_zero() {
                    U256::from(0x80u64)
                } else {
                    __fp
                }
            };
            let __arr_len = __arr_elems.len();
            yul_ops::mstore(&mut ctx.mem, __ptr, U256::from(__arr_len));
            let __header_end =
                __ptr + U256::from(32u64) + U256::from(__arr_len as u64) * U256::from(32u64);
            yul_ops::mstore(&mut ctx.mem, U256::from(0x40u64), __header_end);
            for (__i, __elem) in __arr_elems.iter().enumerate() {
                let __slot = __ptr + U256::from(32u64) + U256::from(__i as u64) * U256::from(32u64);
                let __elem_val = match __elem {
                    Value::Bytes(b) => {
                        let __fp = yul_ops::mload(&mut ctx.mem, U256::from(0x40u64));
                        yul_ops::mstore(&mut ctx.mem, __fp, U256::from(b.len()));
                        ctx.mem
                            .write_bytes((__fp + U256::from(32u64)).to::<u64>() as usize, b);
                        let __new_fp =
                            __fp + U256::from(32u64) + U256::from((b.len() + 31) / 32 * 32);
                        yul_ops::mstore(&mut ctx.mem, U256::from(0x40u64), __new_fp);
                        __fp
                    }
                    Value::String(s) => {
                        let b = s.as_bytes();
                        let __fp = yul_ops::mload(&mut ctx.mem, U256::from(0x40u64));
                        yul_ops::mstore(&mut ctx.mem, __fp, U256::from(b.len()));
                        ctx.mem
                            .write_bytes((__fp + U256::from(32u64)).to::<u64>() as usize, b);
                        let __new_fp =
                            __fp + U256::from(32u64) + U256::from((b.len() + 31) / 32 * 32);
                        yul_ops::mstore(&mut ctx.mem, U256::from(0x40u64), __new_fp);
                        __fp
                    }
                    _ => __elem.to_u256(),
                };
                yul_ops::mstore(&mut ctx.mem, __slot, __elem_val);
            }
            Value::uint(256u16, __ptr)
        } else {
            buffers
        };
        {
            let mut length: Value = Value::int(256u16, {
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
                            &match &buffers.clone() {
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
                            length = {
                                let __lhs = length.clone();
                                let __rhs = match &array::value_array_get(
                                    &buffers.clone(),
                                    &i.clone(),
                                    &mut ctx.mem,
                                )? {
                                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                                    Value::Uint { val, .. } if !val.is_zero() => {
                                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                                    }
                                    _ => Value::uint(256, U256::ZERO),
                                };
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
            let mut result: Value =
                Value::Bytes(vec![0u8; (length.clone()).to_u256().as_limbs()[0] as usize]);
            let mut offset: Value = Value::int(
                256u16,
                I256::from_raw(U256::from_str_radix("20", 16).unwrap()),
            );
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
                            &match &buffers.clone() {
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
                            let mut input: Value =
                                array::value_array_get(&buffers.clone(), &i.clone(), &mut ctx.mem)?;
                            {
                                let mut __mem = std::mem::take(&mut ctx.mem);
                                input = match &input {
                                    Value::Uint { .. } => input.clone(),
                                    _ => {
                                        let __bytes_data = input.to_bytes();
                                        let __ptr = yul_ops::mload(&mut __mem, U256::from(0x40u64));
                                        let __ptr = if __ptr.is_zero() {
                                            U256::from(0x80u64)
                                        } else {
                                            __ptr
                                        };
                                        yul_ops::mstore(
                                            &mut __mem,
                                            __ptr,
                                            U256::from(__bytes_data.len()),
                                        );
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
                                result = match &result {
                                    Value::Uint { .. } => result.clone(),
                                    _ => {
                                        let __bytes_data = result.to_bytes();
                                        let __ptr = yul_ops::mload(&mut __mem, U256::from(0x40u64));
                                        let __ptr = if __ptr.is_zero() {
                                            U256::from(0x80u64)
                                        } else {
                                            __ptr
                                        };
                                        yul_ops::mstore(
                                            &mut __mem,
                                            __ptr,
                                            U256::from(__bytes_data.len()),
                                        );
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
                                        let __yul_arg_0 =
                                            yul_ops::add(result.to_u256(), offset.to_u256());
                                        let __yul_arg_1 = yul_ops::add(
                                            input.to_u256(),
                                            U256::from_str_radix("20", 16).unwrap(),
                                        );
                                        let __yul_arg_2 = {
                                            let __yul_arg_0 = input.to_u256();
                                            yul_ops::mload(&mut __mem, __yul_arg_0)
                                        };
                                        yul_ops::mcopy(
                                            &mut __mem,
                                            __yul_arg_0,
                                            __yul_arg_1,
                                            __yul_arg_2,
                                        )
                                    };
                                }
                                ctx.mem = __mem;
                            }
                            {
                                let __arith_guard =
                                    unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                                offset = {
                                    let __lhs = offset.clone();
                                    let __rhs = match &input.clone() {
                                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                                        Value::Uint { val, .. } if !val.is_zero() => {
                                            Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                                        }
                                        _ => Value::uint(256, U256::ZERO),
                                    };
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
            return Ok({
                let __ptr = result.to_u256();
                let __len = yul_ops::mload(&mut ctx.mem, __ptr).to::<u64>() as usize;
                let __data = ctx
                    .mem
                    .read_bytes((__ptr + U256::from(32u64)).to::<u64>() as usize, __len);
                Value::Bytes(__data)
            });
        }
        Ok(Value::Default)
    }
    pub fn to_nibbles_43908(ctx: &mut ExecCtx, mut input: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut output = Value::Bytes(Vec::new());
        {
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
                input = match &input {
                    Value::Uint { .. } => input.clone(),
                    _ => {
                        let __bytes_data = input.to_bytes();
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
                    let mut length: U256 = {
                        let __yul_arg_0 = input.to_u256();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    };
                    output = Value::uint(256u16, {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    });
                    {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        let __yul_arg_1 = yul_ops::add(
                            yul_ops::add(output.to_u256(), U256::from_str_radix("20", 16).unwrap()),
                            yul_ops::mul(
                                length,
                                U256::from_str_radix("2", 10).unwrap_or(U256::ZERO),
                            ),
                        );
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 = output.to_u256();
                        let __yul_arg_1 = yul_ops::mul(
                            length,
                            U256::from_str_radix("2", 10).unwrap_or(U256::ZERO),
                        );
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let mut i: U256 = U256::from_str_radix("0", 10).unwrap_or(U256::ZERO);
                        loop {
                            if (yul_ops::lt(i, length)).is_zero() {
                                break;
                            }
                            '__yul_for_body_1: {
                                {
                                    let mut chunk: U256 = yul_ops::shr(
                                        U256::from_str_radix("128", 10).unwrap_or(U256::ZERO),
                                        {
                                            let __yul_arg_0 = yul_ops::add(
                                                yul_ops::add(
                                                    input.to_u256(),
                                                    U256::from_str_radix("20", 16).unwrap(),
                                                ),
                                                i,
                                            );
                                            yul_ops::mload(&mut __mem, __yul_arg_0)
                                        },
                                    );
                                    chunk = yul_ops :: and (U256 :: from_str_radix ("0000000000000000ffffffffffffffff0000000000000000ffffffffffffffff" , 16) . unwrap () , yul_ops :: or (yul_ops :: shl (U256 :: from_str_radix ("64" , 10) . unwrap_or (U256 :: ZERO) , chunk) , chunk)) ;
                                    chunk = yul_ops :: and (U256 :: from_str_radix ("00000000ffffffff00000000ffffffff00000000ffffffff00000000ffffffff" , 16) . unwrap () , yul_ops :: or (yul_ops :: shl (U256 :: from_str_radix ("32" , 10) . unwrap_or (U256 :: ZERO) , chunk) , chunk)) ;
                                    chunk = yul_ops :: and (U256 :: from_str_radix ("0000ffff0000ffff0000ffff0000ffff0000ffff0000ffff0000ffff0000ffff" , 16) . unwrap () , yul_ops :: or (yul_ops :: shl (U256 :: from_str_radix ("16" , 10) . unwrap_or (U256 :: ZERO) , chunk) , chunk)) ;
                                    chunk = yul_ops :: and (U256 :: from_str_radix ("00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff00ff" , 16) . unwrap () , yul_ops :: or (yul_ops :: shl (U256 :: from_str_radix ("8" , 10) . unwrap_or (U256 :: ZERO) , chunk) , chunk)) ;
                                    chunk = yul_ops :: and (U256 :: from_str_radix ("0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f" , 16) . unwrap () , yul_ops :: or (yul_ops :: shl (U256 :: from_str_radix ("4" , 10) . unwrap_or (U256 :: ZERO) , chunk) , chunk)) ;
                                    {
                                        let __yul_arg_0 = yul_ops::add(
                                            yul_ops::add(
                                                output.to_u256(),
                                                U256::from_str_radix("20", 16).unwrap(),
                                            ),
                                            yul_ops::mul(
                                                i,
                                                U256::from_str_radix("2", 10).unwrap_or(U256::ZERO),
                                            ),
                                        );
                                        let __yul_arg_1 = chunk;
                                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                                    };
                                }
                            }
                            i = yul_ops::add(i, U256::from_str_radix("10", 16).unwrap());
                        }
                    }
                }
                ctx.mem = __mem;
            }
        }
        Ok({
            let __ptr = output.to_u256();
            let __len = yul_ops::mload(&mut ctx.mem, __ptr).to::<u64>() as usize;
            let __data = ctx
                .mem
                .read_bytes((__ptr + U256::from(32u64)).to::<u64>() as usize, __len);
            Value::Bytes(__data)
        })
    }
    pub fn equal_43933(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(Value::Bool(
                (comparison::eq(
                    &match &a.clone() {
                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                        Value::Uint { val, .. } if !val.is_zero() => {
                            Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                        }
                        _ => Value::uint(256, U256::ZERO),
                    },
                    &match &b.clone() {
                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                        Value::Uint { val, .. } if !val.is_zero() => {
                            Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                        }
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
        Ok(Value::Default)
    }
    pub fn reverse_bytes32_44024(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            value = bitwise :: or (& bitwise :: and (& bitwise :: shr (& value . clone () , & Value :: int (256u16 , { let __s : & str = "8" ; if __s . starts_with ('-') { let __abs = U256 :: from_str_radix (& __s [1 ..] , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (U256 :: ZERO . wrapping_sub (__abs)) } else if let Ok (__v) = __s . parse :: < i128 > () { I256 :: try_from (__v) . unwrap () } else { let __u = U256 :: from_str_radix (__s , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (__u) } }) , 256u16) , & Value :: int (256u16 , I256 :: from_raw (U256 :: from_str_radix ("00FF00FF00FF00FF00FF00FF00FF00FF00FF00FF00FF00FF00FF00FF00FF00FF" , 16) . unwrap ())) , 256u16) , & bitwise :: shl (& bitwise :: and (& value . clone () , & Value :: int (256u16 , I256 :: from_raw (U256 :: from_str_radix ("00FF00FF00FF00FF00FF00FF00FF00FF00FF00FF00FF00FF00FF00FF00FF00FF" , 16) . unwrap ())) , 256u16) , & Value :: int (256u16 , { let __s : & str = "8" ; if __s . starts_with ('-') { let __abs = U256 :: from_str_radix (& __s [1 ..] , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (U256 :: ZERO . wrapping_sub (__abs)) } else if let Ok (__v) = __s . parse :: < i128 > () { I256 :: try_from (__v) . unwrap () } else { let __u = U256 :: from_str_radix (__s , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (__u) } }) , 256u16) , 256u16) ;
            value = bitwise :: or (& bitwise :: and (& bitwise :: shr (& value . clone () , & Value :: int (256u16 , { let __s : & str = "16" ; if __s . starts_with ('-') { let __abs = U256 :: from_str_radix (& __s [1 ..] , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (U256 :: ZERO . wrapping_sub (__abs)) } else if let Ok (__v) = __s . parse :: < i128 > () { I256 :: try_from (__v) . unwrap () } else { let __u = U256 :: from_str_radix (__s , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (__u) } }) , 256u16) , & Value :: int (256u16 , I256 :: from_raw (U256 :: from_str_radix ("0000FFFF0000FFFF0000FFFF0000FFFF0000FFFF0000FFFF0000FFFF0000FFFF" , 16) . unwrap ())) , 256u16) , & bitwise :: shl (& bitwise :: and (& value . clone () , & Value :: int (256u16 , I256 :: from_raw (U256 :: from_str_radix ("0000FFFF0000FFFF0000FFFF0000FFFF0000FFFF0000FFFF0000FFFF0000FFFF" , 16) . unwrap ())) , 256u16) , & Value :: int (256u16 , { let __s : & str = "16" ; if __s . starts_with ('-') { let __abs = U256 :: from_str_radix (& __s [1 ..] , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (U256 :: ZERO . wrapping_sub (__abs)) } else if let Ok (__v) = __s . parse :: < i128 > () { I256 :: try_from (__v) . unwrap () } else { let __u = U256 :: from_str_radix (__s , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (__u) } }) , 256u16) , 256u16) ;
            value = bitwise :: or (& bitwise :: and (& bitwise :: shr (& value . clone () , & Value :: int (256u16 , { let __s : & str = "32" ; if __s . starts_with ('-') { let __abs = U256 :: from_str_radix (& __s [1 ..] , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (U256 :: ZERO . wrapping_sub (__abs)) } else if let Ok (__v) = __s . parse :: < i128 > () { I256 :: try_from (__v) . unwrap () } else { let __u = U256 :: from_str_radix (__s , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (__u) } }) , 256u16) , & Value :: int (256u16 , I256 :: from_raw (U256 :: from_str_radix ("00000000FFFFFFFF00000000FFFFFFFF00000000FFFFFFFF00000000FFFFFFFF" , 16) . unwrap ())) , 256u16) , & bitwise :: shl (& bitwise :: and (& value . clone () , & Value :: int (256u16 , I256 :: from_raw (U256 :: from_str_radix ("00000000FFFFFFFF00000000FFFFFFFF00000000FFFFFFFF00000000FFFFFFFF" , 16) . unwrap ())) , 256u16) , & Value :: int (256u16 , { let __s : & str = "32" ; if __s . starts_with ('-') { let __abs = U256 :: from_str_radix (& __s [1 ..] , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (U256 :: ZERO . wrapping_sub (__abs)) } else if let Ok (__v) = __s . parse :: < i128 > () { I256 :: try_from (__v) . unwrap () } else { let __u = U256 :: from_str_radix (__s , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (__u) } }) , 256u16) , 256u16) ;
            value = bitwise :: or (& bitwise :: and (& bitwise :: shr (& value . clone () , & Value :: int (256u16 , { let __s : & str = "64" ; if __s . starts_with ('-') { let __abs = U256 :: from_str_radix (& __s [1 ..] , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (U256 :: ZERO . wrapping_sub (__abs)) } else if let Ok (__v) = __s . parse :: < i128 > () { I256 :: try_from (__v) . unwrap () } else { let __u = U256 :: from_str_radix (__s , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (__u) } }) , 256u16) , & Value :: int (256u16 , I256 :: from_raw (U256 :: from_str_radix ("0000000000000000FFFFFFFFFFFFFFFF0000000000000000FFFFFFFFFFFFFFFF" , 16) . unwrap ())) , 256u16) , & bitwise :: shl (& bitwise :: and (& value . clone () , & Value :: int (256u16 , I256 :: from_raw (U256 :: from_str_radix ("0000000000000000FFFFFFFFFFFFFFFF0000000000000000FFFFFFFFFFFFFFFF" , 16) . unwrap ())) , 256u16) , & Value :: int (256u16 , { let __s : & str = "64" ; if __s . starts_with ('-') { let __abs = U256 :: from_str_radix (& __s [1 ..] , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (U256 :: ZERO . wrapping_sub (__abs)) } else if let Ok (__v) = __s . parse :: < i128 > () { I256 :: try_from (__v) . unwrap () } else { let __u = U256 :: from_str_radix (__s , 10) . unwrap_or (U256 :: ZERO) ; I256 :: from_raw (__u) } }) , 256u16) , 256u16) ;
            return Ok(bitwise::or(
                &bitwise::shr(
                    &value.clone(),
                    &Value::int(256u16, {
                        let __s: &str = "128";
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
                    256u16,
                ),
                &bitwise::shl(
                    &value.clone(),
                    &Value::int(256u16, {
                        let __s: &str = "128";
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
                    256u16,
                ),
                256u16,
            ));
        }
        Ok(Value::Default)
    }
    pub fn reverse_bytes16_44097(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            value = bitwise::or(
                &bitwise::shr(
                    &bitwise::and(
                        &value.clone(),
                        &Value::int(
                            256u16,
                            I256::from_raw(
                                U256::from_str_radix("FF00FF00FF00FF00FF00FF00FF00FF00", 16)
                                    .unwrap(),
                            ),
                        ),
                        128u16,
                    ),
                    &Value::int(256u16, {
                        let __s: &str = "8";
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
                    128u16,
                ),
                &bitwise::shl(
                    &bitwise::and(
                        &value.clone(),
                        &Value::int(
                            256u16,
                            I256::from_raw(
                                U256::from_str_radix("00FF00FF00FF00FF00FF00FF00FF00FF", 16)
                                    .unwrap(),
                            ),
                        ),
                        128u16,
                    ),
                    &Value::int(256u16, {
                        let __s: &str = "8";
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
                    128u16,
                ),
                128u16,
            );
            value = bitwise::or(
                &bitwise::shr(
                    &bitwise::and(
                        &value.clone(),
                        &Value::int(
                            256u16,
                            I256::from_raw(
                                U256::from_str_radix("FFFF0000FFFF0000FFFF0000FFFF0000", 16)
                                    .unwrap(),
                            ),
                        ),
                        128u16,
                    ),
                    &Value::int(256u16, {
                        let __s: &str = "16";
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
                    128u16,
                ),
                &bitwise::shl(
                    &bitwise::and(
                        &value.clone(),
                        &Value::int(
                            256u16,
                            I256::from_raw(
                                U256::from_str_radix("0000FFFF0000FFFF0000FFFF0000FFFF", 16)
                                    .unwrap(),
                            ),
                        ),
                        128u16,
                    ),
                    &Value::int(256u16, {
                        let __s: &str = "16";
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
                    128u16,
                ),
                128u16,
            );
            value = bitwise::or(
                &bitwise::shr(
                    &bitwise::and(
                        &value.clone(),
                        &Value::int(
                            256u16,
                            I256::from_raw(
                                U256::from_str_radix("FFFFFFFF00000000FFFFFFFF00000000", 16)
                                    .unwrap(),
                            ),
                        ),
                        128u16,
                    ),
                    &Value::int(256u16, {
                        let __s: &str = "32";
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
                    128u16,
                ),
                &bitwise::shl(
                    &bitwise::and(
                        &value.clone(),
                        &Value::int(
                            256u16,
                            I256::from_raw(
                                U256::from_str_radix("00000000FFFFFFFF00000000FFFFFFFF", 16)
                                    .unwrap(),
                            ),
                        ),
                        128u16,
                    ),
                    &Value::int(256u16, {
                        let __s: &str = "32";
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
                    128u16,
                ),
                128u16,
            );
            return Ok(bitwise::or(
                &bitwise::shr(
                    &value.clone(),
                    &Value::int(256u16, {
                        let __s: &str = "64";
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
                    128u16,
                ),
                &bitwise::shl(
                    &value.clone(),
                    &Value::int(256u16, {
                        let __s: &str = "64";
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
                    128u16,
                ),
                128u16,
            ));
        }
        Ok(Value::Default)
    }
    pub fn reverse_bytes8_44152(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            value = bitwise::or(
                &bitwise::shr(
                    &bitwise::and(
                        &value.clone(),
                        &Value::int(
                            256u16,
                            I256::from_raw(U256::from_str_radix("FF00FF00FF00FF00", 16).unwrap()),
                        ),
                        64u16,
                    ),
                    &Value::int(256u16, {
                        let __s: &str = "8";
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
                    64u16,
                ),
                &bitwise::shl(
                    &bitwise::and(
                        &value.clone(),
                        &Value::int(
                            256u16,
                            I256::from_raw(U256::from_str_radix("00FF00FF00FF00FF", 16).unwrap()),
                        ),
                        64u16,
                    ),
                    &Value::int(256u16, {
                        let __s: &str = "8";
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
                    64u16,
                ),
                64u16,
            );
            value = bitwise::or(
                &bitwise::shr(
                    &bitwise::and(
                        &value.clone(),
                        &Value::int(
                            256u16,
                            I256::from_raw(U256::from_str_radix("FFFF0000FFFF0000", 16).unwrap()),
                        ),
                        64u16,
                    ),
                    &Value::int(256u16, {
                        let __s: &str = "16";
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
                    64u16,
                ),
                &bitwise::shl(
                    &bitwise::and(
                        &value.clone(),
                        &Value::int(
                            256u16,
                            I256::from_raw(U256::from_str_radix("0000FFFF0000FFFF", 16).unwrap()),
                        ),
                        64u16,
                    ),
                    &Value::int(256u16, {
                        let __s: &str = "16";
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
                    64u16,
                ),
                64u16,
            );
            return Ok(bitwise::or(
                &bitwise::shr(
                    &value.clone(),
                    &Value::int(256u16, {
                        let __s: &str = "32";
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
                    64u16,
                ),
                &bitwise::shl(
                    &value.clone(),
                    &Value::int(256u16, {
                        let __s: &str = "32";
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
                    64u16,
                ),
                64u16,
            ));
        }
        Ok(Value::Default)
    }
    pub fn reverse_bytes4_44189(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            value = bitwise::or(
                &bitwise::shr(
                    &bitwise::and(
                        &value.clone(),
                        &Value::int(
                            256u16,
                            I256::from_raw(U256::from_str_radix("FF00FF00", 16).unwrap()),
                        ),
                        32u16,
                    ),
                    &Value::int(256u16, {
                        let __s: &str = "8";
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
                    32u16,
                ),
                &bitwise::shl(
                    &bitwise::and(
                        &value.clone(),
                        &Value::int(
                            256u16,
                            I256::from_raw(U256::from_str_radix("00FF00FF", 16).unwrap()),
                        ),
                        32u16,
                    ),
                    &Value::int(256u16, {
                        let __s: &str = "8";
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
                    32u16,
                ),
                32u16,
            );
            return Ok(bitwise::or(
                &bitwise::shr(
                    &value.clone(),
                    &Value::int(256u16, {
                        let __s: &str = "16";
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
                    32u16,
                ),
                &bitwise::shl(
                    &value.clone(),
                    &Value::int(256u16, {
                        let __s: &str = "16";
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
                    32u16,
                ),
                32u16,
            ));
        }
        Ok(Value::Default)
    }
    pub fn reverse_bytes2_44208(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(bitwise::or(
                &bitwise::shr(
                    &value.clone(),
                    &Value::int(256u16, {
                        let __s: &str = "8";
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
                    16u16,
                ),
                &bitwise::shl(
                    &value.clone(),
                    &Value::int(256u16, {
                        let __s: &str = "8";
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
                    16u16,
                ),
                16u16,
            ));
        }
        Ok(Value::Default)
    }
    pub fn clz_44270(ctx: &mut ExecCtx, mut buffer: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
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
                            let mut chunk: Value = {
                                let __arg_0 = buffer.clone();
                                let __arg_1 = i.clone();
                                _unsafe_read_bytes_offset_44282(ctx, __arg_0, __arg_1)?
                            };
                            if (comparison::ne(
                                &chunk.clone(),
                                &cast::cast_fixed_bytes(
                                    &(Value::int(256u16, {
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
                                    })),
                                    32u8,
                                )?,
                            ))
                            .is_true()
                            {
                                return Ok({
                                    let __arg_0 = {
                                        let __l = {
                                            let __l = Value::int(256u16, {
                                                let __s: &str = "8";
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
                                            let __r = i.clone();
                                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                                        };
                                        let __r = {
                                            let __arg_0 =
                                                cast::cast_uint(&(chunk.clone()), 256u16)?;
                                            Math::clz_48312(ctx, __arg_0)?
                                        };
                                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                                    };
                                    let __arg_1 = {
                                        let __l = Value::int(256u16, {
                                            let __s: &str = "8";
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
                                        let __r = match &buffer.clone() {
                                            Value::Array(a) => {
                                                Value::uint(256, U256::from(a.len()))
                                            }
                                            Value::Bytes(b) => {
                                                Value::uint(256, U256::from(b.len()))
                                            }
                                            Value::String(s) => {
                                                Value::uint(256, U256::from(s.len()))
                                            }
                                            Value::Uint { val, .. } if !val.is_zero() => {
                                                Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                                            }
                                            _ => Value::uint(256, U256::ZERO),
                                        };
                                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                                    };
                                    Math::min_46983(ctx, __arg_0, __arg_1)?
                                });
                            }
                        }
                    }
                    i = {
                        let __lhs = i.clone();
                        let __rhs = Value::int(
                            256u16,
                            I256::from_raw(U256::from_str_radix("20", 16).unwrap()),
                        );
                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                }
            }
            return Ok({
                let __l = Value::int(256u16, {
                    let __s: &str = "8";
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
                let __r = match &buffer.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
            });
        }
        Ok(Value::Default)
    }
    pub fn _unsafe_read_bytes_offset_44282(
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
}
