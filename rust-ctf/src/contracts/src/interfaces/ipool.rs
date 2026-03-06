pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::IERC20;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IPool {}
impl IPool {
    pub fn new() -> Self {
        Self {}
    }
    pub fn calculate_liquidity_addition_65383(
        &mut self,
        ctx: &mut ExecCtx,
        mut currentBalances: Value,
        mut amountsSupplied: Value,
        mut lpTotalSupply: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut lpMint = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "calculateLiquidityAddition"
        )));
        Ok(lpMint)
    }
    pub fn calculate_liquidity_removal_65396(
        &mut self,
        ctx: &mut ExecCtx,
        mut currentBalances: Value,
        mut lpAmount: Value,
        mut lpTotalSupply: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut amountsOut = Value::Array(Vec::new());
        return Err(Revert::error(format!(
            "not implemented: {}",
            "calculateLiquidityRemoval"
        )));
        Ok(amountsOut)
    }
    pub fn compute_swap_amount_65412(
        &mut self,
        ctx: &mut ExecCtx,
        mut currentBalances: Value,
        mut inputAmount: Value,
        mut tokenIn: Value,
        mut tokenOut: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut outputAmount = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "computeSwapAmount"
        )));
        Ok(outputAmount)
    }
    pub fn pool_name_65417(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "poolName")));
        Ok(Value::Default)
    }
}
