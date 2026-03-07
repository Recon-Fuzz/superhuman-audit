pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::IERC20;
pub use crate::contracts::src::interfaces::ipool::IPool;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ProductPool {
    pub token0: Value,
    pub token1: Value,
    pub pool_name: Value,
}
#[rt_contract(skip_api)]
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
        fn_guard!(ctx, payable, checked);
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
        Ok(())
    }
    #[sig("calculateLiquidityAddition(uint256[],uint256[],uint256)")]
    pub fn calculate_liquidity_addition_55725(
        &mut self,
        ctx: &mut ExecCtx,
        mut currentBalances: Value,
        mut amountsSupplied: Value,
        mut lpTotalSupply: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut lpMint = Value::uint(256u16, U256::ZERO);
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
                &Value::parse_int(256u16, "2"),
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
                    &Value::parse_int(256u16, "2"),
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
            &Value::parse_int(256u16, "0"),
            &mut ctx.mem,
        )?;
        let mut balance1: Value = array::value_array_get(
            &currentBalances.clone(),
            &Value::parse_int(256u16, "1"),
            &mut ctx.mem,
        )?;
        let mut amount0: Value = array::value_array_get(
            &amountsSupplied.clone(),
            &Value::parse_int(256u16, "0"),
            &mut ctx.mem,
        )?;
        let mut amount1: Value = array::value_array_get(
            &amountsSupplied.clone(),
            &Value::parse_int(256u16, "1"),
            &mut ctx.mem,
        )?;
        if (Value::Bool(
            (comparison::eq(&balance0.clone(), &Value::parse_int(256u16, "0"))).is_true()
                && (comparison::eq(&balance1.clone(), &Value::parse_int(256u16, "0"))).is_true(),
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
                (comparison::gt(&balance0.clone(), &Value::parse_int(256u16, "0"), false))
                    .is_true()
                    && (comparison::gt(&balance1.clone(), &Value::parse_int(256u16, "0"), false))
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
            lpMint = if (comparison::lt(&liquidity0.clone(), &liquidity1.clone(), false)).is_true()
            {
                liquidity0.clone()
            } else {
                liquidity1.clone()
            };
        }
        Ok(lpMint)
    }
    #[sig("calculateLiquidityRemoval(uint256[],uint256,uint256)")]
    pub fn calculate_liquidity_removal_55798(
        &mut self,
        ctx: &mut ExecCtx,
        mut currentBalances: Value,
        mut lpAmount: Value,
        mut lpTotalSupply: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut amountsOut = Value::Array(Vec::new());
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
            &Value::parse_int(256u16, "2"),
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("Invalid input length".to_string()).to_string_val(),
            ));
        };
        amountsOut = Value::Array(vec![
            Value::Default;
            (Value::parse_int(256u16, "2")).to_u256().as_limbs()[0]
                as usize
        ]);
        let mut balance0: Value = array::value_array_get(
            &currentBalances.clone(),
            &Value::parse_int(256u16, "0"),
            &mut ctx.mem,
        )?;
        let mut balance1: Value = array::value_array_get(
            &currentBalances.clone(),
            &Value::parse_int(256u16, "1"),
            &mut ctx.mem,
        )?;
        if !(comparison::gt(
            &lpTotalSupply.clone(),
            &Value::parse_int(256u16, "0"),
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
                &Value::parse_int(256u16, "0"),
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
                &Value::parse_int(256u16, "1"),
                __val.clone(),
                &mut ctx.mem,
            )?;
        };
        Ok(amountsOut)
    }
    #[sig("computeSwapAmount(uint256[],uint256,address,address)")]
    pub fn compute_swap_amount_55918(
        &mut self,
        ctx: &mut ExecCtx,
        mut currentBalances: Value,
        mut inputAmount: Value,
        mut tokenIn: Value,
        mut tokenOut: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut outputAmount = Value::uint(256u16, U256::ZERO);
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
            &Value::parse_int(256u16, "2"),
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("Invalid input length".to_string()).to_string_val(),
            ));
        };
        let mut balance0: Value = array::value_array_get(
            &currentBalances.clone(),
            &Value::parse_int(256u16, "0"),
            &mut ctx.mem,
        )?;
        let mut balance1: Value = array::value_array_get(
            &currentBalances.clone(),
            &Value::parse_int(256u16, "1"),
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
            outputAmount =
                if (comparison::gt(&balance1.clone(), &newBalance1.clone(), false)).is_true() {
                    {
                        let __l = balance1.clone();
                        let __r = newBalance1.clone();
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    }
                } else {
                    Value::parse_int(256u16, "0")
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
                    if (comparison::gt(&balance0.clone(), &newBalance0.clone(), false)).is_true() {
                        {
                            let __l = balance0.clone();
                            let __r = newBalance0.clone();
                            arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                        }
                    } else {
                        Value::parse_int(256u16, "0")
                    };
            } else {
                return Err(Revert::error(
                    Value::String("Invalid token pair".to_string()).to_string_val(),
                ));
            }
        }
        Ok(outputAmount)
    }
    pub fn _sqrt_55966(&mut self, ctx: &mut ExecCtx, mut x: Value) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut y = Value::uint(256u16, U256::ZERO);
        if (comparison::eq(&x.clone(), &Value::parse_int(256u16, "0"))).is_true() {
            return Ok(Value::parse_int(256u16, "0"));
        }
        let mut z: Value = {
            let __l = {
                let __l = x.clone();
                let __r = Value::parse_int(256u16, "1");
                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
            };
            let __r = Value::parse_int(256u16, "2");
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
                let __r = Value::parse_int(256u16, "2");
                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
            };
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
    #[sig("poolName()")]
    pub fn pool_name_65417(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_pool_name());
        Ok(Value::Default)
    }
    #[getter]
    #[sig("token0()")]
    pub fn __get_token0(&self) -> Value {
        self.token0.clone()
    }
    #[getter]
    #[sig("token1()")]
    pub fn __get_token1(&self) -> Value {
        self.token1.clone()
    }
    #[getter]
    #[sig("poolName()")]
    pub fn __get_pool_name(&self) -> Value {
        self.pool_name.clone()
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
        .args(vec![p0, p1, p2.into_value()]);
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
        .args(vec![p0, p1.into_value(), p2.into_value()]);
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
        .args(vec![p0, p1.into_value(), p2.into_value(), p3.into_value()]);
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
