pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc721::ierc721::*;
pub use crate::contracts::src::interfaces::iauctiontoken::*;
pub use crate::contracts::src::interfaces::iauctionvault::*;
use crate::*;
sol_struct ! (Auction { "seller" : seller => Value :: Address (alloy_primitives :: Address :: ZERO) => sol_sym_engine :: abi :: AbiType :: Address ; "nftContract" : nft_contract => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) ; "tokenId" : token_id => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "minPrice" : min_price => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "askingPrice" : asking_price => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "paymentToken" : payment_token => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) ; "startTime" : start_time => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "endTime" : end_time => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "highestBidder" : highest_bidder => Value :: Address (alloy_primitives :: Address :: ZERO) => sol_sym_engine :: abi :: AbiType :: Address ; "highestBid" : highest_bid => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "settled" : settled => Value :: Bool (false) => sol_sym_engine :: abi :: AbiType :: Bool ; "isDutch" : is_dutch => Value :: Bool (false) => sol_sym_engine :: abi :: AbiType :: Bool });
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IAuctionManager {}
impl IAuctionManager {
    pub fn new() -> Self {
        Self {}
    }
    pub fn vault_63034(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "vault")));
        Ok(Value::Default)
    }
    pub fn auction_tokens_63043(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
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
        fn_guard!(ctx, payable, checked);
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
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "isTokenApproved"
        )));
        Ok(Value::Default)
    }
    pub fn auction_count_63066(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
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
        fn_guard!(ctx, payable, checked);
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
        fn_guard!(ctx, payable, checked);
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
        fn_guard!(ctx, payable, checked);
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
        fn_guard!(ctx, payable, checked);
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
        fn_guard!(ctx, payable, checked);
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
        fn_guard!(ctx, payable, checked);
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
        fn_guard!(ctx, payable, checked);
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
        fn_guard!(ctx, payable, checked);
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
        fn_guard!(ctx, payable, checked);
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
        fn_guard!(ctx, payable, checked);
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
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "bid")));
        Ok(())
    }
    pub fn settle_auction_63191(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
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
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "createDutchAuction"
        )));
        Ok(())
    }
    pub fn buy_63213(&mut self, ctx: &mut ExecCtx, mut auctionId: Value) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        return Err(Revert::error(format!("not implemented: {}", "buy")));
        Ok(())
    }
    pub fn cancel_dutch_auction_63218(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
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
