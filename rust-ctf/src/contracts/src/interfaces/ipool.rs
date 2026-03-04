pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::IERC20;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IPool {}
impl IPool {
    pub fn new() -> Self {
        Self {}
    }
    pub fn calculate_liquidity_addition_63611(
        &mut self,
        ctx: &mut ExecCtx,
        mut currentBalances: Value,
        mut amountsSupplied: Value,
        mut lpTotalSupply: Value,
    ) -> EngineResult<Value> {
        let mut lpMint = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "calculateLiquidityAddition"
        )));
        Ok(lpMint)
    }
    pub fn calculate_liquidity_removal_63624(
        &mut self,
        ctx: &mut ExecCtx,
        mut currentBalances: Value,
        mut lpAmount: Value,
        mut lpTotalSupply: Value,
    ) -> EngineResult<Value> {
        let mut amountsOut = Value::Array(Vec::new());
        return Err(Revert::error(format!(
            "not implemented: {}",
            "calculateLiquidityRemoval"
        )));
        Ok(amountsOut)
    }
    pub fn compute_swap_amount_63640(
        &mut self,
        ctx: &mut ExecCtx,
        mut currentBalances: Value,
        mut inputAmount: Value,
        mut tokenIn: Value,
        mut tokenOut: Value,
    ) -> EngineResult<Value> {
        let mut outputAmount = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "computeSwapAmount"
        )));
        Ok(outputAmount)
    }
    pub fn pool_name_63645(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "poolName")));
    }
}
