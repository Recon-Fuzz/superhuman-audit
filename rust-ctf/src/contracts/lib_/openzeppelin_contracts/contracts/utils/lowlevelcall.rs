use crate::*;
pub mod LowLevelCall {
    use super::*;
    pub fn call_no_return_44333(
        ctx: &mut ExecCtx,
        mut target: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        {
            return Ok({
                let __arg_0 = target.clone();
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
                let __arg_2 = data.clone();
                call_no_return_44347(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(success)
    }
    pub fn call_no_return_44347(
        ctx: &mut ExecCtx,
        mut target: Value,
        mut value: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                data = match &data {
                    Value::Uint { .. } => data.clone(),
                    _ => {
                        let __bytes_data = data.to_bytes();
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
                    success = Value::uint(256u16, {
                        let __yul_arg_0 = yul_ops::gas(ctx);
                        let __yul_arg_1 = target.to_u256();
                        let __yul_arg_2 = value.to_u256();
                        let __yul_arg_3 =
                            yul_ops::add(data.to_u256(), U256::from_str_radix("20", 16).unwrap());
                        let __yul_arg_4 = {
                            let __yul_arg_0 = data.to_u256();
                            yul_ops::mload(&mut __mem, __yul_arg_0)
                        };
                        let __yul_arg_5 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_6 = U256::from_str_radix("00", 16).unwrap();
                        {
                            let (__g, __a, __v, __ao, __al, __ro, __rl) = (
                                __yul_arg_0,
                                __yul_arg_1,
                                __yul_arg_2,
                                __yul_arg_3,
                                __yul_arg_4,
                                __yul_arg_5,
                                __yul_arg_6,
                            );
                            yul_ops::yul_call(
                                ctx, &mut __mem, __g, __a, __v, __ao, __al, __ro, __rl,
                            )
                        }
                    });
                }
                ctx.mem = __mem;
            }
        }
        Ok(success)
    }
    pub fn call_return64_bytes_44368(
        ctx: &mut ExecCtx,
        mut target: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut result1 = Value::fixed_bytes(32u8, &[]);
        let mut result2 = Value::fixed_bytes(32u8, &[]);
        {
            return Ok({
                let __arg_0 = target.clone();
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
                let __arg_2 = data.clone();
                call_return64_bytes_44386(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Tuple(vec![success, result1, result2]))
    }
    pub fn call_return64_bytes_44386(
        ctx: &mut ExecCtx,
        mut target: Value,
        mut value: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut result1 = Value::fixed_bytes(32u8, &[]);
        let mut result2 = Value::fixed_bytes(32u8, &[]);
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                data = match &data {
                    Value::Uint { .. } => data.clone(),
                    _ => {
                        let __bytes_data = data.to_bytes();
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
                    success = Value::uint(256u16, {
                        let __yul_arg_0 = yul_ops::gas(ctx);
                        let __yul_arg_1 = target.to_u256();
                        let __yul_arg_2 = value.to_u256();
                        let __yul_arg_3 =
                            yul_ops::add(data.to_u256(), U256::from_str_radix("20", 16).unwrap());
                        let __yul_arg_4 = {
                            let __yul_arg_0 = data.to_u256();
                            yul_ops::mload(&mut __mem, __yul_arg_0)
                        };
                        let __yul_arg_5 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_6 = U256::from_str_radix("40", 16).unwrap();
                        {
                            let (__g, __a, __v, __ao, __al, __ro, __rl) = (
                                __yul_arg_0,
                                __yul_arg_1,
                                __yul_arg_2,
                                __yul_arg_3,
                                __yul_arg_4,
                                __yul_arg_5,
                                __yul_arg_6,
                            );
                            yul_ops::yul_call(
                                ctx, &mut __mem, __g, __a, __v, __ao, __al, __ro, __rl,
                            )
                        }
                    });
                    result1 = Value::uint(256u16, {
                        let __yul_arg_0 = U256::from_str_radix("00", 16).unwrap();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    });
                    result2 = Value::uint(256u16, {
                        let __yul_arg_0 = U256::from_str_radix("20", 16).unwrap();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    });
                }
                if let Value::Uint { val: __v, .. } = &result1 {
                    let __be = __v.to_be_bytes::<32>();
                    result1 = Value::FixedBytes {
                        size: 32,
                        val: __be,
                    };
                }
                if let Value::Uint { val: __v, .. } = &result2 {
                    let __be = __v.to_be_bytes::<32>();
                    result2 = Value::FixedBytes {
                        size: 32,
                        val: __be,
                    };
                }
                ctx.mem = __mem;
            }
        }
        Ok(Value::Tuple(vec![success, result1, result2]))
    }
    pub fn staticcall_no_return_44398(
        ctx: &mut ExecCtx,
        mut target: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                data = match &data {
                    Value::Uint { .. } => data.clone(),
                    _ => {
                        let __bytes_data = data.to_bytes();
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
                    success = Value::uint(256u16, {
                        let __yul_arg_0 = yul_ops::gas(ctx);
                        let __yul_arg_1 = target.to_u256();
                        let __yul_arg_2 =
                            yul_ops::add(data.to_u256(), U256::from_str_radix("20", 16).unwrap());
                        let __yul_arg_3 = {
                            let __yul_arg_0 = data.to_u256();
                            yul_ops::mload(&mut __mem, __yul_arg_0)
                        };
                        let __yul_arg_4 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_5 = U256::from_str_radix("00", 16).unwrap();
                        {
                            let (__g, __a, __ao, __al, __ro, __rl) = (
                                __yul_arg_0,
                                __yul_arg_1,
                                __yul_arg_2,
                                __yul_arg_3,
                                __yul_arg_4,
                                __yul_arg_5,
                            );
                            yul_ops::yul_staticcall(
                                ctx, &mut __mem, __g, __a, __ao, __al, __ro, __rl,
                            )
                        }
                    });
                }
                ctx.mem = __mem;
            }
        }
        Ok(success)
    }
    pub fn staticcall_return64_bytes_44414(
        ctx: &mut ExecCtx,
        mut target: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut result1 = Value::fixed_bytes(32u8, &[]);
        let mut result2 = Value::fixed_bytes(32u8, &[]);
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                data = match &data {
                    Value::Uint { .. } => data.clone(),
                    _ => {
                        let __bytes_data = data.to_bytes();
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
                    success = Value::uint(256u16, {
                        let __yul_arg_0 = yul_ops::gas(ctx);
                        let __yul_arg_1 = target.to_u256();
                        let __yul_arg_2 =
                            yul_ops::add(data.to_u256(), U256::from_str_radix("20", 16).unwrap());
                        let __yul_arg_3 = {
                            let __yul_arg_0 = data.to_u256();
                            yul_ops::mload(&mut __mem, __yul_arg_0)
                        };
                        let __yul_arg_4 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_5 = U256::from_str_radix("40", 16).unwrap();
                        {
                            let (__g, __a, __ao, __al, __ro, __rl) = (
                                __yul_arg_0,
                                __yul_arg_1,
                                __yul_arg_2,
                                __yul_arg_3,
                                __yul_arg_4,
                                __yul_arg_5,
                            );
                            yul_ops::yul_staticcall(
                                ctx, &mut __mem, __g, __a, __ao, __al, __ro, __rl,
                            )
                        }
                    });
                    result1 = Value::uint(256u16, {
                        let __yul_arg_0 = U256::from_str_radix("00", 16).unwrap();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    });
                    result2 = Value::uint(256u16, {
                        let __yul_arg_0 = U256::from_str_radix("20", 16).unwrap();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    });
                }
                if let Value::Uint { val: __v, .. } = &result1 {
                    let __be = __v.to_be_bytes::<32>();
                    result1 = Value::FixedBytes {
                        size: 32,
                        val: __be,
                    };
                }
                if let Value::Uint { val: __v, .. } = &result2 {
                    let __be = __v.to_be_bytes::<32>();
                    result2 = Value::FixedBytes {
                        size: 32,
                        val: __be,
                    };
                }
                ctx.mem = __mem;
            }
        }
        Ok(Value::Tuple(vec![success, result1, result2]))
    }
    pub fn delegatecall_no_return_44426(
        ctx: &mut ExecCtx,
        mut target: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                data = match &data {
                    Value::Uint { .. } => data.clone(),
                    _ => {
                        let __bytes_data = data.to_bytes();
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
                    success = Value::uint(256u16, {
                        let __yul_arg_0 = yul_ops::gas(ctx);
                        let __yul_arg_1 = target.to_u256();
                        let __yul_arg_2 =
                            yul_ops::add(data.to_u256(), U256::from_str_radix("20", 16).unwrap());
                        let __yul_arg_3 = {
                            let __yul_arg_0 = data.to_u256();
                            yul_ops::mload(&mut __mem, __yul_arg_0)
                        };
                        let __yul_arg_4 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_5 = U256::from_str_radix("00", 16).unwrap();
                        {
                            let (__g, __a, __ao, __al, __ro, __rl) = (
                                __yul_arg_0,
                                __yul_arg_1,
                                __yul_arg_2,
                                __yul_arg_3,
                                __yul_arg_4,
                                __yul_arg_5,
                            );
                            yul_ops::yul_delegatecall(
                                ctx, &mut __mem, __g, __a, __ao, __al, __ro, __rl,
                            )
                        }
                    });
                }
                ctx.mem = __mem;
            }
        }
        Ok(success)
    }
    pub fn delegatecall_return64_bytes_44442(
        ctx: &mut ExecCtx,
        mut target: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut result1 = Value::fixed_bytes(32u8, &[]);
        let mut result2 = Value::fixed_bytes(32u8, &[]);
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                data = match &data {
                    Value::Uint { .. } => data.clone(),
                    _ => {
                        let __bytes_data = data.to_bytes();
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
                    success = Value::uint(256u16, {
                        let __yul_arg_0 = yul_ops::gas(ctx);
                        let __yul_arg_1 = target.to_u256();
                        let __yul_arg_2 =
                            yul_ops::add(data.to_u256(), U256::from_str_radix("20", 16).unwrap());
                        let __yul_arg_3 = {
                            let __yul_arg_0 = data.to_u256();
                            yul_ops::mload(&mut __mem, __yul_arg_0)
                        };
                        let __yul_arg_4 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_5 = U256::from_str_radix("40", 16).unwrap();
                        {
                            let (__g, __a, __ao, __al, __ro, __rl) = (
                                __yul_arg_0,
                                __yul_arg_1,
                                __yul_arg_2,
                                __yul_arg_3,
                                __yul_arg_4,
                                __yul_arg_5,
                            );
                            yul_ops::yul_delegatecall(
                                ctx, &mut __mem, __g, __a, __ao, __al, __ro, __rl,
                            )
                        }
                    });
                    result1 = Value::uint(256u16, {
                        let __yul_arg_0 = U256::from_str_radix("00", 16).unwrap();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    });
                    result2 = Value::uint(256u16, {
                        let __yul_arg_0 = U256::from_str_radix("20", 16).unwrap();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    });
                }
                if let Value::Uint { val: __v, .. } = &result1 {
                    let __be = __v.to_be_bytes::<32>();
                    result1 = Value::FixedBytes {
                        size: 32,
                        val: __be,
                    };
                }
                if let Value::Uint { val: __v, .. } = &result2 {
                    let __be = __v.to_be_bytes::<32>();
                    result2 = Value::FixedBytes {
                        size: 32,
                        val: __be,
                    };
                }
                ctx.mem = __mem;
            }
        }
        Ok(Value::Tuple(vec![success, result1, result2]))
    }
    pub fn return_data_size_44450(ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut size = Value::uint(256u16, U256::ZERO);
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    size = Value::uint(256u16, yul_ops::returndatasize(ctx));
                }
                ctx.mem = __mem;
            }
        }
        Ok(size)
    }
    pub fn return_data_44458(ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut result = Value::Bytes(Vec::new());
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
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
                    result = Value::uint(256u16, {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    });
                    {
                        let __yul_arg_0 = result.to_u256();
                        let __yul_arg_1 = yul_ops::returndatasize(ctx);
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 =
                            yul_ops::add(result.to_u256(), U256::from_str_radix("20", 16).unwrap());
                        let __yul_arg_1 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_2 = yul_ops::returndatasize(ctx);
                        yul_ops::returndatacopy(
                            ctx,
                            &mut __mem,
                            __yul_arg_0,
                            __yul_arg_1,
                            __yul_arg_2,
                        )?
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        let __yul_arg_1 = yul_ops::add(
                            result.to_u256(),
                            yul_ops::add(
                                U256::from_str_radix("20", 16).unwrap(),
                                yul_ops::returndatasize(ctx),
                            ),
                        );
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                }
                ctx.mem = __mem;
            }
        }
        Ok({
            let __ptr = result.to_u256();
            let __len = yul_ops::mload(&mut ctx.mem, __ptr).to::<u64>() as usize;
            let __data = ctx
                .mem
                .read_bytes((__ptr + U256::from(32u64)).to::<u64>() as usize, __len);
            Value::Bytes(__data)
        })
    }
    pub fn bubble_revert_44464(ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    let mut fmp: U256 = {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    };
                    {
                        let __yul_arg_0 = fmp;
                        let __yul_arg_1 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_2 = yul_ops::returndatasize(ctx);
                        yul_ops::returndatacopy(
                            ctx,
                            &mut __mem,
                            __yul_arg_0,
                            __yul_arg_1,
                            __yul_arg_2,
                        )?
                    };
                    {
                        let __yul_arg_0 = fmp;
                        let __yul_arg_1 = yul_ops::returndatasize(ctx);
                        {
                            let (__o, __s) = (__yul_arg_0, __yul_arg_1);
                            return Err(yul_ops::yul_revert(&mut __mem, __o, __s));
                        }
                    };
                }
                ctx.mem = __mem;
            }
        }
        Ok(())
    }
    pub fn bubble_revert_44471(ctx: &mut ExecCtx, mut returndata: Value) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                returndata = match &returndata {
                    Value::Uint { .. } => returndata.clone(),
                    _ => {
                        let __bytes_data = returndata.to_bytes();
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
                            returndata.to_u256(),
                            U256::from_str_radix("20", 16).unwrap(),
                        );
                        let __yul_arg_1 = {
                            let __yul_arg_0 = returndata.to_u256();
                            yul_ops::mload(&mut __mem, __yul_arg_0)
                        };
                        {
                            let (__o, __s) = (__yul_arg_0, __yul_arg_1);
                            return Err(yul_ops::yul_revert(&mut __mem, __o, __s));
                        }
                    };
                }
                ctx.mem = __mem;
            }
        }
        Ok(())
    }
}
