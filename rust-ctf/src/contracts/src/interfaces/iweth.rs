pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IWeth {}
impl IWeth {
    pub fn new() -> Self {
        Self {}
    }
    pub fn deposit_65588(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "deposit")));
        Ok(())
    }
    pub fn withdraw_65593(&mut self, ctx: &mut ExecCtx, mut wad: Value) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "withdraw")));
        Ok(())
    }
    pub fn emit_deposit_65599(
        &self,
        ctx: &mut ExecCtx,
        dst: &Value,
        wad: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Deposit",
            "",
            &[("dst", dst.clone())],
            &[("wad", wad.clone())],
        )
    }
    pub fn emit_withdrawal_65605(
        &self,
        ctx: &mut ExecCtx,
        src: &Value,
        wad: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Withdrawal",
            "",
            &[("src", src.clone())],
            &[("wad", wad.clone())],
        )
    }
}
