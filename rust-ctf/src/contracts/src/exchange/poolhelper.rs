pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::src::interfaces::iexchangevault::*;
pub use crate::contracts::src::interfaces::ipool::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct PoolHelper {
    pub exchange_vault: Value,
}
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
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            self.exchange_vault = _exchangeVault.clone();
        }
        Ok(())
    }
    pub fn supply_liquidity_55337(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut amounts: Value,
        mut to: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut tokens: Value = {
                let __target = (self.exchange_vault.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("getPoolTokens(address)"),
                    &[pool.clone()],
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
                        vec![abi::parse_abi_type("address[]").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            };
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
                                        let __vals =
                                            abi::abi_decode(&__result.return_data, &__types)
                                                .unwrap_or_default();
                                        __vals.into_iter().next().unwrap_or(Value::Default)
                                    }
                                };
                                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                            };
                            let mut totalAmount: Value = {
                                let __l = array::value_array_get(
                                    &amounts.clone(),
                                    &i.clone(),
                                    &mut ctx.mem,
                                )?;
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
                                        let __vals =
                                            abi::abi_decode(&__result.return_data, &__types)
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
                                    let __types = vec![abi::parse_abi_type("bool")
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
                                    let __types = vec![abi::parse_abi_type("bool")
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
                        vec![abi::parse_abi_type("bytes").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            };
        }
        Ok(())
    }
    pub fn add_liquidity_to_pool_55412(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut amounts: Value,
        mut to: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut tokens: Value = {
                let __target = (self.exchange_vault.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("getPoolTokens(address)"),
                    &[pool.clone()],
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
                        vec![abi::parse_abi_type("address[]").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            };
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
                                        let __vals =
                                            abi::abi_decode(&__result.return_data, &__types)
                                                .unwrap_or_default();
                                        __vals.into_iter().next().unwrap_or(Value::Default)
                                    }
                                };
                                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                            };
                            let mut totalAmount: Value = {
                                let __l = array::value_array_get(
                                    &amounts.clone(),
                                    &i.clone(),
                                    &mut ctx.mem,
                                )?;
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
                Value::Default
            };
        }
        Ok(())
    }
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
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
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
                                vec![abi::parse_abi_type("uint256")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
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
                        vec![abi::parse_abi_type("bool").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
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
                        vec![abi::parse_abi_type("bool").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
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
                let __sel = abi :: function_selector (& Value :: String ("swapInPoolCallback(address,address,address,uint256,uint256,uint256,address)" . to_string ()) . to_string_val ()) ;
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
                        vec![abi::parse_abi_type("bytes").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            };
        }
        Ok(())
    }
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
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __target = (self.exchange_vault.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("settle(address,uint256)"),
                    &[tokenIn.clone(), totalAmount.clone()],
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
            if !(comparison::ge(&outputAmount.clone(), &minOutputAmount.clone(), false)).is_true() {
                return Err(Revert::error("require failed"));
            };
            {
                let __target = (self.exchange_vault.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("sendTo(address,address,uint256)"),
                    &[tokenOut.clone(), to.clone(), outputAmount.clone()],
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
                Value::Default
            };
        }
        Ok(())
    }
    pub fn __get_exchange_vault(&self) -> Value {
        self.exchange_vault.clone()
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
            [110u8, 27u8, 117u8, 27u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Array(Box::new(abi::AbiType::Uint(256u16))),
                    abi::AbiType::Address,
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                self.supply_liquidity_55337(ctx, __p0, __p1, __p2)?;
                Ok(vec![])
            }
            [183u8, 77u8, 21u8, 248u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Array(Box::new(abi::AbiType::Uint(256u16))),
                    abi::AbiType::Address,
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                self.add_liquidity_to_pool_55412(ctx, __p0, __p1, __p2)?;
                Ok(vec![])
            }
            [124u8, 108u8, 132u8, 175u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Address,
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __p3 = __decoded[3usize].clone();
                let __p4 = __decoded[4usize].clone();
                let __p5 = __decoded[5usize].clone();
                self.swap_55507(ctx, __p0, __p1, __p2, __p3, __p4, __p5)?;
                Ok(vec![])
            }
            [145u8, 139u8, 128u8, 50u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Address,
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __p3 = __decoded[3usize].clone();
                let __p4 = __decoded[4usize].clone();
                let __p5 = __decoded[5usize].clone();
                let __p6 = __decoded[6usize].clone();
                self.swap_in_pool_callback_55560(ctx, __p0, __p1, __p2, __p3, __p4, __p5, __p6)?;
                Ok(vec![])
            }
            [41u8, 178u8, 231u8, 140u8] => {
                let __result = self.__get_exchange_vault();
                Ok(abi::abi_encode_return(&__result))
            }
            _ => Err(Revert::error("unknown selector")),
        }
    }
}
impl calls::CallHandler for PoolHelper {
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
impl recon_transpile::dsl::Constructable for PoolHelper {
    fn construct(&mut self, ctx: &mut ExecCtx, args: Vec<Value>) -> EngineResult<()> {
        self.__constructor(ctx, args[0].clone())
    }
}
impl Default for PoolHelper {
    fn default() -> Self {
        Self::new()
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
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            p1,
            sol_sym_engine::value::IntoValue::into_value(p2),
        ]);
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
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            p1,
            sol_sym_engine::value::IntoValue::into_value(p2),
        ]);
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
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
            sol_sym_engine::value::IntoValue::into_value(p3),
            sol_sym_engine::value::IntoValue::into_value(p4),
            sol_sym_engine::value::IntoValue::into_value(p5),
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
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
            sol_sym_engine::value::IntoValue::into_value(p3),
            sol_sym_engine::value::IntoValue::into_value(p4),
            sol_sym_engine::value::IntoValue::into_value(p5),
            sol_sym_engine::value::IntoValue::into_value(p6),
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
