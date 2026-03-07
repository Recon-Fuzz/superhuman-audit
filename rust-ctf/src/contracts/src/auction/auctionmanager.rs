pub use crate::contracts::lib_::openzeppelin_contracts::contracts::access::ownable::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::utils::safeerc20::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc721::ierc721::*;
use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::context::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::reentrancyguard::*;
use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::storageslot::*;
pub use crate::contracts::src::auction::auctiontoken::*;
pub use crate::contracts::src::auction::auctionvault::*;
pub use crate::contracts::src::interfaces::iauctionmanager::*;
use crate::contracts::src::interfaces::iauctiontoken::*;
use crate::contracts::src::interfaces::iauctionvault::*;
use crate::*;
sol_struct ! (Auction { "seller" : seller => Value :: Address (alloy_primitives :: Address :: ZERO) => sol_sym_engine :: abi :: AbiType :: Address ; "nftContract" : nft_contract => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) ; "tokenId" : token_id => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "minPrice" : min_price => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "askingPrice" : asking_price => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "paymentToken" : payment_token => Value :: Default => sol_sym_engine :: abi :: AbiType :: Uint (256) ; "startTime" : start_time => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "endTime" : end_time => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "highestBidder" : highest_bidder => Value :: Address (alloy_primitives :: Address :: ZERO) => sol_sym_engine :: abi :: AbiType :: Address ; "highestBid" : highest_bid => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "settled" : settled => Value :: Bool (false) => sol_sym_engine :: abi :: AbiType :: Bool ; "isDutch" : is_dutch => Value :: Bool (false) => sol_sym_engine :: abi :: AbiType :: Bool });
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct AuctionManager {
    pub __Ownable__owner: Value,
    pub vault: Value,
    pub auction_tokens: Value,
    pub locked_tokens: Value,
    pub is_token_approved: Value,
    pub auction_count: Value,
    pub auctions: Value,
}
#[rt_contract(skip_api)]
impl AuctionManager {
    pub fn new() -> Self {
        Self {
            __Ownable__owner: Value::Address(alloy_primitives::Address::ZERO),
            vault: Value::Default,
            auction_tokens: mapping::value_mapping_default(),
            locked_tokens: mapping::value_mapping_default(),
            is_token_approved: mapping::value_mapping_default(),
            auction_count: Value::uint(256u16, U256::ZERO),
            auctions: mapping::value_mapping_default(),
        }
    }
    pub fn REENTRANCY_GUARD_STORAGE() -> Value {
        (|| -> EngineResult<Value> {
            Ok({
                let __v = Value::int(
                    256u16,
                    I256::from_raw(
                        U256::from_str_radix(
                            "9b779b17422d0df92223018b32b4d1fa46e071723d6817e2486d003becc55f00",
                            16,
                        )
                        .unwrap(),
                    ),
                );
                match &__v {
                    Value::FixedBytes { .. } => __v,
                    _ => {
                        let __b = __v.to_u256().to_be_bytes::<32>();
                        Value::fixed_bytes(32u8, &__b[..32u8 as usize])
                    }
                }
            })
        })()
        .expect("constant evaluation failed")
    }
    pub fn NOT_ENTERED() -> Value {
        (|| -> EngineResult<Value> { Ok(Value::parse_int(256u16, "1")) })()
            .expect("constant evaluation failed")
    }
    pub fn ENTERED() -> Value {
        (|| -> EngineResult<Value> { Ok(Value::parse_int(256u16, "2")) })()
            .expect("constant evaluation failed")
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut vaultAddress: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        let mut initialOwner = ctx.msg_sender();
        {
            {
                {
                    let __val = ReentrancyGuard::NOT_ENTERED();
                    let __slot = {
                        let __arg_0 = { self._reentrancy_guard_storage_slot_44985(ctx)? };
                        StorageSlot::get_uint256_slot_45054(ctx, __arg_0)?
                    }
                    .to_u256()
                        + U256::from(0u64);
                    ctx.sstore(__slot, __val.to_u256())?;
                };
            }
        }
        {
            let mut initialOwner = ctx.msg_sender();
            {
                if (comparison::eq(&initialOwner.clone(), &Value::ADDRESS_ZERO)).is_true() {
                    revert!("OwnableInvalidOwner", Value::ADDRESS_ZERO);
                }
                {
                    let __arg_0 = initialOwner.clone();
                    self._transfer_ownership_40064(ctx, __arg_0)?
                };
            }
        }
        self.vault = vaultAddress.clone();
        Ok(())
    }
    #[sig("registerAuctionToken(address,string,string)")]
    pub fn register_auction_token_50345(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
        mut name: Value,
        mut symbol: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if !(comparison::eq(
            &cast::uint_to_address(
                &(mapping::value_mapping_get(&self.auction_tokens.clone(), &underlying.clone())),
            )?,
            &Value::ADDRESS_ZERO,
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("AuctionToken already exists".to_string()).to_string_val(),
            ));
        };
        let mut token: Value = {
            let __sender = ctx.this;
            let __value = U256::ZERO;
            let __nonce = ctx.get_and_increment_nonce(__sender);
            let __new_addr = yul_ops::create_address(__sender, __nonce);
            if !__value.is_zero() {
                ctx.transfer_balance(__sender, __new_addr, __value)?;
            }
            ctx.deploy_code(__new_addr, "AuctionToken".as_bytes().to_vec());
            let mut __instance = AuctionToken::new();
            let __saved_this = ctx.this;
            let __saved_sender = ctx.msg.sender;
            let __arg_0 = name.clone();
            let __arg_1 = symbol.clone();
            let __arg_2 = underlying.clone();
            let __arg_3 = self.vault.clone();
            let __arg_4 = cast::uint_to_address(&(Value::Address(ctx.this)))?;
            ctx.this = __new_addr;
            ctx.msg.sender = __sender;
            __instance.__constructor(ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4)?;
            ctx.this = __saved_this;
            ctx.msg.sender = __saved_sender;
            if let Some(ref __reg) = ctx.call_registry {
                __reg
                    .borrow_mut()
                    .register(__new_addr, Box::new(__instance));
            }
            Value::Address(__new_addr)
        };
        {
            let __target = (token.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("transferOwnership(address)"),
                &[cast::uint_to_address(&(Value::Address(ctx.this)))?],
            );
            let __result =
                calls::external_call(ctx, calls::CallKind::Call, __target, U256::ZERO, __calldata)?;
            if !__result.success {
                return Err(Revert::raw(__result.return_data));
            }
            Value::Default
        };
        {
            let __val = token.clone();
            mapping::value_mapping_set(
                &mut self.auction_tokens,
                &underlying.clone(),
                __val.clone(),
            );
        };
        Ok(())
    }
    #[sig("approveToken(address)")]
    pub fn approve_token_50374(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if !(Value::Bool(
                        !(mapping::value_mapping_get(
                            &self.is_token_approved.clone(),
                            &underlying.clone(),
                        ))
                        .is_true(),
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Token already approved".to_string()).to_string_val(),
                        ));
                    };
                    {
                        let __val = Value::Bool(true);
                        mapping::value_mapping_set(
                            &mut self.is_token_approved,
                            &underlying.clone(),
                            __val.clone(),
                        );
                    };
                    {
                        let __target = (self.vault.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("setApprovalForERC20(address)"),
                            &[underlying.clone()],
                        );
                        let __result = calls::external_call(
                            ctx,
                            calls::CallKind::Call,
                            __target,
                            U256::ZERO,
                            __calldata,
                        )?;
                        if !__result.success {
                            return Err(Revert::raw(__result.return_data));
                        }
                        Value::Default
                    };
                }
            }
        }
        Ok(())
    }
    #[sig("rescueTokens(address,uint256)")]
    pub fn rescue_tokens_50419(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if !(comparison::eq(
                        &cast::uint_to_address(
                            &(mapping::value_mapping_get(
                                &self.auction_tokens.clone(),
                                &token.clone(),
                            )),
                        )?,
                        &Value::ADDRESS_ZERO,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Underlying token already registered".to_string())
                                .to_string_val(),
                        ));
                    };
                    if !(mapping::value_mapping_get(
                        &self.is_token_approved.clone(),
                        &token.clone(),
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Token needs to be approved".to_string()).to_string_val(),
                        ));
                    };
                    {
                        let __arg_0 = token.clone();
                        let __arg_1 = cast::uint_to_address(&(self.vault.clone()))?;
                        let __arg_2 = ctx.msg_sender();
                        let __arg_3 = amount.clone();
                        SafeERC20::safe_transfer_from_41895(
                            ctx, __arg_0, __arg_1, __arg_2, __arg_3,
                        )?
                    };
                }
            }
        }
        Ok(())
    }
    #[sig("investInStrategy(address,uint256)")]
    pub fn invest_in_strategy_50437(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    {
                        let __target = (self.vault.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("invest(address,uint256)"),
                            &[token.clone(), amount.clone()],
                        );
                        let __result = calls::external_call(
                            ctx,
                            calls::CallKind::Call,
                            __target,
                            U256::ZERO,
                            __calldata,
                        )?;
                        if !__result.success {
                            return Err(Revert::raw(__result.return_data));
                        }
                        Value::Default
                    };
                }
            }
        }
        Ok(())
    }
    #[sig("divestFromStrategy(address,uint256)")]
    pub fn divest_from_strategy_50455(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    {
                        let __target = (self.vault.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("divest(address,uint256)"),
                            &[token.clone(), amount.clone()],
                        );
                        let __result = calls::external_call(
                            ctx,
                            calls::CallKind::Call,
                            __target,
                            U256::ZERO,
                            __calldata,
                        )?;
                        if !__result.success {
                            return Err(Revert::raw(__result.return_data));
                        }
                        {
                            let __types =
                                vec![abi::parse_abi_type("uint256")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    };
                }
            }
        }
        Ok(())
    }
    #[sig("depositERC20(address,uint256)")]
    pub fn deposit_erc20_50520(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                    {
                        if !(comparison::gt(&amount.clone(), &Value::parse_int(256u16, "0"), false))
                            .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Amount must be greater than 0".to_string())
                                    .to_string_val(),
                            ));
                        };
                        let mut token: Value = mapping::value_mapping_get(
                            &self.auction_tokens.clone(),
                            &underlying.clone(),
                        );
                        if !(comparison::ne(
                            &cast::uint_to_address(&(token.clone()))?,
                            &Value::ADDRESS_ZERO,
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("AuctionToken not registered".to_string())
                                    .to_string_val(),
                            ));
                        };
                        {
                            let __target = (token.clone()).to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("mint(address,uint256)"),
                                &[ctx.msg_sender(), amount.clone()],
                            );
                            let __result = calls::external_call(
                                ctx,
                                calls::CallKind::Call,
                                __target,
                                U256::ZERO,
                                __calldata,
                            )?;
                            if !__result.success {
                                return Err(Revert::raw(__result.return_data));
                            }
                            Value::Default
                        };
                        {
                            let __arg_0 = underlying.clone();
                            let __arg_1 = ctx.msg_sender();
                            let __arg_2 = cast::uint_to_address(&(self.vault.clone()))?;
                            let __arg_3 = amount.clone();
                            SafeERC20::safe_transfer_from_41895(
                                ctx, __arg_0, __arg_1, __arg_2, __arg_3,
                            )?
                        };
                        {
                            let __emit_arg_0 = ctx.msg_sender();
                            let __emit_arg_1 = underlying.clone();
                            let __emit_arg_2 = amount.clone();
                            self.emit_deposit_erc20_63227(
                                ctx,
                                &__emit_arg_0,
                                &__emit_arg_1,
                                &__emit_arg_2,
                            )?;
                        }
                    }
                    None
                };
                {
                    self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(())
    }
    #[sig("withdrawERC20(address,uint256)")]
    pub fn withdraw_erc20_50639(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                    {
                        let mut token: Value = mapping::value_mapping_get(
                            &self.auction_tokens.clone(),
                            &underlying.clone(),
                        );
                        if !(comparison::ne(
                            &cast::uint_to_address(&(token.clone()))?,
                            &Value::ADDRESS_ZERO,
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("AuctionToken not registered".to_string())
                                    .to_string_val(),
                            ));
                        };
                        let mut currentBalance: Value = {
                            let __target = (token.clone()).to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("balanceOf(address)"),
                                &[ctx.msg_sender()],
                            );
                            let __result = calls::external_call(
                                ctx,
                                calls::CallKind::Call,
                                __target,
                                U256::ZERO,
                                __calldata,
                            )?;
                            if !__result.success {
                                return Err(Revert::raw(__result.return_data));
                            }
                            {
                                let __types = vec![abi::parse_abi_type("uint256")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                                let __vals = abi::abi_decode(&__result.return_data, &__types)
                                    .unwrap_or_default();
                                __vals.into_iter().next().unwrap_or(Value::Default)
                            }
                        };
                        let mut locked: Value = mapping::value_mapping_get(
                            &mapping::value_mapping_get(
                                &self.locked_tokens.clone(),
                                &ctx.msg_sender(),
                            ),
                            &underlying.clone(),
                        );
                        if !(comparison::ge(
                            &currentBalance.clone(),
                            &{
                                let __l = locked.clone();
                                let __r = amount.clone();
                                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                            },
                            false,
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Not enough unlocked tokens".to_string())
                                    .to_string_val(),
                            ));
                        };
                        {
                            let __target = (token.clone()).to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("burn(address,uint256)"),
                                &[ctx.msg_sender(), amount.clone()],
                            );
                            let __result = calls::external_call(
                                ctx,
                                calls::CallKind::Call,
                                __target,
                                U256::ZERO,
                                __calldata,
                            )?;
                            if !__result.success {
                                return Err(Revert::raw(__result.return_data));
                            }
                            Value::Default
                        };
                        let mut vaultCash: Value = {
                            let __target = (underlying.clone()).to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("balanceOf(address)"),
                                &[cast::uint_to_address(&(self.vault.clone()))?],
                            );
                            let __result = calls::external_call(
                                ctx,
                                calls::CallKind::Call,
                                __target,
                                U256::ZERO,
                                __calldata,
                            )?;
                            if !__result.success {
                                return Err(Revert::raw(__result.return_data));
                            }
                            {
                                let __types = vec![abi::parse_abi_type("uint256")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                                let __vals = abi::abi_decode(&__result.return_data, &__types)
                                    .unwrap_or_default();
                                __vals.into_iter().next().unwrap_or(Value::Default)
                            }
                        };
                        if (comparison::lt(&vaultCash.clone(), &amount.clone(), false)).is_true() {
                            let mut deficit: Value = {
                                let __l = amount.clone();
                                let __r = vaultCash.clone();
                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                            };
                            let mut actualDivested: Value = {
                                let __target = (self.vault.clone()).to_address();
                                let __calldata = abi::abi_encode_with_selector(
                                    abi::function_selector("divest(address,uint256)"),
                                    &[underlying.clone(), deficit.clone()],
                                );
                                let __result = calls::external_call(
                                    ctx,
                                    calls::CallKind::Call,
                                    __target,
                                    U256::ZERO,
                                    __calldata,
                                )?;
                                if !__result.success {
                                    return Err(Revert::raw(__result.return_data));
                                }
                                {
                                    let __types = vec![abi::parse_abi_type("uint256")
                                        .unwrap_or(abi::AbiType::Uint(256))];
                                    let __vals = abi::abi_decode(&__result.return_data, &__types)
                                        .unwrap_or_default();
                                    __vals.into_iter().next().unwrap_or(Value::Default)
                                }
                            };
                            amount = {
                                let __l = vaultCash.clone();
                                let __r = actualDivested.clone();
                                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                            };
                        }
                        {
                            let __arg_0 = underlying.clone();
                            let __arg_1 = cast::uint_to_address(&(self.vault.clone()))?;
                            let __arg_2 = ctx.msg_sender();
                            let __arg_3 = amount.clone();
                            SafeERC20::safe_transfer_from_41895(
                                ctx, __arg_0, __arg_1, __arg_2, __arg_3,
                            )?
                        };
                        {
                            let __emit_arg_0 = ctx.msg_sender();
                            let __emit_arg_1 = underlying.clone();
                            let __emit_arg_2 = amount.clone();
                            self.emit_withdraw_erc20_63236(
                                ctx,
                                &__emit_arg_0,
                                &__emit_arg_1,
                                &__emit_arg_2,
                            )?;
                        }
                    }
                    None
                };
                {
                    self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(())
    }
    #[sig("createAuction(address,uint256,uint256,uint256,address,uint256)")]
    pub fn create_auction_50749(
        &mut self,
        ctx: &mut ExecCtx,
        mut nftContract: Value,
        mut tokenId: Value,
        mut minPrice: Value,
        mut askingPrice: Value,
        mut paymentToken: Value,
        mut duration: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut auctionId = Value::uint(256u16, U256::ZERO);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                    {
                        if !(comparison::gt(
                            &duration.clone(),
                            &Value::parse_int(256u16, "0"),
                            false,
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Duration must be > 0".to_string()).to_string_val(),
                            ));
                        };
                        if !(comparison::ge(&askingPrice.clone(), &minPrice.clone(), false))
                            .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Asking price must be >= min price".to_string())
                                    .to_string_val(),
                            ));
                        };
                        if !(mapping::value_mapping_get(
                            &self.is_token_approved.clone(),
                            &paymentToken.clone(),
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Payment token not approved".to_string())
                                    .to_string_val(),
                            ));
                        };
                        {
                            let __target = (nftContract.clone()).to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("transferFrom(address,address,uint256)"),
                                &[
                                    ctx.msg_sender(),
                                    cast::uint_to_address(&(self.vault.clone()))?,
                                    tokenId.clone(),
                                ],
                            );
                            let __result = calls::external_call(
                                ctx,
                                calls::CallKind::Call,
                                __target,
                                U256::ZERO,
                                __calldata,
                            )?;
                            if !__result.success {
                                return Err(Revert::raw(__result.return_data));
                            }
                            Value::Default
                        };
                        let mut startTime: Value = ctx.block_timestamp();
                        let mut endTime: Value = {
                            let __l = startTime.clone();
                            let __r = duration.clone();
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        };
                        auctionId = self.auction_count.clone();
                        {
                            let __val = {
                                let mut __map = IndexMap::new();
                                __map.insert("seller".to_string(), ctx.msg_sender());
                                __map.insert("nftContract".to_string(), nftContract.clone());
                                __map.insert("tokenId".to_string(), tokenId.clone());
                                __map.insert("minPrice".to_string(), minPrice.clone());
                                __map.insert("askingPrice".to_string(), askingPrice.clone());
                                __map.insert("paymentToken".to_string(), paymentToken.clone());
                                __map.insert("startTime".to_string(), startTime.clone());
                                __map.insert("endTime".to_string(), endTime.clone());
                                __map.insert("highestBidder".to_string(), Value::ADDRESS_ZERO);
                                __map.insert(
                                    "highestBid".to_string(),
                                    Value::parse_int(256u16, "0"),
                                );
                                __map.insert("settled".to_string(), Value::Bool(false));
                                __map.insert("isDutch".to_string(), Value::Bool(false));
                                Value::Struct(__map)
                            };
                            mapping::value_mapping_set(
                                &mut self.auctions,
                                &auctionId.clone(),
                                __val.clone(),
                            );
                        };
                        {
                            let __emit_arg_0 = self.auction_count.clone();
                            let __emit_arg_1 = ctx.msg_sender();
                            let __emit_arg_2 = nftContract.clone();
                            let __emit_arg_3 = tokenId.clone();
                            let __emit_arg_4 = minPrice.clone();
                            let __emit_arg_5 = askingPrice.clone();
                            let __emit_arg_6 = paymentToken.clone();
                            let __emit_arg_7 = startTime.clone();
                            let __emit_arg_8 = endTime.clone();
                            let __emit_arg_9 = Value::Bool(false);
                            self.emit_auction_created_63260(
                                ctx,
                                &__emit_arg_0,
                                &__emit_arg_1,
                                &__emit_arg_2,
                                &__emit_arg_3,
                                &__emit_arg_4,
                                &__emit_arg_5,
                                &__emit_arg_6,
                                &__emit_arg_7,
                                &__emit_arg_8,
                                &__emit_arg_9,
                            )?;
                        }
                        {
                            let __old_val = self.auction_count.clone();
                            let __new_val = arithmetic::increment(ctx, &__old_val, 256u16, false)?;
                            self.auction_count = __new_val;
                            __old_val
                        };
                    }
                    None
                };
                {
                    self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(auctionId)
    }
    #[sig("bid(uint256,uint256)")]
    pub fn bid_50961(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
        mut bidAmount: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                    {
                        if !(Value::Bool(
                            !((mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                .get_field("isDutch"))
                            .is_true(),
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Not a regular auction".to_string()).to_string_val(),
                            ));
                        };
                        if !(comparison::lt(
                            &ctx.block_timestamp(),
                            &(mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                .get_field("endTime"),
                            false,
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Auction ended".to_string()).to_string_val(),
                            ));
                        };
                        if !(comparison::ge(
                            &bidAmount.clone(),
                            &(mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                .get_field("minPrice"),
                            false,
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Bid below minimum".to_string()).to_string_val(),
                            ));
                        };
                        if !(comparison::gt(
                            &bidAmount.clone(),
                            &(mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                .get_field("highestBid"),
                            false,
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Bid not higher than current highest".to_string())
                                    .to_string_val(),
                            ));
                        };
                        let mut underlying: Value =
                            (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                .get_field("paymentToken");
                        let mut token: Value = mapping::value_mapping_get(
                            &self.auction_tokens.clone(),
                            &underlying.clone(),
                        );
                        if !(comparison::ne(
                            &cast::uint_to_address(&(token.clone()))?,
                            &Value::ADDRESS_ZERO,
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("AuctionToken not registered".to_string())
                                    .to_string_val(),
                            ));
                        };
                        let mut currentBalance: Value = {
                            let __target = (token.clone()).to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("balanceOf(address)"),
                                &[ctx.msg_sender()],
                            );
                            let __result = calls::external_call(
                                ctx,
                                calls::CallKind::Call,
                                __target,
                                U256::ZERO,
                                __calldata,
                            )?;
                            if !__result.success {
                                return Err(Revert::raw(__result.return_data));
                            }
                            {
                                let __types = vec![abi::parse_abi_type("uint256")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                                let __vals = abi::abi_decode(&__result.return_data, &__types)
                                    .unwrap_or_default();
                                __vals.into_iter().next().unwrap_or(Value::Default)
                            }
                        };
                        let mut currentlyLocked: Value = mapping::value_mapping_get(
                            &mapping::value_mapping_get(
                                &self.locked_tokens.clone(),
                                &ctx.msg_sender(),
                            ),
                            &underlying.clone(),
                        );
                        let mut available: Value = if (comparison::gt(
                            &currentBalance.clone(),
                            &currentlyLocked.clone(),
                            false,
                        ))
                        .is_true()
                        {
                            {
                                let __l = currentBalance.clone();
                                let __r = currentlyLocked.clone();
                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                            }
                        } else {
                            Value::parse_int(256u16, "0")
                        };
                        if (comparison::eq(
                            &(mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                .get_field("highestBidder"),
                            &ctx.msg_sender(),
                        ))
                        .is_true()
                        {
                            let mut additionalRequired: Value = {
                                let __l = bidAmount.clone();
                                let __r = (mapping::value_mapping_get(
                                    &self.auctions,
                                    &auctionId.clone(),
                                ))
                                .get_field("highestBid");
                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                            };
                            if !(comparison::ge(
                                &available.clone(),
                                &additionalRequired.clone(),
                                false,
                            ))
                            .is_true()
                            {
                                return Err(Revert::error(
                                    Value::String(
                                        "Not enough unlocked tokens for additional bid".to_string(),
                                    )
                                    .to_string_val(),
                                ));
                            };
                            {
                                let __k0_145 = ctx.msg_sender();
                                let __k1_146 = underlying.clone();
                                let mut __t0_147 = mapping::value_mapping_get(
                                    &self.locked_tokens.clone(),
                                    &__k0_145,
                                );
                                let __val = {
                                    let __lhs = mapping::value_mapping_get(
                                        &mapping::value_mapping_get(
                                            &self.locked_tokens.clone(),
                                            &ctx.msg_sender(),
                                        ),
                                        &underlying.clone(),
                                    );
                                    let __rhs = additionalRequired.clone();
                                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                                };
                                mapping::value_mapping_set(&mut __t0_147, &__k1_146, __val.clone());
                                mapping::value_mapping_set(
                                    &mut self.locked_tokens,
                                    &__k0_145,
                                    __t0_147,
                                );
                            };
                            {
                                let __val = bidAmount.clone();
                                {
                                    let mut __storage_val = mapping::value_mapping_get(
                                        &self.auctions,
                                        &auctionId.clone(),
                                    );
                                    __storage_val.set_field("highestBid", __val.clone());
                                    mapping::value_mapping_set(
                                        &mut self.auctions,
                                        &auctionId.clone(),
                                        __storage_val,
                                    );
                                };
                            };
                        } else {
                            if !(comparison::ge(&available.clone(), &bidAmount.clone(), false))
                                .is_true()
                            {
                                return Err(Revert::error(
                                    Value::String("Not enough unlocked tokens for bid".to_string())
                                        .to_string_val(),
                                ));
                            };
                            if (comparison::ne(
                                &(mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                    .get_field("highestBidder"),
                                &Value::ADDRESS_ZERO,
                            ))
                            .is_true()
                            {
                                {
                                    let __k0_148 = (mapping::value_mapping_get(
                                        &self.auctions,
                                        &auctionId.clone(),
                                    ))
                                    .get_field("highestBidder");
                                    let __k1_149 = underlying.clone();
                                    let mut __t0_150 = mapping::value_mapping_get(
                                        &self.locked_tokens.clone(),
                                        &__k0_148,
                                    );
                                    let __val = {
                                        let __lhs = mapping::value_mapping_get(
                                            &mapping::value_mapping_get(
                                                &self.locked_tokens.clone(),
                                                &(mapping::value_mapping_get(
                                                    &self.auctions,
                                                    &auctionId.clone(),
                                                ))
                                                .get_field("highestBidder"),
                                            ),
                                            &underlying.clone(),
                                        );
                                        let __rhs = (mapping::value_mapping_get(
                                            &self.auctions,
                                            &auctionId.clone(),
                                        ))
                                        .get_field("highestBid");
                                        arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                                    };
                                    mapping::value_mapping_set(
                                        &mut __t0_150,
                                        &__k1_149,
                                        __val.clone(),
                                    );
                                    mapping::value_mapping_set(
                                        &mut self.locked_tokens,
                                        &__k0_148,
                                        __t0_150,
                                    );
                                };
                            }
                            {
                                let __k0_151 = ctx.msg_sender();
                                let __k1_152 = underlying.clone();
                                let mut __t0_153 = mapping::value_mapping_get(
                                    &self.locked_tokens.clone(),
                                    &__k0_151,
                                );
                                let __val = {
                                    let __lhs = mapping::value_mapping_get(
                                        &mapping::value_mapping_get(
                                            &self.locked_tokens.clone(),
                                            &ctx.msg_sender(),
                                        ),
                                        &underlying.clone(),
                                    );
                                    let __rhs = bidAmount.clone();
                                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                                };
                                mapping::value_mapping_set(&mut __t0_153, &__k1_152, __val.clone());
                                mapping::value_mapping_set(
                                    &mut self.locked_tokens,
                                    &__k0_151,
                                    __t0_153,
                                );
                            };
                            {
                                let __val = bidAmount.clone();
                                {
                                    let mut __storage_val = mapping::value_mapping_get(
                                        &self.auctions,
                                        &auctionId.clone(),
                                    );
                                    __storage_val.set_field("highestBid", __val.clone());
                                    mapping::value_mapping_set(
                                        &mut self.auctions,
                                        &auctionId.clone(),
                                        __storage_val,
                                    );
                                };
                            };
                            {
                                let __val = ctx.msg_sender();
                                {
                                    let mut __storage_val = mapping::value_mapping_get(
                                        &self.auctions,
                                        &auctionId.clone(),
                                    );
                                    __storage_val.set_field("highestBidder", __val.clone());
                                    mapping::value_mapping_set(
                                        &mut self.auctions,
                                        &auctionId.clone(),
                                        __storage_val,
                                    );
                                };
                            };
                        }
                        {
                            let __emit_arg_0 = auctionId.clone();
                            let __emit_arg_1 = ctx.msg_sender();
                            let __emit_arg_2 = bidAmount.clone();
                            self.emit_new_bid_63268(
                                ctx,
                                &__emit_arg_0,
                                &__emit_arg_1,
                                &__emit_arg_2,
                            )?;
                        }
                        if (comparison::ge(
                            &bidAmount.clone(),
                            &(mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                .get_field("askingPrice"),
                            false,
                        ))
                        .is_true()
                        {
                            {
                                let __val = ctx.block_timestamp();
                                {
                                    let mut __storage_val = mapping::value_mapping_get(
                                        &self.auctions,
                                        &auctionId.clone(),
                                    );
                                    __storage_val.set_field("endTime", __val.clone());
                                    mapping::value_mapping_set(
                                        &mut self.auctions,
                                        &auctionId.clone(),
                                        __storage_val,
                                    );
                                };
                            };
                            {
                                let __arg_0 = auctionId.clone();
                                self._settle_auction_51087(ctx, __arg_0)?
                            };
                        }
                    }
                    None
                };
                {
                    self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(())
    }
    pub fn _settle_auction_51087(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if !(comparison::ge(
            &ctx.block_timestamp(),
            &(mapping::value_mapping_get(&self.auctions, &auctionId.clone())).get_field("endTime"),
            false,
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("Auction not ended".to_string()).to_string_val(),
            ));
        };
        if !(Value::Bool(
            !((mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                .get_field("settled"))
            .is_true(),
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("Auction already settled".to_string()).to_string_val(),
            ));
        };
        {
            let __val = Value::Bool(true);
            {
                let mut __storage_val =
                    mapping::value_mapping_get(&self.auctions, &auctionId.clone());
                __storage_val.set_field("settled", __val.clone());
                mapping::value_mapping_set(&mut self.auctions, &auctionId.clone(), __storage_val);
            };
        };
        let mut underlying: Value =
            (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                .get_field("paymentToken");
        let mut token: Value =
            mapping::value_mapping_get(&self.auction_tokens.clone(), &underlying.clone());
        {
            let __target = (self.vault.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("setApprovalForNFT(address,uint256)"),
                &[
                    (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                        .get_field("nftContract"),
                    (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                        .get_field("tokenId"),
                ],
            );
            let __result =
                calls::external_call(ctx, calls::CallKind::Call, __target, U256::ZERO, __calldata)?;
            if !__result.success {
                return Err(Revert::raw(__result.return_data));
            }
            Value::Default
        };
        if (comparison::ne(
            &(mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                .get_field("highestBidder"),
            &Value::ADDRESS_ZERO,
        ))
        .is_true()
        {
            {
                let __target = ((mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                    .get_field("nftContract"))
                .to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("transferFrom(address,address,uint256)"),
                    &[
                        cast::uint_to_address(&(self.vault.clone()))?,
                        (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                            .get_field("highestBidder"),
                        (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                            .get_field("tokenId"),
                    ],
                );
                let __result = calls::external_call(
                    ctx,
                    calls::CallKind::Call,
                    __target,
                    U256::ZERO,
                    __calldata,
                )?;
                if !__result.success {
                    return Err(Revert::raw(__result.return_data));
                }
                Value::Default
            };
            {
                let __k0_154 = (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                    .get_field("highestBidder");
                let __k1_155 = underlying.clone();
                let mut __t0_156 =
                    mapping::value_mapping_get(&self.locked_tokens.clone(), &__k0_154);
                let __val = {
                    let __lhs = mapping::value_mapping_get(
                        &mapping::value_mapping_get(
                            &self.locked_tokens.clone(),
                            &(mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                .get_field("highestBidder"),
                        ),
                        &underlying.clone(),
                    );
                    let __rhs = (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                        .get_field("highestBid");
                    arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(&mut __t0_156, &__k1_155, __val.clone());
                mapping::value_mapping_set(&mut self.locked_tokens, &__k0_154, __t0_156);
            };
            {
                let __target = (token.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("transferFrom(address,address,uint256)"),
                    &[
                        (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                            .get_field("highestBidder"),
                        (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                            .get_field("seller"),
                        (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                            .get_field("highestBid"),
                    ],
                );
                let __result = calls::external_call(
                    ctx,
                    calls::CallKind::Call,
                    __target,
                    U256::ZERO,
                    __calldata,
                )?;
                if !__result.success {
                    return Err(Revert::raw(__result.return_data));
                }
                {
                    let __types =
                        vec![abi::parse_abi_type("bool").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            };
        } else {
            {
                let __target = ((mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                    .get_field("nftContract"))
                .to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("transferFrom(address,address,uint256)"),
                    &[
                        cast::uint_to_address(&(self.vault.clone()))?,
                        (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                            .get_field("seller"),
                        (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                            .get_field("tokenId"),
                    ],
                );
                let __result = calls::external_call(
                    ctx,
                    calls::CallKind::Call,
                    __target,
                    U256::ZERO,
                    __calldata,
                )?;
                if !__result.success {
                    return Err(Revert::raw(__result.return_data));
                }
                Value::Default
            };
        }
        {
            let __emit_arg_0 = auctionId.clone();
            let __emit_arg_1 = (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                .get_field("highestBidder");
            let __emit_arg_2 = (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                .get_field("highestBid");
            self.emit_auction_settled_63276(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
        }
        Ok(())
    }
    #[sig("settleAuction(uint256)")]
    pub fn settle_auction_51099(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                    {
                        {
                            let __arg_0 = auctionId.clone();
                            self._settle_auction_51087(ctx, __arg_0)?
                        };
                    }
                    None
                };
                {
                    self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(())
    }
    #[sig("createDutchAuction(address,uint256,uint256,uint256,address,uint256)")]
    pub fn create_dutch_auction_51210(
        &mut self,
        ctx: &mut ExecCtx,
        mut nftContract: Value,
        mut tokenId: Value,
        mut startingPrice: Value,
        mut minPrice: Value,
        mut paymentToken: Value,
        mut duration: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                    {
                        if !(comparison::gt(
                            &duration.clone(),
                            &Value::parse_int(256u16, "0"),
                            false,
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Duration must be > 0".to_string()).to_string_val(),
                            ));
                        };
                        if !(comparison::gt(&startingPrice.clone(), &minPrice.clone(), false))
                            .is_true()
                        {
                            return Err(Revert::error(
                                Value::String(
                                    "Starting price must be greater than min price".to_string(),
                                )
                                .to_string_val(),
                            ));
                        };
                        if !(mapping::value_mapping_get(
                            &self.is_token_approved.clone(),
                            &paymentToken.clone(),
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Payment token not approved".to_string())
                                    .to_string_val(),
                            ));
                        };
                        {
                            let __target = (nftContract.clone()).to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("transferFrom(address,address,uint256)"),
                                &[
                                    ctx.msg_sender(),
                                    cast::uint_to_address(&(self.vault.clone()))?,
                                    tokenId.clone(),
                                ],
                            );
                            let __result = calls::external_call(
                                ctx,
                                calls::CallKind::Call,
                                __target,
                                U256::ZERO,
                                __calldata,
                            )?;
                            if !__result.success {
                                return Err(Revert::raw(__result.return_data));
                            }
                            Value::Default
                        };
                        {
                            let __target = (self.vault.clone()).to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("setApprovalForNFT(address,uint256)"),
                                &[nftContract.clone(), tokenId.clone()],
                            );
                            let __result = calls::external_call(
                                ctx,
                                calls::CallKind::Call,
                                __target,
                                U256::ZERO,
                                __calldata,
                            )?;
                            if !__result.success {
                                return Err(Revert::raw(__result.return_data));
                            }
                            Value::Default
                        };
                        let mut startTime: Value = ctx.block_timestamp();
                        let mut endTime: Value = {
                            let __l = startTime.clone();
                            let __r = duration.clone();
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        };
                        {
                            let __val = {
                                let mut __map = IndexMap::new();
                                __map.insert("seller".to_string(), ctx.msg_sender());
                                __map.insert("nftContract".to_string(), nftContract.clone());
                                __map.insert("tokenId".to_string(), tokenId.clone());
                                __map.insert("minPrice".to_string(), minPrice.clone());
                                __map.insert("askingPrice".to_string(), startingPrice.clone());
                                __map.insert("paymentToken".to_string(), paymentToken.clone());
                                __map.insert("startTime".to_string(), startTime.clone());
                                __map.insert("endTime".to_string(), endTime.clone());
                                __map.insert("highestBidder".to_string(), Value::ADDRESS_ZERO);
                                __map.insert(
                                    "highestBid".to_string(),
                                    Value::parse_int(256u16, "0"),
                                );
                                __map.insert("settled".to_string(), Value::Bool(false));
                                __map.insert("isDutch".to_string(), Value::Bool(true));
                                Value::Struct(__map)
                            };
                            mapping::value_mapping_set(
                                &mut self.auctions,
                                &self.auction_count.clone(),
                                __val.clone(),
                            );
                        };
                        {
                            let __emit_arg_0 = self.auction_count.clone();
                            let __emit_arg_1 = ctx.msg_sender();
                            let __emit_arg_2 = nftContract.clone();
                            let __emit_arg_3 = tokenId.clone();
                            let __emit_arg_4 = minPrice.clone();
                            let __emit_arg_5 = startingPrice.clone();
                            let __emit_arg_6 = paymentToken.clone();
                            let __emit_arg_7 = startTime.clone();
                            let __emit_arg_8 = endTime.clone();
                            let __emit_arg_9 = Value::Bool(true);
                            self.emit_auction_created_63260(
                                ctx,
                                &__emit_arg_0,
                                &__emit_arg_1,
                                &__emit_arg_2,
                                &__emit_arg_3,
                                &__emit_arg_4,
                                &__emit_arg_5,
                                &__emit_arg_6,
                                &__emit_arg_7,
                                &__emit_arg_8,
                                &__emit_arg_9,
                            )?;
                        }
                        {
                            let __old_val = self.auction_count.clone();
                            let __new_val = arithmetic::increment(ctx, &__old_val, 256u16, false)?;
                            self.auction_count = __new_val;
                            __old_val
                        };
                    }
                    None
                };
                {
                    self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(())
    }
    #[sig("getCurrentPrice(uint256)")]
    pub fn get_current_price_51277(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        if !((mapping::value_mapping_get(&self.auctions, &auctionId.clone())).get_field("isDutch"))
            .is_true()
        {
            return Err(Revert::error(
                Value::String("Auction is not a Dutch auction".to_string()).to_string_val(),
            ));
        };
        if (comparison::ge(
            &ctx.block_timestamp(),
            &(mapping::value_mapping_get(&self.auctions, &auctionId.clone())).get_field("endTime"),
            false,
        ))
        .is_true()
        {
            return Ok(
                (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                    .get_field("minPrice"),
            );
        } else {
            let mut elapsed: Value = {
                let __l = ctx.block_timestamp();
                let __r = (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                    .get_field("startTime");
                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
            };
            let mut duration: Value = {
                let __l = (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                    .get_field("endTime");
                let __r = (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                    .get_field("startTime");
                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
            };
            let mut priceDiff: Value = {
                let __l = (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                    .get_field("askingPrice");
                let __r = (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                    .get_field("minPrice");
                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
            };
            return Ok({
                let __l = (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                    .get_field("askingPrice");
                let __r = {
                    let __l = {
                        let __l = priceDiff.clone();
                        let __r = elapsed.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = duration.clone();
                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                };
                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
            });
        }
        Ok(Value::Default)
    }
    #[sig("buy(uint256)")]
    pub fn buy_51383(&mut self, ctx: &mut ExecCtx, mut auctionId: Value) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                    {
                        if !((mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                            .get_field("isDutch"))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Not a Dutch auction".to_string()).to_string_val(),
                            ));
                        };
                        if !(Value::Bool(
                            !((mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                .get_field("settled"))
                            .is_true(),
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Auction already settled".to_string())
                                    .to_string_val(),
                            ));
                        };
                        let mut currentPrice: Value = {
                            let __arg_0 = auctionId.clone();
                            self.get_current_price_51277(ctx, __arg_0)?
                        };
                        {
                            let __target =
                                ((mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                    .get_field("nftContract"))
                                .to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("transferFrom(address,address,uint256)"),
                                &[
                                    cast::uint_to_address(&(self.vault.clone()))?,
                                    ctx.msg_sender(),
                                    (mapping::value_mapping_get(
                                        &self.auctions,
                                        &auctionId.clone(),
                                    ))
                                    .get_field("tokenId"),
                                ],
                            );
                            let __result = calls::external_call(
                                ctx,
                                calls::CallKind::Call,
                                __target,
                                U256::ZERO,
                                __calldata,
                            )?;
                            if !__result.success {
                                return Err(Revert::raw(__result.return_data));
                            }
                            Value::Default
                        };
                        let mut token: Value = mapping::value_mapping_get(
                            &self.auction_tokens.clone(),
                            &(mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                .get_field("paymentToken"),
                        );
                        if !(comparison::ne(
                            &cast::uint_to_address(&(token.clone()))?,
                            &Value::ADDRESS_ZERO,
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("AuctionToken not registered".to_string())
                                    .to_string_val(),
                            ));
                        };
                        {
                            let __target = (token.clone()).to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("transferFrom(address,address,uint256)"),
                                &[
                                    ctx.msg_sender(),
                                    (mapping::value_mapping_get(
                                        &self.auctions,
                                        &auctionId.clone(),
                                    ))
                                    .get_field("seller"),
                                    currentPrice.clone(),
                                ],
                            );
                            let __result = calls::external_call(
                                ctx,
                                calls::CallKind::Call,
                                __target,
                                U256::ZERO,
                                __calldata,
                            )?;
                            if !__result.success {
                                return Err(Revert::raw(__result.return_data));
                            }
                            {
                                let __types =
                                    vec![abi::parse_abi_type("bool")
                                        .unwrap_or(abi::AbiType::Uint(256))];
                                let __vals = abi::abi_decode(&__result.return_data, &__types)
                                    .unwrap_or_default();
                                __vals.into_iter().next().unwrap_or(Value::Default)
                            }
                        };
                        {
                            let __val = Value::Bool(true);
                            {
                                let mut __storage_val =
                                    mapping::value_mapping_get(&self.auctions, &auctionId.clone());
                                __storage_val.set_field("settled", __val.clone());
                                mapping::value_mapping_set(
                                    &mut self.auctions,
                                    &auctionId.clone(),
                                    __storage_val,
                                );
                            };
                        };
                        {
                            let __val = ctx.msg_sender();
                            {
                                let mut __storage_val =
                                    mapping::value_mapping_get(&self.auctions, &auctionId.clone());
                                __storage_val.set_field("highestBidder", __val.clone());
                                mapping::value_mapping_set(
                                    &mut self.auctions,
                                    &auctionId.clone(),
                                    __storage_val,
                                );
                            };
                        };
                        {
                            let __val = currentPrice.clone();
                            {
                                let mut __storage_val =
                                    mapping::value_mapping_get(&self.auctions, &auctionId.clone());
                                __storage_val.set_field("highestBid", __val.clone());
                                mapping::value_mapping_set(
                                    &mut self.auctions,
                                    &auctionId.clone(),
                                    __storage_val,
                                );
                            };
                        };
                        {
                            let __emit_arg_0 = auctionId.clone();
                            let __emit_arg_1 = ctx.msg_sender();
                            let __emit_arg_2 = currentPrice.clone();
                            self.emit_auction_settled_63276(
                                ctx,
                                &__emit_arg_0,
                                &__emit_arg_1,
                                &__emit_arg_2,
                            )?;
                        }
                    }
                    None
                };
                {
                    self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(())
    }
    #[sig("cancelDutchAuction(uint256)")]
    pub fn cancel_dutch_auction_51448(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                    {
                        if !((mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                            .get_field("isDutch"))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Not a Dutch auction".to_string()).to_string_val(),
                            ));
                        };
                        if !(Value::Bool(
                            !((mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                .get_field("settled"))
                            .is_true(),
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Auction already settled".to_string())
                                    .to_string_val(),
                            ));
                        };
                        if !(comparison::eq(
                            &ctx.msg_sender(),
                            &(mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                .get_field("seller"),
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Only seller can cancel".to_string()).to_string_val(),
                            ));
                        };
                        {
                            let __val = Value::Bool(true);
                            {
                                let mut __storage_val =
                                    mapping::value_mapping_get(&self.auctions, &auctionId.clone());
                                __storage_val.set_field("settled", __val.clone());
                                mapping::value_mapping_set(
                                    &mut self.auctions,
                                    &auctionId.clone(),
                                    __storage_val,
                                );
                            };
                        };
                        {
                            let __target =
                                ((mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                    .get_field("nftContract"))
                                .to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("transferFrom(address,address,uint256)"),
                                &[
                                    cast::uint_to_address(&(self.vault.clone()))?,
                                    (mapping::value_mapping_get(
                                        &self.auctions,
                                        &auctionId.clone(),
                                    ))
                                    .get_field("seller"),
                                    (mapping::value_mapping_get(
                                        &self.auctions,
                                        &auctionId.clone(),
                                    ))
                                    .get_field("tokenId"),
                                ],
                            );
                            let __result = calls::external_call(
                                ctx,
                                calls::CallKind::Call,
                                __target,
                                U256::ZERO,
                                __calldata,
                            )?;
                            if !__result.success {
                                return Err(Revert::raw(__result.return_data));
                            }
                            Value::Default
                        };
                        {
                            let __emit_arg_0 = auctionId.clone();
                            let __emit_arg_1 =
                                (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                    .get_field("seller");
                            let __emit_arg_2 = Value::parse_int(256u16, "0");
                            self.emit_auction_settled_63276(
                                ctx,
                                &__emit_arg_0,
                                &__emit_arg_1,
                                &__emit_arg_2,
                            )?;
                        }
                    }
                    None
                };
                {
                    self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(())
    }
    #[sig("vault()")]
    pub fn vault_63034(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_vault());
        Ok(Value::Default)
    }
    #[sig("auctionTokens(address)")]
    pub fn auction_tokens_63043(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_auction_tokens(underlying));
        Ok(Value::Default)
    }
    #[sig("lockedTokens(address,address)")]
    pub fn locked_tokens_63053(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut underlying: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_locked_tokens(account, underlying));
        Ok(Value::Default)
    }
    #[sig("isTokenApproved(address)")]
    pub fn is_token_approved_63061(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_is_token_approved(underlying));
        Ok(Value::Default)
    }
    #[sig("auctionCount()")]
    pub fn auction_count_63066(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_auction_count());
        Ok(Value::Default)
    }
    #[sig("auctions(uint256)")]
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
        return Ok(self.__get_auctions(auctionId));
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
    pub fn __IAuctionManager_get_current_price_63104(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getCurrentPrice"
        )));
    }
    pub fn __IAuctionManager_register_auction_token_63114(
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
    pub fn __IAuctionManager_approve_token_63120(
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
    pub fn __IAuctionManager_rescue_tokens_63128(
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
    pub fn __IAuctionManager_invest_in_strategy_63136(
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
    pub fn __IAuctionManager_divest_from_strategy_63144(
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
    pub fn __IAuctionManager_deposit_erc20_63152(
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
    pub fn __IAuctionManager_withdraw_erc20_63160(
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
    pub fn __IAuctionManager_create_auction_63179(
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
    pub fn __IAuctionManager_bid_63186(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
        mut bidAmount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "bid")));
        Ok(())
    }
    pub fn __IAuctionManager_settle_auction_63191(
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
    pub fn __IAuctionManager_create_dutch_auction_63208(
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
    pub fn __IAuctionManager_buy_63213(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "buy")));
        Ok(())
    }
    pub fn __IAuctionManager_cancel_dutch_auction_63218(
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
    #[sig("owner()")]
    pub fn owner_39985(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(self.__Ownable__owner.clone());
        Ok(Value::Default)
    }
    pub fn _check_owner_40002(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::ne(&{ self.owner_39985(ctx)? }, &{
            self._msg_sender_44295(ctx)?
        }))
        .is_true()
        {
            revert!("OwnableUnauthorizedAccount", {
                self._msg_sender_44295(ctx)?
            });
        }
        Ok(())
    }
    #[sig("renounceOwnership()")]
    pub fn renounce_ownership_40016(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    {
                        let __arg_0 = Value::ADDRESS_ZERO;
                        self._transfer_ownership_40064(ctx, __arg_0)?
                    };
                }
            }
        }
        Ok(())
    }
    #[sig("transferOwnership(address)")]
    pub fn transfer_ownership_40044(
        &mut self,
        ctx: &mut ExecCtx,
        mut newOwner: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if (comparison::eq(&newOwner.clone(), &Value::ADDRESS_ZERO)).is_true() {
                        revert!("OwnableInvalidOwner", Value::ADDRESS_ZERO);
                    }
                    {
                        let __arg_0 = newOwner.clone();
                        self._transfer_ownership_40064(ctx, __arg_0)?
                    };
                }
            }
        }
        Ok(())
    }
    pub fn _transfer_ownership_40064(
        &mut self,
        ctx: &mut ExecCtx,
        mut newOwner: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        let mut oldOwner: Value = self.__Ownable__owner.clone();
        self.__Ownable__owner = newOwner.clone();
        {
            let __emit_arg_0 = oldOwner.clone();
            let __emit_arg_1 = newOwner.clone();
            self.emit_ownership_transferred_39942(ctx, &__emit_arg_0, &__emit_arg_1)?;
        }
        Ok(())
    }
    pub fn _msg_sender_44295(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(ctx.msg_sender());
        Ok(Value::Default)
    }
    pub fn _msg_data_44304(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(Value::Bytes(ctx.msg.data.clone()));
        Ok(Value::Default)
    }
    pub fn _context_suffix_length_44312(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(Value::parse_int(256u16, "0"));
        Ok(Value::Default)
    }
    pub fn __ReentrancyGuard__non_reentrant_before_view_44935(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if ({ self._reentrancy_guard_entered_44977(ctx)? }).is_true() {
                revert!("ReentrancyGuardReentrantCall");
            }
        }
        Ok(())
    }
    pub fn __ReentrancyGuard__non_reentrant_before_44950(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                self.__ReentrancyGuard__non_reentrant_before_view_44935(ctx)?
            };
            {
                let __val = ReentrancyGuard::ENTERED();
                let __slot = {
                    let __arg_0 = { self._reentrancy_guard_storage_slot_44985(ctx)? };
                    StorageSlot::get_uint256_slot_45054(ctx, __arg_0)?
                }
                .to_u256()
                    + U256::from(0u64);
                ctx.sstore(__slot, __val.to_u256())?;
            };
        }
        Ok(())
    }
    pub fn __ReentrancyGuard__non_reentrant_after_44962(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __val = ReentrancyGuard::NOT_ENTERED();
                let __slot = {
                    let __arg_0 = { self._reentrancy_guard_storage_slot_44985(ctx)? };
                    StorageSlot::get_uint256_slot_45054(ctx, __arg_0)?
                }
                .to_u256()
                    + U256::from(0u64);
                ctx.sstore(__slot, __val.to_u256())?;
            };
        }
        Ok(())
    }
    pub fn _reentrancy_guard_entered_44977(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(comparison::eq(
            &{
                let __slot = {
                    let __arg_0 = { self._reentrancy_guard_storage_slot_44985(ctx)? };
                    StorageSlot::get_uint256_slot_45054(ctx, __arg_0)?
                }
                .to_u256()
                    + U256::from(0u64);
                Value::uint(256u16, ctx.sload(__slot))
            },
            &ReentrancyGuard::ENTERED(),
        ));
        Ok(Value::Default)
    }
    pub fn _reentrancy_guard_storage_slot_44985(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(ReentrancyGuard::REENTRANCY_GUARD_STORAGE());
        Ok(Value::Default)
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
    pub fn ERROR_OWNABLEUNAUTHORIZEDACCOUNT() -> [u8; 4] {
        abi::function_selector("OwnableUnauthorizedAccount(address)")
    }
    pub fn ERROR_OWNABLEINVALIDOWNER() -> [u8; 4] {
        abi::function_selector("OwnableInvalidOwner(address)")
    }
    pub fn emit_ownership_transferred_39942(
        &self,
        ctx: &mut ExecCtx,
        previousOwner: &Value,
        newOwner: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "OwnershipTransferred",
            "",
            &[
                ("previousOwner", previousOwner.clone()),
                ("newOwner", newOwner.clone()),
            ],
            &[],
        )
    }
    pub fn ERROR_REENTRANCYGUARDREENTRANTCALL() -> [u8; 4] {
        abi::function_selector("ReentrancyGuardReentrantCall()")
    }
    #[getter]
    #[sig("vault()")]
    pub fn __get_vault(&self) -> Value {
        self.vault.clone()
    }
    #[getter]
    #[sig("auctionTokens(contract IERC20)")]
    pub fn __get_auction_tokens(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.auction_tokens.clone(), &__key0)
    }
    #[getter]
    #[sig("lockedTokens(address,contract IERC20)")]
    pub fn __get_locked_tokens(&self, __key0: Value, __key1: Value) -> Value {
        mapping::value_mapping_get(
            &mapping::value_mapping_get(&self.locked_tokens.clone(), &__key0),
            &__key1,
        )
    }
    #[getter]
    #[sig("isTokenApproved(contract IERC20)")]
    pub fn __get_is_token_approved(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.is_token_approved.clone(), &__key0)
    }
    #[getter]
    #[sig("auctionCount()")]
    pub fn __get_auction_count(&self) -> Value {
        self.auction_count.clone()
    }
    #[getter]
    #[sig("auctions(uint256)")]
    pub fn __get_auctions(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.auctions.clone(), &__key0)
    }
}
pub struct AuctionManagerApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for AuctionManagerApi {
    type Handler = AuctionManager;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
        self.addr
    }
}
impl AuctionManagerApi {
    pub fn register_auction_token(
        &self,
        p0: alloy_primitives::Address,
        p1: String,
        p2: String,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "registerAuctionToken(address,string,string)",
        )
        .args(vec![p0.into_value(), p1.into_value(), p2.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn approve_token(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "approveToken(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn rescue_tokens(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "rescueTokens(address,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn invest_in_strategy(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "investInStrategy(address,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn divest_from_strategy(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "divestFromStrategy(address,uint256)",
        )
        .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn deposit_erc20(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "depositERC20(address,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn withdraw_erc20(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "withdrawERC20(address,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn create_auction(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
        p2: U256,
        p3: U256,
        p4: alloy_primitives::Address,
        p5: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "createAuction(address,uint256,uint256,uint256,address,uint256)",
        )
        .args(vec![
            p0.into_value(),
            p1.into_value(),
            p2.into_value(),
            p3.into_value(),
            p4.into_value(),
            p5.into_value(),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn bid(&self, p0: U256, p1: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "bid(uint256,uint256)")
            .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn settle_auction(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "settleAuction(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn create_dutch_auction(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
        p2: U256,
        p3: U256,
        p4: alloy_primitives::Address,
        p5: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "createDutchAuction(address,uint256,uint256,uint256,address,uint256)",
        )
        .args(vec![
            p0.into_value(),
            p1.into_value(),
            p2.into_value(),
            p3.into_value(),
            p4.into_value(),
            p5.into_value(),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_current_price(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getCurrentPrice(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn buy(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "buy(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn cancel_dutch_auction(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "cancelDutchAuction(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn vault(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "vault()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn auction_tokens(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "auctionTokens(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn locked_tokens(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "lockedTokens(address,address)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn is_token_approved(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "isTokenApproved(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn auction_count(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "auctionCount()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn auctions(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<Auction::Returns> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "auctions(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn owner(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "owner()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn renounce_ownership(&self) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "renounceOwnership()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer_ownership(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "transferOwnership(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
}
