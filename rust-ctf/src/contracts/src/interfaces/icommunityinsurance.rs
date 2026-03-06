pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::src::interfaces::ilendingfactory::*;
pub use crate::contracts::src::interfaces::ilendingmanager::*;
pub use crate::contracts::src::interfaces::irewarddistributor::*;
use crate::*;
pub mod WithdrawRequest {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("shares".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("timestamp".to_string(), Value::uint(256u16, U256::ZERO));
        Value::Struct(map)
    }
    pub fn new(shares: impl IntoValue, timestamp: impl IntoValue) -> Value {
        let mut map = IndexMap::new();
        map.insert("shares".to_string(), IntoValue::into_value(shares));
        map.insert("timestamp".to_string(), IntoValue::into_value(timestamp));
        Value::Struct(map)
    }
    #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
    #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
    pub struct Returns(pub Value);
    impl sol_sym_engine::value::AbiReturn for Returns {
        fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
            vec![
                sol_sym_engine::abi::AbiType::Uint(256u16),
                sol_sym_engine::abi::AbiType::Uint(256u16),
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("shares".to_string(), values[0usize].clone());
            map.insert("timestamp".to_string(), values[1usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["shares", "timestamp"];
}
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ICommunityInsurance {}
impl ICommunityInsurance {
    pub fn new() -> Self {
        Self {}
    }
    pub fn factory_63466(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "factory")));
        Ok(Value::Default)
    }
    pub fn reward_distributor_63472(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "rewardDistributor"
        )));
        Ok(Value::Default)
    }
    pub fn withdraw_delay_63477(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "withdrawDelay"
        )));
        Ok(Value::Default)
    }
    pub fn minimal_withdraw_63482(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "minimalWithdraw"
        )));
        Ok(Value::Default)
    }
    pub fn supported_assets_63490(
        &mut self,
        ctx: &mut ExecCtx,
        mut index: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "supportedAssets"
        )));
        Ok(Value::Default)
    }
    pub fn is_supported_63498(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "isSupported")));
        Ok(Value::Default)
    }
    pub fn withdraw_requests_63507(
        &mut self,
        ctx: &mut ExecCtx,
        mut user: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut shares = Value::uint(256u16, U256::ZERO);
        let mut timestamp = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "withdrawRequests"
        )));
        Ok(Value::Tuple(vec![shares, timestamp]))
    }
    pub fn total_locked_shares_63512(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "totalLockedShares"
        )));
        Ok(Value::Default)
    }
    pub fn internal_balance_63520(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "internalBalance"
        )));
        Ok(Value::Default)
    }
    pub fn total_assets_63526(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "totalAssets")));
        Ok(Value::Default)
    }
    pub fn free_balance_of_63533(
        &mut self,
        ctx: &mut ExecCtx,
        mut user: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "freeBalanceOf"
        )));
        Ok(Value::Default)
    }
    pub fn free_supply_63538(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "freeSupply")));
        Ok(Value::Default)
    }
    pub fn deposit_63544(&mut self, ctx: &mut ExecCtx, mut amounts: Value) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "deposit")));
        Ok(())
    }
    pub fn request_withdraw_63549(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "requestWithdraw"
        )));
        Ok(())
    }
    pub fn complete_withdraw_63552(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "completeWithdraw"
        )));
        Ok(())
    }
    pub fn liquidate_bad_debt_63567(
        &mut self,
        ctx: &mut ExecCtx,
        mut manager: Value,
        mut user: Value,
        mut assetType: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut collateralShares = Value::uint(256u16, U256::ZERO);
        let mut receivedAmount = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "liquidateBadDebt"
        )));
        Ok(Value::Tuple(vec![collateralShares, receivedAmount]))
    }
}
