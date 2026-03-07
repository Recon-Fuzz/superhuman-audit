pub use crate::contracts::lib_::openzeppelin_contracts::contracts::access::ownable::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::utils::safeerc20::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc721::ierc721::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc721::ierc721receiver::*;
use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::context::*;
use crate::contracts::src::interfaces::iauctionmanager::*;
pub use crate::contracts::src::interfaces::iauctionvault::*;
pub use crate::contracts::src::interfaces::istrategy::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct AuctionVault {
    pub __Ownable__owner: Value,
    pub auction_manager: Value,
    pub current_strategy: Value,
    pub pending_strategy: Value,
    pub strategy_timelock: Value,
}
#[rt_contract(skip_api)]
impl AuctionVault {
    pub fn new() -> Self {
        Self {
            __Ownable__owner: Value::Address(alloy_primitives::Address::ZERO),
            auction_manager: Value::Default,
            current_strategy: Value::Default,
            pending_strategy: Value::Default,
            strategy_timelock: Value::uint(256u16, U256::ZERO),
        }
    }
    pub fn TIMELOCK_DURATION() -> Value {
        (|| -> EngineResult<Value> { Ok(Value::parse_int(256u16, "86400")) })()
            .expect("constant evaluation failed")
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut _defaultStrategy: Value,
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
        self.current_strategy = _defaultStrategy.clone();
        Ok(())
    }
    #[sig("setAuctionManager(address)")]
    pub fn set_auction_manager_51867(
        &mut self,
        ctx: &mut ExecCtx,
        mut _auctionManager: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if !(comparison::eq(
                        &cast::uint_to_address(&(self.auction_manager.clone()))?,
                        &Value::ADDRESS_ZERO,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Auction Manager already set".to_string())
                                .to_string_val(),
                        ));
                    };
                    self.auction_manager = _auctionManager.clone();
                }
            }
        }
        Ok(())
    }
    #[sig("proposeStrategy(address)")]
    pub fn propose_strategy_51892(
        &mut self,
        ctx: &mut ExecCtx,
        mut _newStrategy: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    self.pending_strategy = _newStrategy.clone();
                    self.strategy_timelock = {
                        let __l = ctx.block_timestamp();
                        let __r = Self::TIMELOCK_DURATION();
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    };
                    {
                        let __emit_arg_0 = _newStrategy.clone();
                        let __emit_arg_1 = self.strategy_timelock.clone();
                        self.emit_strategy_change_proposed_63427(
                            ctx,
                            &__emit_arg_0,
                            &__emit_arg_1,
                        )?;
                    }
                }
            }
        }
        Ok(())
    }
    #[sig("updateStrategy()")]
    pub fn update_strategy_51940(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if !(comparison::ne(
                        &cast::uint_to_address(&(self.pending_strategy.clone()))?,
                        &Value::ADDRESS_ZERO,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("No strategy proposed".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::ge(
                        &ctx.block_timestamp(),
                        &self.strategy_timelock.clone(),
                        false,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Timelock not expired".to_string()).to_string_val(),
                        ));
                    };
                    self.current_strategy = self.pending_strategy.clone();
                    self.pending_strategy = Value::ADDRESS_ZERO;
                    self.strategy_timelock = Value::parse_int(256u16, "0");
                    {
                        let __emit_arg_0 = self.current_strategy.clone();
                        self.emit_strategy_changed_63432(ctx, &__emit_arg_0)?;
                    }
                }
            }
        }
        Ok(())
    }
    #[sig("setApprovalForERC20(address)")]
    pub fn set_approval_for_erc20_51963(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                if !(comparison::eq(
                    &ctx.msg_sender(),
                    &cast::uint_to_address(&(self.auction_manager.clone()))?,
                ))
                .is_true()
                {
                    return Err(Revert::error(
                        Value::String("AV: Caller is not the AuctionManager".to_string())
                            .to_string_val(),
                    ));
                };
                {
                    {
                        let __arg_0 = token.clone();
                        let __arg_1 = cast::uint_to_address(&(self.auction_manager.clone()))?;
                        let __arg_2 = Value::uint(256, U256::MAX);
                        SafeERC20::force_approve_42065(ctx, __arg_0, __arg_1, __arg_2)?
                    };
                }
            }
        }
        Ok(())
    }
    #[sig("setApprovalForNFT(address,uint256)")]
    pub fn set_approval_for_nft_51984(
        &mut self,
        ctx: &mut ExecCtx,
        mut nftContract: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                if !(comparison::eq(
                    &ctx.msg_sender(),
                    &cast::uint_to_address(&(self.auction_manager.clone()))?,
                ))
                .is_true()
                {
                    return Err(Revert::error(
                        Value::String("AV: Caller is not the AuctionManager".to_string())
                            .to_string_val(),
                    ));
                };
                {
                    {
                        let __target = (nftContract.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("approve(address,uint256)"),
                            &[
                                cast::uint_to_address(&(self.auction_manager.clone()))?,
                                tokenId.clone(),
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
                        Value::Default
                    };
                }
            }
        }
        Ok(())
    }
    #[sig("getTotalUnderlying(address)")]
    pub fn get_total_underlying_52027(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut vaultBalance: Value = {
            let __target = (token.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("balanceOf(address)"),
                &[cast::uint_to_address(&(Value::Address(ctx.this)))?],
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
        if (comparison::ne(
            &cast::uint_to_address(&(self.current_strategy.clone()))?,
            &Value::ADDRESS_ZERO,
        ))
        .is_true()
        {
            let mut strategyBalance: Value = {
                let __target = (self.current_strategy.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("getBalance(address)"),
                    &[token.clone()],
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
            return Ok({
                let __l = vaultBalance.clone();
                let __r = strategyBalance.clone();
                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
            });
        }
        return Ok(vaultBalance.clone());
        Ok(Value::Default)
    }
    #[sig("invest(address,uint256)")]
    pub fn invest_52084(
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
                    &cast::uint_to_address(&(self.auction_manager.clone()))?,
                ))
                .is_true()
                {
                    return Err(Revert::error(
                        Value::String("AV: Caller is not the AuctionManager".to_string())
                            .to_string_val(),
                    ));
                };
                {
                    if !(comparison::gt(&amount.clone(), &Value::parse_int(256u16, "0"), false))
                        .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("AV: Amount must be > 0".to_string()).to_string_val(),
                        ));
                    };
                    let mut vaultBalance: Value = {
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
                    if !(comparison::ge(&vaultBalance.clone(), &amount.clone(), false)).is_true() {
                        return Err(Revert::error(
                            Value::String("AV: Insufficient vault balance".to_string())
                                .to_string_val(),
                        ));
                    };
                    {
                        let __target = (token.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("approve(address,uint256)"),
                            &[
                                cast::uint_to_address(&(self.current_strategy.clone()))?,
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
                    {
                        let __target = (self.current_strategy.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("invest(address,uint256)"),
                            &[token.clone(), amount.clone()],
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
                    {
                        let __emit_arg_0 = token.clone();
                        let __emit_arg_1 = amount.clone();
                        self.emit_funds_invested_63439(ctx, &__emit_arg_0, &__emit_arg_1)?;
                    }
                }
            }
        }
        Ok(())
    }
    #[sig("divest(address,uint256)")]
    pub fn divest_52133(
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
                    &cast::uint_to_address(&(self.auction_manager.clone()))?,
                ))
                .is_true()
                {
                    return Err(Revert::error(
                        Value::String("AV: Caller is not the AuctionManager".to_string())
                            .to_string_val(),
                    ));
                };
                {
                    if !(comparison::gt(&amount.clone(), &Value::parse_int(256u16, "0"), false))
                        .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("AV: Amount must be > 0".to_string()).to_string_val(),
                        ));
                    };
                    let mut strategyBalance: Value = {
                        let __target = (self.current_strategy.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("getBalance(address)"),
                            &[token.clone()],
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
                    if !(comparison::ge(&strategyBalance.clone(), &amount.clone(), false)).is_true()
                    {
                        return Err(Revert::error(
                            Value::String("AV: Insufficient strategy balance".to_string())
                                .to_string_val(),
                        ));
                    };
                    let mut actualReceived: Value = {
                        let __target = (self.current_strategy.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("divest(address,uint256)"),
                            &[token.clone(), amount.clone()],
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
                        let __emit_arg_0 = token.clone();
                        let __emit_arg_1 = actualReceived.clone();
                        self.emit_funds_divested_63446(ctx, &__emit_arg_0, &__emit_arg_1)?;
                    }
                    return Ok(actualReceived.clone());
                }
            }
        }
        Ok(Default::default())
    }
    #[sig("onERC721Received(address,address,uint256,bytes)")]
    pub fn on_erc721_received_52152(
        &mut self,
        ctx: &mut ExecCtx,
        mut _param_52135: Value,
        mut _param_52137: Value,
        mut _param_52139: Value,
        mut _param_52141: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok({
            let __sel = abi::function_selector("onERC721Received(address,address,uint256,bytes)");
            let mut __val = [0u8; 32];
            __val[0] = __sel[0];
            __val[1] = __sel[1];
            __val[2] = __sel[2];
            __val[3] = __sel[3];
            Value::FixedBytes {
                size: 4,
                val: __val,
            }
        });
        Ok(Value::Default)
    }
    #[sig("auctionManager()")]
    pub fn auction_manager_63343(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_auction_manager());
        Ok(Value::Default)
    }
    #[sig("currentStrategy()")]
    pub fn current_strategy_63349(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_current_strategy());
        Ok(Value::Default)
    }
    #[sig("pendingStrategy()")]
    pub fn pending_strategy_63355(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_pending_strategy());
        Ok(Value::Default)
    }
    #[sig("strategyTimelock()")]
    pub fn strategy_timelock_63360(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_strategy_timelock());
        Ok(Value::Default)
    }
    #[sig("TIMELOCK_DURATION()")]
    pub fn timelock_duration_63365(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_timelock_duration());
        Ok(Value::Default)
    }
    pub fn __IAuctionVault_set_auction_manager_63371(
        &mut self,
        ctx: &mut ExecCtx,
        mut _auctionManager: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setAuctionManager"
        )));
        Ok(())
    }
    pub fn __IAuctionVault_propose_strategy_63377(
        &mut self,
        ctx: &mut ExecCtx,
        mut _newStrategy: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "proposeStrategy"
        )));
        Ok(())
    }
    pub fn __IAuctionVault_update_strategy_63380(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "updateStrategy"
        )));
        Ok(())
    }
    pub fn __IAuctionVault_set_approval_for_erc20_63386(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setApprovalForERC20"
        )));
        Ok(())
    }
    pub fn __IAuctionVault_set_approval_for_nft_63394(
        &mut self,
        ctx: &mut ExecCtx,
        mut nftContract: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setApprovalForNFT"
        )));
        Ok(())
    }
    pub fn __IAuctionVault_get_total_underlying_63402(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getTotalUnderlying"
        )));
    }
    pub fn __IAuctionVault_invest_63410(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "invest")));
        Ok(())
    }
    pub fn __IAuctionVault_divest_63420(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "divest")));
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
    pub fn __IERC721Receiver_on_erc721_received_43376(
        &mut self,
        ctx: &mut ExecCtx,
        mut operator: Value,
        mut from: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "onERC721Received"
        )));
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
    pub fn emit_strategy_change_proposed_63427(
        &self,
        ctx: &mut ExecCtx,
        newStrategy: &Value,
        timelock: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "StrategyChangeProposed",
            "",
            &[],
            &[
                ("newStrategy", newStrategy.clone()),
                ("timelock", timelock.clone()),
            ],
        )
    }
    pub fn emit_strategy_changed_63432(
        &self,
        ctx: &mut ExecCtx,
        newStrategy: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "StrategyChanged",
            "",
            &[],
            &[("newStrategy", newStrategy.clone())],
        )
    }
    pub fn emit_funds_invested_63439(
        &self,
        ctx: &mut ExecCtx,
        token: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "FundsInvested",
            "",
            &[("token", token.clone())],
            &[("amount", amount.clone())],
        )
    }
    pub fn emit_funds_divested_63446(
        &self,
        ctx: &mut ExecCtx,
        token: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "FundsDivested",
            "",
            &[("token", token.clone())],
            &[("amount", amount.clone())],
        )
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
    #[sig("auctionManager()")]
    pub fn __get_auction_manager(&self) -> Value {
        self.auction_manager.clone()
    }
    #[getter]
    #[sig("currentStrategy()")]
    pub fn __get_current_strategy(&self) -> Value {
        self.current_strategy.clone()
    }
    #[getter]
    #[sig("pendingStrategy()")]
    pub fn __get_pending_strategy(&self) -> Value {
        self.pending_strategy.clone()
    }
    #[getter]
    #[sig("strategyTimelock()")]
    pub fn __get_strategy_timelock(&self) -> Value {
        self.strategy_timelock.clone()
    }
    #[getter]
    #[sig("TIMELOCK_DURATION()")]
    pub fn __get_timelock_duration(&self) -> Value {
        Self::TIMELOCK_DURATION()
    }
}
pub struct AuctionVaultApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for AuctionVaultApi {
    type Handler = AuctionVault;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
        self.addr
    }
}
impl AuctionVaultApi {
    pub fn set_auction_manager(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "setAuctionManager(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn propose_strategy(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "proposeStrategy(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn update_strategy(&self) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "updateStrategy()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn set_approval_for_erc20(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "setApprovalForERC20(address)")
                .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn set_approval_for_nft(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "setApprovalForNFT(address,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_total_underlying(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getTotalUnderlying(address)")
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
    pub fn on_erc721_received(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
        p2: U256,
        p3: Vec<u8>,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "onERC721Received(address,address,uint256,bytes)",
        )
        .args(vec![
            p0.into_value(),
            p1.into_value(),
            p2.into_value(),
            p3.into_value(),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn auction_manager(
        &self,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "auctionManager()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn current_strategy(
        &self,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "currentStrategy()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn pending_strategy(
        &self,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "pendingStrategy()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn strategy_timelock(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "strategyTimelock()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn timelock_duration(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "TIMELOCK_DURATION()");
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
}
