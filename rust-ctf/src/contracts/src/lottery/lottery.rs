use crate :: * ; pub use crate :: contracts :: src :: lottery :: lotterycommon :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: src :: interfaces :: ilottery :: * ; use crate :: contracts :: src :: interfaces :: ilotteryextension :: * ; use crate :: contracts :: src :: interfaces :: ilotterystorage :: * ; use crate :: contracts :: src :: interfaces :: ilotterycommon :: * ; use crate :: contracts :: src :: lottery :: lotterystorage :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: erc721 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: access :: ownable :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: ierc721 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: strings :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: extensions :: ierc721metadata :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: utils :: erc721utils :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: introspection :: erc165 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: draft_ierc6093 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: introspection :: ierc165 :: * ;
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
                    (Value::int(256u16, {
                        let __s: &str = "250000";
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
                    .to_u256()
                    .wrapping_mul(
                        (Value::int(
                            256u16,
                            I256::from_raw(
                                (Value::int(256u16, {
                                    let __s: &str = "10";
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
                                }))
                                .to_u256()
                                .wrapping_pow(
                                    (Value::int(256u16, {
                                        let __s: &str = "6";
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
                                    }))
                                    .to_u256(),
                                ),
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
                    (Value::int(256u16, {
                        let __s: &str = "100000";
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
                    .to_u256()
                    .wrapping_mul(
                        (Value::int(
                            256u16,
                            I256::from_raw(
                                (Value::int(256u16, {
                                    let __s: &str = "10";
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
                                }))
                                .to_u256()
                                .wrapping_pow(
                                    (Value::int(256u16, {
                                        let __s: &str = "6";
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
                                    }))
                                    .to_u256(),
                                ),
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
        (|| -> EngineResult<Value> {
            Ok(Value::int(256u16, {
                let __s: &str = "86400";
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
        mut _usdc: Value,
        mut _extension: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut name_ = Value::String("Lottery Ticket".to_string());
        let mut symbol_ = Value::String("LOTTERY".to_string());
        let mut owner_ = ctx.msg_sender();
        let mut initialOwner = ctx.msg_sender();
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
        {
            self.usdc = _usdc.clone();
            self.extension = _extension.clone();
            self.ticket_price = {
                let __l = Value::int(256u16, {
                    let __s: &str = "200000";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __r = {
                    let __l = Value::int(256u16, {
                        let __s: &str = "10";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    });
                    let __r = Value::int(256u16, {
                        let __s: &str = "6";
                        if __s.starts_with('-') {
                            let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                            I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                        } else if let Ok(__v) = __s.parse::<i128>() {
                            I256::try_from(__v).unwrap()
                        } else {
                            let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                            I256::from_raw(__u)
                        }
                    });
                    arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
                };
                arithmetic::mul(ctx, &__l, &__r, 256u16, true)?
            };
        }
        Ok(())
    }
    pub fn deposit_liquidity_61793(
        &mut self,
        ctx: &mut ExecCtx,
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
    pub fn request_withdrawal_61814(
        &mut self,
        ctx: &mut ExecCtx,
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
                    self.pending_withdrawal_amount = amount.clone();
                    self.withdrawal_request_time = ctx.block_timestamp();
                    self.withdrawal_requested = Value::Bool(true);
                }
            }
        }
        Ok(())
    }
    pub fn execute_withdrawal_61861(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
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
                    if !(self.withdrawal_requested.clone()).is_true() {
                        return Err(Revert::error(
                            Value::String("No pending withdrawal".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::ge(
                        &ctx.block_timestamp(),
                        &{
                            let __l = self.withdrawal_request_time.clone();
                            let __r = Value::int(256u16, {
                                let __s: &str = "172800";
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
                    self.pending_withdrawal_amount = Value::int(256u16, {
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
                    });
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
    pub fn add_commitment_61875(
        &mut self,
        ctx: &mut ExecCtx,
        mut commitment: Value,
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
                        let _ = array::value_array_push(&mut self.commitments, commitment.clone());
                        array::sync_push_to_storage(ctx, &self.commitments.clone(), U256::from(4))?;
                        Value::Default
                    };
                }
            }
        }
        Ok(())
    }
    pub fn get_available_tickets_61886(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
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
        }
        Ok(Value::Default)
    }
    pub fn purchase_ticket_61973(
        &mut self,
        ctx: &mut ExecCtx,
        mut userRandom: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut ticketId = Value::uint(256u16, U256::ZERO);
        {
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
                        let __r = Value::int(256u16, {
                            let __s: &str = "172800";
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
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    });
                    __map.insert("redeemed".to_string(), Value::Bool(false));
                    __map.insert("userRandom".to_string(), userRandom.clone());
                    __map.insert("commitment".to_string(), commit.clone());
                    __map.insert("revealed".to_string(), Value::Bool(false));
                    __map.insert(
                        "randomComponent".to_string(),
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
                        }),
                    );
                    __map.insert("revealDeadline".to_string(), {
                        let __l = ctx.block_timestamp();
                        let __r = Value::int(256u16, {
                            let __s: &str = "86400";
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
        }
        Ok(ticketId)
    }
    pub fn reveal_random_62054(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut reveal: Value,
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
                            let __r = Value::int(256u16, {
                                let __s: &str = "1";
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
    pub fn pending_max_winnings_62098(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut count: Value = Value::int(256u16, {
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
            });
            {
                let mut i: Value = Value::int(256u16, {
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
                });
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
                                    !((mapping::value_mapping_get(
                                        &self.tickets.clone(),
                                        &i.clone(),
                                    ))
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
        }
        Ok(Value::Default)
    }
    pub fn solve_mulmod15053_62113(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "15053184396576981639254393052090194707529370822995732413175600909352185668099" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "15053";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod18015_62128(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "18015083707315377366386617667408323019692147139636184166961620636644408328883" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "18015";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod19248_62143(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "19248672707204134002532839657668288555722468284754079619119340491107327203947" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "19248";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod25536_62158(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "25536909217330731796830263634676355491176839850034307445657601320598431696689" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "25536";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod28111_62173(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "28111362664671187815107537437503715494835165531990605995671602340143059685823" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "28111";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod30726_62188(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "30726355382707936275158671604764717390329907807290863816954081244497768295469" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "30726";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod34651_62203(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "34651172457072978507050389974357124014488083862473038749658799685494001483587" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "34651";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod38257_62218(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "38257417809064525743385177813705799558086019504046675232597061625325111810171" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "38257";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod44864_62233(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "44864632277203371877548277288308797146590864564889897347688316905146021819179" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "44864";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod48351_62248(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "48351321442395152077996035591156717911360174407399189474636996744634994366557" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "48351";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod53568_62263(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "53568219114564968718401873441861931652184502697476817256618022947837164575833" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "53568";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod53604_62278(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "53604019928014247301010910030865761837892941538316469536883387171651321826793" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "53604";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod61073_62293(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "61073095403069075192064711994132694414056334683451317131380479344791378338351" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "61073";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod63592_62308(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "63592827360157875441734096610201246971746341225486158545336278752407376823929" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "63592";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod68324_62323(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "68324181304799324838028441827568133937820050312036682824696889003478753106647" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "68324";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod69175_62338(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "69175372045450660633961293953459723804233272246192202736787510099483938456431" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "69175";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod72570_62353(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "72570674747514649608192508836126313178997610685331027552963331749924040564499" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "72570";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod74676_62368(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "74676780033980485437913401077427820332718269893003639296010131219123137164597" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "74676";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod77566_62383(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "77566085771813559625883452425800839196792277040599469408400724605061102036037" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "77566";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod79137_62398(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "79137722691301624362420433186352982489351162037939303837145699508857071777661" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "79137";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod79579_62413(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "79579108496903459265479922692279806648277046090785083562348090059784405405489" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "79579";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod81474_62428(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "81474084751452449365045324284636077866469298087684194730184885755796705956347" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "81474";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod82984_62443(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "82984919735294537293675038257445392694742561535707617932572042631574192853603" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "82984";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn solve_mulmod85887_62458(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = ticketId.clone();
                let __arg_1 = x.clone();
                let __arg_2 = Value::int(256u16, {
                    let __s : & str = "8588704602072243264737818299133327525219682856935796903013663385781211987541" ;
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                let __arg_3 = Value::int(256u16, {
                    let __s: &str = "85887";
                    if __s.starts_with('-') {
                        let __abs = U256::from_str_radix(&__s[1..], 10).unwrap_or(U256::ZERO);
                        I256::from_raw(U256::ZERO.wrapping_sub(__abs))
                    } else if let Ok(__v) = __s.parse::<i128>() {
                        I256::try_from(__v).unwrap()
                    } else {
                        let __u = U256::from_str_radix(__s, 10).unwrap_or(U256::ZERO);
                        I256::from_raw(__u)
                    }
                });
                self._solve_mulmod_internal_62684(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn __fallback(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if !(comparison::ne(
                &cast::uint_to_address(&(self.extension.clone()))?,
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
                    Value::String("Extension not set".to_string()).to_string_val(),
                ));
            };
            let __tup_44 = {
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
            let mut success = __tup_44.tuple_get(0usize);
            let mut returnData = __tup_44.tuple_get(1usize);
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
                        let __new_fp = __ptr
                            + U256::from(32u64)
                            + U256::from((__bytes_data.len() + 31) / 32 * 32);
                        yul_ops::mstore(&mut __mem, U256::from(0x40u64), __new_fp);
                        Value::uint(256u16, __ptr)
                    }
                };
                {
                    let mut size: U256 = {
                        let __yul_arg_0 = returnData.to_u256();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    };
                    let mut ptr: U256 = yul_ops::add(
                        returnData.to_u256(),
                        U256::from_str_radix("20", 16).unwrap(),
                    );
                    {
                        let __sw_46 = success.to_u256();
                        if __sw_46 == U256::from_str_radix("0", 10).unwrap_or(U256::ZERO) {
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
                                    let _ =
                                        yul_ops::yul_return(&mut __mem, __yul_arg_0, __yul_arg_1);
                                    ctx.mem = __mem;
                                    return Ok(());
                                }
                            };
                        }
                    }
                }
                ctx.mem = __mem;
            }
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
    pub fn get_base_prize_62554(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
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
                        let __l = Value::int(256u16, {
                            let __s: &str = "10";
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
                        let __r = Value::int(256u16, {
                            let __s: &str = "6";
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
                        arithmetic::exp(ctx, &__l, &__r, 256u16, true)?
                    };
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                }
            } else {
                Value::int(256u16, {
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
                })
            };
            let mut prize: Value = {
                let __l = basePrize.clone();
                let __r = skillBonus.clone();
                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
            };
            if (comparison::gt(
                &skillBonus.clone(),
                &Value::int(256u16, {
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
                }),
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
                self._burn_42968(ctx, __arg_0)?
            };
        }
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
    pub fn supports_interface_42371(
        &mut self,
        ctx: &mut ExecCtx,
        mut interfaceId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
                    || (self.__ERC165_supports_interface_46643(ctx, interfaceId.clone())?)
                        .is_true(),
            ));
        }
        Ok(Value::Default)
    }
    pub fn balance_of_42399(&mut self, ctx: &mut ExecCtx, mut owner: Value) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::eq(
                &owner.clone(),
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
                return Err(abi::encode_custom_error(
                    "ERC721InvalidOwner",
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
            return Ok(mapping::value_mapping_get(
                &self.__ERC721__balances.clone(),
                &owner.clone(),
            ));
        }
        Ok(Value::Default)
    }
    pub fn owner_of_42412(&mut self, ctx: &mut ExecCtx, mut tokenId: Value) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = tokenId.clone();
                self._require_owned_43241(ctx, __arg_0)?
            });
        }
        Ok(Value::Default)
    }
    pub fn name_42421(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(self.__ERC721__name.clone());
        }
        Ok(Value::Default)
    }
    pub fn symbol_42430(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(self.__ERC721__symbol.clone());
        }
        Ok(Value::Default)
    }
    pub fn token_uri_42466(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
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
                    &Value::int(256u16, {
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
                    }),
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
        }
        Ok(Value::Default)
    }
    pub fn _base_uri_42475(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(Value::String("".to_string()));
        }
        Ok(Value::Default)
    }
    pub fn approve_42491(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = { self._msg_sender_44295(ctx)? };
                self._approve_43094(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn get_approved_42508(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = tokenId.clone();
                self._require_owned_43241(ctx, __arg_0)?
            };
            return Ok({
                let __arg_0 = tokenId.clone();
                self._get_approved_42661(ctx, __arg_0)?
            });
        }
        Ok(Value::Default)
    }
    pub fn set_approval_for_all_42524(
        &mut self,
        ctx: &mut ExecCtx,
        mut operator: Value,
        mut approved: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = { self._msg_sender_44295(ctx)? };
                let __arg_1 = operator.clone();
                let __arg_2 = approved.clone();
                self._set_approval_for_all_43212(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn is_approved_for_all_42541(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut operator: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(mapping::value_mapping_get(
                &mapping::value_mapping_get(
                    &self.__ERC721__operator_approvals.clone(),
                    &owner.clone(),
                ),
                &operator.clone(),
            ));
        }
        Ok(Value::Default)
    }
    pub fn transfer_from_42587(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::eq(
                &to.clone(),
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
                return Err(abi::encode_custom_error(
                    "ERC721InvalidReceiver",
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
            let mut previousOwner: Value = {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = { self._msg_sender_44295(ctx)? };
                self._update_42840(ctx, __arg_0, __arg_1, __arg_2)?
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
    pub fn safe_transfer_from_42605(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = tokenId.clone();
                let __arg_3 = Value::String("".to_string());
                self.safe_transfer_from_42635(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn safe_transfer_from_42635(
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
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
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
        }
        Ok(())
    }
    pub fn _owner_of_42648(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(mapping::value_mapping_get(
                &self.__ERC721__owners.clone(),
                &tokenId.clone(),
            ));
        }
        Ok(Value::Default)
    }
    pub fn _get_approved_42661(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(mapping::value_mapping_get(
                &self.__ERC721__token_approvals.clone(),
                &tokenId.clone(),
            ));
        }
        Ok(Value::Default)
    }
    pub fn _is_authorized_42697(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(Value::Bool(
                (comparison::ne(
                    &spender.clone(),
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
        }
        Ok(Value::Default)
    }
    pub fn _check_authorized_42734(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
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
                if (comparison::eq(
                    &owner.clone(),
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
    pub fn _increase_balance_42750(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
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
            }
        }
        Ok(())
    }
    pub fn _update_42840(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
        mut auth: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut from: Value = {
                let __arg_0 = tokenId.clone();
                self._owner_of_42648(ctx, __arg_0)?
            };
            if (comparison::ne(
                &auth.clone(),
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
                    let __arg_0 = from.clone();
                    let __arg_1 = auth.clone();
                    let __arg_2 = tokenId.clone();
                    self._check_authorized_42734(ctx, __arg_0, __arg_1, __arg_2)?
                };
            }
            if (comparison::ne(
                &from.clone(),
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
                    let __arg_1 = tokenId.clone();
                    let __arg_2 = cast::uint_to_address(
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
                    let __arg_3 = Value::Bool(false);
                    self._approve_43160(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                };
                {
                    let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                    {
                        let __val = {
                            let __lhs = mapping::value_mapping_get(
                                &self.__ERC721__balances.clone(),
                                &from.clone(),
                            );
                            let __rhs = Value::int(256u16, {
                                let __s: &str = "1";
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
                            arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                        };
                        mapping::value_mapping_set(
                            &mut self.__ERC721__balances,
                            &from.clone(),
                            __val.clone(),
                        );
                    };
                }
            }
            if (comparison::ne(
                &to.clone(),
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
                    let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                    {
                        let __val = {
                            let __lhs = mapping::value_mapping_get(
                                &self.__ERC721__balances.clone(),
                                &to.clone(),
                            );
                            let __rhs = Value::int(256u16, {
                                let __s: &str = "1";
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
                            arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                        };
                        mapping::value_mapping_set(
                            &mut self.__ERC721__balances,
                            &to.clone(),
                            __val.clone(),
                        );
                    };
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
            {
                let __emit_arg_0 = from.clone();
                let __emit_arg_1 = to.clone();
                let __emit_arg_2 = tokenId.clone();
                self.emit_transfer_43258(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
            }
            return Ok(from.clone());
        }
        Ok(Value::Default)
    }
    pub fn _mint_42890(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::eq(
                &to.clone(),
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
                return Err(abi::encode_custom_error(
                    "ERC721InvalidReceiver",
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
            let mut previousOwner: Value = {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = cast::uint_to_address(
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
                )?;
                self._update_42840(ctx, __arg_0, __arg_1, __arg_2)?
            };
            if (comparison::ne(
                &previousOwner.clone(),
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
                return Err(abi::encode_custom_error(
                    "ERC721InvalidSender",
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
        }
        Ok(())
    }
    pub fn _safe_mint_42905(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = Value::String("".to_string());
                self._safe_mint_42935(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _safe_mint_42935(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                self._mint_42890(ctx, __arg_0, __arg_1)?
            };
            {
                let __arg_0 = { self._msg_sender_44295(ctx)? };
                let __arg_1 = cast::uint_to_address(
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
                )?;
                let __arg_2 = to.clone();
                let __arg_3 = tokenId.clone();
                let __arg_4 = data.clone();
                ERC721Utils::check_on_erc721_received_43481(
                    ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4,
                )?
            };
        }
        Ok(())
    }
    pub fn _burn_42968(&mut self, ctx: &mut ExecCtx, mut tokenId: Value) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut previousOwner: Value = {
                let __arg_0 = cast::uint_to_address(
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
                )?;
                let __arg_1 = tokenId.clone();
                let __arg_2 = cast::uint_to_address(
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
                )?;
                self._update_42840(ctx, __arg_0, __arg_1, __arg_2)?
            };
            if (comparison::eq(
                &previousOwner.clone(),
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
                return Err(abi::encode_custom_error(
                    "ERC721NonexistentToken",
                    &[tokenId.clone()],
                ));
            }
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
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::eq(
                &to.clone(),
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
                return Err(abi::encode_custom_error(
                    "ERC721InvalidReceiver",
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
            let mut previousOwner: Value = {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = cast::uint_to_address(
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
                )?;
                self._update_42840(ctx, __arg_0, __arg_1, __arg_2)?
            };
            if (comparison::eq(
                &previousOwner.clone(),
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
    pub fn _safe_transfer_43046(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = tokenId.clone();
                let __arg_3 = Value::String("".to_string());
                self._safe_transfer_43076(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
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
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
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
        }
        Ok(())
    }
    pub fn _approve_43094(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
        mut auth: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = auth.clone();
                let __arg_3 = Value::Bool(true);
                self._approve_43160(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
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
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (Value::Bool(
                (emitEvent.clone()).is_true()
                    || (comparison::ne(
                        &auth.clone(),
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
                    .is_true(),
            ))
            .is_true()
            {
                let mut owner: Value = {
                    let __arg_0 = tokenId.clone();
                    self._require_owned_43241(ctx, __arg_0)?
                };
                if (Value::Bool(
                    (Value::Bool(
                        (comparison::ne(
                            &auth.clone(),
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
                    return Err(abi::encode_custom_error(
                        "ERC721InvalidApprover",
                        &[auth.clone()],
                    ));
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
        }
        Ok(())
    }
    pub fn _set_approval_for_all_43212(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut operator: Value,
        mut approved: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::eq(
                &owner.clone(),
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
                return Err(abi::encode_custom_error(
                    "ERC721InvalidApprover",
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
            if (comparison::eq(
                &operator.clone(),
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
                return Err(abi::encode_custom_error(
                    "ERC721InvalidOperator",
                    &[operator.clone()],
                ));
            }
            {
                let __k0_47 = owner.clone();
                let __k1_48 = operator.clone();
                let mut __t0_49 = mapping::value_mapping_get(
                    &self.__ERC721__operator_approvals.clone(),
                    &__k0_47,
                );
                let __val = approved.clone();
                mapping::value_mapping_set(&mut __t0_49, &__k1_48, __val.clone());
                mapping::value_mapping_set(
                    &mut self.__ERC721__operator_approvals,
                    &__k0_47,
                    __t0_49,
                );
            };
            {
                let __emit_arg_0 = owner.clone();
                let __emit_arg_1 = operator.clone();
                let __emit_arg_2 = approved.clone();
                self.emit_approval_for_all_43276(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
            }
        }
        Ok(())
    }
    pub fn _require_owned_43241(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut owner: Value = {
                let __arg_0 = tokenId.clone();
                self._owner_of_42648(ctx, __arg_0)?
            };
            if (comparison::eq(
                &owner.clone(),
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
                return Err(abi::encode_custom_error(
                    "ERC721NonexistentToken",
                    &[tokenId.clone()],
                ));
            }
            return Ok(owner.clone());
        }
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
    pub fn usdc_65280(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_usdc());
        Ok(Value::Default)
    }
    pub fn ticket_price_65285(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_ticket_price());
        Ok(Value::Default)
    }
    pub fn max_random_65290(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_max_random());
        Ok(Value::Default)
    }
    pub fn max_skill_65295(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_max_skill());
        Ok(Value::Default)
    }
    pub fn max_winning_65300(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_max_winning());
        Ok(Value::Default)
    }
    pub fn redeem_delay_65305(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_redeem_delay());
        Ok(Value::Default)
    }
    pub fn tickets_65328(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
    pub fn next_ticket_id_65333(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_next_ticket_id());
        Ok(Value::Default)
    }
    pub fn commitments_65340(
        &mut self,
        ctx: &mut ExecCtx,
        mut index: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_commitments(index));
        Ok(Value::Default)
    }
    pub fn next_commit_index_65345(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_next_commit_index());
        Ok(Value::Default)
    }
    pub fn liquidity_65350(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_liquidity());
        Ok(Value::Default)
    }
    pub fn pending_withdrawal_amount_65355(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_pending_withdrawal_amount());
        Ok(Value::Default)
    }
    pub fn withdrawal_request_time_65360(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_withdrawal_request_time());
        Ok(Value::Default)
    }
    pub fn withdrawal_requested_65365(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
        array::value_array_get(
            &self.commitments.clone(),
            &__key0,
            &mut sol_sym_engine::memory::Memory::default(),
        )
        .unwrap_or(Value::Default)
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
            self.__fallback(ctx)?;
            return Ok(vec![]);
        }
        if __calldata.len() < 4 {
            self.__fallback(ctx)?;
            return Ok(vec![]);
        }
        let __selector = [__calldata[0], __calldata[1], __calldata[2], __calldata[3]];
        let __params = &__calldata[4..];
        match __selector {
            [118u8, 213u8, 142u8, 26u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.deposit_liquidity_61793(ctx, __p0)?;
                Ok(vec![])
            }
            [158u8, 230u8, 121u8, 232u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.request_withdrawal_61814(ctx, __p0)?;
                Ok(vec![])
            }
            [250u8, 69u8, 170u8, 0u8] => {
                self.execute_withdrawal_61861(ctx)?;
                Ok(vec![])
            }
            [159u8, 122u8, 209u8, 209u8] => {
                let __types = vec![abi::AbiType::FixedBytes(32u8)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.add_commitment_61875(ctx, __p0)?;
                Ok(vec![])
            }
            [90u8, 138u8, 202u8, 204u8] => {
                let __result = self.get_available_tickets_61886(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [166u8, 176u8, 27u8, 69u8] => {
                let __types = vec![abi::AbiType::String];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.purchase_ticket_61973(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [182u8, 138u8, 35u8, 16u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::String];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.reveal_random_62054(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [210u8, 92u8, 81u8, 44u8] => {
                let __result = self.pending_max_winnings_62098(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [31u8, 156u8, 159u8, 46u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod15053_62113(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [232u8, 154u8, 108u8, 79u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod18015_62128(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [125u8, 66u8, 51u8, 71u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod19248_62143(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [186u8, 49u8, 147u8, 191u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod25536_62158(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [82u8, 162u8, 32u8, 85u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod28111_62173(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [172u8, 243u8, 63u8, 253u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod30726_62188(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [37u8, 182u8, 181u8, 94u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod34651_62203(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [183u8, 62u8, 128u8, 209u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod38257_62218(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [92u8, 89u8, 123u8, 185u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod44864_62233(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [43u8, 70u8, 44u8, 173u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod48351_62248(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [13u8, 181u8, 21u8, 241u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod53568_62263(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [200u8, 194u8, 59u8, 228u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod53604_62278(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [32u8, 200u8, 103u8, 158u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod61073_62293(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [95u8, 196u8, 235u8, 41u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod63592_62308(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [236u8, 201u8, 78u8, 67u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod68324_62323(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [142u8, 35u8, 184u8, 116u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod69175_62338(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [70u8, 149u8, 184u8, 63u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod72570_62353(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [65u8, 26u8, 212u8, 215u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod74676_62368(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [42u8, 224u8, 210u8, 39u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod77566_62383(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [255u8, 236u8, 54u8, 184u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod79137_62398(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [203u8, 130u8, 63u8, 19u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod79579_62413(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [210u8, 128u8, 1u8, 81u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod81474_62428(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [5u8, 227u8, 75u8, 160u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod82984_62443(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [158u8, 70u8, 101u8, 55u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.solve_mulmod85887_62458(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [103u8, 199u8, 226u8, 37u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.get_base_prize_62554(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [1u8, 255u8, 201u8, 167u8] => {
                let __types = vec![abi::AbiType::FixedBytes(4u8)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.supports_interface_42371(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [112u8, 160u8, 130u8, 49u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.balance_of_42399(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [99u8, 82u8, 33u8, 30u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.owner_of_42412(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [6u8, 253u8, 222u8, 3u8] => {
                let __result = self.name_42421(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [149u8, 216u8, 155u8, 65u8] => {
                let __result = self.symbol_42430(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [200u8, 123u8, 86u8, 221u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.token_uri_42466(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [9u8, 94u8, 167u8, 179u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.approve_42491(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [8u8, 24u8, 18u8, 252u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.get_approved_42508(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [162u8, 44u8, 180u8, 101u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Bool];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.set_approval_for_all_42524(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [233u8, 133u8, 233u8, 197u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.is_approved_for_all_42541(ctx, __p0, __p1)?;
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
                self.transfer_from_42587(ctx, __p0, __p1, __p2)?;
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
                self.safe_transfer_from_42605(ctx, __p0, __p1, __p2)?;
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
                self.safe_transfer_from_42635(ctx, __p0, __p1, __p2, __p3)?;
                Ok(vec![])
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
            _ => {
                self.__fallback(ctx)?;
                Ok(vec![])
            }
        }
    }
}
impl calls::CallHandler for Lottery {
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
impl recon_transpile::dsl::Constructable for Lottery {
    fn construct(&mut self, ctx: &mut ExecCtx, args: Vec<Value>) -> EngineResult<()> {
        self.__constructor(ctx, args[0].clone(), args[1].clone())
    }
}
impl Default for Lottery {
    fn default() -> Self {
        Self::new()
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
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn request_withdrawal(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "requestWithdrawal(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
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
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn reveal_random(
        &self,
        p0: U256,
        p1: String,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "revealRandom(uint256,string)").args(
                vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ],
            );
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
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod18015(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod18015(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod19248(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod19248(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod25536(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod25536(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod28111(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod28111(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod30726(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod30726(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod34651(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod34651(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod38257(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod38257(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod44864(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod44864(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod48351(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod48351(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod53568(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod53568(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod53604(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod53604(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod61073(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod61073(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod63592(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod63592(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod68324(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod68324(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod69175(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod69175(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod72570(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod72570(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod74676(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod74676(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod77566(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod77566(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod79137(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod79137(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod79579(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod79579(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod81474(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod81474(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod82984(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod82984(uint256,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn solve_mulmod85887(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "solveMulmod85887(uint256,uint256)")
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
    pub fn balance_of(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "balanceOf(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn owner_of(
        &self,
        p0: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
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
    pub fn approve(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "approve(address,uint256)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_approved(
        &self,
        p0: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getApproved(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn set_approval_for_all(
        &self,
        p0: alloy_primitives::Address,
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
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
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
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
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
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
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
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
            sol_sym_engine::value::IntoValue::into_value(p3),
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
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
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
