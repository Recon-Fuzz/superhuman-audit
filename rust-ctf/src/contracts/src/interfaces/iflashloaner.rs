pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::src::interfaces::ilendingfactory::*;
pub use crate::contracts::src::interfaces::ilendingpool::*;
use crate::*;
pub mod PoolWithdrawal {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("pool".to_string(), Value::Default);
        map.insert(
            "withdrawnAmount".to_string(),
            Value::uint(256u16, U256::ZERO),
        );
        Value::Struct(map)
    }
    pub fn new(pool: impl IntoValue, withdrawn_amount: impl IntoValue) -> Value {
        let mut map = IndexMap::new();
        map.insert("pool".to_string(), IntoValue::into_value(pool));
        map.insert(
            "withdrawnAmount".to_string(),
            IntoValue::into_value(withdrawn_amount),
        );
        Value::Struct(map)
    }
    #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
    #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
    pub struct Returns(pub Value);
    impl sol_sym_engine::value::AbiReturn for Returns {
        fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
            vec![
                sol_sym_engine::abi::AbiType::Uint(256),
                sol_sym_engine::abi::AbiType::Uint(256u16),
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("pool".to_string(), values[0usize].clone());
            map.insert("withdrawnAmount".to_string(), values[1usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["pool", "withdrawnAmount"];
}
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IFlashLoaner {}
impl IFlashLoaner {
    pub fn new() -> Self {
        Self {}
    }
    pub fn factory_62245(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "factory")));
    }
    pub fn flashloan_fee_62250(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "flashloanFee"
        )));
    }
    pub fn flashloan_fee_recipient_62255(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "flashloanFeeRecipient"
        )));
    }
    pub fn accrued_fees_62263(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "accruedFees")));
    }
    pub fn get_max_flash_loan_amount_62271(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getMaxFlashLoanAmount"
        )));
    }
    pub fn flashloan_62283(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
        mut amount: Value,
        mut receiver: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "flashloan")));
        Ok(())
    }
    pub fn withdraw_fees_62289(&mut self, ctx: &mut ExecCtx, mut asset: Value) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "withdrawFees"
        )));
        Ok(())
    }
}
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IFlashLoanReceiver {}
impl IFlashLoanReceiver {
    pub fn new() -> Self {
        Self {}
    }
    pub fn on_callback_62295(&mut self, ctx: &mut ExecCtx, mut data: Value) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "onCallback")));
        Ok(())
    }
}
