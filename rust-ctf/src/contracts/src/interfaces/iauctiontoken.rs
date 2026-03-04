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
    pub fn base_61517(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "BASE")));
    }
    pub fn underlying_61523(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "underlying")));
    }
    pub fn vault_61529(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "vault")));
    }
    pub fn auction_manager_61535(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "auctionManager"
        )));
    }
    pub fn current_scaling_factor_61540(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "currentScalingFactor"
        )));
    }
    pub fn mint_61547(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut externalAmount: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "mint")));
        Ok(())
    }
    pub fn burn_61554(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut externalAmount: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "burn")));
        Ok(())
    }
}
