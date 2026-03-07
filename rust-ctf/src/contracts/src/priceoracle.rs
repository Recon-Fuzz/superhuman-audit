pub use crate::contracts::lib_::openzeppelin_contracts::contracts::access::ownable::*;
use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::context::*;
pub use crate::contracts::src::interfaces::ipriceoracle::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct PriceOracle {
    pub __Ownable__owner: Value,
    pub prices: Value,
}
#[rt_contract(skip_api)]
impl PriceOracle {
    pub fn new() -> Self {
        Self {
            __Ownable__owner: Value::Address(alloy_primitives::Address::ZERO),
            prices: mapping::value_mapping_default(),
        }
    }
    pub fn __constructor(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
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
        Ok(())
    }
    #[sig("setPrice(address,uint256)")]
    pub fn set_price_62969(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
        mut price: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if !(comparison::ne(
                        &cast::uint_to_address(&(asset.clone()))?,
                        &Value::ADDRESS_ZERO,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("PriceOracle: invalid asset".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::gt(&price.clone(), &Value::parse_int(256u16, "0"), false))
                        .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("PriceOracle: invalid price".to_string()).to_string_val(),
                        ));
                    };
                    {
                        let __val = price.clone();
                        mapping::value_mapping_set(&mut self.prices, &asset.clone(), __val.clone());
                    };
                    {
                        let __emit_arg_0 = asset.clone();
                        let __emit_arg_1 = price.clone();
                        self.emit_price_set_65447(ctx, &__emit_arg_0, &__emit_arg_1)?;
                    }
                }
            }
        }
        Ok(())
    }
    #[sig("getPrice(address)")]
    pub fn get_price_62994(&mut self, ctx: &mut ExecCtx, mut asset: Value) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut p: Value = mapping::value_mapping_get(&self.prices.clone(), &asset.clone());
        if !(comparison::ne(&p.clone(), &Value::parse_int(256u16, "0"))).is_true() {
            return Err(Revert::error(
                Value::String("PriceOracle: price not set".to_string()).to_string_val(),
            ));
        };
        return Ok(p.clone());
        Ok(Value::Default)
    }
    pub fn __IPriceOracle_set_price_65431(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
        mut price: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "setPrice")));
        Ok(())
    }
    pub fn __IPriceOracle_get_price_65440(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "getPrice")));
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
    pub fn emit_price_set_65447(
        &self,
        ctx: &mut ExecCtx,
        asset: &Value,
        price: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "PriceSet",
            "",
            &[("asset", asset.clone())],
            &[("price", price.clone())],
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
}
pub struct PriceOracleApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for PriceOracleApi {
    type Handler = PriceOracle;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
        self.addr
    }
}
impl PriceOracleApi {
    pub fn set_price(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "setPrice(address,uint256)")
            .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_price(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getPrice(address)")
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
