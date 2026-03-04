pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IExchange {}
impl IExchange {
    pub fn new() -> Self {
        Self {}
    }
    pub fn usdc_61931(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "usdc")));
    }
    pub fn rate_61936(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "RATE")));
    }
    pub fn swap_et_hfor_usdc_61939(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "swapETHforUSDC"
        )));
        Ok(())
    }
    pub fn swap_usd_cfor_eth_61944(
        &mut self,
        ctx: &mut ExecCtx,
        mut usdcAmount: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "swapUSDCforETH"
        )));
        Ok(())
    }
    pub fn __receive(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "")));
        Ok(())
    }
}
