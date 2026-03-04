pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::IERC20;
use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::introspection::ierc165::IERC165;
use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::introspection::ierc165::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IERC1363 {}
impl IERC1363 {
    pub fn new() -> Self {
        Self {}
    }
    pub fn transfer_and_call_39981(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferAndCall"
        )));
    }
    pub fn transfer_and_call_39993(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferAndCall"
        )));
    }
    pub fn transfer_from_and_call_40005(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFromAndCall"
        )));
    }
    pub fn transfer_from_and_call_40019(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFromAndCall"
        )));
    }
    pub fn approve_and_call_40029(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "approveAndCall"
        )));
    }
    pub fn approve_and_call_40041(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "approveAndCall"
        )));
    }
}
