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
    pub fn auction_manager_63343(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "auctionManager"
        )));
        Ok(Value::Default)
    }
    pub fn current_strategy_63349(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "currentStrategy"
        )));
        Ok(Value::Default)
    }
    pub fn pending_strategy_63355(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "pendingStrategy"
        )));
        Ok(Value::Default)
    }
    pub fn strategy_timelock_63360(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "strategyTimelock"
        )));
        Ok(Value::Default)
    }
    pub fn timelock_duration_63365(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "TIMELOCK_DURATION"
        )));
        Ok(Value::Default)
    }
    pub fn set_auction_manager_63371(
        &mut self,
        ctx: &mut ExecCtx,
        mut _auctionManager: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setAuctionManager"
        )));
        Ok(())
    }
    pub fn propose_strategy_63377(
        &mut self,
        ctx: &mut ExecCtx,
        mut _newStrategy: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "proposeStrategy"
        )));
        Ok(())
    }
    pub fn update_strategy_63380(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "updateStrategy"
        )));
        Ok(())
    }
    pub fn set_approval_for_erc20_63386(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setApprovalForERC20"
        )));
        Ok(())
    }
    pub fn set_approval_for_nft_63394(
        &mut self,
        ctx: &mut ExecCtx,
        mut nftContract: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setApprovalForNFT"
        )));
        Ok(())
    }
    pub fn get_total_underlying_63402(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getTotalUnderlying"
        )));
        Ok(Value::Default)
    }
    pub fn invest_63410(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "invest")));
        Ok(())
    }
    pub fn divest_63420(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "divest")));
        Ok(Value::Default)
    }
    pub fn emit_strategy_change_proposed_63427(
        &self,
        ctx: &mut ExecCtx,
        newStrategy: &Value,
        timelock: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "StrategyChangeProposed",
            "",
            &[],
            &[
                ("newStrategy", newStrategy.clone()),
                ("timelock", timelock.clone()),
            ],
        )
    }
    pub fn emit_strategy_changed_63432(
        &self,
        ctx: &mut ExecCtx,
        newStrategy: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "StrategyChanged",
            "",
            &[],
            &[("newStrategy", newStrategy.clone())],
        )
    }
    pub fn emit_funds_invested_63439(
        &self,
        ctx: &mut ExecCtx,
        token: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "FundsInvested",
            "",
            &[("token", token.clone())],
            &[("amount", amount.clone())],
        )
    }
    pub fn emit_funds_divested_63446(
        &self,
        ctx: &mut ExecCtx,
        token: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "FundsDivested",
            "",
            &[("token", token.clone())],
            &[("amount", amount.clone())],
        )
    }
}
