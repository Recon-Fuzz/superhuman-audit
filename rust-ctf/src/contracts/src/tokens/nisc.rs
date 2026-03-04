use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: erc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: access :: ownable :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: draft_ierc6093 :: * ;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct NISC {
    pub __ERC20__balances: Value,
    pub __ERC20__allowances: Value,
    pub __ERC20__total_supply: Value,
    pub __ERC20__name: Value,
    pub __ERC20__symbol: Value,
    pub __Ownable__owner: Value,
}
impl NISC {
    pub fn new() -> Self {
        Self {
            __ERC20__balances: mapping::value_mapping_default(),
            __ERC20__allowances: mapping::value_mapping_default(),
            __ERC20__total_supply: Value::uint(256u16, U256::ZERO),
            __ERC20__name: Value::String(String::new()),
            __ERC20__symbol: Value::String(String::new()),
            __Ownable__owner: Value::Address(Address::ZERO),
        }
    }
    pub fn __constructor(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        {
            let mut name_ = Value::String("New International Stable Currency".to_string());
            let mut symbol_ = Value::String("NISC".to_string());
            {
                self.__ERC20__name = name_.clone();
                self.__ERC20__symbol = symbol_.clone();
            }
        }
        {
            let mut initialOwner = ctx.msg_sender();
            {
                if (comparison::eq(
                    &initialOwner.clone(),
                    &cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?,
                ))
                .is_true()
                {
                    return Err(abi::encode_custom_error(
                        "OwnableInvalidOwner",
                        &[cast::uint_to_address(
                            &(Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            )),
                        )?],
                    ));
                }
                {
                    let __arg_0 = initialOwner.clone();
                    self._transfer_ownership_39959(ctx, __arg_0)?
                };
            }
        }
        {}
        Ok(())
    }
    pub fn mint_63871(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                {
                    self._check_owner_39897(ctx)?
                };
                {
                    {
                        let __arg_0 = to.clone();
                        let __arg_1 = amount.clone();
                        self._mint_40712(ctx, __arg_0, __arg_1)?
                    };
                }
            }
        }
        Ok(())
    }
    pub fn burn_63887(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                {
                    self._check_owner_39897(ctx)?
                };
                {
                    {
                        let __arg_0 = from.clone();
                        let __arg_1 = amount.clone();
                        self._burn_40745(ctx, __arg_0, __arg_1)?
                    };
                }
            }
        }
        Ok(())
    }
    pub fn _update_63913(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(&from.clone(), &to.clone())).is_true() {
                return Ok(());
            }
            self.__ERC20__update_40679(ctx, from.clone(), to.clone(), value.clone())?;
        }
        Ok(())
    }
    pub fn owner_39880(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.__Ownable__owner.clone());
        }
    }
    pub fn _check_owner_39897(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::ne(&{ self.owner_39880(ctx)? }, &{
                self._msg_sender_43343(ctx)?
            }))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "OwnableUnauthorizedAccount",
                    &[{ self._msg_sender_43343(ctx)? }],
                ));
            }
        }
        Ok(())
    }
    pub fn renounce_ownership_39911(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                {
                    self._check_owner_39897(ctx)?
                };
                {
                    {
                        let __arg_0 = cast::uint_to_address(
                            &(Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            )),
                        )?;
                        self._transfer_ownership_39959(ctx, __arg_0)?
                    };
                }
            }
        }
        Ok(())
    }
    pub fn transfer_ownership_39939(
        &mut self,
        ctx: &mut ExecCtx,
        mut newOwner: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                {
                    self._check_owner_39897(ctx)?
                };
                {
                    if (comparison::eq(
                        &newOwner.clone(),
                        &cast::uint_to_address(
                            &(Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            )),
                        )?,
                    ))
                    .is_true()
                    {
                        return Err(abi::encode_custom_error(
                            "OwnableInvalidOwner",
                            &[cast::uint_to_address(
                                &(Value::uint(
                                    256u16,
                                    U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                )),
                            )?],
                        ));
                    }
                    {
                        let __arg_0 = newOwner.clone();
                        self._transfer_ownership_39959(ctx, __arg_0)?
                    };
                }
            }
        }
        Ok(())
    }
    pub fn _transfer_ownership_39959(
        &mut self,
        ctx: &mut ExecCtx,
        mut newOwner: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut oldOwner: Value = self.__Ownable__owner.clone();
            self.__Ownable__owner = newOwner.clone();
            self.emit_ownership_transferred_39837(ctx, &oldOwner.clone(), &newOwner.clone());
        }
        Ok(())
    }
    pub fn name_40418(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.__ERC20__name.clone());
        }
    }
    pub fn symbol_40427(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.__ERC20__symbol.clone());
        }
    }
    pub fn decimals_40436(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(Value::uint(
                256u16,
                U256::from_str_radix("18", 10).unwrap_or(U256::ZERO),
            ));
        }
    }
    pub fn total_supply_40445(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.__ERC20__total_supply.clone());
        }
    }
    pub fn balance_of_40458(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(mapping::value_mapping_get(
                &self.__ERC20__balances.clone(),
                &account.clone(),
            ));
        }
    }
    pub fn transfer_40482(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut owner: Value = { self._msg_sender_43343(ctx)? };
            {
                let __arg_0 = owner.clone();
                let __arg_1 = to.clone();
                let __arg_2 = value.clone();
                self._transfer_40602(ctx, __arg_0, __arg_1, __arg_2)?
            };
            return Ok(Value::Bool(true));
        }
    }
    pub fn allowance_40499(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(mapping::value_mapping_get(
                &mapping::value_mapping_get(&self.__ERC20__allowances.clone(), &owner.clone()),
                &spender.clone(),
            ));
        }
    }
    pub fn approve_40523(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut owner: Value = { self._msg_sender_43343(ctx)? };
            {
                let __arg_0 = owner.clone();
                let __arg_1 = spender.clone();
                let __arg_2 = value.clone();
                self._approve_40763(ctx, __arg_0, __arg_1, __arg_2)?
            };
            return Ok(Value::Bool(true));
        }
    }
    pub fn transfer_from_40555(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut spender: Value = { self._msg_sender_43343(ctx)? };
            {
                let __arg_0 = from.clone();
                let __arg_1 = spender.clone();
                let __arg_2 = value.clone();
                self._spend_allowance_40871(ctx, __arg_0, __arg_1, __arg_2)?
            };
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = value.clone();
                self._transfer_40602(ctx, __arg_0, __arg_1, __arg_2)?
            };
            return Ok(Value::Bool(true));
        }
    }
    pub fn _transfer_40602(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &from.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC20InvalidSender",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            if (comparison::eq(
                &to.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC20InvalidReceiver",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = value.clone();
                self._update_63913(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn __ERC20__update_40679(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        {
            if (comparison::eq(
                &from.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                self.__ERC20__total_supply = {
                    let __rhs = value.clone();
                    arithmetic::add(
                        ctx,
                        &self.__ERC20__total_supply.clone(),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
            } else {
                let mut fromBalance: Value =
                    mapping::value_mapping_get(&self.__ERC20__balances.clone(), &from.clone());
                if (comparison::lt(&fromBalance.clone(), &value.clone(), false)).is_true() {
                    return Err(abi::encode_custom_error(
                        "ERC20InsufficientBalance",
                        &[from.clone(), fromBalance.clone(), value.clone()],
                    ));
                }
                {
                    let __saved_arith = ctx.arith_mode;
                    ctx.arith_mode = ArithMode::Unchecked;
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
                    ctx.arith_mode = __saved_arith;
                }
            }
            if (comparison::eq(
                &to.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                {
                    let __saved_arith = ctx.arith_mode;
                    ctx.arith_mode = ArithMode::Unchecked;
                    self.__ERC20__total_supply = {
                        let __rhs = value.clone();
                        arithmetic::sub(
                            ctx,
                            &self.__ERC20__total_supply.clone(),
                            &__rhs,
                            256u16,
                            false,
                        )?
                    };
                    ctx.arith_mode = __saved_arith;
                }
            } else {
                {
                    let __saved_arith = ctx.arith_mode;
                    ctx.arith_mode = ArithMode::Unchecked;
                    {
                        let __val = {
                            let __rhs = value.clone();
                            arithmetic::add(
                                ctx,
                                &mapping::value_mapping_get(
                                    &self.__ERC20__balances.clone(),
                                    &to.clone(),
                                ),
                                &__rhs,
                                256u16,
                                false,
                            )?
                        };
                        mapping::value_mapping_set(
                            &mut self.__ERC20__balances,
                            &to.clone(),
                            __val.clone(),
                        );
                    };
                    ctx.arith_mode = __saved_arith;
                }
            }
            self.emit_transfer_40884(ctx, &from.clone(), &to.clone(), &value.clone());
        }
        Ok(())
    }
    pub fn _mint_40712(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &account.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC20InvalidReceiver",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            {
                let __arg_0 = cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?;
                let __arg_1 = account.clone();
                let __arg_2 = value.clone();
                self._update_63913(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _burn_40745(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &account.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC20InvalidSender",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            {
                let __arg_0 = account.clone();
                let __arg_1 = cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?;
                let __arg_2 = value.clone();
                self._update_63913(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _approve_40763(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = owner.clone();
                let __arg_1 = spender.clone();
                let __arg_2 = value.clone();
                let __arg_3 = Value::Bool(true);
                self._approve_40823(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn _approve_40823(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut value: Value,
        mut emitEvent: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &owner.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC20InvalidApprover",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            if (comparison::eq(
                &spender.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC20InvalidSpender",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            {
                let __k0_56 = owner.clone();
                let __k1_57 = spender.clone();
                let mut __t0_58 =
                    mapping::value_mapping_get(&self.__ERC20__allowances.clone(), &__k0_56);
                let __val = value.clone();
                mapping::value_mapping_set(&mut __t0_58, &__k1_57, __val.clone());
                mapping::value_mapping_set(&mut self.__ERC20__allowances, &__k0_56, __t0_58);
            };
            if (emitEvent.clone()).is_true() {
                self.emit_approval_40893(ctx, &owner.clone(), &spender.clone(), &value.clone());
            }
        }
        Ok(())
    }
    pub fn _spend_allowance_40871(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut currentAllowance: Value = {
                let __arg_0 = owner.clone();
                let __arg_1 = spender.clone();
                self.allowance_40499(ctx, __arg_0, __arg_1)?
            };
            if (comparison::lt(
                &currentAllowance.clone(),
                &Value::uint(256, U256::MAX),
                false,
            ))
            .is_true()
            {
                if (comparison::lt(&currentAllowance.clone(), &value.clone(), false)).is_true() {
                    return Err(abi::encode_custom_error(
                        "ERC20InsufficientAllowance",
                        &[spender.clone(), currentAllowance.clone(), value.clone()],
                    ));
                }
                {
                    let __saved_arith = ctx.arith_mode;
                    ctx.arith_mode = ArithMode::Unchecked;
                    {
                        let __arg_0 = owner.clone();
                        let __arg_1 = spender.clone();
                        let __arg_2 = {
                            let __l = currentAllowance.clone();
                            let __r = value.clone();
                            arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                        };
                        let __arg_3 = Value::Bool(false);
                        self._approve_40823(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                    };
                    ctx.arith_mode = __saved_arith;
                }
            }
        }
        Ok(())
    }
    pub fn __IERC20Metadata_name_41657(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "name")));
    }
    pub fn __IERC20Metadata_symbol_41663(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "symbol")));
    }
    pub fn __IERC20Metadata_decimals_41669(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "decimals")));
    }
    pub fn __IERC20_total_supply_40899(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "totalSupply")));
    }
    pub fn __IERC20_balance_of_40907(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "balanceOf")));
    }
    pub fn __IERC20_transfer_40917(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "transfer")));
    }
    pub fn __IERC20_allowance_40927(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "allowance")));
    }
    pub fn __IERC20_approve_40937(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "approve")));
    }
    pub fn __IERC20_transfer_from_40949(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFrom"
        )));
    }
    pub fn _msg_sender_43343(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(ctx.msg_sender());
        }
    }
    pub fn _msg_data_43352(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(Value::Bytes(ctx.msg.data.clone()));
        }
    }
    pub fn _context_suffix_length_43360(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(Value::uint(
                256u16,
                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
            ));
        }
    }
    pub fn ERROR_OWNABLEUNAUTHORIZEDACCOUNT() -> [u8; 4] {
        abi::function_selector("OwnableUnauthorizedAccount(address)")
    }
    pub fn ERROR_OWNABLEINVALIDOWNER() -> [u8; 4] {
        abi::function_selector("OwnableInvalidOwner(address)")
    }
    pub fn emit_ownership_transferred_39837(
        &self,
        ctx: &mut ExecCtx,
        previousOwner: &Value,
        newOwner: &Value,
    ) {
        events::emit_event(
            ctx,
            "OwnershipTransferred",
            "",
            &[
                ("previousOwner", previousOwner.clone()),
                ("newOwner", newOwner.clone()),
            ],
            &[],
        );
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
    pub fn emit_transfer_40884(&self, ctx: &mut ExecCtx, from: &Value, to: &Value, value: &Value) {
        events::emit_event(
            ctx,
            "Transfer",
            "",
            &[("from", from.clone()), ("to", to.clone())],
            &[("value", value.clone())],
        );
    }
    pub fn emit_approval_40893(
        &self,
        ctx: &mut ExecCtx,
        owner: &Value,
        spender: &Value,
        value: &Value,
    ) {
        events::emit_event(
            ctx,
            "Approval",
            "",
            &[("owner", owner.clone()), ("spender", spender.clone())],
            &[("value", value.clone())],
        );
    }
    pub fn dispatch(&mut self, ctx: &mut ExecCtx, __calldata: &[u8]) -> EngineResult<Vec<u8>> {
        if __calldata.is_empty() {
            return Ok(vec![]);
        }
        if __calldata.len() < 4 {
            return Err(Revert::error("calldata too short"));
        }
        let __selector = [__calldata[0], __calldata[1], __calldata[2], __calldata[3]];
        let __params = &__calldata[4..];
        match __selector {
            [64u8, 193u8, 15u8, 25u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.mint_63871(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [157u8, 194u8, 159u8, 172u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.burn_63887(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [141u8, 165u8, 203u8, 91u8] => {
                let __result = self.owner_39880(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [113u8, 80u8, 24u8, 166u8] => {
                self.renounce_ownership_39911(ctx)?;
                Ok(vec![])
            }
            [242u8, 253u8, 227u8, 139u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.transfer_ownership_39939(ctx, __p0)?;
                Ok(vec![])
            }
            [6u8, 253u8, 222u8, 3u8] => {
                let __result = self.name_40418(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [149u8, 216u8, 155u8, 65u8] => {
                let __result = self.symbol_40427(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [49u8, 60u8, 229u8, 103u8] => {
                let __result = self.decimals_40436(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [24u8, 22u8, 13u8, 221u8] => {
                let __result = self.total_supply_40445(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [112u8, 160u8, 130u8, 49u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.balance_of_40458(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [169u8, 5u8, 156u8, 187u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.transfer_40482(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [221u8, 98u8, 237u8, 62u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.allowance_40499(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [9u8, 94u8, 167u8, 179u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.approve_40523(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [35u8, 184u8, 114u8, 221u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __result = self.transfer_from_40555(ctx, __p0, __p1, __p2)?;
                Ok(abi::abi_encode_return(&__result))
            }
            _ => Err(Revert::error("unknown selector")),
        }
    }
}
impl calls::CallHandler for NISC {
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
impl recon_transpile::dsl::Constructable for NISC {
    fn construct(&mut self, ctx: &mut ExecCtx, _args: Vec<Value>) -> EngineResult<()> {
        self.__constructor(ctx)
    }
}
impl Default for NISC {
    fn default() -> Self {
        Self::new()
    }
}
pub struct NISCApi {
    pub addr: Address,
}
impl recon_transpile::dsl::ContractApi for NISCApi {
    type Handler = NISC;
    fn at(addr: Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> Address {
        self.addr
    }
}
impl NISCApi {
    pub fn mint(&self, p0: Address, p1: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "mint(address,uint256)").args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn burn(&self, p0: Address, p1: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "burn(address,uint256)").args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn owner(&self) -> recon_transpile::dsl::TypedCallBuilder<Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "owner()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn renounce_ownership(&self) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "renounceOwnership()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer_ownership(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "transferOwnership(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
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
    pub fn balance_of(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "balanceOf(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer(&self, p0: Address, p1: U256) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "transfer(address,uint256)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn allowance(
        &self,
        p0: Address,
        p1: Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "allowance(address,address)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn approve(&self, p0: Address, p1: U256) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "approve(address,uint256)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer_from(
        &self,
        p0: Address,
        p1: Address,
        p2: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "transferFrom(address,address,uint256)",
        )
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
}
