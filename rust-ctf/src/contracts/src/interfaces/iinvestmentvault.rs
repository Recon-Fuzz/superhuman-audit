use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: ierc4626 :: * ; pub use crate :: contracts :: src :: interfaces :: iidlemarket :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ;
pub mod PendingChange {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("value".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("validAt".to_string(), Value::uint(256u16, U256::ZERO));
        Value::Struct(map)
    }
    pub fn new(value: impl IntoValue, valid_at: impl IntoValue) -> Value {
        let mut map = IndexMap::new();
        map.insert("value".to_string(), IntoValue::into_value(value));
        map.insert("validAt".to_string(), IntoValue::into_value(valid_at));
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
            map.insert("value".to_string(), values[0usize].clone());
            map.insert("validAt".to_string(), values[1usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["value", "validAt"];
}
pub mod MarketInfo {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("cap".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("enabled".to_string(), Value::Bool(false));
        map.insert(
            "pendingRemovalTimestamp".to_string(),
            Value::uint(256u16, U256::ZERO),
        );
        Value::Struct(map)
    }
    pub fn new(
        cap: impl IntoValue,
        enabled: impl IntoValue,
        pending_removal_timestamp: impl IntoValue,
    ) -> Value {
        let mut map = IndexMap::new();
        map.insert("cap".to_string(), IntoValue::into_value(cap));
        map.insert("enabled".to_string(), IntoValue::into_value(enabled));
        map.insert(
            "pendingRemovalTimestamp".to_string(),
            IntoValue::into_value(pending_removal_timestamp),
        );
        Value::Struct(map)
    }
    #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
    #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
    pub struct Returns(pub Value);
    impl sol_sym_engine::value::AbiReturn for Returns {
        fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
            vec![
                sol_sym_engine::abi::AbiType::Uint(256u16),
                sol_sym_engine::abi::AbiType::Bool,
                sol_sym_engine::abi::AbiType::Uint(256u16),
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("cap".to_string(), values[0usize].clone());
            map.insert("enabled".to_string(), values[1usize].clone());
            map.insert(
                "pendingRemovalTimestamp".to_string(),
                values[2usize].clone(),
            );
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["cap", "enabled", "pendingRemovalTimestamp"];
}
pub mod MarketAllocation {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("market".to_string(), Value::Default);
        map.insert("assets".to_string(), Value::uint(256u16, U256::ZERO));
        Value::Struct(map)
    }
    pub fn new(market: impl IntoValue, assets: impl IntoValue) -> Value {
        let mut map = IndexMap::new();
        map.insert("market".to_string(), IntoValue::into_value(market));
        map.insert("assets".to_string(), IntoValue::into_value(assets));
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
            map.insert("market".to_string(), values[0usize].clone());
            map.insert("assets".to_string(), values[1usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["market", "assets"];
}
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IInvestmentVault {}
impl IInvestmentVault {
    pub fn new() -> Self {
        Self {}
    }
    pub fn dec_offset_62369(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "DEC_OFFSET")));
    }
    pub fn wad_62374(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "WAD")));
    }
    pub fn min_delay_62379(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "MIN_DELAY")));
    }
    pub fn max_delay_62384(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "MAX_DELAY")));
    }
    pub fn delay_62389(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "delay")));
    }
    pub fn pending_delay_62396(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let mut value = Value::uint(256u16, U256::ZERO);
        let mut validAt = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "pendingDelay"
        )));
        Ok(Value::Tuple(vec![value, validAt]))
    }
    pub fn markets_62404(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "markets")));
    }
    pub fn get_markets_62411(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "getMarkets")));
    }
    pub fn market_info_62423(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        let mut cap = Value::uint(256u16, U256::ZERO);
        let mut enabled = Value::Bool(false);
        let mut pendingRemovalTimestamp = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "marketInfo")));
        Ok(Value::Tuple(vec![cap, enabled, pendingRemovalTimestamp]))
    }
    pub fn pending_market_addition_62433(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        let mut value = Value::uint(256u16, U256::ZERO);
        let mut validAt = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "pendingMarketAddition"
        )));
        Ok(Value::Tuple(vec![value, validAt]))
    }
    pub fn pending_market_limit_62443(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        let mut value = Value::uint(256u16, U256::ZERO);
        let mut validAt = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "pendingMarketLimit"
        )));
        Ok(Value::Tuple(vec![value, validAt]))
    }
    pub fn idle_market_62449(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "idleMarket")));
    }
    pub fn submit_market_addition_62457(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
        mut cap: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "submitMarketAddition"
        )));
        Ok(())
    }
    pub fn accept_market_addition_62463(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "acceptMarketAddition"
        )));
        Ok(())
    }
    pub fn submit_market_removal_62469(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "submitMarketRemoval"
        )));
        Ok(())
    }
    pub fn accept_market_removal_62475(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "acceptMarketRemoval"
        )));
        Ok(())
    }
    pub fn submit_market_limit_update_62483(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
        mut newCap: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "submitMarketLimitUpdate"
        )));
        Ok(())
    }
    pub fn accept_market_limit_update_62489(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "acceptMarketLimitUpdate"
        )));
        Ok(())
    }
    pub fn submit_delay_change_62494(
        &mut self,
        ctx: &mut ExecCtx,
        mut newDelay: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "submitDelayChange"
        )));
        Ok(())
    }
    pub fn accept_delay_change_62497(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "acceptDelayChange"
        )));
        Ok(())
    }
    pub fn market_balance_62507(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "marketBalance"
        )));
        Ok(Value::Tuple(vec![assets, shares]))
    }
    pub fn reallocate_62514(
        &mut self,
        ctx: &mut ExecCtx,
        mut allocations: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "reallocate")));
        Ok(())
    }
    pub fn emit_market_addition_submitted_62523(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        cap: &Value,
        validAt: &Value,
    ) {
        events::emit_event(
            ctx,
            "MarketAdditionSubmitted",
            "",
            &[("market", market.clone())],
            &[("cap", cap.clone()), ("validAt", validAt.clone())],
        );
    }
    pub fn emit_market_addition_accepted_62530(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        cap: &Value,
    ) {
        events::emit_event(
            ctx,
            "MarketAdditionAccepted",
            "",
            &[("market", market.clone())],
            &[("cap", cap.clone())],
        );
    }
    pub fn emit_market_removal_submitted_62537(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        validAt: &Value,
    ) {
        events::emit_event(
            ctx,
            "MarketRemovalSubmitted",
            "",
            &[("market", market.clone())],
            &[("validAt", validAt.clone())],
        );
    }
    pub fn emit_market_removal_accepted_62542(&self, ctx: &mut ExecCtx, market: &Value) {
        events::emit_event(
            ctx,
            "MarketRemovalAccepted",
            "",
            &[("market", market.clone())],
            &[],
        );
    }
    pub fn emit_market_limit_update_submitted_62551(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        newCap: &Value,
        validAt: &Value,
    ) {
        events::emit_event(
            ctx,
            "MarketLimitUpdateSubmitted",
            "",
            &[("market", market.clone())],
            &[("newCap", newCap.clone()), ("validAt", validAt.clone())],
        );
    }
    pub fn emit_market_limit_update_accepted_62558(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        newCap: &Value,
    ) {
        events::emit_event(
            ctx,
            "MarketLimitUpdateAccepted",
            "",
            &[("market", market.clone())],
            &[("newCap", newCap.clone())],
        );
    }
    pub fn emit_delay_change_submitted_62564(
        &self,
        ctx: &mut ExecCtx,
        newDelay: &Value,
        validAt: &Value,
    ) {
        events::emit_event(
            ctx,
            "DelayChangeSubmitted",
            "",
            &[],
            &[("newDelay", newDelay.clone()), ("validAt", validAt.clone())],
        );
    }
    pub fn emit_delay_change_accepted_62568(&self, ctx: &mut ExecCtx, newDelay: &Value) {
        events::emit_event(
            ctx,
            "DelayChangeAccepted",
            "",
            &[],
            &[("newDelay", newDelay.clone())],
        );
    }
    pub fn emit_market_reallocated_deposit_62575(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        deposited: &Value,
    ) {
        events::emit_event(
            ctx,
            "MarketReallocatedDeposit",
            "",
            &[("market", market.clone())],
            &[("deposited", deposited.clone())],
        );
    }
    pub fn emit_market_reallocated_withdraw_62582(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        withdrawn: &Value,
    ) {
        events::emit_event(
            ctx,
            "MarketReallocatedWithdraw",
            "",
            &[("market", market.clone())],
            &[("withdrawn", withdrawn.clone())],
        );
    }
}
