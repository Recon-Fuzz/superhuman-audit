use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct WETH {
    pub name: Value,
    pub symbol: Value,
    pub decimals: Value,
    pub balance_of: Value,
    pub allowance: Value,
}
impl WETH {
    pub fn new() -> Self {
        Self {
            name: Value::String("Wrapped Ether".to_string()),
            symbol: Value::String("WETH".to_string()),
            decimals: Value::uint(256u16, U256::from_str_radix("18", 10).unwrap_or(U256::ZERO)),
            balance_of: mapping::value_mapping_default(),
            allowance: mapping::value_mapping_default(),
        }
    }
    pub fn emit_deposit_64011(&self, ctx: &mut ExecCtx, dst: &Value, wad: &Value) {
        events::emit_event(
            ctx,
            "Deposit",
            "",
            &[("dst", dst.clone())],
            &[("wad", wad.clone())],
        );
    }
    pub fn emit_withdrawal_64017(&self, ctx: &mut ExecCtx, src: &Value, wad: &Value) {
        events::emit_event(
            ctx,
            "Withdrawal",
            "",
            &[("src", src.clone())],
            &[("wad", wad.clone())],
        );
    }
    pub fn emit_transfer_64025(&self, ctx: &mut ExecCtx, from: &Value, to: &Value, value: &Value) {
        events::emit_event(
            ctx,
            "Transfer",
            "",
            &[("from", from.clone()), ("to", to.clone())],
            &[("value", value.clone())],
        );
    }
    pub fn emit_approval_64033(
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
    pub fn __receive(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        {
            {
                self.deposit_64071(ctx)?
            };
        }
        Ok(())
    }
    pub fn deposit_64071(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        {
            {
                let __val = {
                    let __rhs = ctx.msg_value();
                    arithmetic::add(
                        ctx,
                        &mapping::value_mapping_get(&self.balance_of.clone(), &ctx.msg_sender()),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(&mut self.balance_of, &ctx.msg_sender(), __val.clone());
            };
            self.emit_deposit_64011(ctx, &ctx.msg_sender(), &ctx.msg_value());
            self.emit_transfer_64025(
                ctx,
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
                &ctx.msg_sender(),
                &ctx.msg_value(),
            );
        }
        Ok(())
    }
    pub fn withdraw_64120(&mut self, ctx: &mut ExecCtx, mut wad: Value) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if !(comparison::ge(
                &mapping::value_mapping_get(&self.balance_of.clone(), &ctx.msg_sender()),
                &wad.clone(),
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("WETH: insufficient balance".to_string()).to_string_val(),
                ));
            };
            {
                let __val = {
                    let __rhs = wad.clone();
                    arithmetic::sub(
                        ctx,
                        &mapping::value_mapping_get(&self.balance_of.clone(), &ctx.msg_sender()),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(&mut self.balance_of, &ctx.msg_sender(), __val.clone());
            };
            {
                calls::transfer(
                    ctx,
                    (cast::uint_to_address(&(ctx.msg_sender()))?).to_address(),
                    (wad.clone()).to_u256(),
                )?;
                Value::Default
            };
            self.emit_withdrawal_64017(ctx, &ctx.msg_sender(), &wad.clone());
            self.emit_transfer_64025(
                ctx,
                &ctx.msg_sender(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
                &wad.clone(),
            );
        }
        Ok(())
    }
    pub fn total_supply_64133(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(Value::uint(
                256,
                ctx.balance_of(&(cast::uint_to_address(&(Value::Address(ctx.this)))?).to_address()),
            ));
        }
    }
    pub fn transfer_64176(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if !(comparison::ge(
                &mapping::value_mapping_get(&self.balance_of.clone(), &ctx.msg_sender()),
                &value.clone(),
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("WETH: insufficient balance".to_string()).to_string_val(),
                ));
            };
            {
                let __val = {
                    let __rhs = value.clone();
                    arithmetic::sub(
                        ctx,
                        &mapping::value_mapping_get(&self.balance_of.clone(), &ctx.msg_sender()),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(&mut self.balance_of, &ctx.msg_sender(), __val.clone());
            };
            {
                let __val = {
                    let __rhs = value.clone();
                    arithmetic::add(
                        ctx,
                        &mapping::value_mapping_get(&self.balance_of.clone(), &to.clone()),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(&mut self.balance_of, &to.clone(), __val.clone());
            };
            self.emit_transfer_64025(ctx, &ctx.msg_sender(), &to.clone(), &value.clone());
            return Ok(Value::Bool(true));
        }
    }
    pub fn approve_64205(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __k0_50 = ctx.msg_sender();
                let __k1_51 = spender.clone();
                let mut __t0_52 = mapping::value_mapping_get(&self.allowance.clone(), &__k0_50);
                let __val = value.clone();
                mapping::value_mapping_set(&mut __t0_52, &__k1_51, __val.clone());
                mapping::value_mapping_set(&mut self.allowance, &__k0_50, __t0_52);
            };
            self.emit_approval_64033(ctx, &ctx.msg_sender(), &spender.clone(), &value.clone());
            return Ok(Value::Bool(true));
        }
    }
    pub fn transfer_from_64268(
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
            if !(comparison::ge(
                &mapping::value_mapping_get(&self.balance_of.clone(), &from.clone()),
                &value.clone(),
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("WETH: insufficient balance".to_string()).to_string_val(),
                ));
            };
            if !(comparison::ge(
                &mapping::value_mapping_get(
                    &mapping::value_mapping_get(&self.allowance.clone(), &from.clone()),
                    &ctx.msg_sender(),
                ),
                &value.clone(),
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("WETH: allowance exceeded".to_string()).to_string_val(),
                ));
            };
            {
                let __val = {
                    let __rhs = value.clone();
                    arithmetic::sub(
                        ctx,
                        &mapping::value_mapping_get(&self.balance_of.clone(), &from.clone()),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(&mut self.balance_of, &from.clone(), __val.clone());
            };
            {
                let __val = {
                    let __rhs = value.clone();
                    arithmetic::add(
                        ctx,
                        &mapping::value_mapping_get(&self.balance_of.clone(), &to.clone()),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(&mut self.balance_of, &to.clone(), __val.clone());
            };
            {
                let __k0_53 = from.clone();
                let __k1_54 = ctx.msg_sender();
                let mut __t0_55 = mapping::value_mapping_get(&self.allowance.clone(), &__k0_53);
                let __val = {
                    let __rhs = value.clone();
                    arithmetic::sub(
                        ctx,
                        &mapping::value_mapping_get(
                            &mapping::value_mapping_get(&self.allowance.clone(), &from.clone()),
                            &ctx.msg_sender(),
                        ),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(&mut __t0_55, &__k1_54, __val.clone());
                mapping::value_mapping_set(&mut self.allowance, &__k0_53, __t0_55);
            };
            self.emit_transfer_64025(ctx, &from.clone(), &to.clone(), &value.clone());
            return Ok(Value::Bool(true));
        }
    }
    pub fn __get_name(&self) -> Value {
        self.name.clone()
    }
    pub fn __get_symbol(&self) -> Value {
        self.symbol.clone()
    }
    pub fn __get_decimals(&self) -> Value {
        self.decimals.clone()
    }
    pub fn __get_balance_of(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.balance_of.clone(), &__key0)
    }
    pub fn __get_allowance(&self, __key0: Value, __key1: Value) -> Value {
        mapping::value_mapping_get(
            &mapping::value_mapping_get(&self.allowance.clone(), &__key0),
            &__key1,
        )
    }
    pub fn dispatch(&mut self, ctx: &mut ExecCtx, __calldata: &[u8]) -> EngineResult<Vec<u8>> {
        if __calldata.is_empty() {
            self.__receive(ctx)?;
            return Ok(vec![]);
        }
        if __calldata.len() < 4 {
            return Err(Revert::error("calldata too short"));
        }
        let __selector = [__calldata[0], __calldata[1], __calldata[2], __calldata[3]];
        let __params = &__calldata[4..];
        match __selector {
            [208u8, 227u8, 13u8, 176u8] => {
                self.deposit_64071(ctx)?;
                Ok(vec![])
            }
            [46u8, 26u8, 125u8, 77u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.withdraw_64120(ctx, __p0)?;
                Ok(vec![])
            }
            [24u8, 22u8, 13u8, 221u8] => {
                let __result = self.total_supply_64133(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [169u8, 5u8, 156u8, 187u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.transfer_64176(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [9u8, 94u8, 167u8, 179u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.approve_64205(ctx, __p0, __p1)?;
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
                let __result = self.transfer_from_64268(ctx, __p0, __p1, __p2)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [6u8, 253u8, 222u8, 3u8] => {
                let __result = self.__get_name();
                Ok(abi::abi_encode_return(&__result))
            }
            [149u8, 216u8, 155u8, 65u8] => {
                let __result = self.__get_symbol();
                Ok(abi::abi_encode_return(&__result))
            }
            [49u8, 60u8, 229u8, 103u8] => {
                let __result = self.__get_decimals();
                Ok(abi::abi_encode_return(&__result))
            }
            [112u8, 160u8, 130u8, 49u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_balance_of(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [221u8, 98u8, 237u8, 62u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.__get_allowance(__p0, __p1);
                Ok(abi::abi_encode_return(&__result))
            }
            _ => Err(Revert::error("unknown selector")),
        }
    }
}
impl calls::CallHandler for WETH {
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
impl recon_transpile::dsl::Constructable for WETH {
    fn construct(&mut self, _ctx: &mut ExecCtx, _args: Vec<Value>) -> EngineResult<()> {
        Ok(())
    }
}
impl Default for WETH {
    fn default() -> Self {
        Self::new()
    }
}
pub struct WETHApi {
    pub addr: Address,
}
impl recon_transpile::dsl::ContractApi for WETHApi {
    type Handler = WETH;
    fn at(addr: Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> Address {
        self.addr
    }
}
impl WETHApi {
    pub fn deposit(&self) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "deposit()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn withdraw(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "withdraw(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn total_supply(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "totalSupply()");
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
    pub fn balance_of(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "balanceOf(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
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
}
