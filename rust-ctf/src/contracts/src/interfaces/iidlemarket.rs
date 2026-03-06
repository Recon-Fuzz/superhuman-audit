use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: ierc4626 :: * ; pub use crate :: contracts :: src :: interfaces :: iinvestmentvaultfactory :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IIdleMarket {}
impl IIdleMarket {
    pub fn new() -> Self {
        Self {}
    }
    pub fn flashloan_fee_64081(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "flashloanFee"
        )));
        Ok(Value::Default)
    }
    pub fn factory_64087(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "factory")));
        Ok(Value::Default)
    }
    pub fn set_flashloan_fee_64092(
        &mut self,
        ctx: &mut ExecCtx,
        mut _fee: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setFlashloanFee"
        )));
        Ok(())
    }
    pub fn flashloan_64101(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
        mut receiver: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "flashloan")));
        Ok(())
    }
    pub fn emit_flashloan_executed_64109(
        &self,
        ctx: &mut ExecCtx,
        receiver: &Value,
        amount: &Value,
        fee: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "FlashloanExecuted",
            "",
            &[("receiver", receiver.clone())],
            &[("amount", amount.clone()), ("fee", fee.clone())],
        )
    }
}
