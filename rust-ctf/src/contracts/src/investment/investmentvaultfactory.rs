use crate :: * ; pub use crate :: contracts :: src :: interfaces :: iinvestmentvault :: * ; pub use crate :: contracts :: src :: interfaces :: iidlemarket :: * ; pub use crate :: contracts :: src :: interfaces :: iinvestmentvaultfactory :: * ; pub use crate :: contracts :: src :: investment :: idlemarket :: * ; pub use crate :: contracts :: src :: investment :: investmentvault :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: access :: ownable :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: * ;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct InvestmentVaultFactory {
    pub __Ownable__owner: Value,
    pub vaults_by_asset: Value,
    pub idle_markets: Value,
    pub protocol_to_asset: Value,
}
#[rt_contract(skip_api)]
impl InvestmentVaultFactory {
    pub fn new() -> Self {
        Self {
            __Ownable__owner: Value::Address(alloy_primitives::Address::ZERO),
            vaults_by_asset: mapping::value_mapping_default(),
            idle_markets: mapping::value_mapping_default(),
            protocol_to_asset: mapping::value_mapping_default(),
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
    #[sig("createInvestmentVault(address,string,string,uint256)")]
    pub fn create_investment_vault_58116(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
        mut name: Value,
        mut symbol: Value,
        mut initialDelay: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut investmentVault = Value::Default;
        if !(comparison::ne(
            &cast::uint_to_address(&(asset.clone()))?,
            &Value::ADDRESS_ZERO,
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("Invalid asset address".to_string()).to_string_val(),
            ));
        };
        let mut idleMarket: Value = Value::Default;
        if (comparison::eq(
            &cast::uint_to_address(
                &(mapping::value_mapping_get(&self.idle_markets.clone(), &asset.clone())),
            )?,
            &Value::ADDRESS_ZERO,
        ))
        .is_true()
        {
            let mut assetSym: Value = {
                let __target = (cast::uint_to_address(&(asset.clone()))?).to_address();
                let __calldata =
                    abi::abi_encode_with_selector(abi::function_selector("symbol()"), &[]);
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
                        vec![abi::parse_abi_type("string").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            };
            let mut idleName: Value = {
                let mut __result = Vec::new();
                __result.extend_from_slice(&(Value::String("Idle Market ".to_string())).to_bytes());
                __result.extend_from_slice(&(assetSym.clone()).to_bytes());
                Value::Bytes(__result)
            };
            let mut idleSymbol: Value = {
                let mut __result = Vec::new();
                __result.extend_from_slice(&(Value::String("IDLE-".to_string())).to_bytes());
                __result.extend_from_slice(&(assetSym.clone()).to_bytes());
                Value::Bytes(__result)
            };
            idleMarket = {
                let __sender = ctx.this;
                let __value = U256::ZERO;
                let __nonce = ctx.get_and_increment_nonce(__sender);
                let __new_addr = yul_ops::create_address(__sender, __nonce);
                if !__value.is_zero() {
                    ctx.transfer_balance(__sender, __new_addr, __value)?;
                }
                ctx.deploy_code(__new_addr, "IdleMarket".as_bytes().to_vec());
                let mut __instance = IdleMarket::new();
                let __saved_this = ctx.this;
                let __saved_sender = ctx.msg.sender;
                let __arg_0 = { self.owner_39985(ctx)? };
                let __arg_1 = cast::uint_to_address(&(Value::Address(ctx.this)))?;
                let __arg_2 = asset.clone();
                let __arg_3 = idleName.clone();
                let __arg_4 = idleSymbol.clone();
                ctx.this = __new_addr;
                ctx.msg.sender = __sender;
                __instance.__constructor(ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4)?;
                ctx.this = __saved_this;
                ctx.msg.sender = __saved_sender;
                if let Some(ref __reg) = ctx.call_registry {
                    __reg
                        .borrow_mut()
                        .register(__new_addr, Box::new(__instance));
                }
                Value::Address(__new_addr)
            };
            {
                let __val = idleMarket.clone();
                mapping::value_mapping_set(&mut self.idle_markets, &asset.clone(), __val.clone());
            };
            {
                let __emit_arg_0 = asset.clone();
                let __emit_arg_1 = cast::uint_to_address(&(idleMarket.clone()))?;
                self.emit_idle_market_created_64430(ctx, &__emit_arg_0, &__emit_arg_1)?;
            }
        } else {
            idleMarket = mapping::value_mapping_get(&self.idle_markets.clone(), &asset.clone());
        }
        investmentVault = {
            let __sender = ctx.this;
            let __value = U256::ZERO;
            let __nonce = ctx.get_and_increment_nonce(__sender);
            let __new_addr = yul_ops::create_address(__sender, __nonce);
            if !__value.is_zero() {
                ctx.transfer_balance(__sender, __new_addr, __value)?;
            }
            ctx.deploy_code(__new_addr, "InvestmentVault".as_bytes().to_vec());
            let mut __instance = InvestmentVault::new();
            let __saved_this = ctx.this;
            let __saved_sender = ctx.msg.sender;
            let __arg_0 = { self.owner_39985(ctx)? };
            let __arg_1 = initialDelay.clone();
            let __arg_2 = asset.clone();
            let __arg_3 = name.clone();
            let __arg_4 = symbol.clone();
            let __arg_5 = idleMarket.clone();
            ctx.this = __new_addr;
            ctx.msg.sender = __sender;
            __instance.__constructor(ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4, __arg_5)?;
            ctx.this = __saved_this;
            ctx.msg.sender = __saved_sender;
            if let Some(ref __reg) = ctx.call_registry {
                __reg
                    .borrow_mut()
                    .register(__new_addr, Box::new(__instance));
            }
            Value::Address(__new_addr)
        };
        {
            let _ = array::value_array_push(
                &mut mapping::value_mapping_get(&self.vaults_by_asset.clone(), &asset.clone()),
                investmentVault.clone(),
            );
            Value::Default
        };
        {
            let __val = asset.clone();
            mapping::value_mapping_set(
                &mut self.protocol_to_asset,
                &investmentVault.clone(),
                __val.clone(),
            );
        };
        {
            let __emit_arg_0 = asset.clone();
            let __emit_arg_1 = investmentVault.clone();
            self.emit_investment_vault_created_64423(ctx, &__emit_arg_0, &__emit_arg_1)?;
        }
        Ok(investmentVault)
    }
    #[sig("getVaultsByAsset(address)")]
    pub fn get_vaults_by_asset_58132(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(mapping::value_mapping_get(
            &self.vaults_by_asset.clone(),
            &asset.clone(),
        ));
        Ok(Value::Default)
    }
    #[sig("vaultsByAsset(address,uint256)")]
    pub fn vaults_by_asset_64372(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
        mut index: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_vaults_by_asset(asset, index));
        Ok(Value::Default)
    }
    #[sig("idleMarkets(address)")]
    pub fn idle_markets_64381(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_idle_markets(asset));
        Ok(Value::Default)
    }
    #[sig("protocolToAsset(address)")]
    pub fn protocol_to_asset_64390(
        &mut self,
        ctx: &mut ExecCtx,
        mut vaultAddress: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_protocol_to_asset(vaultAddress));
        Ok(Value::Default)
    }
    pub fn __IInvestmentVaultFactory_get_vaults_by_asset_64400(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getVaultsByAsset"
        )));
    }
    pub fn __IInvestmentVaultFactory_create_investment_vault_64415(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
        mut name: Value,
        mut symbol: Value,
        mut initialDelay: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut vaultAddress = Value::Default;
        return Err(Revert::error(format!(
            "not implemented: {}",
            "createInvestmentVault"
        )));
        Ok(vaultAddress)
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
    pub fn emit_investment_vault_created_64423(
        &self,
        ctx: &mut ExecCtx,
        asset: &Value,
        vault: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "InvestmentVaultCreated",
            "",
            &[("asset", asset.clone()), ("vault", vault.clone())],
            &[],
        )
    }
    pub fn emit_idle_market_created_64430(
        &self,
        ctx: &mut ExecCtx,
        asset: &Value,
        idleMarket: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "IdleMarketCreated",
            "",
            &[("asset", asset.clone())],
            &[("idleMarket", idleMarket.clone())],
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
    #[sig("vaultsByAsset(contract IERC20,uint256)")]
    pub fn __get_vaults_by_asset(&self, __key0: Value, __key1: Value) -> Value {
        array::value_array_get(
            &mapping::value_mapping_get(&self.vaults_by_asset.clone(), &__key0),
            &__key1,
            &mut sol_sym_engine::memory::Memory::default(),
        )
        .unwrap_or(Value::Default)
    }
    #[getter]
    #[sig("idleMarkets(contract IERC20)")]
    pub fn __get_idle_markets(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.idle_markets.clone(), &__key0)
    }
    #[getter]
    #[sig("protocolToAsset(contract IInvestmentVault)")]
    pub fn __get_protocol_to_asset(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.protocol_to_asset.clone(), &__key0)
    }
}
pub struct InvestmentVaultFactoryApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for InvestmentVaultFactoryApi {
    type Handler = InvestmentVaultFactory;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
        self.addr
    }
}
impl InvestmentVaultFactoryApi {
    pub fn create_investment_vault(
        &self,
        p0: alloy_primitives::Address,
        p1: String,
        p2: String,
        p3: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "createInvestmentVault(address,string,string,uint256)",
        )
        .args(vec![
            p0.into_value(),
            p1.into_value(),
            p2.into_value(),
            p3.into_value(),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_vaults_by_asset(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getVaultsByAsset(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn vaults_by_asset(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "vaultsByAsset(address,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn idle_markets(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "idleMarkets(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn protocol_to_asset(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "protocolToAsset(address)")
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
