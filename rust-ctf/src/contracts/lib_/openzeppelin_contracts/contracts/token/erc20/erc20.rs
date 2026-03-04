use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: { IERC20 } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: { IERC20Metadata } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: { Context } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: draft_ierc6093 :: { IERC20Errors } ;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ERC20 {
    pub balances: Value,
    pub allowances: Value,
    pub total_supply: Value,
    pub name: Value,
    pub symbol: Value,
}
impl ERC20 {
    pub fn new() -> Self {
        Self {
            balances: mapping::value_mapping_default(),
            allowances: mapping::value_mapping_default(),
            total_supply: Value::uint(256u16, U256::ZERO),
            name: Value::String(String::new()),
            symbol: Value::String(String::new()),
        }
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut name_: Value,
        mut symbol_: Value,
    ) -> EngineResult<()> {
        {
            self.name = name_.clone();
            self.symbol = symbol_.clone();
        }
        Ok(())
    }
    pub fn name_40418(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.name.clone());
        }
    }
    pub fn symbol_40427(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.symbol.clone());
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
            return Ok(self.total_supply.clone());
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
                &self.balances.clone(),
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
                &mapping::value_mapping_get(&self.allowances.clone(), &owner.clone()),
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
                self._update_40679(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _update_40679(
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
                self.total_supply = {
                    let __rhs = value.clone();
                    arithmetic::add(ctx, &self.total_supply.clone(), &__rhs, 256u16, false)?
                };
            } else {
                let mut fromBalance: Value =
                    mapping::value_mapping_get(&self.balances.clone(), &from.clone());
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
                            &mut self.balances,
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
                    self.total_supply = {
                        let __rhs = value.clone();
                        arithmetic::sub(ctx, &self.total_supply.clone(), &__rhs, 256u16, false)?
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
                                &mapping::value_mapping_get(&self.balances.clone(), &to.clone()),
                                &__rhs,
                                256u16,
                                false,
                            )?
                        };
                        mapping::value_mapping_set(&mut self.balances, &to.clone(), __val.clone());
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
                self._update_40679(ctx, __arg_0, __arg_1, __arg_2)?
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
                self._update_40679(ctx, __arg_0, __arg_1, __arg_2)?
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
                let __k0_42 = owner.clone();
                let __k1_43 = spender.clone();
                let mut __t0_44 = mapping::value_mapping_get(&self.allowances.clone(), &__k0_42);
                let __val = value.clone();
                mapping::value_mapping_set(&mut __t0_44, &__k1_43, __val.clone());
                mapping::value_mapping_set(&mut self.allowances, &__k0_42, __t0_44);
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
}
