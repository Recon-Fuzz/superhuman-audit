use crate :: * ; pub use crate :: contracts :: src :: lottery :: lotterycommon :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: src :: interfaces :: ilotteryextension :: * ; use crate :: contracts :: src :: lottery :: lotterystorage :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: erc721 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: access :: ownable :: * ; use crate :: contracts :: src :: interfaces :: ilotterycommon :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: ierc721 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: strings :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: extensions :: ierc721metadata :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: utils :: erc721utils :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: introspection :: erc165 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: draft_ierc6093 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: introspection :: ierc165 :: * ; use crate :: contracts :: src :: interfaces :: ilotterystorage :: * ;
sol_struct ! (Ticket { "id" : id => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "purchaseTime" : purchase_time => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "expirationTime" : expiration_time => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "redeemed" : redeemed => Value :: Bool (false) => sol_sym_engine :: abi :: AbiType :: Bool ; "userRandom" : user_random => Value :: String (String :: new ()) => sol_sym_engine :: abi :: AbiType :: String ; "commitment" : commitment => Value :: fixed_bytes (32u8 , & []) => sol_sym_engine :: abi :: AbiType :: FixedBytes (32u8) ; "revealed" : revealed => Value :: Bool (false) => sol_sym_engine :: abi :: AbiType :: Bool ; "randomComponent" : random_component => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "revealDeadline" : reveal_deadline => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) });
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
#[rt_contract(skip_api)]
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
            __Ownable__owner: Value::Address(alloy_primitives::Address::ZERO),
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
    pub fn __constructor(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        fn_guard!(ctx, payable, checked);
        let mut name_ = Value::String("Lottery Ticket Extension".to_string());
        let mut symbol_ = Value::String("LOTEXT".to_string());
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
        Ok(())
    }
    #[sig("solveMulmod89443(uint256,uint256)")]
    pub fn solve_mulmod89443_62720(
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
                "89443337707730844253576441000475164919921185353862690141222702605619118945519",
            );
            let __arg_3 = Value::parse_int(256u16, "89443");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod90174(uint256,uint256)")]
    pub fn solve_mulmod90174_62735(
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
                "90174280092026033387014114657910345862762171969973492884264940100258954766659",
            );
            let __arg_3 = Value::parse_int(256u16, "90174");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod93740(uint256,uint256)")]
    pub fn solve_mulmod93740_62750(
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
                "93740274355322442630965224138666896865311990162144383591052371250387666421963",
            );
            let __arg_3 = Value::parse_int(256u16, "93740");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod98186(uint256,uint256)")]
    pub fn solve_mulmod98186_62765(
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
                "98186150493531521540579305382049409986660883306227669446810681958127215955151",
            );
            let __arg_3 = Value::parse_int(256u16, "98186");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod98752(uint256,uint256)")]
    pub fn solve_mulmod98752_62780(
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
                "98752915865316918527814397151901841675549700474424940934654604838427441915167",
            );
            let __arg_3 = Value::parse_int(256u16, "98752");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod99437(uint256,uint256)")]
    pub fn solve_mulmod99437_62795(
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
                "99437592071735429176809880613391421477570142118485856504927043306116023007259",
            );
            let __arg_3 = Value::parse_int(256u16, "99437");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod99715(uint256,uint256)")]
    pub fn solve_mulmod99715_62810(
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
                "99715583726313326515653467218519882146470580259304588435457398062203043154567",
            );
            let __arg_3 = Value::parse_int(256u16, "99715");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    #[sig("solveMulmod99781(uint256,uint256)")]
    pub fn solve_mulmod99781_62825(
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
                "99781487488611636961690995386748554600049565339643655133350734924179101988601",
            );
            let __arg_3 = Value::parse_int(256u16, "99781");
            self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    pub fn __ILotteryExtension_solve_mulmod89443_65221(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod89443"
        )));
        Ok(())
    }
    pub fn __ILotteryExtension_solve_mulmod90174_65228(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod90174"
        )));
        Ok(())
    }
    pub fn __ILotteryExtension_solve_mulmod93740_65235(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod93740"
        )));
        Ok(())
    }
    pub fn __ILotteryExtension_solve_mulmod98186_65242(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod98186"
        )));
        Ok(())
    }
    pub fn __ILotteryExtension_solve_mulmod98752_65249(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod98752"
        )));
        Ok(())
    }
    pub fn __ILotteryExtension_solve_mulmod99437_65256(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod99437"
        )));
        Ok(())
    }
    pub fn __ILotteryExtension_solve_mulmod99715_65263(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod99715"
        )));
        Ok(())
    }
    pub fn __ILotteryExtension_solve_mulmod99781_65270(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod99781"
        )));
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
            let __k0_36 = owner.clone();
            let __k1_37 = operator.clone();
            let mut __t0_38 =
                mapping::value_mapping_get(&self.__ERC721__operator_approvals.clone(), &__k0_36);
            let __val = approved.clone();
            mapping::value_mapping_set(&mut __t0_38, &__k1_37, __val.clone());
            mapping::value_mapping_set(&mut self.__ERC721__operator_approvals, &__k0_36, __t0_38);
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
pub struct LotteryExtensionApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for LotteryExtensionApi {
    type Handler = LotteryExtension;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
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
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod90174(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod90174(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod93740(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod93740(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod98186(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod98186(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod98752(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod98752(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod99437(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod99437(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod99715(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod99715(uint256,uint256)")
                .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod99781(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod99781(uint256,uint256)")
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
