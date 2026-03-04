use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ReentrancyGuard {
    pub status: Value,
}
impl ReentrancyGuard {
    pub fn new() -> Self {
        Self {
            status: Value::uint(256u16, U256::ZERO),
        }
    }
    pub fn NOT_ENTERED() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::uint(
                256u16,
                U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn ENTERED() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::uint(
                256u16,
                U256::from_str_radix("2", 10).unwrap_or(U256::ZERO),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn ERROR_REENTRANCYGUARDREENTRANTCALL() -> [u8; 4] {
        abi::function_selector("ReentrancyGuardReentrantCall()")
    }
    pub fn __constructor(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        {
            self.status = Self::NOT_ENTERED();
        }
        Ok(())
    }
    pub fn _non_reentrant_before_43462(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(&self.status.clone(), &Self::ENTERED())).is_true() {
                return Err(abi::encode_custom_error(
                    "ReentrancyGuardReentrantCall",
                    &[],
                ));
            }
            self.status = Self::ENTERED();
        }
        Ok(())
    }
    pub fn _non_reentrant_after_43470(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            self.status = Self::NOT_ENTERED();
        }
        Ok(())
    }
    pub fn _reentrancy_guard_entered_43481(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(comparison::eq(&self.status.clone(), &Self::ENTERED()));
        }
    }
}
