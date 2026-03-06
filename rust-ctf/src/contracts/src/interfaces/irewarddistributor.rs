pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::src::interfaces::icommunityinsurance::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IRewardDistributor {}
impl IRewardDistributor {
    pub fn new() -> Self {
        Self {}
    }
    pub fn community_insurance_65458(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "communityInsurance"
        )));
        Ok(Value::Default)
    }
    pub fn reward_token_65464(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "rewardToken")));
        Ok(Value::Default)
    }
    pub fn reward_rate_65469(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "rewardRate")));
        Ok(Value::Default)
    }
    pub fn optimal_supply_65474(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "optimalSupply"
        )));
        Ok(Value::Default)
    }
    pub fn last_update_time_65479(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "lastUpdateTime"
        )));
        Ok(Value::Default)
    }
    pub fn reward_per_token_stored_65484(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "rewardPerTokenStored"
        )));
        Ok(Value::Default)
    }
    pub fn user_reward_per_token_paid_65491(
        &mut self,
        ctx: &mut ExecCtx,
        mut user: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "userRewardPerTokenPaid"
        )));
        Ok(Value::Default)
    }
    pub fn rewards_65498(&mut self, ctx: &mut ExecCtx, mut user: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "rewards")));
        Ok(Value::Default)
    }
    pub fn update_reward_65507(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut userFree: Value,
        mut totalFree: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "updateReward"
        )));
        Ok(())
    }
    pub fn set_reward_rate_65512(
        &mut self,
        ctx: &mut ExecCtx,
        mut rate: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setRewardRate"
        )));
        Ok(())
    }
    pub fn set_optimal_supply_65517(
        &mut self,
        ctx: &mut ExecCtx,
        mut _optimalSupply: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setOptimalSupply"
        )));
        Ok(())
    }
    pub fn claim_reward_65520(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "claimReward")));
        Ok(())
    }
    pub fn fund_65525(&mut self, ctx: &mut ExecCtx, mut amount: Value) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "fund")));
        Ok(())
    }
    pub fn emit_reward_rate_updated_65529(
        &self,
        ctx: &mut ExecCtx,
        newRate: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "RewardRateUpdated",
            "",
            &[],
            &[("newRate", newRate.clone())],
        )
    }
    pub fn emit_optimal_supply_updated_65533(
        &self,
        ctx: &mut ExecCtx,
        newOptimalSupply: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "OptimalSupplyUpdated",
            "",
            &[],
            &[("newOptimalSupply", newOptimalSupply.clone())],
        )
    }
    pub fn emit_reward_paid_65539(
        &self,
        ctx: &mut ExecCtx,
        user: &Value,
        reward: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "RewardPaid",
            "",
            &[("user", user.clone())],
            &[("reward", reward.clone())],
        )
    }
    pub fn emit_community_insurance_set_65543(
        &self,
        ctx: &mut ExecCtx,
        newCommunityInsurance: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "CommunityInsuranceSet",
            "",
            &[("newCommunityInsurance", newCommunityInsurance.clone())],
            &[],
        )
    }
    pub fn emit_log_uint_65549(
        &self,
        ctx: &mut ExecCtx,
        who: &Value,
        value: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "logUint",
            "",
            &[],
            &[("who", who.clone()), ("value", value.clone())],
        )
    }
}
