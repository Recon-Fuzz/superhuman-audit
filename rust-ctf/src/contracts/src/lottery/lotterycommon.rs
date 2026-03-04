use crate :: * ; pub use crate :: contracts :: src :: lottery :: lotterystorage :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: erc721 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: access :: ownable :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: src :: interfaces :: ilotterycommon :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: ierc721 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: strings :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: extensions :: ierc721metadata :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: utils :: erc721utils :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: introspection :: erc165 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: draft_ierc6093 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: introspection :: ierc165 :: * ; use crate :: contracts :: src :: interfaces :: ilotterystorage :: * ;
pub mod Ticket {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("id".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("purchaseTime".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert(
            "expirationTime".to_string(),
            Value::uint(256u16, U256::ZERO),
        );
        map.insert("redeemed".to_string(), Value::Bool(false));
        map.insert("userRandom".to_string(), Value::String(String::new()));
        map.insert("commitment".to_string(), Value::fixed_bytes(32u8, &[]));
        map.insert("revealed".to_string(), Value::Bool(false));
        map.insert(
            "randomComponent".to_string(),
            Value::uint(256u16, U256::ZERO),
        );
        map.insert(
            "revealDeadline".to_string(),
            Value::uint(256u16, U256::ZERO),
        );
        Value::Struct(map)
    }
    pub fn new(
        id: impl IntoValue,
        purchase_time: impl IntoValue,
        expiration_time: impl IntoValue,
        redeemed: impl IntoValue,
        user_random: impl IntoValue,
        commitment: impl IntoValue,
        revealed: impl IntoValue,
        random_component: impl IntoValue,
        reveal_deadline: impl IntoValue,
    ) -> Value {
        let mut map = IndexMap::new();
        map.insert("id".to_string(), IntoValue::into_value(id));
        map.insert(
            "purchaseTime".to_string(),
            IntoValue::into_value(purchase_time),
        );
        map.insert(
            "expirationTime".to_string(),
            IntoValue::into_value(expiration_time),
        );
        map.insert("redeemed".to_string(), IntoValue::into_value(redeemed));
        map.insert("userRandom".to_string(), IntoValue::into_value(user_random));
        map.insert("commitment".to_string(), IntoValue::into_value(commitment));
        map.insert("revealed".to_string(), IntoValue::into_value(revealed));
        map.insert(
            "randomComponent".to_string(),
            IntoValue::into_value(random_component),
        );
        map.insert(
            "revealDeadline".to_string(),
            IntoValue::into_value(reveal_deadline),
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
                sol_sym_engine::abi::AbiType::Uint(256u16),
                sol_sym_engine::abi::AbiType::Uint(256u16),
                sol_sym_engine::abi::AbiType::Bool,
                sol_sym_engine::abi::AbiType::String,
                sol_sym_engine::abi::AbiType::FixedBytes(32u8),
                sol_sym_engine::abi::AbiType::Bool,
                sol_sym_engine::abi::AbiType::Uint(256u16),
                sol_sym_engine::abi::AbiType::Uint(256u16),
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("id".to_string(), values[0usize].clone());
            map.insert("purchaseTime".to_string(), values[1usize].clone());
            map.insert("expirationTime".to_string(), values[2usize].clone());
            map.insert("redeemed".to_string(), values[3usize].clone());
            map.insert("userRandom".to_string(), values[4usize].clone());
            map.insert("commitment".to_string(), values[5usize].clone());
            map.insert("revealed".to_string(), values[6usize].clone());
            map.insert("randomComponent".to_string(), values[7usize].clone());
            map.insert("revealDeadline".to_string(), values[8usize].clone());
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
        "id",
        "purchaseTime",
        "expirationTime",
        "redeemed",
        "userRandom",
        "commitment",
        "revealed",
        "randomComponent",
        "revealDeadline",
    ];
}
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct LotteryCommon {
    pub usdc: Value,
    pub ticket_price: Value,
    pub tickets: Value,
    pub next_ticket_id: Value,
    pub commitments: Value,
    pub next_commit_index: Value,
    pub liquidity: Value,
    pub pending_withdrawal_amount: Value,
    pub withdrawal_request_time: Value,
    pub withdrawal_requested: Value,
    pub solved_challenges: Value,
    pub __Ownable__owner: Value,
    pub __ERC721__name: Value,
    pub __ERC721__symbol: Value,
    pub __ERC721__owners: Value,
    pub __ERC721__balances: Value,
    pub __ERC721__token_approvals: Value,
    pub __ERC721__operator_approvals: Value,
}
impl LotteryCommon {
    pub fn new() -> Self {
        Self {
            usdc: Value::Default,
            ticket_price: Value::uint(256u16, U256::ZERO),
            tickets: mapping::value_mapping_default(),
            next_ticket_id: Value::uint(256u16, U256::ZERO),
            commitments: Value::Array(Vec::new()),
            next_commit_index: Value::uint(256u16, U256::ZERO),
            liquidity: Value::uint(256u16, U256::ZERO),
            pending_withdrawal_amount: Value::uint(256u16, U256::ZERO),
            withdrawal_request_time: Value::uint(256u16, U256::ZERO),
            withdrawal_requested: Value::Bool(false),
            solved_challenges: mapping::value_mapping_default(),
            __Ownable__owner: Value::Address(Address::ZERO),
            __ERC721__name: Value::String(String::new()),
            __ERC721__symbol: Value::String(String::new()),
            __ERC721__owners: mapping::value_mapping_default(),
            __ERC721__balances: mapping::value_mapping_default(),
            __ERC721__token_approvals: mapping::value_mapping_default(),
            __ERC721__operator_approvals: mapping::value_mapping_default(),
        }
    }
    pub fn MAX_RANDOM() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::uint(
                256u16,
                (Value::uint(
                    256u16,
                    U256::from_str_radix("250000", 10).unwrap_or(U256::ZERO),
                ))
                .to_u256()
                .wrapping_mul(
                    (Value::uint(
                        256u16,
                        (Value::uint(256u16, U256::from_str_radix("10", 10).unwrap_or(U256::ZERO)))
                            .to_u256()
                            .wrapping_pow(
                                (Value::uint(
                                    256u16,
                                    U256::from_str_radix("6", 10).unwrap_or(U256::ZERO),
                                ))
                                .to_u256(),
                            ),
                    ))
                    .to_u256(),
                ),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn MAX_SKILL() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::uint(
                256u16,
                (Value::uint(
                    256u16,
                    U256::from_str_radix("100000", 10).unwrap_or(U256::ZERO),
                ))
                .to_u256()
                .wrapping_mul(
                    (Value::uint(
                        256u16,
                        (Value::uint(256u16, U256::from_str_radix("10", 10).unwrap_or(U256::ZERO)))
                            .to_u256()
                            .wrapping_pow(
                                (Value::uint(
                                    256u16,
                                    U256::from_str_radix("6", 10).unwrap_or(U256::ZERO),
                                ))
                                .to_u256(),
                            ),
                    ))
                    .to_u256(),
                ),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn MAX_WINNING() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::uint(
                256u16,
                (LotteryStorage::MAX_RANDOM())
                    .to_u256()
                    .wrapping_add((LotteryStorage::MAX_SKILL()).to_u256()),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn REDEEM_DELAY() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::uint(
                256u16,
                U256::from_str_radix("86400", 10).unwrap_or(U256::ZERO),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut name_: Value,
        mut symbol_: Value,
        mut owner_: Value,
    ) -> EngineResult<()> {
        {
            let mut initialOwner = owner_.clone();
            {
                if (comparison::eq(
                    &initialOwner.clone(),
                    &cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?,
                ))
                .is_true()
                {
                    return Err(abi::encode_custom_error(
                        "OwnableInvalidOwner",
                        &[cast::uint_to_address(
                            &(Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            )),
                        )?],
                    ));
                }
                {
                    let __arg_0 = initialOwner.clone();
                    self._transfer_ownership_39959(ctx, __arg_0)?
                };
            }
        }
        {
            let mut name_ = name_.clone();
            let mut symbol_ = symbol_.clone();
            {
                self.__ERC721__name = name_.clone();
                self.__ERC721__symbol = symbol_.clone();
            }
        }
        {}
        Ok(())
    }
    pub fn get_base_prize_60782(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (Value::Bool(
                (Value::Bool(
                    !((mapping::value_mapping_get(&self.tickets, &ticketId.clone()))
                        .get_field("revealed"))
                    .is_true(),
                ))
                .is_true()
                    && (comparison::gt(
                        &ctx.block_timestamp(),
                        &(mapping::value_mapping_get(&self.tickets, &ticketId.clone()))
                            .get_field("revealDeadline"),
                        false,
                    ))
                    .is_true(),
            ))
            .is_true()
            {
                return Ok(LotteryStorage::MAX_RANDOM());
            }
            return Ok(
                (mapping::value_mapping_get(&self.tickets, &ticketId.clone()))
                    .get_field("randomComponent"),
            );
        }
    }
    pub fn _solve_mulmod_internal_60912(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
        mut N: Value,
        mut magic: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if !(comparison::eq(
                &{
                    let __arg_0 = ticketId.clone();
                    self.owner_of_42276(ctx, __arg_0)?
                },
                &ctx.msg_sender(),
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Not ticket owner".to_string()).to_string_val(),
                ));
            };
            if !(Value::Bool(
                !((mapping::value_mapping_get(&self.tickets, &ticketId.clone()))
                    .get_field("redeemed"))
                .is_true(),
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Ticket redeemed".to_string()).to_string_val(),
                ));
            };
            if !(comparison::lt(
                &ctx.block_timestamp(),
                &(mapping::value_mapping_get(&self.tickets, &ticketId.clone()))
                    .get_field("expirationTime"),
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Ticket expired".to_string()).to_string_val(),
                ));
            };
            if !(comparison::ge(
                &ctx.block_timestamp(),
                &{
                    let __l = (mapping::value_mapping_get(&self.tickets, &ticketId.clone()))
                        .get_field("purchaseTime");
                    let __r = LotteryStorage::REDEEM_DELAY();
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                },
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Redemption delay not met".to_string()).to_string_val(),
                ));
            };
            if !(Value::Bool(
                !(mapping::value_mapping_get(&self.solved_challenges.clone(), &magic.clone()))
                    .is_true(),
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Challenge already solved".to_string()).to_string_val(),
                ));
            };
            let mut basePrize: Value = {
                let __arg_0 = ticketId.clone();
                self.get_base_prize_60782(ctx, __arg_0)?
            };
            let mut skillBonus: Value = if (comparison::eq(
                &{
                    let __n = (N.clone()).to_u256();
                    if __n.is_zero() {
                        return Err(Revert::panic(0x12));
                    }
                    Value::uint(
                        256,
                        (x.clone()).to_u256().mul_mod((x.clone()).to_u256(), __n),
                    )
                },
                &magic.clone(),
            ))
            .is_true()
            {
                {
                    let __l = magic.clone();
                    let __r = {
                        let __l = Value::uint(
                            256u16,
                            U256::from_str_radix("10", 10).unwrap_or(U256::ZERO),
                        );
                        let __r = Value::uint(
                            256u16,
                            U256::from_str_radix("6", 10).unwrap_or(U256::ZERO),
                        );
                        arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                }
            } else {
                Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))
            };
            let mut prize: Value = {
                let __l = basePrize.clone();
                let __r = skillBonus.clone();
                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
            };
            if (comparison::gt(
                &skillBonus.clone(),
                &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                false,
            ))
            .is_true()
            {
                {
                    let __val = Value::Bool(true);
                    mapping::value_mapping_set(
                        &mut self.solved_challenges,
                        &magic.clone(),
                        __val.clone(),
                    );
                };
            }
            {
                let __val = Value::Bool(true);
                {
                    let mut __storage_val =
                        mapping::value_mapping_get(&self.tickets, &ticketId.clone());
                    __storage_val.set_field("redeemed", __val.clone());
                    mapping::value_mapping_set(&mut self.tickets, &ticketId.clone(), __storage_val);
                };
            };
            self.liquidity = {
                let __rhs = prize.clone();
                arithmetic::sub(ctx, &self.liquidity.clone(), &__rhs, 256u16, false)?
            };
            if !({
                let __target = (self.usdc.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("transfer(address,uint256)"),
                    &[ctx.msg_sender(), prize.clone()],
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
            })
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("USDC transfer failed".to_string()).to_string_val(),
                ));
            };
            {
                let __arg_0 = ticketId.clone();
                self._burn_42832(ctx, __arg_0)?
            };
        }
        Ok(())
    }
    pub fn __ILotteryCommon_get_base_prize_63439(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getBasePrize"
        )));
    }
    pub fn supports_interface_42235(
        &mut self,
        ctx: &mut ExecCtx,
        mut interfaceId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(Value::Bool(
                (Value::Bool(
                    (comparison::eq(&interfaceId.clone(), &{
                        let mut __val = [0u8; 32];
                        __val[0] = 128u8;
                        __val[1] = 172u8;
                        __val[2] = 88u8;
                        __val[3] = 205u8;
                        Value::FixedBytes {
                            size: 4,
                            val: __val,
                        }
                    }))
                    .is_true()
                        || (comparison::eq(&interfaceId.clone(), &{
                            let mut __val = [0u8; 32];
                            __val[0] = 91u8;
                            __val[1] = 94u8;
                            __val[2] = 19u8;
                            __val[3] = 159u8;
                            Value::FixedBytes {
                                size: 4,
                                val: __val,
                            }
                        }))
                        .is_true(),
                ))
                .is_true()
                    || (self.__ERC165_supports_interface_44907(ctx, interfaceId.clone())?)
                        .is_true(),
            ));
        }
    }
    pub fn balance_of_42263(&mut self, ctx: &mut ExecCtx, mut owner: Value) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &owner.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721InvalidOwner",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            return Ok(mapping::value_mapping_get(
                &self.__ERC721__balances.clone(),
                &owner.clone(),
            ));
        }
    }
    pub fn owner_of_42276(&mut self, ctx: &mut ExecCtx, mut tokenId: Value) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = tokenId.clone();
                self._require_owned_43090(ctx, __arg_0)?
            });
        }
    }
    pub fn name_42285(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.__ERC721__name.clone());
        }
    }
    pub fn symbol_42294(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.__ERC721__symbol.clone());
        }
    }
    pub fn token_uri_42330(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = tokenId.clone();
                self._require_owned_43090(ctx, __arg_0)?
            };
            let mut baseURI: Value = { self._base_uri_42339(ctx)? };
            return Ok(
                if (comparison::gt(
                    &match &baseURI.clone() {
                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                        _ => Value::uint(256, U256::ZERO),
                    },
                    &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    false,
                ))
                .is_true()
                {
                    {
                        let mut __result = Vec::new();
                        __result.extend_from_slice(&(baseURI.clone()).to_bytes());
                        __result.extend_from_slice(
                            &({
                                let __arg_0 = tokenId.clone();
                                Strings::to_string_43596(ctx, __arg_0)?
                            })
                            .to_bytes(),
                        );
                        Value::Bytes(__result)
                    }
                } else {
                    Value::String("".to_string())
                },
            );
        }
    }
    pub fn _base_uri_42339(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(Value::String("".to_string()));
        }
    }
    pub fn approve_42355(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = { self._msg_sender_43343(ctx)? };
                self._approve_42958(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn get_approved_42372(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = tokenId.clone();
                self._require_owned_43090(ctx, __arg_0)?
            };
            return Ok({
                let __arg_0 = tokenId.clone();
                self._get_approved_42525(ctx, __arg_0)?
            });
        }
    }
    pub fn set_approval_for_all_42388(
        &mut self,
        ctx: &mut ExecCtx,
        mut operator: Value,
        mut approved: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = { self._msg_sender_43343(ctx)? };
                let __arg_1 = operator.clone();
                let __arg_2 = approved.clone();
                self._set_approval_for_all_43061(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn is_approved_for_all_42405(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut operator: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(mapping::value_mapping_get(
                &mapping::value_mapping_get(
                    &self.__ERC721__operator_approvals.clone(),
                    &owner.clone(),
                ),
                &operator.clone(),
            ));
        }
    }
    pub fn transfer_from_42451(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &to.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721InvalidReceiver",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            let mut previousOwner: Value = {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = { self._msg_sender_43343(ctx)? };
                self._update_42704(ctx, __arg_0, __arg_1, __arg_2)?
            };
            if (comparison::ne(&previousOwner.clone(), &from.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC721IncorrectOwner",
                    &[from.clone(), tokenId.clone(), previousOwner.clone()],
                ));
            }
        }
        Ok(())
    }
    pub fn safe_transfer_from_42469(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = tokenId.clone();
                let __arg_3 = Value::String("".to_string());
                self.safe_transfer_from_42499(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn safe_transfer_from_42499(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = tokenId.clone();
                self.transfer_from_42451(ctx, __arg_0, __arg_1, __arg_2)?
            };
            {
                let __arg_0 = { self._msg_sender_43343(ctx)? };
                let __arg_1 = from.clone();
                let __arg_2 = to.clone();
                let __arg_3 = tokenId.clone();
                let __arg_4 = data.clone();
                ERC721Utils::check_on_erc721_received_43330(
                    ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4,
                )?
            };
        }
        Ok(())
    }
    pub fn _owner_of_42512(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(mapping::value_mapping_get(
                &self.__ERC721__owners.clone(),
                &tokenId.clone(),
            ));
        }
    }
    pub fn _get_approved_42525(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(mapping::value_mapping_get(
                &self.__ERC721__token_approvals.clone(),
                &tokenId.clone(),
            ));
        }
    }
    pub fn _is_authorized_42561(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(Value::Bool(
                (comparison::ne(
                    &spender.clone(),
                    &cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?,
                ))
                .is_true()
                    && (Value::Bool(
                        (Value::Bool(
                            (comparison::eq(&owner.clone(), &spender.clone())).is_true()
                                || ({
                                    let __arg_0 = owner.clone();
                                    let __arg_1 = spender.clone();
                                    self.is_approved_for_all_42405(ctx, __arg_0, __arg_1)?
                                })
                                .is_true(),
                        ))
                        .is_true()
                            || (comparison::eq(
                                &{
                                    let __arg_0 = tokenId.clone();
                                    self._get_approved_42525(ctx, __arg_0)?
                                },
                                &spender.clone(),
                            ))
                            .is_true(),
                    ))
                    .is_true(),
            ));
        }
    }
    pub fn _check_authorized_42598(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (Value::Bool(
                !({
                    let __arg_0 = owner.clone();
                    let __arg_1 = spender.clone();
                    let __arg_2 = tokenId.clone();
                    self._is_authorized_42561(ctx, __arg_0, __arg_1, __arg_2)?
                })
                .is_true(),
            ))
            .is_true()
            {
                if (comparison::eq(
                    &owner.clone(),
                    &cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?,
                ))
                .is_true()
                {
                    return Err(abi::encode_custom_error(
                        "ERC721NonexistentToken",
                        &[tokenId.clone()],
                    ));
                } else {
                    return Err(abi::encode_custom_error(
                        "ERC721InsufficientApproval",
                        &[spender.clone(), tokenId.clone()],
                    ));
                }
            }
        }
        Ok(())
    }
    pub fn _increase_balance_42614(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __saved_arith = ctx.arith_mode;
                ctx.arith_mode = ArithMode::Unchecked;
                {
                    let __val = {
                        let __rhs = value.clone();
                        arithmetic::add(
                            ctx,
                            &mapping::value_mapping_get(
                                &self.__ERC721__balances.clone(),
                                &account.clone(),
                            ),
                            &__rhs,
                            256u16,
                            false,
                        )?
                    };
                    mapping::value_mapping_set(
                        &mut self.__ERC721__balances,
                        &account.clone(),
                        __val.clone(),
                    );
                };
                ctx.arith_mode = __saved_arith;
            }
        }
        Ok(())
    }
    pub fn _update_42704(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
        mut auth: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut from: Value = {
                let __arg_0 = tokenId.clone();
                self._owner_of_42512(ctx, __arg_0)?
            };
            if (comparison::ne(
                &auth.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                {
                    let __arg_0 = from.clone();
                    let __arg_1 = auth.clone();
                    let __arg_2 = tokenId.clone();
                    self._check_authorized_42598(ctx, __arg_0, __arg_1, __arg_2)?
                };
            }
            if (comparison::ne(
                &from.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                {
                    let __arg_0 = cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?;
                    let __arg_1 = tokenId.clone();
                    let __arg_2 = cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?;
                    let __arg_3 = Value::Bool(false);
                    self._approve_43024(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                };
                {
                    let __saved_arith = ctx.arith_mode;
                    ctx.arith_mode = ArithMode::Unchecked;
                    {
                        let __val = {
                            let __rhs = Value::uint(
                                256u16,
                                U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                            );
                            arithmetic::sub(
                                ctx,
                                &mapping::value_mapping_get(
                                    &self.__ERC721__balances.clone(),
                                    &from.clone(),
                                ),
                                &__rhs,
                                256u16,
                                false,
                            )?
                        };
                        mapping::value_mapping_set(
                            &mut self.__ERC721__balances,
                            &from.clone(),
                            __val.clone(),
                        );
                    };
                    ctx.arith_mode = __saved_arith;
                }
            }
            if (comparison::ne(
                &to.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                {
                    let __saved_arith = ctx.arith_mode;
                    ctx.arith_mode = ArithMode::Unchecked;
                    {
                        let __val = {
                            let __rhs = Value::uint(
                                256u16,
                                U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                            );
                            arithmetic::add(
                                ctx,
                                &mapping::value_mapping_get(
                                    &self.__ERC721__balances.clone(),
                                    &to.clone(),
                                ),
                                &__rhs,
                                256u16,
                                false,
                            )?
                        };
                        mapping::value_mapping_set(
                            &mut self.__ERC721__balances,
                            &to.clone(),
                            __val.clone(),
                        );
                    };
                    ctx.arith_mode = __saved_arith;
                }
            }
            {
                let __val = to.clone();
                mapping::value_mapping_set(
                    &mut self.__ERC721__owners,
                    &tokenId.clone(),
                    __val.clone(),
                );
            };
            self.emit_transfer_43107(ctx, &from.clone(), &to.clone(), &tokenId.clone());
            return Ok(from.clone());
        }
    }
    pub fn _mint_42754(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &to.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721InvalidReceiver",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            let mut previousOwner: Value = {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?;
                self._update_42704(ctx, __arg_0, __arg_1, __arg_2)?
            };
            if (comparison::ne(
                &previousOwner.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721InvalidSender",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
        }
        Ok(())
    }
    pub fn _safe_mint_42769(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = Value::String("".to_string());
                self._safe_mint_42799(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _safe_mint_42799(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                self._mint_42754(ctx, __arg_0, __arg_1)?
            };
            {
                let __arg_0 = { self._msg_sender_43343(ctx)? };
                let __arg_1 = cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?;
                let __arg_2 = to.clone();
                let __arg_3 = tokenId.clone();
                let __arg_4 = data.clone();
                ERC721Utils::check_on_erc721_received_43330(
                    ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4,
                )?
            };
        }
        Ok(())
    }
    pub fn _burn_42832(&mut self, ctx: &mut ExecCtx, mut tokenId: Value) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut previousOwner: Value = {
                let __arg_0 = cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?;
                let __arg_1 = tokenId.clone();
                let __arg_2 = cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?;
                self._update_42704(ctx, __arg_0, __arg_1, __arg_2)?
            };
            if (comparison::eq(
                &previousOwner.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721NonexistentToken",
                    &[tokenId.clone()],
                ));
            }
        }
        Ok(())
    }
    pub fn _transfer_42892(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &to.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721InvalidReceiver",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            let mut previousOwner: Value = {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?;
                self._update_42704(ctx, __arg_0, __arg_1, __arg_2)?
            };
            if (comparison::eq(
                &previousOwner.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721NonexistentToken",
                    &[tokenId.clone()],
                ));
            } else {
                if (comparison::ne(&previousOwner.clone(), &from.clone())).is_true() {
                    return Err(abi::encode_custom_error(
                        "ERC721IncorrectOwner",
                        &[from.clone(), tokenId.clone(), previousOwner.clone()],
                    ));
                }
            }
        }
        Ok(())
    }
    pub fn _safe_transfer_42910(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = tokenId.clone();
                let __arg_3 = Value::String("".to_string());
                self._safe_transfer_42940(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn _safe_transfer_42940(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = tokenId.clone();
                self._transfer_42892(ctx, __arg_0, __arg_1, __arg_2)?
            };
            {
                let __arg_0 = { self._msg_sender_43343(ctx)? };
                let __arg_1 = from.clone();
                let __arg_2 = to.clone();
                let __arg_3 = tokenId.clone();
                let __arg_4 = data.clone();
                ERC721Utils::check_on_erc721_received_43330(
                    ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4,
                )?
            };
        }
        Ok(())
    }
    pub fn _approve_42958(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
        mut auth: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = auth.clone();
                let __arg_3 = Value::Bool(true);
                self._approve_43024(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn _approve_43024(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
        mut auth: Value,
        mut emitEvent: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (Value::Bool(
                (emitEvent.clone()).is_true()
                    || (comparison::ne(
                        &auth.clone(),
                        &cast::uint_to_address(
                            &(Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            )),
                        )?,
                    ))
                    .is_true(),
            ))
            .is_true()
            {
                let mut owner: Value = {
                    let __arg_0 = tokenId.clone();
                    self._require_owned_43090(ctx, __arg_0)?
                };
                if (Value::Bool(
                    (Value::Bool(
                        (comparison::ne(
                            &auth.clone(),
                            &cast::uint_to_address(
                                &(Value::uint(
                                    256u16,
                                    U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                )),
                            )?,
                        ))
                        .is_true()
                            && (comparison::ne(&owner.clone(), &auth.clone())).is_true(),
                    ))
                    .is_true()
                        && (Value::Bool(
                            !({
                                let __arg_0 = owner.clone();
                                let __arg_1 = auth.clone();
                                self.is_approved_for_all_42405(ctx, __arg_0, __arg_1)?
                            })
                            .is_true(),
                        ))
                        .is_true(),
                ))
                .is_true()
                {
                    return Err(abi::encode_custom_error(
                        "ERC721InvalidApprover",
                        &[auth.clone()],
                    ));
                }
                if (emitEvent.clone()).is_true() {
                    self.emit_approval_43116(ctx, &owner.clone(), &to.clone(), &tokenId.clone());
                }
            }
            {
                let __val = to.clone();
                mapping::value_mapping_set(
                    &mut self.__ERC721__token_approvals,
                    &tokenId.clone(),
                    __val.clone(),
                );
            };
        }
        Ok(())
    }
    pub fn _set_approval_for_all_43061(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut operator: Value,
        mut approved: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &operator.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721InvalidOperator",
                    &[operator.clone()],
                ));
            }
            {
                let __k0_28 = owner.clone();
                let __k1_29 = operator.clone();
                let mut __t0_30 = mapping::value_mapping_get(
                    &self.__ERC721__operator_approvals.clone(),
                    &__k0_28,
                );
                let __val = approved.clone();
                mapping::value_mapping_set(&mut __t0_30, &__k1_29, __val.clone());
                mapping::value_mapping_set(
                    &mut self.__ERC721__operator_approvals,
                    &__k0_28,
                    __t0_30,
                );
            };
            self.emit_approval_for_all_43125(
                ctx,
                &owner.clone(),
                &operator.clone(),
                &approved.clone(),
            );
        }
        Ok(())
    }
    pub fn _require_owned_43090(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut owner: Value = {
                let __arg_0 = tokenId.clone();
                self._owner_of_42512(ctx, __arg_0)?
            };
            if (comparison::eq(
                &owner.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721NonexistentToken",
                    &[tokenId.clone()],
                ));
            }
            return Ok(owner.clone());
        }
    }
    pub fn __IERC721Metadata_name_43239(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "name")));
    }
    pub fn __IERC721Metadata_symbol_43245(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "symbol")));
    }
    pub fn __IERC721Metadata_token_uri_43253(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "tokenURI")));
    }
    pub fn __IERC721_balance_of_43133(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let mut balance = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "balanceOf")));
        Ok(balance)
    }
    pub fn __IERC721_owner_of_43141(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        let mut owner = Value::Address(Address::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "ownerOf")));
        Ok(owner)
    }
    pub fn __IERC721_safe_transfer_from_43153(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "safeTransferFrom"
        )));
        Ok(())
    }
    pub fn __IERC721_safe_transfer_from_43163(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "safeTransferFrom"
        )));
        Ok(())
    }
    pub fn __IERC721_transfer_from_43173(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFrom"
        )));
        Ok(())
    }
    pub fn __IERC721_approve_43181(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "approve")));
        Ok(())
    }
    pub fn __IERC721_set_approval_for_all_43189(
        &mut self,
        ctx: &mut ExecCtx,
        mut operator: Value,
        mut approved: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setApprovalForAll"
        )));
        Ok(())
    }
    pub fn __IERC721_get_approved_43197(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        let mut operator = Value::Address(Address::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "getApproved")));
        Ok(operator)
    }
    pub fn __IERC721_is_approved_for_all_43207(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut operator: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "isApprovedForAll"
        )));
    }
    pub fn __ERC165_supports_interface_44907(
        &mut self,
        ctx: &mut ExecCtx,
        mut interfaceId: Value,
    ) -> EngineResult<Value> {
        {
            return Ok(comparison::eq(&interfaceId.clone(), &{
                let mut __val = [0u8; 32];
                __val[0] = 1u8;
                __val[1] = 255u8;
                __val[2] = 201u8;
                __val[3] = 167u8;
                Value::FixedBytes {
                    size: 4,
                    val: __val,
                }
            }));
        }
    }
    pub fn __IERC165_supports_interface_44919(
        &mut self,
        ctx: &mut ExecCtx,
        mut interfaceId: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "supportsInterface"
        )));
    }
    pub fn owner_39880(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.__Ownable__owner.clone());
        }
    }
    pub fn _check_owner_39897(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::ne(&{ self.owner_39880(ctx)? }, &{
                self._msg_sender_43343(ctx)?
            }))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "OwnableUnauthorizedAccount",
                    &[{ self._msg_sender_43343(ctx)? }],
                ));
            }
        }
        Ok(())
    }
    pub fn renounce_ownership_39911(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                {
                    self._check_owner_39897(ctx)?
                };
                {
                    {
                        let __arg_0 = cast::uint_to_address(
                            &(Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            )),
                        )?;
                        self._transfer_ownership_39959(ctx, __arg_0)?
                    };
                }
            }
        }
        Ok(())
    }
    pub fn transfer_ownership_39939(
        &mut self,
        ctx: &mut ExecCtx,
        mut newOwner: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                {
                    self._check_owner_39897(ctx)?
                };
                {
                    if (comparison::eq(
                        &newOwner.clone(),
                        &cast::uint_to_address(
                            &(Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            )),
                        )?,
                    ))
                    .is_true()
                    {
                        return Err(abi::encode_custom_error(
                            "OwnableInvalidOwner",
                            &[cast::uint_to_address(
                                &(Value::uint(
                                    256u16,
                                    U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                )),
                            )?],
                        ));
                    }
                    {
                        let __arg_0 = newOwner.clone();
                        self._transfer_ownership_39959(ctx, __arg_0)?
                    };
                }
            }
        }
        Ok(())
    }
    pub fn _transfer_ownership_39959(
        &mut self,
        ctx: &mut ExecCtx,
        mut newOwner: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut oldOwner: Value = self.__Ownable__owner.clone();
            self.__Ownable__owner = newOwner.clone();
            self.emit_ownership_transferred_39837(ctx, &oldOwner.clone(), &newOwner.clone());
        }
        Ok(())
    }
    pub fn _msg_sender_43343(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(ctx.msg_sender());
        }
    }
    pub fn _msg_data_43352(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(Value::Bytes(ctx.msg.data.clone()));
        }
    }
    pub fn _context_suffix_length_43360(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(Value::uint(
                256u16,
                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
            ));
        }
    }
    pub fn usdc_63508(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_usdc());
    }
    pub fn ticket_price_63513(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_ticket_price());
    }
    pub fn max_random_63518(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_max_random());
    }
    pub fn max_skill_63523(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_max_skill());
    }
    pub fn max_winning_63528(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_max_winning());
    }
    pub fn redeem_delay_63533(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_redeem_delay());
    }
    pub fn tickets_63556(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        let mut id = Value::uint(256u16, U256::ZERO);
        let mut purchaseTime = Value::uint(256u16, U256::ZERO);
        let mut expirationTime = Value::uint(256u16, U256::ZERO);
        let mut redeemed = Value::Bool(false);
        let mut userRandom = Value::String(String::new());
        let mut commitment = Value::fixed_bytes(32u8, &[]);
        let mut revealed = Value::Bool(false);
        let mut randomComponent = Value::uint(256u16, U256::ZERO);
        let mut revealDeadline = Value::uint(256u16, U256::ZERO);
        return Ok(self.__get_tickets(index));
        Ok(Value::Tuple(vec![
            id,
            purchaseTime,
            expirationTime,
            redeemed,
            userRandom,
            commitment,
            revealed,
            randomComponent,
            revealDeadline,
        ]))
    }
    pub fn next_ticket_id_63561(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_next_ticket_id());
    }
    pub fn commitments_63568(
        &mut self,
        ctx: &mut ExecCtx,
        mut index: Value,
    ) -> EngineResult<Value> {
        return Ok(self.__get_commitments(index));
    }
    pub fn next_commit_index_63573(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_next_commit_index());
    }
    pub fn liquidity_63578(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_liquidity());
    }
    pub fn pending_withdrawal_amount_63583(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_pending_withdrawal_amount());
    }
    pub fn withdrawal_request_time_63588(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_withdrawal_request_time());
    }
    pub fn withdrawal_requested_63593(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_withdrawal_requested());
    }
    pub fn ERROR_ERC721INVALIDOWNER() -> [u8; 4] {
        abi::function_selector("ERC721InvalidOwner(address)")
    }
    pub fn ERROR_ERC721NONEXISTENTTOKEN() -> [u8; 4] {
        abi::function_selector("ERC721NonexistentToken(uint256)")
    }
    pub fn ERROR_ERC721INCORRECTOWNER() -> [u8; 4] {
        abi::function_selector("ERC721IncorrectOwner(address,uint256,address)")
    }
    pub fn ERROR_ERC721INVALIDSENDER() -> [u8; 4] {
        abi::function_selector("ERC721InvalidSender(address)")
    }
    pub fn ERROR_ERC721INVALIDRECEIVER() -> [u8; 4] {
        abi::function_selector("ERC721InvalidReceiver(address)")
    }
    pub fn ERROR_ERC721INSUFFICIENTAPPROVAL() -> [u8; 4] {
        abi::function_selector("ERC721InsufficientApproval(address,uint256)")
    }
    pub fn ERROR_ERC721INVALIDAPPROVER() -> [u8; 4] {
        abi::function_selector("ERC721InvalidApprover(address)")
    }
    pub fn ERROR_ERC721INVALIDOPERATOR() -> [u8; 4] {
        abi::function_selector("ERC721InvalidOperator(address)")
    }
    pub fn emit_transfer_43107(
        &self,
        ctx: &mut ExecCtx,
        from: &Value,
        to: &Value,
        tokenId: &Value,
    ) {
        events::emit_event(
            ctx,
            "Transfer",
            "",
            &[
                ("from", from.clone()),
                ("to", to.clone()),
                ("tokenId", tokenId.clone()),
            ],
            &[],
        );
    }
    pub fn emit_approval_43116(
        &self,
        ctx: &mut ExecCtx,
        owner: &Value,
        approved: &Value,
        tokenId: &Value,
    ) {
        events::emit_event(
            ctx,
            "Approval",
            "",
            &[
                ("owner", owner.clone()),
                ("approved", approved.clone()),
                ("tokenId", tokenId.clone()),
            ],
            &[],
        );
    }
    pub fn emit_approval_for_all_43125(
        &self,
        ctx: &mut ExecCtx,
        owner: &Value,
        operator: &Value,
        approved: &Value,
    ) {
        events::emit_event(
            ctx,
            "ApprovalForAll",
            "",
            &[("owner", owner.clone()), ("operator", operator.clone())],
            &[("approved", approved.clone())],
        );
    }
    pub fn ERROR_OWNABLEUNAUTHORIZEDACCOUNT() -> [u8; 4] {
        abi::function_selector("OwnableUnauthorizedAccount(address)")
    }
    pub fn ERROR_OWNABLEINVALIDOWNER() -> [u8; 4] {
        abi::function_selector("OwnableInvalidOwner(address)")
    }
    pub fn emit_ownership_transferred_39837(
        &self,
        ctx: &mut ExecCtx,
        previousOwner: &Value,
        newOwner: &Value,
    ) {
        events::emit_event(
            ctx,
            "OwnershipTransferred",
            "",
            &[
                ("previousOwner", previousOwner.clone()),
                ("newOwner", newOwner.clone()),
            ],
            &[],
        );
    }
    pub fn __get_usdc(&self) -> Value {
        self.usdc.clone()
    }
    pub fn __get_ticket_price(&self) -> Value {
        self.ticket_price.clone()
    }
    pub fn __get_max_random(&self) -> Value {
        Self::MAX_RANDOM()
    }
    pub fn __get_max_skill(&self) -> Value {
        Self::MAX_SKILL()
    }
    pub fn __get_max_winning(&self) -> Value {
        Self::MAX_WINNING()
    }
    pub fn __get_redeem_delay(&self) -> Value {
        Self::REDEEM_DELAY()
    }
    pub fn __get_tickets(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.tickets.clone(), &__key0)
    }
    pub fn __get_next_ticket_id(&self) -> Value {
        self.next_ticket_id.clone()
    }
    pub fn __get_commitments(&self, __key0: Value) -> Value {
        array::value_array_get(&self.commitments.clone(), &__key0).unwrap_or(Value::Default)
    }
    pub fn __get_next_commit_index(&self) -> Value {
        self.next_commit_index.clone()
    }
    pub fn __get_liquidity(&self) -> Value {
        self.liquidity.clone()
    }
    pub fn __get_pending_withdrawal_amount(&self) -> Value {
        self.pending_withdrawal_amount.clone()
    }
    pub fn __get_withdrawal_request_time(&self) -> Value {
        self.withdrawal_request_time.clone()
    }
    pub fn __get_withdrawal_requested(&self) -> Value {
        self.withdrawal_requested.clone()
    }
    pub fn __get_solved_challenges(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.solved_challenges.clone(), &__key0)
    }
}
