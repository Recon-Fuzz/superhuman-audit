pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::src::interfaces::ilendingfactory::*;
pub use crate::contracts::src::interfaces::ilendingpool::*;
use crate::*;
sol_struct ! (PoolWithdrawal { "pool" : pool => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) ; "withdrawnAmount" : withdrawn_amount => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) });
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IFlashLoaner {}
impl IFlashLoaner {
    pub fn new() -> Self {
        Self {}
    }
    pub fn factory_64017(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "factory")));
        Ok(Value::Default)
    }
    pub fn flashloan_fee_64022(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "flashloanFee"
        )));
        Ok(Value::Default)
    }
    pub fn flashloan_fee_recipient_64027(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "flashloanFeeRecipient"
        )));
        Ok(Value::Default)
    }
    pub fn accrued_fees_64035(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "accruedFees")));
        Ok(Value::Default)
    }
    pub fn get_max_flash_loan_amount_64043(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getMaxFlashLoanAmount"
        )));
        Ok(Value::Default)
    }
    pub fn flashloan_64055(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
        mut amount: Value,
        mut receiver: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "flashloan")));
        Ok(())
    }
    pub fn withdraw_fees_64061(&mut self, ctx: &mut ExecCtx, mut asset: Value) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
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
    pub fn on_callback_64067(&mut self, ctx: &mut ExecCtx, mut data: Value) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "onCallback")));
        Ok(())
    }
}
