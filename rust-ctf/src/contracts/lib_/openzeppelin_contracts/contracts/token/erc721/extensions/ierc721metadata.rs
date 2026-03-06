pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc721::ierc721::IERC721;
use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::introspection::ierc165::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IERC721Metadata {}
impl IERC721Metadata {
    pub fn new() -> Self {
        Self {}
    }
    pub fn name_43390(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "name")));
        Ok(Value::Default)
    }
    pub fn symbol_43396(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "symbol")));
        Ok(Value::Default)
    }
    pub fn token_uri_43404(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "tokenURI")));
        Ok(Value::Default)
    }
}
