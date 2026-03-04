use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct Events {}
impl Events {
    pub fn new() -> Self {
        Self {}
    }
    pub fn emit_ownership_transferred_61921(
        &self,
        ctx: &mut ExecCtx,
        previousOwner: &Value,
        newOwner: &Value,
    ) {
        events::emit_event(
            ctx,
            "OwnershipTransferred",
            "",
            &[
                ("previousOwner", previousOwner.clone()),
                ("newOwner", newOwner.clone()),
            ],
            &[],
        );
    }
}
