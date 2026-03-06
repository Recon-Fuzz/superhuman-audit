pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::src::interfaces::iauctionmanager::*;
pub use crate::contracts::src::interfaces::iauctionvault::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IAuctionToken {}
impl IAuctionToken {
    pub fn new() -> Self {
        Self {}
    }
    pub fn base_63289(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "BASE")));
        Ok(Value::Default)
    }
    pub fn underlying_63295(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "underlying")));
        Ok(Value::Default)
    }
    pub fn vault_63301(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "vault")));
        Ok(Value::Default)
    }
    pub fn auction_manager_63307(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "auctionManager"
        )));
        Ok(Value::Default)
    }
    pub fn current_scaling_factor_63312(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "currentScalingFactor"
        )));
        Ok(Value::Default)
    }
    pub fn mint_63319(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut externalAmount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "mint")));
        Ok(())
    }
    pub fn burn_63326(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut externalAmount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "burn")));
        Ok(())
    }
}
