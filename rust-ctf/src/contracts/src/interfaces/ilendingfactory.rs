pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::src::interfaces::iflashloaner::*;
pub use crate::contracts::src::interfaces::ilendingmanager::*;
pub use crate::contracts::src::interfaces::ilendingpool::*;
pub use crate::contracts::src::interfaces::ipriceoracle::*;
use crate::*;
sol_struct ! (AssetInfo { "assetA" : asset_a => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) ; "assetB" : asset_b => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) ; "nameA" : name_a => Value :: String (String :: new ()) => sol_sym_engine :: abi :: AbiType :: String ; "symbolA" : symbol_a => Value :: String (String :: new ()) => sol_sym_engine :: abi :: AbiType :: String ; "nameB" : name_b => Value :: String (String :: new ()) => sol_sym_engine :: abi :: AbiType :: String ; "symbolB" : symbol_b => Value :: String (String :: new ()) => sol_sym_engine :: abi :: AbiType :: String });
sol_struct ! (RateInfo { "rateMin" : rate_min => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "rateOptimal" : rate_optimal => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "rateMax" : rate_max => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "utilOptimal" : util_optimal => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) });
sol_struct ! (PolicyInfo { "LTV" : ltv => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "LT" : lt => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) });
sol_struct ! (FeeInfo { "feeBeneficiary" : fee_beneficiary => Value :: Address (alloy_primitives :: Address :: ZERO) => sol_sym_engine :: abi :: AbiType :: Address ; "feePercentage" : fee_percentage => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) });
sol_struct ! (Trio { "lendingManager" : lending_manager => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) ; "poolA" : pool_a => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) ; "poolB" : pool_b => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) });
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ILendingFactory {}
impl ILendingFactory {
    pub fn new() -> Self {
        Self {}
    }
    pub fn flash_loaner_64489(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "flashLoaner")));
        Ok(Value::Default)
    }
    pub fn trios_64504(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        let mut lendingManager = Value::Default;
        let mut poolA = Value::Default;
        let mut poolB = Value::Default;
        return Err(Revert::error(format!("not implemented: {}", "trios")));
        Ok(Value::Tuple(vec![lendingManager, poolA, poolB]))
    }
    pub fn get_trio_count_64510(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getTrioCount"
        )));
        Ok(Value::Default)
    }
    pub fn get_trio_64525(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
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
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setFlashLoaner"
        )));
        Ok(())
    }
    pub fn remove_trio_64537(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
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
        fn_guard!(ctx, payable, checked);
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
