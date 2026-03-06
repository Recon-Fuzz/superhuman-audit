pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::introspection::ierc165::IERC165;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ERC165 {}
impl ERC165 {
    pub fn new() -> Self {
        Self {}
    }
    pub fn supports_interface_46643(
        &mut self,
        ctx: &mut ExecCtx,
        mut interfaceId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(comparison::eq(&interfaceId.clone(), &{
                let mut __val = [0u8; 32];
                __val[0] = 1u8;
                __val[1] = 255u8;
                __val[2] = 201u8;
                __val[3] = 167u8;
                Value::FixedBytes {
                    size: 4,
                    val: __val,
                }
            }));
        }
        Ok(Value::Default)
    }
    pub fn __IERC165_supports_interface_46655(
        &mut self,
        ctx: &mut ExecCtx,
        mut interfaceId: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "supportsInterface"
        )));
    }
}
