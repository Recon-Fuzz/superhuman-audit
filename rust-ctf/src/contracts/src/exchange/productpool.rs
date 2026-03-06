pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::IERC20;
pub use crate::contracts::src::interfaces::ipool::IPool;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ProductPool {
    pub token0: Value,
    pub token1: Value,
    pub pool_name: Value,
}
impl ProductPool {
    pub fn new() -> Self {
        Self {
            token0: Value::Default,
            token1: Value::Default,
            pool_name: Value::String(String::new()),
        }
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut _token0: Value,
        mut _token1: Value,
        mut _poolName: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if !(comparison::lt(
                &cast::uint_to_address(&(_token0.clone()))?,
                &cast::uint_to_address(&(_token1.clone()))?,
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Tokens not sorted".to_string()).to_string_val(),
                ));
            };
            self.token0 = _token0.clone();
            self.token1 = _token1.clone();
            self.pool_name = _poolName.clone();
        }
        Ok(())
    }
    pub fn calculate_liquidity_addition_55725(
        &mut self,
        ctx: &mut ExecCtx,
        mut currentBalances: Value,
        mut amountsSupplied: Value,
        mut lpTotalSupply: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut lpMint = Value::uint(256u16, U256::ZERO);
        {
            if !(Value::Bool(
                (comparison::eq(
                    &match &currentBalances.clone() {
                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                        Value::Uint { val, .. } if !val.is_zero() => {
                            Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                        }
                        _ => Value::uint(256, U256::ZERO),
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
                ))
                .is_true()
                    && (comparison::eq(
                        &match &amountsSupplied.clone() {
                            Value::Array(a) => Value::uint(256, U256::from(a.len())),
                            Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                            Value::String(s) => Value::uint(256, U256::from(s.len())),
                            Value::Uint { val, .. } if !val.is_zero() => {
                                Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                            }
                            _ => Value::uint(256, U256::ZERO),
                        },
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
                    ))
                    .is_true(),
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Invalid input length".to_string()).to_string_val(),
                ));
            };
            let mut balance0: Value = array::value_array_get(
                &currentBalances.clone(),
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
                &mut ctx.mem,
            )?;
            let mut balance1: Value = array::value_array_get(
                &currentBalances.clone(),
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
                &mut ctx.mem,
            )?;
            let mut amount0: Value = array::value_array_get(
                &amountsSupplied.clone(),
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
                &mut ctx.mem,
            )?;
            let mut amount1: Value = array::value_array_get(
                &amountsSupplied.clone(),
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
                &mut ctx.mem,
            )?;
            if (Value::Bool(
                (comparison::eq(
                    &balance0.clone(),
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
                    && (comparison::eq(
                        &balance1.clone(),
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
                    .is_true(),
            ))
            .is_true()
            {
                lpMint = {
                    let __arg_0 = {
                        let __l = amount0.clone();
                        let __r = amount1.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    self._sqrt_55966(ctx, __arg_0)?
                };
            } else {
                if !(Value::Bool(
                    (comparison::gt(
                        &balance0.clone(),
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
                    ))
                    .is_true()
                        && (comparison::gt(
                            &balance1.clone(),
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
                        ))
                        .is_true(),
                ))
                .is_true()
                {
                    return Err(Revert::error(
                        Value::String("Non-zero balances required".to_string()).to_string_val(),
                    ));
                };
                let mut liquidity0: Value = {
                    let __l = {
                        let __l = amount0.clone();
                        let __r = lpTotalSupply.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = balance0.clone();
                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                };
                let mut liquidity1: Value = {
                    let __l = {
                        let __l = amount1.clone();
                        let __r = lpTotalSupply.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = balance1.clone();
                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                };
                lpMint = if (comparison::lt(&liquidity0.clone(), &liquidity1.clone(), false))
                    .is_true()
                {
                    liquidity0.clone()
                } else {
                    liquidity1.clone()
                };
            }
        }
        Ok(lpMint)
    }
    pub fn calculate_liquidity_removal_55798(
        &mut self,
        ctx: &mut ExecCtx,
        mut currentBalances: Value,
        mut lpAmount: Value,
        mut lpTotalSupply: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut amountsOut = Value::Array(Vec::new());
        {
            if !(comparison::eq(
                &match &currentBalances.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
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
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Invalid input length".to_string()).to_string_val(),
                ));
            };
            amountsOut = Value::Array(vec![
                Value::Default;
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
                .as_limbs()[0] as usize
            ]);
            let mut balance0: Value = array::value_array_get(
                &currentBalances.clone(),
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
                &mut ctx.mem,
            )?;
            let mut balance1: Value = array::value_array_get(
                &currentBalances.clone(),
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
                &mut ctx.mem,
            )?;
            if !(comparison::gt(
                &lpTotalSupply.clone(),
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
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("No liquidity".to_string()).to_string_val(),
                ));
            };
            {
                let __val = {
                    let __l = {
                        let __l = lpAmount.clone();
                        let __r = balance0.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = lpTotalSupply.clone();
                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                };
                array::value_array_set(
                    &mut amountsOut,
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
                let __val = {
                    let __l = {
                        let __l = lpAmount.clone();
                        let __r = balance1.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = lpTotalSupply.clone();
                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                };
                array::value_array_set(
                    &mut amountsOut,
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
        }
        Ok(amountsOut)
    }
    pub fn compute_swap_amount_55918(
        &mut self,
        ctx: &mut ExecCtx,
        mut currentBalances: Value,
        mut inputAmount: Value,
        mut tokenIn: Value,
        mut tokenOut: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut outputAmount = Value::uint(256u16, U256::ZERO);
        {
            if !(comparison::eq(
                &match &currentBalances.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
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
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Invalid input length".to_string()).to_string_val(),
                ));
            };
            let mut balance0: Value = array::value_array_get(
                &currentBalances.clone(),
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
                &mut ctx.mem,
            )?;
            let mut balance1: Value = array::value_array_get(
                &currentBalances.clone(),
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
                &mut ctx.mem,
            )?;
            if (Value::Bool(
                (comparison::eq(&tokenIn.clone(), &self.token0.clone())).is_true()
                    && (comparison::eq(&tokenOut.clone(), &self.token1.clone())).is_true(),
            ))
            .is_true()
            {
                let mut newBalance0: Value = {
                    let __l = balance0.clone();
                    let __r = inputAmount.clone();
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let mut invariant: Value = {
                    let __l = balance0.clone();
                    let __r = balance1.clone();
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                };
                let mut newBalance1: Value = {
                    let __l = invariant.clone();
                    let __r = newBalance0.clone();
                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                };
                outputAmount = if (comparison::gt(&balance1.clone(), &newBalance1.clone(), false))
                    .is_true()
                {
                    {
                        let __l = balance1.clone();
                        let __r = newBalance1.clone();
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    }
                } else {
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
                    })
                };
            } else {
                if (Value::Bool(
                    (comparison::eq(&tokenIn.clone(), &self.token1.clone())).is_true()
                        && (comparison::eq(&tokenOut.clone(), &self.token0.clone())).is_true(),
                ))
                .is_true()
                {
                    let mut newBalance1: Value = {
                        let __l = balance1.clone();
                        let __r = inputAmount.clone();
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    };
                    let mut invariant: Value = {
                        let __l = balance0.clone();
                        let __r = balance1.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let mut newBalance0: Value = {
                        let __l = invariant.clone();
                        let __r = newBalance1.clone();
                        arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                    };
                    outputAmount =
                        if (comparison::gt(&balance0.clone(), &newBalance0.clone(), false))
                            .is_true()
                        {
                            {
                                let __l = balance0.clone();
                                let __r = newBalance0.clone();
                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                            }
                        } else {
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
                            })
                        };
                } else {
                    return Err(Revert::error(
                        Value::String("Invalid token pair".to_string()).to_string_val(),
                    ));
                }
            }
        }
        Ok(outputAmount)
    }
    pub fn _sqrt_55966(&mut self, ctx: &mut ExecCtx, mut x: Value) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut y = Value::uint(256u16, U256::ZERO);
        {
            if (comparison::eq(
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
            let mut z: Value = {
                let __l = {
                    let __l = x.clone();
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
                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
            };
            y = x.clone();
            while {
                let __c = comparison::lt(&z.clone(), &y.clone(), false);
                __c.is_true()
            }  {
                y = z.clone();
                z = {
                    let __l = {
                        let __l = {
                            let __l = x.clone();
                            let __r = z.clone();
                            arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                        };
                        let __r = z.clone();
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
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
                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                };
            }
        }
        Ok(y)
    }
    pub fn __IPool_calculate_liquidity_addition_65383(
        &mut self,
        ctx: &mut ExecCtx,
        mut currentBalances: Value,
        mut amountsSupplied: Value,
        mut lpTotalSupply: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut lpMint = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "calculateLiquidityAddition"
        )));
        Ok(lpMint)
    }
    pub fn __IPool_calculate_liquidity_removal_65396(
        &mut self,
        ctx: &mut ExecCtx,
        mut currentBalances: Value,
        mut lpAmount: Value,
        mut lpTotalSupply: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut amountsOut = Value::Array(Vec::new());
        return Err(Revert::error(format!(
            "not implemented: {}",
            "calculateLiquidityRemoval"
        )));
        Ok(amountsOut)
    }
    pub fn __IPool_compute_swap_amount_65412(
        &mut self,
        ctx: &mut ExecCtx,
        mut currentBalances: Value,
        mut inputAmount: Value,
        mut tokenIn: Value,
        mut tokenOut: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut outputAmount = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "computeSwapAmount"
        )));
        Ok(outputAmount)
    }
    pub fn pool_name_65417(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_pool_name());
        Ok(Value::Default)
    }
    pub fn __get_token0(&self) -> Value {
        self.token0.clone()
    }
    pub fn __get_token1(&self) -> Value {
        self.token1.clone()
    }
    pub fn __get_pool_name(&self) -> Value {
        self.pool_name.clone()
    }
    pub fn dispatch(&mut self, ctx: &mut ExecCtx, __calldata: &[u8]) -> EngineResult<Vec<u8>> {
        if __calldata.is_empty() {
            return Err(Revert::error("no receive or fallback"));
        }
        if __calldata.len() < 4 {
            return Err(Revert::error("calldata too short"));
        }
        let __selector = [__calldata[0], __calldata[1], __calldata[2], __calldata[3]];
        let __params = &__calldata[4..];
        match __selector {
            [68u8, 45u8, 134u8, 54u8] => {
                let __types = vec![
                    abi::AbiType::Array(Box::new(abi::AbiType::Uint(256u16))),
                    abi::AbiType::Array(Box::new(abi::AbiType::Uint(256u16))),
                    abi::AbiType::Uint(256u16),
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __result = self.calculate_liquidity_addition_55725(ctx, __p0, __p1, __p2)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [14u8, 41u8, 213u8, 57u8] => {
                let __types = vec![
                    abi::AbiType::Array(Box::new(abi::AbiType::Uint(256u16))),
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Uint(256u16),
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __result = self.calculate_liquidity_removal_55798(ctx, __p0, __p1, __p2)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [254u8, 113u8, 244u8, 37u8] => {
                let __types = vec![
                    abi::AbiType::Array(Box::new(abi::AbiType::Uint(256u16))),
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __p3 = __decoded[3usize].clone();
                let __result = self.compute_swap_amount_55918(ctx, __p0, __p1, __p2, __p3)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [243u8, 70u8, 109u8, 250u8] => {
                let __result = self.__get_pool_name();
                Ok(abi::abi_encode_return(&__result))
            }
            [13u8, 254u8, 22u8, 129u8] => {
                let __result = self.__get_token0();
                Ok(abi::abi_encode_return(&__result))
            }
            [210u8, 18u8, 32u8, 167u8] => {
                let __result = self.__get_token1();
                Ok(abi::abi_encode_return(&__result))
            }
            _ => Err(Revert::error("unknown selector")),
        }
    }
}
impl calls::CallHandler for ProductPool {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn handle_call(
        &mut self,
        ctx: &mut ExecCtx,
        kind: calls::CallKind,
        _value: U256,
        calldata: &[u8],
    ) -> EngineResult<calls::CallResult> {
        match self.dispatch(ctx, calldata) {
            Ok(return_data) => Ok(calls::CallResult {
                success: true,
                return_data,
            }),
            Err(e) => Err(e),
        }
    }
    fn clone_handler(&self) -> Option<Box<dyn calls::CallHandler>> {
        Some(Box::new(self.clone()))
    }
    fn serialize_storage(&self) -> Option<serde_json::Value> {
        serde_json::to_value(self).ok()
    }
    fn apply_storage_from(&mut self, storage: &serde_json::Value) -> bool {
        if let serde_json::Value::Object(source) = storage {
            if let Ok(serde_json::Value::Object(mut my_obj)) = serde_json::to_value(&*self) {
                for (k, v) in source {
                    if my_obj.contains_key(k) {
                        my_obj.insert(k.clone(), v.clone());
                    }
                }
                if let Ok(new_self) = serde_json::from_value(serde_json::Value::Object(my_obj)) {
                    *self = new_self;
                    return true;
                }
            }
        }
        false
    }
}
impl recon_transpile::dsl::Constructable for ProductPool {
    fn construct(&mut self, ctx: &mut ExecCtx, args: Vec<Value>) -> EngineResult<()> {
        self.__constructor(ctx, args[0].clone(), args[1].clone(), args[2].clone())
    }
}
impl Default for ProductPool {
    fn default() -> Self {
        Self::new()
    }
}
pub struct ProductPoolApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for ProductPoolApi {
    type Handler = ProductPool;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
        self.addr
    }
}
impl ProductPoolApi {
    pub fn calculate_liquidity_addition(
        &self,
        p0: Value,
        p1: Value,
        p2: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "calculateLiquidityAddition(uint256[],uint256[],uint256)",
        )
        .args(vec![
            p0,
            p1,
            sol_sym_engine::value::IntoValue::into_value(p2),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn calculate_liquidity_removal(
        &self,
        p0: Value,
        p1: U256,
        p2: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<Vec<U256>> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "calculateLiquidityRemoval(uint256[],uint256,uint256)",
        )
        .args(vec![
            p0,
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn compute_swap_amount(
        &self,
        p0: Value,
        p1: U256,
        p2: alloy_primitives::Address,
        p3: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "computeSwapAmount(uint256[],uint256,address,address)",
        )
        .args(vec![
            p0,
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
            sol_sym_engine::value::IntoValue::into_value(p3),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn pool_name(&self) -> recon_transpile::dsl::TypedCallBuilder<String> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "poolName()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn token0(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "token0()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn token1(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "token1()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
}
