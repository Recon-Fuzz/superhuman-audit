pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::introspection::ierc165::IERC165;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IERC721 {}
impl IERC721 {
    pub fn new() -> Self {
        Self {}
    }
    pub fn emit_transfer_43258(
        &self,
        ctx: &mut ExecCtx,
        from: &Value,
        to: &Value,
        tokenId: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Transfer",
            "",
            &[
                ("from", from.clone()),
                ("to", to.clone()),
                ("tokenId", tokenId.clone()),
            ],
            &[],
        )
    }
    pub fn emit_approval_43267(
        &self,
        ctx: &mut ExecCtx,
        owner: &Value,
        approved: &Value,
        tokenId: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Approval",
            "",
            &[
                ("owner", owner.clone()),
                ("approved", approved.clone()),
                ("tokenId", tokenId.clone()),
            ],
            &[],
        )
    }
    pub fn emit_approval_for_all_43276(
        &self,
        ctx: &mut ExecCtx,
        owner: &Value,
        operator: &Value,
        approved: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "ApprovalForAll",
            "",
            &[("owner", owner.clone()), ("operator", operator.clone())],
            &[("approved", approved.clone())],
        )
    }
    pub fn balance_of_43284(&mut self, ctx: &mut ExecCtx, mut owner: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut balance = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "balanceOf")));
        Ok(balance)
    }
    pub fn owner_of_43292(&mut self, ctx: &mut ExecCtx, mut tokenId: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut owner = Value::Address(alloy_primitives::Address::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "ownerOf")));
        Ok(owner)
    }
    pub fn safe_transfer_from_43304(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "safeTransferFrom"
        )));
        Ok(())
    }
    pub fn safe_transfer_from_43314(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "safeTransferFrom"
        )));
        Ok(())
    }
    pub fn transfer_from_43324(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFrom"
        )));
        Ok(())
    }
    pub fn approve_43332(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "approve")));
        Ok(())
    }
    pub fn set_approval_for_all_43340(
        &mut self,
        ctx: &mut ExecCtx,
        mut operator: Value,
        mut approved: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setApprovalForAll"
        )));
        Ok(())
    }
    pub fn get_approved_43348(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut operator = Value::Address(alloy_primitives::Address::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "getApproved")));
        Ok(operator)
    }
    pub fn is_approved_for_all_43358(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut operator: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "isApprovedForAll"
        )));
        Ok(Value::Default)
    }
}
