use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: ierc4626 :: * ; pub use crate :: contracts :: src :: interfaces :: iinvestmentvaultfactory :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IIdleMarket {}
impl IIdleMarket {
    pub fn new() -> Self {
        Self {}
    }
    pub fn flashloan_fee_62309(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "flashloanFee"
        )));
    }
    pub fn factory_62315(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "factory")));
    }
    pub fn set_flashloan_fee_62320(
        &mut self,
        ctx: &mut ExecCtx,
        mut _fee: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setFlashloanFee"
        )));
        Ok(())
    }
    pub fn flashloan_62329(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
        mut receiver: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "flashloan")));
        Ok(())
    }
    pub fn emit_flashloan_executed_62337(
        &self,
        ctx: &mut ExecCtx,
        receiver: &Value,
        amount: &Value,
        fee: &Value,
    ) {
        events::emit_event(
            ctx,
            "FlashloanExecuted",
            "",
            &[("receiver", receiver.clone())],
            &[("amount", amount.clone()), ("fee", fee.clone())],
        );
    }
}
