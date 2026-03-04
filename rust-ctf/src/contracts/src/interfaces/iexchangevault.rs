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
    pub fn fee_recipient_61965(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "feeRecipient"
        )));
    }
    pub fn fee_61970(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "fee")));
    }
    pub fn global_swap_fee_61975(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "globalSwapFee"
        )));
    }
    pub fn percent_divisor_61980(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "PERCENT_DIVISOR"
        )));
    }
    pub fn max_fee_61985(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "MAX_FEE")));
    }
    pub fn accrued_fees_61993(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "accruedFees")));
    }
    pub fn is_pool_registered_62001(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "isPoolRegistered"
        )));
    }
    pub fn get_pool_tokens_62011(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getPoolTokens"
        )));
    }
    pub fn pool_balances_62022(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut token: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "poolBalances"
        )));
    }
    pub fn total_supply_62030(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "totalSupply")));
    }
    pub fn balance_of_62040(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut account: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "balanceOf")));
    }
    pub fn allowance_62052(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "allowance")));
    }
    pub fn token_delta_62060(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "tokenDelta")));
    }
    pub fn set_fee_62065(&mut self, ctx: &mut ExecCtx, mut newFee: Value) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "setFee")));
        Ok(())
    }
    pub fn settle_62075(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut credit: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "settle")));
    }
    pub fn send_to_62085(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "sendTo")));
        Ok(())
    }
    pub fn register_pool_62095(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut tokens: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "registerPool"
        )));
        Ok(())
    }
    pub fn add_liquidity_to_pool_62106(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut amounts: Value,
        mut to: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "addLiquidityToPool"
        )));
        Ok(())
    }
    pub fn remove_liquidity_from_pool_62116(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut lpAmount: Value,
        mut from: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "removeLiquidityFromPool"
        )));
        Ok(())
    }
    pub fn swap_in_pool_62134(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut tokenIn: Value,
        mut tokenOut: Value,
        mut inputAmount: Value,
        mut minOutputAmount: Value,
    ) -> EngineResult<Value> {
        let mut outputAmount = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "swapInPool")));
        Ok(outputAmount)
    }
    pub fn approve_62146(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut spender: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "approve")));
    }
    pub fn transfer_62158(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "transfer")));
    }
    pub fn transfer_from_62172(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut from: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFrom"
        )));
    }
    pub fn unlock_62179(&mut self, ctx: &mut ExecCtx, mut data: Value) -> EngineResult<Value> {
        let mut result = Value::Bytes(Vec::new());
        return Err(Revert::error(format!("not implemented: {}", "unlock")));
        Ok(result)
    }
    pub fn redeem_fees_62187(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "redeemFees")));
        Ok(())
    }
    pub fn emit_lp_minted_62196(
        &self,
        ctx: &mut ExecCtx,
        pool: &Value,
        to: &Value,
        amount: &Value,
    ) {
        events::emit_event(
            ctx,
            "LPMinted",
            "",
            &[("pool", pool.clone()), ("to", to.clone())],
            &[("amount", amount.clone())],
        );
    }
    pub fn emit_lp_burned_62205(
        &self,
        ctx: &mut ExecCtx,
        pool: &Value,
        from: &Value,
        amount: &Value,
    ) {
        events::emit_event(
            ctx,
            "LPBurned",
            "",
            &[("pool", pool.clone()), ("from", from.clone())],
            &[("amount", amount.clone())],
        );
    }
    pub fn emit_lp_transfer_62216(
        &self,
        ctx: &mut ExecCtx,
        pool: &Value,
        from: &Value,
        to: &Value,
        amount: &Value,
    ) {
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
        );
    }
    pub fn emit_lp_approval_62227(
        &self,
        ctx: &mut ExecCtx,
        pool: &Value,
        owner: &Value,
        spender: &Value,
        amount: &Value,
    ) {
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
        );
    }
}
