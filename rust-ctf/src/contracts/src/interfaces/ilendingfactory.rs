pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::src::interfaces::iflashloaner::*;
pub use crate::contracts::src::interfaces::ilendingmanager::*;
pub use crate::contracts::src::interfaces::ilendingpool::*;
pub use crate::contracts::src::interfaces::ipriceoracle::*;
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
pub struct ILendingFactory {}
impl ILendingFactory {
    pub fn new() -> Self {
        Self {}
    }
    pub fn flash_loaner_64489(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "flashLoaner")));
        Ok(Value::Default)
    }
    pub fn trios_64504(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut lendingManager = Value::Default;
        let mut poolA = Value::Default;
        let mut poolB = Value::Default;
        return Err(Revert::error(format!("not implemented: {}", "trios")));
        Ok(Value::Tuple(vec![lendingManager, poolA, poolB]))
    }
    pub fn get_trio_count_64510(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getTrioCount"
        )));
        Ok(Value::Default)
    }
    pub fn get_trio_64525(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut lendingManager = Value::Default;
        let mut poolA = Value::Default;
        let mut poolB = Value::Default;
        return Err(Revert::error(format!("not implemented: {}", "getTrio")));
        Ok(Value::Tuple(vec![lendingManager, poolA, poolB]))
    }
    pub fn set_flash_loaner_64531(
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
    pub fn remove_trio_64537(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "removeTrio")));
        Ok(())
    }
    pub fn create_trio_64565(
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
}
