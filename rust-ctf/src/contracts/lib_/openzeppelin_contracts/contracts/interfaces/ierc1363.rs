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
    pub fn transfer_and_call_40086(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferAndCall"
        )));
        Ok(Value::Default)
    }
    pub fn transfer_and_call_40098(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferAndCall"
        )));
        Ok(Value::Default)
    }
    pub fn transfer_from_and_call_40110(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFromAndCall"
        )));
        Ok(Value::Default)
    }
    pub fn transfer_from_and_call_40124(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFromAndCall"
        )));
        Ok(Value::Default)
    }
    pub fn approve_and_call_40134(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "approveAndCall"
        )));
        Ok(Value::Default)
    }
    pub fn approve_and_call_40146(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
        mut data: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "approveAndCall"
        )));
        Ok(Value::Default)
    }
}
