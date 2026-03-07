pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::IERC20;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IERC20Metadata {}
impl IERC20Metadata {
    pub fn new() -> Self {
        Self {}
    }
    pub fn name_41802(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "name")));
        Ok(Value::Default)
    }
    pub fn symbol_41808(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "symbol")));
        Ok(Value::Default)
    }
    pub fn decimals_41814(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "decimals")));
        Ok(Value::Default)
    }
}
