pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IPriceOracle {}
impl IPriceOracle {
    pub fn new() -> Self {
        Self {}
    }
    pub fn set_price_65431(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
        mut price: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "setPrice")));
        Ok(())
    }
    pub fn get_price_65440(&mut self, ctx: &mut ExecCtx, mut asset: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "getPrice")));
        Ok(Value::Default)
    }
    pub fn emit_price_set_65447(
        &self,
        ctx: &mut ExecCtx,
        asset: &Value,
        price: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "PriceSet",
            "",
            &[("asset", asset.clone())],
            &[("price", price.clone())],
        )
    }
}
