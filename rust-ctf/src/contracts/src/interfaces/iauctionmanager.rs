pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc721::ierc721::*;
pub use crate::contracts::src::interfaces::iauctiontoken::*;
pub use crate::contracts::src::interfaces::iauctionvault::*;
use crate::*;
pub mod Auction {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert(
            "seller".to_string(),
            Value::Address(alloy_primitives::Address::ZERO),
        );
        map.insert("nftContract".to_string(), Value::Default);
        map.insert("tokenId".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("minPrice".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("askingPrice".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("paymentToken".to_string(), Value::Default);
        map.insert("startTime".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("endTime".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert(
            "highestBidder".to_string(),
            Value::Address(alloy_primitives::Address::ZERO),
        );
        map.insert("highestBid".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("settled".to_string(), Value::Bool(false));
        map.insert("isDutch".to_string(), Value::Bool(false));
        Value::Struct(map)
    }
    pub fn new(
        seller: impl IntoValue,
        nft_contract: impl IntoValue,
        token_id: impl IntoValue,
        min_price: impl IntoValue,
        asking_price: impl IntoValue,
        payment_token: impl IntoValue,
        start_time: impl IntoValue,
        end_time: impl IntoValue,
        highest_bidder: impl IntoValue,
        highest_bid: impl IntoValue,
        settled: impl IntoValue,
        is_dutch: impl IntoValue,
    ) -> Value {
        let mut map = IndexMap::new();
        map.insert("seller".to_string(), IntoValue::into_value(seller));
        map.insert(
            "nftContract".to_string(),
            IntoValue::into_value(nft_contract),
        );
        map.insert("tokenId".to_string(), IntoValue::into_value(token_id));
        map.insert("minPrice".to_string(), IntoValue::into_value(min_price));
        map.insert(
            "askingPrice".to_string(),
            IntoValue::into_value(asking_price),
        );
        map.insert(
            "paymentToken".to_string(),
            IntoValue::into_value(payment_token),
        );
        map.insert("startTime".to_string(), IntoValue::into_value(start_time));
        map.insert("endTime".to_string(), IntoValue::into_value(end_time));
        map.insert(
            "highestBidder".to_string(),
            IntoValue::into_value(highest_bidder),
        );
        map.insert("highestBid".to_string(), IntoValue::into_value(highest_bid));
        map.insert("settled".to_string(), IntoValue::into_value(settled));
        map.insert("isDutch".to_string(), IntoValue::into_value(is_dutch));
        Value::Struct(map)
    }
    #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
    #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
    pub struct Returns(pub Value);
    impl sol_sym_engine::value::AbiReturn for Returns {
        fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
            vec![
                sol_sym_engine::abi::AbiType::Address,
                sol_sym_engine::abi::AbiType::Uint(256),
                sol_sym_engine::abi::AbiType::Uint(256u16),
                sol_sym_engine::abi::AbiType::Uint(256u16),
                sol_sym_engine::abi::AbiType::Uint(256u16),
                sol_sym_engine::abi::AbiType::Uint(256),
                sol_sym_engine::abi::AbiType::Uint(256u16),
                sol_sym_engine::abi::AbiType::Uint(256u16),
                sol_sym_engine::abi::AbiType::Address,
                sol_sym_engine::abi::AbiType::Uint(256u16),
                sol_sym_engine::abi::AbiType::Bool,
                sol_sym_engine::abi::AbiType::Bool,
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("seller".to_string(), values[0usize].clone());
            map.insert("nftContract".to_string(), values[1usize].clone());
            map.insert("tokenId".to_string(), values[2usize].clone());
            map.insert("minPrice".to_string(), values[3usize].clone());
            map.insert("askingPrice".to_string(), values[4usize].clone());
            map.insert("paymentToken".to_string(), values[5usize].clone());
            map.insert("startTime".to_string(), values[6usize].clone());
            map.insert("endTime".to_string(), values[7usize].clone());
            map.insert("highestBidder".to_string(), values[8usize].clone());
            map.insert("highestBid".to_string(), values[9usize].clone());
            map.insert("settled".to_string(), values[10usize].clone());
            map.insert("isDutch".to_string(), values[11usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &[
        "seller",
        "nftContract",
        "tokenId",
        "minPrice",
        "askingPrice",
        "paymentToken",
        "startTime",
        "endTime",
        "highestBidder",
        "highestBid",
        "settled",
        "isDutch",
    ];
}
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IAuctionManager {}
impl IAuctionManager {
    pub fn new() -> Self {
        Self {}
    }
    pub fn vault_63034(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "vault")));
        Ok(Value::Default)
    }
    pub fn auction_tokens_63043(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "auctionTokens"
        )));
        Ok(Value::Default)
    }
    pub fn locked_tokens_63053(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut underlying: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "lockedTokens"
        )));
        Ok(Value::Default)
    }
    pub fn is_token_approved_63061(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "isTokenApproved"
        )));
        Ok(Value::Default)
    }
    pub fn auction_count_63066(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "auctionCount"
        )));
        Ok(Value::Default)
    }
    pub fn auctions_63097(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut seller = Value::Address(alloy_primitives::Address::ZERO);
        let mut nftContract = Value::Default;
        let mut tokenId = Value::uint(256u16, U256::ZERO);
        let mut minPrice = Value::uint(256u16, U256::ZERO);
        let mut askingPrice = Value::uint(256u16, U256::ZERO);
        let mut paymentToken = Value::Default;
        let mut startTime = Value::uint(256u16, U256::ZERO);
        let mut endTime = Value::uint(256u16, U256::ZERO);
        let mut highestBidder = Value::Address(alloy_primitives::Address::ZERO);
        let mut highestBid = Value::uint(256u16, U256::ZERO);
        let mut settled = Value::Bool(false);
        let mut isDutch = Value::Bool(false);
        return Err(Revert::error(format!("not implemented: {}", "auctions")));
        Ok(Value::Tuple(vec![
            seller,
            nftContract,
            tokenId,
            minPrice,
            askingPrice,
            paymentToken,
            startTime,
            endTime,
            highestBidder,
            highestBid,
            settled,
            isDutch,
        ]))
    }
    pub fn get_current_price_63104(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getCurrentPrice"
        )));
        Ok(Value::Default)
    }
    pub fn register_auction_token_63114(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
        mut name: Value,
        mut symbol: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "registerAuctionToken"
        )));
        Ok(())
    }
    pub fn approve_token_63120(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "approveToken"
        )));
        Ok(())
    }
    pub fn rescue_tokens_63128(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "rescueTokens"
        )));
        Ok(())
    }
    pub fn invest_in_strategy_63136(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "investInStrategy"
        )));
        Ok(())
    }
    pub fn divest_from_strategy_63144(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "divestFromStrategy"
        )));
        Ok(())
    }
    pub fn deposit_erc20_63152(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "depositERC20"
        )));
        Ok(())
    }
    pub fn withdraw_erc20_63160(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "withdrawERC20"
        )));
        Ok(())
    }
    pub fn create_auction_63179(
        &mut self,
        ctx: &mut ExecCtx,
        mut nftContract: Value,
        mut tokenId: Value,
        mut minPrice: Value,
        mut askingPrice: Value,
        mut paymentToken: Value,
        mut duration: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut auctionId = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "createAuction"
        )));
        Ok(auctionId)
    }
    pub fn bid_63186(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
        mut bidAmount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "bid")));
        Ok(())
    }
    pub fn settle_auction_63191(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "settleAuction"
        )));
        Ok(())
    }
    pub fn create_dutch_auction_63208(
        &mut self,
        ctx: &mut ExecCtx,
        mut nftContract: Value,
        mut tokenId: Value,
        mut startingPrice: Value,
        mut minPrice: Value,
        mut paymentToken: Value,
        mut duration: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "createDutchAuction"
        )));
        Ok(())
    }
    pub fn buy_63213(&mut self, ctx: &mut ExecCtx, mut auctionId: Value) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "buy")));
        Ok(())
    }
    pub fn cancel_dutch_auction_63218(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "cancelDutchAuction"
        )));
        Ok(())
    }
    pub fn emit_deposit_erc20_63227(
        &self,
        ctx: &mut ExecCtx,
        user: &Value,
        token: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "DepositERC20",
            "",
            &[("user", user.clone()), ("token", token.clone())],
            &[("amount", amount.clone())],
        )
    }
    pub fn emit_withdraw_erc20_63236(
        &self,
        ctx: &mut ExecCtx,
        user: &Value,
        token: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "WithdrawERC20",
            "",
            &[("user", user.clone()), ("token", token.clone())],
            &[("amount", amount.clone())],
        )
    }
    pub fn emit_auction_created_63260(
        &self,
        ctx: &mut ExecCtx,
        auctionId: &Value,
        seller: &Value,
        nftContract: &Value,
        tokenId: &Value,
        minPrice: &Value,
        askingPrice: &Value,
        paymentToken: &Value,
        startTime: &Value,
        endTime: &Value,
        isDutch: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "AuctionCreated",
            "",
            &[("seller", seller.clone())],
            &[
                ("auctionId", auctionId.clone()),
                ("nftContract", nftContract.clone()),
                ("tokenId", tokenId.clone()),
                ("minPrice", minPrice.clone()),
                ("askingPrice", askingPrice.clone()),
                ("paymentToken", paymentToken.clone()),
                ("startTime", startTime.clone()),
                ("endTime", endTime.clone()),
                ("isDutch", isDutch.clone()),
            ],
        )
    }
    pub fn emit_new_bid_63268(
        &self,
        ctx: &mut ExecCtx,
        auctionId: &Value,
        bidder: &Value,
        bidAmount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "NewBid",
            "",
            &[("bidder", bidder.clone())],
            &[
                ("auctionId", auctionId.clone()),
                ("bidAmount", bidAmount.clone()),
            ],
        )
    }
    pub fn emit_auction_settled_63276(
        &self,
        ctx: &mut ExecCtx,
        auctionId: &Value,
        highestBidder: &Value,
        highestBid: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "AuctionSettled",
            "",
            &[],
            &[
                ("auctionId", auctionId.clone()),
                ("highestBidder", highestBidder.clone()),
                ("highestBid", highestBid.clone()),
            ],
        )
    }
}
