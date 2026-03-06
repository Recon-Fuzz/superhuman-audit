pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc721::ierc721::*;
use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::introspection::ierc165::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ILotteryCommon {}
impl ILotteryCommon {
    pub fn new() -> Self {
        Self {}
    }
    pub fn get_base_prize_65211(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getBasePrize"
        )));
        Ok(Value::Default)
    }
}
