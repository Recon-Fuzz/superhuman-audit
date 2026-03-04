pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::src::interfaces::ilendingpool::*;
pub use crate::contracts::src::interfaces::ipriceoracle::*;
use crate::*;
pub mod AssetType {
    pub const A: u8 = 0u8;
    pub const B: u8 = 1u8;
    pub const COUNT: u8 = 2u8;
}
pub mod Position {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert(
            "collateralAShares".to_string(),
            Value::uint(256u16, U256::ZERO),
        );
        map.insert(
            "normalizedBorrowB".to_string(),
            Value::uint(256u16, U256::ZERO),
        );
        map.insert(
            "collateralBShares".to_string(),
            Value::uint(256u16, U256::ZERO),
        );
        map.insert(
            "normalizedBorrowA".to_string(),
            Value::uint(256u16, U256::ZERO),
        );
        Value::Struct(map)
    }
    pub fn new(
        collateral_a_shares: impl IntoValue,
        normalized_borrow_b: impl IntoValue,
        collateral_b_shares: impl IntoValue,
        normalized_borrow_a: impl IntoValue,
    ) -> Value {
        let mut map = IndexMap::new();
        map.insert(
            "collateralAShares".to_string(),
            IntoValue::into_value(collateral_a_shares),
        );
        map.insert(
            "normalizedBorrowB".to_string(),
            IntoValue::into_value(normalized_borrow_b),
        );
        map.insert(
            "collateralBShares".to_string(),
            IntoValue::into_value(collateral_b_shares),
        );
        map.insert(
            "normalizedBorrowA".to_string(),
            IntoValue::into_value(normalized_borrow_a),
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
            map.insert("collateralAShares".to_string(), values[0usize].clone());
            map.insert("normalizedBorrowB".to_string(), values[1usize].clone());
            map.insert("collateralBShares".to_string(), values[2usize].clone());
            map.insert("normalizedBorrowA".to_string(), values[3usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &[
        "collateralAShares",
        "normalizedBorrowB",
        "collateralBShares",
        "normalizedBorrowA",
    ];
}
pub mod PoolInfo {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("pool".to_string(), Value::Default);
        map.insert("asset".to_string(), Value::Default);
        map.insert("debtors".to_string(), Value::Array(Vec::new()));
        map.insert("isDebtor".to_string(), mapping::value_mapping_default());
        Value::Struct(map)
    }
    pub fn new(
        pool: impl IntoValue,
        asset: impl IntoValue,
        debtors: impl IntoValue,
        is_debtor: impl IntoValue,
    ) -> Value {
        let mut map = IndexMap::new();
        map.insert("pool".to_string(), IntoValue::into_value(pool));
        map.insert("asset".to_string(), IntoValue::into_value(asset));
        map.insert("debtors".to_string(), IntoValue::into_value(debtors));
        map.insert("isDebtor".to_string(), IntoValue::into_value(is_debtor));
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
                sol_sym_engine::abi::AbiType::Array(Box::new(
                    sol_sym_engine::abi::AbiType::Address,
                )),
                sol_sym_engine::abi::AbiType::Uint(256),
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("pool".to_string(), values[0usize].clone());
            map.insert("asset".to_string(), values[1usize].clone());
            map.insert("debtors".to_string(), values[2usize].clone());
            map.insert("isDebtor".to_string(), values[3usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["pool", "asset", "debtors", "isDebtor"];
}
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ILendingManager {}
impl ILendingManager {
    pub fn new() -> Self {
        Self {}
    }
    pub fn pool_a_62859(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "poolA")));
    }
    pub fn pool_b_62865(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "poolB")));
    }
    pub fn asset_a_62871(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "assetA")));
    }
    pub fn asset_b_62877(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "assetB")));
    }
    pub fn ltv_62882(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "LTV")));
    }
    pub fn lt_62887(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "LT")));
    }
    pub fn price_oracle_62893(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "priceOracle")));
    }
    pub fn pools_set_62898(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "poolsSet")));
    }
    pub fn min_collateral_usd_62903(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "MIN_COLLATERAL_USD"
        )));
    }
    pub fn debtors_a_62910(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "debtorsA")));
    }
    pub fn debtors_b_62917(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "debtorsB")));
    }
    pub fn positions_62930(&mut self, ctx: &mut ExecCtx, mut user: Value) -> EngineResult<Value> {
        let mut collateralAShares = Value::uint(256u16, U256::ZERO);
        let mut normalizedBorrowB = Value::uint(256u16, U256::ZERO);
        let mut collateralBShares = Value::uint(256u16, U256::ZERO);
        let mut normalizedBorrowA = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "positions")));
        Ok(Value::Tuple(vec![
            collateralAShares,
            normalizedBorrowB,
            collateralBShares,
            normalizedBorrowA,
        ]))
    }
    pub fn is_debtor_a_62937(&mut self, ctx: &mut ExecCtx, mut user: Value) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "isDebtorA")));
    }
    pub fn is_debtor_b_62944(&mut self, ctx: &mut ExecCtx, mut user: Value) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "isDebtorB")));
    }
    pub fn get_debt_62954(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut user: Value,
    ) -> EngineResult<Value> {
        let mut actualDebt = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "getDebt")));
        Ok(actualDebt)
    }
    pub fn can_liquidate_62964(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut target: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "canLiquidate"
        )));
    }
    pub fn is_bad_debt_62974(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut target: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "isBadDebt")));
    }
    pub fn get_liquidatable_62989(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
    ) -> EngineResult<Value> {
        let mut users = Value::Array(Vec::new());
        let mut collateralShares = Value::Array(Vec::new());
        let mut debtAmounts = Value::Array(Vec::new());
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getLiquidatable"
        )));
        Ok(Value::Tuple(vec![users, collateralShares, debtAmounts]))
    }
    pub fn set_pools_62998(
        &mut self,
        ctx: &mut ExecCtx,
        mut poolA_: Value,
        mut poolB_: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "setPools")));
        Ok(())
    }
    pub fn lock_collateral_63006(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut shares: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "lockCollateral"
        )));
        Ok(())
    }
    pub fn unlock_collateral_63014(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut shares: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "unlockCollateral"
        )));
        Ok(())
    }
    pub fn borrow_63022(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "borrow")));
        Ok(())
    }
    pub fn repay_63030(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "repay")));
        Ok(())
    }
    pub fn liquidate_63040(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut target: Value,
    ) -> EngineResult<Value> {
        let mut collateralShares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "liquidate")));
        Ok(collateralShares)
    }
    pub fn emit_locked_collateral_63049(
        &self,
        ctx: &mut ExecCtx,
        user: &Value,
        asset: &Value,
        shares: &Value,
    ) {
        events::emit_event(
            ctx,
            "LockedCollateral",
            "",
            &[("user", user.clone()), ("asset", asset.clone())],
            &[("shares", shares.clone())],
        );
    }
    pub fn emit_unlocked_collateral_63058(
        &self,
        ctx: &mut ExecCtx,
        user: &Value,
        asset: &Value,
        shares: &Value,
    ) {
        events::emit_event(
            ctx,
            "UnlockedCollateral",
            "",
            &[("user", user.clone()), ("asset", asset.clone())],
            &[("shares", shares.clone())],
        );
    }
    pub fn emit_borrowed_63067(
        &self,
        ctx: &mut ExecCtx,
        user: &Value,
        asset: &Value,
        amount: &Value,
    ) {
        events::emit_event(
            ctx,
            "Borrowed",
            "",
            &[("user", user.clone()), ("asset", asset.clone())],
            &[("amount", amount.clone())],
        );
    }
    pub fn emit_repaid_63076(
        &self,
        ctx: &mut ExecCtx,
        user: &Value,
        asset: &Value,
        amount: &Value,
    ) {
        events::emit_event(
            ctx,
            "Repaid",
            "",
            &[("user", user.clone()), ("asset", asset.clone())],
            &[("amount", amount.clone())],
        );
    }
    pub fn emit_liquidation_63092(
        &self,
        ctx: &mut ExecCtx,
        liquidator: &Value,
        target: &Value,
        debtAsset: &Value,
        debtRepaid: &Value,
        collateralAsset: &Value,
        collateralSeized: &Value,
    ) {
        events::emit_event(
            ctx,
            "Liquidation",
            "",
            &[
                ("liquidator", liquidator.clone()),
                ("target", target.clone()),
            ],
            &[
                ("debtAsset", debtAsset.clone()),
                ("debtRepaid", debtRepaid.clone()),
                ("collateralAsset", collateralAsset.clone()),
                ("collateralSeized", collateralSeized.clone()),
            ],
        );
    }
}
