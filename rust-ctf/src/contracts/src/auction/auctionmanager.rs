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
pub struct AuctionManager {
    pub __Ownable__owner: Value,
    pub vault: Value,
    pub auction_tokens: Value,
    pub locked_tokens: Value,
    pub is_token_approved: Value,
    pub auction_count: Value,
    pub auctions: Value,
}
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
        (|| -> EngineResult<Value> {
            Ok(Value::int(256u16, {
                let __s: &str = "1";
                if __s.starts_with('-') {
                    let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                } else if let Ok(__v) = __s.parse::<i128>() {
                    I256::try_from(__v).unwrap()
                } else {
                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                    I256::from_raw(__u)
                }
            }))
        })()
        .expect("constant evaluation failed")
    }
    pub fn ENTERED() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(256u16, {
                let __s: &str = "2";
                if __s.starts_with('-') {
                    let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                } else if let Ok(__v) = __s.parse::<i128>() {
                    I256::try_from(__v).unwrap()
                } else {
                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                    I256::from_raw(__u)
                }
            }))
        })()
        .expect("constant evaluation failed")
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut vaultAddress: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                if (comparison::eq(
                    &initialOwner.clone(),
                    &cast::uint_to_address(
                        &(Value::int(256u16, {
                            let __s: &str = "0";
                            if __s.starts_with('-') {
                                let __abs =
                                    U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                            } else if let Ok(__v) = __s.parse::<i128>() {
                                I256::try_from(__v).unwrap()
                            } else {
                                let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                I256::from_raw(__u)
                            }
                        })),
                    )?,
                ))
                .is_true()
                {
                    return Err(abi::encode_custom_error(
                        "OwnableInvalidOwner",
                        &[cast::uint_to_address(
                            &(Value::int(256u16, {
                                let __s: &str = "0";
                                if __s.starts_with('-') {
                                    let __abs =
                                        U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                } else if let Ok(__v) = __s.parse::<i128>() {
                                    I256::try_from(__v).unwrap()
                                } else {
                                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(__u)
                                }
                            })),
                        )?],
                    ));
                }
                {
                    let __arg_0 = initialOwner.clone();
                    self._transfer_ownership_40064(ctx, __arg_0)?
                };
            }
        }
        {
            self.vault = vaultAddress.clone();
        }
        Ok(())
    }
    pub fn register_auction_token_50345(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
        mut name: Value,
        mut symbol: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if !(comparison::eq(
                &cast::uint_to_address(
                    &(mapping::value_mapping_get(
                        &self.auction_tokens.clone(),
                        &underlying.clone(),
                    )),
                )?,
                &cast::uint_to_address(
                    &(Value::int(256u16, {
                        let __s: &str = "0";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    })),
                )?,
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
                let __val = token.clone();
                mapping::value_mapping_set(
                    &mut self.auction_tokens,
                    &underlying.clone(),
                    __val.clone(),
                );
            };
        }
        Ok(())
    }
    pub fn approve_token_50374(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
    pub fn rescue_tokens_50419(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                        &cast::uint_to_address(
                            &(Value::int(256u16, {
                                let __s: &str = "0";
                                if __s.starts_with('-') {
                                    let __abs =
                                        U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                } else if let Ok(__v) = __s.parse::<i128>() {
                                    I256::try_from(__v).unwrap()
                                } else {
                                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(__u)
                                }
                            })),
                        )?,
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
    pub fn invest_in_strategy_50437(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
    pub fn divest_from_strategy_50455(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
    pub fn deposit_erc20_50520(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                    {
                        if !(comparison::gt(
                            &amount.clone(),
                            &Value::int(256u16, {
                                let __s: &str = "0";
                                if __s.starts_with('-') {
                                    let __abs =
                                        U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                } else if let Ok(__v) = __s.parse::<i128>() {
                                    I256::try_from(__v).unwrap()
                                } else {
                                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(__u)
                                }
                            }),
                            false,
                        ))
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
                            &cast::uint_to_address(
                                &(Value::int(256u16, {
                                    let __s: &str = "0";
                                    if __s.starts_with('-') {
                                        let __abs = U256::from_str_radix(&__s[1..], 10)
                                            .unwrap_or(U256::ZERO);
                                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                        I256::try_from(__v).unwrap()
                                    } else {
                                        let __u =
                                            U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                        I256::from_raw(__u)
                                    }
                                })),
                            )?,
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
    pub fn withdraw_erc20_50639(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                            &cast::uint_to_address(
                                &(Value::int(256u16, {
                                    let __s: &str = "0";
                                    if __s.starts_with('-') {
                                        let __abs = U256::from_str_radix(&__s[1..], 10)
                                            .unwrap_or(U256::ZERO);
                                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                        I256::try_from(__v).unwrap()
                                    } else {
                                        let __u =
                                            U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                        I256::from_raw(__u)
                                    }
                                })),
                            )?,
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
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                            &Value::int(256u16, {
                                let __s: &str = "0";
                                if __s.starts_with('-') {
                                    let __abs =
                                        U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                } else if let Ok(__v) = __s.parse::<i128>() {
                                    I256::try_from(__v).unwrap()
                                } else {
                                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(__u)
                                }
                            }),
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
                                __map.insert(
                                    "highestBidder".to_string(),
                                    cast::uint_to_address(
                                        &(Value::int(256u16, {
                                            let __s: &str = "0";
                                            if __s.starts_with('-') {
                                                let __abs = U256::from_str_radix(&__s[1..], 10)
                                                    .unwrap_or(U256::ZERO);
                                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                            } else if let Ok(__v) = __s.parse::<i128>() {
                                                I256::try_from(__v).unwrap()
                                            } else {
                                                let __u = U256::from_str_radix(__s, 10)
                                                    .unwrap_or(U256::ZERO);
                                                I256::from_raw(__u)
                                            }
                                        })),
                                    )?,
                                );
                                __map.insert(
                                    "highestBid".to_string(),
                                    Value::int(256u16, {
                                        let __s: &str = "0";
                                        if __s.starts_with('-') {
                                            let __abs = U256::from_str_radix(&__s[1..], 10)
                                                .unwrap_or(U256::ZERO);
                                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                        } else if let Ok(__v) = __s.parse::<i128>() {
                                            I256::try_from(__v).unwrap()
                                        } else {
                                            let __u =
                                                U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                            I256::from_raw(__u)
                                        }
                                    }),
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
    pub fn bid_50961(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
        mut bidAmount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                            &cast::uint_to_address(
                                &(Value::int(256u16, {
                                    let __s: &str = "0";
                                    if __s.starts_with('-') {
                                        let __abs = U256::from_str_radix(&__s[1..], 10)
                                            .unwrap_or(U256::ZERO);
                                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                        I256::try_from(__v).unwrap()
                                    } else {
                                        let __u =
                                            U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                        I256::from_raw(__u)
                                    }
                                })),
                            )?,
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
                            Value::int(256u16, {
                                let __s: &str = "0";
                                if __s.starts_with('-') {
                                    let __abs =
                                        U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                } else if let Ok(__v) = __s.parse::<i128>() {
                                    I256::try_from(__v).unwrap()
                                } else {
                                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(__u)
                                }
                            })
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
                                let __k0_29 = ctx.msg_sender();
                                let __k1_30 = underlying.clone();
                                let mut __t0_31 = mapping::value_mapping_get(
                                    &self.locked_tokens.clone(),
                                    &__k0_29,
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
                                mapping::value_mapping_set(&mut __t0_31, &__k1_30, __val.clone());
                                mapping::value_mapping_set(
                                    &mut self.locked_tokens,
                                    &__k0_29,
                                    __t0_31,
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
                                &cast::uint_to_address(
                                    &(Value::int(256u16, {
                                        let __s: &str = "0";
                                        if __s.starts_with('-') {
                                            let __abs = U256::from_str_radix(&__s[1..], 10)
                                                .unwrap_or(U256::ZERO);
                                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                        } else if let Ok(__v) = __s.parse::<i128>() {
                                            I256::try_from(__v).unwrap()
                                        } else {
                                            let __u =
                                                U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                            I256::from_raw(__u)
                                        }
                                    })),
                                )?,
                            ))
                            .is_true()
                            {
                                {
                                    let __k0_32 = (mapping::value_mapping_get(
                                        &self.auctions,
                                        &auctionId.clone(),
                                    ))
                                    .get_field("highestBidder");
                                    let __k1_33 = underlying.clone();
                                    let mut __t0_34 = mapping::value_mapping_get(
                                        &self.locked_tokens.clone(),
                                        &__k0_32,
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
                                        &mut __t0_34,
                                        &__k1_33,
                                        __val.clone(),
                                    );
                                    mapping::value_mapping_set(
                                        &mut self.locked_tokens,
                                        &__k0_32,
                                        __t0_34,
                                    );
                                };
                            }
                            {
                                let __k0_35 = ctx.msg_sender();
                                let __k1_36 = underlying.clone();
                                let mut __t0_37 = mapping::value_mapping_get(
                                    &self.locked_tokens.clone(),
                                    &__k0_35,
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
                                mapping::value_mapping_set(&mut __t0_37, &__k1_36, __val.clone());
                                mapping::value_mapping_set(
                                    &mut self.locked_tokens,
                                    &__k0_35,
                                    __t0_37,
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
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if !(comparison::ge(
                &ctx.block_timestamp(),
                &(mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                    .get_field("endTime"),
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
                    mapping::value_mapping_set(
                        &mut self.auctions,
                        &auctionId.clone(),
                        __storage_val,
                    );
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
            if (comparison::ne(
                &(mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                    .get_field("highestBidder"),
                &cast::uint_to_address(
                    &(Value::int(256u16, {
                        let __s: &str = "0";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    })),
                )?,
            ))
            .is_true()
            {
                {
                    let __target =
                        ((mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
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
                    let __k0_38 = (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                        .get_field("highestBidder");
                    let __k1_39 = underlying.clone();
                    let mut __t0_40 =
                        mapping::value_mapping_get(&self.locked_tokens.clone(), &__k0_38);
                    let __val = {
                        let __lhs = mapping::value_mapping_get(
                            &mapping::value_mapping_get(
                                &self.locked_tokens.clone(),
                                &(mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                    .get_field("highestBidder"),
                            ),
                            &underlying.clone(),
                        );
                        let __rhs =
                            (mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                                .get_field("highestBid");
                        arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    mapping::value_mapping_set(&mut __t0_40, &__k1_39, __val.clone());
                    mapping::value_mapping_set(&mut self.locked_tokens, &__k0_38, __t0_40);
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
                    let __target =
                        ((mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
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
        }
        Ok(())
    }
    pub fn settle_auction_51099(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                            &Value::int(256u16, {
                                let __s: &str = "0";
                                if __s.starts_with('-') {
                                    let __abs =
                                        U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                } else if let Ok(__v) = __s.parse::<i128>() {
                                    I256::try_from(__v).unwrap()
                                } else {
                                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(__u)
                                }
                            }),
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
                                __map.insert(
                                    "highestBidder".to_string(),
                                    cast::uint_to_address(
                                        &(Value::int(256u16, {
                                            let __s: &str = "0";
                                            if __s.starts_with('-') {
                                                let __abs = U256::from_str_radix(&__s[1..], 10)
                                                    .unwrap_or(U256::ZERO);
                                                I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                            } else if let Ok(__v) = __s.parse::<i128>() {
                                                I256::try_from(__v).unwrap()
                                            } else {
                                                let __u = U256::from_str_radix(__s, 10)
                                                    .unwrap_or(U256::ZERO);
                                                I256::from_raw(__u)
                                            }
                                        })),
                                    )?,
                                );
                                __map.insert(
                                    "highestBid".to_string(),
                                    Value::int(256u16, {
                                        let __s: &str = "0";
                                        if __s.starts_with('-') {
                                            let __abs = U256::from_str_radix(&__s[1..], 10)
                                                .unwrap_or(U256::ZERO);
                                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                        } else if let Ok(__v) = __s.parse::<i128>() {
                                            I256::try_from(__v).unwrap()
                                        } else {
                                            let __u =
                                                U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                            I256::from_raw(__u)
                                        }
                                    }),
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
    pub fn get_current_price_51277(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if !((mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                .get_field("isDutch"))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Auction is not a Dutch auction".to_string()).to_string_val(),
                ));
            };
            if (comparison::ge(
                &ctx.block_timestamp(),
                &(mapping::value_mapping_get(&self.auctions, &auctionId.clone()))
                    .get_field("endTime"),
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
        }
        Ok(Value::Default)
    }
    pub fn buy_51383(&mut self, ctx: &mut ExecCtx, mut auctionId: Value) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                            &cast::uint_to_address(
                                &(Value::int(256u16, {
                                    let __s: &str = "0";
                                    if __s.starts_with('-') {
                                        let __abs = U256::from_str_radix(&__s[1..], 10)
                                            .unwrap_or(U256::ZERO);
                                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                        I256::try_from(__v).unwrap()
                                    } else {
                                        let __u =
                                            U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                        I256::from_raw(__u)
                                    }
                                })),
                            )?,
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
    pub fn cancel_dutch_auction_51448(
        &mut self,
        ctx: &mut ExecCtx,
        mut auctionId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                            let __emit_arg_2 = Value::int(256u16, {
                                let __s: &str = "0";
                                if __s.starts_with('-') {
                                    let __abs =
                                        U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                } else if let Ok(__v) = __s.parse::<i128>() {
                                    I256::try_from(__v).unwrap()
                                } else {
                                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(__u)
                                }
                            });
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
    pub fn vault_63034(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_vault());
        Ok(Value::Default)
    }
    pub fn auction_tokens_63043(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_auction_tokens(underlying));
        Ok(Value::Default)
    }
    pub fn locked_tokens_63053(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut underlying: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_locked_tokens(account, underlying));
        Ok(Value::Default)
    }
    pub fn is_token_approved_63061(
        &mut self,
        ctx: &mut ExecCtx,
        mut underlying: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_is_token_approved(underlying));
        Ok(Value::Default)
    }
    pub fn auction_count_63066(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_auction_count());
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
    pub fn owner_39985(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(self.__Ownable__owner.clone());
        }
        Ok(Value::Default)
    }
    pub fn _check_owner_40002(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::ne(&{ self.owner_39985(ctx)? }, &{
                self._msg_sender_44295(ctx)?
            }))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "OwnableUnauthorizedAccount",
                    &[{ self._msg_sender_44295(ctx)? }],
                ));
            }
        }
        Ok(())
    }
    pub fn renounce_ownership_40016(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    {
                        let __arg_0 = cast::uint_to_address(
                            &(Value::int(256u16, {
                                let __s: &str = "0";
                                if __s.starts_with('-') {
                                    let __abs =
                                        U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                } else if let Ok(__v) = __s.parse::<i128>() {
                                    I256::try_from(__v).unwrap()
                                } else {
                                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(__u)
                                }
                            })),
                        )?;
                        self._transfer_ownership_40064(ctx, __arg_0)?
                    };
                }
            }
        }
        Ok(())
    }
    pub fn transfer_ownership_40044(
        &mut self,
        ctx: &mut ExecCtx,
        mut newOwner: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if (comparison::eq(
                        &newOwner.clone(),
                        &cast::uint_to_address(
                            &(Value::int(256u16, {
                                let __s: &str = "0";
                                if __s.starts_with('-') {
                                    let __abs =
                                        U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                } else if let Ok(__v) = __s.parse::<i128>() {
                                    I256::try_from(__v).unwrap()
                                } else {
                                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                    I256::from_raw(__u)
                                }
                            })),
                        )?,
                    ))
                    .is_true()
                    {
                        return Err(abi::encode_custom_error(
                            "OwnableInvalidOwner",
                            &[cast::uint_to_address(
                                &(Value::int(256u16, {
                                    let __s: &str = "0";
                                    if __s.starts_with('-') {
                                        let __abs = U256::from_str_radix(&__s[1..], 10)
                                            .unwrap_or(U256::ZERO);
                                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                        I256::try_from(__v).unwrap()
                                    } else {
                                        let __u =
                                            U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                                        I256::from_raw(__u)
                                    }
                                })),
                            )?],
                        ));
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
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut oldOwner: Value = self.__Ownable__owner.clone();
            self.__Ownable__owner = newOwner.clone();
            {
                let __emit_arg_0 = oldOwner.clone();
                let __emit_arg_1 = newOwner.clone();
                self.emit_ownership_transferred_39942(ctx, &__emit_arg_0, &__emit_arg_1)?;
            }
        }
        Ok(())
    }
    pub fn _msg_sender_44295(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(ctx.msg_sender());
        }
        Ok(Value::Default)
    }
    pub fn _msg_data_44304(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(Value::Bytes(ctx.msg.data.clone()));
        }
        Ok(Value::Default)
    }
    pub fn _context_suffix_length_44312(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(Value::int(256u16, {
                let __s: &str = "0";
                if __s.starts_with('-') {
                    let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                    I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                } else if let Ok(__v) = __s.parse::<i128>() {
                    I256::try_from(__v).unwrap()
                } else {
                    let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                    I256::from_raw(__u)
                }
            }));
        }
        Ok(Value::Default)
    }
    pub fn __ReentrancyGuard__non_reentrant_before_view_44935(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if ({ self._reentrancy_guard_entered_44977(ctx)? }).is_true() {
                return Err(abi::encode_custom_error(
                    "ReentrancyGuardReentrantCall",
                    &[],
                ));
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
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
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
        }
        Ok(Value::Default)
    }
    pub fn _reentrancy_guard_storage_slot_44985(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(ReentrancyGuard::REENTRANCY_GUARD_STORAGE());
        }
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
    pub fn __get_vault(&self) -> Value {
        self.vault.clone()
    }
    pub fn __get_auction_tokens(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.auction_tokens.clone(), &__key0)
    }
    pub fn __get_locked_tokens(&self, __key0: Value, __key1: Value) -> Value {
        mapping::value_mapping_get(
            &mapping::value_mapping_get(&self.locked_tokens.clone(), &__key0),
            &__key1,
        )
    }
    pub fn __get_is_token_approved(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.is_token_approved.clone(), &__key0)
    }
    pub fn __get_auction_count(&self) -> Value {
        self.auction_count.clone()
    }
    pub fn __get_auctions(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.auctions.clone(), &__key0)
    }
    pub fn dispatch(&mut self, ctx: &mut ExecCtx, __calldata: &[u8]) -> EngineResult<Vec<u8>> {
        if __calldata.is_empty() {
            return Err(Revert::error("no receive or fallback"));
        }
        if __calldata.len() < 4 {
            return Err(Revert::error("calldata too short"));
        }
        let __selector = [__calldata[0], __calldata[1], __calldata[2], __calldata[3]];
        let __params = &__calldata[4..];
        match __selector {
            [221u8, 218u8, 253u8, 60u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::String,
                    abi::AbiType::String,
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                self.register_auction_token_50345(ctx, __p0, __p1, __p2)?;
                Ok(vec![])
            }
            [128u8, 178u8, 237u8, 216u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.approve_token_50374(ctx, __p0)?;
                Ok(vec![])
            }
            [87u8, 55u8, 97u8, 152u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.rescue_tokens_50419(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [35u8, 80u8, 176u8, 194u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.invest_in_strategy_50437(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [250u8, 33u8, 16u8, 64u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.divest_from_strategy_50455(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [151u8, 254u8, 185u8, 38u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.deposit_erc20_50520(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [161u8, 219u8, 151u8, 130u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.withdraw_erc20_50639(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [6u8, 253u8, 213u8, 49u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __p3 = __decoded[3usize].clone();
                let __p4 = __decoded[4usize].clone();
                let __p5 = __decoded[5usize].clone();
                let __result =
                    self.create_auction_50749(ctx, __p0, __p1, __p2, __p3, __p4, __p5)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [89u8, 134u8, 71u8, 248u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.bid_50961(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [46u8, 153u8, 54u8, 17u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.settle_auction_51099(ctx, __p0)?;
                Ok(vec![])
            }
            [88u8, 11u8, 242u8, 166u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __p3 = __decoded[3usize].clone();
                let __p4 = __decoded[4usize].clone();
                let __p5 = __decoded[5usize].clone();
                self.create_dutch_auction_51210(ctx, __p0, __p1, __p2, __p3, __p4, __p5)?;
                Ok(vec![])
            }
            [197u8, 93u8, 15u8, 86u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.get_current_price_51277(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [217u8, 106u8, 9u8, 74u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.buy_51383(ctx, __p0)?;
                Ok(vec![])
            }
            [221u8, 238u8, 132u8, 51u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.cancel_dutch_auction_51448(ctx, __p0)?;
                Ok(vec![])
            }
            [251u8, 250u8, 119u8, 207u8] => {
                let __result = self.__get_vault();
                Ok(abi::abi_encode_return(&__result))
            }
            [117u8, 56u8, 206u8, 232u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_auction_tokens(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [7u8, 116u8, 224u8, 3u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.__get_locked_tokens(__p0, __p1);
                Ok(abi::abi_encode_return(&__result))
            }
            [157u8, 147u8, 211u8, 82u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_is_token_approved(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [42u8, 215u8, 21u8, 115u8] => {
                let __result = self.__get_auction_count();
                Ok(abi::abi_encode_return(&__result))
            }
            [87u8, 26u8, 38u8, 160u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_auctions(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [141u8, 165u8, 203u8, 91u8] => {
                let __result = self.owner_39985(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [113u8, 80u8, 24u8, 166u8] => {
                self.renounce_ownership_40016(ctx)?;
                Ok(vec![])
            }
            [242u8, 253u8, 227u8, 139u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.transfer_ownership_40044(ctx, __p0)?;
                Ok(vec![])
            }
            _ => Err(Revert::error("unknown selector")),
        }
    }
}
impl calls::CallHandler for AuctionManager {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn handle_call(
        &mut self,
        ctx: &mut ExecCtx,
        kind: calls::CallKind,
        _value: U256,
        calldata: &[u8],
    ) -> EngineResult<calls::CallResult> {
        match self.dispatch(ctx, calldata) {
            Ok(return_data) => Ok(calls::CallResult {
                success: true,
                return_data,
            }),
            Err(e) => Err(e),
        }
    }
    fn clone_handler(&self) -> Option<Box<dyn calls::CallHandler>> {
        Some(Box::new(self.clone()))
    }
    fn serialize_storage(&self) -> Option<serde_json::Value> {
        serde_json::to_value(self).ok()
    }
    fn apply_storage_from(&mut self, storage: &serde_json::Value) -> bool {
        if let serde_json::Value::Object(source) = storage {
            if let Ok(serde_json::Value::Object(mut my_obj)) = serde_json::to_value(&*self) {
                for (k, v) in source {
                    if my_obj.contains_key(k) {
                        my_obj.insert(k.clone(), v.clone());
                    }
                }
                if let Ok(new_self) = serde_json::from_value(serde_json::Value::Object(my_obj)) {
                    *self = new_self;
                    return true;
                }
            }
        }
        false
    }
}
impl recon_transpile::dsl::Constructable for AuctionManager {
    fn construct(&mut self, ctx: &mut ExecCtx, args: Vec<Value>) -> EngineResult<()> {
        self.__constructor(ctx, args[0].clone())
    }
}
impl Default for AuctionManager {
    fn default() -> Self {
        Self::new()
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
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn approve_token(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "approveToken(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn rescue_tokens(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "rescueTokens(address,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn invest_in_strategy(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "investInStrategy(address,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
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
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn deposit_erc20(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "depositERC20(address,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn withdraw_erc20(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "withdrawERC20(address,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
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
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
            sol_sym_engine::value::IntoValue::into_value(p3),
            sol_sym_engine::value::IntoValue::into_value(p4),
            sol_sym_engine::value::IntoValue::into_value(p5),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn bid(&self, p0: U256, p1: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "bid(uint256,uint256)").args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn settle_auction(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "settleAuction(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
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
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
            sol_sym_engine::value::IntoValue::into_value(p3),
            sol_sym_engine::value::IntoValue::into_value(p4),
            sol_sym_engine::value::IntoValue::into_value(p5),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_current_price(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getCurrentPrice(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn buy(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "buy(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn cancel_dutch_auction(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "cancelDutchAuction(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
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
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn locked_tokens(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "lockedTokens(address,address)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn is_token_approved(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "isTokenApproved(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn auction_count(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "auctionCount()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn auctions(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<Auction::Returns> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "auctions(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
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
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
}
