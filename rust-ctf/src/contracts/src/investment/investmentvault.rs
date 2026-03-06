use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: erc4626 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: access :: ownable :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: reentrancyguard :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: math :: math :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: utils :: safeerc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ; pub use crate :: contracts :: src :: interfaces :: iinvestmentvault :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: ierc4626 :: * ; use crate :: contracts :: src :: interfaces :: iidlemarket :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: storageslot :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: erc20 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: lowlevelcall :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: memory :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: draft_ierc6093 :: * ;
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
            __Ownable__owner: Value::Address(alloy_primitives::Address::ZERO),
            dec_offset: Value::uint(8u16, U256::ZERO),
            delay: Value::uint(256u16, U256::ZERO),
            pending_delay: PendingChange::default(),
            markets: Value::Array(Vec::new()),
            market_info: mapping::value_mapping_default(),
            pending_market_addition: mapping::value_mapping_default(),
            pending_market_limit: mapping::value_mapping_default(),
            idle_market: Value::Default,
        }
    }
    pub fn WAD() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(256u16, {
                let __s: &str = "1000000000000000000";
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
    pub fn MIN_DELAY() -> Value {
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
    pub fn MAX_DELAY() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(256u16, {
                let __s: &str = "2592000";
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
        mut _owner: Value,
        mut _initialDelay: Value,
        mut _asset: Value,
        mut _name: Value,
        mut _symbol: Value,
        mut _idleMarket: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut initialOwner = _owner.clone();
        let mut asset_ = _asset.clone();
        let mut name_ = _name.clone();
        let mut symbol_ = _symbol.clone();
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
                let __tup_129 = {
                    let __arg_0 = asset_.clone();
                    self.__ERC4626__try_get_asset_decimals_41225(ctx, __arg_0)?
                };
                let mut success = __tup_129.tuple_get(0usize);
                let mut assetDecimals = __tup_129.tuple_get(1usize);
                self.__ERC4626__underlying_decimals = if (success.clone()).is_true() {
                    assetDecimals.clone()
                } else {
                    Value::int(256u16, {
                        let __s: &str = "18";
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
                self.__ERC4626__asset = asset_.clone();
            }
        }
        {
            let mut initialOwner = _owner.clone();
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
            if !(comparison::ne(
                &cast::uint_to_address(&(_asset.clone()))?,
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
                    Value::String("Zero asset address".to_string()).to_string_val(),
                ));
            };
            if !(comparison::ne(
                &cast::uint_to_address(&(_idleMarket.clone()))?,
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
                &Value::int(256u16, {
                    let __s: &str = "18";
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
                &assetDecimals.clone(),
                true,
            ))
            .is_true()
            {
                cast::cast_uint(
                    &({
                        let __l = Value::int(256u16, {
                            let __s: &str = "18";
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
                        let __r = assetDecimals.clone();
                        arithmetic::sub(ctx, &__l, &__r, 8u16, false)?
                    }),
                    8u16,
                )?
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
                array::sync_push_to_storage(ctx, &self.markets.clone(), U256::from(9))?;
                Value::Default
            };
            {
                let __val = {
                    let mut __map = IndexMap::new();
                    __map.insert("cap".to_string(), Value::uint(256, U256::MAX));
                    __map.insert("enabled".to_string(), Value::Bool(true));
                    __map.insert(
                        "pendingRemovalTimestamp".to_string(),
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
                SafeERC20::force_approve_42065(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn get_markets_56655(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(self.markets.clone());
        }
        Ok(Value::Default)
    }
    pub fn submit_market_addition_56743(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
        mut cap: Value,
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
                    if !(comparison::ne(
                        &cast::uint_to_address(&(market.clone()))?,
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
                        &{ self.asset_41252(ctx)? },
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
                    {
                        let __emit_arg_0 = market.clone();
                        let __emit_arg_1 = cap.clone();
                        let __emit_arg_2 = {
                            let __l = ctx.block_timestamp();
                            let __r = self.delay.clone();
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        };
                        self.emit_market_addition_submitted_64295(
                            ctx,
                            &__emit_arg_0,
                            &__emit_arg_1,
                            &__emit_arg_2,
                        )?;
                    }
                }
            }
        }
        Ok(())
    }
    pub fn accept_market_addition_56868(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_1: {
                    {
                        self._check_owner_40002(ctx)?
                    };
                    {
                        {
                            {
                                self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                            };
                            #[allow(unreachable_code)]
                            let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                                {
                                    let mut pending: Value = mapping::value_mapping_get(
                                        &self.pending_market_addition.clone(),
                                        &market.clone(),
                                    );
                                    if !(comparison::ne(
                                        &(pending.clone()).get_field("validAt"),
                                        &Value::int(256u16, {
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
                                        }),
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
                                                Value::int(256u16, {
                                                    let __s: &str = "0";
                                                    if __s.starts_with('-') {
                                                        let __abs =
                                                            U256::from_str_radix(&__s[1..], 10)
                                                                .unwrap_or(U256::ZERO);
                                                        I256::from_raw(
                                                            U256::ZERO.wrapping_sub(__abs),
                                                        )
                                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                                        I256::try_from(__v).unwrap()
                                                    } else {
                                                        let __u = U256::from_str_radix(__s, 10)
                                                            .unwrap_or(U256::ZERO);
                                                        I256::from_raw(__u)
                                                    }
                                                }),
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
                                        Value::Uint { val, .. } if !val.is_zero() => {
                                            Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                                        }
                                        _ => Value::uint(256, U256::ZERO),
                                    };
                                    if !(Value::Bool(
                                        (comparison::gt(
                                            &len.clone(),
                                            &Value::int(256u16, {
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
                                            }),
                                            false,
                                        ))
                                        .is_true()
                                            && (comparison::eq(
                                                &cast::uint_to_address(
                                                    &(array::value_array_get(
                                                        &self.markets.clone(),
                                                        &{
                                                            let __l = len.clone();
                                                            let __r = Value::int(256u16, {
                                                                let __s: &str = "1";
                                                                if __s.starts_with('-') {
                                                                    let __abs =
                                                                        U256::from_str_radix(
                                                                            &__s[1..],
                                                                            10,
                                                                        )
                                                                        .unwrap_or(U256::ZERO);
                                                                    I256::from_raw(
                                                                        U256::ZERO
                                                                            .wrapping_sub(__abs),
                                                                    )
                                                                } else if let Ok(__v) =
                                                                    __s.parse::<i128>()
                                                                {
                                                                    I256::try_from(__v).unwrap()
                                                                } else {
                                                                    let __u = U256::from_str_radix(
                                                                        __s, 10,
                                                                    )
                                                                    .unwrap_or(U256::ZERO);
                                                                    I256::from_raw(__u)
                                                                }
                                                            });
                                                            arithmetic::sub(
                                                                ctx, &__l, &__r, 256u16, false,
                                                            )?
                                                        },
                                                        &mut ctx.mem,
                                                    )?),
                                                )?,
                                                &cast::uint_to_address(
                                                    &(self.idle_market.clone()),
                                                )?,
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
                                        let _ = array::value_array_push(
                                            &mut self.markets,
                                            market.clone(),
                                        );
                                        array::sync_push_to_storage(
                                            ctx,
                                            &self.markets.clone(),
                                            U256::from(9),
                                        )?;
                                        Value::Default
                                    };
                                    {
                                        let __val = market.clone();
                                        array::value_array_set(
                                            &mut self.markets,
                                            &{
                                                let __l = len.clone();
                                                let __r = Value::int(256u16, {
                                                    let __s: &str = "1";
                                                    if __s.starts_with('-') {
                                                        let __abs =
                                                            U256::from_str_radix(&__s[1..], 10)
                                                                .unwrap_or(U256::ZERO);
                                                        I256::from_raw(
                                                            U256::ZERO.wrapping_sub(__abs),
                                                        )
                                                    } else if let Ok(__v) = __s.parse::<i128>() {
                                                        I256::try_from(__v).unwrap()
                                                    } else {
                                                        let __u = U256::from_str_radix(__s, 10)
                                                            .unwrap_or(U256::ZERO);
                                                        I256::from_raw(__u)
                                                    }
                                                });
                                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                            },
                                            __val.clone(),
                                            &mut ctx.mem,
                                        )?;
                                    };
                                    {
                                        let __val =
                                            cast::uint_to_address(&(self.idle_market.clone()))?;
                                        array::value_array_set(
                                            &mut self.markets,
                                            &len.clone(),
                                            __val.clone(),
                                            &mut ctx.mem,
                                        )?;
                                    };
                                    {
                                        let __arg_0 = { self.asset_41252(ctx)? };
                                        let __arg_1 = cast::uint_to_address(&(market.clone()))?;
                                        let __arg_2 = Value::uint(256, U256::MAX);
                                        SafeERC20::force_approve_42065(
                                            ctx, __arg_0, __arg_1, __arg_2,
                                        )?
                                    };
                                    {
                                        {
                                            let __val = Value::Default;
                                            mapping::value_mapping_set(
                                                &mut self.pending_market_addition,
                                                &market.clone(),
                                                __val.clone(),
                                            );
                                        };
                                        Value::Default
                                    };
                                    {
                                        let __emit_arg_0 = market.clone();
                                        let __emit_arg_1 = (pending.clone()).get_field("value");
                                        self.emit_market_addition_accepted_64302(
                                            ctx,
                                            &__emit_arg_0,
                                            &__emit_arg_1,
                                        )?;
                                    }
                                }
                                None
                            };
                            {
                                self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                            };
                            if let Some(__rv) = __mod_result {
                                break '__mod_body_1 Some(__rv);
                            }
                        }
                    }
                    None
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(())
    }
    pub fn submit_market_removal_56937(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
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
                    {
                        let __emit_arg_0 = market.clone();
                        let __emit_arg_1 = {
                            let __l = ctx.block_timestamp();
                            let __r = self.delay.clone();
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        };
                        self.emit_market_removal_submitted_64309(
                            ctx,
                            &__emit_arg_0,
                            &__emit_arg_1,
                        )?;
                    }
                }
            }
        }
        Ok(())
    }
    pub fn accept_market_removal_57090(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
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
                    let mut removalTime: Value =
                        (mapping::value_mapping_get(&self.market_info.clone(), &market.clone()))
                            .get_field("pendingRemovalTimestamp");
                    if !(comparison::ne(
                        &removalTime.clone(),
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
                        Value::Uint { val, .. } if !val.is_zero() => {
                            Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                        }
                        _ => Value::uint(256, U256::ZERO),
                    };
                    if !(comparison::gt(
                        &len.clone(),
                        &Value::int(256u16, {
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
                        }),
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
                            &(array::value_array_get(
                                &self.markets.clone(),
                                &{
                                    let __l = len.clone();
                                    let __r = Value::int(256u16, {
                                        let __s: &str = "1";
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
                                    });
                                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                },
                                &mut ctx.mem,
                            )?),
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
                        let mut i: Value = Value::int(256u16, {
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
                        '__for_loop_0: loop {
                            if !({
                                let __c = comparison::lt(
                                    &i.clone(),
                                    &{
                                        let __l = len.clone();
                                        let __r = Value::int(256u16, {
                                            let __s: &str = "1";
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
                                        });
                                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                    },
                                    false,
                                );
                                __c.is_true()
                            }) {
                                break;
                            }
                            '__for_body_0: {
                                {
                                    if (comparison::eq(
                                        &array::value_array_get(
                                            &self.markets.clone(),
                                            &i.clone(),
                                            &mut ctx.mem,
                                        )?,
                                        &market.clone(),
                                    ))
                                    .is_true()
                                    {
                                        {
                                            let __val = array::value_array_get(
                                                &self.markets.clone(),
                                                &{
                                                    let __l = len.clone();
                                                    let __r = Value::int(256u16, {
                                                        let __s: &str = "2";
                                                        if __s.starts_with('-') {
                                                            let __abs =
                                                                U256::from_str_radix(&__s[1..], 10)
                                                                    .unwrap_or(U256::ZERO);
                                                            I256::from_raw(
                                                                U256::ZERO.wrapping_sub(__abs),
                                                            )
                                                        } else if let Ok(__v) = __s.parse::<i128>()
                                                        {
                                                            I256::try_from(__v).unwrap()
                                                        } else {
                                                            let __u = U256::from_str_radix(__s, 10)
                                                                .unwrap_or(U256::ZERO);
                                                            I256::from_raw(__u)
                                                        }
                                                    });
                                                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                                },
                                                &mut ctx.mem,
                                            )?;
                                            array::value_array_set(
                                                &mut self.markets,
                                                &i.clone(),
                                                __val.clone(),
                                                &mut ctx.mem,
                                            )?;
                                        };
                                        {
                                            let __val = array::value_array_get(
                                                &self.markets.clone(),
                                                &{
                                                    let __l = len.clone();
                                                    let __r = Value::int(256u16, {
                                                        let __s: &str = "1";
                                                        if __s.starts_with('-') {
                                                            let __abs =
                                                                U256::from_str_radix(&__s[1..], 10)
                                                                    .unwrap_or(U256::ZERO);
                                                            I256::from_raw(
                                                                U256::ZERO.wrapping_sub(__abs),
                                                            )
                                                        } else if let Ok(__v) = __s.parse::<i128>()
                                                        {
                                                            I256::try_from(__v).unwrap()
                                                        } else {
                                                            let __u = U256::from_str_radix(__s, 10)
                                                                .unwrap_or(U256::ZERO);
                                                            I256::from_raw(__u)
                                                        }
                                                    });
                                                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                                },
                                                &mut ctx.mem,
                                            )?;
                                            array::value_array_set(
                                                &mut self.markets,
                                                &{
                                                    let __l = len.clone();
                                                    let __r = Value::int(256u16, {
                                                        let __s: &str = "2";
                                                        if __s.starts_with('-') {
                                                            let __abs =
                                                                U256::from_str_radix(&__s[1..], 10)
                                                                    .unwrap_or(U256::ZERO);
                                                            I256::from_raw(
                                                                U256::ZERO.wrapping_sub(__abs),
                                                            )
                                                        } else if let Ok(__v) = __s.parse::<i128>()
                                                        {
                                                            I256::try_from(__v).unwrap()
                                                        } else {
                                                            let __u = U256::from_str_radix(__s, 10)
                                                                .unwrap_or(U256::ZERO);
                                                            I256::from_raw(__u)
                                                        }
                                                    });
                                                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                                },
                                                __val.clone(),
                                                &mut ctx.mem,
                                            )?;
                                        };
                                        {
                                            let __pop_result =
                                                array::value_array_pop(&mut self.markets)?;
                                            array::sync_pop_to_storage(
                                                ctx,
                                                &self.markets.clone(),
                                                U256::from(9),
                                            )?;
                                            __pop_result
                                        };
                                        break '__for_loop_0;
                                    }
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
                        let __arg_0 = { self.asset_41252(ctx)? };
                        let __arg_1 = cast::uint_to_address(&(market.clone()))?;
                        let __arg_2 = Value::int(256u16, {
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
                        SafeERC20::force_approve_42065(ctx, __arg_0, __arg_1, __arg_2)?
                    };
                    {
                        {
                            let __val = Value::Default;
                            mapping::value_mapping_set(
                                &mut self.market_info,
                                &market.clone(),
                                __val.clone(),
                            );
                        };
                        Value::Default
                    };
                    {
                        let __emit_arg_0 = market.clone();
                        self.emit_market_removal_accepted_64314(ctx, &__emit_arg_0)?;
                    }
                }
            }
        }
        Ok(())
    }
    pub fn submit_market_limit_update_57141(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
        mut newCap: Value,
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
                    {
                        let __emit_arg_0 = market.clone();
                        let __emit_arg_1 = newCap.clone();
                        let __emit_arg_2 = {
                            let __l = ctx.block_timestamp();
                            let __r = self.delay.clone();
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        };
                        self.emit_market_limit_update_submitted_64323(
                            ctx,
                            &__emit_arg_0,
                            &__emit_arg_1,
                            &__emit_arg_2,
                        )?;
                    }
                }
            }
        }
        Ok(())
    }
    pub fn accept_market_limit_update_57194(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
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
                    let mut pending: Value = mapping::value_mapping_get(
                        &self.pending_market_limit.clone(),
                        &market.clone(),
                    );
                    if !(comparison::ne(
                        &(pending.clone()).get_field("validAt"),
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
                            let __val = Value::Default;
                            mapping::value_mapping_set(
                                &mut self.pending_market_limit,
                                &market.clone(),
                                __val.clone(),
                            );
                        };
                        Value::Default
                    };
                    {
                        let __emit_arg_0 = market.clone();
                        let __emit_arg_1 = (pending.clone()).get_field("value");
                        self.emit_market_limit_update_accepted_64330(
                            ctx,
                            &__emit_arg_0,
                            &__emit_arg_1,
                        )?;
                    }
                }
            }
        }
        Ok(())
    }
    pub fn submit_delay_change_57247(
        &mut self,
        ctx: &mut ExecCtx,
        mut newDelay: Value,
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
                    {
                        let __emit_arg_0 = newDelay.clone();
                        let __emit_arg_1 = {
                            let __l = ctx.block_timestamp();
                            let __r = self.delay.clone();
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        };
                        self.emit_delay_change_submitted_64336(ctx, &__emit_arg_0, &__emit_arg_1)?;
                    }
                }
            }
        }
        Ok(())
    }
    pub fn accept_delay_change_57283(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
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
                    if !(comparison::ne(
                        &(self.pending_delay.clone()).get_field("validAt"),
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
                        self.pending_delay = Value::Default;
                        Value::Default
                    };
                    {
                        let __emit_arg_0 = self.delay.clone();
                        self.emit_delay_change_accepted_64340(ctx, &__emit_arg_0)?;
                    }
                }
            }
        }
        Ok(())
    }
    pub fn reallocate_57488(
        &mut self,
        ctx: &mut ExecCtx,
        mut allocations: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_1: {
                    {
                        self._check_owner_40002(ctx)?
                    };
                    {
                        {
                            {
                                self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                            };
                            #[allow(unreachable_code)]
                            let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                                {
                                    let mut totalWithdrawn: Value = Value::uint(256u16, U256::ZERO);
                                    let mut totalDeposited: Value = Value::uint(256u16, U256::ZERO);
                                    {
                                        let mut i: Value = Value::int(256u16, {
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
                                        });
                                        '__for_loop_0: loop {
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
                                                        Value::Uint { val, .. }
                                                            if !val.is_zero() =>
                                                        {
                                                            Value::uint(
                                                                256,
                                                                yul_ops::mload(&mut ctx.mem, *val),
                                                            )
                                                        }
                                                        _ => Value::uint(256, U256::ZERO),
                                                    },
                                                    false,
                                                );
                                                __c.is_true()
                                            }) {
                                                break;
                                            }
                                            '__for_body_0: {
                                                {
                                                    let mut alloc: Value = array::value_array_get(
                                                        &allocations.clone(),
                                                        &i.clone(),
                                                        &mut ctx.mem,
                                                    )?;
                                                    let __tup_130 = {
                                                        let __arg_0 =
                                                            (alloc.clone()).get_field("market");
                                                        self.market_balance_57522(ctx, __arg_0)?
                                                    };
                                                    let mut currentAssets =
                                                        __tup_130.tuple_get(0usize);
                                                    if (comparison::eq(
                                                        &(alloc.clone()).get_field("assets"),
                                                        &Value::uint(256, U256::MAX),
                                                    ))
                                                    .is_true()
                                                    {
                                                        let mut toDeposit: Value = {
                                                            let __l = totalWithdrawn.clone();
                                                            let __r = totalDeposited.clone();
                                                            arithmetic::sub(
                                                                ctx, &__l, &__r, 256u16, false,
                                                            )?
                                                        };
                                                        if (comparison::gt(
                                                            &toDeposit.clone(),
                                                            &Value::int(256u16, {
                                                                let __s: &str = "0";
                                                                if __s.starts_with('-') {
                                                                    let __abs =
                                                                        U256::from_str_radix(
                                                                            &__s[1..],
                                                                            10,
                                                                        )
                                                                        .unwrap_or(U256::ZERO);
                                                                    I256::from_raw(
                                                                        U256::ZERO
                                                                            .wrapping_sub(__abs),
                                                                    )
                                                                } else if let Ok(__v) =
                                                                    __s.parse::<i128>()
                                                                {
                                                                    I256::try_from(__v).unwrap()
                                                                } else {
                                                                    let __u = U256::from_str_radix(
                                                                        __s, 10,
                                                                    )
                                                                    .unwrap_or(U256::ZERO);
                                                                    I256::from_raw(__u)
                                                                }
                                                            }),
                                                            false,
                                                        ))
                                                        .is_true()
                                                        {
                                                            let mut info: Value =
                                                                mapping::value_mapping_get(
                                                                    &self.market_info.clone(),
                                                                    &(alloc.clone())
                                                                        .get_field("market"),
                                                                );
                                                            if !(comparison::le(
                                                                &{
                                                                    let __l = currentAssets.clone();
                                                                    let __r = toDeposit.clone();
                                                                    arithmetic::add(
                                                                        ctx, &__l, &__r, 256u16,
                                                                        false,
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
                                                                let __calldata = abi :: abi_encode_with_selector (abi :: function_selector ("deposit(uint256,address)") , & [toDeposit . clone () , cast :: uint_to_address (& (Value :: Address (ctx . this))) ?] ,) ;
                                                                let __result =
                                                                    calls::external_call(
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
                                                                        .unwrap_or(
                                                                            abi::AbiType::Uint(256),
                                                                        )];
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
                                                                let __lhs = totalDeposited.clone();
                                                                let __rhs = toDeposit.clone();
                                                                arithmetic::add(
                                                                    ctx, &__lhs, &__rhs, 256u16,
                                                                    false,
                                                                )?
                                                            };
                                                            {
                                                                let __emit_arg_0 = (alloc.clone())
                                                                    .get_field("market");
                                                                let __emit_arg_1 =
                                                                    toDeposit.clone();
                                                                self . emit_market_reallocated_deposit_64347 (ctx , & __emit_arg_0 , & __emit_arg_1) ? ;
                                                            }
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
                                                                let __r = (alloc.clone())
                                                                    .get_field("assets");
                                                                arithmetic::sub(
                                                                    ctx, &__l, &__r, 256u16, false,
                                                                )?
                                                            };
                                                            {
                                                                let __target = ((alloc.clone())
                                                                    .get_field("market"))
                                                                .to_address();
                                                                let __calldata = abi :: abi_encode_with_selector (abi :: function_selector ("withdraw(uint256,address,address)") , & [toWithdraw . clone () , cast :: uint_to_address (& (Value :: Address (ctx . this))) ? , cast :: uint_to_address (& (Value :: Address (ctx . this))) ?] ,) ;
                                                                let __result =
                                                                    calls::external_call(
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
                                                                        .unwrap_or(
                                                                            abi::AbiType::Uint(256),
                                                                        )];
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
                                                                let __lhs = totalWithdrawn.clone();
                                                                let __rhs = toWithdraw.clone();
                                                                arithmetic::add(
                                                                    ctx, &__lhs, &__rhs, 256u16,
                                                                    false,
                                                                )?
                                                            };
                                                            {
                                                                let __emit_arg_0 = (alloc.clone())
                                                                    .get_field("market");
                                                                let __emit_arg_1 =
                                                                    toWithdraw.clone();
                                                                self . emit_market_reallocated_withdraw_64354 (ctx , & __emit_arg_0 , & __emit_arg_1) ? ;
                                                            }
                                                        } else {
                                                            if (comparison::gt(
                                                                &(alloc.clone())
                                                                    .get_field("assets"),
                                                                &currentAssets.clone(),
                                                                false,
                                                            ))
                                                            .is_true()
                                                            {
                                                                let mut toDeposit: Value = {
                                                                    let __l = (alloc.clone())
                                                                        .get_field("assets");
                                                                    let __r = currentAssets.clone();
                                                                    arithmetic::sub(
                                                                        ctx, &__l, &__r, 256u16,
                                                                        false,
                                                                    )?
                                                                };
                                                                let mut info: Value =
                                                                    mapping::value_mapping_get(
                                                                        &self.market_info.clone(),
                                                                        &(alloc.clone())
                                                                            .get_field("market"),
                                                                    );
                                                                if !(comparison::le(
                                                                    &(alloc.clone())
                                                                        .get_field("assets"),
                                                                    &(info.clone())
                                                                        .get_field("cap"),
                                                                    false,
                                                                ))
                                                                .is_true()
                                                                {
                                                                    return Err(Revert::error(
                                                                        Value::String(
                                                                            "Cap exceeded"
                                                                                .to_string(),
                                                                        )
                                                                        .to_string_val(),
                                                                    ));
                                                                };
                                                                {
                                                                    let __target = ((alloc
                                                                        .clone())
                                                                    .get_field("market"))
                                                                    .to_address();
                                                                    let __calldata = abi :: abi_encode_with_selector (abi :: function_selector ("deposit(uint256,address)") , & [toDeposit . clone () , cast :: uint_to_address (& (Value :: Address (ctx . this))) ?] ,) ;
                                                                    let __result =
                                                                        calls::external_call(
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
                                                                            abi::parse_abi_type(
                                                                                "uint256",
                                                                            )
                                                                            .unwrap_or(
                                                                                abi::AbiType::Uint(
                                                                                    256,
                                                                                ),
                                                                            ),
                                                                        ];
                                                                        let __vals =
                                                                            abi::abi_decode(
                                                                                &__result
                                                                                    .return_data,
                                                                                &__types,
                                                                            )
                                                                            .unwrap_or_default();
                                                                        __vals
                                                                            .into_iter()
                                                                            .next()
                                                                            .unwrap_or(
                                                                                Value::Default,
                                                                            )
                                                                    }
                                                                };
                                                                totalDeposited = {
                                                                    let __lhs =
                                                                        totalDeposited.clone();
                                                                    let __rhs = toDeposit.clone();
                                                                    arithmetic::add(
                                                                        ctx, &__lhs, &__rhs,
                                                                        256u16, false,
                                                                    )?
                                                                };
                                                                {
                                                                    let __emit_arg_0 = (alloc
                                                                        .clone())
                                                                    .get_field("market");
                                                                    let __emit_arg_1 =
                                                                        toDeposit.clone();
                                                                    self . emit_market_reallocated_deposit_64347 (ctx , & __emit_arg_0 , & __emit_arg_1) ? ;
                                                                }
                                                            }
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
                                self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                            };
                            if let Some(__rv) = __mod_result {
                                break '__mod_body_1 Some(__rv);
                            }
                        }
                    }
                    None
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(())
    }
    pub fn market_balance_57522(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
    pub fn deposit_57550(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut shares = Value::uint(256u16, U256::ZERO);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                    {
                        shares =
                            self.__ERC4626_deposit_41468(ctx, assets.clone(), receiver.clone())?;
                        {
                            let __arg_0 = assets.clone();
                            self._supply_funds_57801(ctx, __arg_0)?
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
        Ok(shares)
    }
    pub fn mint_57578(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut assets = Value::uint(256u16, U256::ZERO);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                    {
                        assets =
                            self.__ERC4626_mint_41512(ctx, shares.clone(), receiver.clone())?;
                        {
                            let __arg_0 = assets.clone();
                            self._supply_funds_57801(ctx, __arg_0)?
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
        Ok(assets)
    }
    pub fn withdraw_57618(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
        mut owner_: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut shares = Value::uint(256u16, U256::ZERO);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                    {
                        shares = self.preview_withdraw_41408(ctx, assets.clone())?;
                        {
                            let __arg_0 = assets.clone();
                            self._withdraw_funds_57895(ctx, __arg_0)?
                        };
                        self._withdraw_41736(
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
                    self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(shares)
    }
    pub fn redeem_57658(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
        mut owner_: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut assets = Value::uint(256u16, U256::ZERO);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                    {
                        assets = self.preview_redeem_41424(ctx, shares.clone())?;
                        {
                            let __arg_0 = assets.clone();
                            self._withdraw_funds_57895(ctx, __arg_0)?
                        };
                        self._withdraw_41736(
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
                    self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(assets)
    }
    pub fn total_assets_57696(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut assets = Value::uint(256u16, U256::ZERO);
        {
            let mut length: Value = match &self.markets.clone() {
                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                Value::String(s) => Value::uint(256, U256::from(s.len())),
                Value::Uint { val, .. } if !val.is_zero() => {
                    Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                }
                _ => Value::uint(256, U256::ZERO),
            };
            {
                let mut i: Value = Value::uint(256u16, U256::ZERO);
                '__for_loop_0: loop {
                    if !({
                        let __c = comparison::lt(&i.clone(), &length.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            let mut market: Value = array::value_array_get(
                                &self.markets.clone(),
                                &i.clone(),
                                &mut ctx.mem,
                            )?;
                            assets = {
                                let __lhs = assets.clone();
                                let __rhs = {
                                    let __arg_0 = market.clone();
                                    self._expected_supply_assets_57917(ctx, __arg_0)?
                                };
                                arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                            };
                        }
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
    pub fn _supply_funds_57801(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut remaining: Value = assets.clone();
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
                        let __c = comparison::lt(
                            &i.clone(),
                            &match &self.markets.clone() {
                                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                                Value::String(s) => Value::uint(256, U256::from(s.len())),
                                Value::Uint { val, .. } if !val.is_zero() => {
                                    Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                                }
                                _ => Value::uint(256, U256::ZERO),
                            },
                            false,
                        );
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            let mut market: Value = array::value_array_get(
                                &self.markets.clone(),
                                &i.clone(),
                                &mut ctx.mem,
                            )?;
                            let mut info: Value = mapping::value_mapping_get(
                                &self.market_info.clone(),
                                &market.clone(),
                            );
                            if (Value::Bool(
                                (Value::Bool(!((info.clone()).get_field("enabled")).is_true()))
                                    .is_true()
                                    || (comparison::eq(
                                        &(info.clone()).get_field("cap"),
                                        &Value::int(256u16, {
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
                                        }),
                                    ))
                                    .is_true(),
                            ))
                            .is_true()
                            {
                                break '__for_body_0;
                            }
                            let __tup_131 = {
                                let __arg_0 = market.clone();
                                self.market_balance_57522(ctx, __arg_0)?
                            };
                            let mut currentAssets = __tup_131.tuple_get(0usize);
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
                                })
                            };
                            let mut toDeposit: Value = if (comparison::lt(
                                &availableCap.clone(),
                                &remaining.clone(),
                                false,
                            ))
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
                                let __lhs = remaining.clone();
                                let __rhs = toDeposit.clone();
                                arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                            };
                            if (comparison::eq(
                                &remaining.clone(),
                                &Value::int(256u16, {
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
                            ))
                            .is_true()
                            {
                                break '__for_loop_0;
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
            if !(comparison::eq(
                &remaining.clone(),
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
    pub fn _withdraw_funds_57895(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut remaining: Value = assets.clone();
            {
                let mut i: Value = match &self.markets.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                };
                '__for_loop_0: loop {
                    if !({
                        let __c = comparison::gt(
                            &i.clone(),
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
                        );
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            let mut market: Value = array::value_array_get(
                                &self.markets.clone(),
                                &{
                                    let __l = i.clone();
                                    let __r = Value::int(256u16, {
                                        let __s: &str = "1";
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
                                    });
                                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                },
                                &mut ctx.mem,
                            )?;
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
                                &Value::int(256u16, {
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
                                false,
                            ))
                            .is_true()
                            {
                                match (|| -> EngineResult<Value> {
                                    Ok({
                                        let __target = (market.clone()).to_address();
                                        let __calldata = abi::abi_encode_with_selector(
                                            abi::function_selector(
                                                "withdraw(uint256,address,address)",
                                            ),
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
                                            let __lhs = remaining.clone();
                                            let __rhs = toWithdraw.clone();
                                            arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                                        };
                                    }
                                    Err(__e) => {}
                                }
                            }
                            if (comparison::eq(
                                &remaining.clone(),
                                &Value::int(256u16, {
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
                            ))
                            .is_true()
                            {
                                break '__for_loop_0;
                            }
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
    pub fn _expected_supply_assets_57917(
        &mut self,
        ctx: &mut ExecCtx,
        mut _market: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
    pub fn decimals_57930(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(self.__ERC4626_decimals_41240(ctx)?);
        }
        Ok(Value::Default)
    }
    pub fn dec_offset_64141(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_dec_offset());
        Ok(Value::Default)
    }
    pub fn wad_64146(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_wad());
        Ok(Value::Default)
    }
    pub fn min_delay_64151(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_min_delay());
        Ok(Value::Default)
    }
    pub fn max_delay_64156(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_max_delay());
        Ok(Value::Default)
    }
    pub fn delay_64161(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_delay());
        Ok(Value::Default)
    }
    pub fn pending_delay_64168(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut value = Value::uint(256u16, U256::ZERO);
        let mut validAt = Value::uint(256u16, U256::ZERO);
        return Ok(self.__get_pending_delay());
        Ok(Value::Tuple(vec![value, validAt]))
    }
    pub fn markets_64176(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_markets(index));
        Ok(Value::Default)
    }
    pub fn __IInvestmentVault_get_markets_64183(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "getMarkets")));
    }
    pub fn market_info_64195(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut cap = Value::uint(256u16, U256::ZERO);
        let mut enabled = Value::Bool(false);
        let mut pendingRemovalTimestamp = Value::uint(256u16, U256::ZERO);
        return Ok(self.__get_market_info(market));
        Ok(Value::Tuple(vec![cap, enabled, pendingRemovalTimestamp]))
    }
    pub fn pending_market_addition_64205(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut value = Value::uint(256u16, U256::ZERO);
        let mut validAt = Value::uint(256u16, U256::ZERO);
        return Ok(self.__get_pending_market_addition(market));
        Ok(Value::Tuple(vec![value, validAt]))
    }
    pub fn pending_market_limit_64215(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut value = Value::uint(256u16, U256::ZERO);
        let mut validAt = Value::uint(256u16, U256::ZERO);
        return Ok(self.__get_pending_market_limit(market));
        Ok(Value::Tuple(vec![value, validAt]))
    }
    pub fn idle_market_64221(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_idle_market());
        Ok(Value::Default)
    }
    pub fn __IInvestmentVault_submit_market_addition_64229(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
        mut cap: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "submitMarketAddition"
        )));
        Ok(())
    }
    pub fn __IInvestmentVault_accept_market_addition_64235(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "acceptMarketAddition"
        )));
        Ok(())
    }
    pub fn __IInvestmentVault_submit_market_removal_64241(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "submitMarketRemoval"
        )));
        Ok(())
    }
    pub fn __IInvestmentVault_accept_market_removal_64247(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "acceptMarketRemoval"
        )));
        Ok(())
    }
    pub fn __IInvestmentVault_submit_market_limit_update_64255(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
        mut newCap: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "submitMarketLimitUpdate"
        )));
        Ok(())
    }
    pub fn __IInvestmentVault_accept_market_limit_update_64261(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "acceptMarketLimitUpdate"
        )));
        Ok(())
    }
    pub fn __IInvestmentVault_submit_delay_change_64266(
        &mut self,
        ctx: &mut ExecCtx,
        mut newDelay: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "submitDelayChange"
        )));
        Ok(())
    }
    pub fn __IInvestmentVault_accept_delay_change_64269(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "acceptDelayChange"
        )));
        Ok(())
    }
    pub fn __IInvestmentVault_market_balance_64279(
        &mut self,
        ctx: &mut ExecCtx,
        mut market: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut assets = Value::uint(256u16, U256::ZERO);
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "marketBalance"
        )));
        Ok(Value::Tuple(vec![assets, shares]))
    }
    pub fn __IInvestmentVault_reallocate_64286(
        &mut self,
        ctx: &mut ExecCtx,
        mut allocations: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "reallocate")));
        Ok(())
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
    pub fn __ERC4626__try_get_asset_decimals_41225(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset_: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut ok = Value::Bool(false);
        let mut assetDecimals = Value::uint(8u16, U256::ZERO);
        {
            let mut ptr: Value = { Memory::get_free_memory_pointer_44490(ctx)? };
            let __tup_132 = {
                let __arg_0 = cast::uint_to_address(&(asset_.clone()))?;
                let __arg_1 = {
                    let __sel = abi::function_selector("decimals()");
                    let __args = Value::Tuple(vec![]);
                    let __spread = match &__args {
                        Value::Tuple(v) => v.clone(),
                        other => vec![other.clone()],
                    };
                    Value::Bytes(abi::abi_encode_with_selector(__sel, &__spread))
                };
                LowLevelCall::staticcall_return64_bytes_44414(ctx, __arg_0, __arg_1)?
            };
            let mut success = __tup_132.tuple_get(0usize);
            let mut returnedDecimals = __tup_132.tuple_get(1usize);
            {
                let __arg_0 = ptr.clone();
                Memory::unsafe_set_free_memory_pointer_44499(ctx, __arg_0)?
            };
            return Ok(
                if (Value::Bool(
                    (Value::Bool(
                        (success.clone()).is_true()
                            && (comparison::ge(
                                &{ LowLevelCall::return_data_size_44450(ctx)? },
                                &Value::int(256u16, {
                                    let __s: &str = "32";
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
                                false,
                            ))
                            .is_true(),
                    ))
                    .is_true()
                        && (comparison::le(
                            &cast::cast_uint(&(returnedDecimals.clone()), 256u16)?,
                            &Value::uint(8u16, (U256::from(1u64) << 8u16) - U256::from(1u64)),
                            false,
                        ))
                        .is_true(),
                ))
                .is_true()
                {
                    Value::Tuple(vec![
                        Value::Bool(true),
                        cast::cast_uint(
                            &(cast::cast_uint(&(returnedDecimals.clone()), 256u16)?),
                            8u16,
                        )?,
                    ])
                } else {
                    Value::Tuple(vec![
                        Value::Bool(false),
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
                    ])
                },
            );
        }
        Ok(Value::Tuple(vec![ok, assetDecimals]))
    }
    pub fn __ERC4626_decimals_41240(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __l = self.__ERC4626__underlying_decimals.clone();
                let __r = { self._decimals_offset_41788(ctx)? };
                arithmetic::add(ctx, &__l, &__r, 8u16, false)?
            });
        }
    }
    pub fn asset_41252(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(cast::uint_to_address(&(self.__ERC4626__asset.clone()))?);
        }
        Ok(Value::Default)
    }
    pub fn __ERC4626_total_assets_41270(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __target = ({ self.asset_41252(ctx)? }).to_address();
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
    pub fn convert_to_shares_41286(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = assets.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_shares_41634(ctx, __arg_0, __arg_1)?
            });
        }
        Ok(Value::Default)
    }
    pub fn convert_to_assets_41302(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = shares.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_assets_41662(ctx, __arg_0, __arg_1)?
            });
        }
        Ok(Value::Default)
    }
    pub fn max_deposit_41317(
        &mut self,
        ctx: &mut ExecCtx,
        mut _param_41305: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(Value::uint(256, U256::MAX));
        }
        Ok(Value::Default)
    }
    pub fn max_mint_41332(
        &mut self,
        ctx: &mut ExecCtx,
        mut _param_41320: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(Value::uint(256, U256::MAX));
        }
        Ok(Value::Default)
    }
    pub fn max_withdraw_41347(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = {
                    let __arg_0 = owner.clone();
                    self.max_redeem_41360(ctx, __arg_0)?
                };
                self.preview_redeem_41424(ctx, __arg_0)?
            });
        }
        Ok(Value::Default)
    }
    pub fn max_redeem_41360(&mut self, ctx: &mut ExecCtx, mut owner: Value) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = owner.clone();
                self.balance_of_40563(ctx, __arg_0)?
            });
        }
        Ok(Value::Default)
    }
    pub fn preview_deposit_41376(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = assets.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_shares_41634(ctx, __arg_0, __arg_1)?
            });
        }
        Ok(Value::Default)
    }
    pub fn preview_mint_41392(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = shares.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Ceil);
                self._convert_to_assets_41662(ctx, __arg_0, __arg_1)?
            });
        }
        Ok(Value::Default)
    }
    pub fn preview_withdraw_41408(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = assets.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Ceil);
                self._convert_to_shares_41634(ctx, __arg_0, __arg_1)?
            });
        }
        Ok(Value::Default)
    }
    pub fn preview_redeem_41424(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = shares.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_assets_41662(ctx, __arg_0, __arg_1)?
            });
        }
        Ok(Value::Default)
    }
    pub fn __ERC4626_deposit_41468(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut maxAssets: Value = {
                let __arg_0 = receiver.clone();
                self.max_deposit_41317(ctx, __arg_0)?
            };
            if (comparison::gt(&assets.clone(), &maxAssets.clone(), false)).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC4626ExceededMaxDeposit",
                    &[receiver.clone(), assets.clone(), maxAssets.clone()],
                ));
            }
            let mut shares: Value = {
                let __arg_0 = assets.clone();
                self.preview_deposit_41376(ctx, __arg_0)?
            };
            {
                let __arg_0 = { self._msg_sender_44295(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = assets.clone();
                let __arg_3 = shares.clone();
                self._deposit_41692(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
            return Ok(shares.clone());
        }
    }
    pub fn __ERC4626_mint_41512(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut maxShares: Value = {
                let __arg_0 = receiver.clone();
                self.max_mint_41332(ctx, __arg_0)?
            };
            if (comparison::gt(&shares.clone(), &maxShares.clone(), false)).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC4626ExceededMaxMint",
                    &[receiver.clone(), shares.clone(), maxShares.clone()],
                ));
            }
            let mut assets: Value = {
                let __arg_0 = shares.clone();
                self.preview_mint_41392(ctx, __arg_0)?
            };
            {
                let __arg_0 = { self._msg_sender_44295(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = assets.clone();
                let __arg_3 = shares.clone();
                self._deposit_41692(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
            return Ok(assets.clone());
        }
    }
    pub fn __ERC4626_withdraw_41559(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut maxAssets: Value = {
                let __arg_0 = owner.clone();
                self.max_withdraw_41347(ctx, __arg_0)?
            };
            if (comparison::gt(&assets.clone(), &maxAssets.clone(), false)).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC4626ExceededMaxWithdraw",
                    &[owner.clone(), assets.clone(), maxAssets.clone()],
                ));
            }
            let mut shares: Value = {
                let __arg_0 = assets.clone();
                self.preview_withdraw_41408(ctx, __arg_0)?
            };
            {
                let __arg_0 = { self._msg_sender_44295(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = owner.clone();
                let __arg_3 = assets.clone();
                let __arg_4 = shares.clone();
                self._withdraw_41736(ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4)?
            };
            return Ok(shares.clone());
        }
    }
    pub fn __ERC4626_redeem_41606(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut maxShares: Value = {
                let __arg_0 = owner.clone();
                self.max_redeem_41360(ctx, __arg_0)?
            };
            if (comparison::gt(&shares.clone(), &maxShares.clone(), false)).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC4626ExceededMaxRedeem",
                    &[owner.clone(), shares.clone(), maxShares.clone()],
                ));
            }
            let mut assets: Value = {
                let __arg_0 = shares.clone();
                self.preview_redeem_41424(ctx, __arg_0)?
            };
            {
                let __arg_0 = { self._msg_sender_44295(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = owner.clone();
                let __arg_3 = assets.clone();
                let __arg_4 = shares.clone();
                self._withdraw_41736(ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4)?
            };
            return Ok(assets.clone());
        }
    }
    pub fn _convert_to_shares_41634(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut rounding: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = assets.clone();
                let __arg_1 = {
                    let __l = { self.total_supply_40550(ctx)? };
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
                        let __r = { self._decimals_offset_41788(ctx)? };
                        arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_2 = {
                    let __l = { self.total_assets_57696(ctx)? };
                    let __r = Value::int(256u16, {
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
                    });
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_3 = rounding.clone();
                Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            });
        }
        Ok(Value::Default)
    }
    pub fn _convert_to_assets_41662(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut rounding: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = shares.clone();
                let __arg_1 = {
                    let __l = { self.total_assets_57696(ctx)? };
                    let __r = Value::int(256u16, {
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
                    });
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_2 = {
                    let __l = { self.total_supply_40550(ctx)? };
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
                        let __r = { self._decimals_offset_41788(ctx)? };
                        arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_3 = rounding.clone();
                Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            });
        }
        Ok(Value::Default)
    }
    pub fn _deposit_41692(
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
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = caller.clone();
                let __arg_1 = assets.clone();
                self._transfer_in_41760(ctx, __arg_0, __arg_1)?
            };
            {
                let __arg_0 = receiver.clone();
                let __arg_1 = shares.clone();
                self._mint_40817(ctx, __arg_0, __arg_1)?
            };
            {
                let __emit_arg_0 = caller.clone();
                let __emit_arg_1 = receiver.clone();
                let __emit_arg_2 = assets.clone();
                let __emit_arg_3 = shares.clone();
                self.emit_deposit_40176(
                    ctx,
                    &__emit_arg_0,
                    &__emit_arg_1,
                    &__emit_arg_2,
                    &__emit_arg_3,
                )?;
            }
        }
        Ok(())
    }
    pub fn _withdraw_41736(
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
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::ne(&caller.clone(), &owner.clone())).is_true() {
                {
                    let __arg_0 = owner.clone();
                    let __arg_1 = caller.clone();
                    let __arg_2 = shares.clone();
                    self._spend_allowance_40976(ctx, __arg_0, __arg_1, __arg_2)?
                };
            }
            {
                let __arg_0 = owner.clone();
                let __arg_1 = shares.clone();
                self._burn_40850(ctx, __arg_0, __arg_1)?
            };
            {
                let __arg_0 = receiver.clone();
                let __arg_1 = assets.clone();
                self._transfer_out_41780(ctx, __arg_0, __arg_1)?
            };
            {
                let __emit_arg_0 = caller.clone();
                let __emit_arg_1 = receiver.clone();
                let __emit_arg_2 = owner.clone();
                let __emit_arg_3 = assets.clone();
                let __emit_arg_4 = shares.clone();
                self.emit_withdraw_40188(
                    ctx,
                    &__emit_arg_0,
                    &__emit_arg_1,
                    &__emit_arg_2,
                    &__emit_arg_3,
                    &__emit_arg_4,
                )?;
            }
        }
        Ok(())
    }
    pub fn _transfer_in_41760(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut assets: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = { self.asset_41252(ctx)? };
                let __arg_1 = from.clone();
                let __arg_2 = cast::uint_to_address(&(Value::Address(ctx.this)))?;
                let __arg_3 = assets.clone();
                SafeERC20::safe_transfer_from_41895(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn _transfer_out_41780(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut assets: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = { self.asset_41252(ctx)? };
                let __arg_1 = to.clone();
                let __arg_2 = assets.clone();
                SafeERC20::safe_transfer_41864(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _decimals_offset_41788(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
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
    pub fn __IERC4626_asset_40194(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut assetTokenAddress = Value::Address(alloy_primitives::Address::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "asset")));
        Ok(assetTokenAddress)
    }
    pub fn __IERC4626_total_assets_40200(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut totalManagedAssets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "totalAssets")));
        Ok(totalManagedAssets)
    }
    pub fn __IERC4626_convert_to_shares_40208(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "convertToShares"
        )));
        Ok(shares)
    }
    pub fn __IERC4626_convert_to_assets_40216(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "convertToAssets"
        )));
        Ok(assets)
    }
    pub fn __IERC4626_max_deposit_40224(
        &mut self,
        ctx: &mut ExecCtx,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut maxAssets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxDeposit")));
        Ok(maxAssets)
    }
    pub fn __IERC4626_preview_deposit_40232(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "previewDeposit"
        )));
        Ok(shares)
    }
    pub fn __IERC4626_deposit_40242(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "deposit")));
        Ok(shares)
    }
    pub fn __IERC4626_max_mint_40250(
        &mut self,
        ctx: &mut ExecCtx,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut maxShares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxMint")));
        Ok(maxShares)
    }
    pub fn __IERC4626_preview_mint_40258(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "previewMint")));
        Ok(assets)
    }
    pub fn __IERC4626_mint_40268(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "mint")));
        Ok(assets)
    }
    pub fn __IERC4626_max_withdraw_40276(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut maxAssets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxWithdraw")));
        Ok(maxAssets)
    }
    pub fn __IERC4626_preview_withdraw_40284(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "previewWithdraw"
        )));
        Ok(shares)
    }
    pub fn __IERC4626_withdraw_40296(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "withdraw")));
        Ok(shares)
    }
    pub fn __IERC4626_max_redeem_40304(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut maxShares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxRedeem")));
        Ok(maxShares)
    }
    pub fn __IERC4626_preview_redeem_40312(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "previewRedeem"
        )));
        Ok(assets)
    }
    pub fn __IERC4626_redeem_40324(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "redeem")));
        Ok(assets)
    }
    pub fn name_40523(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(self.__ERC20__name.clone());
        }
        Ok(Value::Default)
    }
    pub fn symbol_40532(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(self.__ERC20__symbol.clone());
        }
        Ok(Value::Default)
    }
    pub fn __ERC20_decimals_40541(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(Value::int(256u16, {
                let __s: &str = "18";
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
    }
    pub fn total_supply_40550(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(self.__ERC20__total_supply.clone());
        }
        Ok(Value::Default)
    }
    pub fn balance_of_40563(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(mapping::value_mapping_get(
                &self.__ERC20__balances.clone(),
                &account.clone(),
            ));
        }
        Ok(Value::Default)
    }
    pub fn transfer_40587(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut owner: Value = { self._msg_sender_44295(ctx)? };
            {
                let __arg_0 = owner.clone();
                let __arg_1 = to.clone();
                let __arg_2 = value.clone();
                self._transfer_40707(ctx, __arg_0, __arg_1, __arg_2)?
            };
            return Ok(Value::Bool(true));
        }
        Ok(Value::Default)
    }
    pub fn allowance_40604(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(mapping::value_mapping_get(
                &mapping::value_mapping_get(&self.__ERC20__allowances.clone(), &owner.clone()),
                &spender.clone(),
            ));
        }
        Ok(Value::Default)
    }
    pub fn approve_40628(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut owner: Value = { self._msg_sender_44295(ctx)? };
            {
                let __arg_0 = owner.clone();
                let __arg_1 = spender.clone();
                let __arg_2 = value.clone();
                self._approve_40868(ctx, __arg_0, __arg_1, __arg_2)?
            };
            return Ok(Value::Bool(true));
        }
        Ok(Value::Default)
    }
    pub fn transfer_from_40660(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut spender: Value = { self._msg_sender_44295(ctx)? };
            {
                let __arg_0 = from.clone();
                let __arg_1 = spender.clone();
                let __arg_2 = value.clone();
                self._spend_allowance_40976(ctx, __arg_0, __arg_1, __arg_2)?
            };
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = value.clone();
                self._transfer_40707(ctx, __arg_0, __arg_1, __arg_2)?
            };
            return Ok(Value::Bool(true));
        }
        Ok(Value::Default)
    }
    pub fn _transfer_40707(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::eq(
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
                return Err(abi::encode_custom_error(
                    "ERC20InvalidSender",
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
                    "ERC20InvalidReceiver",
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
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = value.clone();
                self._update_40784(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _update_40784(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::eq(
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
                self.__ERC20__total_supply = {
                    let __lhs = self.__ERC20__total_supply.clone();
                    let __rhs = value.clone();
                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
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
                    let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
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
                }
            }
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
                {
                    let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                    self.__ERC20__total_supply = {
                        let __lhs = self.__ERC20__total_supply.clone();
                        let __rhs = value.clone();
                        arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                }
            } else {
                {
                    let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                    {
                        let __val = {
                            let __lhs = mapping::value_mapping_get(
                                &self.__ERC20__balances.clone(),
                                &to.clone(),
                            );
                            let __rhs = value.clone();
                            arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                        };
                        mapping::value_mapping_set(
                            &mut self.__ERC20__balances,
                            &to.clone(),
                            __val.clone(),
                        );
                    };
                }
            }
            {
                let __emit_arg_0 = from.clone();
                let __emit_arg_1 = to.clone();
                let __emit_arg_2 = value.clone();
                self.emit_transfer_40989(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
            }
        }
        Ok(())
    }
    pub fn _mint_40817(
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
            if (comparison::eq(
                &account.clone(),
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
                    "ERC20InvalidReceiver",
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
                let __arg_1 = account.clone();
                let __arg_2 = value.clone();
                self._update_40784(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _burn_40850(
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
            if (comparison::eq(
                &account.clone(),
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
                    "ERC20InvalidSender",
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
                let __arg_0 = account.clone();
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
                let __arg_2 = value.clone();
                self._update_40784(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _approve_40868(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = owner.clone();
                let __arg_1 = spender.clone();
                let __arg_2 = value.clone();
                let __arg_3 = Value::Bool(true);
                self._approve_40928(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn _approve_40928(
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
                    "ERC20InvalidApprover",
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
                &spender.clone(),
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
                    "ERC20InvalidSpender",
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
                let __k0_133 = owner.clone();
                let __k1_134 = spender.clone();
                let mut __t0_135 =
                    mapping::value_mapping_get(&self.__ERC20__allowances.clone(), &__k0_133);
                let __val = value.clone();
                mapping::value_mapping_set(&mut __t0_135, &__k1_134, __val.clone());
                mapping::value_mapping_set(&mut self.__ERC20__allowances, &__k0_133, __t0_135);
            };
            if (emitEvent.clone()).is_true() {
                {
                    let __emit_arg_0 = owner.clone();
                    let __emit_arg_1 = spender.clone();
                    let __emit_arg_2 = value.clone();
                    self.emit_approval_40998(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
                }
            }
        }
        Ok(())
    }
    pub fn _spend_allowance_40976(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut currentAllowance: Value = {
                let __arg_0 = owner.clone();
                let __arg_1 = spender.clone();
                self.allowance_40604(ctx, __arg_0, __arg_1)?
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
                    let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                    {
                        let __arg_0 = owner.clone();
                        let __arg_1 = spender.clone();
                        let __arg_2 = {
                            let __l = currentAllowance.clone();
                            let __r = value.clone();
                            arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                        };
                        let __arg_3 = Value::Bool(false);
                        self._approve_40928(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                    };
                }
            }
        }
        Ok(())
    }
    pub fn __IERC20Metadata_name_41802(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "name")));
    }
    pub fn __IERC20Metadata_symbol_41808(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "symbol")));
    }
    pub fn __IERC20Metadata_decimals_41814(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "decimals")));
    }
    pub fn __IERC20_total_supply_41004(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "totalSupply")));
    }
    pub fn __IERC20_balance_of_41012(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "balanceOf")));
    }
    pub fn __IERC20_transfer_41022(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "transfer")));
    }
    pub fn __IERC20_allowance_41032(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "allowance")));
    }
    pub fn __IERC20_approve_41042(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "approve")));
    }
    pub fn __IERC20_transfer_from_41054(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFrom"
        )));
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
    pub fn emit_market_addition_submitted_64295(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        cap: &Value,
        validAt: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "MarketAdditionSubmitted",
            "",
            &[("market", market.clone())],
            &[("cap", cap.clone()), ("validAt", validAt.clone())],
        )
    }
    pub fn emit_market_addition_accepted_64302(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        cap: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "MarketAdditionAccepted",
            "",
            &[("market", market.clone())],
            &[("cap", cap.clone())],
        )
    }
    pub fn emit_market_removal_submitted_64309(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        validAt: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "MarketRemovalSubmitted",
            "",
            &[("market", market.clone())],
            &[("validAt", validAt.clone())],
        )
    }
    pub fn emit_market_removal_accepted_64314(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "MarketRemovalAccepted",
            "",
            &[("market", market.clone())],
            &[],
        )
    }
    pub fn emit_market_limit_update_submitted_64323(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        newCap: &Value,
        validAt: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "MarketLimitUpdateSubmitted",
            "",
            &[("market", market.clone())],
            &[("newCap", newCap.clone()), ("validAt", validAt.clone())],
        )
    }
    pub fn emit_market_limit_update_accepted_64330(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        newCap: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "MarketLimitUpdateAccepted",
            "",
            &[("market", market.clone())],
            &[("newCap", newCap.clone())],
        )
    }
    pub fn emit_delay_change_submitted_64336(
        &self,
        ctx: &mut ExecCtx,
        newDelay: &Value,
        validAt: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "DelayChangeSubmitted",
            "",
            &[],
            &[("newDelay", newDelay.clone()), ("validAt", validAt.clone())],
        )
    }
    pub fn emit_delay_change_accepted_64340(
        &self,
        ctx: &mut ExecCtx,
        newDelay: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "DelayChangeAccepted",
            "",
            &[],
            &[("newDelay", newDelay.clone())],
        )
    }
    pub fn emit_market_reallocated_deposit_64347(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        deposited: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "MarketReallocatedDeposit",
            "",
            &[("market", market.clone())],
            &[("deposited", deposited.clone())],
        )
    }
    pub fn emit_market_reallocated_withdraw_64354(
        &self,
        ctx: &mut ExecCtx,
        market: &Value,
        withdrawn: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "MarketReallocatedWithdraw",
            "",
            &[("market", market.clone())],
            &[("withdrawn", withdrawn.clone())],
        )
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
    pub fn emit_deposit_40176(
        &self,
        ctx: &mut ExecCtx,
        sender: &Value,
        owner: &Value,
        assets: &Value,
        shares: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Deposit",
            "",
            &[("sender", sender.clone()), ("owner", owner.clone())],
            &[("assets", assets.clone()), ("shares", shares.clone())],
        )
    }
    pub fn emit_withdraw_40188(
        &self,
        ctx: &mut ExecCtx,
        sender: &Value,
        receiver: &Value,
        owner: &Value,
        assets: &Value,
        shares: &Value,
    ) -> EngineResult<()> {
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
        )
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
    pub fn emit_transfer_40989(
        &self,
        ctx: &mut ExecCtx,
        from: &Value,
        to: &Value,
        value: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Transfer",
            "",
            &[("from", from.clone()), ("to", to.clone())],
            &[("value", value.clone())],
        )
    }
    pub fn emit_approval_40998(
        &self,
        ctx: &mut ExecCtx,
        owner: &Value,
        spender: &Value,
        value: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Approval",
            "",
            &[("owner", owner.clone()), ("spender", spender.clone())],
            &[("value", value.clone())],
        )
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
        array::value_array_get(
            &self.markets.clone(),
            &__key0,
            &mut sol_sym_engine::memory::Memory::default(),
        )
        .unwrap_or(Value::Default)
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
            return Err(Revert::error("no receive or fallback"));
        }
        if __calldata.len() < 4 {
            return Err(Revert::error("calldata too short"));
        }
        let __selector = [__calldata[0], __calldata[1], __calldata[2], __calldata[3]];
        let __params = &__calldata[4..];
        match __selector {
            [236u8, 44u8, 144u8, 22u8] => {
                let __result = self.get_markets_56655(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [94u8, 196u8, 146u8, 111u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.submit_market_addition_56743(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [215u8, 15u8, 187u8, 144u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.accept_market_addition_56868(ctx, __p0)?;
                Ok(vec![])
            }
            [88u8, 151u8, 160u8, 109u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.submit_market_removal_56937(ctx, __p0)?;
                Ok(vec![])
            }
            [67u8, 235u8, 145u8, 169u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.accept_market_removal_57090(ctx, __p0)?;
                Ok(vec![])
            }
            [106u8, 170u8, 34u8, 115u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.submit_market_limit_update_57141(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [146u8, 166u8, 235u8, 12u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.accept_market_limit_update_57194(ctx, __p0)?;
                Ok(vec![])
            }
            [179u8, 130u8, 30u8, 217u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.submit_delay_change_57247(ctx, __p0)?;
                Ok(vec![])
            }
            [150u8, 55u8, 140u8, 64u8] => {
                self.accept_delay_change_57283(ctx)?;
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
                self.reallocate_57488(ctx, __p0)?;
                Ok(vec![])
            }
            [150u8, 114u8, 227u8, 186u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.market_balance_57522(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [110u8, 85u8, 63u8, 101u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.deposit_57550(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [148u8, 191u8, 128u8, 77u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.mint_57578(ctx, __p0, __p1)?;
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
                let __result = self.withdraw_57618(ctx, __p0, __p1, __p2)?;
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
                let __result = self.redeem_57658(ctx, __p0, __p1, __p2)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [1u8, 225u8, 209u8, 20u8] => {
                let __result = self.total_assets_57696(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [49u8, 60u8, 229u8, 103u8] => {
                let __result = self.decimals_57930(ctx)?;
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
            [56u8, 213u8, 46u8, 15u8] => {
                let __result = self.asset_41252(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [198u8, 230u8, 245u8, 146u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.convert_to_shares_41286(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [7u8, 162u8, 209u8, 58u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.convert_to_assets_41302(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [64u8, 45u8, 38u8, 125u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.max_deposit_41317(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [198u8, 61u8, 117u8, 182u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.max_mint_41332(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [206u8, 150u8, 203u8, 119u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.max_withdraw_41347(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [217u8, 5u8, 119u8, 126u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.max_redeem_41360(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [239u8, 139u8, 48u8, 247u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.preview_deposit_41376(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [179u8, 215u8, 246u8, 185u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.preview_mint_41392(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [10u8, 40u8, 164u8, 119u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.preview_withdraw_41408(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [76u8, 218u8, 213u8, 6u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.preview_redeem_41424(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [6u8, 253u8, 222u8, 3u8] => {
                let __result = self.name_40523(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [149u8, 216u8, 155u8, 65u8] => {
                let __result = self.symbol_40532(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [24u8, 22u8, 13u8, 221u8] => {
                let __result = self.total_supply_40550(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [112u8, 160u8, 130u8, 49u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.balance_of_40563(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [169u8, 5u8, 156u8, 187u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.transfer_40587(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [221u8, 98u8, 237u8, 62u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.allowance_40604(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [9u8, 94u8, 167u8, 179u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.approve_40628(ctx, __p0, __p1)?;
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
                let __result = self.transfer_from_40660(ctx, __p0, __p1, __p2)?;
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
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for InvestmentVaultApi {
    type Handler = InvestmentVault;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
        self.addr
    }
}
impl InvestmentVaultApi {
    pub fn get_markets(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getMarkets()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn submit_market_addition(
        &self,
        p0: alloy_primitives::Address,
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
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "acceptMarketAddition(address)")
                .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn submit_market_removal(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "submitMarketRemoval(address)")
                .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn accept_market_removal(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "acceptMarketRemoval(address)")
                .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn submit_market_limit_update(
        &self,
        p0: alloy_primitives::Address,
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
        p0: alloy_primitives::Address,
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
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<(U256, U256)> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "marketBalance(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn deposit(
        &self,
        p0: U256,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "deposit(uint256,address)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn mint(
        &self,
        p0: U256,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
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
        p1: alloy_primitives::Address,
        p2: alloy_primitives::Address,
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
        p1: alloy_primitives::Address,
        p2: alloy_primitives::Address,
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
    pub fn markets(
        &self,
        p0: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "markets(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn market_info(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<MarketInfo::Returns> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "marketInfo(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn pending_market_addition(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<PendingChange::Returns> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "pendingMarketAddition(address)")
                .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn pending_market_limit(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<PendingChange::Returns> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "pendingMarketLimit(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn idle_market(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "idleMarket()");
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
    pub fn asset(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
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
    pub fn max_deposit(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "maxDeposit(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_mint(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "maxMint(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_withdraw(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "maxWithdraw(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_redeem(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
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
    pub fn balance_of(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "balanceOf(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "transfer(address,uint256)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn allowance(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "allowance(address,address)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn approve(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "approve(address,uint256)")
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
