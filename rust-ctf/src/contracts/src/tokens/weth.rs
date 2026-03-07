use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct WETH {
    pub name: Value,
    pub symbol: Value,
    pub decimals: Value,
    pub balance_of: Value,
    pub allowance: Value,
}
#[rt_contract(skip_api)]
impl WETH {
    pub fn new() -> Self {
        Self {
            name: (|| -> EngineResult<Value> { Ok(Value::String("Wrapped Ether".to_string())) })()
                .expect("field init failed"),
            symbol: (|| -> EngineResult<Value> { Ok(Value::String("WETH".to_string())) })()
                .expect("field init failed"),
            decimals: (|| -> EngineResult<Value> { Ok(Value::parse_int(256u16, "18")) })()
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
        fn_guard!(ctx, payable, checked);
        {
            self.deposit_65843(ctx)?
        };
        Ok(())
    }
    #[sig("deposit()")]
    pub fn deposit_65843(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        {
            let __val = {
                let __lhs = mapping::value_mapping_get(&self.balance_of.clone(), &ctx.msg_sender());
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
            let __emit_arg_0 = Value::ADDRESS_ZERO;
            let __emit_arg_1 = ctx.msg_sender();
            let __emit_arg_2 = ctx.msg_value();
            self.emit_transfer_65797(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
        }
        Ok(())
    }
    #[sig("withdraw(uint256)")]
    pub fn withdraw_65892(&mut self, ctx: &mut ExecCtx, mut wad: Value) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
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
                let __lhs = mapping::value_mapping_get(&self.balance_of.clone(), &ctx.msg_sender());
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
            let __emit_arg_1 = Value::ADDRESS_ZERO;
            let __emit_arg_2 = wad.clone();
            self.emit_transfer_65797(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
        }
        Ok(())
    }
    #[sig("totalSupply()")]
    pub fn total_supply_65905(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(Value::uint(
            256,
            ctx.balance_of(&(cast::uint_to_address(&(Value::Address(ctx.this)))?).to_address()),
        ));
        Ok(Value::Default)
    }
    #[sig("transfer(address,uint256)")]
    pub fn transfer_65948(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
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
                let __lhs = mapping::value_mapping_get(&self.balance_of.clone(), &ctx.msg_sender());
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
        Ok(Value::Default)
    }
    #[sig("approve(address,uint256)")]
    pub fn approve_65977(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __k0_30 = ctx.msg_sender();
            let __k1_31 = spender.clone();
            let mut __t0_32 = mapping::value_mapping_get(&self.allowance.clone(), &__k0_30);
            let __val = value.clone();
            mapping::value_mapping_set(&mut __t0_32, &__k1_31, __val.clone());
            mapping::value_mapping_set(&mut self.allowance, &__k0_30, __t0_32);
        };
        {
            let __emit_arg_0 = ctx.msg_sender();
            let __emit_arg_1 = spender.clone();
            let __emit_arg_2 = value.clone();
            self.emit_approval_65805(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
        }
        return Ok(Value::Bool(true));
        Ok(Value::Default)
    }
    #[sig("transferFrom(address,address,uint256)")]
    pub fn transfer_from_66040(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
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
            let __k0_33 = from.clone();
            let __k1_34 = ctx.msg_sender();
            let mut __t0_35 = mapping::value_mapping_get(&self.allowance.clone(), &__k0_33);
            let __val = {
                let __lhs = mapping::value_mapping_get(
                    &mapping::value_mapping_get(&self.allowance.clone(), &from.clone()),
                    &ctx.msg_sender(),
                );
                let __rhs = value.clone();
                arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
            };
            mapping::value_mapping_set(&mut __t0_35, &__k1_34, __val.clone());
            mapping::value_mapping_set(&mut self.allowance, &__k0_33, __t0_35);
        };
        {
            let __emit_arg_0 = from.clone();
            let __emit_arg_1 = to.clone();
            let __emit_arg_2 = value.clone();
            self.emit_transfer_65797(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
        }
        return Ok(Value::Bool(true));
        Ok(Value::Default)
    }
    #[getter]
    #[sig("name()")]
    pub fn __get_name(&self) -> Value {
        self.name.clone()
    }
    #[getter]
    #[sig("symbol()")]
    pub fn __get_symbol(&self) -> Value {
        self.symbol.clone()
    }
    #[getter]
    #[sig("decimals()")]
    pub fn __get_decimals(&self) -> Value {
        self.decimals.clone()
    }
    #[getter]
    #[sig("balanceOf(address)")]
    pub fn __get_balance_of(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.balance_of.clone(), &__key0)
    }
    #[getter]
    #[sig("allowance(address,address)")]
    pub fn __get_allowance(&self, __key0: Value, __key1: Value) -> Value {
        mapping::value_mapping_get(
            &mapping::value_mapping_get(&self.allowance.clone(), &__key0),
            &__key1,
        )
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
            .args(vec![p0.into_value()]);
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
            .args(vec![p0.into_value()]);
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
}
