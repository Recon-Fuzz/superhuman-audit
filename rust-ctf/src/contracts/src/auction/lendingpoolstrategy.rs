pub use crate::contracts::lib_::openzeppelin_contracts::contracts::access::ownable::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::utils::safeerc20::*;
use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::context::*;
pub use crate::contracts::src::interfaces::iauctionvault::*;
pub use crate::contracts::src::interfaces::ilendingpool::*;
pub use crate::contracts::src::interfaces::istrategy::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct LendingPoolStrategy {
    pub __Ownable__owner: Value,
    pub lending_pool: Value,
    pub auction_vault: Value,
    pub shares: Value,
}
#[rt_contract(skip_api)]
impl LendingPoolStrategy {
    pub fn new() -> Self {
        Self {
            __Ownable__owner: Value::Address(alloy_primitives::Address::ZERO),
            lending_pool: Value::Default,
            auction_vault: Value::Default,
            shares: mapping::value_mapping_default(),
        }
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut _lendingPool: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        let mut initialOwner = ctx.msg_sender();
        {
            let mut initialOwner = ctx.msg_sender();
            {
                if (comparison::eq(&initialOwner.clone(), &Value::ADDRESS_ZERO)).is_true() {
                    revert!("OwnableInvalidOwner", Value::ADDRESS_ZERO);
                }
                {
                    let __arg_0 = initialOwner.clone();
                    self._transfer_ownership_40064(ctx, __arg_0)?
                };
            }
        }
        self.lending_pool = _lendingPool.clone();
        Ok(())
    }
    #[sig("setAuctionVault(address)")]
    pub fn set_auction_vault_52237(
        &mut self,
        ctx: &mut ExecCtx,
        mut _vault: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if !(comparison::eq(
                        &cast::uint_to_address(&(self.auction_vault.clone()))?,
                        &Value::ADDRESS_ZERO,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("LPS: AuctionVault already set".to_string())
                                .to_string_val(),
                        ));
                    };
                    self.auction_vault = _vault.clone();
                }
            }
        }
        Ok(())
    }
    #[sig("invest(address,uint256)")]
    pub fn invest_52303(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                if !(comparison::eq(
                    &ctx.msg_sender(),
                    &cast::uint_to_address(&(self.auction_vault.clone()))?,
                ))
                .is_true()
                {
                    return Err(Revert::error(
                        Value::String("LPS: Caller is not the AuctionVault".to_string())
                            .to_string_val(),
                    ));
                };
                {
                    if !(comparison::eq(
                        &cast::uint_to_address(&(token.clone()))?,
                        &cast::uint_to_address(
                            &({
                                let __target = (self.lending_pool.clone()).to_address();
                                let __calldata = abi::abi_encode_with_selector(
                                    abi::function_selector("asset()"),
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
                                    let __types = vec![abi::parse_abi_type("address")
                                        .unwrap_or(abi::AbiType::Uint(256))];
                                    let __vals = abi::abi_decode(&__result.return_data, &__types)
                                        .unwrap_or_default();
                                    __vals.into_iter().next().unwrap_or(Value::Default)
                                }
                            }),
                        )?,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Token not supported by lending pool".to_string())
                                .to_string_val(),
                        ));
                    };
                    {
                        let __arg_0 = token.clone();
                        let __arg_1 = ctx.msg_sender();
                        let __arg_2 = cast::uint_to_address(&(Value::Address(ctx.this)))?;
                        let __arg_3 = amount.clone();
                        SafeERC20::safe_transfer_from_41895(
                            ctx, __arg_0, __arg_1, __arg_2, __arg_3,
                        )?
                    };
                    {
                        let __target = (token.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("approve(address,uint256)"),
                            &[
                                cast::uint_to_address(&(self.lending_pool.clone()))?,
                                amount.clone(),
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
                            let __types = vec![
                                abi::parse_abi_type("bool").unwrap_or(abi::AbiType::Uint(256))
                            ];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    };
                    let mut sharesReceived: Value = {
                        let __target = (self.lending_pool.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("deposit(uint256,address)"),
                            &[
                                amount.clone(),
                                cast::uint_to_address(&(Value::Address(ctx.this)))?,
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
                                vec![abi::parse_abi_type("uint256")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    };
                    {
                        let __val = {
                            let __lhs =
                                mapping::value_mapping_get(&self.shares.clone(), &token.clone());
                            let __rhs = sharesReceived.clone();
                            arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                        };
                        mapping::value_mapping_set(&mut self.shares, &token.clone(), __val.clone());
                    };
                }
            }
        }
        Ok(())
    }
    #[sig("divest(address,uint256)")]
    pub fn divest_52413(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                if !(comparison::eq(
                    &ctx.msg_sender(),
                    &cast::uint_to_address(&(self.auction_vault.clone()))?,
                ))
                .is_true()
                {
                    return Err(Revert::error(
                        Value::String("LPS: Caller is not the AuctionVault".to_string())
                            .to_string_val(),
                    ));
                };
                {
                    if !(comparison::eq(
                        &cast::uint_to_address(&(token.clone()))?,
                        &cast::uint_to_address(
                            &({
                                let __target = (self.lending_pool.clone()).to_address();
                                let __calldata = abi::abi_encode_with_selector(
                                    abi::function_selector("asset()"),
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
                                    let __types = vec![abi::parse_abi_type("address")
                                        .unwrap_or(abi::AbiType::Uint(256))];
                                    let __vals = abi::abi_decode(&__result.return_data, &__types)
                                        .unwrap_or_default();
                                    __vals.into_iter().next().unwrap_or(Value::Default)
                                }
                            }),
                        )?,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Token not supported by lending pool".to_string())
                                .to_string_val(),
                        ));
                    };
                    if !(comparison::gt(
                        &mapping::value_mapping_get(&self.shares.clone(), &token.clone()),
                        &Value::parse_int(256u16, "0"),
                        false,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("No shares to withdraw".to_string()).to_string_val(),
                        ));
                    };
                    let mut balanceBefore: Value = {
                        let __target = (token.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("balanceOf(address)"),
                            &[cast::uint_to_address(&(Value::Address(ctx.this)))?],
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
                                vec![abi::parse_abi_type("uint256")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    };
                    let mut sharesToRedeem: Value = {
                        let __target = (self.lending_pool.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("convertToShares(uint256)"),
                            &[amount.clone()],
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
                                vec![abi::parse_abi_type("uint256")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    };
                    if !(comparison::le(
                        &sharesToRedeem.clone(),
                        &mapping::value_mapping_get(&self.shares.clone(), &token.clone()),
                        false,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Insufficient shares".to_string()).to_string_val(),
                        ));
                    };
                    {
                        let __target = (self.lending_pool.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("redeem(uint256,address,address)"),
                            &[
                                sharesToRedeem.clone(),
                                cast::uint_to_address(&(Value::Address(ctx.this)))?,
                                cast::uint_to_address(&(Value::Address(ctx.this)))?,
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
                                vec![abi::parse_abi_type("uint256")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    };
                    let mut balanceAfter: Value = {
                        let __target = (token.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("balanceOf(address)"),
                            &[cast::uint_to_address(&(Value::Address(ctx.this)))?],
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
                                vec![abi::parse_abi_type("uint256")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    };
                    let mut actualReceived: Value = {
                        let __l = balanceAfter.clone();
                        let __r = balanceBefore.clone();
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    {
                        let __val = {
                            let __lhs =
                                mapping::value_mapping_get(&self.shares.clone(), &token.clone());
                            let __rhs = sharesToRedeem.clone();
                            arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                        };
                        mapping::value_mapping_set(&mut self.shares, &token.clone(), __val.clone());
                    };
                    {
                        let __arg_0 = token.clone();
                        let __arg_1 = ctx.msg_sender();
                        let __arg_2 = actualReceived.clone();
                        SafeERC20::safe_transfer_41864(ctx, __arg_0, __arg_1, __arg_2)?
                    };
                    return Ok(actualReceived.clone());
                }
            }
        }
        Ok(Default::default())
    }
    #[sig("getBalance(address)")]
    pub fn get_balance_52451(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        if (Value::Bool(
            (comparison::ne(
                &cast::uint_to_address(&(token.clone()))?,
                &cast::uint_to_address(
                    &({
                        let __target = (self.lending_pool.clone()).to_address();
                        let __calldata =
                            abi::abi_encode_with_selector(abi::function_selector("asset()"), &[]);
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
                                vec![abi::parse_abi_type("address")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    }),
                )?,
            ))
            .is_true()
                || (comparison::eq(
                    &mapping::value_mapping_get(&self.shares.clone(), &token.clone()),
                    &Value::parse_int(256u16, "0"),
                ))
                .is_true(),
        ))
        .is_true()
        {
            return Ok(Value::parse_int(256u16, "0"));
        }
        return Ok({
            let __target = (self.lending_pool.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("convertToAssets(uint256)"),
                &[mapping::value_mapping_get(
                    &self.shares.clone(),
                    &token.clone(),
                )],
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
        });
        Ok(Value::Default)
    }
    #[sig("owner()")]
    pub fn owner_39985(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(self.__Ownable__owner.clone());
        Ok(Value::Default)
    }
    pub fn _check_owner_40002(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::ne(&{ self.owner_39985(ctx)? }, &{
            self._msg_sender_44295(ctx)?
        }))
        .is_true()
        {
            revert!("OwnableUnauthorizedAccount", {
                self._msg_sender_44295(ctx)?
            });
        }
        Ok(())
    }
    #[sig("renounceOwnership()")]
    pub fn renounce_ownership_40016(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    {
                        let __arg_0 = Value::ADDRESS_ZERO;
                        self._transfer_ownership_40064(ctx, __arg_0)?
                    };
                }
            }
        }
        Ok(())
    }
    #[sig("transferOwnership(address)")]
    pub fn transfer_ownership_40044(
        &mut self,
        ctx: &mut ExecCtx,
        mut newOwner: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if (comparison::eq(&newOwner.clone(), &Value::ADDRESS_ZERO)).is_true() {
                        revert!("OwnableInvalidOwner", Value::ADDRESS_ZERO);
                    }
                    {
                        let __arg_0 = newOwner.clone();
                        self._transfer_ownership_40064(ctx, __arg_0)?
                    };
                }
            }
        }
        Ok(())
    }
    pub fn _transfer_ownership_40064(
        &mut self,
        ctx: &mut ExecCtx,
        mut newOwner: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        let mut oldOwner: Value = self.__Ownable__owner.clone();
        self.__Ownable__owner = newOwner.clone();
        {
            let __emit_arg_0 = oldOwner.clone();
            let __emit_arg_1 = newOwner.clone();
            self.emit_ownership_transferred_39942(ctx, &__emit_arg_0, &__emit_arg_1)?;
        }
        Ok(())
    }
    pub fn _msg_sender_44295(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(ctx.msg_sender());
        Ok(Value::Default)
    }
    pub fn _msg_data_44304(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(Value::Bytes(ctx.msg.data.clone()));
        Ok(Value::Default)
    }
    pub fn _context_suffix_length_44312(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(Value::parse_int(256u16, "0"));
        Ok(Value::Default)
    }
    pub fn __IStrategy_invest_65561(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "invest")));
        Ok(())
    }
    pub fn __IStrategy_divest_65571(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "divest")));
    }
    pub fn __IStrategy_get_balance_65579(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "getBalance")));
    }
    pub fn ERROR_OWNABLEUNAUTHORIZEDACCOUNT() -> [u8; 4] {
        abi::function_selector("OwnableUnauthorizedAccount(address)")
    }
    pub fn ERROR_OWNABLEINVALIDOWNER() -> [u8; 4] {
        abi::function_selector("OwnableInvalidOwner(address)")
    }
    pub fn emit_ownership_transferred_39942(
        &self,
        ctx: &mut ExecCtx,
        previousOwner: &Value,
        newOwner: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "OwnershipTransferred",
            "",
            &[
                ("previousOwner", previousOwner.clone()),
                ("newOwner", newOwner.clone()),
            ],
            &[],
        )
    }
    #[getter]
    #[sig("lendingPool()")]
    pub fn __get_lending_pool(&self) -> Value {
        self.lending_pool.clone()
    }
    #[getter]
    #[sig("auctionVault()")]
    pub fn __get_auction_vault(&self) -> Value {
        self.auction_vault.clone()
    }
    #[getter]
    #[sig("shares(contract IERC20)")]
    pub fn __get_shares(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.shares.clone(), &__key0)
    }
}
pub struct LendingPoolStrategyApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for LendingPoolStrategyApi {
    type Handler = LendingPoolStrategy;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
        self.addr
    }
}
impl LendingPoolStrategyApi {
    pub fn set_auction_vault(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "setAuctionVault(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn invest(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "invest(address,uint256)")
            .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn divest(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "divest(address,uint256)")
            .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_balance(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getBalance(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn owner(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "owner()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn renounce_ownership(&self) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "renounceOwnership()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer_ownership(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "transferOwnership(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn lending_pool(
        &self,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "lendingPool()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn auction_vault(
        &self,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "auctionVault()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn shares(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "shares(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
}
