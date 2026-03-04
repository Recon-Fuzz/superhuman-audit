pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc721::ierc721::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc721::ierc721receiver::*;
pub use crate::contracts::src::interfaces::iauctionmanager::*;
pub use crate::contracts::src::interfaces::istrategy::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IAuctionVault {}
impl IAuctionVault {
    pub fn new() -> Self {
        Self {}
    }
    pub fn auction_manager_61571(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "auctionManager"
        )));
    }
    pub fn current_strategy_61577(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "currentStrategy"
        )));
    }
    pub fn pending_strategy_61583(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "pendingStrategy"
        )));
    }
    pub fn strategy_timelock_61588(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "strategyTimelock"
        )));
    }
    pub fn timelock_duration_61593(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "TIMELOCK_DURATION"
        )));
    }
    pub fn set_auction_manager_61599(
        &mut self,
        ctx: &mut ExecCtx,
        mut _auctionManager: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setAuctionManager"
        )));
        Ok(())
    }
    pub fn propose_strategy_61605(
        &mut self,
        ctx: &mut ExecCtx,
        mut _newStrategy: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "proposeStrategy"
        )));
        Ok(())
    }
    pub fn update_strategy_61608(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "updateStrategy"
        )));
        Ok(())
    }
    pub fn set_approval_for_erc20_61614(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setApprovalForERC20"
        )));
        Ok(())
    }
    pub fn set_approval_for_nft_61622(
        &mut self,
        ctx: &mut ExecCtx,
        mut nftContract: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setApprovalForNFT"
        )));
        Ok(())
    }
    pub fn get_total_underlying_61630(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getTotalUnderlying"
        )));
    }
    pub fn invest_61638(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "invest")));
        Ok(())
    }
    pub fn divest_61648(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "divest")));
    }
    pub fn emit_strategy_change_proposed_61655(
        &self,
        ctx: &mut ExecCtx,
        newStrategy: &Value,
        timelock: &Value,
    ) {
        events::emit_event(
            ctx,
            "StrategyChangeProposed",
            "",
            &[],
            &[
                ("newStrategy", newStrategy.clone()),
                ("timelock", timelock.clone()),
            ],
        );
    }
    pub fn emit_strategy_changed_61660(&self, ctx: &mut ExecCtx, newStrategy: &Value) {
        events::emit_event(
            ctx,
            "StrategyChanged",
            "",
            &[],
            &[("newStrategy", newStrategy.clone())],
        );
    }
    pub fn emit_funds_invested_61667(&self, ctx: &mut ExecCtx, token: &Value, amount: &Value) {
        events::emit_event(
            ctx,
            "FundsInvested",
            "",
            &[("token", token.clone())],
            &[("amount", amount.clone())],
        );
    }
    pub fn emit_funds_divested_61674(&self, ctx: &mut ExecCtx, token: &Value, amount: &Value) {
        events::emit_event(
            ctx,
            "FundsDivested",
            "",
            &[("token", token.clone())],
            &[("amount", amount.clone())],
        );
    }
}
