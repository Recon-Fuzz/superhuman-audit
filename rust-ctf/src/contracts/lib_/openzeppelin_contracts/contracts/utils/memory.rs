pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::math::math::Math;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::panic::Panic;
use crate::*;
pub mod Memory {
    use super::*;
    pub fn get_free_memory_pointer_44490(ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut ptr = Value::Default;
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    ptr = Value::uint(256u16, {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    });
                }
                ctx.mem = __mem;
            }
        }
        Ok(ptr)
    }
    pub fn unsafe_set_free_memory_pointer_44499(
        ctx: &mut ExecCtx,
        mut ptr: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        let __yul_arg_1 = ptr.to_u256();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                }
                ctx.mem = __mem;
            }
        }
        Ok(())
    }
    pub fn forward_44528(
        ctx: &mut ExecCtx,
        mut ptr: Value,
        mut offset: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(cast::cast_fixed_bytes(
                &({
                    let __l = cast::cast_uint(&(ptr.clone()), 256u16)?;
                    let __r = offset.clone();
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                }),
                32u8,
            )?);
        }
        Ok(Value::Default)
    }
    pub fn equal_44551(ctx: &mut ExecCtx, mut ptr1: Value, mut ptr2: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(comparison::eq(&ptr1.clone(), &ptr2.clone()));
        }
        Ok(Value::Default)
    }
    pub fn as_slice_44564(ctx: &mut ExecCtx, mut self_: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut result = Value::Default;
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                self_ = match &self_ {
                    Value::Uint { .. } => self_.clone(),
                    _ => {
                        let __bytes_data = self_.to_bytes();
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
                    result = Value::uint(
                        256u16,
                        yul_ops::or(
                            yul_ops::shl(U256::from_str_radix("128", 10).unwrap_or(U256::ZERO), {
                                let __yul_arg_0 = self_.to_u256();
                                yul_ops::mload(&mut __mem, __yul_arg_0)
                            }),
                            yul_ops::add(self_.to_u256(), U256::from_str_radix("20", 16).unwrap()),
                        ),
                    );
                }
                ctx.mem = __mem;
            }
        }
        Ok(result)
    }
    pub fn length_44575(ctx: &mut ExecCtx, mut self_: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut result = Value::uint(256u16, U256::ZERO);
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    result = Value::uint(
                        256u16,
                        yul_ops::shr(
                            U256::from_str_radix("128", 10).unwrap_or(U256::ZERO),
                            self_.to_u256(),
                        ),
                    );
                }
                ctx.mem = __mem;
            }
        }
        Ok(result)
    }
    pub fn slice_44615(
        ctx: &mut ExecCtx,
        mut self_: Value,
        mut offset: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::gt(
                &offset.clone(),
                &{
                    let __arg_0 = self_.clone();
                    length_44575(ctx, __arg_0)?
                },
                false,
            ))
            .is_true()
            {
                {
                    let __arg_0 = Panic::ARRAY_OUT_OF_BOUNDS();
                    Panic::panic_44872(ctx, __arg_0)?
                };
            }
            return Ok({
                let __arg_0 = {
                    let __l = {
                        let __arg_0 = self_.clone();
                        length_44575(ctx, __arg_0)?
                    };
                    let __r = offset.clone();
                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_1 = {
                    let __arg_0 = {
                        let __arg_0 = self_.clone();
                        _pointer_44820(ctx, __arg_0)?
                    };
                    let __arg_1 = offset.clone();
                    forward_44528(ctx, __arg_0, __arg_1)?
                };
                _as_slice_44808(ctx, __arg_0, __arg_1)?
            });
        }
        Ok(Value::Default)
    }
    pub fn slice_44655(
        ctx: &mut ExecCtx,
        mut self_: Value,
        mut offset: Value,
        mut len: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::gt(
                &{
                    let __l = offset.clone();
                    let __r = len.clone();
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                },
                &{
                    let __arg_0 = self_.clone();
                    length_44575(ctx, __arg_0)?
                },
                false,
            ))
            .is_true()
            {
                {
                    let __arg_0 = Panic::ARRAY_OUT_OF_BOUNDS();
                    Panic::panic_44872(ctx, __arg_0)?
                };
            }
            return Ok({
                let __arg_0 = len.clone();
                let __arg_1 = {
                    let __arg_0 = {
                        let __arg_0 = self_.clone();
                        _pointer_44820(ctx, __arg_0)?
                    };
                    let __arg_1 = offset.clone();
                    forward_44528(ctx, __arg_0, __arg_1)?
                };
                _as_slice_44808(ctx, __arg_0, __arg_1)?
            });
        }
        Ok(Value::Default)
    }
    pub fn load_44691(
        ctx: &mut ExecCtx,
        mut self_: Value,
        mut offset: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut value = Value::fixed_bytes(32u8, &[]);
        {
            let mut outOfBoundBytes: Value = {
                let __arg_0 = {
                    let __l = Value::int(
                        256u16,
                        I256::from_raw(U256::from_str_radix("20", 16).unwrap()),
                    );
                    let __r = offset.clone();
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_1 = {
                    let __arg_0 = self_.clone();
                    length_44575(ctx, __arg_0)?
                };
                Math::saturating_sub_46888(ctx, __arg_0, __arg_1)?
            };
            if (comparison::gt(
                &outOfBoundBytes.clone(),
                &Value::int(
                    256u16,
                    I256::from_raw(U256::from_str_radix("1f", 16).unwrap()),
                ),
                false,
            ))
            .is_true()
            {
                {
                    let __arg_0 = Panic::ARRAY_OUT_OF_BOUNDS();
                    Panic::panic_44872(ctx, __arg_0)?
                };
            }
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    value = Value::uint(
                        256u16,
                        yul_ops::and(
                            {
                                let __yul_arg_0 = yul_ops::add(
                                    yul_ops::and(
                                        self_.to_u256(),
                                        yul_ops::shr(
                                            U256::from_str_radix("128", 10).unwrap_or(U256::ZERO),
                                            yul_ops::not(
                                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                            ),
                                        ),
                                    ),
                                    offset.to_u256(),
                                );
                                yul_ops::mload(&mut __mem, __yul_arg_0)
                            },
                            yul_ops::shl(
                                yul_ops::mul(
                                    U256::from_str_radix("8", 10).unwrap_or(U256::ZERO),
                                    outOfBoundBytes.to_u256(),
                                ),
                                yul_ops::not(U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                            ),
                        ),
                    );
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
    pub fn to_bytes_44717(ctx: &mut ExecCtx, mut self_: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut result = Value::Bytes(Vec::new());
        {
            let mut len: Value = {
                let __arg_0 = self_.clone();
                length_44575(ctx, __arg_0)?
            };
            let mut ptr: Value = {
                let __arg_0 = self_.clone();
                _pointer_44820(ctx, __arg_0)?
            };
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
                        let __yul_arg_1 = len.to_u256();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 =
                            yul_ops::add(result.to_u256(), U256::from_str_radix("20", 16).unwrap());
                        let __yul_arg_1 = ptr.to_u256();
                        let __yul_arg_2 = len.to_u256();
                        yul_ops::mcopy(&mut __mem, __yul_arg_0, __yul_arg_1, __yul_arg_2)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        let __yul_arg_1 = yul_ops::add(
                            yul_ops::add(result.to_u256(), len.to_u256()),
                            U256::from_str_radix("20", 16).unwrap(),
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
    pub fn equal_44761(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut result = Value::Bool(false);
        {
            let mut ptrA: Value = {
                let __arg_0 = a.clone();
                _pointer_44820(ctx, __arg_0)?
            };
            let mut ptrB: Value = {
                let __arg_0 = b.clone();
                _pointer_44820(ctx, __arg_0)?
            };
            let mut lenA: Value = {
                let __arg_0 = a.clone();
                length_44575(ctx, __arg_0)?
            };
            let mut lenB: Value = {
                let __arg_0 = b.clone();
                length_44575(ctx, __arg_0)?
            };
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    result = Value::uint(
                        256u16,
                        yul_ops::eq(
                            {
                                let __yul_arg_0 = ptrA.to_u256();
                                let __yul_arg_1 = lenA.to_u256();
                                yul_ops::yul_keccak256(ctx, &mut __mem, __yul_arg_0, __yul_arg_1)
                            },
                            {
                                let __yul_arg_0 = ptrB.to_u256();
                                let __yul_arg_1 = lenB.to_u256();
                                yul_ops::yul_keccak256(ctx, &mut __mem, __yul_arg_0, __yul_arg_1)
                            },
                        ),
                    );
                }
                ctx.mem = __mem;
            }
        }
        Ok(result)
    }
    pub fn is_reserved_44794(ctx: &mut ExecCtx, mut self_: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut result = Value::Bool(false);
        {
            let mut fmp: Value = { get_free_memory_pointer_44490(ctx)? };
            let mut end: Value = {
                let __arg_0 = {
                    let __arg_0 = self_.clone();
                    _pointer_44820(ctx, __arg_0)?
                };
                let __arg_1 = {
                    let __arg_0 = self_.clone();
                    length_44575(ctx, __arg_0)?
                };
                forward_44528(ctx, __arg_0, __arg_1)?
            };
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    result = Value::uint(
                        256u16,
                        yul_ops::iszero(yul_ops::lt(fmp.to_u256(), end.to_u256())),
                    );
                }
                ctx.mem = __mem;
            }
        }
        Ok(result)
    }
    pub fn _as_slice_44808(
        ctx: &mut ExecCtx,
        mut len: Value,
        mut ptr: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut result = Value::Default;
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    result = Value::uint(
                        256u16,
                        yul_ops::or(
                            yul_ops::shl(
                                U256::from_str_radix("128", 10).unwrap_or(U256::ZERO),
                                len.to_u256(),
                            ),
                            ptr.to_u256(),
                        ),
                    );
                }
                ctx.mem = __mem;
            }
        }
        Ok(result)
    }
    pub fn _pointer_44820(ctx: &mut ExecCtx, mut self_: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut result = Value::Default;
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    result = Value::uint(
                        256u16,
                        yul_ops::and(
                            self_.to_u256(),
                            yul_ops::shr(
                                U256::from_str_radix("128", 10).unwrap_or(U256::ZERO),
                                yul_ops::not(U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                            ),
                        ),
                    );
                }
                ctx.mem = __mem;
            }
        }
        Ok(result)
    }
}
