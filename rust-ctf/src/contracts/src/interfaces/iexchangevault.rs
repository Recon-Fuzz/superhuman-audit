pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::src::interfaces::ipool::*;
use crate::*;
pub mod Pool {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("tokens".to_string(), Value::Array(Vec::new()));
        map.insert("totalSupply".to_string(), Value::uint(256u16, U256::ZERO));
        Value::Struct(map)
    }
    pub fn new(tokens: impl IntoValue, total_supply: impl IntoValue) -> Value {
        let mut map = IndexMap::new();
        map.insert("tokens".to_string(), IntoValue::into_value(tokens));
        map.insert(
            "totalSupply".to_string(),
            IntoValue::into_value(total_supply),
        );
        Value::Struct(map)
    }
    #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
    #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
    pub struct Returns(pub Value);
    impl sol_sym_engine::value::AbiReturn for Returns {
        fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
            vec![
                sol_sym_engine::abi::AbiType::Array(Box::new(sol_sym_engine::abi::AbiType::Uint(
                    256,
                ))),
                sol_sym_engine::abi::AbiType::Uint(256u16),
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("tokens".to_string(), values[0usize].clone());
            map.insert("totalSupply".to_string(), values[1usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["tokens", "totalSupply"];
}
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IExchangeVault {}
impl IExchangeVault {
    pub fn new() -> Self {
        Self {}
    }
    pub fn fee_recipient_63737(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "feeRecipient"
        )));
        Ok(Value::Default)
    }
    pub fn fee_63742(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "fee")));
        Ok(Value::Default)
    }
    pub fn global_swap_fee_63747(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "globalSwapFee"
        )));
        Ok(Value::Default)
    }
    pub fn percent_divisor_63752(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "PERCENT_DIVISOR"
        )));
        Ok(Value::Default)
    }
    pub fn max_fee_63757(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "MAX_FEE")));
        Ok(Value::Default)
    }
    pub fn accrued_fees_63765(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "accruedFees")));
        Ok(Value::Default)
    }
    pub fn is_pool_registered_63773(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "isPoolRegistered"
        )));
        Ok(Value::Default)
    }
    pub fn get_pool_tokens_63783(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getPoolTokens"
        )));
        Ok(Value::Default)
    }
    pub fn pool_balances_63794(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut token: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "poolBalances"
        )));
        Ok(Value::Default)
    }
    pub fn total_supply_63802(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "totalSupply")));
        Ok(Value::Default)
    }
    pub fn balance_of_63812(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut account: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "balanceOf")));
        Ok(Value::Default)
    }
    pub fn allowance_63824(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "allowance")));
        Ok(Value::Default)
    }
    pub fn token_delta_63832(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "tokenDelta")));
        Ok(Value::Default)
    }
    pub fn set_fee_63837(&mut self, ctx: &mut ExecCtx, mut newFee: Value) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "setFee")));
        Ok(())
    }
    pub fn settle_63847(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut credit: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "settle")));
        Ok(Value::Default)
    }
    pub fn send_to_63857(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "sendTo")));
        Ok(())
    }
    pub fn register_pool_63867(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut tokens: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "registerPool"
        )));
        Ok(())
    }
    pub fn add_liquidity_to_pool_63878(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut amounts: Value,
        mut to: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "addLiquidityToPool"
        )));
        Ok(())
    }
    pub fn remove_liquidity_from_pool_63888(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut lpAmount: Value,
        mut from: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "removeLiquidityFromPool"
        )));
        Ok(())
    }
    pub fn swap_in_pool_63906(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut tokenIn: Value,
        mut tokenOut: Value,
        mut inputAmount: Value,
        mut minOutputAmount: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut outputAmount = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "swapInPool")));
        Ok(outputAmount)
    }
    pub fn approve_63918(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut spender: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "approve")));
        Ok(Value::Default)
    }
    pub fn transfer_63930(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "transfer")));
        Ok(Value::Default)
    }
    pub fn transfer_from_63944(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut from: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFrom"
        )));
        Ok(Value::Default)
    }
    pub fn unlock_63951(&mut self, ctx: &mut ExecCtx, mut data: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut result = Value::Bytes(Vec::new());
        return Err(Revert::error(format!("not implemented: {}", "unlock")));
        Ok(result)
    }
    pub fn redeem_fees_63959(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "redeemFees")));
        Ok(())
    }
    pub fn emit_lp_minted_63968(
        &self,
        ctx: &mut ExecCtx,
        pool: &Value,
        to: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "LPMinted",
            "",
            &[("pool", pool.clone()), ("to", to.clone())],
            &[("amount", amount.clone())],
        )
    }
    pub fn emit_lp_burned_63977(
        &self,
        ctx: &mut ExecCtx,
        pool: &Value,
        from: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "LPBurned",
            "",
            &[("pool", pool.clone()), ("from", from.clone())],
            &[("amount", amount.clone())],
        )
    }
    pub fn emit_lp_transfer_63988(
        &self,
        ctx: &mut ExecCtx,
        pool: &Value,
        from: &Value,
        to: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "LPTransfer",
            "",
            &[
                ("pool", pool.clone()),
                ("from", from.clone()),
                ("to", to.clone()),
            ],
            &[("amount", amount.clone())],
        )
    }
    pub fn emit_lp_approval_63999(
        &self,
        ctx: &mut ExecCtx,
        pool: &Value,
        owner: &Value,
        spender: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "LPApproval",
            "",
            &[
                ("pool", pool.clone()),
                ("owner", owner.clone()),
                ("spender", spender.clone()),
            ],
            &[("amount", amount.clone())],
        )
    }
}
