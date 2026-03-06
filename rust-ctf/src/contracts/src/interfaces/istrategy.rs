pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IStrategy {}
impl IStrategy {
    pub fn new() -> Self {
        Self {}
    }
    pub fn invest_65561(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "invest")));
        Ok(())
    }
    pub fn divest_65571(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "divest")));
        Ok(Value::Default)
    }
    pub fn get_balance_65579(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "getBalance")));
        Ok(Value::Default)
    }
}
