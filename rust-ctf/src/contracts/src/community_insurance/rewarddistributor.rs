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
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut initialOwner = owner_.clone();
        {
            let mut initialOwner = owner_.clone();
            {
                if (comparison::eq(
                    &initialOwner.clone(),
                    &cast::uint_to_address(
                        &(Value::int(256u16, {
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
                        })),
                    )?,
                ))
                .is_true()
                {
                    return Err(abi::encode_custom_error(
                        "OwnableInvalidOwner",
                        &[cast::uint_to_address(
                            &(Value::int(256u16, {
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
                            })),
                        )?],
                    ));
                }
                {
                    let __arg_0 = initialOwner.clone();
                    self._transfer_ownership_40064(ctx, __arg_0)?
                };
            }
        }
        {
            self.reward_token = rewardToken_.clone();
            self.reward_rate = rewardRate_.clone();
            self.optimal_supply = optimalSupply_.clone();
        }
        Ok(())
    }
    pub fn set_community_insurance_53550(
        &mut self,
        ctx: &mut ExecCtx,
        mut communityInsurance_: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if !(comparison::ne(
                        &communityInsurance_.clone(),
                        &cast::uint_to_address(
                            &(Value::int(256u16, {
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
                            })),
                        )?,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Invalid address".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::eq(
                        &cast::uint_to_address(&(self.community_insurance.clone()))?,
                        &cast::uint_to_address(
                            &(Value::int(256u16, {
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
                            })),
                        )?,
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
    pub fn update_reward_53578(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut userFree: Value,
        mut totalFree: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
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
        }
        Ok(())
    }
    pub fn _update_reward_53665(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut userFree: Value,
        mut totalFree: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut denom: Value =
                if (comparison::lt(&totalFree.clone(), &self.optimal_supply.clone(), false))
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
                    && (comparison::gt(
                        &denom.clone(),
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
                            let __r = Value::int(256u16, {
                                let __s: &str = "1000000000000000000";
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
                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                        };
                        let __r = denom.clone();
                        arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                };
            }
            self.last_update_time = ctx.block_timestamp();
            if (comparison::ne(
                &account.clone(),
                &cast::uint_to_address(
                    &(Value::int(256u16, {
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
                    })),
                )?,
            ))
            .is_true()
            {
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
                    let __r = Value::int(256u16, {
                        let __s: &str = "1000000000000000000";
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
                {
                    let __val = {
                        let __lhs =
                            mapping::value_mapping_get(&self.rewards.clone(), &account.clone());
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
        }
        Ok(())
    }
    pub fn set_reward_rate_53693(
        &mut self,
        ctx: &mut ExecCtx,
        mut rate: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    {
                        let __arg_0 = cast::uint_to_address(
                            &(Value::int(256u16, {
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
                            })),
                        )?;
                        let __arg_1 = Value::int(256u16, {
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
    pub fn set_optimal_supply_53721(
        &mut self,
        ctx: &mut ExecCtx,
        mut _optimalSupply: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    {
                        let __arg_0 = cast::uint_to_address(
                            &(Value::int(256u16, {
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
                            })),
                        )?;
                        let __arg_1 = Value::int(256u16, {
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
    pub fn claim_reward_53793(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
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
            if (comparison::gt(
                &totalOwed.clone(),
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
        }
        Ok(())
    }
    pub fn fund_53812(&mut self, ctx: &mut ExecCtx, mut amount: Value) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = self.reward_token.clone();
                let __arg_1 = ctx.msg_sender();
                let __arg_2 = cast::uint_to_address(&(Value::Address(ctx.this)))?;
                let __arg_3 = amount.clone();
                SafeERC20::safe_transfer_from_41895(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn community_insurance_65458(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_community_insurance());
        Ok(Value::Default)
    }
    pub fn reward_token_65464(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_reward_token());
        Ok(Value::Default)
    }
    pub fn reward_rate_65469(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_reward_rate());
        Ok(Value::Default)
    }
    pub fn optimal_supply_65474(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_optimal_supply());
        Ok(Value::Default)
    }
    pub fn last_update_time_65479(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_last_update_time());
        Ok(Value::Default)
    }
    pub fn reward_per_token_stored_65484(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_reward_per_token_stored());
        Ok(Value::Default)
    }
    pub fn user_reward_per_token_paid_65491(
        &mut self,
        ctx: &mut ExecCtx,
        mut user: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_user_reward_per_token_paid(user));
        Ok(Value::Default)
    }
    pub fn rewards_65498(&mut self, ctx: &mut ExecCtx, mut user: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
    pub fn owner_39985(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(self.__Ownable__owner.clone());
        }
        Ok(Value::Default)
    }
    pub fn _check_owner_40002(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::ne(&{ self.owner_39985(ctx)? }, &{
                self._msg_sender_44295(ctx)?
            }))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "OwnableUnauthorizedAccount",
                    &[{ self._msg_sender_44295(ctx)? }],
                ));
            }
        }
        Ok(())
    }
    pub fn renounce_ownership_40016(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    {
                        let __arg_0 = cast::uint_to_address(
                            &(Value::int(256u16, {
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
                            })),
                        )?;
                        self._transfer_ownership_40064(ctx, __arg_0)?
                    };
                }
            }
        }
        Ok(())
    }
    pub fn transfer_ownership_40044(
        &mut self,
        ctx: &mut ExecCtx,
        mut newOwner: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if (comparison::eq(
                        &newOwner.clone(),
                        &cast::uint_to_address(
                            &(Value::int(256u16, {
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
                            })),
                        )?,
                    ))
                    .is_true()
                    {
                        return Err(abi::encode_custom_error(
                            "OwnableInvalidOwner",
                            &[cast::uint_to_address(
                                &(Value::int(256u16, {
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
                                })),
                            )?],
                        ));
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
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut oldOwner: Value = self.__Ownable__owner.clone();
            self.__Ownable__owner = newOwner.clone();
            {
                let __emit_arg_0 = oldOwner.clone();
                let __emit_arg_1 = newOwner.clone();
                self.emit_ownership_transferred_39942(ctx, &__emit_arg_0, &__emit_arg_1)?;
            }
        }
        Ok(())
    }
    pub fn _msg_sender_44295(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(ctx.msg_sender());
        }
        Ok(Value::Default)
    }
    pub fn _msg_data_44304(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(Value::Bytes(ctx.msg.data.clone()));
        }
        Ok(Value::Default)
    }
    pub fn _context_suffix_length_44312(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
    pub fn __get_community_insurance(&self) -> Value {
        self.community_insurance.clone()
    }
    pub fn __get_reward_token(&self) -> Value {
        self.reward_token.clone()
    }
    pub fn __get_reward_rate(&self) -> Value {
        self.reward_rate.clone()
    }
    pub fn __get_optimal_supply(&self) -> Value {
        self.optimal_supply.clone()
    }
    pub fn __get_last_update_time(&self) -> Value {
        self.last_update_time.clone()
    }
    pub fn __get_reward_per_token_stored(&self) -> Value {
        self.reward_per_token_stored.clone()
    }
    pub fn __get_user_reward_per_token_paid(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.user_reward_per_token_paid.clone(), &__key0)
    }
    pub fn __get_rewards(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.rewards.clone(), &__key0)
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
            [240u8, 49u8, 254u8, 34u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.set_community_insurance_53550(ctx, __p0)?;
                Ok(vec![])
            }
            [8u8, 167u8, 37u8, 95u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Uint(256u16),
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                self.update_reward_53578(ctx, __p0, __p1, __p2)?;
                Ok(vec![])
            }
            [158u8, 68u8, 127u8, 198u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.set_reward_rate_53693(ctx, __p0)?;
                Ok(vec![])
            }
            [107u8, 10u8, 180u8, 80u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.set_optimal_supply_53721(ctx, __p0)?;
                Ok(vec![])
            }
            [184u8, 138u8, 128u8, 47u8] => {
                self.claim_reward_53793(ctx)?;
                Ok(vec![])
            }
            [202u8, 29u8, 32u8, 157u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.fund_53812(ctx, __p0)?;
                Ok(vec![])
            }
            [213u8, 75u8, 239u8, 192u8] => {
                let __result = self.__get_community_insurance();
                Ok(abi::abi_encode_return(&__result))
            }
            [247u8, 198u8, 24u8, 193u8] => {
                let __result = self.__get_reward_token();
                Ok(abi::abi_encode_return(&__result))
            }
            [123u8, 10u8, 71u8, 238u8] => {
                let __result = self.__get_reward_rate();
                Ok(abi::abi_encode_return(&__result))
            }
            [200u8, 105u8, 248u8, 253u8] => {
                let __result = self.__get_optimal_supply();
                Ok(abi::abi_encode_return(&__result))
            }
            [200u8, 243u8, 60u8, 145u8] => {
                let __result = self.__get_last_update_time();
                Ok(abi::abi_encode_return(&__result))
            }
            [223u8, 19u8, 109u8, 101u8] => {
                let __result = self.__get_reward_per_token_stored();
                Ok(abi::abi_encode_return(&__result))
            }
            [139u8, 135u8, 99u8, 71u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_user_reward_per_token_paid(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [7u8, 0u8, 3u8, 125u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_rewards(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [141u8, 165u8, 203u8, 91u8] => {
                let __result = self.owner_39985(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [113u8, 80u8, 24u8, 166u8] => {
                self.renounce_ownership_40016(ctx)?;
                Ok(vec![])
            }
            [242u8, 253u8, 227u8, 139u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.transfer_ownership_40044(ctx, __p0)?;
                Ok(vec![])
            }
            _ => Err(Revert::error("unknown selector")),
        }
    }
}
impl calls::CallHandler for RewardDistributor {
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
impl recon_transpile::dsl::Constructable for RewardDistributor {
    fn construct(&mut self, ctx: &mut ExecCtx, args: Vec<Value>) -> EngineResult<()> {
        self.__constructor(
            ctx,
            args[0].clone(),
            args[1].clone(),
            args[2].clone(),
            args[3].clone(),
        )
    }
}
impl Default for RewardDistributor {
    fn default() -> Self {
        Self::new()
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
                .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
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
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn set_reward_rate(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "setRewardRate(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn set_optimal_supply(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "setOptimalSupply(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn claim_reward(&self) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "claimReward()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn fund(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "fund(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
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
                .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn rewards(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "rewards(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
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
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
}
