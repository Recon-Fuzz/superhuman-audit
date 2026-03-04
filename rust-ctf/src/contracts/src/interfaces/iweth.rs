pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IWeth {}
impl IWeth {
    pub fn new() -> Self {
        Self {}
    }
    pub fn deposit_63816(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "deposit")));
        Ok(())
    }
    pub fn withdraw_63821(&mut self, ctx: &mut ExecCtx, mut wad: Value) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "withdraw")));
        Ok(())
    }
    pub fn emit_deposit_63827(&self, ctx: &mut ExecCtx, dst: &Value, wad: &Value) {
        events::emit_event(
            ctx,
            "Deposit",
            "",
            &[("dst", dst.clone())],
            &[("wad", wad.clone())],
        );
    }
    pub fn emit_withdrawal_63833(&self, ctx: &mut ExecCtx, src: &Value, wad: &Value) {
        events::emit_event(
            ctx,
            "Withdrawal",
            "",
            &[("src", src.clone())],
            &[("wad", wad.clone())],
        );
    }
}
