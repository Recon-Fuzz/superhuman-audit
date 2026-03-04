use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IERC721Receiver {}
impl IERC721Receiver {
    pub fn new() -> Self {
        Self {}
    }
    pub fn on_erc721_received_43225(
        &mut self,
        ctx: &mut ExecCtx,
        mut operator: Value,
        mut from: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "onERC721Received"
        )));
    }
}
