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
pub mod AssetInfo {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("assetA".to_string(), Value::Default);
        map.insert("assetB".to_string(), Value::Default);
        map.insert("nameA".to_string(), Value::String(String::new()));
        map.insert("symbolA".to_string(), Value::String(String::new()));
        map.insert("nameB".to_string(), Value::String(String::new()));
        map.insert("symbolB".to_string(), Value::String(String::new()));
        Value::Struct(map)
    }
    pub fn new(
        asset_a: impl IntoValue,
        asset_b: impl IntoValue,
        name_a: impl IntoValue,
        symbol_a: impl IntoValue,
        name_b: impl IntoValue,
        symbol_b: impl IntoValue,
    ) -> Value {
        let mut map = IndexMap::new();
        map.insert("assetA".to_string(), IntoValue::into_value(asset_a));
        map.insert("assetB".to_string(), IntoValue::into_value(asset_b));
        map.insert("nameA".to_string(), IntoValue::into_value(name_a));
        map.insert("symbolA".to_string(), IntoValue::into_value(symbol_a));
        map.insert("nameB".to_string(), IntoValue::into_value(name_b));
        map.insert("symbolB".to_string(), IntoValue::into_value(symbol_b));
        Value::Struct(map)
    }
    #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
    #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
    pub struct Returns(pub Value);
    impl sol_sym_engine::value::AbiReturn for Returns {
        fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
            vec![
                sol_sym_engine::abi::AbiType::Uint(256),
                sol_sym_engine::abi::AbiType::Uint(256),
                sol_sym_engine::abi::AbiType::String,
                sol_sym_engine::abi::AbiType::String,
                sol_sym_engine::abi::AbiType::String,
                sol_sym_engine::abi::AbiType::String,
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("assetA".to_string(), values[0usize].clone());
            map.insert("assetB".to_string(), values[1usize].clone());
            map.insert("nameA".to_string(), values[2usize].clone());
            map.insert("symbolA".to_string(), values[3usize].clone());
            map.insert("nameB".to_string(), values[4usize].clone());
            map.insert("symbolB".to_string(), values[5usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["assetA", "assetB", "nameA", "symbolA", "nameB", "symbolB"];
}
pub mod RateInfo {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("rateMin".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("rateOptimal".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("rateMax".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("utilOptimal".to_string(), Value::uint(256u16, U256::ZERO));
        Value::Struct(map)
    }
    pub fn new(
        rate_min: impl IntoValue,
        rate_optimal: impl IntoValue,
        rate_max: impl IntoValue,
        util_optimal: impl IntoValue,
    ) -> Value {
        let mut map = IndexMap::new();
        map.insert("rateMin".to_string(), IntoValue::into_value(rate_min));
        map.insert(
            "rateOptimal".to_string(),
            IntoValue::into_value(rate_optimal),
        );
        map.insert("rateMax".to_string(), IntoValue::into_value(rate_max));
        map.insert(
            "utilOptimal".to_string(),
            IntoValue::into_value(util_optimal),
        );
        Value::Struct(map)
    }
    #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
    #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
    pub struct Returns(pub Value);
    impl sol_sym_engine::value::AbiReturn for Returns {
        fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
            vec![
                sol_sym_engine::abi::AbiType::Uint(256u16),
                sol_sym_engine::abi::AbiType::Uint(256u16),
                sol_sym_engine::abi::AbiType::Uint(256u16),
                sol_sym_engine::abi::AbiType::Uint(256u16),
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("rateMin".to_string(), values[0usize].clone());
            map.insert("rateOptimal".to_string(), values[1usize].clone());
            map.insert("rateMax".to_string(), values[2usize].clone());
            map.insert("utilOptimal".to_string(), values[3usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["rateMin", "rateOptimal", "rateMax", "utilOptimal"];
}
pub mod PolicyInfo {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("LTV".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("LT".to_string(), Value::uint(256u16, U256::ZERO));
        Value::Struct(map)
    }
    pub fn new(ltv: impl IntoValue, lt: impl IntoValue) -> Value {
        let mut map = IndexMap::new();
        map.insert("LTV".to_string(), IntoValue::into_value(ltv));
        map.insert("LT".to_string(), IntoValue::into_value(lt));
        Value::Struct(map)
    }
    #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
    #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
    pub struct Returns(pub Value);
    impl sol_sym_engine::value::AbiReturn for Returns {
        fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
            vec![
                sol_sym_engine::abi::AbiType::Uint(256u16),
                sol_sym_engine::abi::AbiType::Uint(256u16),
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("LTV".to_string(), values[0usize].clone());
            map.insert("LT".to_string(), values[1usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["LTV", "LT"];
}
pub mod FeeInfo {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert(
            "feeBeneficiary".to_string(),
            Value::Address(alloy_primitives::Address::ZERO),
        );
        map.insert("feePercentage".to_string(), Value::uint(256u16, U256::ZERO));
        Value::Struct(map)
    }
    pub fn new(fee_beneficiary: impl IntoValue, fee_percentage: impl IntoValue) -> Value {
        let mut map = IndexMap::new();
        map.insert(
            "feeBeneficiary".to_string(),
            IntoValue::into_value(fee_beneficiary),
        );
        map.insert(
            "feePercentage".to_string(),
            IntoValue::into_value(fee_percentage),
        );
        Value::Struct(map)
    }
    #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
    #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
    pub struct Returns(pub Value);
    impl sol_sym_engine::value::AbiReturn for Returns {
        fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
            vec![
                sol_sym_engine::abi::AbiType::Address,
                sol_sym_engine::abi::AbiType::Uint(256u16),
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("feeBeneficiary".to_string(), values[0usize].clone());
            map.insert("feePercentage".to_string(), values[1usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["feeBeneficiary", "feePercentage"];
}
pub mod Trio {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("lendingManager".to_string(), Value::Default);
        map.insert("poolA".to_string(), Value::Default);
        map.insert("poolB".to_string(), Value::Default);
        Value::Struct(map)
    }
    pub fn new(
        lending_manager: impl IntoValue,
        pool_a: impl IntoValue,
        pool_b: impl IntoValue,
    ) -> Value {
        let mut map = IndexMap::new();
        map.insert(
            "lendingManager".to_string(),
            IntoValue::into_value(lending_manager),
        );
        map.insert("poolA".to_string(), IntoValue::into_value(pool_a));
        map.insert("poolB".to_string(), IntoValue::into_value(pool_b));
        Value::Struct(map)
    }
    #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
    #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
    pub struct Returns(pub Value);
    impl sol_sym_engine::value::AbiReturn for Returns {
        fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
            vec![
                sol_sym_engine::abi::AbiType::Uint(256),
                sol_sym_engine::abi::AbiType::Uint(256),
                sol_sym_engine::abi::AbiType::Uint(256),
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("lendingManager".to_string(), values[0usize].clone());
            map.insert("poolA".to_string(), values[1usize].clone());
            map.insert("poolB".to_string(), values[2usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["lendingManager", "poolA", "poolB"];
}
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct LendingFactory {
    pub __Ownable__owner: Value,
    pub flash_loaner: Value,
    pub trios: Value,
}
impl LendingFactory {
    pub fn new() -> Self {
        Self {
            __Ownable__owner: Value::Address(alloy_primitives::Address::ZERO),
            flash_loaner: Value::Default,
            trios: Value::Array(Vec::new()),
        }
    }
    pub fn __constructor(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut initialOwner = ctx.msg_sender();
        {
            let mut initialOwner = ctx.msg_sender();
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
        {}
        Ok(())
    }
    pub fn set_flash_loaner_58723(
        &mut self,
        ctx: &mut ExecCtx,
        mut _flashLoaner: Value,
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
                        &_flashLoaner.clone(),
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
    pub fn create_trio_58844(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetInfo: Value,
        mut rateInfo: Value,
        mut policyInfo: Value,
        mut feeInfo: Value,
        mut priceOracle: Value,
    ) -> EngineResult<Value> {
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
                        &cast::uint_to_address(&(self.flash_loaner.clone()))?,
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
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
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
        }
        Ok(Value::Default)
    }
    pub fn _validate_trio_params_58966(
        &mut self,
        ctx: &mut ExecCtx,
        mut rateInfo: Value,
        mut policyInfo: Value,
        mut feeInfo: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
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
                    Value::String("LendingFactory: Rate ordering invalid".to_string())
                        .to_string_val(),
                ));
            };
            if !(Value::Bool(
                (comparison::ge(
                    &(rateInfo.clone()).get_field("utilOptimal"),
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
                    && (comparison::lt(
                        &(rateInfo.clone()).get_field("utilOptimal"),
                        &Value::int(256u16, {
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
                        }),
                        false,
                    ))
                    .is_true(),
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("LendingFactory: Invalid utilOptimal".to_string())
                        .to_string_val(),
                ));
            };
            if !(Value::Bool(
                (comparison::gt(
                    &(policyInfo.clone()).get_field("LTV"),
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
                &Value::int(256u16, {
                    let __s: &str = "20000000000000000";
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
                return Err(Revert::error(
                    Value::String("LendingFactory: Fee exceeds 2%".to_string()).to_string_val(),
                ));
            };
            if !(comparison::ne(
                &cast::uint_to_address(&(self.flash_loaner.clone()))?,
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
                return Err(Revert::error(
                    Value::String("LendingFactory: FlashLoaner not set".to_string())
                        .to_string_val(),
                ));
            };
        }
        Ok(())
    }
    pub fn remove_trio_59016(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<()> {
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
                                let __r = Value::int(256u16, {
                                    let __s: &str = "1";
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
                                });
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
    pub fn get_trio_count_59026(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(match &self.trios.clone() {
                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                Value::String(s) => Value::uint(256, U256::from(s.len())),
                Value::Uint { val, .. } if !val.is_zero() => {
                    Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                }
                _ => Value::uint(256, U256::ZERO),
            });
        }
        Ok(Value::Default)
    }
    pub fn get_trio_59065(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut lendingManager = Value::Default;
        let mut poolA = Value::Default;
        let mut poolB = Value::Default;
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
        }
        Ok(Value::Tuple(vec![lendingManager, poolA, poolB]))
    }
    pub fn flash_loaner_64489(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_flash_loaner());
        Ok(Value::Default)
    }
    pub fn trios_64504(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
    pub fn __get_flash_loaner(&self) -> Value {
        self.flash_loaner.clone()
    }
    pub fn __get_trios(&self, __key0: Value) -> Value {
        array::value_array_get(
            &self.trios.clone(),
            &__key0,
            &mut sol_sym_engine::memory::Memory::default(),
        )
        .unwrap_or(Value::Default)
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
            [243u8, 213u8, 111u8, 166u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.set_flash_loaner_58723(ctx, __p0)?;
                Ok(vec![])
            }
            [104u8, 183u8, 127u8, 131u8] => {
                let __types = vec![
                    abi::AbiType::Tuple(vec![
                        abi::AbiType::Address,
                        abi::AbiType::Address,
                        abi::AbiType::String,
                        abi::AbiType::String,
                        abi::AbiType::String,
                        abi::AbiType::String,
                    ]),
                    abi::AbiType::Tuple(vec![
                        abi::AbiType::Uint(256u16),
                        abi::AbiType::Uint(256u16),
                        abi::AbiType::Uint(256u16),
                        abi::AbiType::Uint(256u16),
                    ]),
                    abi::AbiType::Tuple(vec![
                        abi::AbiType::Uint(256u16),
                        abi::AbiType::Uint(256u16),
                    ]),
                    abi::AbiType::Tuple(vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)]),
                    abi::AbiType::Address,
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone().wrap_tuples_as_structs(&[
                    "assetA", "assetB", "nameA", "symbolA", "nameB", "symbolB",
                ]);
                let __p1 = __decoded[1usize].clone().wrap_tuples_as_structs(&[
                    "rateMin",
                    "rateOptimal",
                    "rateMax",
                    "utilOptimal",
                ]);
                let __p2 = __decoded[2usize]
                    .clone()
                    .wrap_tuples_as_structs(&["LTV", "LT"]);
                let __p3 = __decoded[3usize]
                    .clone()
                    .wrap_tuples_as_structs(&["feeBeneficiary", "feePercentage"]);
                let __p4 = __decoded[4usize].clone();
                let __result = self.create_trio_58844(ctx, __p0, __p1, __p2, __p3, __p4)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [55u8, 222u8, 62u8, 239u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.remove_trio_59016(ctx, __p0)?;
                Ok(vec![])
            }
            [41u8, 186u8, 13u8, 26u8] => {
                let __result = self.get_trio_count_59026(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [109u8, 123u8, 96u8, 88u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.get_trio_59065(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [179u8, 64u8, 159u8, 170u8] => {
                let __result = self.__get_flash_loaner();
                Ok(abi::abi_encode_return(&__result))
            }
            [148u8, 253u8, 32u8, 27u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_trios(__p0);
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
impl calls::CallHandler for LendingFactory {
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
impl recon_transpile::dsl::Constructable for LendingFactory {
    fn construct(&mut self, ctx: &mut ExecCtx, _args: Vec<Value>) -> EngineResult<()> {
        self.__constructor(ctx)
    }
}
impl Default for LendingFactory {
    fn default() -> Self {
        Self::new()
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
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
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
        let __cb = recon_transpile :: dsl :: CallBuilder :: new (self . addr , "createTrio((address,address,string,string,string,string),(uint256,uint256,uint256,uint256),(uint256,uint256),(address,uint256),address)") . args (vec ! [p0 , p1 , p2 , p3 , sol_sym_engine :: value :: IntoValue :: into_value (p4)]) ;
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn remove_trio(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "removeTrio(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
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
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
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
