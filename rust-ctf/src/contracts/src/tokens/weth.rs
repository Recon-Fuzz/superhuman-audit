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
            name: (|| -> EngineResult<Value> { Ok(Value::String("Wrapped Ether".to_string())) })()
                .expect("field init failed"),
            symbol: (|| -> EngineResult<Value> { Ok(Value::String("WETH".to_string())) })()
                .expect("field init failed"),
            decimals: (|| -> EngineResult<Value> {
                Ok(Value::int(256u16, {
                    let __s: &str = "18";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                }))
            })()
            .expect("field init failed"),
            balance_of: mapping::value_mapping_default(),
            allowance: mapping::value_mapping_default(),
        }
    }
    pub fn emit_deposit_65783(
        &self,
        ctx: &mut ExecCtx,
        dst: &Value,
        wad: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Deposit",
            "",
            &[("dst", dst.clone())],
            &[("wad", wad.clone())],
        )
    }
    pub fn emit_withdrawal_65789(
        &self,
        ctx: &mut ExecCtx,
        src: &Value,
        wad: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Withdrawal",
            "",
            &[("src", src.clone())],
            &[("wad", wad.clone())],
        )
    }
    pub fn emit_transfer_65797(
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
    pub fn emit_approval_65805(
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
    pub fn __receive(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                self.deposit_65843(ctx)?
            };
        }
        Ok(())
    }
    pub fn deposit_65843(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __val = {
                    let __lhs =
                        mapping::value_mapping_get(&self.balance_of.clone(), &ctx.msg_sender());
                    let __rhs = ctx.msg_value();
                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(&mut self.balance_of, &ctx.msg_sender(), __val.clone());
            };
            {
                let __emit_arg_0 = ctx.msg_sender();
                let __emit_arg_1 = ctx.msg_value();
                self.emit_deposit_65783(ctx, &__emit_arg_0, &__emit_arg_1)?;
            }
            {
                let __emit_arg_0 = cast::uint_to_address(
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
                )?;
                let __emit_arg_1 = ctx.msg_sender();
                let __emit_arg_2 = ctx.msg_value();
                self.emit_transfer_65797(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
            }
        }
        Ok(())
    }
    pub fn withdraw_65892(&mut self, ctx: &mut ExecCtx, mut wad: Value) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                    let __lhs =
                        mapping::value_mapping_get(&self.balance_of.clone(), &ctx.msg_sender());
                    let __rhs = wad.clone();
                    arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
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
            {
                let __emit_arg_0 = ctx.msg_sender();
                let __emit_arg_1 = wad.clone();
                self.emit_withdrawal_65789(ctx, &__emit_arg_0, &__emit_arg_1)?;
            }
            {
                let __emit_arg_0 = ctx.msg_sender();
                let __emit_arg_1 = cast::uint_to_address(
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
                )?;
                let __emit_arg_2 = wad.clone();
                self.emit_transfer_65797(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
            }
        }
        Ok(())
    }
    pub fn total_supply_65905(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(Value::uint(
                256,
                ctx.balance_of(&(cast::uint_to_address(&(Value::Address(ctx.this)))?).to_address()),
            ));
        }
        Ok(Value::Default)
    }
    pub fn transfer_65948(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                    let __lhs =
                        mapping::value_mapping_get(&self.balance_of.clone(), &ctx.msg_sender());
                    let __rhs = value.clone();
                    arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(&mut self.balance_of, &ctx.msg_sender(), __val.clone());
            };
            {
                let __val = {
                    let __lhs = mapping::value_mapping_get(&self.balance_of.clone(), &to.clone());
                    let __rhs = value.clone();
                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(&mut self.balance_of, &to.clone(), __val.clone());
            };
            {
                let __emit_arg_0 = ctx.msg_sender();
                let __emit_arg_1 = to.clone();
                let __emit_arg_2 = value.clone();
                self.emit_transfer_65797(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
            }
            return Ok(Value::Bool(true));
        }
        Ok(Value::Default)
    }
    pub fn approve_65977(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __k0_120 = ctx.msg_sender();
                let __k1_121 = spender.clone();
                let mut __t0_122 = mapping::value_mapping_get(&self.allowance.clone(), &__k0_120);
                let __val = value.clone();
                mapping::value_mapping_set(&mut __t0_122, &__k1_121, __val.clone());
                mapping::value_mapping_set(&mut self.allowance, &__k0_120, __t0_122);
            };
            {
                let __emit_arg_0 = ctx.msg_sender();
                let __emit_arg_1 = spender.clone();
                let __emit_arg_2 = value.clone();
                self.emit_approval_65805(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
            }
            return Ok(Value::Bool(true));
        }
        Ok(Value::Default)
    }
    pub fn transfer_from_66040(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                    let __lhs = mapping::value_mapping_get(&self.balance_of.clone(), &from.clone());
                    let __rhs = value.clone();
                    arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(&mut self.balance_of, &from.clone(), __val.clone());
            };
            {
                let __val = {
                    let __lhs = mapping::value_mapping_get(&self.balance_of.clone(), &to.clone());
                    let __rhs = value.clone();
                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(&mut self.balance_of, &to.clone(), __val.clone());
            };
            {
                let __k0_123 = from.clone();
                let __k1_124 = ctx.msg_sender();
                let mut __t0_125 = mapping::value_mapping_get(&self.allowance.clone(), &__k0_123);
                let __val = {
                    let __lhs = mapping::value_mapping_get(
                        &mapping::value_mapping_get(&self.allowance.clone(), &from.clone()),
                        &ctx.msg_sender(),
                    );
                    let __rhs = value.clone();
                    arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(&mut __t0_125, &__k1_124, __val.clone());
                mapping::value_mapping_set(&mut self.allowance, &__k0_123, __t0_125);
            };
            {
                let __emit_arg_0 = from.clone();
                let __emit_arg_1 = to.clone();
                let __emit_arg_2 = value.clone();
                self.emit_transfer_65797(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
            }
            return Ok(Value::Bool(true));
        }
        Ok(Value::Default)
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
                self.deposit_65843(ctx)?;
                Ok(vec![])
            }
            [46u8, 26u8, 125u8, 77u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.withdraw_65892(ctx, __p0)?;
                Ok(vec![])
            }
            [24u8, 22u8, 13u8, 221u8] => {
                let __result = self.total_supply_65905(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [169u8, 5u8, 156u8, 187u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.transfer_65948(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [9u8, 94u8, 167u8, 179u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.approve_65977(ctx, __p0, __p1)?;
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
                let __result = self.transfer_from_66040(ctx, __p0, __p1, __p2)?;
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
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for WETHApi {
    type Handler = WETH;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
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
    pub fn transfer(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "transfer(address,uint256)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn approve(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "approve(address,uint256)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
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
    pub fn balance_of(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "balanceOf(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn allowance(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "allowance(address,address)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
}
