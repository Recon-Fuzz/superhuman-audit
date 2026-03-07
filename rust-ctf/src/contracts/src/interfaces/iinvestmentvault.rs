use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: ierc4626 :: * ; pub use crate :: contracts :: src :: interfaces :: iidlemarket :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ;
sol_struct ! (PendingChange { "value" : value => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "validAt" : valid_at => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) });
sol_struct ! (MarketInfo { "cap" : cap => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "enabled" : enabled => Value :: Bool (false) => sol_sym_engine :: abi :: AbiType :: Bool ; "pendingRemovalTimestamp" : pending_removal_timestamp => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) });
sol_struct ! (MarketAllocation { "market" : market => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) ; "assets" : assets => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) });
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IInvestmentVault {}
impl IInvestmentVault {
    pub fn new() -> Self {
        Self {}
    }
    pub fn dec_offset_64141(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "DEC_OFFSET")));
        Ok(Value::Default)
    }
    pub fn wad_64146(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "WAD")));
        Ok(Value::Default)
    }
    pub fn min_delay_64151(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "MIN_DELAY")));
        Ok(Value::Default)
    }
    pub fn max_delay_64156(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "MAX_DELAY")));
        Ok(Value::Default)
    }
    pub fn delay_64161(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "delay")));
        Ok(Value::Default)
    }
    pub fn pending_delay_64168(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        let mut value = Value::uint(256u16, U256::ZERO);
        let mut validAt = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "pendingDelay"
        )));
        Ok(Value::Tuple(vec![value, validAt]))
    }
    pub fn markets_64176(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "markets")));
        Ok(Value::Default)
    }
    pub fn get_markets_64183(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "getMarkets")));
        Ok(Value::Default)
    }
    pub fn market_info_64195(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        let mut cap = Value::uint(256u16, U256::ZERO);
        let mut enabled = Value::Bool(false);
        let mut pendingRemovalTimestamp = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "marketInfo")));
        Ok(Value::Tuple(vec![cap, enabled, pendingRemovalTimestamp]))
    }
    pub fn pending_market_addition_64205(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        let mut value = Value::uint(256u16, U256::ZERO);
        let mut validAt = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "pendingMarketAddition"
        )));
        Ok(Value::Tuple(vec![value, validAt]))
    }
    pub fn pending_market_limit_64215(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        let mut value = Value::uint(256u16, U256::ZERO);
        let mut validAt = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "pendingMarketLimit"
        )));
        Ok(Value::Tuple(vec![value, validAt]))
    }
    pub fn idle_market_64221(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "idleMarket")));
        Ok(Value::Default)
    }
    pub fn submit_market_addition_64229(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
        mut cap: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "submitMarketAddition"
        )));
        Ok(())
    }
    pub fn accept_market_addition_64235(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "acceptMarketAddition"
        )));
        Ok(())
    }
    pub fn submit_market_removal_64241(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "submitMarketRemoval"
        )));
        Ok(())
    }
    pub fn accept_market_removal_64247(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "acceptMarketRemoval"
        )));
        Ok(())
    }
    pub fn submit_market_limit_update_64255(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
        mut newCap: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "submitMarketLimitUpdate"
        )));
        Ok(())
    }
    pub fn accept_market_limit_update_64261(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "acceptMarketLimitUpdate"
        )));
        Ok(())
    }
    pub fn submit_delay_change_64266(
        &mut self,
        ctx: &mut ExecCtx,
        mut newDelay: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "submitDelayChange"
        )));
        Ok(())
    }
    pub fn accept_delay_change_64269(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "acceptDelayChange"
        )));
        Ok(())
    }
    pub fn market_balance_64279(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        let mut assets = Value::uint(256u16, U256::ZERO);
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "marketBalance"
        )));
        Ok(Value::Tuple(vec![assets, shares]))
    }
    pub fn reallocate_64286(
        &mut self,
        ctx: &mut ExecCtx,
        mut allocations: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "reallocate")));
        Ok(())
    }
    pub fn emit_market_addition_submitted_64295(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        cap: &Value,
        validAt: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "MarketAdditionSubmitted",
            "",
            &[("market", market.clone())],
            &[("cap", cap.clone()), ("validAt", validAt.clone())],
        )
    }
    pub fn emit_market_addition_accepted_64302(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        cap: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "MarketAdditionAccepted",
            "",
            &[("market", market.clone())],
            &[("cap", cap.clone())],
        )
    }
    pub fn emit_market_removal_submitted_64309(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        validAt: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "MarketRemovalSubmitted",
            "",
            &[("market", market.clone())],
            &[("validAt", validAt.clone())],
        )
    }
    pub fn emit_market_removal_accepted_64314(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "MarketRemovalAccepted",
            "",
            &[("market", market.clone())],
            &[],
        )
    }
    pub fn emit_market_limit_update_submitted_64323(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        newCap: &Value,
        validAt: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "MarketLimitUpdateSubmitted",
            "",
            &[("market", market.clone())],
            &[("newCap", newCap.clone()), ("validAt", validAt.clone())],
        )
    }
    pub fn emit_market_limit_update_accepted_64330(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        newCap: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "MarketLimitUpdateAccepted",
            "",
            &[("market", market.clone())],
            &[("newCap", newCap.clone())],
        )
    }
    pub fn emit_delay_change_submitted_64336(
        &self,
        ctx: &mut ExecCtx,
        newDelay: &Value,
        validAt: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "DelayChangeSubmitted",
            "",
            &[],
            &[("newDelay", newDelay.clone()), ("validAt", validAt.clone())],
        )
    }
    pub fn emit_delay_change_accepted_64340(
        &self,
        ctx: &mut ExecCtx,
        newDelay: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "DelayChangeAccepted",
            "",
            &[],
            &[("newDelay", newDelay.clone())],
        )
    }
    pub fn emit_market_reallocated_deposit_64347(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        deposited: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "MarketReallocatedDeposit",
            "",
            &[("market", market.clone())],
            &[("deposited", deposited.clone())],
        )
    }
    pub fn emit_market_reallocated_withdraw_64354(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        withdrawn: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "MarketReallocatedWithdraw",
            "",
            &[("market", market.clone())],
            &[("withdrawn", withdrawn.clone())],
        )
    }
}
