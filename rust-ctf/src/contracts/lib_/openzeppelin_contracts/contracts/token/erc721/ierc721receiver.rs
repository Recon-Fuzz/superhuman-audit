use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IERC721Receiver {}
impl IERC721Receiver {
    pub fn new() -> Self {
        Self {}
    }
    pub fn on_erc721_received_43376(
        &mut self,
        ctx: &mut ExecCtx,
        mut operator: Value,
        mut from: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "onERC721Received"
        )));
        Ok(Value::Default)
    }
}
