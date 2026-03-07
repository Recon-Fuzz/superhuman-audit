pub use crate::contracts::lib_::openzeppelin_contracts::contracts::access::ownable::*;
use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::context::*;
use crate::contracts::src::interfaces::iflashloaner::*;
pub use crate::contracts::src::interfaces::ilendingfactory::*;
use crate::contracts::src::interfaces::ilendingmanager::*;
use crate::contracts::src::interfaces::ilendingpool::*;
use crate::contracts::src::interfaces::ipriceoracle::*;
pub use crate::contracts::src::lending::lendingmanager::*;
pub use crate::contracts::src::lending::lendingpool::*;
use crate::*;
sol_struct ! (AssetInfo { "assetA" : asset_a => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) ; "assetB" : asset_b => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) ; "nameA" : name_a => Value :: String (String :: new ()) => sol_sym_engine :: abi :: AbiType :: String ; "symbolA" : symbol_a => Value :: String (String :: new ()) => sol_sym_engine :: abi :: AbiType :: String ; "nameB" : name_b => Value :: String (String :: new ()) => sol_sym_engine :: abi :: AbiType :: String ; "symbolB" : symbol_b => Value :: String (String :: new ()) => sol_sym_engine :: abi :: AbiType :: String });
sol_struct ! (RateInfo { "rateMin" : rate_min => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "rateOptimal" : rate_optimal => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "rateMax" : rate_max => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "utilOptimal" : util_optimal => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) });
sol_struct ! (PolicyInfo { "LTV" : ltv => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "LT" : lt => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) });
sol_struct ! (FeeInfo { "feeBeneficiary" : fee_beneficiary => Value :: Address (alloy_primitives :: Address :: ZERO) => sol_sym_engine :: abi :: AbiType :: Address ; "feePercentage" : fee_percentage => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) });
sol_struct ! (Trio { "lendingManager" : lending_manager => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) ; "poolA" : pool_a => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) ; "poolB" : pool_b => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) });
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct LendingFactory {
    pub __Ownable__owner: Value,
    pub flash_loaner: Value,
    pub trios: Value,
}
#[rt_contract(skip_api)]
impl LendingFactory {
    pub fn new() -> Self {
        Self {
            __Ownable__owner: Value::Address(alloy_primitives::Address::ZERO),
            flash_loaner: Value::Default,
            trios: Value::Array(Vec::new()),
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
    #[sig("setFlashLoaner(address)")]
    pub fn set_flash_loaner_58723(
        &mut self,
        ctx: &mut ExecCtx,
        mut _flashLoaner: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if !(comparison::ne(&_flashLoaner.clone(), &Value::ADDRESS_ZERO)).is_true() {
                        return Err(Revert::error(
                            Value::String(
                                "LendingFactory: Invalid flashloan contract address".to_string(),
                            )
                            .to_string_val(),
                        ));
                    };
                    self.flash_loaner = _flashLoaner.clone();
                }
            }
        }
        Ok(())
    }
    # [sig ("createTrio((address,address,string,string,string,string),(uint256,uint256,uint256,uint256),(uint256,uint256),(address,uint256),address)")]
    # [param_structs (0 = "assetA,assetB,nameA,symbolA,nameB,symbolB" , 1 = "rateMin,rateOptimal,rateMax,utilOptimal" , 2 = "LTV,LT" , 3 = "feeBeneficiary,feePercentage")]
    pub fn create_trio_58844(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetInfo: Value,
        mut rateInfo: Value,
        mut policyInfo: Value,
        mut feeInfo: Value,
        mut priceOracle: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if !(comparison::ne(
                        &cast::uint_to_address(&(self.flash_loaner.clone()))?,
                        &Value::ADDRESS_ZERO,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("LendingFactory: FlashLoaner not set".to_string())
                                .to_string_val(),
                        ));
                    };
                    {
                        let __arg_0 = rateInfo.clone();
                        let __arg_1 = policyInfo.clone();
                        let __arg_2 = feeInfo.clone();
                        self._validate_trio_params_58966(ctx, __arg_0, __arg_1, __arg_2)?
                    };
                    let mut lendingManager: Value = {
                        let __sender = ctx.this;
                        let __value = U256::ZERO;
                        let __nonce = ctx.get_and_increment_nonce(__sender);
                        let __new_addr = yul_ops::create_address(__sender, __nonce);
                        if !__value.is_zero() {
                            ctx.transfer_balance(__sender, __new_addr, __value)?;
                        }
                        ctx.deploy_code(__new_addr, "LendingManager".as_bytes().to_vec());
                        let mut __instance = LendingManager::new();
                        let __saved_this = ctx.this;
                        let __saved_sender = ctx.msg.sender;
                        let __arg_0 = priceOracle.clone();
                        let __arg_1 = (policyInfo.clone()).get_field("LTV");
                        let __arg_2 = (policyInfo.clone()).get_field("LT");
                        ctx.this = __new_addr;
                        ctx.msg.sender = __sender;
                        __instance.__constructor(ctx, __arg_0, __arg_1, __arg_2)?;
                        ctx.this = __saved_this;
                        ctx.msg.sender = __saved_sender;
                        if let Some(ref __reg) = ctx.call_registry {
                            __reg
                                .borrow_mut()
                                .register(__new_addr, Box::new(__instance));
                        }
                        Value::Address(__new_addr)
                    };
                    let mut poolA: Value = {
                        let __arg_0 = (assetInfo.clone()).get_field("assetA");
                        let __arg_1 = (assetInfo.clone()).get_field("nameA");
                        let __arg_2 = (assetInfo.clone()).get_field("symbolA");
                        let __arg_3 = rateInfo.clone();
                        let __arg_4 = feeInfo.clone();
                        let __arg_5 = lendingManager.clone();
                        self._create_pool_58889(
                            ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4, __arg_5,
                        )?
                    };
                    let mut poolB: Value = {
                        let __arg_0 = (assetInfo.clone()).get_field("assetB");
                        let __arg_1 = (assetInfo.clone()).get_field("nameB");
                        let __arg_2 = (assetInfo.clone()).get_field("symbolB");
                        let __arg_3 = rateInfo.clone();
                        let __arg_4 = feeInfo.clone();
                        let __arg_5 = lendingManager.clone();
                        self._create_pool_58889(
                            ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4, __arg_5,
                        )?
                    };
                    {
                        let __target = (lendingManager.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("setPools(address,address)"),
                            &[poolA.clone(), poolB.clone()],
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
                        Value::Default
                    };
                    {
                        let _ = array::value_array_push(&mut self.trios, {
                            let mut __map = IndexMap::new();
                            __map.insert("lendingManager".to_string(), lendingManager.clone());
                            __map.insert("poolA".to_string(), poolA.clone());
                            __map.insert("poolB".to_string(), poolB.clone());
                            Value::Struct(__map)
                        });
                        array::sync_push_to_storage(ctx, &self.trios.clone(), U256::from(2))?;
                        Value::Default
                    };
                    {
                        let __emit_arg_0 = lendingManager.clone();
                        let __emit_arg_1 = poolA.clone();
                        let __emit_arg_2 = poolB.clone();
                        self.emit_trio_created_64576(
                            ctx,
                            &__emit_arg_0,
                            &__emit_arg_1,
                            &__emit_arg_2,
                        )?;
                    }
                    return Ok(Value::Tuple(vec![
                        lendingManager.clone(),
                        poolA.clone(),
                        poolB.clone(),
                    ]));
                }
            }
        }
        Ok(Default::default())
    }
    pub fn _create_pool_58889(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
        mut name: Value,
        mut symbol: Value,
        mut rateInfo: Value,
        mut feeInfo: Value,
        mut lendingManager: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok({
            let __sender = ctx.this;
            let __value = U256::ZERO;
            let __nonce = ctx.get_and_increment_nonce(__sender);
            let __new_addr = yul_ops::create_address(__sender, __nonce);
            if !__value.is_zero() {
                ctx.transfer_balance(__sender, __new_addr, __value)?;
            }
            ctx.deploy_code(__new_addr, "LendingPool".as_bytes().to_vec());
            let mut __instance = LendingPool::new();
            let __saved_this = ctx.this;
            let __saved_sender = ctx.msg.sender;
            let __arg_0 = asset.clone();
            let __arg_1 = name.clone();
            let __arg_2 = symbol.clone();
            let __arg_3 = (rateInfo.clone()).get_field("rateMin");
            let __arg_4 = (rateInfo.clone()).get_field("rateOptimal");
            let __arg_5 = (rateInfo.clone()).get_field("rateMax");
            let __arg_6 = (rateInfo.clone()).get_field("utilOptimal");
            let __arg_7 = lendingManager.clone();
            let __arg_8 = (feeInfo.clone()).get_field("feeBeneficiary");
            let __arg_9 = (feeInfo.clone()).get_field("feePercentage");
            let __arg_10 = self.flash_loaner.clone();
            ctx.this = __new_addr;
            ctx.msg.sender = __sender;
            __instance.__constructor(
                ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4, __arg_5, __arg_6, __arg_7,
                __arg_8, __arg_9, __arg_10,
            )?;
            ctx.this = __saved_this;
            ctx.msg.sender = __saved_sender;
            if let Some(ref __reg) = ctx.call_registry {
                __reg
                    .borrow_mut()
                    .register(__new_addr, Box::new(__instance));
            }
            Value::Address(__new_addr)
        });
        Ok(Value::Default)
    }
    pub fn _validate_trio_params_58966(
        &mut self,
        ctx: &mut ExecCtx,
        mut rateInfo: Value,
        mut policyInfo: Value,
        mut feeInfo: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if !(Value::Bool(
            (comparison::ge(
                &(rateInfo.clone()).get_field("rateMax"),
                &(rateInfo.clone()).get_field("rateOptimal"),
                false,
            ))
            .is_true()
                && (comparison::ge(
                    &(rateInfo.clone()).get_field("rateOptimal"),
                    &(rateInfo.clone()).get_field("rateMin"),
                    false,
                ))
                .is_true(),
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("LendingFactory: Rate ordering invalid".to_string()).to_string_val(),
            ));
        };
        if !(Value::Bool(
            (comparison::ge(
                &(rateInfo.clone()).get_field("utilOptimal"),
                &Value::parse_int(256u16, "0"),
                false,
            ))
            .is_true()
                && (comparison::lt(
                    &(rateInfo.clone()).get_field("utilOptimal"),
                    &Value::parse_int(256u16, "1000000000000000000"),
                    false,
                ))
                .is_true(),
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("LendingFactory: Invalid utilOptimal".to_string()).to_string_val(),
            ));
        };
        if !(Value::Bool(
            (comparison::gt(
                &(policyInfo.clone()).get_field("LTV"),
                &Value::parse_int(256u16, "0"),
                false,
            ))
            .is_true()
                && (comparison::lt(
                    &(policyInfo.clone()).get_field("LTV"),
                    &(policyInfo.clone()).get_field("LT"),
                    false,
                ))
                .is_true(),
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("LendingFactory: LTV must be >0 and < LT".to_string())
                    .to_string_val(),
            ));
        };
        if !(comparison::le(
            &(feeInfo.clone()).get_field("feePercentage"),
            &Value::parse_int(256u16, "20000000000000000"),
            false,
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("LendingFactory: Fee exceeds 2%".to_string()).to_string_val(),
            ));
        };
        if !(comparison::ne(
            &cast::uint_to_address(&(self.flash_loaner.clone()))?,
            &Value::ADDRESS_ZERO,
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("LendingFactory: FlashLoaner not set".to_string()).to_string_val(),
            ));
        };
        Ok(())
    }
    #[sig("removeTrio(uint256)")]
    pub fn remove_trio_59016(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if !(comparison::lt(
                        &index.clone(),
                        &match &self.trios.clone() {
                            Value::Array(a) => Value::uint(256, U256::from(a.len())),
                            Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                            Value::String(s) => Value::uint(256, U256::from(s.len())),
                            Value::Uint { val, .. } if !val.is_zero() => {
                                Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                            }
                            _ => Value::uint(256, U256::ZERO),
                        },
                        false,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("LendingFactory: Index out of range".to_string())
                                .to_string_val(),
                        ));
                    };
                    let mut removed: Value =
                        array::value_array_get(&self.trios.clone(), &index.clone(), &mut ctx.mem)?;
                    {
                        let __val = array::value_array_get(
                            &self.trios.clone(),
                            &{
                                let __l = match &self.trios.clone() {
                                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                                    Value::Uint { val, .. } if !val.is_zero() => {
                                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                                    }
                                    _ => Value::uint(256, U256::ZERO),
                                };
                                let __r = Value::parse_int(256u16, "1");
                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                            },
                            &mut ctx.mem,
                        )?;
                        array::value_array_set(
                            &mut self.trios,
                            &index.clone(),
                            __val.clone(),
                            &mut ctx.mem,
                        )?;
                    };
                    {
                        let __pop_result = array::value_array_pop(&mut self.trios)?;
                        array::sync_pop_to_storage(ctx, &self.trios.clone(), U256::from(2))?;
                        __pop_result
                    };
                    {
                        let __emit_arg_0 = index.clone();
                        let __emit_arg_1 = (removed.clone()).get_field("lendingManager");
                        let __emit_arg_2 = (removed.clone()).get_field("poolA");
                        let __emit_arg_3 = (removed.clone()).get_field("poolB");
                        self.emit_trio_removed_64589(
                            ctx,
                            &__emit_arg_0,
                            &__emit_arg_1,
                            &__emit_arg_2,
                            &__emit_arg_3,
                        )?;
                    }
                }
            }
        }
        Ok(())
    }
    #[sig("getTrioCount()")]
    pub fn get_trio_count_59026(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(match &self.trios.clone() {
            Value::Array(a) => Value::uint(256, U256::from(a.len())),
            Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
            Value::String(s) => Value::uint(256, U256::from(s.len())),
            Value::Uint { val, .. } if !val.is_zero() => {
                Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
            }
            _ => Value::uint(256, U256::ZERO),
        });
        Ok(Value::Default)
    }
    #[sig("getTrio(uint256)")]
    pub fn get_trio_59065(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut lendingManager = Value::Default;
        let mut poolA = Value::Default;
        let mut poolB = Value::Default;
        if !(comparison::lt(
            &index.clone(),
            &match &self.trios.clone() {
                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                Value::String(s) => Value::uint(256, U256::from(s.len())),
                Value::Uint { val, .. } if !val.is_zero() => {
                    Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                }
                _ => Value::uint(256, U256::ZERO),
            },
            false,
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("LendingFactory: Index out of range".to_string()).to_string_val(),
            ));
        };
        let mut trio: Value =
            array::value_array_get(&self.trios.clone(), &index.clone(), &mut ctx.mem)?;
        return Ok(Value::Tuple(vec![
            (trio.clone()).get_field("lendingManager"),
            (trio.clone()).get_field("poolA"),
            (trio.clone()).get_field("poolB"),
        ]));
        Ok(Value::Tuple(vec![lendingManager, poolA, poolB]))
    }
    #[sig("flashLoaner()")]
    pub fn flash_loaner_64489(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_flash_loaner());
        Ok(Value::Default)
    }
    #[sig("trios(uint256)")]
    pub fn trios_64504(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        let mut lendingManager = Value::Default;
        let mut poolA = Value::Default;
        let mut poolB = Value::Default;
        return Ok(self.__get_trios(index));
        Ok(Value::Tuple(vec![lendingManager, poolA, poolB]))
    }
    pub fn __ILendingFactory_get_trio_count_64510(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getTrioCount"
        )));
    }
    pub fn __ILendingFactory_get_trio_64525(
        &mut self,
        ctx: &mut ExecCtx,
        mut index: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut lendingManager = Value::Default;
        let mut poolA = Value::Default;
        let mut poolB = Value::Default;
        return Err(Revert::error(format!("not implemented: {}", "getTrio")));
        Ok(Value::Tuple(vec![lendingManager, poolA, poolB]))
    }
    pub fn __ILendingFactory_set_flash_loaner_64531(
        &mut self,
        ctx: &mut ExecCtx,
        mut flashLoaner_: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setFlashLoaner"
        )));
        Ok(())
    }
    pub fn __ILendingFactory_remove_trio_64537(
        &mut self,
        ctx: &mut ExecCtx,
        mut index: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "removeTrio")));
        Ok(())
    }
    pub fn __ILendingFactory_create_trio_64565(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetInfo: Value,
        mut rateInfo: Value,
        mut policyInfo: Value,
        mut feeInfo: Value,
        mut priceOracle: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut lendingManager = Value::Default;
        let mut poolA = Value::Default;
        let mut poolB = Value::Default;
        return Err(Revert::error(format!("not implemented: {}", "createTrio")));
        Ok(Value::Tuple(vec![lendingManager, poolA, poolB]))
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
    pub fn emit_trio_created_64576(
        &self,
        ctx: &mut ExecCtx,
        lendingManager: &Value,
        poolA: &Value,
        poolB: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "TrioCreated",
            "",
            &[("lendingManager", lendingManager.clone())],
            &[("poolA", poolA.clone()), ("poolB", poolB.clone())],
        )
    }
    pub fn emit_trio_removed_64589(
        &self,
        ctx: &mut ExecCtx,
        index: &Value,
        lendingManager: &Value,
        poolA: &Value,
        poolB: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "TrioRemoved",
            "",
            &[("lendingManager", lendingManager.clone())],
            &[
                ("index", index.clone()),
                ("poolA", poolA.clone()),
                ("poolB", poolB.clone()),
            ],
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
    #[sig("flashLoaner()")]
    pub fn __get_flash_loaner(&self) -> Value {
        self.flash_loaner.clone()
    }
    #[getter]
    #[sig("trios(uint256)")]
    pub fn __get_trios(&self, __key0: Value) -> Value {
        array::value_array_get(
            &self.trios.clone(),
            &__key0,
            &mut sol_sym_engine::memory::Memory::default(),
        )
        .unwrap_or(Value::Default)
    }
}
pub struct LendingFactoryApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for LendingFactoryApi {
    type Handler = LendingFactory;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
        self.addr
    }
}
impl LendingFactoryApi {
    pub fn set_flash_loaner(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "setFlashLoaner(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn create_trio(
        &self,
        p0: Value,
        p1: Value,
        p2: Value,
        p3: Value,
        p4: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<(
        alloy_primitives::Address,
        alloy_primitives::Address,
        alloy_primitives::Address,
    )> {
        let __cb = recon_transpile :: dsl :: CallBuilder :: new (self . addr , "createTrio((address,address,string,string,string,string),(uint256,uint256,uint256,uint256),(uint256,uint256),(address,uint256),address)") . args (vec ! [p0 , p1 , p2 , p3 , p4 . into_value ()]) ;
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn remove_trio(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "removeTrio(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_trio_count(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getTrioCount()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_trio(
        &self,
        p0: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<(
        alloy_primitives::Address,
        alloy_primitives::Address,
        alloy_primitives::Address,
    )> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getTrio(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn flash_loaner(
        &self,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "flashLoaner()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn trios(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<Trio::Returns> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "trios(uint256)")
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
