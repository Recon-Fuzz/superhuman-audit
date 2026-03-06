pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::math::safecast::SafeCast;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::panic::Panic;
use crate::*;
pub mod Math {
    use super::*;
    pub mod Rounding {
        pub const Floor: u8 = 0u8;
        pub const Ceil: u8 = 1u8;
        pub const Trunc: u8 = 2u8;
        pub const Expand: u8 = 3u8;
        pub const COUNT: u8 = 4u8;
    }
    pub fn add512_46682(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut high = Value::uint(256u16, U256::ZERO);
        let mut low = Value::uint(256u16, U256::ZERO);
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    low = Value::uint(256u16, yul_ops::add(a.to_u256(), b.to_u256()));
                    high = Value::uint(256u16, yul_ops::lt(low.to_u256(), a.to_u256()));
                }
                ctx.mem = __mem;
            }
        }
        Ok(Value::Tuple(vec![high, low]))
    }
    pub fn mul512_46696(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut high = Value::uint(256u16, U256::ZERO);
        let mut low = Value::uint(256u16, U256::ZERO);
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    let mut mm: U256 = yul_ops::mulmod(
                        a.to_u256(),
                        b.to_u256(),
                        yul_ops::not(U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    );
                    low = Value::uint(256u16, yul_ops::mul(a.to_u256(), b.to_u256()));
                    high = Value::uint(
                        256u16,
                        yul_ops::sub(
                            yul_ops::sub(mm, low.to_u256()),
                            yul_ops::lt(mm, low.to_u256()),
                        ),
                    );
                }
                ctx.mem = __mem;
            }
        }
        Ok(Value::Tuple(vec![high, low]))
    }
    pub fn try_add_46731(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut result = Value::uint(256u16, U256::ZERO);
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                let mut c: Value = {
                    let __l = a.clone();
                    let __r = b.clone();
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                success = comparison::ge(&c.clone(), &a.clone(), false);
                result = {
                    let __l = c.clone();
                    let __r = {
                        let __arg_0 = success.clone();
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    };
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                };
            }
        }
        Ok(Value::Tuple(vec![success, result]))
    }
    pub fn try_sub_46766(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut result = Value::uint(256u16, U256::ZERO);
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                let mut c: Value = {
                    let __l = a.clone();
                    let __r = b.clone();
                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                };
                success = comparison::le(&c.clone(), &a.clone(), false);
                result = {
                    let __l = c.clone();
                    let __r = {
                        let __arg_0 = success.clone();
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    };
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                };
            }
        }
        Ok(Value::Tuple(vec![success, result]))
    }
    pub fn try_mul_46796(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut result = Value::uint(256u16, U256::ZERO);
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                let mut c: Value = {
                    let __l = a.clone();
                    let __r = b.clone();
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                };
                {
                    let mut __mem = std::mem::take(&mut ctx.mem);
                    {
                        success = Value::uint(
                            256u16,
                            yul_ops::or(
                                yul_ops::eq(yul_ops::div(c.to_u256(), a.to_u256()), b.to_u256()),
                                yul_ops::iszero(a.to_u256()),
                            ),
                        );
                    }
                    ctx.mem = __mem;
                }
                result = {
                    let __l = c.clone();
                    let __r = {
                        let __arg_0 = success.clone();
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    };
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                };
            }
        }
        Ok(Value::Tuple(vec![success, result]))
    }
    pub fn try_div_46817(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut result = Value::uint(256u16, U256::ZERO);
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                success = comparison::gt(
                    &b.clone(),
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
                    false,
                );
                {
                    let mut __mem = std::mem::take(&mut ctx.mem);
                    {
                        result = Value::uint(256u16, yul_ops::div(a.to_u256(), b.to_u256()));
                    }
                    ctx.mem = __mem;
                }
            }
        }
        Ok(Value::Tuple(vec![success, result]))
    }
    pub fn try_mod_46838(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut result = Value::uint(256u16, U256::ZERO);
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                success = comparison::gt(
                    &b.clone(),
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
                    false,
                );
                {
                    let mut __mem = std::mem::take(&mut ctx.mem);
                    {
                        result = Value::uint(256u16, yul_ops::r#mod(a.to_u256(), b.to_u256()));
                    }
                    ctx.mem = __mem;
                }
            }
        }
        Ok(Value::Tuple(vec![success, result]))
    }
    pub fn saturating_add_46868(
        ctx: &mut ExecCtx,
        mut a: Value,
        mut b: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let __tup_0 = {
                let __arg_0 = a.clone();
                let __arg_1 = b.clone();
                try_add_46731(ctx, __arg_0, __arg_1)?
            };
            let mut success = __tup_0.tuple_get(0usize);
            let mut result = __tup_0.tuple_get(1usize);
            return Ok({
                let __arg_0 = success.clone();
                let __arg_1 = result.clone();
                let __arg_2 = Value::uint(256, U256::MAX);
                ternary_46945(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Default)
    }
    pub fn saturating_sub_46888(
        ctx: &mut ExecCtx,
        mut a: Value,
        mut b: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let __tup_1 = {
                let __arg_0 = a.clone();
                let __arg_1 = b.clone();
                try_sub_46766(ctx, __arg_0, __arg_1)?
            };
            let mut result = __tup_1.tuple_get(1usize);
            return Ok(result.clone());
        }
        Ok(Value::Default)
    }
    pub fn saturating_mul_46918(
        ctx: &mut ExecCtx,
        mut a: Value,
        mut b: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let __tup_2 = {
                let __arg_0 = a.clone();
                let __arg_1 = b.clone();
                try_mul_46796(ctx, __arg_0, __arg_1)?
            };
            let mut success = __tup_2.tuple_get(0usize);
            let mut result = __tup_2.tuple_get(1usize);
            return Ok({
                let __arg_0 = success.clone();
                let __arg_1 = result.clone();
                let __arg_2 = Value::uint(256, U256::MAX);
                ternary_46945(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Default)
    }
    pub fn ternary_46945(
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
                        let __r = {
                            let __arg_0 = condition.clone();
                            SafeCast::to_uint_50077(ctx, __arg_0)?
                        };
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    },
                    256u16,
                ));
            }
        }
        Ok(Value::Default)
    }
    pub fn max_46964(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = comparison::gt(&a.clone(), &b.clone(), false);
                let __arg_1 = a.clone();
                let __arg_2 = b.clone();
                ternary_46945(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Default)
    }
    pub fn min_46983(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = comparison::lt(&a.clone(), &b.clone(), false);
                let __arg_1 = a.clone();
                let __arg_2 = b.clone();
                ternary_46945(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Default)
    }
    pub fn average_47007(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                return Ok({
                    let __l = bitwise::and(&a.clone(), &b.clone(), 256u16);
                    let __r = {
                        let __l = bitwise::xor(&a.clone(), &b.clone(), 256u16);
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
                        arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                });
            }
        }
        Ok(Value::Default)
    }
    pub fn ceil_div_47048(ctx: &mut ExecCtx, mut a: Value, mut b: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::eq(
                &b.clone(),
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
                {
                    let __arg_0 = Panic::DIVISION_BY_ZERO();
                    Panic::panic_44872(ctx, __arg_0)?
                };
            }
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                return Ok({
                    let __l = {
                        let __arg_0 = comparison::gt(
                            &a.clone(),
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
                            false,
                        );
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    };
                    let __r = {
                        let __l = {
                            let __l = {
                                let __l = a.clone();
                                let __r = Value::int(256u16, {
                                    let __s: &str = "1";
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
                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                            };
                            let __r = b.clone();
                            arithmetic::div(ctx, &__l, &__r, 256u16, false)?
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
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                });
            }
        }
        Ok(Value::Default)
    }
    pub fn mul_div_47184(
        ctx: &mut ExecCtx,
        mut x: Value,
        mut y: Value,
        mut denominator: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut result = Value::uint(256u16, U256::ZERO);
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                let __tup_3 = {
                    let __arg_0 = x.clone();
                    let __arg_1 = y.clone();
                    mul512_46696(ctx, __arg_0, __arg_1)?
                };
                let mut high = __tup_3.tuple_get(0usize);
                let mut low = __tup_3.tuple_get(1usize);
                if (comparison::eq(
                    &high.clone(),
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
                    return Ok({
                        let __l = low.clone();
                        let __r = denominator.clone();
                        arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                    });
                }
                if (comparison::le(&denominator.clone(), &high.clone(), false)).is_true() {
                    {
                        let __arg_0 = {
                            let __arg_0 = comparison::eq(
                                &denominator.clone(),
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
                            );
                            let __arg_1 = Panic::DIVISION_BY_ZERO();
                            let __arg_2 = Panic::UNDER_OVERFLOW();
                            ternary_46945(ctx, __arg_0, __arg_1, __arg_2)?
                        };
                        Panic::panic_44872(ctx, __arg_0)?
                    };
                }
                let mut remainder: Value = Value::uint(256u16, U256::ZERO);
                {
                    let mut __mem = std::mem::take(&mut ctx.mem);
                    {
                        remainder = Value::uint(
                            256u16,
                            yul_ops::mulmod(x.to_u256(), y.to_u256(), denominator.to_u256()),
                        );
                        high = Value::uint(
                            256u16,
                            yul_ops::sub(
                                high.to_u256(),
                                yul_ops::gt(remainder.to_u256(), low.to_u256()),
                            ),
                        );
                        low = Value::uint(256u16, yul_ops::sub(low.to_u256(), remainder.to_u256()));
                    }
                    ctx.mem = __mem;
                }
                let mut twos: Value = bitwise::and(
                    &denominator.clone(),
                    &{
                        let __l = Value::int(256u16, {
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
                        });
                        let __r = denominator.clone();
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    },
                    256u16,
                );
                {
                    let mut __mem = std::mem::take(&mut ctx.mem);
                    {
                        denominator = Value::uint(
                            256u16,
                            yul_ops::div(denominator.to_u256(), twos.to_u256()),
                        );
                        low = Value::uint(256u16, yul_ops::div(low.to_u256(), twos.to_u256()));
                        twos = Value::uint(
                            256u16,
                            yul_ops::add(
                                yul_ops::div(
                                    yul_ops::sub(
                                        U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                        twos.to_u256(),
                                    ),
                                    twos.to_u256(),
                                ),
                                U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                            ),
                        );
                    }
                    ctx.mem = __mem;
                }
                low = bitwise::or(
                    &low.clone(),
                    &{
                        let __l = high.clone();
                        let __r = twos.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    },
                    256u16,
                );
                let mut inverse: Value = bitwise::xor(
                    &{
                        let __l = Value::int(256u16, {
                            let __s: &str = "3";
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
                        let __r = denominator.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    },
                    &Value::int(256u16, {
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
                    }),
                    256u16,
                );
                inverse = {
                    let __lhs = inverse.clone();
                    let __rhs = {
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
                        let __r = {
                            let __l = denominator.clone();
                            let __r = inverse.clone();
                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                        };
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::mul(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                inverse = {
                    let __lhs = inverse.clone();
                    let __rhs = {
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
                        let __r = {
                            let __l = denominator.clone();
                            let __r = inverse.clone();
                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                        };
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::mul(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                inverse = {
                    let __lhs = inverse.clone();
                    let __rhs = {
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
                        let __r = {
                            let __l = denominator.clone();
                            let __r = inverse.clone();
                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                        };
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::mul(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                inverse = {
                    let __lhs = inverse.clone();
                    let __rhs = {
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
                        let __r = {
                            let __l = denominator.clone();
                            let __r = inverse.clone();
                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                        };
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::mul(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                inverse = {
                    let __lhs = inverse.clone();
                    let __rhs = {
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
                        let __r = {
                            let __l = denominator.clone();
                            let __r = inverse.clone();
                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                        };
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::mul(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                inverse = {
                    let __lhs = inverse.clone();
                    let __rhs = {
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
                        let __r = {
                            let __l = denominator.clone();
                            let __r = inverse.clone();
                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                        };
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::mul(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                result = {
                    let __l = low.clone();
                    let __r = inverse.clone();
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                };
                return Ok(result.clone());
            }
        }
        Ok(result)
    }
    pub fn mul_div_47221(
        ctx: &mut ExecCtx,
        mut x: Value,
        mut y: Value,
        mut denominator: Value,
        mut rounding: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __l = {
                    let __arg_0 = x.clone();
                    let __arg_1 = y.clone();
                    let __arg_2 = denominator.clone();
                    mul_div_47184(ctx, __arg_0, __arg_1, __arg_2)?
                };
                let __r = {
                    let __arg_0 = Value::Bool(
                        ({
                            let __arg_0 = rounding.clone();
                            unsigned_rounds_up_48291(ctx, __arg_0)?
                        })
                        .is_true()
                            && (comparison::gt(
                                &{
                                    let __n = (denominator.clone()).to_u256();
                                    if __n.is_zero() {
                                        return Err(Revert::panic(0x12));
                                    }
                                    Value::uint(
                                        256,
                                        (x.clone()).to_u256().mul_mod((y.clone()).to_u256(), __n),
                                    )
                                },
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
                            ))
                            .is_true(),
                    );
                    SafeCast::to_uint_50077(ctx, __arg_0)?
                };
                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
            });
        }
        Ok(Value::Default)
    }
    pub fn mul_shr_47271(
        ctx: &mut ExecCtx,
        mut x: Value,
        mut y: Value,
        mut n: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut result = Value::uint(256u16, U256::ZERO);
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                let __tup_4 = {
                    let __arg_0 = x.clone();
                    let __arg_1 = y.clone();
                    mul512_46696(ctx, __arg_0, __arg_1)?
                };
                let mut high = __tup_4.tuple_get(0usize);
                let mut low = __tup_4.tuple_get(1usize);
                if (comparison::ge(
                    &high.clone(),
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
                        &n.clone(),
                        256u16,
                    ),
                    false,
                ))
                .is_true()
                {
                    {
                        let __arg_0 = Panic::UNDER_OVERFLOW();
                        Panic::panic_44872(ctx, __arg_0)?
                    };
                }
                return Ok(bitwise::or(
                    &bitwise::shl(
                        &high.clone(),
                        &{
                            let __l = Value::int(256u16, {
                                let __s: &str = "256";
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
                            let __r = n.clone();
                            arithmetic::sub(ctx, &__l, &__r, 16u16, false)?
                        },
                        256u16,
                    ),
                    &bitwise::shr(&low.clone(), &n.clone(), 256u16),
                    256u16,
                ));
            }
        }
        Ok(result)
    }
    pub fn mul_shr_47310(
        ctx: &mut ExecCtx,
        mut x: Value,
        mut y: Value,
        mut n: Value,
        mut rounding: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __l = {
                    let __arg_0 = x.clone();
                    let __arg_1 = y.clone();
                    let __arg_2 = n.clone();
                    mul_shr_47271(ctx, __arg_0, __arg_1, __arg_2)?
                };
                let __r = {
                    let __arg_0 = Value::Bool(
                        ({
                            let __arg_0 = rounding.clone();
                            unsigned_rounds_up_48291(ctx, __arg_0)?
                        })
                        .is_true()
                            && (comparison::gt(
                                &{
                                    let __n = (bitwise::shl(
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
                                        &n.clone(),
                                        256u16,
                                    ))
                                    .to_u256();
                                    if __n.is_zero() {
                                        return Err(Revert::panic(0x12));
                                    }
                                    Value::uint(
                                        256,
                                        (x.clone()).to_u256().mul_mod((y.clone()).to_u256(), __n),
                                    )
                                },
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
                            ))
                            .is_true(),
                    );
                    SafeCast::to_uint_50077(ctx, __arg_0)?
                };
                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
            });
        }
        Ok(Value::Default)
    }
    pub fn inv_mod_47407(ctx: &mut ExecCtx, mut a: Value, mut n: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                if (comparison::eq(
                    &n.clone(),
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
                    return Ok(Value::int(256u16, {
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
                    }));
                }
                let mut remainder: Value = {
                    let __l = a.clone();
                    let __r = n.clone();
                    arithmetic::modulo(ctx, &__l, &__r, 256u16, false)?
                };
                let mut gcd: Value = n.clone();
                let mut x: Value = Value::int(256u16, {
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
                let mut y: Value = Value::int(256u16, {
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
                while {
                    let __c = comparison::ne(
                        &remainder.clone(),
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
                    );
                    __c.is_true()
                }  {
                    let mut quotient: Value = {
                        let __l = gcd.clone();
                        let __r = remainder.clone();
                        arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                    };
                    {
                        let __tup_5 = Value::Tuple(vec![remainder.clone(), {
                            let __l = gcd.clone();
                            let __r = {
                                let __l = remainder.clone();
                                let __r = quotient.clone();
                                arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                            };
                            arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                        }]);
                        gcd = __tup_5.tuple_get(0usize);
                        remainder = __tup_5.tuple_get(1usize);
                        Value::Default
                    };
                    {
                        let __tup_6 = Value::Tuple(vec![y.clone(), {
                            let __l = x.clone();
                            let __r = {
                                let __l = y.clone();
                                let __r = cast::cast_int(&(quotient.clone()), 256u16)?;
                                arithmetic::mul(ctx, &__l, &__r, 256u16, true)?
                            };
                            arithmetic::sub(ctx, &__l, &__r, 256u16, true)?
                        }]);
                        x = __tup_6.tuple_get(0usize);
                        y = __tup_6.tuple_get(1usize);
                        Value::Default
                    };
                }
                if (comparison::ne(
                    &gcd.clone(),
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
                ))
                .is_true()
                {
                    return Ok(Value::int(256u16, {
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
                    }));
                }
                return Ok({
                    let __arg_0 = comparison::lt(
                        &x.clone(),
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
                    );
                    let __arg_1 = {
                        let __l = n.clone();
                        let __r = cast::cast_uint(
                            &({
                                let __neg_val = x.clone();
                                arithmetic::neg(ctx, &__neg_val, 256u16)?
                            }),
                            256u16,
                        )?;
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __arg_2 = cast::cast_uint(&(x.clone()), 256u16)?;
                    ternary_46945(ctx, __arg_0, __arg_1, __arg_2)?
                });
            }
        }
        Ok(Value::Default)
    }
    pub fn inv_mod_prime_47428(
        ctx: &mut ExecCtx,
        mut a: Value,
        mut p: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                return Ok({
                    let __arg_0 = a.clone();
                    let __arg_1 = {
                        let __l = p.clone();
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
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __arg_2 = p.clone();
                    Math::mod_exp_47464(ctx, __arg_0, __arg_1, __arg_2)?
                });
            }
        }
        Ok(Value::Default)
    }
    pub fn mod_exp_47464(
        ctx: &mut ExecCtx,
        mut b: Value,
        mut e: Value,
        mut m: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let __tup_7 = {
                let __arg_0 = b.clone();
                let __arg_1 = e.clone();
                let __arg_2 = m.clone();
                try_mod_exp_47488(ctx, __arg_0, __arg_1, __arg_2)?
            };
            let mut success = __tup_7.tuple_get(0usize);
            let mut result = __tup_7.tuple_get(1usize);
            if (Value::Bool(!(success.clone()).is_true())).is_true() {
                {
                    let __arg_0 = Panic::DIVISION_BY_ZERO();
                    Panic::panic_44872(ctx, __arg_0)?
                };
            }
            return Ok(result.clone());
        }
        Ok(Value::Default)
    }
    pub fn try_mod_exp_47488(
        ctx: &mut ExecCtx,
        mut b: Value,
        mut e: Value,
        mut m: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut result = Value::uint(256u16, U256::ZERO);
        {
            if (comparison::eq(
                &m.clone(),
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
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    let mut ptr: U256 = {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    };
                    {
                        let __yul_arg_0 = ptr;
                        let __yul_arg_1 = U256::from_str_radix("20", 16).unwrap();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 =
                            yul_ops::add(ptr, U256::from_str_radix("20", 16).unwrap());
                        let __yul_arg_1 = U256::from_str_radix("20", 16).unwrap();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 =
                            yul_ops::add(ptr, U256::from_str_radix("40", 16).unwrap());
                        let __yul_arg_1 = U256::from_str_radix("20", 16).unwrap();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 =
                            yul_ops::add(ptr, U256::from_str_radix("60", 16).unwrap());
                        let __yul_arg_1 = b.to_u256();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 =
                            yul_ops::add(ptr, U256::from_str_radix("80", 16).unwrap());
                        let __yul_arg_1 = e.to_u256();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 =
                            yul_ops::add(ptr, U256::from_str_radix("a0", 16).unwrap());
                        let __yul_arg_1 = m.to_u256();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    success = Value::uint(256u16, {
                        let __yul_arg_0 = yul_ops::gas(ctx);
                        let __yul_arg_1 = U256::from_str_radix("05", 16).unwrap();
                        let __yul_arg_2 = ptr;
                        let __yul_arg_3 = U256::from_str_radix("c0", 16).unwrap();
                        let __yul_arg_4 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_5 = U256::from_str_radix("20", 16).unwrap();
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
                    result = Value::uint(256u16, {
                        let __yul_arg_0 = U256::from_str_radix("00", 16).unwrap();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    });
                }
                ctx.mem = __mem;
            }
        }
        Ok(Value::Tuple(vec![success, result]))
    }
    pub fn mod_exp_47524(
        ctx: &mut ExecCtx,
        mut b: Value,
        mut e: Value,
        mut m: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let __tup_8 = {
                let __arg_0 = b.clone();
                let __arg_1 = e.clone();
                let __arg_2 = m.clone();
                try_mod_exp_47570(ctx, __arg_0, __arg_1, __arg_2)?
            };
            let mut success = __tup_8.tuple_get(0usize);
            let mut result = __tup_8.tuple_get(1usize);
            if (Value::Bool(!(success.clone()).is_true())).is_true() {
                {
                    let __arg_0 = Panic::DIVISION_BY_ZERO();
                    Panic::panic_44872(ctx, __arg_0)?
                };
            }
            return Ok(result.clone());
        }
        Ok(Value::Default)
    }
    pub fn try_mod_exp_47570(
        ctx: &mut ExecCtx,
        mut b: Value,
        mut e: Value,
        mut m: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        let mut result = Value::Bytes(Vec::new());
        {
            if ({
                let __arg_0 = m.clone();
                _zero_bytes_47617(ctx, __arg_0)?
            })
            .is_true()
            {
                return Ok(Value::Tuple(vec![
                    Value::Bool(false),
                    Value::Bytes(vec![
                        0u8;
                        (Value::int(256u16, {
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
                        }))
                        .to_u256()
                        .as_limbs()[0] as usize
                    ]),
                ]));
            }
            let mut mLen: Value = match &m.clone() {
                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                Value::String(s) => Value::uint(256, U256::from(s.len())),
                Value::Uint { val, .. } if !val.is_zero() => {
                    Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                }
                _ => Value::uint(256, U256::ZERO),
            };
            result = Value::Bytes(abi::abi_encode_packed(&[
                match &b.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                },
                match &e.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                },
                mLen.clone(),
                b.clone(),
                e.clone(),
                m.clone(),
            ]));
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
                    let mut dataPtr: U256 =
                        yul_ops::add(result.to_u256(), U256::from_str_radix("20", 16).unwrap());
                    success = Value::uint(256u16, {
                        let __yul_arg_0 = yul_ops::gas(ctx);
                        let __yul_arg_1 = U256::from_str_radix("05", 16).unwrap();
                        let __yul_arg_2 = dataPtr;
                        let __yul_arg_3 = {
                            let __yul_arg_0 = result.to_u256();
                            yul_ops::mload(&mut __mem, __yul_arg_0)
                        };
                        let __yul_arg_4 = dataPtr;
                        let __yul_arg_5 = mLen.to_u256();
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
                    {
                        let __yul_arg_0 = result.to_u256();
                        let __yul_arg_1 = mLen.to_u256();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        let __yul_arg_1 = yul_ops::add(dataPtr, mLen.to_u256());
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                }
                ctx.mem = __mem;
            }
        }
        Ok(Value::Tuple(vec![success, {
            let __ptr = result.to_u256();
            let __len = yul_ops::mload(&mut ctx.mem, __ptr).to::<u64>() as usize;
            let __data = ctx
                .mem
                .read_bytes((__ptr + U256::from(32u64)).to::<u64>() as usize, __len);
            Value::Bytes(__data)
        }]))
    }
    pub fn _zero_bytes_47617(ctx: &mut ExecCtx, mut buffer: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut chunk: Value = Value::uint(256u16, U256::ZERO);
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
                                    chunk = Value::uint(256u16, {
                                        let __yul_arg_0 = yul_ops::add(
                                            yul_ops::add(
                                                buffer.to_u256(),
                                                U256::from_str_radix("20", 16).unwrap(),
                                            ),
                                            i.to_u256(),
                                        );
                                        yul_ops::mload(&mut __mem, __yul_arg_0)
                                    });
                                }
                                ctx.mem = __mem;
                            }
                            if (comparison::ne(
                                &bitwise::shr(
                                    &chunk.clone(),
                                    &{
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
                                        let __r = {
                                            let __arg_0 = {
                                                let __l = i.clone();
                                                let __r = Value::int(
                                                    256u16,
                                                    I256::from_raw(
                                                        U256::from_str_radix("20", 16).unwrap(),
                                                    ),
                                                );
                                                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                                            };
                                            let __arg_1 = match &buffer.clone() {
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
                                                    Value::uint(
                                                        256,
                                                        yul_ops::mload(&mut ctx.mem, *val),
                                                    )
                                                }
                                                _ => Value::uint(256, U256::ZERO),
                                            };
                                            saturating_sub_46888(ctx, __arg_0, __arg_1)?
                                        };
                                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                                    },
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
                                return Ok(Value::Bool(false));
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
            return Ok(Value::Bool(true));
        }
        Ok(Value::Default)
    }
    pub fn sqrt_47836(ctx: &mut ExecCtx, mut a: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                if (comparison::le(
                    &a.clone(),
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
                    false,
                ))
                .is_true()
                {
                    return Ok(a.clone());
                }
                let mut aa: Value = a.clone();
                let mut xn: Value = Value::int(256u16, {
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
                if (comparison::ge(
                    &aa.clone(),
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
                        &Value::int(256u16, {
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
                        256u16,
                    ),
                    false,
                ))
                .is_true()
                {
                    aa = bitwise::shr(
                        &aa.clone(),
                        &Value::int(256u16, {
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
                        256u16,
                    );
                    xn = bitwise::shl(
                        &xn.clone(),
                        &Value::int(256u16, {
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
                        256u16,
                    );
                }
                if (comparison::ge(
                    &aa.clone(),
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
                        &Value::int(256u16, {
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
                        256u16,
                    ),
                    false,
                ))
                .is_true()
                {
                    aa = bitwise::shr(
                        &aa.clone(),
                        &Value::int(256u16, {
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
                        256u16,
                    );
                    xn = bitwise::shl(
                        &xn.clone(),
                        &Value::int(256u16, {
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
                        256u16,
                    );
                }
                if (comparison::ge(
                    &aa.clone(),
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
                        &Value::int(256u16, {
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
                        256u16,
                    ),
                    false,
                ))
                .is_true()
                {
                    aa = bitwise::shr(
                        &aa.clone(),
                        &Value::int(256u16, {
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
                        256u16,
                    );
                    xn = bitwise::shl(
                        &xn.clone(),
                        &Value::int(256u16, {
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
                        256u16,
                    );
                }
                if (comparison::ge(
                    &aa.clone(),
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
                        &Value::int(256u16, {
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
                        256u16,
                    ),
                    false,
                ))
                .is_true()
                {
                    aa = bitwise::shr(
                        &aa.clone(),
                        &Value::int(256u16, {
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
                        256u16,
                    );
                    xn = bitwise::shl(
                        &xn.clone(),
                        &Value::int(256u16, {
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
                        256u16,
                    );
                }
                if (comparison::ge(
                    &aa.clone(),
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
                        &Value::int(256u16, {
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
                        256u16,
                    ),
                    false,
                ))
                .is_true()
                {
                    aa = bitwise::shr(
                        &aa.clone(),
                        &Value::int(256u16, {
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
                        256u16,
                    );
                    xn = bitwise::shl(
                        &xn.clone(),
                        &Value::int(256u16, {
                            let __s: &str = "4";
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
                    );
                }
                if (comparison::ge(
                    &aa.clone(),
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
                        &Value::int(256u16, {
                            let __s: &str = "4";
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
                    ),
                    false,
                ))
                .is_true()
                {
                    aa = bitwise::shr(
                        &aa.clone(),
                        &Value::int(256u16, {
                            let __s: &str = "4";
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
                    );
                    xn = bitwise::shl(
                        &xn.clone(),
                        &Value::int(256u16, {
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
                        }),
                        256u16,
                    );
                }
                if (comparison::ge(
                    &aa.clone(),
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
                        &Value::int(256u16, {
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
                        }),
                        256u16,
                    ),
                    false,
                ))
                .is_true()
                {
                    xn = bitwise::shl(
                        &xn.clone(),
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
                        256u16,
                    );
                }
                xn = bitwise::shr(
                    &{
                        let __l = Value::int(256u16, {
                            let __s: &str = "3";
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
                        let __r = xn.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    },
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
                xn = bitwise::shr(
                    &{
                        let __l = xn.clone();
                        let __r = {
                            let __l = a.clone();
                            let __r = xn.clone();
                            arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                        };
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    },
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
                xn = bitwise::shr(
                    &{
                        let __l = xn.clone();
                        let __r = {
                            let __l = a.clone();
                            let __r = xn.clone();
                            arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                        };
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    },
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
                xn = bitwise::shr(
                    &{
                        let __l = xn.clone();
                        let __r = {
                            let __l = a.clone();
                            let __r = xn.clone();
                            arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                        };
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    },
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
                xn = bitwise::shr(
                    &{
                        let __l = xn.clone();
                        let __r = {
                            let __l = a.clone();
                            let __r = xn.clone();
                            arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                        };
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    },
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
                xn = bitwise::shr(
                    &{
                        let __l = xn.clone();
                        let __r = {
                            let __l = a.clone();
                            let __r = xn.clone();
                            arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                        };
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    },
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
                xn = bitwise::shr(
                    &{
                        let __l = xn.clone();
                        let __r = {
                            let __l = a.clone();
                            let __r = xn.clone();
                            arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                        };
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    },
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
                return Ok({
                    let __l = xn.clone();
                    let __r = {
                        let __arg_0 = comparison::gt(
                            &xn.clone(),
                            &{
                                let __l = a.clone();
                                let __r = xn.clone();
                                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                            },
                            false,
                        );
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    };
                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                });
            }
        }
        Ok(Value::Default)
    }
    pub fn sqrt_47870(ctx: &mut ExecCtx, mut a: Value, mut rounding: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                let mut result: Value = {
                    let __arg_0 = a.clone();
                    sqrt_47836(ctx, __arg_0)?
                };
                return Ok({
                    let __l = result.clone();
                    let __r = {
                        let __arg_0 = Value::Bool(
                            ({
                                let __arg_0 = rounding.clone();
                                unsigned_rounds_up_48291(ctx, __arg_0)?
                            })
                            .is_true()
                                && (comparison::lt(
                                    &{
                                        let __l = result.clone();
                                        let __r = result.clone();
                                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                                    },
                                    &a.clone(),
                                    false,
                                ))
                                .is_true(),
                        );
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    };
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                });
            }
        }
        Ok(Value::Default)
    }
    pub fn log2_47961(ctx: &mut ExecCtx, mut x: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::uint(256u16, U256::ZERO);
        {
            r = bitwise::shl(
                &{
                    let __arg_0 = comparison::gt(
                        &x.clone(),
                        &Value::int(
                            256u16,
                            I256::from_raw(
                                U256::from_str_radix("ffffffffffffffffffffffffffffffff", 16)
                                    .unwrap(),
                            ),
                        ),
                        false,
                    );
                    SafeCast::to_uint_50077(ctx, __arg_0)?
                },
                &Value::int(256u16, {
                    let __s: &str = "7";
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
            r = bitwise::or(
                &r.clone(),
                &bitwise::shl(
                    &{
                        let __arg_0 = comparison::gt(
                            &bitwise::shr(&x.clone(), &r.clone(), 256u16),
                            &Value::int(
                                256u16,
                                I256::from_raw(
                                    U256::from_str_radix("ffffffffffffffff", 16).unwrap(),
                                ),
                            ),
                            false,
                        );
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    },
                    &Value::int(256u16, {
                        let __s: &str = "6";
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
            );
            r = bitwise::or(
                &r.clone(),
                &bitwise::shl(
                    &{
                        let __arg_0 = comparison::gt(
                            &bitwise::shr(&x.clone(), &r.clone(), 256u16),
                            &Value::int(
                                256u16,
                                I256::from_raw(U256::from_str_radix("ffffffff", 16).unwrap()),
                            ),
                            false,
                        );
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    },
                    &Value::int(256u16, {
                        let __s: &str = "5";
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
            );
            r = bitwise::or(
                &r.clone(),
                &bitwise::shl(
                    &{
                        let __arg_0 = comparison::gt(
                            &bitwise::shr(&x.clone(), &r.clone(), 256u16),
                            &Value::int(
                                256u16,
                                I256::from_raw(U256::from_str_radix("ffff", 16).unwrap()),
                            ),
                            false,
                        );
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    },
                    &Value::int(256u16, {
                        let __s: &str = "4";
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
            );
            r = bitwise::or(
                &r.clone(),
                &bitwise::shl(
                    &{
                        let __arg_0 = comparison::gt(
                            &bitwise::shr(&x.clone(), &r.clone(), 256u16),
                            &Value::int(
                                256u16,
                                I256::from_raw(U256::from_str_radix("ff", 16).unwrap()),
                            ),
                            false,
                        );
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    },
                    &Value::int(256u16, {
                        let __s: &str = "3";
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
            );
            r = bitwise::or(
                &r.clone(),
                &bitwise::shl(
                    &{
                        let __arg_0 = comparison::gt(
                            &bitwise::shr(&x.clone(), &r.clone(), 256u16),
                            &Value::int(
                                256u16,
                                I256::from_raw(U256::from_str_radix("f", 16).unwrap()),
                            ),
                            false,
                        );
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    },
                    &Value::int(256u16, {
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
                    }),
                    256u16,
                ),
                256u16,
            );
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    r = Value :: uint (256u16 , yul_ops :: or (r . to_u256 () , yul_ops :: byte (yul_ops :: shr (r . to_u256 () , x . to_u256 ()) , U256 :: from_str_radix ("0000010102020202030303030303030300000000000000000000000000000000" , 16) . unwrap ()))) ;
                }
                ctx.mem = __mem;
            }
        }
        Ok(r)
    }
    pub fn log2_47995(
        ctx: &mut ExecCtx,
        mut value: Value,
        mut rounding: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                let mut result: Value = {
                    let __arg_0 = value.clone();
                    log2_47961(ctx, __arg_0)?
                };
                return Ok({
                    let __l = result.clone();
                    let __r = {
                        let __arg_0 = Value::Bool(
                            ({
                                let __arg_0 = rounding.clone();
                                unsigned_rounds_up_48291(ctx, __arg_0)?
                            })
                            .is_true()
                                && (comparison::lt(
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
                                        &result.clone(),
                                        256u16,
                                    ),
                                    &value.clone(),
                                    false,
                                ))
                                .is_true(),
                        );
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    };
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                });
            }
        }
        Ok(Value::Default)
    }
    pub fn log10_48124(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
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
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                if (comparison::ge(
                    &value.clone(),
                    &{
                        let __l = Value::int(256u16, {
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
                        let __r = Value::int(256u16, {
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
                        });
                        arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
                    },
                    false,
                ))
                .is_true()
                {
                    value = {
                        let __lhs = value.clone();
                        let __rhs = {
                            let __l = Value::int(256u16, {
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
                            let __r = Value::int(256u16, {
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
                            });
                            arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
                        };
                        arithmetic::div(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    result = {
                        let __lhs = result.clone();
                        let __rhs = Value::int(256u16, {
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
                        });
                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                }
                if (comparison::ge(
                    &value.clone(),
                    &{
                        let __l = Value::int(256u16, {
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
                        let __r = Value::int(256u16, {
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
                        });
                        arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
                    },
                    false,
                ))
                .is_true()
                {
                    value = {
                        let __lhs = value.clone();
                        let __rhs = {
                            let __l = Value::int(256u16, {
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
                            let __r = Value::int(256u16, {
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
                            });
                            arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
                        };
                        arithmetic::div(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    result = {
                        let __lhs = result.clone();
                        let __rhs = Value::int(256u16, {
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
                        });
                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                }
                if (comparison::ge(
                    &value.clone(),
                    &{
                        let __l = Value::int(256u16, {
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
                        let __r = Value::int(256u16, {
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
                        });
                        arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
                    },
                    false,
                ))
                .is_true()
                {
                    value = {
                        let __lhs = value.clone();
                        let __rhs = {
                            let __l = Value::int(256u16, {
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
                            let __r = Value::int(256u16, {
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
                            });
                            arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
                        };
                        arithmetic::div(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    result = {
                        let __lhs = result.clone();
                        let __rhs = Value::int(256u16, {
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
                        });
                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                }
                if (comparison::ge(
                    &value.clone(),
                    &{
                        let __l = Value::int(256u16, {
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
                        let __r = Value::int(256u16, {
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
                        });
                        arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
                    },
                    false,
                ))
                .is_true()
                {
                    value = {
                        let __lhs = value.clone();
                        let __rhs = {
                            let __l = Value::int(256u16, {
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
                            let __r = Value::int(256u16, {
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
                            });
                            arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
                        };
                        arithmetic::div(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    result = {
                        let __lhs = result.clone();
                        let __rhs = Value::int(256u16, {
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
                        });
                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                }
                if (comparison::ge(
                    &value.clone(),
                    &{
                        let __l = Value::int(256u16, {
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
                        let __r = Value::int(256u16, {
                            let __s: &str = "4";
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
                        arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
                    },
                    false,
                ))
                .is_true()
                {
                    value = {
                        let __lhs = value.clone();
                        let __rhs = {
                            let __l = Value::int(256u16, {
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
                            let __r = Value::int(256u16, {
                                let __s: &str = "4";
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
                            arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
                        };
                        arithmetic::div(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    result = {
                        let __lhs = result.clone();
                        let __rhs = Value::int(256u16, {
                            let __s: &str = "4";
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
                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                }
                if (comparison::ge(
                    &value.clone(),
                    &{
                        let __l = Value::int(256u16, {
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
                        arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
                    },
                    false,
                ))
                .is_true()
                {
                    value = {
                        let __lhs = value.clone();
                        let __rhs = {
                            let __l = Value::int(256u16, {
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
                            arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
                        };
                        arithmetic::div(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    result = {
                        let __lhs = result.clone();
                        let __rhs = Value::int(256u16, {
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
                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                }
                if (comparison::ge(
                    &value.clone(),
                    &{
                        let __l = Value::int(256u16, {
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
                        arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
                    },
                    false,
                ))
                .is_true()
                {
                    result = {
                        let __lhs = result.clone();
                        let __rhs = Value::int(256u16, {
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
                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                }
            }
            return Ok(result.clone());
        }
        Ok(Value::Default)
    }
    pub fn log10_48158(
        ctx: &mut ExecCtx,
        mut value: Value,
        mut rounding: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                let mut result: Value = {
                    let __arg_0 = value.clone();
                    log10_48124(ctx, __arg_0)?
                };
                return Ok({
                    let __l = result.clone();
                    let __r = {
                        let __arg_0 = Value::Bool(
                            ({
                                let __arg_0 = rounding.clone();
                                unsigned_rounds_up_48291(ctx, __arg_0)?
                            })
                            .is_true()
                                && (comparison::lt(
                                    &{
                                        let __l = Value::int(256u16, {
                                            let __s: &str = "10";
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
                                        let __r = result.clone();
                                        arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                                    },
                                    &value.clone(),
                                    false,
                                ))
                                .is_true(),
                        );
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    };
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                });
            }
        }
        Ok(Value::Default)
    }
    pub fn log256_48235(ctx: &mut ExecCtx, mut x: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::uint(256u16, U256::ZERO);
        {
            r = bitwise::shl(
                &{
                    let __arg_0 = comparison::gt(
                        &x.clone(),
                        &Value::int(
                            256u16,
                            I256::from_raw(
                                U256::from_str_radix("ffffffffffffffffffffffffffffffff", 16)
                                    .unwrap(),
                            ),
                        ),
                        false,
                    );
                    SafeCast::to_uint_50077(ctx, __arg_0)?
                },
                &Value::int(256u16, {
                    let __s: &str = "7";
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
            r = bitwise::or(
                &r.clone(),
                &bitwise::shl(
                    &{
                        let __arg_0 = comparison::gt(
                            &bitwise::shr(&x.clone(), &r.clone(), 256u16),
                            &Value::int(
                                256u16,
                                I256::from_raw(
                                    U256::from_str_radix("ffffffffffffffff", 16).unwrap(),
                                ),
                            ),
                            false,
                        );
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    },
                    &Value::int(256u16, {
                        let __s: &str = "6";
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
            );
            r = bitwise::or(
                &r.clone(),
                &bitwise::shl(
                    &{
                        let __arg_0 = comparison::gt(
                            &bitwise::shr(&x.clone(), &r.clone(), 256u16),
                            &Value::int(
                                256u16,
                                I256::from_raw(U256::from_str_radix("ffffffff", 16).unwrap()),
                            ),
                            false,
                        );
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    },
                    &Value::int(256u16, {
                        let __s: &str = "5";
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
            );
            r = bitwise::or(
                &r.clone(),
                &bitwise::shl(
                    &{
                        let __arg_0 = comparison::gt(
                            &bitwise::shr(&x.clone(), &r.clone(), 256u16),
                            &Value::int(
                                256u16,
                                I256::from_raw(U256::from_str_radix("ffff", 16).unwrap()),
                            ),
                            false,
                        );
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    },
                    &Value::int(256u16, {
                        let __s: &str = "4";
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
            );
            return Ok(bitwise::or(
                &bitwise::shr(
                    &r.clone(),
                    &Value::int(256u16, {
                        let __s: &str = "3";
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
                &{
                    let __arg_0 = comparison::gt(
                        &bitwise::shr(&x.clone(), &r.clone(), 256u16),
                        &Value::int(
                            256u16,
                            I256::from_raw(U256::from_str_radix("ff", 16).unwrap()),
                        ),
                        false,
                    );
                    SafeCast::to_uint_50077(ctx, __arg_0)?
                },
                256u16,
            ));
        }
        Ok(r)
    }
    pub fn log256_48272(
        ctx: &mut ExecCtx,
        mut value: Value,
        mut rounding: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                let mut result: Value = {
                    let __arg_0 = value.clone();
                    log256_48235(ctx, __arg_0)?
                };
                return Ok({
                    let __l = result.clone();
                    let __r = {
                        let __arg_0 = Value::Bool(
                            ({
                                let __arg_0 = rounding.clone();
                                unsigned_rounds_up_48291(ctx, __arg_0)?
                            })
                            .is_true()
                                && (comparison::lt(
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
                                        &bitwise::shl(
                                            &result.clone(),
                                            &Value::int(256u16, {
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
                                            }),
                                            256u16,
                                        ),
                                        256u16,
                                    ),
                                    &value.clone(),
                                    false,
                                ))
                                .is_true(),
                        );
                        SafeCast::to_uint_50077(ctx, __arg_0)?
                    };
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                });
            }
        }
        Ok(Value::Default)
    }
    pub fn unsigned_rounds_up_48291(ctx: &mut ExecCtx, mut rounding: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(comparison::eq(
                &{
                    let __l = cast::cast_uint(&(rounding.clone()), 8u16)?;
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
                    arithmetic::modulo(ctx, &__l, &__r, 8u16, false)?
                },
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
            ));
        }
        Ok(Value::Default)
    }
    pub fn clz_48312(ctx: &mut ExecCtx, mut x: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = comparison::eq(
                    &x.clone(),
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
                );
                let __arg_1 = Value::int(256u16, {
                    let __s: &str = "256";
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
                let __arg_2 = {
                    let __l = Value::int(256u16, {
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
                    });
                    let __r = {
                        let __arg_0 = x.clone();
                        log2_47961(ctx, __arg_0)?
                    };
                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                };
                ternary_46945(ctx, __arg_0, __arg_1, __arg_2)?
            });
        }
        Ok(Value::Default)
    }
}
pub use Math::Rounding;
