pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ILotteryStorage {}
impl ILotteryStorage {
    pub fn new() -> Self {
        Self {}
    }
    pub fn usdc_63508(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "usdc")));
    }
    pub fn ticket_price_63513(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "ticketPrice")));
    }
    pub fn max_random_63518(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "MAX_RANDOM")));
    }
    pub fn max_skill_63523(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "MAX_SKILL")));
    }
    pub fn max_winning_63528(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "MAX_WINNING")));
    }
    pub fn redeem_delay_63533(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "REDEEM_DELAY"
        )));
    }
    pub fn tickets_63556(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        let mut id = Value::uint(256u16, U256::ZERO);
        let mut purchaseTime = Value::uint(256u16, U256::ZERO);
        let mut expirationTime = Value::uint(256u16, U256::ZERO);
        let mut redeemed = Value::Bool(false);
        let mut userRandom = Value::String(String::new());
        let mut commitment = Value::fixed_bytes(32u8, &[]);
        let mut revealed = Value::Bool(false);
        let mut randomComponent = Value::uint(256u16, U256::ZERO);
        let mut revealDeadline = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "tickets")));
        Ok(Value::Tuple(vec![
            id,
            purchaseTime,
            expirationTime,
            redeemed,
            userRandom,
            commitment,
            revealed,
            randomComponent,
            revealDeadline,
        ]))
    }
    pub fn next_ticket_id_63561(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "nextTicketId"
        )));
    }
    pub fn commitments_63568(
        &mut self,
        ctx: &mut ExecCtx,
        mut index: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "commitments")));
    }
    pub fn next_commit_index_63573(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "nextCommitIndex"
        )));
    }
    pub fn liquidity_63578(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "liquidity")));
    }
    pub fn pending_withdrawal_amount_63583(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "pendingWithdrawalAmount"
        )));
    }
    pub fn withdrawal_request_time_63588(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "withdrawalRequestTime"
        )));
    }
    pub fn withdrawal_requested_63593(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "withdrawalRequested"
        )));
    }
}
