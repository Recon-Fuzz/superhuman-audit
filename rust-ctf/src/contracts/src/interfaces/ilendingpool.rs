use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: ierc4626 :: * ; pub use crate :: contracts :: src :: interfaces :: ilendingmanager :: * ; pub use crate :: contracts :: src :: interfaces :: iflashloaner :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ILendingPool {}
impl ILendingPool {
    pub fn new() -> Self {
        Self {}
    }
    pub fn rate_min_64879(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "rateMin")));
        Ok(Value::Default)
    }
    pub fn rate_optimal_64884(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "rateOptimal")));
        Ok(Value::Default)
    }
    pub fn rate_max_64889(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "rateMax")));
        Ok(Value::Default)
    }
    pub fn util_optimal_64894(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "utilOptimal")));
        Ok(Value::Default)
    }
    pub fn index_64899(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "index")));
        Ok(Value::Default)
    }
    pub fn last_update_64904(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "lastUpdate")));
        Ok(Value::Default)
    }
    pub fn total_borrow_normalized_64909(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "totalBorrowNormalized"
        )));
        Ok(Value::Default)
    }
    pub fn lending_manager_64915(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "lendingManager"
        )));
        Ok(Value::Default)
    }
    pub fn fee_beneficiary_64920(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "feeBeneficiary"
        )));
        Ok(Value::Default)
    }
    pub fn fee_percentage_64925(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "feePercentage"
        )));
        Ok(Value::Default)
    }
    pub fn flashloan_contract_64931(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "flashloanContract"
        )));
        Ok(Value::Default)
    }
    pub fn get_cash_64936(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "getCash")));
        Ok(Value::Default)
    }
    pub fn get_annual_rate_64941(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getAnnualRate"
        )));
        Ok(Value::Default)
    }
    pub fn update_index_64944(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "updateIndex")));
        Ok(())
    }
    pub fn borrow_64951(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
        mut to: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "borrow")));
        Ok(())
    }
    pub fn repay_64956(&mut self, ctx: &mut ExecCtx, mut amount: Value) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "repay")));
        Ok(())
    }
    pub fn flashloan_withdraw_64963(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "flashloanWithdraw"
        )));
        Ok(Value::Default)
    }
    pub fn flashloan_return_64968(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "flashloanReturn"
        )));
        Ok(())
    }
    pub fn is_flashloan_active_64973(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "isFlashloanActive"
        )));
        Ok(Value::Default)
    }
}
