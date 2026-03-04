pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::src::interfaces::icommunityinsurance::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IRewardDistributor {}
impl IRewardDistributor {
    pub fn new() -> Self {
        Self {}
    }
    pub fn community_insurance_63686(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "communityInsurance"
        )));
    }
    pub fn reward_token_63692(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "rewardToken")));
    }
    pub fn reward_rate_63697(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "rewardRate")));
    }
    pub fn optimal_supply_63702(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "optimalSupply"
        )));
    }
    pub fn last_update_time_63707(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "lastUpdateTime"
        )));
    }
    pub fn reward_per_token_stored_63712(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "rewardPerTokenStored"
        )));
    }
    pub fn user_reward_per_token_paid_63719(
        &mut self,
        ctx: &mut ExecCtx,
        mut user: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "userRewardPerTokenPaid"
        )));
    }
    pub fn rewards_63726(&mut self, ctx: &mut ExecCtx, mut user: Value) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "rewards")));
    }
    pub fn update_reward_63735(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut userFree: Value,
        mut totalFree: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "updateReward"
        )));
        Ok(())
    }
    pub fn set_reward_rate_63740(
        &mut self,
        ctx: &mut ExecCtx,
        mut rate: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setRewardRate"
        )));
        Ok(())
    }
    pub fn set_optimal_supply_63745(
        &mut self,
        ctx: &mut ExecCtx,
        mut _optimalSupply: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setOptimalSupply"
        )));
        Ok(())
    }
    pub fn claim_reward_63748(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "claimReward")));
        Ok(())
    }
    pub fn fund_63753(&mut self, ctx: &mut ExecCtx, mut amount: Value) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "fund")));
        Ok(())
    }
    pub fn emit_reward_rate_updated_63757(&self, ctx: &mut ExecCtx, newRate: &Value) {
        events::emit_event(
            ctx,
            "RewardRateUpdated",
            "",
            &[],
            &[("newRate", newRate.clone())],
        );
    }
    pub fn emit_optimal_supply_updated_63761(&self, ctx: &mut ExecCtx, newOptimalSupply: &Value) {
        events::emit_event(
            ctx,
            "OptimalSupplyUpdated",
            "",
            &[],
            &[("newOptimalSupply", newOptimalSupply.clone())],
        );
    }
    pub fn emit_reward_paid_63767(&self, ctx: &mut ExecCtx, user: &Value, reward: &Value) {
        events::emit_event(
            ctx,
            "RewardPaid",
            "",
            &[("user", user.clone())],
            &[("reward", reward.clone())],
        );
    }
    pub fn emit_community_insurance_set_63771(
        &self,
        ctx: &mut ExecCtx,
        newCommunityInsurance: &Value,
    ) {
        events::emit_event(
            ctx,
            "CommunityInsuranceSet",
            "",
            &[("newCommunityInsurance", newCommunityInsurance.clone())],
            &[],
        );
    }
    pub fn emit_log_uint_63777(&self, ctx: &mut ExecCtx, who: &Value, value: &Value) {
        events::emit_event(
            ctx,
            "logUint",
            "",
            &[],
            &[("who", who.clone()), ("value", value.clone())],
        );
    }
}
