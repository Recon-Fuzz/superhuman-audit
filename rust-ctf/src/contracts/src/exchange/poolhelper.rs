pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::src::interfaces::iexchangevault::*;
pub use crate::contracts::src::interfaces::ipool::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct PoolHelper {
    pub exchange_vault: Value,
}
#[rt_contract(skip_api)]
impl PoolHelper {
    pub fn new() -> Self {
        Self {
            exchange_vault: Value::Default,
        }
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut _exchangeVault: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        self.exchange_vault = _exchangeVault.clone();
        Ok(())
    }
    #[sig("supplyLiquidity(address,uint256[],address)")]
    pub fn supply_liquidity_55337(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut amounts: Value,
        mut to: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        let mut tokens: Value = {
            let __target = (self.exchange_vault.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("getPoolTokens(address)"),
                &[pool.clone()],
            );
            let __result =
                calls::external_call(ctx, calls::CallKind::Call, __target, U256::ZERO, __calldata)?;
            if !__result.success {
                return Err(Revert::raw(__result.return_data));
            }
            {
                let __types =
                    vec![abi::parse_abi_type("address[]").unwrap_or(abi::AbiType::Uint(256))];
                let __vals = abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                __vals.into_iter().next().unwrap_or(Value::Default)
            }
        };
        {
            let mut i: Value = Value::parse_int(256u16, "0");
            '__for_loop_0: loop {
                if !({
                    let __c = comparison::lt(
                        &i.clone(),
                        &match &tokens.clone() {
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
                        let mut feeAmount: Value = {
                            let __l = {
                                let __l = array::value_array_get(
                                    &amounts.clone(),
                                    &i.clone(),
                                    &mut ctx.mem,
                                )?;
                                let __r = {
                                    let __target = (self.exchange_vault.clone()).to_address();
                                    let __calldata = abi::abi_encode_with_selector(
                                        abi::function_selector("fee()"),
                                        &[],
                                    );
                                    let __result = calls::external_call(
                                        ctx,
                                        calls::CallKind::Call,
                                        __target,
                                        U256::ZERO,
                                        __calldata,
                                    )?;
                                    if !__result.success {
                                        return Err(Revert::raw(__result.return_data));
                                    }
                                    {
                                        let __types = vec![abi::parse_abi_type("uint256")
                                            .unwrap_or(abi::AbiType::Uint(256))];
                                        let __vals =
                                            abi::abi_decode(&__result.return_data, &__types)
                                                .unwrap_or_default();
                                        __vals.into_iter().next().unwrap_or(Value::Default)
                                    }
                                };
                                arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                            };
                            let __r = {
                                let __target = (self.exchange_vault.clone()).to_address();
                                let __calldata = abi::abi_encode_with_selector(
                                    abi::function_selector("PERCENT_DIVISOR()"),
                                    &[],
                                );
                                let __result = calls::external_call(
                                    ctx,
                                    calls::CallKind::Call,
                                    __target,
                                    U256::ZERO,
                                    __calldata,
                                )?;
                                if !__result.success {
                                    return Err(Revert::raw(__result.return_data));
                                }
                                {
                                    let __types = vec![abi::parse_abi_type("uint256")
                                        .unwrap_or(abi::AbiType::Uint(256))];
                                    let __vals = abi::abi_decode(&__result.return_data, &__types)
                                        .unwrap_or_default();
                                    __vals.into_iter().next().unwrap_or(Value::Default)
                                }
                            };
                            arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                        };
                        let mut totalAmount: Value = {
                            let __l =
                                array::value_array_get(&amounts.clone(), &i.clone(), &mut ctx.mem)?;
                            let __r = feeAmount.clone();
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        };
                        if !(comparison::ge(
                            &{
                                let __target = (array::value_array_get(
                                    &tokens.clone(),
                                    &i.clone(),
                                    &mut ctx.mem,
                                )?)
                                .to_address();
                                let __calldata = abi::abi_encode_with_selector(
                                    abi::function_selector("balanceOf(address)"),
                                    &[ctx.msg_sender()],
                                );
                                let __result = calls::external_call(
                                    ctx,
                                    calls::CallKind::Call,
                                    __target,
                                    U256::ZERO,
                                    __calldata,
                                )?;
                                if !__result.success {
                                    return Err(Revert::raw(__result.return_data));
                                }
                                {
                                    let __types = vec![abi::parse_abi_type("uint256")
                                        .unwrap_or(abi::AbiType::Uint(256))];
                                    let __vals = abi::abi_decode(&__result.return_data, &__types)
                                        .unwrap_or_default();
                                    __vals.into_iter().next().unwrap_or(Value::Default)
                                }
                            },
                            &totalAmount.clone(),
                            false,
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Insufficient token balance".to_string())
                                    .to_string_val(),
                            ));
                        };
                        if !({
                            let __target = (array::value_array_get(
                                &tokens.clone(),
                                &i.clone(),
                                &mut ctx.mem,
                            )?)
                            .to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("transferFrom(address,address,uint256)"),
                                &[
                                    ctx.msg_sender(),
                                    cast::uint_to_address(&(Value::Address(ctx.this)))?,
                                    totalAmount.clone(),
                                ],
                            );
                            let __result = calls::external_call(
                                ctx,
                                calls::CallKind::Call,
                                __target,
                                U256::ZERO,
                                __calldata,
                            )?;
                            if !__result.success {
                                return Err(Revert::raw(__result.return_data));
                            }
                            {
                                let __types =
                                    vec![abi::parse_abi_type("bool")
                                        .unwrap_or(abi::AbiType::Uint(256))];
                                let __vals = abi::abi_decode(&__result.return_data, &__types)
                                    .unwrap_or_default();
                                __vals.into_iter().next().unwrap_or(Value::Default)
                            }
                        })
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Transfer failed".to_string()).to_string_val(),
                            ));
                        };
                        if !({
                            let __target = (array::value_array_get(
                                &tokens.clone(),
                                &i.clone(),
                                &mut ctx.mem,
                            )?)
                            .to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("approve(address,uint256)"),
                                &[
                                    cast::uint_to_address(&(self.exchange_vault.clone()))?,
                                    totalAmount.clone(),
                                ],
                            );
                            let __result = calls::external_call(
                                ctx,
                                calls::CallKind::Call,
                                __target,
                                U256::ZERO,
                                __calldata,
                            )?;
                            if !__result.success {
                                return Err(Revert::raw(__result.return_data));
                            }
                            {
                                let __types =
                                    vec![abi::parse_abi_type("bool")
                                        .unwrap_or(abi::AbiType::Uint(256))];
                                let __vals = abi::abi_decode(&__result.return_data, &__types)
                                    .unwrap_or_default();
                                __vals.into_iter().next().unwrap_or(Value::Default)
                            }
                        })
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Approve failed".to_string()).to_string_val(),
                            ));
                        };
                    }
                }
                {
                    let __old_val = i.clone();
                    let __new_val = arithmetic::increment(ctx, &__old_val, 256u16, false)?;
                    i = __new_val;
                    __old_val
                };
            }
        }
        let mut addLiquidityData: Value = {
            let __sel = abi::function_selector(
                &Value::String("addLiquidityToPool(address,uint256[],address)".to_string())
                    .to_string_val(),
            );
            Value::Bytes(abi::abi_encode_with_selector(
                __sel,
                &[pool.clone(), amounts.clone(), to.clone()],
            ))
        };
        {
            let __target = (self.exchange_vault.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("unlock(bytes)"),
                &[addLiquidityData.clone()],
            );
            let __result =
                calls::external_call(ctx, calls::CallKind::Call, __target, U256::ZERO, __calldata)?;
            if !__result.success {
                return Err(Revert::raw(__result.return_data));
            }
            {
                let __types = vec![abi::parse_abi_type("bytes").unwrap_or(abi::AbiType::Uint(256))];
                let __vals = abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                __vals.into_iter().next().unwrap_or(Value::Default)
            }
        };
        Ok(())
    }
    #[sig("addLiquidityToPool(address,uint256[],address)")]
    pub fn add_liquidity_to_pool_55412(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut amounts: Value,
        mut to: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        let mut tokens: Value = {
            let __target = (self.exchange_vault.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("getPoolTokens(address)"),
                &[pool.clone()],
            );
            let __result =
                calls::external_call(ctx, calls::CallKind::Call, __target, U256::ZERO, __calldata)?;
            if !__result.success {
                return Err(Revert::raw(__result.return_data));
            }
            {
                let __types =
                    vec![abi::parse_abi_type("address[]").unwrap_or(abi::AbiType::Uint(256))];
                let __vals = abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                __vals.into_iter().next().unwrap_or(Value::Default)
            }
        };
        {
            let mut i: Value = Value::parse_int(256u16, "0");
            '__for_loop_0: loop {
                if !({
                    let __c = comparison::lt(
                        &i.clone(),
                        &match &tokens.clone() {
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
                        let mut feeAmount: Value = {
                            let __l = {
                                let __l = array::value_array_get(
                                    &amounts.clone(),
                                    &i.clone(),
                                    &mut ctx.mem,
                                )?;
                                let __r = {
                                    let __target = (self.exchange_vault.clone()).to_address();
                                    let __calldata = abi::abi_encode_with_selector(
                                        abi::function_selector("fee()"),
                                        &[],
                                    );
                                    let __result = calls::external_call(
                                        ctx,
                                        calls::CallKind::Call,
                                        __target,
                                        U256::ZERO,
                                        __calldata,
                                    )?;
                                    if !__result.success {
                                        return Err(Revert::raw(__result.return_data));
                                    }
                                    {
                                        let __types = vec![abi::parse_abi_type("uint256")
                                            .unwrap_or(abi::AbiType::Uint(256))];
                                        let __vals =
                                            abi::abi_decode(&__result.return_data, &__types)
                                                .unwrap_or_default();
                                        __vals.into_iter().next().unwrap_or(Value::Default)
                                    }
                                };
                                arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                            };
                            let __r = {
                                let __target = (self.exchange_vault.clone()).to_address();
                                let __calldata = abi::abi_encode_with_selector(
                                    abi::function_selector("PERCENT_DIVISOR()"),
                                    &[],
                                );
                                let __result = calls::external_call(
                                    ctx,
                                    calls::CallKind::Call,
                                    __target,
                                    U256::ZERO,
                                    __calldata,
                                )?;
                                if !__result.success {
                                    return Err(Revert::raw(__result.return_data));
                                }
                                {
                                    let __types = vec![abi::parse_abi_type("uint256")
                                        .unwrap_or(abi::AbiType::Uint(256))];
                                    let __vals = abi::abi_decode(&__result.return_data, &__types)
                                        .unwrap_or_default();
                                    __vals.into_iter().next().unwrap_or(Value::Default)
                                }
                            };
                            arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                        };
                        let mut totalAmount: Value = {
                            let __l =
                                array::value_array_get(&amounts.clone(), &i.clone(), &mut ctx.mem)?;
                            let __r = feeAmount.clone();
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        };
                        {
                            let __target = (self.exchange_vault.clone()).to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("settle(address,uint256)"),
                                &[
                                    array::value_array_get(
                                        &tokens.clone(),
                                        &i.clone(),
                                        &mut ctx.mem,
                                    )?,
                                    totalAmount.clone(),
                                ],
                            );
                            let __result = calls::external_call(
                                ctx,
                                calls::CallKind::Call,
                                __target,
                                U256::ZERO,
                                __calldata,
                            )?;
                            if !__result.success {
                                return Err(Revert::raw(__result.return_data));
                            }
                            {
                                let __types = vec![abi::parse_abi_type("uint256")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                                let __vals = abi::abi_decode(&__result.return_data, &__types)
                                    .unwrap_or_default();
                                __vals.into_iter().next().unwrap_or(Value::Default)
                            }
                        };
                    }
                }
                {
                    let __old_val = i.clone();
                    let __new_val = arithmetic::increment(ctx, &__old_val, 256u16, false)?;
                    i = __new_val;
                    __old_val
                };
            }
        }
        {
            let __target = (self.exchange_vault.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("addLiquidityToPool(address,uint256[],address)"),
                &[pool.clone(), amounts.clone(), to.clone()],
            );
            let __result =
                calls::external_call(ctx, calls::CallKind::Call, __target, U256::ZERO, __calldata)?;
            if !__result.success {
                return Err(Revert::raw(__result.return_data));
            }
            Value::Default
        };
        Ok(())
    }
    #[sig("swap(address,address,address,uint256,uint256,address)")]
    pub fn swap_55507(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut tokenIn: Value,
        mut tokenOut: Value,
        mut inputAmount: Value,
        mut minOutputAmount: Value,
        mut to: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        let mut feeAmount: Value = {
            let __l = {
                let __l = inputAmount.clone();
                let __r = {
                    let __target = (self.exchange_vault.clone()).to_address();
                    let __calldata =
                        abi::abi_encode_with_selector(abi::function_selector("fee()"), &[]);
                    let __result = calls::external_call(
                        ctx,
                        calls::CallKind::Call,
                        __target,
                        U256::ZERO,
                        __calldata,
                    )?;
                    if !__result.success {
                        return Err(Revert::raw(__result.return_data));
                    }
                    {
                        let __types =
                            vec![abi::parse_abi_type("uint256").unwrap_or(abi::AbiType::Uint(256))];
                        let __vals =
                            abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                        __vals.into_iter().next().unwrap_or(Value::Default)
                    }
                };
                arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
            };
            let __r = {
                let __target = (self.exchange_vault.clone()).to_address();
                let __calldata =
                    abi::abi_encode_with_selector(abi::function_selector("PERCENT_DIVISOR()"), &[]);
                let __result = calls::external_call(
                    ctx,
                    calls::CallKind::Call,
                    __target,
                    U256::ZERO,
                    __calldata,
                )?;
                if !__result.success {
                    return Err(Revert::raw(__result.return_data));
                }
                {
                    let __types =
                        vec![abi::parse_abi_type("uint256").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            };
            arithmetic::div(ctx, &__l, &__r, 256u16, false)?
        };
        let mut totalAmount: Value = {
            let __l = inputAmount.clone();
            let __r = feeAmount.clone();
            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
        };
        if !(comparison::ge(
            &{
                let __target = (tokenIn.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("balanceOf(address)"),
                    &[ctx.msg_sender()],
                );
                let __result = calls::external_call(
                    ctx,
                    calls::CallKind::Call,
                    __target,
                    U256::ZERO,
                    __calldata,
                )?;
                if !__result.success {
                    return Err(Revert::raw(__result.return_data));
                }
                {
                    let __types =
                        vec![abi::parse_abi_type("uint256").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            },
            &totalAmount.clone(),
            false,
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("Insufficient token balance".to_string()).to_string_val(),
            ));
        };
        if !({
            let __target = (tokenIn.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("transferFrom(address,address,uint256)"),
                &[
                    ctx.msg_sender(),
                    cast::uint_to_address(&(Value::Address(ctx.this)))?,
                    totalAmount.clone(),
                ],
            );
            let __result =
                calls::external_call(ctx, calls::CallKind::Call, __target, U256::ZERO, __calldata)?;
            if !__result.success {
                return Err(Revert::raw(__result.return_data));
            }
            {
                let __types = vec![abi::parse_abi_type("bool").unwrap_or(abi::AbiType::Uint(256))];
                let __vals = abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                __vals.into_iter().next().unwrap_or(Value::Default)
            }
        })
        .is_true()
        {
            return Err(Revert::error(
                Value::String("Transfer failed".to_string()).to_string_val(),
            ));
        };
        if !({
            let __target = (tokenIn.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("approve(address,uint256)"),
                &[
                    cast::uint_to_address(&(self.exchange_vault.clone()))?,
                    totalAmount.clone(),
                ],
            );
            let __result =
                calls::external_call(ctx, calls::CallKind::Call, __target, U256::ZERO, __calldata)?;
            if !__result.success {
                return Err(Revert::raw(__result.return_data));
            }
            {
                let __types = vec![abi::parse_abi_type("bool").unwrap_or(abi::AbiType::Uint(256))];
                let __vals = abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                __vals.into_iter().next().unwrap_or(Value::Default)
            }
        })
        .is_true()
        {
            return Err(Revert::error(
                Value::String("Approve failed".to_string()).to_string_val(),
            ));
        };
        let mut swapData: Value = {
            let __sel = abi::function_selector(
                &Value::String(
                    "swapInPoolCallback(address,address,address,uint256,uint256,uint256,address)"
                        .to_string(),
                )
                .to_string_val(),
            );
            Value::Bytes(abi::abi_encode_with_selector(
                __sel,
                &[
                    pool.clone(),
                    tokenIn.clone(),
                    tokenOut.clone(),
                    inputAmount.clone(),
                    totalAmount.clone(),
                    minOutputAmount.clone(),
                    to.clone(),
                ],
            ))
        };
        {
            let __target = (self.exchange_vault.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("unlock(bytes)"),
                &[swapData.clone()],
            );
            let __result =
                calls::external_call(ctx, calls::CallKind::Call, __target, U256::ZERO, __calldata)?;
            if !__result.success {
                return Err(Revert::raw(__result.return_data));
            }
            {
                let __types = vec![abi::parse_abi_type("bytes").unwrap_or(abi::AbiType::Uint(256))];
                let __vals = abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                __vals.into_iter().next().unwrap_or(Value::Default)
            }
        };
        Ok(())
    }
    #[sig("swapInPoolCallback(address,address,address,uint256,uint256,uint256,address)")]
    pub fn swap_in_pool_callback_55560(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut tokenIn: Value,
        mut tokenOut: Value,
        mut inputAmount: Value,
        mut totalAmount: Value,
        mut minOutputAmount: Value,
        mut to: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __target = (self.exchange_vault.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("settle(address,uint256)"),
                &[tokenIn.clone(), totalAmount.clone()],
            );
            let __result =
                calls::external_call(ctx, calls::CallKind::Call, __target, U256::ZERO, __calldata)?;
            if !__result.success {
                return Err(Revert::raw(__result.return_data));
            }
            {
                let __types =
                    vec![abi::parse_abi_type("uint256").unwrap_or(abi::AbiType::Uint(256))];
                let __vals = abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                __vals.into_iter().next().unwrap_or(Value::Default)
            }
        };
        let mut outputAmount: Value = {
            let __target = (self.exchange_vault.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("swapInPool(address,address,address,uint256,uint256)"),
                &[
                    pool.clone(),
                    tokenIn.clone(),
                    tokenOut.clone(),
                    inputAmount.clone(),
                    minOutputAmount.clone(),
                ],
            );
            let __result =
                calls::external_call(ctx, calls::CallKind::Call, __target, U256::ZERO, __calldata)?;
            if !__result.success {
                return Err(Revert::raw(__result.return_data));
            }
            {
                let __types =
                    vec![abi::parse_abi_type("uint256").unwrap_or(abi::AbiType::Uint(256))];
                let __vals = abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                __vals.into_iter().next().unwrap_or(Value::Default)
            }
        };
        if !(comparison::ge(&outputAmount.clone(), &minOutputAmount.clone(), false)).is_true() {
            return Err(Revert::error("require failed"));
        };
        {
            let __target = (self.exchange_vault.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("sendTo(address,address,uint256)"),
                &[tokenOut.clone(), to.clone(), outputAmount.clone()],
            );
            let __result =
                calls::external_call(ctx, calls::CallKind::Call, __target, U256::ZERO, __calldata)?;
            if !__result.success {
                return Err(Revert::raw(__result.return_data));
            }
            Value::Default
        };
        Ok(())
    }
    #[getter]
    #[sig("exchangeVault()")]
    pub fn __get_exchange_vault(&self) -> Value {
        self.exchange_vault.clone()
    }
}
pub struct PoolHelperApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for PoolHelperApi {
    type Handler = PoolHelper;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
        self.addr
    }
}
impl PoolHelperApi {
    pub fn supply_liquidity(
        &self,
        p0: alloy_primitives::Address,
        p1: Value,
        p2: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "supplyLiquidity(address,uint256[],address)",
        )
        .args(vec![p0.into_value(), p1, p2.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn add_liquidity_to_pool(
        &self,
        p0: alloy_primitives::Address,
        p1: Value,
        p2: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "addLiquidityToPool(address,uint256[],address)",
        )
        .args(vec![p0.into_value(), p1, p2.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn swap(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
        p2: alloy_primitives::Address,
        p3: U256,
        p4: U256,
        p5: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "swap(address,address,address,uint256,uint256,address)",
        )
        .args(vec![
            p0.into_value(),
            p1.into_value(),
            p2.into_value(),
            p3.into_value(),
            p4.into_value(),
            p5.into_value(),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn swap_in_pool_callback(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
        p2: alloy_primitives::Address,
        p3: U256,
        p4: U256,
        p5: U256,
        p6: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "swapInPoolCallback(address,address,address,uint256,uint256,uint256,address)",
        )
        .args(vec![
            p0.into_value(),
            p1.into_value(),
            p2.into_value(),
            p3.into_value(),
            p4.into_value(),
            p5.into_value(),
            p6.into_value(),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn exchange_vault(
        &self,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "exchangeVault()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
}
