use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: erc4626 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: access :: ownable :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: reentrancyguard :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: math :: math :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: utils :: safeerc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ; pub use crate :: contracts :: src :: interfaces :: iinvestmentvault :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: ierc4626 :: * ; use crate :: contracts :: src :: interfaces :: iidlemarket :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: erc20 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: draft_ierc6093 :: * ;
pub mod PendingChange {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("value".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("validAt".to_string(), Value::uint(256u16, U256::ZERO));
        Value::Struct(map)
    }
    pub fn new(value: impl IntoValue, valid_at: impl IntoValue) -> Value {
        let mut map = IndexMap::new();
        map.insert("value".to_string(), IntoValue::into_value(value));
        map.insert("validAt".to_string(), IntoValue::into_value(valid_at));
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
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("value".to_string(), values[0usize].clone());
            map.insert("validAt".to_string(), values[1usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["value", "validAt"];
}
pub mod MarketInfo {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("cap".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("enabled".to_string(), Value::Bool(false));
        map.insert(
            "pendingRemovalTimestamp".to_string(),
            Value::uint(256u16, U256::ZERO),
        );
        Value::Struct(map)
    }
    pub fn new(
        cap: impl IntoValue,
        enabled: impl IntoValue,
        pending_removal_timestamp: impl IntoValue,
    ) -> Value {
        let mut map = IndexMap::new();
        map.insert("cap".to_string(), IntoValue::into_value(cap));
        map.insert("enabled".to_string(), IntoValue::into_value(enabled));
        map.insert(
            "pendingRemovalTimestamp".to_string(),
            IntoValue::into_value(pending_removal_timestamp),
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
                sol_sym_engine::abi::AbiType::Bool,
                sol_sym_engine::abi::AbiType::Uint(256u16),
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("cap".to_string(), values[0usize].clone());
            map.insert("enabled".to_string(), values[1usize].clone());
            map.insert(
                "pendingRemovalTimestamp".to_string(),
                values[2usize].clone(),
            );
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["cap", "enabled", "pendingRemovalTimestamp"];
}
pub mod MarketAllocation {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("market".to_string(), Value::Default);
        map.insert("assets".to_string(), Value::uint(256u16, U256::ZERO));
        Value::Struct(map)
    }
    pub fn new(market: impl IntoValue, assets: impl IntoValue) -> Value {
        let mut map = IndexMap::new();
        map.insert("market".to_string(), IntoValue::into_value(market));
        map.insert("assets".to_string(), IntoValue::into_value(assets));
        Value::Struct(map)
    }
    #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
    #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
    pub struct Returns(pub Value);
    impl sol_sym_engine::value::AbiReturn for Returns {
        fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
            vec![
                sol_sym_engine::abi::AbiType::Uint(256),
                sol_sym_engine::abi::AbiType::Uint(256u16),
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("market".to_string(), values[0usize].clone());
            map.insert("assets".to_string(), values[1usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["market", "assets"];
}
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct InvestmentVault {
    pub __ERC20__balances: Value,
    pub __ERC20__allowances: Value,
    pub __ERC20__total_supply: Value,
    pub __ERC20__name: Value,
    pub __ERC20__symbol: Value,
    pub __ERC4626__asset: Value,
    pub __ERC4626__underlying_decimals: Value,
    pub __Ownable__owner: Value,
    pub __ReentrancyGuard__status: Value,
    pub dec_offset: Value,
    pub delay: Value,
    pub pending_delay: Value,
    pub markets: Value,
    pub market_info: Value,
    pub pending_market_addition: Value,
    pub pending_market_limit: Value,
    pub idle_market: Value,
}
impl InvestmentVault {
    pub fn new() -> Self {
        Self {
            __ERC20__balances: mapping::value_mapping_default(),
            __ERC20__allowances: mapping::value_mapping_default(),
            __ERC20__total_supply: Value::uint(256u16, U256::ZERO),
            __ERC20__name: Value::String(String::new()),
            __ERC20__symbol: Value::String(String::new()),
            __ERC4626__asset: Value::Default,
            __ERC4626__underlying_decimals: Value::uint(8u16, U256::ZERO),
            __Ownable__owner: Value::Address(Address::ZERO),
            __ReentrancyGuard__status: Value::uint(256u16, U256::ZERO),
            dec_offset: Value::uint(8u16, U256::ZERO),
            delay: Value::uint(256u16, U256::ZERO),
            pending_delay: Value::Default,
            markets: Value::Array(Vec::new()),
            market_info: mapping::value_mapping_default(),
            pending_market_addition: mapping::value_mapping_default(),
            pending_market_limit: mapping::value_mapping_default(),
            idle_market: Value::Default,
        }
    }
    pub fn WAD() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::uint(
                256u16,
                U256::from_str_radix("1000000000000000000", 10).unwrap_or(U256::ZERO),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn MIN_DELAY() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::uint(
                256u16,
                U256::from_str_radix("86400", 10).unwrap_or(U256::ZERO),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn MAX_DELAY() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::uint(
                256u16,
                U256::from_str_radix("2592000", 10).unwrap_or(U256::ZERO),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn NOT_ENTERED() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::uint(
                256u16,
                U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn ENTERED() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::uint(
                256u16,
                U256::from_str_radix("2", 10).unwrap_or(U256::ZERO),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut _owner: Value,
        mut _initialDelay: Value,
        mut _asset: Value,
        mut _name: Value,
        mut _symbol: Value,
        mut _idleMarket: Value,
    ) -> EngineResult<()> {
        {
            let mut name_ = _name.clone();
            let mut symbol_ = _symbol.clone();
            {
                self.__ERC20__name = name_.clone();
                self.__ERC20__symbol = symbol_.clone();
            }
        }
        {
            let mut asset_ = _asset.clone();
            {
                let __tup_15 = {
                    let __arg_0 = asset_.clone();
                    self.__ERC4626__try_get_asset_decimals_41105(ctx, __arg_0)?
                };
                let mut success = __tup_15.tuple_get(0usize);
                let mut assetDecimals = __tup_15.tuple_get(1usize);
                self.__ERC4626__underlying_decimals = if (success.clone()).is_true() {
                    assetDecimals.clone()
                } else {
                    Value::uint(256u16, U256::from_str_radix("18", 10).unwrap_or(U256::ZERO))
                };
                self.__ERC4626__asset = asset_.clone();
            }
        }
        {
            let mut initialOwner = _owner.clone();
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
            {
                self.__ReentrancyGuard__status = ReentrancyGuard::NOT_ENTERED();
            }
        }
        {
            if !(comparison::ne(
                &cast::uint_to_address(&(_asset.clone()))?,
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Zero asset address".to_string()).to_string_val(),
                ));
            };
            if !(comparison::ne(
                &cast::uint_to_address(&(_idleMarket.clone()))?,
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Zero idleMarket address".to_string()).to_string_val(),
                ));
            };
            if !(comparison::eq(
                &{
                    let __target = (_idleMarket.clone()).to_address();
                    let __calldata =
                        abi::abi_encode_with_selector(abi::function_selector("asset()"), &[]);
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
                            vec![abi::parse_abi_type("address").unwrap_or(abi::AbiType::Uint(256))];
                        let __vals =
                            abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                        __vals.into_iter().next().unwrap_or(Value::Default)
                    }
                },
                &cast::uint_to_address(&(_asset.clone()))?,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("IdleMarket asset mismatch".to_string()).to_string_val(),
                ));
            };
            let mut assetDecimals: Value = {
                let __target = (cast::uint_to_address(&(_asset.clone()))?).to_address();
                let __calldata =
                    abi::abi_encode_with_selector(abi::function_selector("decimals()"), &[]);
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
                        vec![abi::parse_abi_type("uint8").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            };
            self.dec_offset = if (comparison::gt(
                &Value::uint(256u16, U256::from_str_radix("18", 10).unwrap_or(U256::ZERO)),
                &assetDecimals.clone(),
                false,
            ))
            .is_true()
            {
                cast::cast_uint(
                    &({
                        let __l = Value::uint(
                            256u16,
                            U256::from_str_radix("18", 10).unwrap_or(U256::ZERO),
                        );
                        let __r = assetDecimals.clone();
                        arithmetic::sub(ctx, &__l, &__r, 8u16, false)?
                    }),
                    8u16,
                )?
            } else {
                Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))
            };
            if !(Value::Bool(
                (comparison::ge(&_initialDelay.clone(), &Self::MIN_DELAY(), false)).is_true()
                    && (comparison::le(&_initialDelay.clone(), &Self::MAX_DELAY(), false))
                        .is_true(),
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Delay out of bounds".to_string()).to_string_val(),
                ));
            };
            self.delay = _initialDelay.clone();
            self.idle_market = _idleMarket.clone();
            {
                let _ = array::value_array_push(
                    &mut self.markets,
                    cast::uint_to_address(&(_idleMarket.clone()))?,
                );
                Value::Default
            };
            {
                let __val = {
                    let mut __map = IndexMap::new();
                    __map.insert("cap".to_string(), Value::uint(256, U256::MAX));
                    __map.insert("enabled".to_string(), Value::Bool(true));
                    __map.insert(
                        "pendingRemovalTimestamp".to_string(),
                        Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    );
                    Value::Struct(__map)
                };
                mapping::value_mapping_set(
                    &mut self.market_info,
                    &cast::uint_to_address(&(_idleMarket.clone()))?,
                    __val.clone(),
                );
            };
            {
                let __arg_0 = _asset.clone();
                let __arg_1 = cast::uint_to_address(&(_idleMarket.clone()))?;
                let __arg_2 = Value::uint(256, U256::MAX);
                SafeERC20::force_approve_41918(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn get_markets_54883(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.markets.clone());
        }
    }
    pub fn submit_market_addition_54971(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
        mut cap: Value,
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
                    if !(comparison::ne(
                        &cast::uint_to_address(&(market.clone()))?,
                        &cast::uint_to_address(
                            &(Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            )),
                        )?,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Zero market address".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::ne(
                        &cast::uint_to_address(&(market.clone()))?,
                        &cast::uint_to_address(&(self.idle_market.clone()))?,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Cannot add IdleMarket".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::eq(
                        &{
                            let __target = (market.clone()).to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("asset()"),
                                &[],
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
                                let __types = vec![abi::parse_abi_type("address")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                                let __vals = abi::abi_decode(&__result.return_data, &__types)
                                    .unwrap_or_default();
                                __vals.into_iter().next().unwrap_or(Value::Default)
                            }
                        },
                        &{ self.asset_41132(ctx)? },
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Inconsistent asset".to_string()).to_string_val(),
                        ));
                    };
                    if !(Value::Bool(
                        !((mapping::value_mapping_get(&self.market_info.clone(), &market.clone()))
                            .get_field("enabled"))
                        .is_true(),
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Market already enabled".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::eq(
                        &(mapping::value_mapping_get(
                            &self.pending_market_addition.clone(),
                            &market.clone(),
                        ))
                        .get_field("validAt"),
                        &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Already pending".to_string()).to_string_val(),
                        ));
                    };
                    {
                        let __val = {
                            let mut __map = IndexMap::new();
                            __map.insert("value".to_string(), cap.clone());
                            __map.insert("validAt".to_string(), {
                                let __l = ctx.block_timestamp();
                                let __r = self.delay.clone();
                                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                            });
                            Value::Struct(__map)
                        };
                        mapping::value_mapping_set(
                            &mut self.pending_market_addition,
                            &market.clone(),
                            __val.clone(),
                        );
                    };
                    self.emit_market_addition_submitted_62523(
                        ctx,
                        &market.clone(),
                        &cap.clone(),
                        &{
                            let __l = ctx.block_timestamp();
                            let __r = self.delay.clone();
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        },
                    );
                }
            }
        }
        Ok(())
    }
    pub fn accept_market_addition_55096(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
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
                    {
                        {
                            self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                        };
                        #[allow(unreachable_code)]
                        let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                            {
                                let mut pending: Value = mapping::value_mapping_get(
                                    &self.pending_market_addition.clone(),
                                    &market.clone(),
                                );
                                if !(comparison::ne(
                                    &(pending.clone()).get_field("validAt"),
                                    &Value::uint(
                                        256u16,
                                        U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                    ),
                                ))
                                .is_true()
                                {
                                    return Err(Revert::error(
                                        Value::String("No pending addition".to_string())
                                            .to_string_val(),
                                    ));
                                };
                                if !(comparison::ge(
                                    &ctx.block_timestamp(),
                                    &(pending.clone()).get_field("validAt"),
                                    false,
                                ))
                                .is_true()
                                {
                                    return Err(Revert::error(
                                        Value::String("Delay not elapsed".to_string())
                                            .to_string_val(),
                                    ));
                                };
                                {
                                    let __val = {
                                        let mut __map = IndexMap::new();
                                        __map.insert(
                                            "cap".to_string(),
                                            (pending.clone()).get_field("value"),
                                        );
                                        __map.insert("enabled".to_string(), Value::Bool(true));
                                        __map.insert(
                                            "pendingRemovalTimestamp".to_string(),
                                            Value::uint(
                                                256u16,
                                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                            ),
                                        );
                                        Value::Struct(__map)
                                    };
                                    mapping::value_mapping_set(
                                        &mut self.market_info,
                                        &market.clone(),
                                        __val.clone(),
                                    );
                                };
                                let mut len: Value = match &self.markets.clone() {
                                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                                    _ => Value::uint(256, U256::ZERO),
                                };
                                if !(Value::Bool(
                                    (comparison::gt(
                                        &len.clone(),
                                        &Value::uint(
                                            256u16,
                                            U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                        ),
                                        false,
                                    ))
                                    .is_true()
                                        && (comparison::eq(
                                            &cast::uint_to_address(
                                                &(array::value_array_get(
                                                    &self.markets.clone(),
                                                    &{
                                                        let __l = len.clone();
                                                        let __r = Value::uint(
                                                            256u16,
                                                            U256::from_str_radix("1", 10)
                                                                .unwrap_or(U256::ZERO),
                                                        );
                                                        arithmetic::sub(
                                                            ctx, &__l, &__r, 256u16, false,
                                                        )?
                                                    },
                                                )?),
                                            )?,
                                            &cast::uint_to_address(&(self.idle_market.clone()))?,
                                        ))
                                        .is_true(),
                                ))
                                .is_true()
                                {
                                    return Err(Revert::error(
                                        Value::String("IdleMarket not last".to_string())
                                            .to_string_val(),
                                    ));
                                };
                                {
                                    let _ =
                                        array::value_array_push(&mut self.markets, market.clone());
                                    Value::Default
                                };
                                {
                                    let __val = market.clone();
                                    array::value_array_set(
                                        &mut self.markets,
                                        &{
                                            let __l = len.clone();
                                            let __r = Value::uint(
                                                256u16,
                                                U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                                            );
                                            arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                        },
                                        __val.clone(),
                                    )?;
                                };
                                {
                                    let __val = cast::uint_to_address(&(self.idle_market.clone()))?;
                                    array::value_array_set(
                                        &mut self.markets,
                                        &len.clone(),
                                        __val.clone(),
                                    )?;
                                };
                                {
                                    let __arg_0 = { self.asset_41132(ctx)? };
                                    let __arg_1 = cast::uint_to_address(&(market.clone()))?;
                                    let __arg_2 = Value::uint(256, U256::MAX);
                                    SafeERC20::force_approve_41918(ctx, __arg_0, __arg_1, __arg_2)?
                                };
                                {
                                    {
                                        let __val = Value::Tuple(Vec::new());
                                        mapping::value_mapping_set(
                                            &mut self.pending_market_addition,
                                            &market.clone(),
                                            __val.clone(),
                                        );
                                    };
                                    Value::Default
                                };
                                self.emit_market_addition_accepted_62530(
                                    ctx,
                                    &market.clone(),
                                    &(pending.clone()).get_field("value"),
                                );
                            }
                            None
                        };
                        {
                            self.__ReentrancyGuard__non_reentrant_after_43470(ctx)?
                        };
                        if let Some(__rv) = __mod_result {
                            return __rv;
                        }
                    }
                }
            }
        }
        Ok(())
    }
    pub fn submit_market_removal_55165(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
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
                    if !(comparison::ne(
                        &cast::uint_to_address(&(market.clone()))?,
                        &cast::uint_to_address(&(self.idle_market.clone()))?,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Cannot remove IdleMarket".to_string()).to_string_val(),
                        ));
                    };
                    if !((mapping::value_mapping_get(&self.market_info.clone(), &market.clone()))
                        .get_field("enabled"))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Market not enabled".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::eq(
                        &(mapping::value_mapping_get(&self.market_info.clone(), &market.clone()))
                            .get_field("cap"),
                        &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Non-zero cap".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::eq(
                        &(mapping::value_mapping_get(&self.market_info.clone(), &market.clone()))
                            .get_field("pendingRemovalTimestamp"),
                        &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Removal already pending".to_string()).to_string_val(),
                        ));
                    };
                    {
                        let __val = {
                            let __l = ctx.block_timestamp();
                            let __r = self.delay.clone();
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        };
                        let mut __elem =
                            mapping::value_mapping_get(&self.market_info.clone(), &market.clone());
                        __elem.set_field("pendingRemovalTimestamp", __val.clone());
                        mapping::value_mapping_set(&mut self.market_info, &market.clone(), __elem);
                    };
                    self.emit_market_removal_submitted_62537(ctx, &market.clone(), &{
                        let __l = ctx.block_timestamp();
                        let __r = self.delay.clone();
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    });
                }
            }
        }
        Ok(())
    }
    pub fn accept_market_removal_55318(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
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
                    let mut removalTime: Value =
                        (mapping::value_mapping_get(&self.market_info.clone(), &market.clone()))
                            .get_field("pendingRemovalTimestamp");
                    if !(comparison::ne(
                        &removalTime.clone(),
                        &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("No pending removal".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::ge(&ctx.block_timestamp(), &removalTime.clone(), false))
                        .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Delay not elapsed".to_string()).to_string_val(),
                        ));
                    };
                    let mut market_balance: Value = {
                        let __target = (cast::uint_to_address(&(market.clone()))?).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("balanceOf(address)"),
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
                        {
                            let __types =
                                vec![abi::parse_abi_type("uint256")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    };
                    if !(comparison::eq(
                        &market_balance.clone(),
                        &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Market still holds funds".to_string()).to_string_val(),
                        ));
                    };
                    let mut len: Value = match &self.markets.clone() {
                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                        _ => Value::uint(256, U256::ZERO),
                    };
                    if !(comparison::gt(
                        &len.clone(),
                        &Value::uint(256u16, U256::from_str_radix("1", 10).unwrap_or(U256::ZERO)),
                        false,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Cannot remove last market".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::eq(
                        &cast::uint_to_address(
                            &(array::value_array_get(&self.markets.clone(), &{
                                let __l = len.clone();
                                let __r = Value::uint(
                                    256u16,
                                    U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                                );
                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                            })?),
                        )?,
                        &cast::uint_to_address(&(self.idle_market.clone()))?,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("IdleMarket not last".to_string()).to_string_val(),
                        ));
                    };
                    {
                        let mut i: Value = Value::uint(
                            256u16,
                            U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                        );
                        loop {
                            if !({
                                let __c = comparison::lt(
                                    &i.clone(),
                                    &{
                                        let __l = len.clone();
                                        let __r = Value::uint(
                                            256u16,
                                            U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                                        );
                                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                    },
                                    false,
                                );
                                __c.is_true()
                            }) {
                                break;
                            }
                            {
                                if (comparison::eq(
                                    &array::value_array_get(&self.markets.clone(), &i.clone())?,
                                    &market.clone(),
                                ))
                                .is_true()
                                {
                                    {
                                        let __val =
                                            array::value_array_get(&self.markets.clone(), &{
                                                let __l = len.clone();
                                                let __r = Value::uint(
                                                    256u16,
                                                    U256::from_str_radix("2", 10)
                                                        .unwrap_or(U256::ZERO),
                                                );
                                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                            })?;
                                        array::value_array_set(
                                            &mut self.markets,
                                            &i.clone(),
                                            __val.clone(),
                                        )?;
                                    };
                                    {
                                        let __val =
                                            array::value_array_get(&self.markets.clone(), &{
                                                let __l = len.clone();
                                                let __r = Value::uint(
                                                    256u16,
                                                    U256::from_str_radix("1", 10)
                                                        .unwrap_or(U256::ZERO),
                                                );
                                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                            })?;
                                        array::value_array_set(
                                            &mut self.markets,
                                            &{
                                                let __l = len.clone();
                                                let __r = Value::uint(
                                                    256u16,
                                                    U256::from_str_radix("2", 10)
                                                        .unwrap_or(U256::ZERO),
                                                );
                                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                            },
                                            __val.clone(),
                                        )?;
                                    };
                                    array::value_array_pop(&mut self.markets)?;
                                    break;
                                }
                            }
                            {
                                let __old_val = i.clone();
                                let __new_val =
                                    arithmetic::increment(ctx, &__old_val, 256u16, false)?;
                                i = __new_val;
                                __old_val
                            };
                        }
                    }
                    {
                        let __arg_0 = { self.asset_41132(ctx)? };
                        let __arg_1 = cast::uint_to_address(&(market.clone()))?;
                        let __arg_2 = Value::uint(
                            256u16,
                            U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                        );
                        SafeERC20::force_approve_41918(ctx, __arg_0, __arg_1, __arg_2)?
                    };
                    {
                        {
                            let __val = Value::Tuple(Vec::new());
                            mapping::value_mapping_set(
                                &mut self.market_info,
                                &market.clone(),
                                __val.clone(),
                            );
                        };
                        Value::Default
                    };
                    self.emit_market_removal_accepted_62542(ctx, &market.clone());
                }
            }
        }
        Ok(())
    }
    pub fn submit_market_limit_update_55369(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
        mut newCap: Value,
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
                    if !((mapping::value_mapping_get(&self.market_info.clone(), &market.clone()))
                        .get_field("enabled"))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Market not enabled".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::eq(
                        &(mapping::value_mapping_get(
                            &self.pending_market_limit.clone(),
                            &market.clone(),
                        ))
                        .get_field("validAt"),
                        &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Update already pending".to_string()).to_string_val(),
                        ));
                    };
                    {
                        let __val = {
                            let mut __map = IndexMap::new();
                            __map.insert("value".to_string(), newCap.clone());
                            __map.insert("validAt".to_string(), {
                                let __l = ctx.block_timestamp();
                                let __r = self.delay.clone();
                                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                            });
                            Value::Struct(__map)
                        };
                        mapping::value_mapping_set(
                            &mut self.pending_market_limit,
                            &market.clone(),
                            __val.clone(),
                        );
                    };
                    self.emit_market_limit_update_submitted_62551(
                        ctx,
                        &market.clone(),
                        &newCap.clone(),
                        &{
                            let __l = ctx.block_timestamp();
                            let __r = self.delay.clone();
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        },
                    );
                }
            }
        }
        Ok(())
    }
    pub fn accept_market_limit_update_55422(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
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
                    let mut pending: Value = mapping::value_mapping_get(
                        &self.pending_market_limit.clone(),
                        &market.clone(),
                    );
                    if !(comparison::ne(
                        &(pending.clone()).get_field("validAt"),
                        &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("No pending update".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::ge(
                        &ctx.block_timestamp(),
                        &(pending.clone()).get_field("validAt"),
                        false,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Delay not elapsed".to_string()).to_string_val(),
                        ));
                    };
                    {
                        let __val = (pending.clone()).get_field("value");
                        let mut __elem =
                            mapping::value_mapping_get(&self.market_info.clone(), &market.clone());
                        __elem.set_field("cap", __val.clone());
                        mapping::value_mapping_set(&mut self.market_info, &market.clone(), __elem);
                    };
                    {
                        {
                            let __val = Value::Tuple(Vec::new());
                            mapping::value_mapping_set(
                                &mut self.pending_market_limit,
                                &market.clone(),
                                __val.clone(),
                            );
                        };
                        Value::Default
                    };
                    self.emit_market_limit_update_accepted_62558(
                        ctx,
                        &market.clone(),
                        &(pending.clone()).get_field("value"),
                    );
                }
            }
        }
        Ok(())
    }
    pub fn submit_delay_change_55475(
        &mut self,
        ctx: &mut ExecCtx,
        mut newDelay: Value,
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
                    if !(comparison::ne(&newDelay.clone(), &self.delay.clone())).is_true() {
                        return Err(Revert::error(
                            Value::String("Delay already set".to_string()).to_string_val(),
                        ));
                    };
                    if !(Value::Bool(
                        (comparison::ge(&newDelay.clone(), &Self::MIN_DELAY(), false)).is_true()
                            && (comparison::le(&newDelay.clone(), &Self::MAX_DELAY(), false))
                                .is_true(),
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Delay out of bounds".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::eq(
                        &(self.pending_delay.clone()).get_field("validAt"),
                        &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Delay change already pending".to_string())
                                .to_string_val(),
                        ));
                    };
                    self.pending_delay = {
                        let mut __map = IndexMap::new();
                        __map.insert("value".to_string(), newDelay.clone());
                        __map.insert("validAt".to_string(), {
                            let __l = ctx.block_timestamp();
                            let __r = self.delay.clone();
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        });
                        Value::Struct(__map)
                    };
                    self.emit_delay_change_submitted_62564(ctx, &newDelay.clone(), &{
                        let __l = ctx.block_timestamp();
                        let __r = self.delay.clone();
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    });
                }
            }
        }
        Ok(())
    }
    pub fn accept_delay_change_55511(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                {
                    self._check_owner_39897(ctx)?
                };
                {
                    if !(comparison::ne(
                        &(self.pending_delay.clone()).get_field("validAt"),
                        &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("No pending delay change".to_string()).to_string_val(),
                        ));
                    };
                    if !(comparison::ge(
                        &ctx.block_timestamp(),
                        &(self.pending_delay.clone()).get_field("validAt"),
                        false,
                    ))
                    .is_true()
                    {
                        return Err(Revert::error(
                            Value::String("Delay not elapsed".to_string()).to_string_val(),
                        ));
                    };
                    self.delay = (self.pending_delay.clone()).get_field("value");
                    {
                        self.pending_delay = Value::Tuple(Vec::new());
                        Value::Default
                    };
                    self.emit_delay_change_accepted_62568(ctx, &self.delay.clone());
                }
            }
        }
        Ok(())
    }
    pub fn reallocate_55716(
        &mut self,
        ctx: &mut ExecCtx,
        mut allocations: Value,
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
                    {
                        {
                            self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                        };
                        #[allow(unreachable_code)]
                        let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                            {
                                let mut totalWithdrawn: Value = Value::uint(256u16, U256::ZERO);
                                let mut totalDeposited: Value = Value::uint(256u16, U256::ZERO);
                                {
                                    let mut i: Value = Value::uint(
                                        256u16,
                                        U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                    );
                                    loop {
                                        if !({
                                            let __c = comparison::lt(
                                                &i.clone(),
                                                &match &allocations.clone() {
                                                    Value::Array(a) => {
                                                        Value::uint(256, U256::from(a.len()))
                                                    }
                                                    Value::Bytes(b) => {
                                                        Value::uint(256, U256::from(b.len()))
                                                    }
                                                    Value::String(s) => {
                                                        Value::uint(256, U256::from(s.len()))
                                                    }
                                                    _ => Value::uint(256, U256::ZERO),
                                                },
                                                false,
                                            );
                                            __c.is_true()
                                        }) {
                                            break;
                                        }
                                        {
                                            let mut alloc: Value = array::value_array_get(
                                                &allocations.clone(),
                                                &i.clone(),
                                            )?;
                                            let __tup_16 = {
                                                let __arg_0 = (alloc.clone()).get_field("market");
                                                self.market_balance_55750(ctx, __arg_0)?
                                            };
                                            let mut currentAssets = __tup_16.tuple_get(0usize);
                                            if (comparison::eq(
                                                &(alloc.clone()).get_field("assets"),
                                                &Value::uint(256, U256::MAX),
                                            ))
                                            .is_true()
                                            {
                                                let mut toDeposit: Value = {
                                                    let __l = totalWithdrawn.clone();
                                                    let __r = totalDeposited.clone();
                                                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                                };
                                                if (comparison::gt(
                                                    &toDeposit.clone(),
                                                    &Value::uint(
                                                        256u16,
                                                        U256::from_str_radix("0", 10)
                                                            .unwrap_or(U256::ZERO),
                                                    ),
                                                    false,
                                                ))
                                                .is_true()
                                                {
                                                    let mut info: Value =
                                                        mapping::value_mapping_get(
                                                            &self.market_info.clone(),
                                                            &(alloc.clone()).get_field("market"),
                                                        );
                                                    if !(comparison::le(
                                                        &{
                                                            let __l = currentAssets.clone();
                                                            let __r = toDeposit.clone();
                                                            arithmetic::add(
                                                                ctx, &__l, &__r, 256u16, false,
                                                            )?
                                                        },
                                                        &(info.clone()).get_field("cap"),
                                                        false,
                                                    ))
                                                    .is_true()
                                                    {
                                                        return Err(Revert::error(
                                                            Value::String(
                                                                "Cap exceeded".to_string(),
                                                            )
                                                            .to_string_val(),
                                                        ));
                                                    };
                                                    {
                                                        let __target = ((alloc.clone())
                                                            .get_field("market"))
                                                        .to_address();
                                                        let __calldata =
                                                            abi::abi_encode_with_selector(
                                                                abi::function_selector(
                                                                    "deposit(uint256,address)",
                                                                ),
                                                                &[
                                                                    toDeposit.clone(),
                                                                    cast::uint_to_address(
                                                                        &(Value::Address(ctx.this)),
                                                                    )?,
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
                                                            return Err(Revert::raw(
                                                                __result.return_data,
                                                            ));
                                                        }
                                                        {
                                                            let __types = vec![
                                                                abi::parse_abi_type("uint256")
                                                                    .unwrap_or(abi::AbiType::Uint(
                                                                        256,
                                                                    )),
                                                            ];
                                                            let __vals = abi::abi_decode(
                                                                &__result.return_data,
                                                                &__types,
                                                            )
                                                            .unwrap_or_default();
                                                            __vals
                                                                .into_iter()
                                                                .next()
                                                                .unwrap_or(Value::Default)
                                                        }
                                                    };
                                                    totalDeposited = {
                                                        let __rhs = toDeposit.clone();
                                                        arithmetic::add(
                                                            ctx,
                                                            &totalDeposited.clone(),
                                                            &__rhs,
                                                            256u16,
                                                            false,
                                                        )?
                                                    };
                                                    self.emit_market_reallocated_deposit_62575(
                                                        ctx,
                                                        &(alloc.clone()).get_field("market"),
                                                        &toDeposit.clone(),
                                                    );
                                                }
                                            } else {
                                                if (comparison::gt(
                                                    &currentAssets.clone(),
                                                    &(alloc.clone()).get_field("assets"),
                                                    false,
                                                ))
                                                .is_true()
                                                {
                                                    let mut toWithdraw: Value = {
                                                        let __l = currentAssets.clone();
                                                        let __r =
                                                            (alloc.clone()).get_field("assets");
                                                        arithmetic::sub(
                                                            ctx, &__l, &__r, 256u16, false,
                                                        )?
                                                    };
                                                    {
                                                        let __target = ((alloc.clone())
                                                            .get_field("market"))
                                                        .to_address();
                                                        let __calldata = abi :: abi_encode_with_selector (abi :: function_selector ("withdraw(uint256,address,address)") , & [toWithdraw . clone () , cast :: uint_to_address (& (Value :: Address (ctx . this))) ? , cast :: uint_to_address (& (Value :: Address (ctx . this))) ?] ,) ;
                                                        let __result = calls::external_call(
                                                            ctx,
                                                            calls::CallKind::Call,
                                                            __target,
                                                            U256::ZERO,
                                                            __calldata,
                                                        )?;
                                                        if !__result.success {
                                                            return Err(Revert::raw(
                                                                __result.return_data,
                                                            ));
                                                        }
                                                        {
                                                            let __types = vec![
                                                                abi::parse_abi_type("uint256")
                                                                    .unwrap_or(abi::AbiType::Uint(
                                                                        256,
                                                                    )),
                                                            ];
                                                            let __vals = abi::abi_decode(
                                                                &__result.return_data,
                                                                &__types,
                                                            )
                                                            .unwrap_or_default();
                                                            __vals
                                                                .into_iter()
                                                                .next()
                                                                .unwrap_or(Value::Default)
                                                        }
                                                    };
                                                    totalWithdrawn = {
                                                        let __rhs = toWithdraw.clone();
                                                        arithmetic::add(
                                                            ctx,
                                                            &totalWithdrawn.clone(),
                                                            &__rhs,
                                                            256u16,
                                                            false,
                                                        )?
                                                    };
                                                    self.emit_market_reallocated_withdraw_62582(
                                                        ctx,
                                                        &(alloc.clone()).get_field("market"),
                                                        &toWithdraw.clone(),
                                                    );
                                                } else {
                                                    if (comparison::gt(
                                                        &(alloc.clone()).get_field("assets"),
                                                        &currentAssets.clone(),
                                                        false,
                                                    ))
                                                    .is_true()
                                                    {
                                                        let mut toDeposit: Value = {
                                                            let __l =
                                                                (alloc.clone()).get_field("assets");
                                                            let __r = currentAssets.clone();
                                                            arithmetic::sub(
                                                                ctx, &__l, &__r, 256u16, false,
                                                            )?
                                                        };
                                                        let mut info: Value =
                                                            mapping::value_mapping_get(
                                                                &self.market_info.clone(),
                                                                &(alloc.clone())
                                                                    .get_field("market"),
                                                            );
                                                        if !(comparison::le(
                                                            &(alloc.clone()).get_field("assets"),
                                                            &(info.clone()).get_field("cap"),
                                                            false,
                                                        ))
                                                        .is_true()
                                                        {
                                                            return Err(Revert::error(
                                                                Value::String(
                                                                    "Cap exceeded".to_string(),
                                                                )
                                                                .to_string_val(),
                                                            ));
                                                        };
                                                        {
                                                            let __target = ((alloc.clone())
                                                                .get_field("market"))
                                                            .to_address();
                                                            let __calldata =
                                                                abi::abi_encode_with_selector(
                                                                    abi::function_selector(
                                                                        "deposit(uint256,address)",
                                                                    ),
                                                                    &[
                                                                        toDeposit.clone(),
                                                                        cast::uint_to_address(
                                                                            &(Value::Address(
                                                                                ctx.this,
                                                                            )),
                                                                        )?,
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
                                                                return Err(Revert::raw(
                                                                    __result.return_data,
                                                                ));
                                                            }
                                                            {
                                                                let __types =
                                                                    vec![abi::parse_abi_type(
                                                                        "uint256",
                                                                    )
                                                                    .unwrap_or(abi::AbiType::Uint(
                                                                        256,
                                                                    ))];
                                                                let __vals = abi::abi_decode(
                                                                    &__result.return_data,
                                                                    &__types,
                                                                )
                                                                .unwrap_or_default();
                                                                __vals
                                                                    .into_iter()
                                                                    .next()
                                                                    .unwrap_or(Value::Default)
                                                            }
                                                        };
                                                        totalDeposited = {
                                                            let __rhs = toDeposit.clone();
                                                            arithmetic::add(
                                                                ctx,
                                                                &totalDeposited.clone(),
                                                                &__rhs,
                                                                256u16,
                                                                false,
                                                            )?
                                                        };
                                                        self.emit_market_reallocated_deposit_62575(
                                                            ctx,
                                                            &(alloc.clone()).get_field("market"),
                                                            &toDeposit.clone(),
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                        {
                                            let __old_val = i.clone();
                                            let __new_val = arithmetic::increment(
                                                ctx, &__old_val, 256u16, false,
                                            )?;
                                            i = __new_val;
                                            __old_val
                                        };
                                    }
                                }
                                if !(comparison::eq(
                                    &totalWithdrawn.clone(),
                                    &totalDeposited.clone(),
                                ))
                                .is_true()
                                {
                                    return Err(Revert::error(
                                        Value::String("Inconsistent reallocation".to_string())
                                            .to_string_val(),
                                    ));
                                };
                            }
                            None
                        };
                        {
                            self.__ReentrancyGuard__non_reentrant_after_43470(ctx)?
                        };
                        if let Some(__rv) = __mod_result {
                            return __rv;
                        }
                    }
                }
            }
        }
        Ok(())
    }
    pub fn market_balance_55750(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let mut assets = Value::uint(256u16, U256::ZERO);
        let mut shares = Value::uint(256u16, U256::ZERO);
        {
            shares = {
                let __target = (cast::uint_to_address(&(market.clone()))?).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("balanceOf(address)"),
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
                {
                    let __types =
                        vec![abi::parse_abi_type("uint256").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            };
            assets = {
                let __target = (market.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("convertToAssets(uint256)"),
                    &[shares.clone()],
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
                        vec![abi::parse_abi_type("uint256").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            };
        }
        Ok(Value::Tuple(vec![assets, shares]))
    }
    pub fn deposit_55778(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let mut shares = Value::uint(256u16, U256::ZERO);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        shares =
                            self.__ERC4626_deposit_41351(ctx, assets.clone(), receiver.clone())?;
                        {
                            let __arg_0 = assets.clone();
                            self._supply_funds_56029(ctx, __arg_0)?
                        };
                    }
                    None
                };
                {
                    self.__ReentrancyGuard__non_reentrant_after_43470(ctx)?
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(shares)
    }
    pub fn mint_55806(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let mut assets = Value::uint(256u16, U256::ZERO);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        assets =
                            self.__ERC4626_mint_41395(ctx, shares.clone(), receiver.clone())?;
                        {
                            let __arg_0 = assets.clone();
                            self._supply_funds_56029(ctx, __arg_0)?
                        };
                    }
                    None
                };
                {
                    self.__ReentrancyGuard__non_reentrant_after_43470(ctx)?
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(assets)
    }
    pub fn withdraw_55846(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
        mut owner_: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let mut shares = Value::uint(256u16, U256::ZERO);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        shares = self.preview_withdraw_41291(ctx, assets.clone())?;
                        {
                            let __arg_0 = assets.clone();
                            self._withdraw_funds_56123(ctx, __arg_0)?
                        };
                        self._withdraw_41635(
                            ctx,
                            ctx.msg_sender(),
                            receiver.clone(),
                            owner_.clone(),
                            assets.clone(),
                            shares.clone(),
                        )?;
                    }
                    None
                };
                {
                    self.__ReentrancyGuard__non_reentrant_after_43470(ctx)?
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(shares)
    }
    pub fn redeem_55886(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
        mut owner_: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let mut assets = Value::uint(256u16, U256::ZERO);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        assets = self.preview_redeem_41307(ctx, shares.clone())?;
                        {
                            let __arg_0 = assets.clone();
                            self._withdraw_funds_56123(ctx, __arg_0)?
                        };
                        self._withdraw_41635(
                            ctx,
                            ctx.msg_sender(),
                            receiver.clone(),
                            owner_.clone(),
                            assets.clone(),
                            shares.clone(),
                        )?;
                    }
                    None
                };
                {
                    self.__ReentrancyGuard__non_reentrant_after_43470(ctx)?
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(assets)
    }
    pub fn total_assets_55924(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let mut assets = Value::uint(256u16, U256::ZERO);
        {
            let mut length: Value = match &self.markets.clone() {
                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                Value::String(s) => Value::uint(256, U256::from(s.len())),
                _ => Value::uint(256, U256::ZERO),
            };
            {
                let mut i: Value = Value::uint(256u16, U256::ZERO);
                loop {
                    if !({
                        let __c = comparison::lt(&i.clone(), &length.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    {
                        let mut market: Value =
                            array::value_array_get(&self.markets.clone(), &i.clone())?;
                        assets = {
                            let __rhs = {
                                let __arg_0 = market.clone();
                                self._expected_supply_assets_56145(ctx, __arg_0)?
                            };
                            arithmetic::add(ctx, &assets.clone(), &__rhs, 256u16, false)?
                        };
                    }
                    {
                        let __new_val = arithmetic::increment(ctx, &i.clone(), 256u16, false)?;
                        i = __new_val.clone();
                        __new_val
                    };
                }
            }
        }
        Ok(assets)
    }
    pub fn _supply_funds_56029(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut remaining: Value = assets.clone();
            {
                let mut i: Value =
                    Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO));
                loop {
                    if !({
                        let __c = comparison::lt(
                            &i.clone(),
                            &match &self.markets.clone() {
                                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                                Value::String(s) => Value::uint(256, U256::from(s.len())),
                                _ => Value::uint(256, U256::ZERO),
                            },
                            false,
                        );
                        __c.is_true()
                    }) {
                        break;
                    }
                    {
                        let mut market: Value =
                            array::value_array_get(&self.markets.clone(), &i.clone())?;
                        let mut info: Value =
                            mapping::value_mapping_get(&self.market_info.clone(), &market.clone());
                        if (Value::Bool(
                            (Value::Bool(!((info.clone()).get_field("enabled")).is_true()))
                                .is_true()
                                || (comparison::eq(
                                    &(info.clone()).get_field("cap"),
                                    &Value::uint(
                                        256u16,
                                        U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                    ),
                                ))
                                .is_true(),
                        ))
                        .is_true()
                        {
                            continue;
                        }
                        let __tup_17 = {
                            let __arg_0 = market.clone();
                            self.market_balance_55750(ctx, __arg_0)?
                        };
                        let mut currentAssets = __tup_17.tuple_get(0usize);
                        let mut availableCap: Value = if (comparison::gt(
                            &(info.clone()).get_field("cap"),
                            &currentAssets.clone(),
                            false,
                        ))
                        .is_true()
                        {
                            {
                                let __l = (info.clone()).get_field("cap");
                                let __r = currentAssets.clone();
                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                            }
                        } else {
                            Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))
                        };
                        let mut toDeposit: Value =
                            if (comparison::lt(&availableCap.clone(), &remaining.clone(), false))
                                .is_true()
                            {
                                availableCap.clone()
                            } else {
                                remaining.clone()
                            };
                        {
                            let __target = (market.clone()).to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("deposit(uint256,address)"),
                                &[
                                    toDeposit.clone(),
                                    cast::uint_to_address(&(Value::Address(ctx.this)))?,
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
                                let __types = vec![abi::parse_abi_type("uint256")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                                let __vals = abi::abi_decode(&__result.return_data, &__types)
                                    .unwrap_or_default();
                                __vals.into_iter().next().unwrap_or(Value::Default)
                            }
                        };
                        remaining = {
                            let __rhs = toDeposit.clone();
                            arithmetic::sub(ctx, &remaining.clone(), &__rhs, 256u16, false)?
                        };
                        if (comparison::eq(
                            &remaining.clone(),
                            &Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            ),
                        ))
                        .is_true()
                        {
                            break;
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
            if !(comparison::eq(
                &remaining.clone(),
                &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Not all assets supplied. Markets at cap".to_string())
                        .to_string_val(),
                ));
            };
        }
        Ok(())
    }
    pub fn _withdraw_funds_56123(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut remaining: Value = assets.clone();
            {
                let mut i: Value = match &self.markets.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    _ => Value::uint(256, U256::ZERO),
                };
                loop {
                    if !({
                        let __c = comparison::gt(
                            &i.clone(),
                            &Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            ),
                            false,
                        );
                        __c.is_true()
                    }) {
                        break;
                    }
                    {
                        let mut market: Value = array::value_array_get(&self.markets.clone(), &{
                            let __l = i.clone();
                            let __r = Value::uint(
                                256u16,
                                U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                            );
                            arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                        })?;
                        let mut available: Value = {
                            let __target = (market.clone()).to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("maxWithdraw(address)"),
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
                            {
                                let __types = vec![abi::parse_abi_type("uint256")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                                let __vals = abi::abi_decode(&__result.return_data, &__types)
                                    .unwrap_or_default();
                                __vals.into_iter().next().unwrap_or(Value::Default)
                            }
                        };
                        let mut toWithdraw: Value =
                            if (comparison::lt(&available.clone(), &remaining.clone(), false))
                                .is_true()
                            {
                                available.clone()
                            } else {
                                remaining.clone()
                            };
                        if (comparison::gt(
                            &toWithdraw.clone(),
                            &Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            ),
                            false,
                        ))
                        .is_true()
                        {
                            match (|| -> EngineResult<Value> {
                                Ok({
                                    let __target = (market.clone()).to_address();
                                    let __calldata = abi::abi_encode_with_selector(
                                        abi::function_selector("withdraw(uint256,address,address)"),
                                        &[
                                            toWithdraw.clone(),
                                            cast::uint_to_address(&(Value::Address(ctx.this)))?,
                                            cast::uint_to_address(&(Value::Address(ctx.this)))?,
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
                                        let __types = vec![abi::parse_abi_type("uint256")
                                            .unwrap_or(abi::AbiType::Uint(256))];
                                        let __vals =
                                            abi::abi_decode(&__result.return_data, &__types)
                                                .unwrap_or_default();
                                        __vals.into_iter().next().unwrap_or(Value::Default)
                                    }
                                })
                            })() {
                                Ok(_unnamed) => {
                                    remaining = {
                                        let __rhs = toWithdraw.clone();
                                        arithmetic::sub(
                                            ctx,
                                            &remaining.clone(),
                                            &__rhs,
                                            256u16,
                                            false,
                                        )?
                                    };
                                }
                                Err(__e) => {}
                            }
                        }
                        if (comparison::eq(
                            &remaining.clone(),
                            &Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            ),
                        ))
                        .is_true()
                        {
                            break;
                        }
                    }
                    {
                        let __old_val = i.clone();
                        let __new_val = arithmetic::decrement(ctx, &__old_val, 256u16, false)?;
                        i = __new_val;
                        __old_val
                    };
                }
            }
            if !(comparison::eq(
                &remaining.clone(),
                &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Not enough liquidity in markets".to_string()).to_string_val(),
                ));
            };
        }
        Ok(())
    }
    pub fn _expected_supply_assets_56145(
        &mut self,
        ctx: &mut ExecCtx,
        mut _market: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let mut assets = Value::uint(256u16, U256::ZERO);
        {
            assets = {
                let __target = (_market.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("convertToAssets(uint256)"),
                    &[{
                        let __target = (_market.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("balanceOf(address)"),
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
                        {
                            let __types =
                                vec![abi::parse_abi_type("uint256")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    }],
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
                        vec![abi::parse_abi_type("uint256").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            };
        }
        Ok(assets)
    }
    pub fn decimals_56158(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.__ERC4626_decimals_41120(ctx)?);
        }
    }
    pub fn dec_offset_62369(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_dec_offset());
    }
    pub fn wad_62374(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_wad());
    }
    pub fn min_delay_62379(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_min_delay());
    }
    pub fn max_delay_62384(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_max_delay());
    }
    pub fn delay_62389(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_delay());
    }
    pub fn pending_delay_62396(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let mut value = Value::uint(256u16, U256::ZERO);
        let mut validAt = Value::uint(256u16, U256::ZERO);
        return Ok(self.__get_pending_delay());
        Ok(Value::Tuple(vec![value, validAt]))
    }
    pub fn markets_62404(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        return Ok(self.__get_markets(index));
    }
    pub fn __IInvestmentVault_get_markets_62411(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "getMarkets")));
    }
    pub fn market_info_62423(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        let mut cap = Value::uint(256u16, U256::ZERO);
        let mut enabled = Value::Bool(false);
        let mut pendingRemovalTimestamp = Value::uint(256u16, U256::ZERO);
        return Ok(self.__get_market_info(market));
        Ok(Value::Tuple(vec![cap, enabled, pendingRemovalTimestamp]))
    }
    pub fn pending_market_addition_62433(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        let mut value = Value::uint(256u16, U256::ZERO);
        let mut validAt = Value::uint(256u16, U256::ZERO);
        return Ok(self.__get_pending_market_addition(market));
        Ok(Value::Tuple(vec![value, validAt]))
    }
    pub fn pending_market_limit_62443(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        let mut value = Value::uint(256u16, U256::ZERO);
        let mut validAt = Value::uint(256u16, U256::ZERO);
        return Ok(self.__get_pending_market_limit(market));
        Ok(Value::Tuple(vec![value, validAt]))
    }
    pub fn idle_market_62449(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_idle_market());
    }
    pub fn __IInvestmentVault_submit_market_addition_62457(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
        mut cap: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "submitMarketAddition"
        )));
        Ok(())
    }
    pub fn __IInvestmentVault_accept_market_addition_62463(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "acceptMarketAddition"
        )));
        Ok(())
    }
    pub fn __IInvestmentVault_submit_market_removal_62469(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "submitMarketRemoval"
        )));
        Ok(())
    }
    pub fn __IInvestmentVault_accept_market_removal_62475(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "acceptMarketRemoval"
        )));
        Ok(())
    }
    pub fn __IInvestmentVault_submit_market_limit_update_62483(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
        mut newCap: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "submitMarketLimitUpdate"
        )));
        Ok(())
    }
    pub fn __IInvestmentVault_accept_market_limit_update_62489(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "acceptMarketLimitUpdate"
        )));
        Ok(())
    }
    pub fn __IInvestmentVault_submit_delay_change_62494(
        &mut self,
        ctx: &mut ExecCtx,
        mut newDelay: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "submitDelayChange"
        )));
        Ok(())
    }
    pub fn __IInvestmentVault_accept_delay_change_62497(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "acceptDelayChange"
        )));
        Ok(())
    }
    pub fn __IInvestmentVault_market_balance_62507(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "marketBalance"
        )));
        Ok(Value::Tuple(vec![assets, shares]))
    }
    pub fn __IInvestmentVault_reallocate_62514(
        &mut self,
        ctx: &mut ExecCtx,
        mut allocations: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "reallocate")));
        Ok(())
    }
    pub fn __ReentrancyGuard__non_reentrant_before_43462(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<()> {
        {
            if (comparison::eq(
                &self.__ReentrancyGuard__status.clone(),
                &ReentrancyGuard::ENTERED(),
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ReentrancyGuardReentrantCall",
                    &[],
                ));
            }
            self.__ReentrancyGuard__status = ReentrancyGuard::ENTERED();
        }
        Ok(())
    }
    pub fn __ReentrancyGuard__non_reentrant_after_43470(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<()> {
        {
            self.__ReentrancyGuard__status = ReentrancyGuard::NOT_ENTERED();
        }
        Ok(())
    }
    pub fn _reentrancy_guard_entered_43481(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(comparison::eq(
                &self.__ReentrancyGuard__status.clone(),
                &ReentrancyGuard::ENTERED(),
            ));
        }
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
    pub fn __ERC4626__try_get_asset_decimals_41105(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset_: Value,
    ) -> EngineResult<Value> {
        let mut ok = Value::Bool(false);
        let mut assetDecimals = Value::uint(8u16, U256::ZERO);
        {
            let __tup_18 = {
                let __target = (cast::uint_to_address(&(asset_.clone()))?).to_address();
                let __calldata = ({
                    let __sel = abi::function_selector("decimals()");
                    let __args = Value::Tuple(vec![]);
                    let __spread = match &__args {
                        Value::Tuple(v) => v.clone(),
                        other => vec![other.clone()],
                    };
                    Value::Bytes(abi::abi_encode_with_selector(__sel, &__spread))
                })
                .to_bytes();
                let __result = calls::external_call(
                    ctx,
                    calls::CallKind::StaticCall,
                    __target,
                    U256::ZERO,
                    __calldata,
                )?;
                Value::Tuple(vec![
                    Value::Bool(__result.success),
                    Value::Bytes(__result.return_data),
                ])
            };
            let mut success = __tup_18.tuple_get(0usize);
            let mut encodedDecimals = __tup_18.tuple_get(1usize);
            if (Value::Bool(
                (success.clone()).is_true()
                    && (comparison::ge(
                        &match &encodedDecimals.clone() {
                            Value::Array(a) => Value::uint(256, U256::from(a.len())),
                            Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                            Value::String(s) => Value::uint(256, U256::from(s.len())),
                            _ => Value::uint(256, U256::ZERO),
                        },
                        &Value::uint(256u16, U256::from_str_radix("32", 10).unwrap_or(U256::ZERO)),
                        false,
                    ))
                    .is_true(),
            ))
            .is_true()
            {
                let mut returnedDecimals: Value = {
                    let __types: Vec<abi::AbiType> =
                        vec![abi::parse_abi_type("uint256").unwrap_or(abi::AbiType::Uint(256))];
                    let __values =
                        abi::abi_decode(&(encodedDecimals.clone()).to_bytes(), &__types)?;
                    if __values.len() == 1 {
                        __values.into_iter().next().unwrap()
                    } else if __values.is_empty() {
                        Value::Default
                    } else {
                        Value::Tuple(__values)
                    }
                };
                if (comparison::le(
                    &returnedDecimals.clone(),
                    &Value::uint(8u16, (U256::from(1u64) << 8u16) - U256::from(1u64)),
                    false,
                ))
                .is_true()
                {
                    return Ok(Value::Tuple(vec![
                        Value::Bool(true),
                        cast::cast_uint(&(returnedDecimals.clone()), 8u16)?,
                    ]));
                }
            }
            return Ok(Value::Tuple(vec![
                Value::Bool(false),
                Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
            ]));
        }
        Ok(Value::Tuple(vec![ok, assetDecimals]))
    }
    pub fn __ERC4626_decimals_41120(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        {
            return Ok({
                let __l = self.__ERC4626__underlying_decimals.clone();
                let __r = { self._decimals_offset_41643(ctx)? };
                arithmetic::add(ctx, &__l, &__r, 8u16, false)?
            });
        }
    }
    pub fn asset_41132(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(cast::uint_to_address(&(self.__ERC4626__asset.clone()))?);
        }
    }
    pub fn __ERC4626_total_assets_41150(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        {
            return Ok({
                let __target = ({ self.asset_41132(ctx)? }).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("balanceOf(address)"),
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
                {
                    let __types =
                        vec![abi::parse_abi_type("uint256").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            });
        }
    }
    pub fn convert_to_shares_41166(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = assets.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_shares_41517(ctx, __arg_0, __arg_1)?
            });
        }
    }
    pub fn convert_to_assets_41182(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = shares.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_assets_41545(ctx, __arg_0, __arg_1)?
            });
        }
    }
    pub fn max_deposit_41197(
        &mut self,
        ctx: &mut ExecCtx,
        mut _param_41185: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(Value::uint(256, U256::MAX));
        }
    }
    pub fn max_mint_41212(
        &mut self,
        ctx: &mut ExecCtx,
        mut _param_41200: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(Value::uint(256, U256::MAX));
        }
    }
    pub fn max_withdraw_41230(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = {
                    let __arg_0 = owner.clone();
                    self.balance_of_40458(ctx, __arg_0)?
                };
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_assets_41545(ctx, __arg_0, __arg_1)?
            });
        }
    }
    pub fn max_redeem_41243(&mut self, ctx: &mut ExecCtx, mut owner: Value) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = owner.clone();
                self.balance_of_40458(ctx, __arg_0)?
            });
        }
    }
    pub fn preview_deposit_41259(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = assets.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_shares_41517(ctx, __arg_0, __arg_1)?
            });
        }
    }
    pub fn preview_mint_41275(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = shares.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Ceil);
                self._convert_to_assets_41545(ctx, __arg_0, __arg_1)?
            });
        }
    }
    pub fn preview_withdraw_41291(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = assets.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Ceil);
                self._convert_to_shares_41517(ctx, __arg_0, __arg_1)?
            });
        }
    }
    pub fn preview_redeem_41307(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = shares.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_assets_41545(ctx, __arg_0, __arg_1)?
            });
        }
    }
    pub fn __ERC4626_deposit_41351(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        {
            let mut maxAssets: Value = {
                let __arg_0 = receiver.clone();
                self.max_deposit_41197(ctx, __arg_0)?
            };
            if (comparison::gt(&assets.clone(), &maxAssets.clone(), false)).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC4626ExceededMaxDeposit",
                    &[receiver.clone(), assets.clone(), maxAssets.clone()],
                ));
            }
            let mut shares: Value = {
                let __arg_0 = assets.clone();
                self.preview_deposit_41259(ctx, __arg_0)?
            };
            {
                let __arg_0 = { self._msg_sender_43343(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = assets.clone();
                let __arg_3 = shares.clone();
                self._deposit_41585(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
            return Ok(shares.clone());
        }
    }
    pub fn __ERC4626_mint_41395(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        {
            let mut maxShares: Value = {
                let __arg_0 = receiver.clone();
                self.max_mint_41212(ctx, __arg_0)?
            };
            if (comparison::gt(&shares.clone(), &maxShares.clone(), false)).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC4626ExceededMaxMint",
                    &[receiver.clone(), shares.clone(), maxShares.clone()],
                ));
            }
            let mut assets: Value = {
                let __arg_0 = shares.clone();
                self.preview_mint_41275(ctx, __arg_0)?
            };
            {
                let __arg_0 = { self._msg_sender_43343(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = assets.clone();
                let __arg_3 = shares.clone();
                self._deposit_41585(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
            return Ok(assets.clone());
        }
    }
    pub fn __ERC4626_withdraw_41442(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        {
            let mut maxAssets: Value = {
                let __arg_0 = owner.clone();
                self.max_withdraw_41230(ctx, __arg_0)?
            };
            if (comparison::gt(&assets.clone(), &maxAssets.clone(), false)).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC4626ExceededMaxWithdraw",
                    &[owner.clone(), assets.clone(), maxAssets.clone()],
                ));
            }
            let mut shares: Value = {
                let __arg_0 = assets.clone();
                self.preview_withdraw_41291(ctx, __arg_0)?
            };
            {
                let __arg_0 = { self._msg_sender_43343(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = owner.clone();
                let __arg_3 = assets.clone();
                let __arg_4 = shares.clone();
                self._withdraw_41635(ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4)?
            };
            return Ok(shares.clone());
        }
    }
    pub fn __ERC4626_redeem_41489(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        {
            let mut maxShares: Value = {
                let __arg_0 = owner.clone();
                self.max_redeem_41243(ctx, __arg_0)?
            };
            if (comparison::gt(&shares.clone(), &maxShares.clone(), false)).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC4626ExceededMaxRedeem",
                    &[owner.clone(), shares.clone(), maxShares.clone()],
                ));
            }
            let mut assets: Value = {
                let __arg_0 = shares.clone();
                self.preview_redeem_41307(ctx, __arg_0)?
            };
            {
                let __arg_0 = { self._msg_sender_43343(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = owner.clone();
                let __arg_3 = assets.clone();
                let __arg_4 = shares.clone();
                self._withdraw_41635(ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4)?
            };
            return Ok(assets.clone());
        }
    }
    pub fn _convert_to_shares_41517(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut rounding: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = assets.clone();
                let __arg_1 = {
                    let __l = { self.total_supply_40445(ctx)? };
                    let __r = {
                        let __l = Value::uint(
                            256u16,
                            U256::from_str_radix("10", 10).unwrap_or(U256::ZERO),
                        );
                        let __r = { self._decimals_offset_41643(ctx)? };
                        arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_2 = {
                    let __l = { self.total_assets_55924(ctx)? };
                    let __r =
                        Value::uint(256u16, U256::from_str_radix("1", 10).unwrap_or(U256::ZERO));
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_3 = rounding.clone();
                Math::mul_div_45484(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            });
        }
    }
    pub fn _convert_to_assets_41545(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut rounding: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = shares.clone();
                let __arg_1 = {
                    let __l = { self.total_assets_55924(ctx)? };
                    let __r =
                        Value::uint(256u16, U256::from_str_radix("1", 10).unwrap_or(U256::ZERO));
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_2 = {
                    let __l = { self.total_supply_40445(ctx)? };
                    let __r = {
                        let __l = Value::uint(
                            256u16,
                            U256::from_str_radix("10", 10).unwrap_or(U256::ZERO),
                        );
                        let __r = { self._decimals_offset_41643(ctx)? };
                        arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_3 = rounding.clone();
                Math::mul_div_45484(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            });
        }
    }
    pub fn _deposit_41585(
        &mut self,
        ctx: &mut ExecCtx,
        mut caller: Value,
        mut receiver: Value,
        mut assets: Value,
        mut shares: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = { self.asset_41132(ctx)? };
                let __arg_1 = caller.clone();
                let __arg_2 = cast::uint_to_address(&(Value::Address(ctx.this)))?;
                let __arg_3 = assets.clone();
                SafeERC20::safe_transfer_from_41742(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
            {
                let __arg_0 = receiver.clone();
                let __arg_1 = shares.clone();
                self._mint_40712(ctx, __arg_0, __arg_1)?
            };
            self.emit_deposit_40071(
                ctx,
                &caller.clone(),
                &receiver.clone(),
                &assets.clone(),
                &shares.clone(),
            );
        }
        Ok(())
    }
    pub fn _withdraw_41635(
        &mut self,
        ctx: &mut ExecCtx,
        mut caller: Value,
        mut receiver: Value,
        mut owner: Value,
        mut assets: Value,
        mut shares: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::ne(&caller.clone(), &owner.clone())).is_true() {
                {
                    let __arg_0 = owner.clone();
                    let __arg_1 = caller.clone();
                    let __arg_2 = shares.clone();
                    self._spend_allowance_40871(ctx, __arg_0, __arg_1, __arg_2)?
                };
            }
            {
                let __arg_0 = owner.clone();
                let __arg_1 = shares.clone();
                self._burn_40745(ctx, __arg_0, __arg_1)?
            };
            {
                let __arg_0 = { self.asset_41132(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = assets.clone();
                SafeERC20::safe_transfer_41715(ctx, __arg_0, __arg_1, __arg_2)?
            };
            self.emit_withdraw_40083(
                ctx,
                &caller.clone(),
                &receiver.clone(),
                &owner.clone(),
                &assets.clone(),
                &shares.clone(),
            );
        }
        Ok(())
    }
    pub fn _decimals_offset_41643(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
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
    pub fn __IERC4626_asset_40089(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let mut assetTokenAddress = Value::Address(Address::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "asset")));
        Ok(assetTokenAddress)
    }
    pub fn __IERC4626_total_assets_40095(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let mut totalManagedAssets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "totalAssets")));
        Ok(totalManagedAssets)
    }
    pub fn __IERC4626_convert_to_shares_40103(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "convertToShares"
        )));
        Ok(shares)
    }
    pub fn __IERC4626_convert_to_assets_40111(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "convertToAssets"
        )));
        Ok(assets)
    }
    pub fn __IERC4626_max_deposit_40119(
        &mut self,
        ctx: &mut ExecCtx,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let mut maxAssets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxDeposit")));
        Ok(maxAssets)
    }
    pub fn __IERC4626_preview_deposit_40127(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "previewDeposit"
        )));
        Ok(shares)
    }
    pub fn __IERC4626_deposit_40137(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "deposit")));
        Ok(shares)
    }
    pub fn __IERC4626_max_mint_40145(
        &mut self,
        ctx: &mut ExecCtx,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let mut maxShares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxMint")));
        Ok(maxShares)
    }
    pub fn __IERC4626_preview_mint_40153(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "previewMint")));
        Ok(assets)
    }
    pub fn __IERC4626_mint_40163(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "mint")));
        Ok(assets)
    }
    pub fn __IERC4626_max_withdraw_40171(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let mut maxAssets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxWithdraw")));
        Ok(maxAssets)
    }
    pub fn __IERC4626_preview_withdraw_40179(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "previewWithdraw"
        )));
        Ok(shares)
    }
    pub fn __IERC4626_withdraw_40191(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "withdraw")));
        Ok(shares)
    }
    pub fn __IERC4626_max_redeem_40199(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let mut maxShares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxRedeem")));
        Ok(maxShares)
    }
    pub fn __IERC4626_preview_redeem_40207(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "previewRedeem"
        )));
        Ok(assets)
    }
    pub fn __IERC4626_redeem_40219(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "redeem")));
        Ok(assets)
    }
    pub fn name_40418(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.__ERC20__name.clone());
        }
    }
    pub fn symbol_40427(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.__ERC20__symbol.clone());
        }
    }
    pub fn __ERC20_decimals_40436(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        {
            return Ok(Value::uint(
                256u16,
                U256::from_str_radix("18", 10).unwrap_or(U256::ZERO),
            ));
        }
    }
    pub fn total_supply_40445(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.__ERC20__total_supply.clone());
        }
    }
    pub fn balance_of_40458(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(mapping::value_mapping_get(
                &self.__ERC20__balances.clone(),
                &account.clone(),
            ));
        }
    }
    pub fn transfer_40482(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut owner: Value = { self._msg_sender_43343(ctx)? };
            {
                let __arg_0 = owner.clone();
                let __arg_1 = to.clone();
                let __arg_2 = value.clone();
                self._transfer_40602(ctx, __arg_0, __arg_1, __arg_2)?
            };
            return Ok(Value::Bool(true));
        }
    }
    pub fn allowance_40499(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(mapping::value_mapping_get(
                &mapping::value_mapping_get(&self.__ERC20__allowances.clone(), &owner.clone()),
                &spender.clone(),
            ));
        }
    }
    pub fn approve_40523(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut owner: Value = { self._msg_sender_43343(ctx)? };
            {
                let __arg_0 = owner.clone();
                let __arg_1 = spender.clone();
                let __arg_2 = value.clone();
                self._approve_40763(ctx, __arg_0, __arg_1, __arg_2)?
            };
            return Ok(Value::Bool(true));
        }
    }
    pub fn transfer_from_40555(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut spender: Value = { self._msg_sender_43343(ctx)? };
            {
                let __arg_0 = from.clone();
                let __arg_1 = spender.clone();
                let __arg_2 = value.clone();
                self._spend_allowance_40871(ctx, __arg_0, __arg_1, __arg_2)?
            };
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = value.clone();
                self._transfer_40602(ctx, __arg_0, __arg_1, __arg_2)?
            };
            return Ok(Value::Bool(true));
        }
    }
    pub fn _transfer_40602(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &from.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC20InvalidSender",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            if (comparison::eq(
                &to.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC20InvalidReceiver",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = value.clone();
                self._update_40679(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _update_40679(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &from.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                self.__ERC20__total_supply = {
                    let __rhs = value.clone();
                    arithmetic::add(
                        ctx,
                        &self.__ERC20__total_supply.clone(),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
            } else {
                let mut fromBalance: Value =
                    mapping::value_mapping_get(&self.__ERC20__balances.clone(), &from.clone());
                if (comparison::lt(&fromBalance.clone(), &value.clone(), false)).is_true() {
                    return Err(abi::encode_custom_error(
                        "ERC20InsufficientBalance",
                        &[from.clone(), fromBalance.clone(), value.clone()],
                    ));
                }
                {
                    let __saved_arith = ctx.arith_mode;
                    ctx.arith_mode = ArithMode::Unchecked;
                    {
                        let __val = {
                            let __l = fromBalance.clone();
                            let __r = value.clone();
                            arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                        };
                        mapping::value_mapping_set(
                            &mut self.__ERC20__balances,
                            &from.clone(),
                            __val.clone(),
                        );
                    };
                    ctx.arith_mode = __saved_arith;
                }
            }
            if (comparison::eq(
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
                    self.__ERC20__total_supply = {
                        let __rhs = value.clone();
                        arithmetic::sub(
                            ctx,
                            &self.__ERC20__total_supply.clone(),
                            &__rhs,
                            256u16,
                            false,
                        )?
                    };
                    ctx.arith_mode = __saved_arith;
                }
            } else {
                {
                    let __saved_arith = ctx.arith_mode;
                    ctx.arith_mode = ArithMode::Unchecked;
                    {
                        let __val = {
                            let __rhs = value.clone();
                            arithmetic::add(
                                ctx,
                                &mapping::value_mapping_get(
                                    &self.__ERC20__balances.clone(),
                                    &to.clone(),
                                ),
                                &__rhs,
                                256u16,
                                false,
                            )?
                        };
                        mapping::value_mapping_set(
                            &mut self.__ERC20__balances,
                            &to.clone(),
                            __val.clone(),
                        );
                    };
                    ctx.arith_mode = __saved_arith;
                }
            }
            self.emit_transfer_40884(ctx, &from.clone(), &to.clone(), &value.clone());
        }
        Ok(())
    }
    pub fn _mint_40712(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &account.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC20InvalidReceiver",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            {
                let __arg_0 = cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?;
                let __arg_1 = account.clone();
                let __arg_2 = value.clone();
                self._update_40679(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _burn_40745(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &account.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC20InvalidSender",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            {
                let __arg_0 = account.clone();
                let __arg_1 = cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?;
                let __arg_2 = value.clone();
                self._update_40679(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _approve_40763(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = owner.clone();
                let __arg_1 = spender.clone();
                let __arg_2 = value.clone();
                let __arg_3 = Value::Bool(true);
                self._approve_40823(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn _approve_40823(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut value: Value,
        mut emitEvent: Value,
    ) -> EngineResult<()> {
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
                    "ERC20InvalidApprover",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            if (comparison::eq(
                &spender.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC20InvalidSpender",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            {
                let __k0_19 = owner.clone();
                let __k1_20 = spender.clone();
                let mut __t0_21 =
                    mapping::value_mapping_get(&self.__ERC20__allowances.clone(), &__k0_19);
                let __val = value.clone();
                mapping::value_mapping_set(&mut __t0_21, &__k1_20, __val.clone());
                mapping::value_mapping_set(&mut self.__ERC20__allowances, &__k0_19, __t0_21);
            };
            if (emitEvent.clone()).is_true() {
                self.emit_approval_40893(ctx, &owner.clone(), &spender.clone(), &value.clone());
            }
        }
        Ok(())
    }
    pub fn _spend_allowance_40871(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut currentAllowance: Value = {
                let __arg_0 = owner.clone();
                let __arg_1 = spender.clone();
                self.allowance_40499(ctx, __arg_0, __arg_1)?
            };
            if (comparison::lt(
                &currentAllowance.clone(),
                &Value::uint(256, U256::MAX),
                false,
            ))
            .is_true()
            {
                if (comparison::lt(&currentAllowance.clone(), &value.clone(), false)).is_true() {
                    return Err(abi::encode_custom_error(
                        "ERC20InsufficientAllowance",
                        &[spender.clone(), currentAllowance.clone(), value.clone()],
                    ));
                }
                {
                    let __saved_arith = ctx.arith_mode;
                    ctx.arith_mode = ArithMode::Unchecked;
                    {
                        let __arg_0 = owner.clone();
                        let __arg_1 = spender.clone();
                        let __arg_2 = {
                            let __l = currentAllowance.clone();
                            let __r = value.clone();
                            arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                        };
                        let __arg_3 = Value::Bool(false);
                        self._approve_40823(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                    };
                    ctx.arith_mode = __saved_arith;
                }
            }
        }
        Ok(())
    }
    pub fn __IERC20Metadata_name_41657(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "name")));
    }
    pub fn __IERC20Metadata_symbol_41663(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "symbol")));
    }
    pub fn __IERC20Metadata_decimals_41669(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "decimals")));
    }
    pub fn __IERC20_total_supply_40899(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "totalSupply")));
    }
    pub fn __IERC20_balance_of_40907(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "balanceOf")));
    }
    pub fn __IERC20_transfer_40917(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "transfer")));
    }
    pub fn __IERC20_allowance_40927(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "allowance")));
    }
    pub fn __IERC20_approve_40937(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "approve")));
    }
    pub fn __IERC20_transfer_from_40949(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFrom"
        )));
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
    pub fn emit_market_addition_submitted_62523(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        cap: &Value,
        validAt: &Value,
    ) {
        events::emit_event(
            ctx,
            "MarketAdditionSubmitted",
            "",
            &[("market", market.clone())],
            &[("cap", cap.clone()), ("validAt", validAt.clone())],
        );
    }
    pub fn emit_market_addition_accepted_62530(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        cap: &Value,
    ) {
        events::emit_event(
            ctx,
            "MarketAdditionAccepted",
            "",
            &[("market", market.clone())],
            &[("cap", cap.clone())],
        );
    }
    pub fn emit_market_removal_submitted_62537(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        validAt: &Value,
    ) {
        events::emit_event(
            ctx,
            "MarketRemovalSubmitted",
            "",
            &[("market", market.clone())],
            &[("validAt", validAt.clone())],
        );
    }
    pub fn emit_market_removal_accepted_62542(&self, ctx: &mut ExecCtx, market: &Value) {
        events::emit_event(
            ctx,
            "MarketRemovalAccepted",
            "",
            &[("market", market.clone())],
            &[],
        );
    }
    pub fn emit_market_limit_update_submitted_62551(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        newCap: &Value,
        validAt: &Value,
    ) {
        events::emit_event(
            ctx,
            "MarketLimitUpdateSubmitted",
            "",
            &[("market", market.clone())],
            &[("newCap", newCap.clone()), ("validAt", validAt.clone())],
        );
    }
    pub fn emit_market_limit_update_accepted_62558(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        newCap: &Value,
    ) {
        events::emit_event(
            ctx,
            "MarketLimitUpdateAccepted",
            "",
            &[("market", market.clone())],
            &[("newCap", newCap.clone())],
        );
    }
    pub fn emit_delay_change_submitted_62564(
        &self,
        ctx: &mut ExecCtx,
        newDelay: &Value,
        validAt: &Value,
    ) {
        events::emit_event(
            ctx,
            "DelayChangeSubmitted",
            "",
            &[],
            &[("newDelay", newDelay.clone()), ("validAt", validAt.clone())],
        );
    }
    pub fn emit_delay_change_accepted_62568(&self, ctx: &mut ExecCtx, newDelay: &Value) {
        events::emit_event(
            ctx,
            "DelayChangeAccepted",
            "",
            &[],
            &[("newDelay", newDelay.clone())],
        );
    }
    pub fn emit_market_reallocated_deposit_62575(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        deposited: &Value,
    ) {
        events::emit_event(
            ctx,
            "MarketReallocatedDeposit",
            "",
            &[("market", market.clone())],
            &[("deposited", deposited.clone())],
        );
    }
    pub fn emit_market_reallocated_withdraw_62582(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        withdrawn: &Value,
    ) {
        events::emit_event(
            ctx,
            "MarketReallocatedWithdraw",
            "",
            &[("market", market.clone())],
            &[("withdrawn", withdrawn.clone())],
        );
    }
    pub fn ERROR_REENTRANCYGUARDREENTRANTCALL() -> [u8; 4] {
        abi::function_selector("ReentrancyGuardReentrantCall()")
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
    pub fn ERROR_ERC4626EXCEEDEDMAXDEPOSIT() -> [u8; 4] {
        abi::function_selector("ERC4626ExceededMaxDeposit(address,uint256,uint256)")
    }
    pub fn ERROR_ERC4626EXCEEDEDMAXMINT() -> [u8; 4] {
        abi::function_selector("ERC4626ExceededMaxMint(address,uint256,uint256)")
    }
    pub fn ERROR_ERC4626EXCEEDEDMAXWITHDRAW() -> [u8; 4] {
        abi::function_selector("ERC4626ExceededMaxWithdraw(address,uint256,uint256)")
    }
    pub fn ERROR_ERC4626EXCEEDEDMAXREDEEM() -> [u8; 4] {
        abi::function_selector("ERC4626ExceededMaxRedeem(address,uint256,uint256)")
    }
    pub fn emit_deposit_40071(
        &self,
        ctx: &mut ExecCtx,
        sender: &Value,
        owner: &Value,
        assets: &Value,
        shares: &Value,
    ) {
        events::emit_event(
            ctx,
            "Deposit",
            "",
            &[("sender", sender.clone()), ("owner", owner.clone())],
            &[("assets", assets.clone()), ("shares", shares.clone())],
        );
    }
    pub fn emit_withdraw_40083(
        &self,
        ctx: &mut ExecCtx,
        sender: &Value,
        receiver: &Value,
        owner: &Value,
        assets: &Value,
        shares: &Value,
    ) {
        events::emit_event(
            ctx,
            "Withdraw",
            "",
            &[
                ("sender", sender.clone()),
                ("receiver", receiver.clone()),
                ("owner", owner.clone()),
            ],
            &[("assets", assets.clone()), ("shares", shares.clone())],
        );
    }
    pub fn ERROR_ERC20INSUFFICIENTBALANCE() -> [u8; 4] {
        abi::function_selector("ERC20InsufficientBalance(address,uint256,uint256)")
    }
    pub fn ERROR_ERC20INVALIDSENDER() -> [u8; 4] {
        abi::function_selector("ERC20InvalidSender(address)")
    }
    pub fn ERROR_ERC20INVALIDRECEIVER() -> [u8; 4] {
        abi::function_selector("ERC20InvalidReceiver(address)")
    }
    pub fn ERROR_ERC20INSUFFICIENTALLOWANCE() -> [u8; 4] {
        abi::function_selector("ERC20InsufficientAllowance(address,uint256,uint256)")
    }
    pub fn ERROR_ERC20INVALIDAPPROVER() -> [u8; 4] {
        abi::function_selector("ERC20InvalidApprover(address)")
    }
    pub fn ERROR_ERC20INVALIDSPENDER() -> [u8; 4] {
        abi::function_selector("ERC20InvalidSpender(address)")
    }
    pub fn emit_transfer_40884(&self, ctx: &mut ExecCtx, from: &Value, to: &Value, value: &Value) {
        events::emit_event(
            ctx,
            "Transfer",
            "",
            &[("from", from.clone()), ("to", to.clone())],
            &[("value", value.clone())],
        );
    }
    pub fn emit_approval_40893(
        &self,
        ctx: &mut ExecCtx,
        owner: &Value,
        spender: &Value,
        value: &Value,
    ) {
        events::emit_event(
            ctx,
            "Approval",
            "",
            &[("owner", owner.clone()), ("spender", spender.clone())],
            &[("value", value.clone())],
        );
    }
    pub fn __get_dec_offset(&self) -> Value {
        self.dec_offset.clone()
    }
    pub fn __get_wad(&self) -> Value {
        Self::WAD()
    }
    pub fn __get_min_delay(&self) -> Value {
        Self::MIN_DELAY()
    }
    pub fn __get_max_delay(&self) -> Value {
        Self::MAX_DELAY()
    }
    pub fn __get_delay(&self) -> Value {
        self.delay.clone()
    }
    pub fn __get_pending_delay(&self) -> Value {
        self.pending_delay.clone()
    }
    pub fn __get_markets(&self, __key0: Value) -> Value {
        array::value_array_get(&self.markets.clone(), &__key0).unwrap_or(Value::Default)
    }
    pub fn __get_market_info(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.market_info.clone(), &__key0)
    }
    pub fn __get_pending_market_addition(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.pending_market_addition.clone(), &__key0)
    }
    pub fn __get_pending_market_limit(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.pending_market_limit.clone(), &__key0)
    }
    pub fn __get_idle_market(&self) -> Value {
        self.idle_market.clone()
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
            [236u8, 44u8, 144u8, 22u8] => {
                let __result = self.get_markets_54883(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [94u8, 196u8, 146u8, 111u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.submit_market_addition_54971(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [215u8, 15u8, 187u8, 144u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.accept_market_addition_55096(ctx, __p0)?;
                Ok(vec![])
            }
            [88u8, 151u8, 160u8, 109u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.submit_market_removal_55165(ctx, __p0)?;
                Ok(vec![])
            }
            [67u8, 235u8, 145u8, 169u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.accept_market_removal_55318(ctx, __p0)?;
                Ok(vec![])
            }
            [106u8, 170u8, 34u8, 115u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.submit_market_limit_update_55369(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [146u8, 166u8, 235u8, 12u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.accept_market_limit_update_55422(ctx, __p0)?;
                Ok(vec![])
            }
            [179u8, 130u8, 30u8, 217u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.submit_delay_change_55475(ctx, __p0)?;
                Ok(vec![])
            }
            [150u8, 55u8, 140u8, 64u8] => {
                self.accept_delay_change_55511(ctx)?;
                Ok(vec![])
            }
            [190u8, 156u8, 88u8, 0u8] => {
                let __types = vec![abi::AbiType::Array(Box::new(abi::AbiType::Tuple(vec![
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                ])))];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize]
                    .clone()
                    .wrap_tuples_as_structs(&["market", "assets"]);
                self.reallocate_55716(ctx, __p0)?;
                Ok(vec![])
            }
            [150u8, 114u8, 227u8, 186u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.market_balance_55750(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [110u8, 85u8, 63u8, 101u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.deposit_55778(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [148u8, 191u8, 128u8, 77u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.mint_55806(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [180u8, 96u8, 175u8, 148u8] => {
                let __types = vec![
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __result = self.withdraw_55846(ctx, __p0, __p1, __p2)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [186u8, 8u8, 118u8, 82u8] => {
                let __types = vec![
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __result = self.redeem_55886(ctx, __p0, __p1, __p2)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [1u8, 225u8, 209u8, 20u8] => {
                let __result = self.total_assets_55924(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [49u8, 60u8, 229u8, 103u8] => {
                let __result = self.decimals_56158(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [57u8, 240u8, 33u8, 72u8] => {
                let __result = self.__get_dec_offset();
                Ok(abi::abi_encode_return(&__result))
            }
            [106u8, 20u8, 96u8, 36u8] => {
                let __result = self.__get_wad();
                Ok(abi::abi_encode_return(&__result))
            }
            [159u8, 129u8, 174u8, 215u8] => {
                let __result = self.__get_min_delay();
                Ok(abi::abi_encode_return(&__result))
            }
            [65u8, 37u8, 255u8, 144u8] => {
                let __result = self.__get_max_delay();
                Ok(abi::abi_encode_return(&__result))
            }
            [106u8, 66u8, 184u8, 248u8] => {
                let __result = self.__get_delay();
                Ok(abi::abi_encode_return(&__result))
            }
            [76u8, 168u8, 240u8, 237u8] => {
                let __result = self.__get_pending_delay();
                Ok(abi::abi_encode_return(&__result))
            }
            [177u8, 40u8, 62u8, 119u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_markets(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [196u8, 53u8, 19u8, 134u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_market_info(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [113u8, 75u8, 75u8, 167u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_pending_market_addition(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [103u8, 162u8, 100u8, 157u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_pending_market_limit(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [160u8, 93u8, 34u8, 177u8] => {
                let __result = self.__get_idle_market();
                Ok(abi::abi_encode_return(&__result))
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
            [56u8, 213u8, 46u8, 15u8] => {
                let __result = self.asset_41132(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [198u8, 230u8, 245u8, 146u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.convert_to_shares_41166(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [7u8, 162u8, 209u8, 58u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.convert_to_assets_41182(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [64u8, 45u8, 38u8, 125u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.max_deposit_41197(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [198u8, 61u8, 117u8, 182u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.max_mint_41212(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [206u8, 150u8, 203u8, 119u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.max_withdraw_41230(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [217u8, 5u8, 119u8, 126u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.max_redeem_41243(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [239u8, 139u8, 48u8, 247u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.preview_deposit_41259(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [179u8, 215u8, 246u8, 185u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.preview_mint_41275(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [10u8, 40u8, 164u8, 119u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.preview_withdraw_41291(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [76u8, 218u8, 213u8, 6u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.preview_redeem_41307(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [6u8, 253u8, 222u8, 3u8] => {
                let __result = self.name_40418(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [149u8, 216u8, 155u8, 65u8] => {
                let __result = self.symbol_40427(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [24u8, 22u8, 13u8, 221u8] => {
                let __result = self.total_supply_40445(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [112u8, 160u8, 130u8, 49u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.balance_of_40458(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [169u8, 5u8, 156u8, 187u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.transfer_40482(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [221u8, 98u8, 237u8, 62u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.allowance_40499(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [9u8, 94u8, 167u8, 179u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.approve_40523(ctx, __p0, __p1)?;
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
                let __result = self.transfer_from_40555(ctx, __p0, __p1, __p2)?;
                Ok(abi::abi_encode_return(&__result))
            }
            _ => Err(Revert::error("unknown selector")),
        }
    }
}
impl calls::CallHandler for InvestmentVault {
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
impl recon_transpile::dsl::Constructable for InvestmentVault {
    fn construct(&mut self, ctx: &mut ExecCtx, args: Vec<Value>) -> EngineResult<()> {
        self.__constructor(
            ctx,
            args[0].clone(),
            args[1].clone(),
            args[2].clone(),
            args[3].clone(),
            args[4].clone(),
            args[5].clone(),
        )
    }
}
impl Default for InvestmentVault {
    fn default() -> Self {
        Self::new()
    }
}
pub struct InvestmentVaultApi {
    pub addr: Address,
}
impl recon_transpile::dsl::ContractApi for InvestmentVaultApi {
    type Handler = InvestmentVault;
    fn at(addr: Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> Address {
        self.addr
    }
}
impl InvestmentVaultApi {
    pub fn get_markets(&self) -> recon_transpile::dsl::TypedCallBuilder<Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getMarkets()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn submit_market_addition(
        &self,
        p0: Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "submitMarketAddition(address,uint256)",
        )
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn accept_market_addition(
        &self,
        p0: Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "acceptMarketAddition(address)")
                .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn submit_market_removal(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "submitMarketRemoval(address)")
                .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn accept_market_removal(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "acceptMarketRemoval(address)")
                .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn submit_market_limit_update(
        &self,
        p0: Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "submitMarketLimitUpdate(address,uint256)",
        )
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn accept_market_limit_update(
        &self,
        p0: Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "acceptMarketLimitUpdate(address)")
                .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn submit_delay_change(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "submitDelayChange(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn accept_delay_change(&self) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "acceptDelayChange()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn reallocate(&self, p0: Value) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "reallocate((address,uint256)[])")
                .args(vec![p0]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn market_balance(
        &self,
        p0: Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<(U256, U256)> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "marketBalance(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn deposit(&self, p0: U256, p1: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "deposit(uint256,address)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn mint(&self, p0: U256, p1: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "mint(uint256,address)").args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn withdraw(
        &self,
        p0: U256,
        p1: Address,
        p2: Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "withdraw(uint256,address,address)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                    sol_sym_engine::value::IntoValue::into_value(p2),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn redeem(
        &self,
        p0: U256,
        p1: Address,
        p2: Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "redeem(uint256,address,address)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                    sol_sym_engine::value::IntoValue::into_value(p2),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn total_assets(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "totalAssets()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn decimals(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "decimals()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn dec_offset(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "DEC_OFFSET()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn wad(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "WAD()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn min_delay(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "MIN_DELAY()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_delay(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "MAX_DELAY()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn delay(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "delay()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn pending_delay(&self) -> recon_transpile::dsl::TypedCallBuilder<PendingChange::Returns> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "pendingDelay()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn markets(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "markets(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn market_info(
        &self,
        p0: Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<MarketInfo::Returns> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "marketInfo(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn pending_market_addition(
        &self,
        p0: Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<PendingChange::Returns> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "pendingMarketAddition(address)")
                .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn pending_market_limit(
        &self,
        p0: Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<PendingChange::Returns> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "pendingMarketLimit(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn idle_market(&self) -> recon_transpile::dsl::TypedCallBuilder<Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "idleMarket()");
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
    pub fn asset(&self) -> recon_transpile::dsl::TypedCallBuilder<Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "asset()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn convert_to_shares(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "convertToShares(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn convert_to_assets(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "convertToAssets(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_deposit(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "maxDeposit(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_mint(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "maxMint(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_withdraw(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "maxWithdraw(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_redeem(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "maxRedeem(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn preview_deposit(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "previewDeposit(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn preview_mint(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "previewMint(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn preview_withdraw(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "previewWithdraw(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn preview_redeem(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "previewRedeem(uint256)")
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
    pub fn total_supply(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "totalSupply()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn balance_of(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "balanceOf(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer(&self, p0: Address, p1: U256) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "transfer(address,uint256)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn allowance(
        &self,
        p0: Address,
        p1: Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "allowance(address,address)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn approve(&self, p0: Address, p1: U256) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "approve(address,uint256)")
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
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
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
}
