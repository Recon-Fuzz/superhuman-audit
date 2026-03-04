use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IERC20 {}
impl IERC20 {
    pub fn new() -> Self {
        Self {}
    }
    pub fn emit_transfer_40884(&self, ctx: &mut ExecCtx, from: &Value, to: &Value, value: &Value) {
        events::emit_event(
            ctx,
            "Transfer",
            "",
            &[("from", from.clone()), ("to", to.clone())],
            &[("value", value.clone())],
        );
    }
    pub fn emit_approval_40893(
        &self,
        ctx: &mut ExecCtx,
        owner: &Value,
        spender: &Value,
        value: &Value,
    ) {
        events::emit_event(
            ctx,
            "Approval",
            "",
            &[("owner", owner.clone()), ("spender", spender.clone())],
            &[("value", value.clone())],
        );
    }
    pub fn total_supply_40899(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "totalSupply")));
    }
    pub fn balance_of_40907(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "balanceOf")));
    }
    pub fn transfer_40917(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "transfer")));
    }
    pub fn allowance_40927(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "allowance")));
    }
    pub fn approve_40937(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "approve")));
    }
    pub fn transfer_from_40949(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFrom"
        )));
    }
}
