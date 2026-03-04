use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: ierc4626 :: * ; pub use crate :: contracts :: src :: interfaces :: ilendingmanager :: * ; pub use crate :: contracts :: src :: interfaces :: iflashloaner :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ILendingPool {}
impl ILendingPool {
    pub fn new() -> Self {
        Self {}
    }
    pub fn rate_min_63107(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "rateMin")));
    }
    pub fn rate_optimal_63112(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "rateOptimal")));
    }
    pub fn rate_max_63117(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "rateMax")));
    }
    pub fn util_optimal_63122(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "utilOptimal")));
    }
    pub fn index_63127(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "index")));
    }
    pub fn last_update_63132(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "lastUpdate")));
    }
    pub fn total_borrow_normalized_63137(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "totalBorrowNormalized"
        )));
    }
    pub fn lending_manager_63143(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "lendingManager"
        )));
    }
    pub fn fee_beneficiary_63148(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "feeBeneficiary"
        )));
    }
    pub fn fee_percentage_63153(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "feePercentage"
        )));
    }
    pub fn flashloan_contract_63159(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "flashloanContract"
        )));
    }
    pub fn get_cash_63164(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "getCash")));
    }
    pub fn get_annual_rate_63169(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getAnnualRate"
        )));
    }
    pub fn update_index_63172(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "updateIndex")));
        Ok(())
    }
    pub fn borrow_63179(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
        mut to: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "borrow")));
        Ok(())
    }
    pub fn repay_63184(&mut self, ctx: &mut ExecCtx, mut amount: Value) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "repay")));
        Ok(())
    }
    pub fn flashloan_withdraw_63191(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "flashloanWithdraw"
        )));
    }
    pub fn flashloan_return_63196(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "flashloanReturn"
        )));
        Ok(())
    }
    pub fn is_flashloan_active_63201(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "isFlashloanActive"
        )));
    }
}
