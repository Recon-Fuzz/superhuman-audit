use crate :: * ; pub use crate :: contracts :: src :: lottery :: lotterycommon :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: src :: interfaces :: ilottery :: * ; use crate :: contracts :: src :: interfaces :: ilotteryextension :: * ; use crate :: contracts :: src :: interfaces :: ilotterystorage :: * ; use crate :: contracts :: src :: interfaces :: ilotterycommon :: * ; use crate :: contracts :: src :: lottery :: lotterystorage :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: erc721 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: access :: ownable :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: ierc721 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: strings :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: extensions :: ierc721metadata :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: utils :: erc721utils :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: introspection :: erc165 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: draft_ierc6093 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: introspection :: ierc165 :: * ;
sol_struct ! (Ticket { "id" : id => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "purchaseTime" : purchase_time => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "expirationTime" : expiration_time => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "redeemed" : redeemed => Value :: Bool (false) => sol_sym_engine :: abi :: AbiType :: Bool ; "userRandom" : user_random => Value :: String (String :: new ()) => sol_sym_engine :: abi :: AbiType :: String ; "commitment" : commitment => Value :: fixed_bytes (32u8 , & []) => sol_sym_engine :: abi :: AbiType :: FixedBytes (32u8) ; "revealed" : revealed => Value :: Bool (false) => sol_sym_engine :: abi :: AbiType :: Bool ; "randomComponent" : random_component => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "revealDeadline" : reveal_deadline => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) });
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct Lottery {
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
    pub extension: Value,
}
#[rt_contract(skip_api)]
impl Lottery {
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
            __Ownable__owner: Value::Address(alloy_primitives::Address::ZERO),
            __ERC721__name: Value::String(String::new()),
            __ERC721__symbol: Value::String(String::new()),
            __ERC721__owners: mapping::value_mapping_default(),
            __ERC721__balances: mapping::value_mapping_default(),
            __ERC721__token_approvals: mapping::value_mapping_default(),
            __ERC721__operator_approvals: mapping::value_mapping_default(),
            extension: Value::Default,
        }
    }
    pub fn MAX_RANDOM() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(
                256u16,
                I256::from_raw(
                    (Value::parse_int(256u16, "250000")).to_u256().wrapping_mul(
                        (Value::int(
                            256u16,
                            I256::from_raw(
                                (Value::parse_int(256u16, "10"))
                                    .to_u256()
                                    .wrapping_pow((Value::parse_int(256u16, "6")).to_u256()),
                            ),
                        ))
                        .to_u256(),
                    ),
                ),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn MAX_SKILL() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(
                256u16,
                I256::from_raw(
                    (Value::parse_int(256u16, "100000")).to_u256().wrapping_mul(
                        (Value::int(
                            256u16,
                            I256::from_raw(
                                (Value::parse_int(256u16, "10"))
                                    .to_u256()
                                    .wrapping_pow((Value::parse_int(256u16, "6")).to_u256()),
                            ),
                        ))
                        .to_u256(),
                    ),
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
        (|| -> EngineResult<Value> { Ok(Value::parse_int(256u16, "86400")) })()
            .expect("constant evaluation failed")
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut _usdc: Value,
        mut _extension: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        let mut name_ = Value::String("Lottery Ticket".to_string());
        let mut symbol_ = Value::String("LOTTERY".to_string());
        let mut owner_ = ctx.msg_sender();
        let mut initialOwner = ctx.msg_sender();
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
        {
            let mut name_ = Value::String("Lottery Ticket".to_string());
            let mut symbol_ = Value::String("LOTTERY".to_string());
            {
                self.__ERC721__name = name_.clone();
                self.__ERC721__symbol = symbol_.clone();
            }
        }
        {
            let mut name_ = Value::String("Lottery Ticket".to_string());
            let mut symbol_ = Value::String("LOTTERY".to_string());
            let mut owner_ = ctx.msg_sender();
            {}
        }
        self.usdc = _usdc.clone();
        self.extension = _extension.clone();
        self.ticket_price = {
            let __l = Value::parse_int(256u16, "200000");
            let __r = {
                let __l = Value::parse_int(256u16, "10");
                let __r = Value::parse_int(256u16, "6");
                arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
            };
            arithmetic::mul(ctx, &__l, &__r, 256u16, true)?
        };
        Ok(())
    }
    #[sig("depositLiquidity(uint256)")]
    pub fn deposit_liquidity_61793(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if !({
                        let __target = (self.usdc.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("transferFrom(address,address,uint256)"),
                            &[
                                ctx.msg_sender(),
                                cast::uint_to_address(&(Value::Address(ctx.this)))?,
                                amount.clone(),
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
                            let __types = vec![
                                abi::parse_abi_type("bool").unwrap_or(abi::AbiType::Uint(256))
                            ];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    })
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Transfer failed".to_string()).to_string_val(),
                        ));
                    };
                    self.liquidity = {
                        let __lhs = self.liquidity.clone();
                        let __rhs = amount.clone();
                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                }
            }
        }
        Ok(())
    }
    #[sig("requestWithdrawal(uint256)")]
    pub fn request_withdrawal_61814(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    self.pending_withdrawal_amount = amount.clone();
                    self.withdrawal_request_time = ctx.block_timestamp();
                    self.withdrawal_requested = Value::Bool(true);
                }
            }
        }
        Ok(())
    }
    #[sig("executeWithdrawal()")]
    pub fn execute_withdrawal_61861(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if !(self.withdrawal_requested.clone()).is_true() {
                        return Err(Revert::error(
                            Value::String("No pending withdrawal".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::ge(
                        &ctx.block_timestamp(),
                        &{
                            let __l = self.withdrawal_request_time.clone();
                            let __r = Value::parse_int(256u16, "172800");
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        },
                        false,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Withdrawal delay not passed".to_string())
                                .to_string_val(),
                        ));
                    };
                    let mut amount: Value = self.pending_withdrawal_amount.clone();
                    self.pending_withdrawal_amount = Value::parse_int(256u16, "0");
                    self.withdrawal_requested = Value::Bool(false);
                    self.liquidity = {
                        let __lhs = self.liquidity.clone();
                        let __rhs = amount.clone();
                        arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    if !({
                        let __target = (self.usdc.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("transfer(address,uint256)"),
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
                        {
                            let __types = vec![
                                abi::parse_abi_type("bool").unwrap_or(abi::AbiType::Uint(256))
                            ];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    })
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Transfer failed".to_string()).to_string_val(),
                        ));
                    };
                }
            }
        }
        Ok(())
    }
    #[sig("addCommitment(bytes32)")]
    pub fn add_commitment_61875(
        &mut self,
        ctx: &mut ExecCtx,
        mut commitment: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    {
                        let _ = array::value_array_push(&mut self.commitments, commitment.clone());
                        array::sync_push_to_storage(ctx, &self.commitments.clone(), U256::from(4))?;
                        Value::Default
                    };
                }
            }
        }
        Ok(())
    }
    #[sig("getAvailableTickets()")]
    pub fn get_available_tickets_61886(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok({
            let __l = match &self.commitments.clone() {
                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                Value::String(s) => Value::uint(256, U256::from(s.len())),
                Value::Uint { val, .. } if !val.is_zero() => {
                    Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                }
                _ => Value::uint(256, U256::ZERO),
            };
            let __r = self.next_commit_index.clone();
            arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
        });
        Ok(Value::Default)
    }
    #[sig("purchaseTicket(string)")]
    pub fn purchase_ticket_61973(
        &mut self,
        ctx: &mut ExecCtx,
        mut userRandom: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut ticketId = Value::uint(256u16, U256::ZERO);
        if !(comparison::ge(
            &self.liquidity.clone(),
            &{
                let __l = { self.pending_max_winnings_62098(ctx)? };
                let __r = LotteryStorage::MAX_WINNING();
                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
            },
            false,
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("Not enough liquidity reserve".to_string()).to_string_val(),
            ));
        };
        if !({
            let __target = (self.usdc.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("transferFrom(address,address,uint256)"),
                &[
                    ctx.msg_sender(),
                    cast::uint_to_address(&(Value::Address(ctx.this)))?,
                    self.ticket_price.clone(),
                ],
            );
            let __result =
                calls::external_call(ctx, calls::CallKind::Call, __target, U256::ZERO, __calldata)?;
            if !__result.success {
                return Err(Revert::raw(__result.return_data));
            }
            {
                let __types = vec![abi::parse_abi_type("bool").unwrap_or(abi::AbiType::Uint(256))];
                let __vals = abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                __vals.into_iter().next().unwrap_or(Value::Default)
            }
        })
        .is_true()
        {
            return Err(Revert::error(
                Value::String("Payment failed".to_string()).to_string_val(),
            ));
        };
        self.liquidity = {
            let __lhs = self.liquidity.clone();
            let __rhs = self.ticket_price.clone();
            arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
        };
        if !(comparison::lt(
            &self.next_commit_index.clone(),
            &match &self.commitments.clone() {
                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                Value::String(s) => Value::uint(256, U256::from(s.len())),
                Value::Uint { val, .. } if !val.is_zero() => {
                    Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                }
                _ => Value::uint(256, U256::ZERO),
            },
            false,
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("No available commitments".to_string()).to_string_val(),
            ));
        };
        let mut commit: Value = array::value_array_get(
            &self.commitments.clone(),
            &self.next_commit_index.clone(),
            &mut ctx.mem,
        )?;
        {
            let __old_val = self.next_commit_index.clone();
            let __new_val = arithmetic::increment(ctx, &__old_val, 256u16, false)?;
            self.next_commit_index = __new_val;
            __old_val
        };
        ticketId = {
            let __old_val = self.next_ticket_id.clone();
            let __new_val = arithmetic::increment(ctx, &__old_val, 256u16, false)?;
            self.next_ticket_id = __new_val;
            __old_val
        };
        {
            let __val = {
                let mut __map = IndexMap::new();
                __map.insert("id".to_string(), ticketId.clone());
                __map.insert("purchaseTime".to_string(), ctx.block_timestamp());
                __map.insert("expirationTime".to_string(), {
                    let __l = ctx.block_timestamp();
                    let __r = Value::parse_int(256u16, "172800");
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                });
                __map.insert("redeemed".to_string(), Value::Bool(false));
                __map.insert("userRandom".to_string(), userRandom.clone());
                __map.insert("commitment".to_string(), commit.clone());
                __map.insert("revealed".to_string(), Value::Bool(false));
                __map.insert("randomComponent".to_string(), Value::parse_int(256u16, "0"));
                __map.insert("revealDeadline".to_string(), {
                    let __l = ctx.block_timestamp();
                    let __r = Value::parse_int(256u16, "86400");
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                });
                Value::Struct(__map)
            };
            mapping::value_mapping_set(&mut self.tickets, &ticketId.clone(), __val.clone());
        };
        {
            let __arg_0 = ctx.msg_sender();
            let __arg_1 = ticketId.clone();
            self._mint_42890(ctx, __arg_0, __arg_1)?
        };
        Ok(ticketId)
    }
    #[sig("revealRandom(uint256,string)")]
    pub fn reveal_random_62054(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut reveal: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if !(Value::Bool(
                        !((mapping::value_mapping_get(&self.tickets, &ticketId.clone()))
                            .get_field("revealed"))
                        .is_true(),
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Already revealed".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::le(
                        &ctx.block_timestamp(),
                        &(mapping::value_mapping_get(&self.tickets, &ticketId.clone()))
                            .get_field("revealDeadline"),
                        false,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Reveal deadline passed".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::eq(
                        &Value::FixedBytes {
                            size: 32,
                            val: alloy_primitives::keccak256(
                                &Value::Bytes(abi::abi_encode_packed(&[reveal.clone()])).to_bytes(),
                            )
                            .0,
                        },
                        &(mapping::value_mapping_get(&self.tickets, &ticketId.clone()))
                            .get_field("commitment"),
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Invalid reveal".to_string()).to_string_val(),
                        ));
                    };
                    let mut combined: Value = Value::FixedBytes {
                        size: 32,
                        val: alloy_primitives::keccak256(
                            &Value::Bytes(abi::abi_encode_packed(&[
                                (mapping::value_mapping_get(&self.tickets, &ticketId.clone()))
                                    .get_field("userRandom"),
                                reveal.clone(),
                            ]))
                            .to_bytes(),
                        )
                        .0,
                    };
                    let mut randomVal: Value = {
                        let __l = cast::cast_uint(&(combined.clone()), 256u16)?;
                        let __r = {
                            let __l = LotteryStorage::MAX_RANDOM();
                            let __r = Value::parse_int(256u16, "1");
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        };
                        arithmetic::modulo(ctx, &__l, &__r, 256u16, false)?
                    };
                    {
                        let __val = randomVal.clone();
                        {
                            let mut __storage_val =
                                mapping::value_mapping_get(&self.tickets, &ticketId.clone());
                            __storage_val.set_field("randomComponent", __val.clone());
                            mapping::value_mapping_set(
                                &mut self.tickets,
                                &ticketId.clone(),
                                __storage_val,
                            );
                        };
                    };
                    {
                        let __val = Value::Bool(true);
                        {
                            let mut __storage_val =
                                mapping::value_mapping_get(&self.tickets, &ticketId.clone());
                            __storage_val.set_field("revealed", __val.clone());
                            mapping::value_mapping_set(
                                &mut self.tickets,
                                &ticketId.clone(),
                                __storage_val,
                            );
                        };
                    };
                }
            }
        }
        Ok(())
    }
    #[sig("pendingMaxWinnings()")]
    pub fn pending_max_winnings_62098(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut count: Value = Value::parse_int(256u16, "0");
        {
            let mut i: Value = Value::parse_int(256u16, "0");
            '__for_loop_0: loop {
                if !({
                    let __c = comparison::lt(&i.clone(), &self.next_ticket_id.clone(), false);
                    __c.is_true()
                }) {
                    break;
                }
                '__for_body_0: {
                    {
                        if (Value::Bool(
                            (Value::Bool(
                                !((mapping::value_mapping_get(&self.tickets.clone(), &i.clone()))
                                    .get_field("redeemed"))
                                .is_true(),
                            ))
                            .is_true()
                                && (comparison::lt(
                                    &ctx.block_timestamp(),
                                    &(mapping::value_mapping_get(
                                        &self.tickets.clone(),
                                        &i.clone(),
                                    ))
                                    .get_field("expirationTime"),
                                    false,
                                ))
                                .is_true(),
                        ))
                        .is_true()
                        {
                            {
                                let __old_val = count.clone();
                                let __new_val =
                                    arithmetic::increment(ctx, &__old_val, 256u16, false)?;
                                count = __new_val;
                                __old_val
                            };
                        }
                    }
                }
                {
                    let __old_val = i.clone();
                    let __new_val = arithmetic::increment(ctx, &__old_val, 256u16, false)?;
                    i = __new_val;
                    __old_val
                };
            }
        }
        return Ok({
            let __l = count.clone();
            let __r = LotteryStorage::MAX_WINNING();
            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
        });
        Ok(Value::Default)
    }
    #[sig("solveMulmod15053(uint256,uint256)")]
    pub fn solve_mulmod15053_62113(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "15053184396576981639254393052090194707529370822995732413175600909352185668099",
            );
            let __arg_3 = Value::parse_int(256u16, "15053");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod18015(uint256,uint256)")]
    pub fn solve_mulmod18015_62128(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "18015083707315377366386617667408323019692147139636184166961620636644408328883",
            );
            let __arg_3 = Value::parse_int(256u16, "18015");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod19248(uint256,uint256)")]
    pub fn solve_mulmod19248_62143(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "19248672707204134002532839657668288555722468284754079619119340491107327203947",
            );
            let __arg_3 = Value::parse_int(256u16, "19248");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod25536(uint256,uint256)")]
    pub fn solve_mulmod25536_62158(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "25536909217330731796830263634676355491176839850034307445657601320598431696689",
            );
            let __arg_3 = Value::parse_int(256u16, "25536");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod28111(uint256,uint256)")]
    pub fn solve_mulmod28111_62173(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "28111362664671187815107537437503715494835165531990605995671602340143059685823",
            );
            let __arg_3 = Value::parse_int(256u16, "28111");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod30726(uint256,uint256)")]
    pub fn solve_mulmod30726_62188(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "30726355382707936275158671604764717390329907807290863816954081244497768295469",
            );
            let __arg_3 = Value::parse_int(256u16, "30726");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod34651(uint256,uint256)")]
    pub fn solve_mulmod34651_62203(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "34651172457072978507050389974357124014488083862473038749658799685494001483587",
            );
            let __arg_3 = Value::parse_int(256u16, "34651");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod38257(uint256,uint256)")]
    pub fn solve_mulmod38257_62218(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "38257417809064525743385177813705799558086019504046675232597061625325111810171",
            );
            let __arg_3 = Value::parse_int(256u16, "38257");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod44864(uint256,uint256)")]
    pub fn solve_mulmod44864_62233(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "44864632277203371877548277288308797146590864564889897347688316905146021819179",
            );
            let __arg_3 = Value::parse_int(256u16, "44864");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod48351(uint256,uint256)")]
    pub fn solve_mulmod48351_62248(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "48351321442395152077996035591156717911360174407399189474636996744634994366557",
            );
            let __arg_3 = Value::parse_int(256u16, "48351");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod53568(uint256,uint256)")]
    pub fn solve_mulmod53568_62263(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "53568219114564968718401873441861931652184502697476817256618022947837164575833",
            );
            let __arg_3 = Value::parse_int(256u16, "53568");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod53604(uint256,uint256)")]
    pub fn solve_mulmod53604_62278(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "53604019928014247301010910030865761837892941538316469536883387171651321826793",
            );
            let __arg_3 = Value::parse_int(256u16, "53604");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod61073(uint256,uint256)")]
    pub fn solve_mulmod61073_62293(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "61073095403069075192064711994132694414056334683451317131380479344791378338351",
            );
            let __arg_3 = Value::parse_int(256u16, "61073");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod63592(uint256,uint256)")]
    pub fn solve_mulmod63592_62308(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "63592827360157875441734096610201246971746341225486158545336278752407376823929",
            );
            let __arg_3 = Value::parse_int(256u16, "63592");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod68324(uint256,uint256)")]
    pub fn solve_mulmod68324_62323(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "68324181304799324838028441827568133937820050312036682824696889003478753106647",
            );
            let __arg_3 = Value::parse_int(256u16, "68324");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod69175(uint256,uint256)")]
    pub fn solve_mulmod69175_62338(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "69175372045450660633961293953459723804233272246192202736787510099483938456431",
            );
            let __arg_3 = Value::parse_int(256u16, "69175");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod72570(uint256,uint256)")]
    pub fn solve_mulmod72570_62353(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "72570674747514649608192508836126313178997610685331027552963331749924040564499",
            );
            let __arg_3 = Value::parse_int(256u16, "72570");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod74676(uint256,uint256)")]
    pub fn solve_mulmod74676_62368(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "74676780033980485437913401077427820332718269893003639296010131219123137164597",
            );
            let __arg_3 = Value::parse_int(256u16, "74676");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod77566(uint256,uint256)")]
    pub fn solve_mulmod77566_62383(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "77566085771813559625883452425800839196792277040599469408400724605061102036037",
            );
            let __arg_3 = Value::parse_int(256u16, "77566");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod79137(uint256,uint256)")]
    pub fn solve_mulmod79137_62398(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "79137722691301624362420433186352982489351162037939303837145699508857071777661",
            );
            let __arg_3 = Value::parse_int(256u16, "79137");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod79579(uint256,uint256)")]
    pub fn solve_mulmod79579_62413(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "79579108496903459265479922692279806648277046090785083562348090059784405405489",
            );
            let __arg_3 = Value::parse_int(256u16, "79579");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod81474(uint256,uint256)")]
    pub fn solve_mulmod81474_62428(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "81474084751452449365045324284636077866469298087684194730184885755796705956347",
            );
            let __arg_3 = Value::parse_int(256u16, "81474");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod82984(uint256,uint256)")]
    pub fn solve_mulmod82984_62443(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "82984919735294537293675038257445392694742561535707617932572042631574192853603",
            );
            let __arg_3 = Value::parse_int(256u16, "82984");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod85887(uint256,uint256)")]
    pub fn solve_mulmod85887_62458(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = ticketId.clone();
            let __arg_1 = x.clone();
            let __arg_2 = Value::parse_int(
                256u16,
                "8588704602072243264737818299133327525219682856935796903013663385781211987541",
            );
            let __arg_3 = Value::parse_int(256u16, "85887");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    pub fn __fallback(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        if !(comparison::ne(
            &cast::uint_to_address(&(self.extension.clone()))?,
            &Value::ADDRESS_ZERO,
        ))
        .is_true()
        {
            return Err(Revert::error(
                Value::String("Extension not set".to_string()).to_string_val(),
            ));
        };
        let __tup_139 = {
            let __target = (cast::uint_to_address(&(self.extension.clone()))?).to_address();
            let __calldata = (Value::Bytes(ctx.msg.data.clone())).to_bytes();
            let __result = calls::external_call(
                ctx,
                calls::CallKind::DelegateCall,
                __target,
                U256::ZERO,
                __calldata,
            )?;
            Value::Tuple(vec![
                Value::Bool(__result.success),
                Value::Bytes(__result.return_data),
            ])
        };
        let mut success = __tup_139.tuple_get(0usize);
        let mut returnData = __tup_139.tuple_get(1usize);
        {
            let mut __mem = std::mem::take(&mut ctx.mem);
            returnData = match &returnData {
                Value::Uint { .. } => returnData.clone(),
                _ => {
                    let __bytes_data = returnData.to_bytes();
                    let __ptr = yul_ops::mload(&mut __mem, U256::from(0x40u64));
                    let __ptr = if __ptr.is_zero() {
                        U256::from(0x80u64)
                    } else {
                        __ptr
                    };
                    yul_ops::mstore(&mut __mem, __ptr, U256::from(__bytes_data.len()));
                    __mem.write_bytes(
                        (__ptr + U256::from(32u64)).to::<u64>() as usize,
                        &__bytes_data,
                    );
                    let __new_fp =
                        __ptr + U256::from(32u64) + U256::from((__bytes_data.len() + 31) / 32 * 32);
                    yul_ops::mstore(&mut __mem, U256::from(0x40u64), __new_fp);
                    Value::uint(256u16, __ptr)
                }
            };
            {
                let mut size: U256 = {
                    let __yul_arg_0 = returnData.to_u256();
                    yul_ops::mload(&mut __mem, __yul_arg_0)
                };
                let mut ptr: U256 = yul_ops::add(returnData.to_u256(), yul_hex!("20"));
                {
                    let __sw_141 = success.to_u256();
                    if __sw_141 == U256::from_str_radix("0", 10).unwrap_or(U256::ZERO) {
                        {
                            let __yul_arg_0 = ptr;
                            let __yul_arg_1 = size;
                            {
                                let (__o, __s) = (__yul_arg_0, __yul_arg_1);
                                return Err(yul_ops::yul_revert(&mut __mem, __o, __s));
                            }
                        };
                    } else {
                        {
                            let __yul_arg_0 = ptr;
                            let __yul_arg_1 = size;
                            {
                                let _ = yul_ops::yul_return(&mut __mem, __yul_arg_0, __yul_arg_1);
                                ctx.mem = __mem;
                                return Ok(());
                            }
                        };
                    }
                }
            }
            ctx.mem = __mem;
        }
        Ok(())
    }
    pub fn __ILottery_deposit_liquidity_64989(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "depositLiquidity"
        )));
        Ok(())
    }
    pub fn __ILottery_request_withdrawal_64994(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "requestWithdrawal"
        )));
        Ok(())
    }
    pub fn __ILottery_execute_withdrawal_64997(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "executeWithdrawal"
        )));
        Ok(())
    }
    pub fn __ILottery_add_commitment_65002(
        &mut self,
        ctx: &mut ExecCtx,
        mut commitment: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "addCommitment"
        )));
        Ok(())
    }
    pub fn __ILottery_purchase_ticket_65009(
        &mut self,
        ctx: &mut ExecCtx,
        mut userRandom: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut ticketId = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "purchaseTicket"
        )));
        Ok(ticketId)
    }
    pub fn __ILottery_reveal_random_65016(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut reveal: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "revealRandom"
        )));
        Ok(())
    }
    pub fn __ILottery_pending_max_winnings_65021(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "pendingMaxWinnings"
        )));
    }
    pub fn __ILottery_get_available_tickets_65026(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getAvailableTickets"
        )));
    }
    pub fn __ILottery_solve_mulmod15053_65033(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod15053"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod18015_65040(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod18015"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod19248_65047(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod19248"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod25536_65054(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod25536"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod28111_65061(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod28111"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod30726_65068(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod30726"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod34651_65075(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod34651"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod38257_65082(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod38257"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod44864_65089(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod44864"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod48351_65096(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod48351"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod53568_65103(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod53568"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod53604_65110(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod53604"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod61073_65117(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod61073"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod63592_65124(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod63592"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod68324_65131(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod68324"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod69175_65138(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod69175"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod72570_65145(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod72570"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod74676_65152(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod74676"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod77566_65159(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod77566"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod79137_65166(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod79137"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod79579_65173(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod79579"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod81474_65180(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod81474"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod82984_65187(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod82984"
        )));
        Ok(())
    }
    pub fn __ILottery_solve_mulmod85887_65194(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod85887"
        )));
        Ok(())
    }
    pub fn __ILottery__unnamed_65197(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "")));
        Ok(())
    }
    #[sig("getBasePrize(uint256)")]
    pub fn get_base_prize_62554(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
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
        Ok(Value::Default)
    }
    pub fn _solve_mulmod_internal_62684(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
        mut N: Value,
        mut magic: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if !(comparison::eq(
            &{
                let __arg_0 = ticketId.clone();
                self.owner_of_42412(ctx, __arg_0)?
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
            !((mapping::value_mapping_get(&self.tickets, &ticketId.clone())).get_field("redeemed"))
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
            self.get_base_prize_62554(ctx, __arg_0)?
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
                    let __l = Value::parse_int(256u16, "10");
                    let __r = Value::parse_int(256u16, "6");
                    arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
                };
                arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
            }
        } else {
            Value::parse_int(256u16, "0")
        };
        let mut prize: Value = {
            let __l = basePrize.clone();
            let __r = skillBonus.clone();
            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
        };
        if (comparison::gt(&skillBonus.clone(), &Value::parse_int(256u16, "0"), false)).is_true() {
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
            let __lhs = self.liquidity.clone();
            let __rhs = prize.clone();
            arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
        };
        if !({
            let __target = (self.usdc.clone()).to_address();
            let __calldata = abi::abi_encode_with_selector(
                abi::function_selector("transfer(address,uint256)"),
                &[ctx.msg_sender(), prize.clone()],
            );
            let __result =
                calls::external_call(ctx, calls::CallKind::Call, __target, U256::ZERO, __calldata)?;
            if !__result.success {
                return Err(Revert::raw(__result.return_data));
            }
            {
                let __types = vec![abi::parse_abi_type("bool").unwrap_or(abi::AbiType::Uint(256))];
                let __vals = abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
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
            self._burn_42968(ctx, __arg_0)?
        };
        Ok(())
    }
    pub fn __ILotteryCommon_get_base_prize_65211(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getBasePrize"
        )));
    }
    #[sig("supportsInterface(bytes4)")]
    pub fn supports_interface_42371(
        &mut self,
        ctx: &mut ExecCtx,
        mut interfaceId: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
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
                || (self.__ERC165_supports_interface_46643(ctx, interfaceId.clone())?).is_true(),
        ));
        Ok(Value::Default)
    }
    #[sig("balanceOf(address)")]
    pub fn balance_of_42399(&mut self, ctx: &mut ExecCtx, mut owner: Value) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::eq(&owner.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC721InvalidOwner", Value::ADDRESS_ZERO);
        }
        return Ok(mapping::value_mapping_get(
            &self.__ERC721__balances.clone(),
            &owner.clone(),
        ));
        Ok(Value::Default)
    }
    #[sig("ownerOf(uint256)")]
    pub fn owner_of_42412(&mut self, ctx: &mut ExecCtx, mut tokenId: Value) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok({
            let __arg_0 = tokenId.clone();
            self._require_owned_43241(ctx, __arg_0)?
        });
        Ok(Value::Default)
    }
    #[sig("name()")]
    pub fn name_42421(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(self.__ERC721__name.clone());
        Ok(Value::Default)
    }
    #[sig("symbol()")]
    pub fn symbol_42430(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(self.__ERC721__symbol.clone());
        Ok(Value::Default)
    }
    #[sig("tokenURI(uint256)")]
    pub fn token_uri_42466(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = tokenId.clone();
            self._require_owned_43241(ctx, __arg_0)?
        };
        let mut baseURI: Value = { self._base_uri_42475(ctx)? };
        return Ok(
            if (comparison::gt(
                &match &baseURI.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                },
                &Value::parse_int(256u16, "0"),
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
                            Strings::to_string_45203(ctx, __arg_0)?
                        })
                        .to_bytes(),
                    );
                    Value::Bytes(__result)
                }
            } else {
                Value::String("".to_string())
            },
        );
        Ok(Value::Default)
    }
    pub fn _base_uri_42475(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(Value::String("".to_string()));
        Ok(Value::Default)
    }
    #[sig("approve(address,uint256)")]
    pub fn approve_42491(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = to.clone();
            let __arg_1 = tokenId.clone();
            let __arg_2 = { self._msg_sender_44295(ctx)? };
            self._approve_43094(ctx, __arg_0, __arg_1, __arg_2)?
        };
        Ok(())
    }
    #[sig("getApproved(uint256)")]
    pub fn get_approved_42508(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = tokenId.clone();
            self._require_owned_43241(ctx, __arg_0)?
        };
        return Ok({
            let __arg_0 = tokenId.clone();
            self._get_approved_42661(ctx, __arg_0)?
        });
        Ok(Value::Default)
    }
    #[sig("setApprovalForAll(address,bool)")]
    pub fn set_approval_for_all_42524(
        &mut self,
        ctx: &mut ExecCtx,
        mut operator: Value,
        mut approved: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = { self._msg_sender_44295(ctx)? };
            let __arg_1 = operator.clone();
            let __arg_2 = approved.clone();
            self._set_approval_for_all_43212(ctx, __arg_0, __arg_1, __arg_2)?
        };
        Ok(())
    }
    #[sig("isApprovedForAll(address,address)")]
    pub fn is_approved_for_all_42541(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut operator: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(mapping::value_mapping_get(
            &mapping::value_mapping_get(&self.__ERC721__operator_approvals.clone(), &owner.clone()),
            &operator.clone(),
        ));
        Ok(Value::Default)
    }
    #[sig("transferFrom(address,address,uint256)")]
    pub fn transfer_from_42587(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::eq(&to.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC721InvalidReceiver", Value::ADDRESS_ZERO);
        }
        let mut previousOwner: Value = {
            let __arg_0 = to.clone();
            let __arg_1 = tokenId.clone();
            let __arg_2 = { self._msg_sender_44295(ctx)? };
            self._update_42840(ctx, __arg_0, __arg_1, __arg_2)?
        };
        if (comparison::ne(&previousOwner.clone(), &from.clone())).is_true() {
            revert!(
                "ERC721IncorrectOwner",
                from.clone(),
                tokenId.clone(),
                previousOwner.clone()
            );
        }
        Ok(())
    }
    #[sig("safeTransferFrom(address,address,uint256)")]
    pub fn safe_transfer_from_42605(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = from.clone();
            let __arg_1 = to.clone();
            let __arg_2 = tokenId.clone();
            let __arg_3 = Value::String("".to_string());
            self.safe_transfer_from_42635(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("safeTransferFrom(address,address,uint256,bytes)")]
    pub fn safe_transfer_from_42635(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = from.clone();
            let __arg_1 = to.clone();
            let __arg_2 = tokenId.clone();
            self.transfer_from_42587(ctx, __arg_0, __arg_1, __arg_2)?
        };
        {
            let __arg_0 = { self._msg_sender_44295(ctx)? };
            let __arg_1 = from.clone();
            let __arg_2 = to.clone();
            let __arg_3 = tokenId.clone();
            let __arg_4 = data.clone();
            ERC721Utils::check_on_erc721_received_43481(
                ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4,
            )?
        };
        Ok(())
    }
    pub fn _owner_of_42648(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(mapping::value_mapping_get(
            &self.__ERC721__owners.clone(),
            &tokenId.clone(),
        ));
        Ok(Value::Default)
    }
    pub fn _get_approved_42661(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(mapping::value_mapping_get(
            &self.__ERC721__token_approvals.clone(),
            &tokenId.clone(),
        ));
        Ok(Value::Default)
    }
    pub fn _is_authorized_42697(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(Value::Bool(
            (comparison::ne(&spender.clone(), &Value::ADDRESS_ZERO)).is_true()
                && (Value::Bool(
                    (Value::Bool(
                        (comparison::eq(&owner.clone(), &spender.clone())).is_true()
                            || ({
                                let __arg_0 = owner.clone();
                                let __arg_1 = spender.clone();
                                self.is_approved_for_all_42541(ctx, __arg_0, __arg_1)?
                            })
                            .is_true(),
                    ))
                    .is_true()
                        || (comparison::eq(
                            &{
                                let __arg_0 = tokenId.clone();
                                self._get_approved_42661(ctx, __arg_0)?
                            },
                            &spender.clone(),
                        ))
                        .is_true(),
                ))
                .is_true(),
        ));
        Ok(Value::Default)
    }
    pub fn _check_authorized_42734(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (Value::Bool(
            !({
                let __arg_0 = owner.clone();
                let __arg_1 = spender.clone();
                let __arg_2 = tokenId.clone();
                self._is_authorized_42697(ctx, __arg_0, __arg_1, __arg_2)?
            })
            .is_true(),
        ))
        .is_true()
        {
            if (comparison::eq(&owner.clone(), &Value::ADDRESS_ZERO)).is_true() {
                revert!("ERC721NonexistentToken", tokenId.clone());
            } else {
                revert!(
                    "ERC721InsufficientApproval",
                    spender.clone(),
                    tokenId.clone()
                );
            }
        }
        Ok(())
    }
    pub fn _increase_balance_42750(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        unchecked!(ctx, {
            {
                let __val = {
                    let __lhs = mapping::value_mapping_get(
                        &self.__ERC721__balances.clone(),
                        &account.clone(),
                    );
                    let __rhs = value.clone();
                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(
                    &mut self.__ERC721__balances,
                    &account.clone(),
                    __val.clone(),
                );
            };
        });
        Ok(())
    }
    pub fn _update_42840(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
        mut auth: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut from: Value = {
            let __arg_0 = tokenId.clone();
            self._owner_of_42648(ctx, __arg_0)?
        };
        if (comparison::ne(&auth.clone(), &Value::ADDRESS_ZERO)).is_true() {
            {
                let __arg_0 = from.clone();
                let __arg_1 = auth.clone();
                let __arg_2 = tokenId.clone();
                self._check_authorized_42734(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        if (comparison::ne(&from.clone(), &Value::ADDRESS_ZERO)).is_true() {
            {
                let __arg_0 = Value::ADDRESS_ZERO;
                let __arg_1 = tokenId.clone();
                let __arg_2 = Value::ADDRESS_ZERO;
                let __arg_3 = Value::Bool(false);
                self._approve_43160(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
            unchecked!(ctx, {
                {
                    let __val = {
                        let __lhs = mapping::value_mapping_get(
                            &self.__ERC721__balances.clone(),
                            &from.clone(),
                        );
                        let __rhs = Value::parse_int(256u16, "1");
                        arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    mapping::value_mapping_set(
                        &mut self.__ERC721__balances,
                        &from.clone(),
                        __val.clone(),
                    );
                };
            });
        }
        if (comparison::ne(&to.clone(), &Value::ADDRESS_ZERO)).is_true() {
            unchecked!(ctx, {
                {
                    let __val = {
                        let __lhs = mapping::value_mapping_get(
                            &self.__ERC721__balances.clone(),
                            &to.clone(),
                        );
                        let __rhs = Value::parse_int(256u16, "1");
                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    mapping::value_mapping_set(
                        &mut self.__ERC721__balances,
                        &to.clone(),
                        __val.clone(),
                    );
                };
            });
        }
        {
            let __val = to.clone();
            mapping::value_mapping_set(&mut self.__ERC721__owners, &tokenId.clone(), __val.clone());
        };
        {
            let __emit_arg_0 = from.clone();
            let __emit_arg_1 = to.clone();
            let __emit_arg_2 = tokenId.clone();
            self.emit_transfer_43258(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
        }
        return Ok(from.clone());
        Ok(Value::Default)
    }
    pub fn _mint_42890(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::eq(&to.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC721InvalidReceiver", Value::ADDRESS_ZERO);
        }
        let mut previousOwner: Value = {
            let __arg_0 = to.clone();
            let __arg_1 = tokenId.clone();
            let __arg_2 = Value::ADDRESS_ZERO;
            self._update_42840(ctx, __arg_0, __arg_1, __arg_2)?
        };
        if (comparison::ne(&previousOwner.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC721InvalidSender", Value::ADDRESS_ZERO);
        }
        Ok(())
    }
    pub fn _safe_mint_42905(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = to.clone();
            let __arg_1 = tokenId.clone();
            let __arg_2 = Value::String("".to_string());
            self._safe_mint_42935(ctx, __arg_0, __arg_1, __arg_2)?
        };
        Ok(())
    }
    pub fn _safe_mint_42935(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = to.clone();
            let __arg_1 = tokenId.clone();
            self._mint_42890(ctx, __arg_0, __arg_1)?
        };
        {
            let __arg_0 = { self._msg_sender_44295(ctx)? };
            let __arg_1 = Value::ADDRESS_ZERO;
            let __arg_2 = to.clone();
            let __arg_3 = tokenId.clone();
            let __arg_4 = data.clone();
            ERC721Utils::check_on_erc721_received_43481(
                ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4,
            )?
        };
        Ok(())
    }
    pub fn _burn_42968(&mut self, ctx: &mut ExecCtx, mut tokenId: Value) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        let mut previousOwner: Value = {
            let __arg_0 = Value::ADDRESS_ZERO;
            let __arg_1 = tokenId.clone();
            let __arg_2 = Value::ADDRESS_ZERO;
            self._update_42840(ctx, __arg_0, __arg_1, __arg_2)?
        };
        if (comparison::eq(&previousOwner.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC721NonexistentToken", tokenId.clone());
        }
        Ok(())
    }
    pub fn _transfer_43028(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::eq(&to.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC721InvalidReceiver", Value::ADDRESS_ZERO);
        }
        let mut previousOwner: Value = {
            let __arg_0 = to.clone();
            let __arg_1 = tokenId.clone();
            let __arg_2 = Value::ADDRESS_ZERO;
            self._update_42840(ctx, __arg_0, __arg_1, __arg_2)?
        };
        if (comparison::eq(&previousOwner.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC721NonexistentToken", tokenId.clone());
        } else {
            if (comparison::ne(&previousOwner.clone(), &from.clone())).is_true() {
                revert!(
                    "ERC721IncorrectOwner",
                    from.clone(),
                    tokenId.clone(),
                    previousOwner.clone()
                );
            }
        }
        Ok(())
    }
    pub fn _safe_transfer_43046(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = from.clone();
            let __arg_1 = to.clone();
            let __arg_2 = tokenId.clone();
            let __arg_3 = Value::String("".to_string());
            self._safe_transfer_43076(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    pub fn _safe_transfer_43076(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = from.clone();
            let __arg_1 = to.clone();
            let __arg_2 = tokenId.clone();
            self._transfer_43028(ctx, __arg_0, __arg_1, __arg_2)?
        };
        {
            let __arg_0 = { self._msg_sender_44295(ctx)? };
            let __arg_1 = from.clone();
            let __arg_2 = to.clone();
            let __arg_3 = tokenId.clone();
            let __arg_4 = data.clone();
            ERC721Utils::check_on_erc721_received_43481(
                ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4,
            )?
        };
        Ok(())
    }
    pub fn _approve_43094(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
        mut auth: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = to.clone();
            let __arg_1 = tokenId.clone();
            let __arg_2 = auth.clone();
            let __arg_3 = Value::Bool(true);
            self._approve_43160(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    pub fn _approve_43160(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
        mut auth: Value,
        mut emitEvent: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (Value::Bool(
            (emitEvent.clone()).is_true()
                || (comparison::ne(&auth.clone(), &Value::ADDRESS_ZERO)).is_true(),
        ))
        .is_true()
        {
            let mut owner: Value = {
                let __arg_0 = tokenId.clone();
                self._require_owned_43241(ctx, __arg_0)?
            };
            if (Value::Bool(
                (Value::Bool(
                    (comparison::ne(&auth.clone(), &Value::ADDRESS_ZERO)).is_true()
                        && (comparison::ne(&owner.clone(), &auth.clone())).is_true(),
                ))
                .is_true()
                    && (Value::Bool(
                        !({
                            let __arg_0 = owner.clone();
                            let __arg_1 = auth.clone();
                            self.is_approved_for_all_42541(ctx, __arg_0, __arg_1)?
                        })
                        .is_true(),
                    ))
                    .is_true(),
            ))
            .is_true()
            {
                revert!("ERC721InvalidApprover", auth.clone());
            }
            if (emitEvent.clone()).is_true() {
                {
                    let __emit_arg_0 = owner.clone();
                    let __emit_arg_1 = to.clone();
                    let __emit_arg_2 = tokenId.clone();
                    self.emit_approval_43267(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
                }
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
        Ok(())
    }
    pub fn _set_approval_for_all_43212(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut operator: Value,
        mut approved: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::eq(&owner.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC721InvalidApprover", Value::ADDRESS_ZERO);
        }
        if (comparison::eq(&operator.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC721InvalidOperator", operator.clone());
        }
        {
            let __k0_142 = owner.clone();
            let __k1_143 = operator.clone();
            let mut __t0_144 =
                mapping::value_mapping_get(&self.__ERC721__operator_approvals.clone(), &__k0_142);
            let __val = approved.clone();
            mapping::value_mapping_set(&mut __t0_144, &__k1_143, __val.clone());
            mapping::value_mapping_set(&mut self.__ERC721__operator_approvals, &__k0_142, __t0_144);
        };
        {
            let __emit_arg_0 = owner.clone();
            let __emit_arg_1 = operator.clone();
            let __emit_arg_2 = approved.clone();
            self.emit_approval_for_all_43276(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
        }
        Ok(())
    }
    pub fn _require_owned_43241(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut owner: Value = {
            let __arg_0 = tokenId.clone();
            self._owner_of_42648(ctx, __arg_0)?
        };
        if (comparison::eq(&owner.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC721NonexistentToken", tokenId.clone());
        }
        return Ok(owner.clone());
        Ok(Value::Default)
    }
    pub fn __IERC721Metadata_name_43390(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "name")));
    }
    pub fn __IERC721Metadata_symbol_43396(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "symbol")));
    }
    pub fn __IERC721Metadata_token_uri_43404(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "tokenURI")));
    }
    pub fn __IERC721_balance_of_43284(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut balance = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "balanceOf")));
        Ok(balance)
    }
    pub fn __IERC721_owner_of_43292(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut owner = Value::Address(alloy_primitives::Address::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "ownerOf")));
        Ok(owner)
    }
    pub fn __IERC721_safe_transfer_from_43304(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "safeTransferFrom"
        )));
        Ok(())
    }
    pub fn __IERC721_safe_transfer_from_43314(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "safeTransferFrom"
        )));
        Ok(())
    }
    pub fn __IERC721_transfer_from_43324(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFrom"
        )));
        Ok(())
    }
    pub fn __IERC721_approve_43332(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "approve")));
        Ok(())
    }
    pub fn __IERC721_set_approval_for_all_43340(
        &mut self,
        ctx: &mut ExecCtx,
        mut operator: Value,
        mut approved: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setApprovalForAll"
        )));
        Ok(())
    }
    pub fn __IERC721_get_approved_43348(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut operator = Value::Address(alloy_primitives::Address::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "getApproved")));
        Ok(operator)
    }
    pub fn __IERC721_is_approved_for_all_43358(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut operator: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "isApprovedForAll"
        )));
    }
    pub fn __ERC165_supports_interface_46643(
        &mut self,
        ctx: &mut ExecCtx,
        mut interfaceId: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
    pub fn __IERC165_supports_interface_46655(
        &mut self,
        ctx: &mut ExecCtx,
        mut interfaceId: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "supportsInterface"
        )));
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
    #[sig("usdc()")]
    pub fn usdc_65280(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_usdc());
        Ok(Value::Default)
    }
    #[sig("ticketPrice()")]
    pub fn ticket_price_65285(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_ticket_price());
        Ok(Value::Default)
    }
    #[sig("MAX_RANDOM()")]
    pub fn max_random_65290(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_max_random());
        Ok(Value::Default)
    }
    #[sig("MAX_SKILL()")]
    pub fn max_skill_65295(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_max_skill());
        Ok(Value::Default)
    }
    #[sig("MAX_WINNING()")]
    pub fn max_winning_65300(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_max_winning());
        Ok(Value::Default)
    }
    #[sig("REDEEM_DELAY()")]
    pub fn redeem_delay_65305(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_redeem_delay());
        Ok(Value::Default)
    }
    #[sig("tickets(uint256)")]
    pub fn tickets_65328(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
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
    #[sig("nextTicketId()")]
    pub fn next_ticket_id_65333(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_next_ticket_id());
        Ok(Value::Default)
    }
    #[sig("commitments(uint256)")]
    pub fn commitments_65340(
        &mut self,
        ctx: &mut ExecCtx,
        mut index: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_commitments(index));
        Ok(Value::Default)
    }
    #[sig("nextCommitIndex()")]
    pub fn next_commit_index_65345(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_next_commit_index());
        Ok(Value::Default)
    }
    #[sig("liquidity()")]
    pub fn liquidity_65350(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_liquidity());
        Ok(Value::Default)
    }
    #[sig("pendingWithdrawalAmount()")]
    pub fn pending_withdrawal_amount_65355(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_pending_withdrawal_amount());
        Ok(Value::Default)
    }
    #[sig("withdrawalRequestTime()")]
    pub fn withdrawal_request_time_65360(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_withdrawal_request_time());
        Ok(Value::Default)
    }
    #[sig("withdrawalRequested()")]
    pub fn withdrawal_requested_65365(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_withdrawal_requested());
        Ok(Value::Default)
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
    pub fn emit_transfer_43258(
        &self,
        ctx: &mut ExecCtx,
        from: &Value,
        to: &Value,
        tokenId: &Value,
    ) -> EngineResult<()> {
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
        )
    }
    pub fn emit_approval_43267(
        &self,
        ctx: &mut ExecCtx,
        owner: &Value,
        approved: &Value,
        tokenId: &Value,
    ) -> EngineResult<()> {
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
        )
    }
    pub fn emit_approval_for_all_43276(
        &self,
        ctx: &mut ExecCtx,
        owner: &Value,
        operator: &Value,
        approved: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "ApprovalForAll",
            "",
            &[("owner", owner.clone()), ("operator", operator.clone())],
            &[("approved", approved.clone())],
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
    #[getter]
    #[sig("usdc()")]
    pub fn __get_usdc(&self) -> Value {
        self.usdc.clone()
    }
    #[getter]
    #[sig("ticketPrice()")]
    pub fn __get_ticket_price(&self) -> Value {
        self.ticket_price.clone()
    }
    #[getter]
    #[sig("MAX_RANDOM()")]
    pub fn __get_max_random(&self) -> Value {
        Self::MAX_RANDOM()
    }
    #[getter]
    #[sig("MAX_SKILL()")]
    pub fn __get_max_skill(&self) -> Value {
        Self::MAX_SKILL()
    }
    #[getter]
    #[sig("MAX_WINNING()")]
    pub fn __get_max_winning(&self) -> Value {
        Self::MAX_WINNING()
    }
    #[getter]
    #[sig("REDEEM_DELAY()")]
    pub fn __get_redeem_delay(&self) -> Value {
        Self::REDEEM_DELAY()
    }
    #[getter]
    #[sig("tickets(uint256)")]
    pub fn __get_tickets(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.tickets.clone(), &__key0)
    }
    #[getter]
    #[sig("nextTicketId()")]
    pub fn __get_next_ticket_id(&self) -> Value {
        self.next_ticket_id.clone()
    }
    #[getter]
    #[sig("commitments(uint256)")]
    pub fn __get_commitments(&self, __key0: Value) -> Value {
        array::value_array_get(
            &self.commitments.clone(),
            &__key0,
            &mut sol_sym_engine::memory::Memory::default(),
        )
        .unwrap_or(Value::Default)
    }
    #[getter]
    #[sig("nextCommitIndex()")]
    pub fn __get_next_commit_index(&self) -> Value {
        self.next_commit_index.clone()
    }
    #[getter]
    #[sig("liquidity()")]
    pub fn __get_liquidity(&self) -> Value {
        self.liquidity.clone()
    }
    #[getter]
    #[sig("pendingWithdrawalAmount()")]
    pub fn __get_pending_withdrawal_amount(&self) -> Value {
        self.pending_withdrawal_amount.clone()
    }
    #[getter]
    #[sig("withdrawalRequestTime()")]
    pub fn __get_withdrawal_request_time(&self) -> Value {
        self.withdrawal_request_time.clone()
    }
    #[getter]
    #[sig("withdrawalRequested()")]
    pub fn __get_withdrawal_requested(&self) -> Value {
        self.withdrawal_requested.clone()
    }
    #[getter]
    #[sig("solvedChallenges(uint256)")]
    pub fn __get_solved_challenges(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.solved_challenges.clone(), &__key0)
    }
}
pub struct LotteryApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for LotteryApi {
    type Handler = Lottery;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
        self.addr
    }
}
impl LotteryApi {
    pub fn deposit_liquidity(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "depositLiquidity(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn request_withdrawal(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "requestWithdrawal(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn execute_withdrawal(&self) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "executeWithdrawal()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn add_commitment(&self, p0: [u8; 32usize]) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "addCommitment(bytes32)")
            .args(vec![sol_sym_engine::value::Value::fixed_bytes(32u8, &p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_available_tickets(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getAvailableTickets()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn purchase_ticket(&self, p0: String) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "purchaseTicket(string)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn reveal_random(
        &self,
        p0: U256,
        p1: String,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "revealRandom(uint256,string)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn pending_max_winnings(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "pendingMaxWinnings()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod15053(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod15053(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod18015(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod18015(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod19248(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod19248(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod25536(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod25536(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod28111(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod28111(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod30726(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod30726(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod34651(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod34651(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod38257(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod38257(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod44864(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod44864(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod48351(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod48351(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod53568(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod53568(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod53604(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod53604(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod61073(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod61073(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod63592(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod63592(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod68324(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod68324(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod69175(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod69175(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod72570(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod72570(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod74676(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod74676(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod77566(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod77566(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod79137(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod79137(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod79579(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod79579(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod81474(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod81474(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod82984(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod82984(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod85887(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod85887(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_base_prize(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getBasePrize(uint256)")
            .args(vec![p0.into_value()]);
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
    pub fn balance_of(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "balanceOf(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn owner_of(
        &self,
        p0: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "ownerOf(uint256)")
            .args(vec![p0.into_value()]);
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
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn approve(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "approve(address,uint256)")
            .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_approved(
        &self,
        p0: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getApproved(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn set_approval_for_all(
        &self,
        p0: alloy_primitives::Address,
        p1: bool,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "setApprovalForAll(address,bool)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn is_approved_for_all(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "isApprovedForAll(address,address)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer_from(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
        p2: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "transferFrom(address,address,uint256)",
        )
        .args(vec![p0.into_value(), p1.into_value(), p2.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn safe_transfer_from(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
        p2: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "safeTransferFrom(address,address,uint256)",
        )
        .args(vec![p0.into_value(), p1.into_value(), p2.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn safe_transfer_from_4(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
        p2: U256,
        p3: Vec<u8>,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "safeTransferFrom(address,address,uint256,bytes)",
        )
        .args(vec![
            p0.into_value(),
            p1.into_value(),
            p2.into_value(),
            p3.into_value(),
        ]);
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
    pub fn usdc(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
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
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn next_ticket_id(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "nextTicketId()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn commitments(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "commitments(uint256)")
            .args(vec![p0.into_value()]);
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
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
}
