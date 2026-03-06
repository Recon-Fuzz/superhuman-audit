pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IExchange {}
impl IExchange {
    pub fn new() -> Self {
        Self {}
    }
    pub fn usdc_63703(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "usdc")));
        Ok(Value::Default)
    }
    pub fn rate_63708(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "RATE")));
        Ok(Value::Default)
    }
    pub fn swap_et_hfor_usdc_63711(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "swapETHforUSDC"
        )));
        Ok(())
    }
    pub fn swap_usd_cfor_eth_63716(
        &mut self,
        ctx: &mut ExecCtx,
        mut usdcAmount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "swapUSDCforETH"
        )));
        Ok(())
    }
    pub fn __receive(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "")));
        Ok(())
    }
}
