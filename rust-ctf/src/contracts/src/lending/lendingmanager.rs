use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: math :: math :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: access :: ownable :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: reentrancyguard :: * ; pub use crate :: contracts :: src :: interfaces :: ilendingmanager :: * ; use crate :: contracts :: src :: interfaces :: ipriceoracle :: * ; use crate :: contracts :: src :: interfaces :: ilendingpool :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: storageslot :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: * ;
pub mod AssetType {
    pub const A: u8 = 0u8;
    pub const B: u8 = 1u8;
    pub const COUNT: u8 = 2u8;
}
pub mod Position {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert(
            "collateralAShares".to_string(),
            Value::uint(256u16, U256::ZERO),
        );
        map.insert(
            "normalizedBorrowB".to_string(),
            Value::uint(256u16, U256::ZERO),
        );
        map.insert(
            "collateralBShares".to_string(),
            Value::uint(256u16, U256::ZERO),
        );
        map.insert(
            "normalizedBorrowA".to_string(),
            Value::uint(256u16, U256::ZERO),
        );
        Value::Struct(map)
    }
    pub fn new(
        collateral_a_shares: impl IntoValue,
        normalized_borrow_b: impl IntoValue,
        collateral_b_shares: impl IntoValue,
        normalized_borrow_a: impl IntoValue,
    ) -> Value {
        let mut map = IndexMap::new();
        map.insert(
            "collateralAShares".to_string(),
            IntoValue::into_value(collateral_a_shares),
        );
        map.insert(
            "normalizedBorrowB".to_string(),
            IntoValue::into_value(normalized_borrow_b),
        );
        map.insert(
            "collateralBShares".to_string(),
            IntoValue::into_value(collateral_b_shares),
        );
        map.insert(
            "normalizedBorrowA".to_string(),
            IntoValue::into_value(normalized_borrow_a),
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
                sol_sym_engine::abi::AbiType::Uint(256u16),
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("collateralAShares".to_string(), values[0usize].clone());
            map.insert("normalizedBorrowB".to_string(), values[1usize].clone());
            map.insert("collateralBShares".to_string(), values[2usize].clone());
            map.insert("normalizedBorrowA".to_string(), values[3usize].clone());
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
        "collateralAShares",
        "normalizedBorrowB",
        "collateralBShares",
        "normalizedBorrowA",
    ];
}
pub mod PoolInfo {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("pool".to_string(), Value::Default);
        map.insert("asset".to_string(), Value::Default);
        map.insert("debtors".to_string(), Value::Array(Vec::new()));
        map.insert("isDebtor".to_string(), mapping::value_mapping_default());
        Value::Struct(map)
    }
    pub fn new(
        pool: impl IntoValue,
        asset: impl IntoValue,
        debtors: impl IntoValue,
        is_debtor: impl IntoValue,
    ) -> Value {
        let mut map = IndexMap::new();
        map.insert("pool".to_string(), IntoValue::into_value(pool));
        map.insert("asset".to_string(), IntoValue::into_value(asset));
        map.insert("debtors".to_string(), IntoValue::into_value(debtors));
        map.insert("isDebtor".to_string(), IntoValue::into_value(is_debtor));
        Value::Struct(map)
    }
    #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
    #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
    pub struct Returns(pub Value);
    impl sol_sym_engine::value::AbiReturn for Returns {
        fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
            vec![
                sol_sym_engine::abi::AbiType::Uint(256),
                sol_sym_engine::abi::AbiType::Uint(256),
                sol_sym_engine::abi::AbiType::Array(Box::new(
                    sol_sym_engine::abi::AbiType::Address,
                )),
                sol_sym_engine::abi::AbiType::Uint(256),
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("pool".to_string(), values[0usize].clone());
            map.insert("asset".to_string(), values[1usize].clone());
            map.insert("debtors".to_string(), values[2usize].clone());
            map.insert("isDebtor".to_string(), values[3usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["pool", "asset", "debtors", "isDebtor"];
}
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct LendingManager {
    pub __Ownable__owner: Value,
    pub pool_a: Value,
    pub pool_b: Value,
    pub asset_a: Value,
    pub asset_b: Value,
    pub ltv: Value,
    pub lt: Value,
    pub price_oracle: Value,
    pub pools_set: Value,
    pub initialized: Value,
    pub positions: Value,
    pub debtors_a: Value,
    pub debtors_b: Value,
    pub is_debtor_a: Value,
    pub is_debtor_b: Value,
}
impl LendingManager {
    pub fn new() -> Self {
        Self {
            __Ownable__owner: Value::Address(alloy_primitives::Address::ZERO),
            pool_a: Value::Default,
            pool_b: Value::Default,
            asset_a: Value::Default,
            asset_b: Value::Default,
            ltv: Value::uint(256u16, U256::ZERO),
            lt: Value::uint(256u16, U256::ZERO),
            price_oracle: Value::Default,
            pools_set: Value::Bool(false),
            initialized: Value::Bool(false),
            positions: mapping::value_mapping_default(),
            debtors_a: Value::Array(Vec::new()),
            debtors_b: Value::Array(Vec::new()),
            is_debtor_a: mapping::value_mapping_default(),
            is_debtor_b: mapping::value_mapping_default(),
        }
    }
    pub fn MIN_COLLATERAL_USD() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(
                256u16,
                I256::from_raw(
                    (Value::int(256u16, {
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
                    }))
                    .to_u256()
                    .wrapping_mul(
                        (Value::int(256u16, {
                            let __s: &str = "1000000000000000000";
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
                        }))
                        .to_u256(),
                    ),
                ),
            ))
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
        mut _oracle: Value,
        mut _LTV: Value,
        mut _LT: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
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
            self.price_oracle = _oracle.clone();
            self.ltv = _LTV.clone();
            self.lt = _LT.clone();
        }
        Ok(())
    }
    pub fn set_pools_59199(
        &mut self,
        ctx: &mut ExecCtx,
        mut _poolA: Value,
        mut _poolB: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if !(Value::Bool(!(self.pools_set.clone()).is_true())).is_true() {
                return Err(Revert::error(
                    Value::String("LendingManager: Pools already set".to_string()).to_string_val(),
                ));
            };
            self.pool_a = _poolA.clone();
            self.pool_b = _poolB.clone();
            self.asset_a = {
                let __target = (self.pool_a.clone()).to_address();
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
            };
            self.asset_b = {
                let __target = (self.pool_b.clone()).to_address();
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
            };
            self.pools_set = Value::Bool(true);
        }
        Ok(())
    }
    pub fn _get_pool_and_asset_59264(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut pool = Value::Default;
        let mut asset = Value::Default;
        let mut collateralField = Value::uint(256u16, U256::ZERO);
        let mut borrowField = Value::uint(256u16, U256::ZERO);
        {
            if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                pool = self.pool_a.clone();
                asset = self.asset_a.clone();
                collateralField = Value::int(256u16, {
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
                borrowField = Value::int(256u16, {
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
            } else {
                pool = self.pool_b.clone();
                asset = self.asset_b.clone();
                collateralField = Value::int(256u16, {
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
                borrowField = Value::int(256u16, {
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
            }
            if !(Value::Bool(
                !({
                    let __target = (pool.clone()).to_address();
                    let __calldata = abi::abi_encode_with_selector(
                        abi::function_selector("isFlashloanActive()"),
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
                        let __types =
                            vec![abi::parse_abi_type("bool").unwrap_or(abi::AbiType::Uint(256))];
                        let __vals =
                            abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                        __vals.into_iter().next().unwrap_or(Value::Default)
                    }
                })
                .is_true(),
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String(
                        "LendingManager: Pool is in an active flashloan state".to_string(),
                    )
                    .to_string_val(),
                ));
            };
        }
        Ok(Value::Tuple(vec![
            pool,
            asset,
            collateralField,
            borrowField,
        ]))
    }
    pub fn _get_collateral_59341(
        &mut self,
        ctx: &mut ExecCtx,
        pos: &mut Value,
        mut assetType: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut shares = Value::uint(256u16, U256::ZERO);
        let mut underlying = Value::uint(256u16, U256::ZERO);
        let mut usdValue = Value::uint(256u16, U256::ZERO);
        {
            let __tup_136 = {
                let __arg_0 = assetType.clone();
                self._get_pool_and_asset_59264(ctx, __arg_0)?
            };
            let mut pool = __tup_136.tuple_get(0usize);
            let mut asset = __tup_136.tuple_get(1usize);
            if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                shares = (pos.clone()).get_field("collateralAShares");
            } else {
                shares = (pos.clone()).get_field("collateralBShares");
            }
            underlying = {
                let __target = (pool.clone()).to_address();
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
            let mut decimals: Value = {
                let __target = (cast::uint_to_address(&(asset.clone()))?).to_address();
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
            usdValue = {
                let __l = {
                    let __l = underlying.clone();
                    let __r = {
                        let __target = (self.price_oracle.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("getPrice(address)"),
                            &[asset.clone()],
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
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                };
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
                    let __r = decimals.clone();
                    arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                };
                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
            };
        }
        Ok(Value::Tuple(vec![shares, underlying, usdValue]))
    }
    pub fn _get_debt_info_59425(
        &mut self,
        ctx: &mut ExecCtx,
        pos: &mut Value,
        mut assetType: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut normalizedDebt = Value::uint(256u16, U256::ZERO);
        let mut actualDebt = Value::uint(256u16, U256::ZERO);
        let mut usdValue = Value::uint(256u16, U256::ZERO);
        {
            let __tup_137 = {
                let __arg_0 = assetType.clone();
                self._get_pool_and_asset_59264(ctx, __arg_0)?
            };
            let mut pool = __tup_137.tuple_get(0usize);
            let mut asset = __tup_137.tuple_get(1usize);
            if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                normalizedDebt = (pos.clone()).get_field("normalizedBorrowA");
            } else {
                normalizedDebt = (pos.clone()).get_field("normalizedBorrowB");
            }
            actualDebt = {
                let __arg_0 = normalizedDebt.clone();
                let __arg_1 = {
                    let __target = (pool.clone()).to_address();
                    let __calldata =
                        abi::abi_encode_with_selector(abi::function_selector("index()"), &[]);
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
                let __arg_2 = Value::int(256u16, {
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
                });
                let __arg_3 = Value::Enum(Math::Rounding::Ceil);
                Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
            let mut decimals: Value = {
                let __target = (cast::uint_to_address(&(asset.clone()))?).to_address();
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
            usdValue = {
                let __l = {
                    let __l = actualDebt.clone();
                    let __r = {
                        let __target = (self.price_oracle.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("getPrice(address)"),
                            &[asset.clone()],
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
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                };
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
                    let __r = decimals.clone();
                    arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                };
                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
            };
        }
        Ok(Value::Tuple(vec![normalizedDebt, actualDebt, usdValue]))
    }
    pub fn lock_collateral_59508(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut shares: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if !(self.pools_set.clone()).is_true() {
                return Err(Revert::error(
                    Value::String("LendingManager: Pools not set".to_string()).to_string_val(),
                ));
            };
            let __tup_138 = {
                let __arg_0 = assetType.clone();
                self._get_pool_and_asset_59264(ctx, __arg_0)?
            };
            let mut pool = __tup_138.tuple_get(0usize);
            let mut asset = __tup_138.tuple_get(1usize);
            {
                let __target = (pool.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("transferFrom(address,address,uint256)"),
                    &[
                        ctx.msg_sender(),
                        cast::uint_to_address(&(Value::Address(ctx.this)))?,
                        shares.clone(),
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
            if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                {
                    let __val = {
                        let __lhs = (mapping::value_mapping_get(
                            &self.positions.clone(),
                            &ctx.msg_sender(),
                        ))
                        .get_field("collateralAShares");
                        let __rhs = shares.clone();
                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    let mut __elem =
                        mapping::value_mapping_get(&self.positions.clone(), &ctx.msg_sender());
                    __elem.set_field("collateralAShares", __val.clone());
                    mapping::value_mapping_set(&mut self.positions, &ctx.msg_sender(), __elem);
                };
            } else {
                {
                    let __val = {
                        let __lhs = (mapping::value_mapping_get(
                            &self.positions.clone(),
                            &ctx.msg_sender(),
                        ))
                        .get_field("collateralBShares");
                        let __rhs = shares.clone();
                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    let mut __elem =
                        mapping::value_mapping_get(&self.positions.clone(), &ctx.msg_sender());
                    __elem.set_field("collateralBShares", __val.clone());
                    mapping::value_mapping_set(&mut self.positions, &ctx.msg_sender(), __elem);
                };
            }
            let __tup_139 = {
                let mut __arg_0 =
                    mapping::value_mapping_get(&self.positions.clone(), &ctx.msg_sender());
                let __arg_1 = assetType.clone();
                ctx.storage_ref_slots.push(("pos".to_string(), {
                    let __map_key = (ctx.msg_sender()).to_u256();
                    let __map_base = U256::from(9u64);
                    let mut __map_input = [0u8; 64];
                    __map_input[..32].copy_from_slice(&__map_key.to_be_bytes::<32>());
                    __map_input[32..].copy_from_slice(&__map_base.to_be_bytes::<32>());
                    let __map_hash = alloy_primitives::keccak256(&__map_input);
                    let __derived = U256::from_be_slice(__map_hash.as_slice());
                    if let Some(ref mut __kl) = ctx.keccak_log {
                        __kl.record(&__map_input, __derived);
                    }
                    __derived
                }));
                let __call_result = self._get_collateral_59341(ctx, &mut __arg_0, __arg_1)?;
                ctx.storage_ref_slots.pop();
                mapping::value_mapping_set(&mut self.positions, &ctx.msg_sender(), __arg_0);
                __call_result
            };
            let mut totalUSD = __tup_139.tuple_get(2usize);
            if !(comparison::ge(&totalUSD.clone(), &Self::MIN_COLLATERAL_USD(), false)).is_true() {
                return Err(Revert::error(
                    Value::String("LendingManager: collateral below minimum".to_string())
                        .to_string_val(),
                ));
            };
            {
                let __emit_arg_0 = ctx.msg_sender();
                let __emit_arg_1 = asset.clone();
                let __emit_arg_2 = shares.clone();
                self.emit_locked_collateral_64821(
                    ctx,
                    &__emit_arg_0,
                    &__emit_arg_1,
                    &__emit_arg_2,
                )?;
            }
        }
        Ok(())
    }
    pub fn unlock_collateral_59671(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut shares: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let __tup_140 = {
                let __arg_0 = assetType.clone();
                self._get_pool_and_asset_59264(ctx, __arg_0)?
            };
            let mut pool = __tup_140.tuple_get(0usize);
            let mut asset = __tup_140.tuple_get(1usize);
            let mut lockedShares: Value =
                if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                    (mapping::value_mapping_get(&self.positions, &ctx.msg_sender()))
                        .get_field("collateralAShares")
                } else {
                    (mapping::value_mapping_get(&self.positions, &ctx.msg_sender()))
                        .get_field("collateralBShares")
                };
            if !(comparison::ge(&lockedShares.clone(), &shares.clone(), false)).is_true() {
                return Err(Revert::error(
                    Value::String("LendingManager: Insufficient locked collateral".to_string())
                        .to_string_val(),
                ));
            };
            let mut remainingShares: Value = {
                let __l = lockedShares.clone();
                let __r = shares.clone();
                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
            };
            let mut opposingType: Value =
                if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                    Value::Enum(AssetType::B)
                } else {
                    Value::Enum(AssetType::A)
                };
            let mut remainingUnderlying: Value = {
                let __target = (pool.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("convertToAssets(uint256)"),
                    &[remainingShares.clone()],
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
            let mut assetDecimals: Value = {
                let __target = (cast::uint_to_address(&(asset.clone()))?).to_address();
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
            let mut collateralUSD: Value = {
                let __l = {
                    let __l = remainingUnderlying.clone();
                    let __r = {
                        let __target = (self.price_oracle.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("getPrice(address)"),
                            &[asset.clone()],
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
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                };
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
                    let __r = assetDecimals.clone();
                    arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                };
                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
            };
            let __tup_141 = {
                let mut __arg_0 = mapping::value_mapping_get(&self.positions, &ctx.msg_sender());
                let __arg_1 = opposingType.clone();
                let __call_result = self._get_debt_info_59425(ctx, &mut __arg_0, __arg_1)?;
                mapping::value_mapping_set(&mut self.positions, &ctx.msg_sender(), __arg_0);
                __call_result
            };
            let mut debtUSD = __tup_141.tuple_get(2usize);
            if !(comparison::ge(
                &{
                    let __l = {
                        let __l = collateralUSD.clone();
                        let __r = self.ltv.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = Value::int(256u16, {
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
                    });
                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                },
                &debtUSD.clone(),
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("LendingManager: Unlock would undercollateralize".to_string())
                        .to_string_val(),
                ));
            };
            if !(Value::Bool(
                (comparison::eq(
                    &remainingShares.clone(),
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
                    || (comparison::ge(&collateralUSD.clone(), &Self::MIN_COLLATERAL_USD(), false))
                        .is_true(),
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("LendingManager: residual collateral below minimum".to_string())
                        .to_string_val(),
                ));
            };
            if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                {
                    let __val = remainingShares.clone();
                    {
                        let mut __storage_val =
                            mapping::value_mapping_get(&self.positions, &ctx.msg_sender());
                        __storage_val.set_field("collateralAShares", __val.clone());
                        mapping::value_mapping_set(
                            &mut self.positions,
                            &ctx.msg_sender(),
                            __storage_val,
                        );
                    };
                };
            } else {
                {
                    let __val = remainingShares.clone();
                    {
                        let mut __storage_val =
                            mapping::value_mapping_get(&self.positions, &ctx.msg_sender());
                        __storage_val.set_field("collateralBShares", __val.clone());
                        mapping::value_mapping_set(
                            &mut self.positions,
                            &ctx.msg_sender(),
                            __storage_val,
                        );
                    };
                };
            }
            {
                let __target = (pool.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("transfer(address,uint256)"),
                    &[ctx.msg_sender(), shares.clone()],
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
            {
                let __emit_arg_0 = ctx.msg_sender();
                let __emit_arg_1 = asset.clone();
                let __emit_arg_2 = shares.clone();
                self.emit_unlocked_collateral_64830(
                    ctx,
                    &__emit_arg_0,
                    &__emit_arg_1,
                    &__emit_arg_2,
                )?;
            }
        }
        Ok(())
    }
    pub fn borrow_59911(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let __tup_142 = {
                let __arg_0 = assetType.clone();
                self._get_pool_and_asset_59264(ctx, __arg_0)?
            };
            let mut borrowPool = __tup_142.tuple_get(0usize);
            let mut borrowAsset = __tup_142.tuple_get(1usize);
            let mut collateralType: Value =
                if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                    Value::Enum(AssetType::B)
                } else {
                    Value::Enum(AssetType::A)
                };
            let __tup_143 = {
                let __arg_0 = collateralType.clone();
                self._get_pool_and_asset_59264(ctx, __arg_0)?
            };
            let mut collateralPool = __tup_143.tuple_get(0usize);
            let mut collateralAsset = __tup_143.tuple_get(1usize);
            let mut collateralShares: Value = if (comparison::eq(
                &collateralType.clone(),
                &Value::Enum(AssetType::A),
            ))
            .is_true()
            {
                (mapping::value_mapping_get(&self.positions, &ctx.msg_sender()))
                    .get_field("collateralAShares")
            } else {
                (mapping::value_mapping_get(&self.positions, &ctx.msg_sender()))
                    .get_field("collateralBShares")
            };
            if !(comparison::gt(
                &collateralShares.clone(),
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
                return Err(Revert::error(
                    Value::String("LendingManager: No collateral locked".to_string())
                        .to_string_val(),
                ));
            };
            let mut collateralUnderlying: Value = {
                let __target = (collateralPool.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("convertToAssets(uint256)"),
                    &[collateralShares.clone()],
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
            let mut collateralUSD: Value = {
                let __l = {
                    let __l = collateralUnderlying.clone();
                    let __r = {
                        let __target = (self.price_oracle.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("getPrice(address)"),
                            &[collateralAsset.clone()],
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
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                };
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
                    let __r = {
                        let __target =
                            (cast::uint_to_address(&(collateralAsset.clone()))?).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("decimals()"),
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
                            let __types = vec![
                                abi::parse_abi_type("uint8").unwrap_or(abi::AbiType::Uint(256))
                            ];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    };
                    arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                };
                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
            };
            let mut normalizedDebt: Value =
                if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                    (mapping::value_mapping_get(&self.positions, &ctx.msg_sender()))
                        .get_field("normalizedBorrowA")
                } else {
                    (mapping::value_mapping_get(&self.positions, &ctx.msg_sender()))
                        .get_field("normalizedBorrowB")
                };
            let mut actualDebt: Value = {
                let __arg_0 = normalizedDebt.clone();
                let __arg_1 = {
                    let __target = (borrowPool.clone()).to_address();
                    let __calldata =
                        abi::abi_encode_with_selector(abi::function_selector("index()"), &[]);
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
                let __arg_2 = Value::int(256u16, {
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
                });
                let __arg_3 = Value::Enum(Math::Rounding::Ceil);
                Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
            let mut newDebtUSD: Value = {
                let __l = {
                    let __l = {
                        let __l = actualDebt.clone();
                        let __r = amount.clone();
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = {
                        let __target = (self.price_oracle.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("getPrice(address)"),
                            &[borrowAsset.clone()],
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
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                };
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
                    let __r = {
                        let __target =
                            (cast::uint_to_address(&(borrowAsset.clone()))?).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("decimals()"),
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
                            let __types = vec![
                                abi::parse_abi_type("uint8").unwrap_or(abi::AbiType::Uint(256))
                            ];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    };
                    arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                };
                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
            };
            if !(comparison::le(
                &newDebtUSD.clone(),
                &{
                    let __l = {
                        let __l = collateralUSD.clone();
                        let __r = self.ltv.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = Value::int(256u16, {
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
                    });
                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                },
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("LendingManager: Exceeds LTV".to_string()).to_string_val(),
                ));
            };
            if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                {
                    let __val = {
                        let __lhs =
                            (mapping::value_mapping_get(&self.positions, &ctx.msg_sender()))
                                .get_field("normalizedBorrowA");
                        let __rhs = {
                            let __arg_0 = amount.clone();
                            let __arg_1 = Value::int(256u16, {
                                let __s: &str = "1000000000000000000";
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
                            let __arg_2 = {
                                let __target = (borrowPool.clone()).to_address();
                                let __calldata = abi::abi_encode_with_selector(
                                    abi::function_selector("index()"),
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
                                    let __types = vec![abi::parse_abi_type("uint256")
                                        .unwrap_or(abi::AbiType::Uint(256))];
                                    let __vals = abi::abi_decode(&__result.return_data, &__types)
                                        .unwrap_or_default();
                                    __vals.into_iter().next().unwrap_or(Value::Default)
                                }
                            };
                            let __arg_3 = Value::Enum(Math::Rounding::Ceil);
                            Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                        };
                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    {
                        let mut __storage_val =
                            mapping::value_mapping_get(&self.positions, &ctx.msg_sender());
                        __storage_val.set_field("normalizedBorrowA", __val.clone());
                        mapping::value_mapping_set(
                            &mut self.positions,
                            &ctx.msg_sender(),
                            __storage_val,
                        );
                    };
                };
                {
                    let __arg_0 = Value::Enum(AssetType::A);
                    let __arg_1 = ctx.msg_sender();
                    self._add_debtor_60667(ctx, __arg_0, __arg_1)?
                };
            } else {
                {
                    let __val = {
                        let __lhs =
                            (mapping::value_mapping_get(&self.positions, &ctx.msg_sender()))
                                .get_field("normalizedBorrowB");
                        let __rhs = {
                            let __arg_0 = amount.clone();
                            let __arg_1 = Value::int(256u16, {
                                let __s: &str = "1000000000000000000";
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
                            let __arg_2 = {
                                let __target = (borrowPool.clone()).to_address();
                                let __calldata = abi::abi_encode_with_selector(
                                    abi::function_selector("index()"),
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
                                    let __types = vec![abi::parse_abi_type("uint256")
                                        .unwrap_or(abi::AbiType::Uint(256))];
                                    let __vals = abi::abi_decode(&__result.return_data, &__types)
                                        .unwrap_or_default();
                                    __vals.into_iter().next().unwrap_or(Value::Default)
                                }
                            };
                            let __arg_3 = Value::Enum(Math::Rounding::Ceil);
                            Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                        };
                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    {
                        let mut __storage_val =
                            mapping::value_mapping_get(&self.positions, &ctx.msg_sender());
                        __storage_val.set_field("normalizedBorrowB", __val.clone());
                        mapping::value_mapping_set(
                            &mut self.positions,
                            &ctx.msg_sender(),
                            __storage_val,
                        );
                    };
                };
                {
                    let __arg_0 = Value::Enum(AssetType::B);
                    let __arg_1 = ctx.msg_sender();
                    self._add_debtor_60667(ctx, __arg_0, __arg_1)?
                };
            }
            {
                let __target = (borrowPool.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("borrow(uint256,address)"),
                    &[
                        amount.clone(),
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
                Value::Default
            };
            {
                let __target = (borrowAsset.clone()).to_address();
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
                    let __types =
                        vec![abi::parse_abi_type("bool").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            };
            {
                let __emit_arg_0 = ctx.msg_sender();
                let __emit_arg_1 = borrowAsset.clone();
                let __emit_arg_2 = amount.clone();
                self.emit_borrowed_64839(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
            }
        }
        Ok(())
    }
    pub fn repay_60074(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let __tup_144 = {
                let __arg_0 = assetType.clone();
                self._get_pool_and_asset_59264(ctx, __arg_0)?
            };
            let mut pool = __tup_144.tuple_get(0usize);
            let mut asset = __tup_144.tuple_get(1usize);
            let mut normalizedDebt: Value =
                if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                    (mapping::value_mapping_get(&self.positions, &ctx.msg_sender()))
                        .get_field("normalizedBorrowA")
                } else {
                    (mapping::value_mapping_get(&self.positions, &ctx.msg_sender()))
                        .get_field("normalizedBorrowB")
                };
            let mut actualDebt: Value = {
                let __arg_0 = normalizedDebt.clone();
                let __arg_1 = {
                    let __target = (pool.clone()).to_address();
                    let __calldata =
                        abi::abi_encode_with_selector(abi::function_selector("index()"), &[]);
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
                let __arg_2 = Value::int(256u16, {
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
                });
                let __arg_3 = Value::Enum(Math::Rounding::Ceil);
                Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
            if (comparison::gt(&amount.clone(), &actualDebt.clone(), false)).is_true() {
                amount = actualDebt.clone();
            }
            {
                let __target = (asset.clone()).to_address();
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
                    let __types =
                        vec![abi::parse_abi_type("bool").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            };
            {
                let __target = (asset.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("approve(address,uint256)"),
                    &[cast::uint_to_address(&(pool.clone()))?, amount.clone()],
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
            {
                let __target = (pool.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("repay(uint256)"),
                    &[amount.clone()],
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
            let mut normalizedRepay: Value = {
                let __arg_0 = amount.clone();
                let __arg_1 = Value::int(256u16, {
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
                });
                let __arg_2 = {
                    let __target = (pool.clone()).to_address();
                    let __calldata =
                        abi::abi_encode_with_selector(abi::function_selector("index()"), &[]);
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
                let __arg_3 = Value::Enum(Math::Rounding::Floor);
                Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
            if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                {
                    let __val = {
                        let __l = (mapping::value_mapping_get(&self.positions, &ctx.msg_sender()))
                            .get_field("normalizedBorrowA");
                        let __r = normalizedRepay.clone();
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    {
                        let mut __storage_val =
                            mapping::value_mapping_get(&self.positions, &ctx.msg_sender());
                        __storage_val.set_field("normalizedBorrowA", __val.clone());
                        mapping::value_mapping_set(
                            &mut self.positions,
                            &ctx.msg_sender(),
                            __storage_val,
                        );
                    };
                };
                if (comparison::eq(
                    &(mapping::value_mapping_get(&self.positions, &ctx.msg_sender()))
                        .get_field("normalizedBorrowA"),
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
                    {
                        let __arg_0 = Value::Enum(AssetType::A);
                        let __arg_1 = ctx.msg_sender();
                        self._remove_debtor_60786(ctx, __arg_0, __arg_1)?
                    };
                }
            } else {
                {
                    let __val = {
                        let __l = (mapping::value_mapping_get(&self.positions, &ctx.msg_sender()))
                            .get_field("normalizedBorrowB");
                        let __r = normalizedRepay.clone();
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    {
                        let mut __storage_val =
                            mapping::value_mapping_get(&self.positions, &ctx.msg_sender());
                        __storage_val.set_field("normalizedBorrowB", __val.clone());
                        mapping::value_mapping_set(
                            &mut self.positions,
                            &ctx.msg_sender(),
                            __storage_val,
                        );
                    };
                };
                if (comparison::eq(
                    &(mapping::value_mapping_get(&self.positions, &ctx.msg_sender()))
                        .get_field("normalizedBorrowB"),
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
                    {
                        let __arg_0 = Value::Enum(AssetType::B);
                        let __arg_1 = ctx.msg_sender();
                        self._remove_debtor_60786(ctx, __arg_0, __arg_1)?
                    };
                }
            }
            {
                let __emit_arg_0 = ctx.msg_sender();
                let __emit_arg_1 = asset.clone();
                let __emit_arg_2 = amount.clone();
                self.emit_repaid_64848(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
            }
        }
        Ok(())
    }
    pub fn can_liquidate_60147(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut target: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut normalizedDebt: Value =
                if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                    (mapping::value_mapping_get(&self.positions, &target.clone()))
                        .get_field("normalizedBorrowA")
                } else {
                    (mapping::value_mapping_get(&self.positions, &target.clone()))
                        .get_field("normalizedBorrowB")
                };
            if (comparison::eq(
                &normalizedDebt.clone(),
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
                return Ok(Value::Bool(false));
            }
            let mut collateralType: Value =
                if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                    Value::Enum(AssetType::B)
                } else {
                    Value::Enum(AssetType::A)
                };
            let __tup_145 = {
                let mut __arg_0 = mapping::value_mapping_get(&self.positions, &target.clone());
                let __arg_1 = assetType.clone();
                let __call_result = self._get_debt_info_59425(ctx, &mut __arg_0, __arg_1)?;
                mapping::value_mapping_set(&mut self.positions, &target.clone(), __arg_0);
                __call_result
            };
            let mut debtUSD = __tup_145.tuple_get(2usize);
            let __tup_146 = {
                let mut __arg_0 = mapping::value_mapping_get(&self.positions, &target.clone());
                let __arg_1 = collateralType.clone();
                let __call_result = self._get_collateral_59341(ctx, &mut __arg_0, __arg_1)?;
                mapping::value_mapping_set(&mut self.positions, &target.clone(), __arg_0);
                __call_result
            };
            let mut collateralUSD = __tup_146.tuple_get(2usize);
            return Ok(comparison::gt(
                &debtUSD.clone(),
                &{
                    let __l = {
                        let __l = collateralUSD.clone();
                        let __r = self.lt.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = Value::int(256u16, {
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
                    });
                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                },
                false,
            ));
        }
        Ok(Value::Default)
    }
    pub fn is_bad_debt_60215(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut target: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut normalizedDebt: Value =
                if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                    (mapping::value_mapping_get(&self.positions, &target.clone()))
                        .get_field("normalizedBorrowA")
                } else {
                    (mapping::value_mapping_get(&self.positions, &target.clone()))
                        .get_field("normalizedBorrowB")
                };
            if (comparison::eq(
                &normalizedDebt.clone(),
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
                return Ok(Value::Bool(false));
            }
            let mut collateralType: Value =
                if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                    Value::Enum(AssetType::B)
                } else {
                    Value::Enum(AssetType::A)
                };
            let __tup_147 = {
                let mut __arg_0 = mapping::value_mapping_get(&self.positions, &target.clone());
                let __arg_1 = assetType.clone();
                let __call_result = self._get_debt_info_59425(ctx, &mut __arg_0, __arg_1)?;
                mapping::value_mapping_set(&mut self.positions, &target.clone(), __arg_0);
                __call_result
            };
            let mut debtUSD = __tup_147.tuple_get(2usize);
            let __tup_148 = {
                let mut __arg_0 = mapping::value_mapping_get(&self.positions, &target.clone());
                let __arg_1 = collateralType.clone();
                let __call_result = self._get_collateral_59341(ctx, &mut __arg_0, __arg_1)?;
                mapping::value_mapping_set(&mut self.positions, &target.clone(), __arg_0);
                __call_result
            };
            let mut collateralUSD = __tup_148.tuple_get(2usize);
            return Ok(comparison::gt(
                &debtUSD.clone(),
                &collateralUSD.clone(),
                false,
            ));
        }
        Ok(Value::Default)
    }
    pub fn get_debt_60271(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut target: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut actualDebt = Value::uint(256u16, U256::ZERO);
        {
            if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                actualDebt = {
                    let __arg_0 = (mapping::value_mapping_get(&self.positions, &target.clone()))
                        .get_field("normalizedBorrowA");
                    let __arg_1 = {
                        let __target = (self.pool_a.clone()).to_address();
                        let __calldata =
                            abi::abi_encode_with_selector(abi::function_selector("index()"), &[]);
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
                    let __arg_2 = Value::int(256u16, {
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
                    });
                    let __arg_3 = Value::Enum(Math::Rounding::Ceil);
                    Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                };
            } else {
                actualDebt = {
                    let __arg_0 = (mapping::value_mapping_get(&self.positions, &target.clone()))
                        .get_field("normalizedBorrowB");
                    let __arg_1 = {
                        let __target = (self.pool_b.clone()).to_address();
                        let __calldata =
                            abi::abi_encode_with_selector(abi::function_selector("index()"), &[]);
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
                    let __arg_2 = Value::int(256u16, {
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
                    });
                    let __arg_3 = Value::Enum(Math::Rounding::Ceil);
                    Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                };
            }
        }
        Ok(actualDebt)
    }
    pub fn liquidate_60444(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut target: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut collateralShares_ = Value::uint(256u16, U256::ZERO);
        {
            if !({
                let __arg_0 = assetType.clone();
                let __arg_1 = target.clone();
                self.can_liquidate_60147(ctx, __arg_0, __arg_1)?
            })
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("LendingManager: Position is healthy".to_string())
                        .to_string_val(),
                ));
            };
            let __tup_149 = {
                let __arg_0 = assetType.clone();
                self._get_pool_and_asset_59264(ctx, __arg_0)?
            };
            let mut debtPool = __tup_149.tuple_get(0usize);
            let mut debtAsset = __tup_149.tuple_get(1usize);
            let mut actualDebt: Value = {
                let __arg_0 = assetType.clone();
                let __arg_1 = target.clone();
                self.get_debt_60271(ctx, __arg_0, __arg_1)?
            };
            {
                let __target = (debtAsset.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("transferFrom(address,address,uint256)"),
                    &[
                        ctx.msg_sender(),
                        cast::uint_to_address(&(Value::Address(ctx.this)))?,
                        actualDebt.clone(),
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
            {
                let __target = (debtAsset.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("approve(address,uint256)"),
                    &[
                        cast::uint_to_address(&(debtPool.clone()))?,
                        actualDebt.clone(),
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
            {
                let __target = (debtPool.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("repay(uint256)"),
                    &[actualDebt.clone()],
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
            if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                {
                    let __val = Value::int(256u16, {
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
                        let mut __storage_val =
                            mapping::value_mapping_get(&self.positions, &target.clone());
                        __storage_val.set_field("normalizedBorrowA", __val.clone());
                        mapping::value_mapping_set(
                            &mut self.positions,
                            &target.clone(),
                            __storage_val,
                        );
                    };
                };
                {
                    let __arg_0 = Value::Enum(AssetType::A);
                    let __arg_1 = target.clone();
                    self._remove_debtor_60786(ctx, __arg_0, __arg_1)?
                };
            } else {
                {
                    let __val = Value::int(256u16, {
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
                        let mut __storage_val =
                            mapping::value_mapping_get(&self.positions, &target.clone());
                        __storage_val.set_field("normalizedBorrowB", __val.clone());
                        mapping::value_mapping_set(
                            &mut self.positions,
                            &target.clone(),
                            __storage_val,
                        );
                    };
                };
                {
                    let __arg_0 = Value::Enum(AssetType::B);
                    let __arg_1 = target.clone();
                    self._remove_debtor_60786(ctx, __arg_0, __arg_1)?
                };
            }
            let mut collateralType: Value =
                if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                    Value::Enum(AssetType::B)
                } else {
                    Value::Enum(AssetType::A)
                };
            let __tup_150 = {
                let __arg_0 = collateralType.clone();
                self._get_pool_and_asset_59264(ctx, __arg_0)?
            };
            let mut collateralPool = __tup_150.tuple_get(0usize);
            let mut collateralAsset = __tup_150.tuple_get(1usize);
            if (comparison::eq(&collateralType.clone(), &Value::Enum(AssetType::A))).is_true() {
                collateralShares_ = (mapping::value_mapping_get(&self.positions, &target.clone()))
                    .get_field("collateralAShares");
                {
                    let __val = Value::int(256u16, {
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
                        let mut __storage_val =
                            mapping::value_mapping_get(&self.positions, &target.clone());
                        __storage_val.set_field("collateralAShares", __val.clone());
                        mapping::value_mapping_set(
                            &mut self.positions,
                            &target.clone(),
                            __storage_val,
                        );
                    };
                };
            } else {
                collateralShares_ = (mapping::value_mapping_get(&self.positions, &target.clone()))
                    .get_field("collateralBShares");
                {
                    let __val = Value::int(256u16, {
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
                        let mut __storage_val =
                            mapping::value_mapping_get(&self.positions, &target.clone());
                        __storage_val.set_field("collateralBShares", __val.clone());
                        mapping::value_mapping_set(
                            &mut self.positions,
                            &target.clone(),
                            __storage_val,
                        );
                    };
                };
            }
            {
                let __target = (collateralPool.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("transfer(address,uint256)"),
                    &[ctx.msg_sender(), collateralShares_.clone()],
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
            {
                let __emit_arg_0 = ctx.msg_sender();
                let __emit_arg_1 = target.clone();
                let __emit_arg_2 = debtAsset.clone();
                let __emit_arg_3 = actualDebt.clone();
                let __emit_arg_4 = collateralAsset.clone();
                let __emit_arg_5 = collateralShares_.clone();
                self.emit_liquidation_64864(
                    ctx,
                    &__emit_arg_0,
                    &__emit_arg_1,
                    &__emit_arg_2,
                    &__emit_arg_3,
                    &__emit_arg_4,
                    &__emit_arg_5,
                )?;
            }
        }
        Ok(collateralShares_)
    }
    pub fn get_liquidatable_60614(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut users = Value::Array(Vec::new());
        let mut collateralShares = Value::Array(Vec::new());
        let mut debtAmounts = Value::Array(Vec::new());
        {
            let mut debtors: Value =
                if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                    self.debtors_a.clone()
                } else {
                    self.debtors_b.clone()
                };
            let mut total: Value = match &debtors.clone() {
                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                Value::String(s) => Value::uint(256, U256::from(s.len())),
                Value::Uint { val, .. } if !val.is_zero() => {
                    Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                }
                _ => Value::uint(256, U256::ZERO),
            };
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
                        let __c = comparison::lt(&i.clone(), &total.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            if ({
                                let __arg_0 = assetType.clone();
                                let __arg_1 = array::value_array_get(
                                    &debtors.clone(),
                                    &i.clone(),
                                    &mut ctx.mem,
                                )?;
                                self.can_liquidate_60147(ctx, __arg_0, __arg_1)?
                            })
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
                        let __new_val = arithmetic::increment(ctx, &i.clone(), 256u16, false)?;
                        i = __new_val.clone();
                        __new_val
                    };
                }
            }
            users = Value::Array(vec![
                Value::Default;
                (count.clone()).to_u256().as_limbs()[0] as usize
            ]);
            collateralShares = Value::Array(vec![
                Value::Default;
                (count.clone()).to_u256().as_limbs()[0] as usize
            ]);
            debtAmounts = Value::Array(vec![
                Value::Default;
                (count.clone()).to_u256().as_limbs()[0] as usize
            ]);
            let mut idx: Value = Value::int(256u16, {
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
                        let __c = comparison::lt(&i.clone(), &total.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            let mut usr: Value =
                                array::value_array_get(&debtors.clone(), &i.clone(), &mut ctx.mem)?;
                            if ({
                                let __arg_0 = assetType.clone();
                                let __arg_1 = usr.clone();
                                self.can_liquidate_60147(ctx, __arg_0, __arg_1)?
                            })
                            .is_true()
                            {
                                {
                                    let __val = usr.clone();
                                    array::value_array_set(
                                        &mut users,
                                        &idx.clone(),
                                        __val.clone(),
                                        &mut ctx.mem,
                                    )?;
                                };
                                let mut collateralType: Value = if (comparison::eq(
                                    &assetType.clone(),
                                    &Value::Enum(AssetType::A),
                                ))
                                .is_true()
                                {
                                    Value::Enum(AssetType::B)
                                } else {
                                    Value::Enum(AssetType::A)
                                };
                                if (comparison::eq(
                                    &collateralType.clone(),
                                    &Value::Enum(AssetType::A),
                                ))
                                .is_true()
                                {
                                    {
                                        let __val = (mapping::value_mapping_get(
                                            &self.positions.clone(),
                                            &usr.clone(),
                                        ))
                                        .get_field("collateralAShares");
                                        array::value_array_set(
                                            &mut collateralShares,
                                            &idx.clone(),
                                            __val.clone(),
                                            &mut ctx.mem,
                                        )?;
                                    };
                                } else {
                                    {
                                        let __val = (mapping::value_mapping_get(
                                            &self.positions.clone(),
                                            &usr.clone(),
                                        ))
                                        .get_field("collateralBShares");
                                        array::value_array_set(
                                            &mut collateralShares,
                                            &idx.clone(),
                                            __val.clone(),
                                            &mut ctx.mem,
                                        )?;
                                    };
                                }
                                {
                                    let __val = {
                                        let __arg_0 = assetType.clone();
                                        let __arg_1 = usr.clone();
                                        self.get_debt_60271(ctx, __arg_0, __arg_1)?
                                    };
                                    array::value_array_set(
                                        &mut debtAmounts,
                                        &idx.clone(),
                                        __val.clone(),
                                        &mut ctx.mem,
                                    )?;
                                };
                                {
                                    let __old_val = idx.clone();
                                    let __new_val =
                                        arithmetic::increment(ctx, &__old_val, 256u16, false)?;
                                    idx = __new_val;
                                    __old_val
                                };
                            }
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
        Ok(Value::Tuple(vec![users, collateralShares, debtAmounts]))
    }
    pub fn _add_debtor_60667(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut user: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                if (Value::Bool(
                    !(mapping::value_mapping_get(&self.is_debtor_a.clone(), &user.clone()))
                        .is_true(),
                ))
                .is_true()
                {
                    {
                        let __val = Value::Bool(true);
                        mapping::value_mapping_set(
                            &mut self.is_debtor_a,
                            &user.clone(),
                            __val.clone(),
                        );
                    };
                    {
                        let _ = array::value_array_push(&mut self.debtors_a, user.clone());
                        array::sync_push_to_storage(ctx, &self.debtors_a.clone(), U256::from(10))?;
                        Value::Default
                    };
                }
            } else {
                if (Value::Bool(
                    !(mapping::value_mapping_get(&self.is_debtor_b.clone(), &user.clone()))
                        .is_true(),
                ))
                .is_true()
                {
                    {
                        let __val = Value::Bool(true);
                        mapping::value_mapping_set(
                            &mut self.is_debtor_b,
                            &user.clone(),
                            __val.clone(),
                        );
                    };
                    {
                        let _ = array::value_array_push(&mut self.debtors_b, user.clone());
                        array::sync_push_to_storage(ctx, &self.debtors_b.clone(), U256::from(11))?;
                        Value::Default
                    };
                }
            }
        }
        Ok(())
    }
    pub fn _remove_debtor_60786(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut user: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                if (mapping::value_mapping_get(&self.is_debtor_a.clone(), &user.clone())).is_true()
                {
                    {
                        let __val = Value::Bool(false);
                        mapping::value_mapping_set(
                            &mut self.is_debtor_a,
                            &user.clone(),
                            __val.clone(),
                        );
                    };
                    let mut len: Value = match &self.debtors_a.clone() {
                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                        Value::Uint { val, .. } if !val.is_zero() => {
                            Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                        }
                        _ => Value::uint(256, U256::ZERO),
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
                                let __c = comparison::lt(&i.clone(), &len.clone(), false);
                                __c.is_true()
                            }) {
                                break;
                            }
                            '__for_body_0: {
                                {
                                    if (comparison::eq(
                                        &array::value_array_get(
                                            &self.debtors_a.clone(),
                                            &i.clone(),
                                            &mut ctx.mem,
                                        )?,
                                        &user.clone(),
                                    ))
                                    .is_true()
                                    {
                                        {
                                            let __val = array::value_array_get(
                                                &self.debtors_a.clone(),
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
                                                &mut self.debtors_a,
                                                &i.clone(),
                                                __val.clone(),
                                                &mut ctx.mem,
                                            )?;
                                        };
                                        {
                                            let __pop_result =
                                                array::value_array_pop(&mut self.debtors_a)?;
                                            array::sync_pop_to_storage(
                                                ctx,
                                                &self.debtors_a.clone(),
                                                U256::from(10),
                                            )?;
                                            __pop_result
                                        };
                                        break '__for_loop_0;
                                    }
                                }
                            }
                            {
                                let __new_val =
                                    arithmetic::increment(ctx, &i.clone(), 256u16, false)?;
                                i = __new_val.clone();
                                __new_val
                            };
                        }
                    }
                }
            } else {
                if (mapping::value_mapping_get(&self.is_debtor_b.clone(), &user.clone())).is_true()
                {
                    {
                        let __val = Value::Bool(false);
                        mapping::value_mapping_set(
                            &mut self.is_debtor_b,
                            &user.clone(),
                            __val.clone(),
                        );
                    };
                    let mut len: Value = match &self.debtors_b.clone() {
                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                        Value::Uint { val, .. } if !val.is_zero() => {
                            Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                        }
                        _ => Value::uint(256, U256::ZERO),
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
                                let __c = comparison::lt(&i.clone(), &len.clone(), false);
                                __c.is_true()
                            }) {
                                break;
                            }
                            '__for_body_0: {
                                {
                                    if (comparison::eq(
                                        &array::value_array_get(
                                            &self.debtors_b.clone(),
                                            &i.clone(),
                                            &mut ctx.mem,
                                        )?,
                                        &user.clone(),
                                    ))
                                    .is_true()
                                    {
                                        {
                                            let __val = array::value_array_get(
                                                &self.debtors_b.clone(),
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
                                                &mut self.debtors_b,
                                                &i.clone(),
                                                __val.clone(),
                                                &mut ctx.mem,
                                            )?;
                                        };
                                        {
                                            let __pop_result =
                                                array::value_array_pop(&mut self.debtors_b)?;
                                            array::sync_pop_to_storage(
                                                ctx,
                                                &self.debtors_b.clone(),
                                                U256::from(11),
                                            )?;
                                            __pop_result
                                        };
                                        break '__for_loop_0;
                                    }
                                }
                            }
                            {
                                let __new_val =
                                    arithmetic::increment(ctx, &i.clone(), 256u16, false)?;
                                i = __new_val.clone();
                                __new_val
                            };
                        }
                    }
                }
            }
        }
        Ok(())
    }
    pub fn pool_a_64631(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_pool_a());
        Ok(Value::Default)
    }
    pub fn pool_b_64637(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_pool_b());
        Ok(Value::Default)
    }
    pub fn asset_a_64643(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_asset_a());
        Ok(Value::Default)
    }
    pub fn asset_b_64649(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_asset_b());
        Ok(Value::Default)
    }
    pub fn ltv_64654(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_ltv());
        Ok(Value::Default)
    }
    pub fn lt_64659(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_lt());
        Ok(Value::Default)
    }
    pub fn price_oracle_64665(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_price_oracle());
        Ok(Value::Default)
    }
    pub fn pools_set_64670(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_pools_set());
        Ok(Value::Default)
    }
    pub fn min_collateral_usd_64675(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_min_collateral_usd());
        Ok(Value::Default)
    }
    pub fn debtors_a_64682(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_debtors_a(index));
        Ok(Value::Default)
    }
    pub fn debtors_b_64689(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_debtors_b(index));
        Ok(Value::Default)
    }
    pub fn positions_64702(&mut self, ctx: &mut ExecCtx, mut user: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut collateralAShares = Value::uint(256u16, U256::ZERO);
        let mut normalizedBorrowB = Value::uint(256u16, U256::ZERO);
        let mut collateralBShares = Value::uint(256u16, U256::ZERO);
        let mut normalizedBorrowA = Value::uint(256u16, U256::ZERO);
        return Ok(self.__get_positions(user));
        Ok(Value::Tuple(vec![
            collateralAShares,
            normalizedBorrowB,
            collateralBShares,
            normalizedBorrowA,
        ]))
    }
    pub fn is_debtor_a_64709(&mut self, ctx: &mut ExecCtx, mut user: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_is_debtor_a(user));
        Ok(Value::Default)
    }
    pub fn is_debtor_b_64716(&mut self, ctx: &mut ExecCtx, mut user: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_is_debtor_b(user));
        Ok(Value::Default)
    }
    pub fn __ILendingManager_get_debt_64726(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut user: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut actualDebt = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "getDebt")));
        Ok(actualDebt)
    }
    pub fn __ILendingManager_can_liquidate_64736(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut target: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "canLiquidate"
        )));
    }
    pub fn __ILendingManager_is_bad_debt_64746(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut target: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "isBadDebt")));
    }
    pub fn __ILendingManager_get_liquidatable_64761(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut users = Value::Array(Vec::new());
        let mut collateralShares = Value::Array(Vec::new());
        let mut debtAmounts = Value::Array(Vec::new());
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getLiquidatable"
        )));
        Ok(Value::Tuple(vec![users, collateralShares, debtAmounts]))
    }
    pub fn __ILendingManager_set_pools_64770(
        &mut self,
        ctx: &mut ExecCtx,
        mut poolA_: Value,
        mut poolB_: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "setPools")));
        Ok(())
    }
    pub fn __ILendingManager_lock_collateral_64778(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut shares: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "lockCollateral"
        )));
        Ok(())
    }
    pub fn __ILendingManager_unlock_collateral_64786(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut shares: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "unlockCollateral"
        )));
        Ok(())
    }
    pub fn __ILendingManager_borrow_64794(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "borrow")));
        Ok(())
    }
    pub fn __ILendingManager_repay_64802(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "repay")));
        Ok(())
    }
    pub fn __ILendingManager_liquidate_64812(
        &mut self,
        ctx: &mut ExecCtx,
        mut assetType: Value,
        mut target: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut collateralShares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "liquidate")));
        Ok(collateralShares)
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
    pub fn emit_locked_collateral_64821(
        &self,
        ctx: &mut ExecCtx,
        user: &Value,
        asset: &Value,
        shares: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "LockedCollateral",
            "",
            &[("user", user.clone()), ("asset", asset.clone())],
            &[("shares", shares.clone())],
        )
    }
    pub fn emit_unlocked_collateral_64830(
        &self,
        ctx: &mut ExecCtx,
        user: &Value,
        asset: &Value,
        shares: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "UnlockedCollateral",
            "",
            &[("user", user.clone()), ("asset", asset.clone())],
            &[("shares", shares.clone())],
        )
    }
    pub fn emit_borrowed_64839(
        &self,
        ctx: &mut ExecCtx,
        user: &Value,
        asset: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Borrowed",
            "",
            &[("user", user.clone()), ("asset", asset.clone())],
            &[("amount", amount.clone())],
        )
    }
    pub fn emit_repaid_64848(
        &self,
        ctx: &mut ExecCtx,
        user: &Value,
        asset: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Repaid",
            "",
            &[("user", user.clone()), ("asset", asset.clone())],
            &[("amount", amount.clone())],
        )
    }
    pub fn emit_liquidation_64864(
        &self,
        ctx: &mut ExecCtx,
        liquidator: &Value,
        target: &Value,
        debtAsset: &Value,
        debtRepaid: &Value,
        collateralAsset: &Value,
        collateralSeized: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Liquidation",
            "",
            &[
                ("liquidator", liquidator.clone()),
                ("target", target.clone()),
            ],
            &[
                ("debtAsset", debtAsset.clone()),
                ("debtRepaid", debtRepaid.clone()),
                ("collateralAsset", collateralAsset.clone()),
                ("collateralSeized", collateralSeized.clone()),
            ],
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
    pub fn __get_pool_a(&self) -> Value {
        self.pool_a.clone()
    }
    pub fn __get_pool_b(&self) -> Value {
        self.pool_b.clone()
    }
    pub fn __get_asset_a(&self) -> Value {
        self.asset_a.clone()
    }
    pub fn __get_asset_b(&self) -> Value {
        self.asset_b.clone()
    }
    pub fn __get_min_collateral_usd(&self) -> Value {
        Self::MIN_COLLATERAL_USD()
    }
    pub fn __get_ltv(&self) -> Value {
        self.ltv.clone()
    }
    pub fn __get_lt(&self) -> Value {
        self.lt.clone()
    }
    pub fn __get_price_oracle(&self) -> Value {
        self.price_oracle.clone()
    }
    pub fn __get_pools_set(&self) -> Value {
        self.pools_set.clone()
    }
    pub fn __get_positions(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.positions.clone(), &__key0)
    }
    pub fn __get_debtors_a(&self, __key0: Value) -> Value {
        array::value_array_get(
            &self.debtors_a.clone(),
            &__key0,
            &mut sol_sym_engine::memory::Memory::default(),
        )
        .unwrap_or(Value::Default)
    }
    pub fn __get_debtors_b(&self, __key0: Value) -> Value {
        array::value_array_get(
            &self.debtors_b.clone(),
            &__key0,
            &mut sol_sym_engine::memory::Memory::default(),
        )
        .unwrap_or(Value::Default)
    }
    pub fn __get_is_debtor_a(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.is_debtor_a.clone(), &__key0)
    }
    pub fn __get_is_debtor_b(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.is_debtor_b.clone(), &__key0)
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
            [165u8, 37u8, 48u8, 108u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.set_pools_59199(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [39u8, 118u8, 166u8, 186u8] => {
                let __types = vec![abi::AbiType::Uint(8u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.lock_collateral_59508(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [218u8, 75u8, 223u8, 96u8] => {
                let __types = vec![abi::AbiType::Uint(8u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.unlock_collateral_59671(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [19u8, 123u8, 15u8, 209u8] => {
                let __types = vec![abi::AbiType::Uint(8u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.borrow_59911(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [100u8, 214u8, 101u8, 194u8] => {
                let __types = vec![abi::AbiType::Uint(8u16), abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.repay_60074(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [120u8, 220u8, 145u8, 134u8] => {
                let __types = vec![abi::AbiType::Uint(8u16), abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.can_liquidate_60147(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [184u8, 61u8, 143u8, 164u8] => {
                let __types = vec![abi::AbiType::Uint(8u16), abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.is_bad_debt_60215(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [21u8, 103u8, 165u8, 14u8] => {
                let __types = vec![abi::AbiType::Uint(8u16), abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.get_debt_60271(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [121u8, 170u8, 68u8, 152u8] => {
                let __types = vec![abi::AbiType::Uint(8u16), abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.liquidate_60444(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [55u8, 191u8, 219u8, 205u8] => {
                let __types = vec![abi::AbiType::Uint(8u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.get_liquidatable_60614(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [203u8, 191u8, 66u8, 95u8] => {
                let __result = self.__get_pool_a();
                Ok(abi::abi_encode_return(&__result))
            }
            [212u8, 162u8, 170u8, 51u8] => {
                let __result = self.__get_pool_b();
                Ok(abi::abi_encode_return(&__result))
            }
            [178u8, 148u8, 101u8, 245u8] => {
                let __result = self.__get_asset_a();
                Ok(abi::abi_encode_return(&__result))
            }
            [53u8, 131u8, 51u8, 7u8] => {
                let __result = self.__get_asset_b();
                Ok(abi::abi_encode_return(&__result))
            }
            [98u8, 150u8, 93u8, 142u8] => {
                let __result = self.__get_ltv();
                Ok(abi::abi_encode_return(&__result))
            }
            [190u8, 200u8, 48u8, 11u8] => {
                let __result = self.__get_lt();
                Ok(abi::abi_encode_return(&__result))
            }
            [38u8, 48u8, 193u8, 47u8] => {
                let __result = self.__get_price_oracle();
                Ok(abi::abi_encode_return(&__result))
            }
            [70u8, 105u8, 49u8, 149u8] => {
                let __result = self.__get_pools_set();
                Ok(abi::abi_encode_return(&__result))
            }
            [44u8, 102u8, 51u8, 90u8] => {
                let __result = self.__get_min_collateral_usd();
                Ok(abi::abi_encode_return(&__result))
            }
            [36u8, 98u8, 192u8, 170u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_debtors_a(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [61u8, 108u8, 204u8, 52u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_debtors_b(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [85u8, 245u8, 117u8, 16u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_positions(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [118u8, 11u8, 147u8, 150u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_is_debtor_a(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [38u8, 2u8, 12u8, 87u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_is_debtor_b(__p0);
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
impl calls::CallHandler for LendingManager {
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
impl recon_transpile::dsl::Constructable for LendingManager {
    fn construct(&mut self, ctx: &mut ExecCtx, args: Vec<Value>) -> EngineResult<()> {
        self.__constructor(ctx, args[0].clone(), args[1].clone(), args[2].clone())
    }
}
impl Default for LendingManager {
    fn default() -> Self {
        Self::new()
    }
}
pub struct LendingManagerApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for LendingManagerApi {
    type Handler = LendingManager;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
        self.addr
    }
}
impl LendingManagerApi {
    pub fn set_pools(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "setPools(address,address)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn lock_collateral(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "lockCollateral(uint8,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn unlock_collateral(
        &self,
        p0: U256,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "unlockCollateral(uint8,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn borrow(&self, p0: U256, p1: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "borrow(uint8,uint256)").args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn repay(&self, p0: U256, p1: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "repay(uint8,uint256)").args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn can_liquidate(
        &self,
        p0: U256,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "canLiquidate(uint8,address)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn is_bad_debt(
        &self,
        p0: U256,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "isBadDebt(uint8,address)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_debt(
        &self,
        p0: U256,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getDebt(uint8,address)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn liquidate(
        &self,
        p0: U256,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "liquidate(uint8,address)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_liquidatable(
        &self,
        p0: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<(
        Vec<alloy_primitives::Address>,
        Vec<U256>,
        Vec<U256>,
    )> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getLiquidatable(uint8)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn pool_a(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "poolA()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn pool_b(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "poolB()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn asset_a(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "assetA()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn asset_b(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "assetB()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn ltv(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "LTV()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn lt(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "LT()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn price_oracle(
        &self,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "priceOracle()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn pools_set(&self) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "poolsSet()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn min_collateral_usd(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "MIN_COLLATERAL_USD()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn debtors_a(
        &self,
        p0: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "debtorsA(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn debtors_b(
        &self,
        p0: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "debtorsB(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn positions(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<Position::Returns> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "positions(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn is_debtor_a(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "isDebtorA(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn is_debtor_b(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "isDebtorB(address)")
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
