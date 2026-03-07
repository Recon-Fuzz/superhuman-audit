pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::src::interfaces::ilendingpool::*;
pub use crate::contracts::src::interfaces::ipriceoracle::*;
use crate::*;
pub mod AssetType {
    pub const A: u8 = 0u8;
    pub const B: u8 = 1u8;
    pub const COUNT: u8 = 2u8;
}
sol_struct ! (Position { "collateralAShares" : collateral_a_shares => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "normalizedBorrowB" : normalized_borrow_b => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "collateralBShares" : collateral_b_shares => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "normalizedBorrowA" : normalized_borrow_a => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) });
sol_struct ! (PoolInfo { "pool" : pool => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) ; "asset" : asset => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) ; "debtors" : debtors => Value :: Array (Vec :: new ()) => sol_sym_engine :: abi :: AbiType :: Array (Box :: new (sol_sym_engine :: abi :: AbiType :: Address)) ; "isDebtor" : is_debtor => mapping :: value_mapping_default () => sol_sym_engine :: abi :: AbiType :: Uint (256) });
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ILendingManager {}
impl ILendingManager {
    pub fn new() -> Self {
        Self {}
    }
    pub fn pool_a_64631(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "poolA")));
        Ok(Value::Default)
    }
    pub fn pool_b_64637(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "poolB")));
        Ok(Value::Default)
    }
    pub fn asset_a_64643(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "assetA")));
        Ok(Value::Default)
    }
    pub fn asset_b_64649(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "assetB")));
        Ok(Value::Default)
    }
    pub fn ltv_64654(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "LTV")));
        Ok(Value::Default)
    }
    pub fn lt_64659(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "LT")));
        Ok(Value::Default)
    }
    pub fn price_oracle_64665(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "priceOracle")));
        Ok(Value::Default)
    }
    pub fn pools_set_64670(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "poolsSet")));
        Ok(Value::Default)
    }
    pub fn min_collateral_usd_64675(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "MIN_COLLATERAL_USD"
        )));
        Ok(Value::Default)
    }
    pub fn debtors_a_64682(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "debtorsA")));
        Ok(Value::Default)
    }
    pub fn debtors_b_64689(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "debtorsB")));
        Ok(Value::Default)
    }
    pub fn positions_64702(&mut self, ctx: &mut ExecCtx, mut user: Value) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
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
    pub fn is_debtor_a_64709(&mut self, ctx: &mut ExecCtx, mut user: Value) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "isDebtorA")));
        Ok(Value::Default)
    }
    pub fn is_debtor_b_64716(&mut self, ctx: &mut ExecCtx, mut user: Value) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "isDebtorB")));
        Ok(Value::Default)
    }
    pub fn get_debt_64726(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut user: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        let mut actualDebt = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "getDebt")));
        Ok(actualDebt)
    }
    pub fn can_liquidate_64736(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut target: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "canLiquidate"
        )));
        Ok(Value::Default)
    }
    pub fn is_bad_debt_64746(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut target: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "isBadDebt")));
        Ok(Value::Default)
    }
    pub fn get_liquidatable_64761(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        let mut users = Value::Array(Vec::new());
        let mut collateralShares = Value::Array(Vec::new());
        let mut debtAmounts = Value::Array(Vec::new());
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getLiquidatable"
        )));
        Ok(Value::Tuple(vec![users, collateralShares, debtAmounts]))
    }
    pub fn set_pools_64770(
        &mut self,
        ctx: &mut ExecCtx,
        mut poolA_: Value,
        mut poolB_: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "setPools")));
        Ok(())
    }
    pub fn lock_collateral_64778(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut shares: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "lockCollateral"
        )));
        Ok(())
    }
    pub fn unlock_collateral_64786(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut shares: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "unlockCollateral"
        )));
        Ok(())
    }
    pub fn borrow_64794(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "borrow")));
        Ok(())
    }
    pub fn repay_64802(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "repay")));
        Ok(())
    }
    pub fn liquidate_64812(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut target: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        let mut collateralShares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "liquidate")));
        Ok(collateralShares)
    }
    pub fn emit_locked_collateral_64821(
        &self,
        ctx: &mut ExecCtx,
        user: &Value,
        asset: &Value,
        shares: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "LockedCollateral",
            "",
            &[("user", user.clone()), ("asset", asset.clone())],
            &[("shares", shares.clone())],
        )
    }
    pub fn emit_unlocked_collateral_64830(
        &self,
        ctx: &mut ExecCtx,
        user: &Value,
        asset: &Value,
        shares: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "UnlockedCollateral",
            "",
            &[("user", user.clone()), ("asset", asset.clone())],
            &[("shares", shares.clone())],
        )
    }
    pub fn emit_borrowed_64839(
        &self,
        ctx: &mut ExecCtx,
        user: &Value,
        asset: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Borrowed",
            "",
            &[("user", user.clone()), ("asset", asset.clone())],
            &[("amount", amount.clone())],
        )
    }
    pub fn emit_repaid_64848(
        &self,
        ctx: &mut ExecCtx,
        user: &Value,
        asset: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Repaid",
            "",
            &[("user", user.clone()), ("asset", asset.clone())],
            &[("amount", amount.clone())],
        )
    }
    pub fn emit_liquidation_64864(
        &self,
        ctx: &mut ExecCtx,
        liquidator: &Value,
        target: &Value,
        debtAsset: &Value,
        debtRepaid: &Value,
        collateralAsset: &Value,
        collateralSeized: &Value,
    ) -> EngineResult<()> {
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
        )
    }
}
