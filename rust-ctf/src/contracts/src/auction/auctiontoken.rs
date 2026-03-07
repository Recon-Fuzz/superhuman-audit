use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: erc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: access :: ownable :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: math :: math :: * ; pub use crate :: contracts :: src :: auction :: auctionvault :: * ; pub use crate :: contracts :: src :: interfaces :: iauctiontoken :: * ; pub use crate :: contracts :: src :: interfaces :: iauctionmanager :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; use crate :: contracts :: src :: interfaces :: iauctionvault :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: draft_ierc6093 :: * ;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct AuctionToken {
    pub __ERC20__balances: Value,
    pub __ERC20__allowances: Value,
    pub __ERC20__total_supply: Value,
    pub __ERC20__name: Value,
    pub __ERC20__symbol: Value,
    pub __Ownable__owner: Value,
    pub underlying: Value,
    pub vault: Value,
    pub auction_manager: Value,
}
#[rt_contract(skip_api)]
impl AuctionToken {
    pub fn new() -> Self {
        Self {
            __ERC20__balances: mapping::value_mapping_default(),
            __ERC20__allowances: mapping::value_mapping_default(),
            __ERC20__total_supply: Value::uint(256u16, U256::ZERO),
            __ERC20__name: Value::String(String::new()),
            __ERC20__symbol: Value::String(String::new()),
            __Ownable__owner: Value::Address(alloy_primitives::Address::ZERO),
            underlying: Value::Default,
            vault: Value::Default,
            auction_manager: Value::Default,
        }
    }
    pub fn BASE() -> Value {
        (|| -> EngineResult<Value> { Ok(Value::parse_int(256u16, "1000000000000000000")) })()
            .expect("constant evaluation failed")
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut name_: Value,
        mut symbol_: Value,
        mut _underlying: Value,
        mut _vault: Value,
        mut _auctionManager: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        let mut initialOwner = ctx.msg_sender();
        let mut name_ = name_.clone();
        let mut symbol_ = symbol_.clone();
        {
            let mut name_ = name_.clone();
            let mut symbol_ = symbol_.clone();
            {
                self.__ERC20__name = name_.clone();
                self.__ERC20__symbol = symbol_.clone();
            }
        }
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
        self.underlying = _underlying.clone();
        self.vault = _vault.clone();
        self.auction_manager = _auctionManager.clone();
        Ok(())
    }
    #[sig("currentScalingFactor()")]
    pub fn current_scaling_factor_51547(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut totalInternal: Value = { self.total_supply_40550(ctx)? };
        if (comparison::eq(&totalInternal.clone(), &Value::parse_int(256u16, "0"))).is_true() {
            return Ok(Self::BASE());
        }
        let mut totalUnderlying: Value = {
            let __target = (self.vault.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("getTotalUnderlying(address)"),
                &[self.underlying.clone()],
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
        return Ok({
            let __arg_0 = totalUnderlying.clone();
            let __arg_1 = Self::BASE();
            let __arg_2 = totalInternal.clone();
            let __arg_3 = Value::Enum(Math::Rounding::Floor);
            Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        });
        Ok(Value::Default)
    }
    #[sig("balanceOf(address)")]
    pub fn balance_of_51573(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut internalBalance: Value = self.__ERC20_balance_of_40563(ctx, account.clone())?;
        return Ok({
            let __l = {
                let __l = internalBalance.clone();
                let __r = { self.current_scaling_factor_51547(ctx)? };
                arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
            };
            let __r = Self::BASE();
            arithmetic::div(ctx, &__l, &__r, 256u16, false)?
        });
        Ok(Value::Default)
    }
    #[sig("mint(address,uint256)")]
    pub fn mint_51605(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut externalAmount: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    let mut factor: Value = { self.current_scaling_factor_51547(ctx)? };
                    let mut internalAmount: Value = {
                        let __arg_0 = externalAmount.clone();
                        let __arg_1 = Self::BASE();
                        let __arg_2 = factor.clone();
                        let __arg_3 = Value::Enum(Math::Rounding::Floor);
                        Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                    };
                    {
                        let __arg_0 = to.clone();
                        let __arg_1 = internalAmount.clone();
                        self._mint_40817(ctx, __arg_0, __arg_1)?
                    };
                }
            }
        }
        Ok(())
    }
    #[sig("burn(address,uint256)")]
    pub fn burn_51637(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut externalAmount: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    let mut factor: Value = { self.current_scaling_factor_51547(ctx)? };
                    let mut internalAmount: Value = {
                        let __arg_0 = externalAmount.clone();
                        let __arg_1 = Self::BASE();
                        let __arg_2 = factor.clone();
                        let __arg_3 = Value::Enum(Math::Rounding::Ceil);
                        Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                    };
                    {
                        let __arg_0 = from.clone();
                        let __arg_1 = internalAmount.clone();
                        self._burn_40850(ctx, __arg_0, __arg_1)?
                    };
                }
            }
        }
        Ok(())
    }
    #[sig("transfer(address,uint256)")]
    pub fn transfer_51701(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut externalAmount: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut factor: Value = { self.current_scaling_factor_51547(ctx)? };
        let mut internalAmount: Value = {
            let __arg_0 = externalAmount.clone();
            let __arg_1 = Self::BASE();
            let __arg_2 = factor.clone();
            let __arg_3 = Value::Enum(Math::Rounding::Ceil);
            Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        let mut senderExternalBalance: Value = {
            let __arg_0 = { self._msg_sender_44295(ctx)? };
            self.balance_of_51573(ctx, __arg_0)?
        };
        let mut locked: Value = {
            let __target = (self.auction_manager.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("lockedTokens(address,address)"),
                &[{ self._msg_sender_44295(ctx)? }, self.underlying.clone()],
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
        if !(comparison::ge(
            &senderExternalBalance.clone(),
            &{
                let __l = locked.clone();
                let __r = externalAmount.clone();
                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
            },
            false,
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String(
                    "Transfer would reduce available balance below locked tokens".to_string(),
                )
                .to_string_val(),
            ));
        };
        {
            let __arg_0 = { self._msg_sender_44295(ctx)? };
            let __arg_1 = to.clone();
            let __arg_2 = internalAmount.clone();
            self._transfer_40707(ctx, __arg_0, __arg_1, __arg_2)?
        };
        return Ok(Value::Bool(true));
        Ok(Value::Default)
    }
    #[sig("transferFrom(address,address,uint256)")]
    pub fn transfer_from_51777(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut externalAmount: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut factor: Value = { self.current_scaling_factor_51547(ctx)? };
        let mut internalAmount: Value = {
            let __arg_0 = externalAmount.clone();
            let __arg_1 = Self::BASE();
            let __arg_2 = factor.clone();
            let __arg_3 = Value::Enum(Math::Rounding::Ceil);
            Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        let mut senderExternalBalance: Value = {
            let __arg_0 = from.clone();
            self.balance_of_51573(ctx, __arg_0)?
        };
        let mut locked: Value = {
            let __target = (self.auction_manager.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("lockedTokens(address,address)"),
                &[from.clone(), self.underlying.clone()],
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
        if !(comparison::ge(
            &senderExternalBalance.clone(),
            &{
                let __l = locked.clone();
                let __r = externalAmount.clone();
                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
            },
            false,
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String(
                    "Transfer would reduce available balance below locked tokens".to_string(),
                )
                .to_string_val(),
            ));
        };
        if (comparison::ne(&{ self.owner_39985(ctx)? }, &{
            self._msg_sender_44295(ctx)?
        }))
        .is_true()
        {
            {
                let __arg_0 = from.clone();
                let __arg_1 = { self._msg_sender_44295(ctx)? };
                let __arg_2 = internalAmount.clone();
                self._spend_allowance_40976(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        {
            let __arg_0 = from.clone();
            let __arg_1 = to.clone();
            let __arg_2 = internalAmount.clone();
            self._transfer_40707(ctx, __arg_0, __arg_1, __arg_2)?
        };
        return Ok(Value::Bool(true));
        Ok(Value::Default)
    }
    #[sig("BASE()")]
    pub fn base_63289(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_base());
        Ok(Value::Default)
    }
    #[sig("underlying()")]
    pub fn underlying_63295(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_underlying());
        Ok(Value::Default)
    }
    #[sig("vault()")]
    pub fn vault_63301(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_vault());
        Ok(Value::Default)
    }
    #[sig("auctionManager()")]
    pub fn auction_manager_63307(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_auction_manager());
        Ok(Value::Default)
    }
    pub fn __IAuctionToken_current_scaling_factor_63312(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "currentScalingFactor"
        )));
    }
    pub fn __IAuctionToken_mint_63319(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut externalAmount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "mint")));
        Ok(())
    }
    pub fn __IAuctionToken_burn_63326(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut externalAmount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "burn")));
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
    #[sig("name()")]
    pub fn name_40523(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(self.__ERC20__name.clone());
        Ok(Value::Default)
    }
    #[sig("symbol()")]
    pub fn symbol_40532(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(self.__ERC20__symbol.clone());
        Ok(Value::Default)
    }
    #[sig("decimals()")]
    pub fn decimals_40541(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(Value::parse_int(256u16, "18"));
        Ok(Value::Default)
    }
    #[sig("totalSupply()")]
    pub fn total_supply_40550(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(self.__ERC20__total_supply.clone());
        Ok(Value::Default)
    }
    pub fn __ERC20_balance_of_40563(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(mapping::value_mapping_get(
                &self.__ERC20__balances.clone(),
                &account.clone(),
            ));
        }
    }
    pub fn __ERC20_transfer_40587(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut owner: Value = { self._msg_sender_44295(ctx)? };
            {
                let __arg_0 = owner.clone();
                let __arg_1 = to.clone();
                let __arg_2 = value.clone();
                self._transfer_40707(ctx, __arg_0, __arg_1, __arg_2)?
            };
            return Ok(Value::Bool(true));
        }
    }
    #[sig("allowance(address,address)")]
    pub fn allowance_40604(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(mapping::value_mapping_get(
            &mapping::value_mapping_get(&self.__ERC20__allowances.clone(), &owner.clone()),
            &spender.clone(),
        ));
        Ok(Value::Default)
    }
    #[sig("approve(address,uint256)")]
    pub fn approve_40628(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut owner: Value = { self._msg_sender_44295(ctx)? };
        {
            let __arg_0 = owner.clone();
            let __arg_1 = spender.clone();
            let __arg_2 = value.clone();
            self._approve_40868(ctx, __arg_0, __arg_1, __arg_2)?
        };
        return Ok(Value::Bool(true));
        Ok(Value::Default)
    }
    pub fn __ERC20_transfer_from_40660(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut spender: Value = { self._msg_sender_44295(ctx)? };
            {
                let __arg_0 = from.clone();
                let __arg_1 = spender.clone();
                let __arg_2 = value.clone();
                self._spend_allowance_40976(ctx, __arg_0, __arg_1, __arg_2)?
            };
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = value.clone();
                self._transfer_40707(ctx, __arg_0, __arg_1, __arg_2)?
            };
            return Ok(Value::Bool(true));
        }
    }
    pub fn _transfer_40707(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::eq(&from.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC20InvalidSender", Value::ADDRESS_ZERO);
        }
        if (comparison::eq(&to.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC20InvalidReceiver", Value::ADDRESS_ZERO);
        }
        {
            let __arg_0 = from.clone();
            let __arg_1 = to.clone();
            let __arg_2 = value.clone();
            self._update_40784(ctx, __arg_0, __arg_1, __arg_2)?
        };
        Ok(())
    }
    pub fn _update_40784(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::eq(&from.clone(), &Value::ADDRESS_ZERO)).is_true() {
            self.__ERC20__total_supply = {
                let __lhs = self.__ERC20__total_supply.clone();
                let __rhs = value.clone();
                arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
            };
        } else {
            let mut fromBalance: Value =
                mapping::value_mapping_get(&self.__ERC20__balances.clone(), &from.clone());
            if (comparison::lt(&fromBalance.clone(), &value.clone(), false)).is_true() {
                revert!(
                    "ERC20InsufficientBalance",
                    from.clone(),
                    fromBalance.clone(),
                    value.clone()
                );
            }
            unchecked!(ctx, {
                {
                    let __val = {
                        let __l = fromBalance.clone();
                        let __r = value.clone();
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    mapping::value_mapping_set(
                        &mut self.__ERC20__balances,
                        &from.clone(),
                        __val.clone(),
                    );
                };
            });
        }
        if (comparison::eq(&to.clone(), &Value::ADDRESS_ZERO)).is_true() {
            unchecked!(ctx, {
                self.__ERC20__total_supply = {
                    let __lhs = self.__ERC20__total_supply.clone();
                    let __rhs = value.clone();
                    arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                };
            });
        } else {
            unchecked!(ctx, {
                {
                    let __val = {
                        let __lhs = mapping::value_mapping_get(
                            &self.__ERC20__balances.clone(),
                            &to.clone(),
                        );
                        let __rhs = value.clone();
                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    mapping::value_mapping_set(
                        &mut self.__ERC20__balances,
                        &to.clone(),
                        __val.clone(),
                    );
                };
            });
        }
        {
            let __emit_arg_0 = from.clone();
            let __emit_arg_1 = to.clone();
            let __emit_arg_2 = value.clone();
            self.emit_transfer_40989(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
        }
        Ok(())
    }
    pub fn _mint_40817(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::eq(&account.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC20InvalidReceiver", Value::ADDRESS_ZERO);
        }
        {
            let __arg_0 = Value::ADDRESS_ZERO;
            let __arg_1 = account.clone();
            let __arg_2 = value.clone();
            self._update_40784(ctx, __arg_0, __arg_1, __arg_2)?
        };
        Ok(())
    }
    pub fn _burn_40850(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::eq(&account.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC20InvalidSender", Value::ADDRESS_ZERO);
        }
        {
            let __arg_0 = account.clone();
            let __arg_1 = Value::ADDRESS_ZERO;
            let __arg_2 = value.clone();
            self._update_40784(ctx, __arg_0, __arg_1, __arg_2)?
        };
        Ok(())
    }
    pub fn _approve_40868(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = owner.clone();
            let __arg_1 = spender.clone();
            let __arg_2 = value.clone();
            let __arg_3 = Value::Bool(true);
            self._approve_40928(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    pub fn _approve_40928(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut value: Value,
        mut emitEvent: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::eq(&owner.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC20InvalidApprover", Value::ADDRESS_ZERO);
        }
        if (comparison::eq(&spender.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC20InvalidSpender", Value::ADDRESS_ZERO);
        }
        {
            let __k0_0 = owner.clone();
            let __k1_1 = spender.clone();
            let mut __t0_2 = mapping::value_mapping_get(&self.__ERC20__allowances.clone(), &__k0_0);
            let __val = value.clone();
            mapping::value_mapping_set(&mut __t0_2, &__k1_1, __val.clone());
            mapping::value_mapping_set(&mut self.__ERC20__allowances, &__k0_0, __t0_2);
        };
        if (emitEvent.clone()).is_true() {
            {
                let __emit_arg_0 = owner.clone();
                let __emit_arg_1 = spender.clone();
                let __emit_arg_2 = value.clone();
                self.emit_approval_40998(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
            }
        }
        Ok(())
    }
    pub fn _spend_allowance_40976(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        let mut currentAllowance: Value = {
            let __arg_0 = owner.clone();
            let __arg_1 = spender.clone();
            self.allowance_40604(ctx, __arg_0, __arg_1)?
        };
        if (comparison::lt(
            &currentAllowance.clone(),
            &Value::uint(256, U256::MAX),
            false,
        ))
        .is_true()
        {
            if (comparison::lt(&currentAllowance.clone(), &value.clone(), false)).is_true() {
                revert!(
                    "ERC20InsufficientAllowance",
                    spender.clone(),
                    currentAllowance.clone(),
                    value.clone()
                );
            }
            unchecked!(ctx, {
                {
                    let __arg_0 = owner.clone();
                    let __arg_1 = spender.clone();
                    let __arg_2 = {
                        let __l = currentAllowance.clone();
                        let __r = value.clone();
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __arg_3 = Value::Bool(false);
                    self._approve_40928(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                };
            });
        }
        Ok(())
    }
    pub fn __IERC20Metadata_name_41802(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "name")));
    }
    pub fn __IERC20Metadata_symbol_41808(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "symbol")));
    }
    pub fn __IERC20Metadata_decimals_41814(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "decimals")));
    }
    pub fn __IERC20_total_supply_41004(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "totalSupply")));
    }
    pub fn __IERC20_balance_of_41012(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "balanceOf")));
    }
    pub fn __IERC20_transfer_41022(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "transfer")));
    }
    pub fn __IERC20_allowance_41032(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "allowance")));
    }
    pub fn __IERC20_approve_41042(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "approve")));
    }
    pub fn __IERC20_transfer_from_41054(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFrom"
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
    pub fn ERROR_ERC20INSUFFICIENTBALANCE() -> [u8; 4] {
        abi::function_selector("ERC20InsufficientBalance(address,uint256,uint256)")
    }
    pub fn ERROR_ERC20INVALIDSENDER() -> [u8; 4] {
        abi::function_selector("ERC20InvalidSender(address)")
    }
    pub fn ERROR_ERC20INVALIDRECEIVER() -> [u8; 4] {
        abi::function_selector("ERC20InvalidReceiver(address)")
    }
    pub fn ERROR_ERC20INSUFFICIENTALLOWANCE() -> [u8; 4] {
        abi::function_selector("ERC20InsufficientAllowance(address,uint256,uint256)")
    }
    pub fn ERROR_ERC20INVALIDAPPROVER() -> [u8; 4] {
        abi::function_selector("ERC20InvalidApprover(address)")
    }
    pub fn ERROR_ERC20INVALIDSPENDER() -> [u8; 4] {
        abi::function_selector("ERC20InvalidSpender(address)")
    }
    pub fn emit_transfer_40989(
        &self,
        ctx: &mut ExecCtx,
        from: &Value,
        to: &Value,
        value: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Transfer",
            "",
            &[("from", from.clone()), ("to", to.clone())],
            &[("value", value.clone())],
        )
    }
    pub fn emit_approval_40998(
        &self,
        ctx: &mut ExecCtx,
        owner: &Value,
        spender: &Value,
        value: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Approval",
            "",
            &[("owner", owner.clone()), ("spender", spender.clone())],
            &[("value", value.clone())],
        )
    }
    #[getter]
    #[sig("BASE()")]
    pub fn __get_base(&self) -> Value {
        Self::BASE()
    }
    #[getter]
    #[sig("underlying()")]
    pub fn __get_underlying(&self) -> Value {
        self.underlying.clone()
    }
    #[getter]
    #[sig("vault()")]
    pub fn __get_vault(&self) -> Value {
        self.vault.clone()
    }
    #[getter]
    #[sig("auctionManager()")]
    pub fn __get_auction_manager(&self) -> Value {
        self.auction_manager.clone()
    }
}
pub struct AuctionTokenApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for AuctionTokenApi {
    type Handler = AuctionToken;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
        self.addr
    }
}
impl AuctionTokenApi {
    pub fn current_scaling_factor(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "currentScalingFactor()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn balance_of(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "balanceOf(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn mint(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "mint(address,uint256)")
            .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn burn(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "burn(address,uint256)")
            .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "transfer(address,uint256)")
            .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer_from(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
        p2: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "transferFrom(address,address,uint256)",
        )
        .args(vec![p0.into_value(), p1.into_value(), p2.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn base(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "BASE()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn underlying(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "underlying()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn vault(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "vault()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn auction_manager(
        &self,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "auctionManager()");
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
    pub fn name(&self) -> recon_transpile::dsl::TypedCallBuilder<String> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "name()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn symbol(&self) -> recon_transpile::dsl::TypedCallBuilder<String> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "symbol()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn decimals(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "decimals()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn total_supply(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "totalSupply()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn allowance(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "allowance(address,address)")
            .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn approve(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "approve(address,uint256)")
            .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
}
