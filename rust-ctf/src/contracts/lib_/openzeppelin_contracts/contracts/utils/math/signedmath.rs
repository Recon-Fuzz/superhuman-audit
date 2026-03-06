pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::math::safecast::SafeCast;
use crate::*;
pub mod SignedMath {
    use super::*;
    pub fn ternary_50113(
        ctx: &mut ExecCtx,
        mut condition: Value,
        mut a: Value,
        mut b: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                return Ok(bitwise::xor(
                    &b.clone(),
                    &{
                        let __l = bitwise::xor(&a.clone(), &b.clone(), 256u16);
                        let __r = cast::cast_int(
                            &({
                                let __arg_0 = condition.clone();
                                SafeCast::to_uint_50077(ctx, __arg_0)?
                            }),
                            256u16,
                        )?;
                        arithmetic::mul(ctx, &__l, &__r, 256u16, true)?
                    },
                    256u16,
                ));
            }
        }
        Ok(Value::Default)
    }
    pub fn max_50132(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = comparison::gt(&a.clone(), &b.clone(), true);
                let __arg_1 = a.clone();
                let __arg_2 = b.clone();
                ternary_50113(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Default)
    }
    pub fn min_50151(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = comparison::lt(&a.clone(), &b.clone(), true);
                let __arg_1 = a.clone();
                let __arg_2 = b.clone();
                ternary_50113(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Default)
    }
    pub fn average_50195(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut x: Value = {
                let __l = bitwise::and(&a.clone(), &b.clone(), 256u16);
                let __r = bitwise::sar(
                    &bitwise::xor(&a.clone(), &b.clone(), 256u16),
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
                    256u16,
                );
                arithmetic::add(ctx, &__l, &__r, 256u16, true)?
            };
            return Ok({
                let __l = x.clone();
                let __r = bitwise::and(
                    &cast::cast_int(
                        &(bitwise::shr(
                            &cast::cast_uint(&(x.clone()), 256u16)?,
                            &Value::int(256u16, {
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
                            }),
                            256u16,
                        )),
                        256u16,
                    )?,
                    &bitwise::xor(&a.clone(), &b.clone(), 256u16),
                    256u16,
                );
                arithmetic::add(ctx, &__l, &__r, 256u16, true)?
            });
        }
        Ok(Value::Default)
    }
    pub fn abs_50221(ctx: &mut ExecCtx, mut n: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                let mut mask: Value = bitwise::sar(
                    &n.clone(),
                    &Value::int(256u16, {
                        let __s: &str = "255";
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
                );
                return Ok(cast::cast_uint(
                    &(bitwise::xor(
                        &{
                            let __l = n.clone();
                            let __r = mask.clone();
                            arithmetic::add(ctx, &__l, &__r, 256u16, true)?
                        },
                        &mask.clone(),
                        256u16,
                    )),
                    256u16,
                )?);
            }
        }
        Ok(Value::Default)
    }
}
