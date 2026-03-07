pub use crate::contracts::lib_::openzeppelin_contracts::contracts::access::ownable::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::utils::safeerc20::*;
use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::context::*;
pub use crate::contracts::src::interfaces::icommunityinsurance::*;
pub use crate::contracts::src::interfaces::irewarddistributor::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct RewardDistributor {
    pub __Ownable__owner: Value,
    pub community_insurance: Value,
    pub reward_token: Value,
    pub reward_rate: Value,
    pub optimal_supply: Value,
    pub last_update_time: Value,
    pub reward_per_token_stored: Value,
    pub user_reward_per_token_paid: Value,
    pub rewards: Value,
}
#[rt_contract(skip_api)]
impl RewardDistributor {
    pub fn new() -> Self {
        Self {
            __Ownable__owner: Value::Address(alloy_primitives::Address::ZERO),
            community_insurance: Value::Default,
            reward_token: Value::Default,
            reward_rate: Value::uint(256u16, U256::ZERO),
            optimal_supply: Value::uint(256u16, U256::ZERO),
            last_update_time: Value::uint(256u16, U256::ZERO),
            reward_per_token_stored: Value::uint(256u16, U256::ZERO),
            user_reward_per_token_paid: mapping::value_mapping_default(),
            rewards: mapping::value_mapping_default(),
        }
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner_: Value,
        mut rewardToken_: Value,
        mut rewardRate_: Value,
        mut optimalSupply_: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        let mut initialOwner = owner_.clone();
        {
            let mut initialOwner = owner_.clone();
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
        self.reward_token = rewardToken_.clone();
        self.reward_rate = rewardRate_.clone();
        self.optimal_supply = optimalSupply_.clone();
        Ok(())
    }
    #[sig("setCommunityInsurance(address)")]
    pub fn set_community_insurance_53550(
        &mut self,
        ctx: &mut ExecCtx,
        mut communityInsurance_: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if !(comparison::ne(&communityInsurance_.clone(), &Value::ADDRESS_ZERO))
                        .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Invalid address".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::eq(
                        &cast::uint_to_address(&(self.community_insurance.clone()))?,
                        &Value::ADDRESS_ZERO,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Already set".to_string()).to_string_val(),
                        ));
                    };
                    self.community_insurance = communityInsurance_.clone();
                    {
                        let __emit_arg_0 = communityInsurance_.clone();
                        self.emit_community_insurance_set_65543(ctx, &__emit_arg_0)?;
                    }
                }
            }
        }
        Ok(())
    }
    #[sig("updateReward(address,uint256,uint256)")]
    pub fn update_reward_53578(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut userFree: Value,
        mut totalFree: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if !(comparison::eq(
            &ctx.msg_sender(),
            &cast::uint_to_address(&(self.community_insurance.clone()))?,
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("Only vault can update".to_string()).to_string_val(),
            ));
        };
        {
            let __arg_0 = account.clone();
            let __arg_1 = userFree.clone();
            let __arg_2 = totalFree.clone();
            self._update_reward_53665(ctx, __arg_0, __arg_1, __arg_2)?
        };
        Ok(())
    }
    pub fn _update_reward_53665(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut userFree: Value,
        mut totalFree: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        let mut denom: Value = if (comparison::lt(
            &totalFree.clone(),
            &self.optimal_supply.clone(),
            false,
        ))
        .is_true()
        {
            self.optimal_supply.clone()
        } else {
            totalFree.clone()
        };
        if (Value::Bool(
            (comparison::gt(
                &ctx.block_timestamp(),
                &self.last_update_time.clone(),
                false,
            ))
            .is_true()
                && (comparison::gt(&denom.clone(), &Value::parse_int(256u16, "0"), false))
                    .is_true(),
        ))
        .is_true()
        {
            let mut delta: Value = {
                let __l = ctx.block_timestamp();
                let __r = self.last_update_time.clone();
                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
            };
            self.reward_per_token_stored = {
                let __lhs = self.reward_per_token_stored.clone();
                let __rhs = {
                    let __l = {
                        let __l = {
                            let __l = delta.clone();
                            let __r = self.reward_rate.clone();
                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                        };
                        let __r = Value::parse_int(256u16, "1000000000000000000");
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = denom.clone();
                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                };
                arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
            };
        }
        self.last_update_time = ctx.block_timestamp();
        if (comparison::ne(&account.clone(), &Value::ADDRESS_ZERO)).is_true() {
            let mut earned: Value = {
                let __l = {
                    let __l = userFree.clone();
                    let __r = {
                        let __l = self.reward_per_token_stored.clone();
                        let __r = mapping::value_mapping_get(
                            &self.user_reward_per_token_paid.clone(),
                            &account.clone(),
                        );
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                };
                let __r = Value::parse_int(256u16, "1000000000000000000");
                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
            };
            {
                let __val = {
                    let __lhs = mapping::value_mapping_get(&self.rewards.clone(), &account.clone());
                    let __rhs = earned.clone();
                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(&mut self.rewards, &account.clone(), __val.clone());
            };
            {
                let __val = self.reward_per_token_stored.clone();
                mapping::value_mapping_set(
                    &mut self.user_reward_per_token_paid,
                    &account.clone(),
                    __val.clone(),
                );
            };
        }
        Ok(())
    }
    #[sig("setRewardRate(uint256)")]
    pub fn set_reward_rate_53693(
        &mut self,
        ctx: &mut ExecCtx,
        mut rate: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    {
                        let __arg_0 = Value::ADDRESS_ZERO;
                        let __arg_1 = Value::parse_int(256u16, "0");
                        let __arg_2 = {
                            let __target = (self.community_insurance.clone()).to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("freeSupply()"),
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
                        self._update_reward_53665(ctx, __arg_0, __arg_1, __arg_2)?
                    };
                    self.reward_rate = rate.clone();
                    {
                        let __emit_arg_0 = rate.clone();
                        self.emit_reward_rate_updated_65529(ctx, &__emit_arg_0)?;
                    }
                }
            }
        }
        Ok(())
    }
    #[sig("setOptimalSupply(uint256)")]
    pub fn set_optimal_supply_53721(
        &mut self,
        ctx: &mut ExecCtx,
        mut _optimalSupply: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    {
                        let __arg_0 = Value::ADDRESS_ZERO;
                        let __arg_1 = Value::parse_int(256u16, "0");
                        let __arg_2 = {
                            let __target = (self.community_insurance.clone()).to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("freeSupply()"),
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
                        self._update_reward_53665(ctx, __arg_0, __arg_1, __arg_2)?
                    };
                    self.optimal_supply = _optimalSupply.clone();
                    {
                        let __emit_arg_0 = _optimalSupply.clone();
                        self.emit_optimal_supply_updated_65533(ctx, &__emit_arg_0)?;
                    }
                }
            }
        }
        Ok(())
    }
    #[sig("claimReward()")]
    pub fn claim_reward_53793(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ctx.msg_sender();
            let __arg_1 = {
                let __target = (self.community_insurance.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("freeBalanceOf(address)"),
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
            };
            let __arg_2 = {
                let __target = (self.community_insurance.clone()).to_address();
                let __calldata =
                    abi::abi_encode_with_selector(abi::function_selector("freeSupply()"), &[]);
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
            self._update_reward_53665(ctx, __arg_0, __arg_1, __arg_2)?
        };
        let mut totalOwed: Value =
            mapping::value_mapping_get(&self.rewards.clone(), &ctx.msg_sender());
        if (comparison::gt(&totalOwed.clone(), &Value::parse_int(256u16, "0"), false)).is_true() {
            let mut available: Value = {
                let __target = (self.reward_token.clone()).to_address();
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
                        vec![abi::parse_abi_type("uint256").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            };
            let mut payout: Value =
                if (comparison::le(&totalOwed.clone(), &available.clone(), false)).is_true() {
                    totalOwed.clone()
                } else {
                    available.clone()
                };
            {
                let __val = {
                    let __l = totalOwed.clone();
                    let __r = payout.clone();
                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                };
                mapping::value_mapping_set(&mut self.rewards, &ctx.msg_sender(), __val.clone());
            };
            {
                let __arg_0 = self.reward_token.clone();
                let __arg_1 = ctx.msg_sender();
                let __arg_2 = payout.clone();
                SafeERC20::safe_transfer_41864(ctx, __arg_0, __arg_1, __arg_2)?
            };
            {
                let __emit_arg_0 = ctx.msg_sender();
                let __emit_arg_1 = payout.clone();
                self.emit_reward_paid_65539(ctx, &__emit_arg_0, &__emit_arg_1)?;
            }
        }
        Ok(())
    }
    #[sig("fund(uint256)")]
    pub fn fund_53812(&mut self, ctx: &mut ExecCtx, mut amount: Value) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = self.reward_token.clone();
            let __arg_1 = ctx.msg_sender();
            let __arg_2 = cast::uint_to_address(&(Value::Address(ctx.this)))?;
            let __arg_3 = amount.clone();
            SafeERC20::safe_transfer_from_41895(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("communityInsurance()")]
    pub fn community_insurance_65458(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_community_insurance());
        Ok(Value::Default)
    }
    #[sig("rewardToken()")]
    pub fn reward_token_65464(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_reward_token());
        Ok(Value::Default)
    }
    #[sig("rewardRate()")]
    pub fn reward_rate_65469(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_reward_rate());
        Ok(Value::Default)
    }
    #[sig("optimalSupply()")]
    pub fn optimal_supply_65474(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_optimal_supply());
        Ok(Value::Default)
    }
    #[sig("lastUpdateTime()")]
    pub fn last_update_time_65479(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_last_update_time());
        Ok(Value::Default)
    }
    #[sig("rewardPerTokenStored()")]
    pub fn reward_per_token_stored_65484(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_reward_per_token_stored());
        Ok(Value::Default)
    }
    #[sig("userRewardPerTokenPaid(address)")]
    pub fn user_reward_per_token_paid_65491(
        &mut self,
        ctx: &mut ExecCtx,
        mut user: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_user_reward_per_token_paid(user));
        Ok(Value::Default)
    }
    #[sig("rewards(address)")]
    pub fn rewards_65498(&mut self, ctx: &mut ExecCtx, mut user: Value) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_rewards(user));
        Ok(Value::Default)
    }
    pub fn __IRewardDistributor_update_reward_65507(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut userFree: Value,
        mut totalFree: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "updateReward"
        )));
        Ok(())
    }
    pub fn __IRewardDistributor_set_reward_rate_65512(
        &mut self,
        ctx: &mut ExecCtx,
        mut rate: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setRewardRate"
        )));
        Ok(())
    }
    pub fn __IRewardDistributor_set_optimal_supply_65517(
        &mut self,
        ctx: &mut ExecCtx,
        mut _optimalSupply: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setOptimalSupply"
        )));
        Ok(())
    }
    pub fn __IRewardDistributor_claim_reward_65520(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "claimReward")));
        Ok(())
    }
    pub fn __IRewardDistributor_fund_65525(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "fund")));
        Ok(())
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
    pub fn emit_reward_rate_updated_65529(
        &self,
        ctx: &mut ExecCtx,
        newRate: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "RewardRateUpdated",
            "",
            &[],
            &[("newRate", newRate.clone())],
        )
    }
    pub fn emit_optimal_supply_updated_65533(
        &self,
        ctx: &mut ExecCtx,
        newOptimalSupply: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "OptimalSupplyUpdated",
            "",
            &[],
            &[("newOptimalSupply", newOptimalSupply.clone())],
        )
    }
    pub fn emit_reward_paid_65539(
        &self,
        ctx: &mut ExecCtx,
        user: &Value,
        reward: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "RewardPaid",
            "",
            &[("user", user.clone())],
            &[("reward", reward.clone())],
        )
    }
    pub fn emit_community_insurance_set_65543(
        &self,
        ctx: &mut ExecCtx,
        newCommunityInsurance: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "CommunityInsuranceSet",
            "",
            &[("newCommunityInsurance", newCommunityInsurance.clone())],
            &[],
        )
    }
    pub fn emit_log_uint_65549(
        &self,
        ctx: &mut ExecCtx,
        who: &Value,
        value: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "logUint",
            "",
            &[],
            &[("who", who.clone()), ("value", value.clone())],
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
    #[sig("communityInsurance()")]
    pub fn __get_community_insurance(&self) -> Value {
        self.community_insurance.clone()
    }
    #[getter]
    #[sig("rewardToken()")]
    pub fn __get_reward_token(&self) -> Value {
        self.reward_token.clone()
    }
    #[getter]
    #[sig("rewardRate()")]
    pub fn __get_reward_rate(&self) -> Value {
        self.reward_rate.clone()
    }
    #[getter]
    #[sig("optimalSupply()")]
    pub fn __get_optimal_supply(&self) -> Value {
        self.optimal_supply.clone()
    }
    #[getter]
    #[sig("lastUpdateTime()")]
    pub fn __get_last_update_time(&self) -> Value {
        self.last_update_time.clone()
    }
    #[getter]
    #[sig("rewardPerTokenStored()")]
    pub fn __get_reward_per_token_stored(&self) -> Value {
        self.reward_per_token_stored.clone()
    }
    #[getter]
    #[sig("userRewardPerTokenPaid(address)")]
    pub fn __get_user_reward_per_token_paid(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.user_reward_per_token_paid.clone(), &__key0)
    }
    #[getter]
    #[sig("rewards(address)")]
    pub fn __get_rewards(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.rewards.clone(), &__key0)
    }
}
pub struct RewardDistributorApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for RewardDistributorApi {
    type Handler = RewardDistributor;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
        self.addr
    }
}
impl RewardDistributorApi {
    pub fn set_community_insurance(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "setCommunityInsurance(address)")
                .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn update_reward(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
        p2: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "updateReward(address,uint256,uint256)",
        )
        .args(vec![p0.into_value(), p1.into_value(), p2.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn set_reward_rate(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "setRewardRate(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn set_optimal_supply(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "setOptimalSupply(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn claim_reward(&self) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "claimReward()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn fund(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "fund(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn community_insurance(
        &self,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "communityInsurance()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn reward_token(
        &self,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "rewardToken()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn reward_rate(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "rewardRate()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn optimal_supply(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "optimalSupply()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn last_update_time(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "lastUpdateTime()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn reward_per_token_stored(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "rewardPerTokenStored()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn user_reward_per_token_paid(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "userRewardPerTokenPaid(address)")
                .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn rewards(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "rewards(address)")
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
}
