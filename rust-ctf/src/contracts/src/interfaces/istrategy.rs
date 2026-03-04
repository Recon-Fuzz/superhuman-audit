pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IStrategy {}
impl IStrategy {
    pub fn new() -> Self {
        Self {}
    }
    pub fn invest_63789(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "invest")));
        Ok(())
    }
    pub fn divest_63799(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "divest")));
    }
    pub fn get_balance_63807(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "getBalance")));
    }
}
