use crate :: * ; pub use crate :: contracts :: src :: lottery :: lotterycommon :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: src :: interfaces :: ilotteryextension :: * ; use crate :: contracts :: src :: lottery :: lotterystorage :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: erc721 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: access :: ownable :: * ; use crate :: contracts :: src :: interfaces :: ilotterycommon :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: ierc721 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: strings :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: extensions :: ierc721metadata :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: utils :: erc721utils :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: introspection :: erc165 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: draft_ierc6093 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: introspection :: ierc165 :: * ; use crate :: contracts :: src :: interfaces :: ilotterystorage :: * ;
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
pub struct LotteryExtension {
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
impl LotteryExtension {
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
    pub fn __constructor(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        {
            let mut initialOwner = ctx.msg_sender();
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
            let mut name_ = Value::String("Lottery Ticket Extension".to_string());
            let mut symbol_ = Value::String("LOTEXT".to_string());
            {
                self.__ERC721__name = name_.clone();
                self.__ERC721__symbol = symbol_.clone();
            }
        }
        {
            let mut name_ = Value::String("Lottery Ticket Extension".to_string());
            let mut symbol_ = Value::String("LOTEXT".to_string());
            let mut owner_ = ctx.msg_sender();
            {}
        }
        {}
        Ok(())
    }
    pub fn solve_mulmod89443_60948(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value :: uint (256u16 , U256 :: from_str_radix ("89443337707730844253576441000475164919921185353862690141222702605619118945519" , 10) . unwrap_or (U256 :: ZERO)) ;
                let __arg_3 = Value::uint(
                    256u16,
                    U256::from_str_radix("89443", 10).unwrap_or(U256::ZERO),
                );
                self._solve_mulmod_internal_60912(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod90174_60963(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value :: uint (256u16 , U256 :: from_str_radix ("90174280092026033387014114657910345862762171969973492884264940100258954766659" , 10) . unwrap_or (U256 :: ZERO)) ;
                let __arg_3 = Value::uint(
                    256u16,
                    U256::from_str_radix("90174", 10).unwrap_or(U256::ZERO),
                );
                self._solve_mulmod_internal_60912(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod93740_60978(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value :: uint (256u16 , U256 :: from_str_radix ("93740274355322442630965224138666896865311990162144383591052371250387666421963" , 10) . unwrap_or (U256 :: ZERO)) ;
                let __arg_3 = Value::uint(
                    256u16,
                    U256::from_str_radix("93740", 10).unwrap_or(U256::ZERO),
                );
                self._solve_mulmod_internal_60912(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod98186_60993(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value :: uint (256u16 , U256 :: from_str_radix ("98186150493531521540579305382049409986660883306227669446810681958127215955151" , 10) . unwrap_or (U256 :: ZERO)) ;
                let __arg_3 = Value::uint(
                    256u16,
                    U256::from_str_radix("98186", 10).unwrap_or(U256::ZERO),
                );
                self._solve_mulmod_internal_60912(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod98752_61008(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value :: uint (256u16 , U256 :: from_str_radix ("98752915865316918527814397151901841675549700474424940934654604838427441915167" , 10) . unwrap_or (U256 :: ZERO)) ;
                let __arg_3 = Value::uint(
                    256u16,
                    U256::from_str_radix("98752", 10).unwrap_or(U256::ZERO),
                );
                self._solve_mulmod_internal_60912(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod99437_61023(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value :: uint (256u16 , U256 :: from_str_radix ("99437592071735429176809880613391421477570142118485856504927043306116023007259" , 10) . unwrap_or (U256 :: ZERO)) ;
                let __arg_3 = Value::uint(
                    256u16,
                    U256::from_str_radix("99437", 10).unwrap_or(U256::ZERO),
                );
                self._solve_mulmod_internal_60912(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod99715_61038(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value :: uint (256u16 , U256 :: from_str_radix ("99715583726313326515653467218519882146470580259304588435457398062203043154567" , 10) . unwrap_or (U256 :: ZERO)) ;
                let __arg_3 = Value::uint(
                    256u16,
                    U256::from_str_radix("99715", 10).unwrap_or(U256::ZERO),
                );
                self._solve_mulmod_internal_60912(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod99781_61053(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value :: uint (256u16 , U256 :: from_str_radix ("99781487488611636961690995386748554600049565339643655133350734924179101988601" , 10) . unwrap_or (U256 :: ZERO)) ;
                let __arg_3 = Value::uint(
                    256u16,
                    U256::from_str_radix("99781", 10).unwrap_or(U256::ZERO),
                );
                self._solve_mulmod_internal_60912(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn __ILotteryExtension_solve_mulmod89443_63449(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod89443"
        )));
        Ok(())
    }
    pub fn __ILotteryExtension_solve_mulmod90174_63456(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod90174"
        )));
        Ok(())
    }
    pub fn __ILotteryExtension_solve_mulmod93740_63463(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod93740"
        )));
        Ok(())
    }
    pub fn __ILotteryExtension_solve_mulmod98186_63470(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod98186"
        )));
        Ok(())
    }
    pub fn __ILotteryExtension_solve_mulmod98752_63477(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod98752"
        )));
        Ok(())
    }
    pub fn __ILotteryExtension_solve_mulmod99437_63484(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod99437"
        )));
        Ok(())
    }
    pub fn __ILotteryExtension_solve_mulmod99715_63491(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod99715"
        )));
        Ok(())
    }
    pub fn __ILotteryExtension_solve_mulmod99781_63498(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod99781"
        )));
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
                let __k0_118 = owner.clone();
                let __k1_119 = operator.clone();
                let mut __t0_120 = mapping::value_mapping_get(
                    &self.__ERC721__operator_approvals.clone(),
                    &__k0_118,
                );
                let __val = approved.clone();
                mapping::value_mapping_set(&mut __t0_120, &__k1_119, __val.clone());
                mapping::value_mapping_set(
                    &mut self.__ERC721__operator_approvals,
                    &__k0_118,
                    __t0_120,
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
    pub fn dispatch(&mut self, ctx: &mut ExecCtx, __calldata: &[u8]) -> EngineResult<Vec<u8>> {
        if __calldata.is_empty() {
            return Ok(vec![]);
        }
        if __calldata.len() < 4 {
            return Err(Revert::error("calldata too short"));
        }
        let __selector = [__calldata[0], __calldata[1], __calldata[2], __calldata[3]];
        let __params = &__calldata[4..];
        match __selector {
            [243u8, 2u8, 251u8, 199u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod89443_60948(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [235u8, 135u8, 169u8, 185u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod90174_60963(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [110u8, 81u8, 197u8, 89u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod93740_60978(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [115u8, 181u8, 249u8, 114u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod98186_60993(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [8u8, 150u8, 5u8, 72u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod98752_61008(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [158u8, 70u8, 101u8, 55u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod99437_61023(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [86u8, 225u8, 37u8, 12u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod99715_61038(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [125u8, 66u8, 51u8, 71u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod99781_61053(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [103u8, 199u8, 226u8, 37u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.get_base_prize_60782(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [1u8, 255u8, 201u8, 167u8] => {
                let __types = vec![abi::AbiType::FixedBytes(4u8)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.supports_interface_42235(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [112u8, 160u8, 130u8, 49u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.balance_of_42263(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [99u8, 82u8, 33u8, 30u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.owner_of_42276(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [6u8, 253u8, 222u8, 3u8] => {
                let __result = self.name_42285(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [149u8, 216u8, 155u8, 65u8] => {
                let __result = self.symbol_42294(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [200u8, 123u8, 86u8, 221u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.token_uri_42330(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [9u8, 94u8, 167u8, 179u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.approve_42355(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [8u8, 24u8, 18u8, 252u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.get_approved_42372(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [162u8, 44u8, 180u8, 101u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Bool];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.set_approval_for_all_42388(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [233u8, 133u8, 233u8, 197u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.is_approved_for_all_42405(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [35u8, 184u8, 114u8, 221u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                self.transfer_from_42451(ctx, __p0, __p1, __p2)?;
                Ok(vec![])
            }
            [66u8, 132u8, 46u8, 14u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                self.safe_transfer_from_42469(ctx, __p0, __p1, __p2)?;
                Ok(vec![])
            }
            [184u8, 141u8, 79u8, 222u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Bytes,
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __p3 = __decoded[3usize].clone();
                self.safe_transfer_from_42499(ctx, __p0, __p1, __p2, __p3)?;
                Ok(vec![])
            }
            [141u8, 165u8, 203u8, 91u8] => {
                let __result = self.owner_39880(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [113u8, 80u8, 24u8, 166u8] => {
                self.renounce_ownership_39911(ctx)?;
                Ok(vec![])
            }
            [242u8, 253u8, 227u8, 139u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.transfer_ownership_39939(ctx, __p0)?;
                Ok(vec![])
            }
            [62u8, 65u8, 59u8, 238u8] => {
                let __result = self.__get_usdc();
                Ok(abi::abi_encode_return(&__result))
            }
            [18u8, 9u8, 177u8, 246u8] => {
                let __result = self.__get_ticket_price();
                Ok(abi::abi_encode_return(&__result))
            }
            [10u8, 159u8, 165u8, 199u8] => {
                let __result = self.__get_max_random();
                Ok(abi::abi_encode_return(&__result))
            }
            [158u8, 107u8, 44u8, 158u8] => {
                let __result = self.__get_max_skill();
                Ok(abi::abi_encode_return(&__result))
            }
            [107u8, 53u8, 202u8, 59u8] => {
                let __result = self.__get_max_winning();
                Ok(abi::abi_encode_return(&__result))
            }
            [33u8, 162u8, 199u8, 235u8] => {
                let __result = self.__get_redeem_delay();
                Ok(abi::abi_encode_return(&__result))
            }
            [80u8, 180u8, 71u8, 18u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_tickets(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [96u8, 49u8, 165u8, 47u8] => {
                let __result = self.__get_next_ticket_id();
                Ok(abi::abi_encode_return(&__result))
            }
            [73u8, 206u8, 137u8, 151u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_commitments(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [210u8, 133u8, 116u8, 21u8] => {
                let __result = self.__get_next_commit_index();
                Ok(abi::abi_encode_return(&__result))
            }
            [26u8, 104u8, 101u8, 2u8] => {
                let __result = self.__get_liquidity();
                Ok(abi::abi_encode_return(&__result))
            }
            [44u8, 91u8, 16u8, 102u8] => {
                let __result = self.__get_pending_withdrawal_amount();
                Ok(abi::abi_encode_return(&__result))
            }
            [245u8, 155u8, 223u8, 133u8] => {
                let __result = self.__get_withdrawal_request_time();
                Ok(abi::abi_encode_return(&__result))
            }
            [42u8, 133u8, 54u8, 100u8] => {
                let __result = self.__get_withdrawal_requested();
                Ok(abi::abi_encode_return(&__result))
            }
            [230u8, 221u8, 139u8, 230u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_solved_challenges(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            _ => Err(Revert::error("unknown selector")),
        }
    }
}
impl calls::CallHandler for LotteryExtension {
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
impl recon_transpile::dsl::Constructable for LotteryExtension {
    fn construct(&mut self, ctx: &mut ExecCtx, _args: Vec<Value>) -> EngineResult<()> {
        self.__constructor(ctx)
    }
}
impl Default for LotteryExtension {
    fn default() -> Self {
        Self::new()
    }
}
pub struct LotteryExtensionApi {
    pub addr: Address,
}
impl recon_transpile::dsl::ContractApi for LotteryExtensionApi {
    type Handler = LotteryExtension;
    fn at(addr: Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> Address {
        self.addr
    }
}
impl LotteryExtensionApi {
    pub fn solve_mulmod89443(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod89443(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod90174(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod90174(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod93740(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod93740(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod98186(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod98186(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod98752(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod98752(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod99437(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod99437(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod99715(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod99715(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod99781(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod99781(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_base_prize(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getBasePrize(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn supports_interface(
        &self,
        p0: [u8; 4usize],
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "supportsInterface(bytes4)")
            .args(vec![sol_sym_engine::value::Value::fixed_bytes(4u8, &p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn balance_of(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "balanceOf(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn owner_of(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "ownerOf(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn name(&self) -> recon_transpile::dsl::TypedCallBuilder<String> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "name()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn symbol(&self) -> recon_transpile::dsl::TypedCallBuilder<String> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "symbol()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn token_uri(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<String> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "tokenURI(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn approve(&self, p0: Address, p1: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "approve(address,uint256)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_approved(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getApproved(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn set_approval_for_all(
        &self,
        p0: Address,
        p1: bool,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "setApprovalForAll(address,bool)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn is_approved_for_all(
        &self,
        p0: Address,
        p1: Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "isApprovedForAll(address,address)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer_from(
        &self,
        p0: Address,
        p1: Address,
        p2: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "transferFrom(address,address,uint256)",
        )
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn safe_transfer_from(
        &self,
        p0: Address,
        p1: Address,
        p2: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "safeTransferFrom(address,address,uint256)",
        )
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn safe_transfer_from_4(
        &self,
        p0: Address,
        p1: Address,
        p2: U256,
        p3: Vec<u8>,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "safeTransferFrom(address,address,uint256,bytes)",
        )
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
            sol_sym_engine::value::IntoValue::into_value(p3),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn owner(&self) -> recon_transpile::dsl::TypedCallBuilder<Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "owner()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn renounce_ownership(&self) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "renounceOwnership()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer_ownership(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "transferOwnership(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn usdc(&self) -> recon_transpile::dsl::TypedCallBuilder<Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "usdc()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn ticket_price(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "ticketPrice()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_random(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "MAX_RANDOM()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_skill(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "MAX_SKILL()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_winning(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "MAX_WINNING()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn redeem_delay(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "REDEEM_DELAY()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn tickets(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<Ticket::Returns> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "tickets(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn next_ticket_id(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "nextTicketId()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn commitments(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "commitments(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn next_commit_index(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "nextCommitIndex()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn liquidity(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "liquidity()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn pending_withdrawal_amount(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "pendingWithdrawalAmount()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn withdrawal_request_time(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "withdrawalRequestTime()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn withdrawal_requested(&self) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "withdrawalRequested()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solved_challenges(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "solvedChallenges(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
}
