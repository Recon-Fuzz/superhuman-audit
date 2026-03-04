use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IERC165 {}
impl IERC165 {
    pub fn new() -> Self {
        Self {}
    }
    pub fn supports_interface_44919(
        &mut self,
        ctx: &mut ExecCtx,
        mut interfaceId: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "supportsInterface"
        )));
    }
}
