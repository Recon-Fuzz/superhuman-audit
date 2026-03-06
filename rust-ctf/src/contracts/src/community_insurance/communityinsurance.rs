use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: erc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: utils :: safeerc20 :: * ; pub use crate :: contracts :: src :: interfaces :: icommunityinsurance :: * ; pub use crate :: contracts :: src :: interfaces :: ilendingpool :: * ; pub use crate :: contracts :: src :: interfaces :: irewarddistributor :: * ; pub use crate :: contracts :: src :: interfaces :: ilendingmanager :: * ; pub use crate :: contracts :: src :: interfaces :: ilendingfactory :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: draft_ierc6093 :: * ;
pub mod WithdrawRequest {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("shares".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("timestamp".to_string(), Value::uint(256u16, U256::ZERO));
        Value::Struct(map)
    }
    pub fn new(shares: impl IntoValue, timestamp: impl IntoValue) -> Value {
        let mut map = IndexMap::new();
        map.insert("shares".to_string(), IntoValue::into_value(shares));
        map.insert("timestamp".to_string(), IntoValue::into_value(timestamp));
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
            map.insert("shares".to_string(), values[0usize].clone());
            map.insert("timestamp".to_string(), values[1usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["shares", "timestamp"];
}
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct CommunityInsurance {
    pub __ERC20__balances: Value,
    pub __ERC20__allowances: Value,
    pub __ERC20__total_supply: Value,
    pub __ERC20__name: Value,
    pub __ERC20__symbol: Value,
    pub factory: Value,
    pub reward_distributor: Value,
    pub withdraw_delay: Value,
    pub minimal_withdraw: Value,
    pub total_locked_shares: Value,
    pub supported_assets: Value,
    pub is_supported: Value,
    pub withdraw_requests: Value,
    pub internal_balance: Value,
}
impl CommunityInsurance {
    pub fn new() -> Self {
        Self {
            __ERC20__balances: mapping::value_mapping_default(),
            __ERC20__allowances: mapping::value_mapping_default(),
            __ERC20__total_supply: Value::uint(256u16, U256::ZERO),
            __ERC20__name: Value::String(String::new()),
            __ERC20__symbol: Value::String(String::new()),
            factory: Value::Default,
            reward_distributor: Value::Default,
            withdraw_delay: Value::uint(256u16, U256::ZERO),
            minimal_withdraw: Value::uint(256u16, U256::ZERO),
            total_locked_shares: Value::uint(256u16, U256::ZERO),
            supported_assets: Value::Array(Vec::new()),
            is_supported: mapping::value_mapping_default(),
            withdraw_requests: mapping::value_mapping_default(),
            internal_balance: mapping::value_mapping_default(),
        }
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut name_: Value,
        mut symbol_: Value,
        mut factory_: Value,
        mut rewardDistributor_: Value,
        mut assets_: Value,
        mut withdrawDelay_: Value,
        mut minimalWithdraw_: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut name_ = name_.clone();
        let mut symbol_ = symbol_.clone();
        {
            let mut name_ = name_.clone();
            let mut symbol_ = symbol_.clone();
            {
                self.__ERC20__name = name_.clone();
                self.__ERC20__symbol = symbol_.clone();
            }
        }
        {
            if !(comparison::gt(
                &match &assets_.clone() {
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
                return Err(Revert::error(
                    Value::String("No assets".to_string()).to_string_val(),
                ));
            };
            self.factory = factory_.clone();
            self.reward_distributor = rewardDistributor_.clone();
            self.withdraw_delay = withdrawDelay_.clone();
            self.minimal_withdraw = minimalWithdraw_.clone();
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
                            &match &assets_.clone() {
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
                            let mut asset: Value =
                                array::value_array_get(&assets_.clone(), &i.clone(), &mut ctx.mem)?;
                            if !(Value::Bool(
                                (comparison::ne(
                                    &cast::uint_to_address(&(asset.clone()))?,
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
                                                let __u = U256::from_str_radix(__s, 10)
                                                    .unwrap_or(U256::ZERO);
                                                I256::from_raw(__u)
                                            }
                                        })),
                                    )?,
                                ))
                                .is_true()
                                    && (Value::Bool(
                                        !(mapping::value_mapping_get(
                                            &self.is_supported.clone(),
                                            &asset.clone(),
                                        ))
                                        .is_true(),
                                    ))
                                    .is_true(),
                            ))
                            .is_true()
                            {
                                return Err(Revert::error(
                                    Value::String("Invalid or duplicate asset".to_string())
                                        .to_string_val(),
                                ));
                            };
                            {
                                let __val = Value::Bool(true);
                                mapping::value_mapping_set(
                                    &mut self.is_supported,
                                    &asset.clone(),
                                    __val.clone(),
                                );
                            };
                            {
                                let _ = array::value_array_push(
                                    &mut self.supported_assets,
                                    asset.clone(),
                                );
                                array::sync_push_to_storage(
                                    ctx,
                                    &self.supported_assets.clone(),
                                    U256::from(10),
                                )?;
                                Value::Default
                            };
                            {
                                let __val = {
                                    let __target = (asset.clone()).to_address();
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
                                        let __types = vec![abi::parse_abi_type("uint256")
                                            .unwrap_or(abi::AbiType::Uint(256))];
                                        let __vals =
                                            abi::abi_decode(&__result.return_data, &__types)
                                                .unwrap_or_default();
                                        __vals.into_iter().next().unwrap_or(Value::Default)
                                    }
                                };
                                mapping::value_mapping_set(
                                    &mut self.internal_balance,
                                    &asset.clone(),
                                    __val.clone(),
                                );
                            };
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
        }
        Ok(())
    }
    pub fn total_assets_52663(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut n: Value = match &self.supported_assets.clone() {
                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                Value::String(s) => Value::uint(256, U256::from(s.len())),
                Value::Uint { val, .. } if !val.is_zero() => {
                    Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                }
                _ => Value::uint(256, U256::ZERO),
            };
            let mut arr: Value = Value::Array(vec![
                Value::Default;
                (n.clone()).to_u256().as_limbs()[0] as usize
            ]);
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
                        let __c = comparison::lt(&i.clone(), &n.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            {
                                let __val = mapping::value_mapping_get(
                                    &self.internal_balance.clone(),
                                    &array::value_array_get(
                                        &self.supported_assets.clone(),
                                        &i.clone(),
                                        &mut ctx.mem,
                                    )?,
                                );
                                array::value_array_set(
                                    &mut arr,
                                    &i.clone(),
                                    __val.clone(),
                                    &mut ctx.mem,
                                )?;
                            };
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
            return Ok(arr.clone());
        }
        Ok(Value::Default)
    }
    pub fn deposit_52806(&mut self, ctx: &mut ExecCtx, mut amounts: Value) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut n: Value = match &self.supported_assets.clone() {
                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                Value::String(s) => Value::uint(256, U256::from(s.len())),
                Value::Uint { val, .. } if !val.is_zero() => {
                    Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                }
                _ => Value::uint(256, U256::ZERO),
            };
            if !(comparison::eq(
                &match &amounts.clone() {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                },
                &n.clone(),
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Bad length".to_string()).to_string_val(),
                ));
            };
            let mut supply: Value = { self.total_supply_40550(ctx)? };
            let mut preBal: Value = { self.total_assets_52663(ctx)? };
            let mut mintShares: Value = Value::uint(256u16, U256::ZERO);
            if (comparison::eq(
                &supply.clone(),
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
                mintShares = Value::int(256u16, {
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
            } else {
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
                            let __c = comparison::lt(&i.clone(), &n.clone(), false);
                            __c.is_true()
                        }) {
                            break;
                        }
                        '__for_body_0: {
                            {
                                if !(comparison::gt(
                                    &array::value_array_get(
                                        &preBal.clone(),
                                        &i.clone(),
                                        &mut ctx.mem,
                                    )?,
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
                                    return Err(Revert::error(
                                        Value::String("Zero pool balance".to_string())
                                            .to_string_val(),
                                    ));
                                };
                                let mut candidate: Value = {
                                    let __l = {
                                        let __l = array::value_array_get(
                                            &amounts.clone(),
                                            &i.clone(),
                                            &mut ctx.mem,
                                        )?;
                                        let __r = supply.clone();
                                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                                    };
                                    let __r = array::value_array_get(
                                        &preBal.clone(),
                                        &i.clone(),
                                        &mut ctx.mem,
                                    )?;
                                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                                };
                                if (comparison::eq(
                                    &i.clone(),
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
                                    mintShares = candidate.clone();
                                } else {
                                    if !(comparison::eq(&candidate.clone(), &mintShares.clone()))
                                        .is_true()
                                    {
                                        return Err(Revert::error(
                                            Value::String("Unequal ratio".to_string())
                                                .to_string_val(),
                                        ));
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
            }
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
                        let __c = comparison::lt(&i.clone(), &n.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            let mut asset: Value = array::value_array_get(
                                &self.supported_assets.clone(),
                                &i.clone(),
                                &mut ctx.mem,
                            )?;
                            {
                                let __arg_0 = asset.clone();
                                let __arg_1 = ctx.msg_sender();
                                let __arg_2 = cast::uint_to_address(&(Value::Address(ctx.this)))?;
                                let __arg_3 = array::value_array_get(
                                    &amounts.clone(),
                                    &i.clone(),
                                    &mut ctx.mem,
                                )?;
                                SafeERC20::safe_transfer_from_41895(
                                    ctx, __arg_0, __arg_1, __arg_2, __arg_3,
                                )?
                            };
                            {
                                let __val = {
                                    let __lhs = mapping::value_mapping_get(
                                        &self.internal_balance.clone(),
                                        &asset.clone(),
                                    );
                                    let __rhs = array::value_array_get(
                                        &amounts.clone(),
                                        &i.clone(),
                                        &mut ctx.mem,
                                    )?;
                                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                                };
                                mapping::value_mapping_set(
                                    &mut self.internal_balance,
                                    &asset.clone(),
                                    __val.clone(),
                                );
                            };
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
            {
                let __arg_0 = ctx.msg_sender();
                let __arg_1 = mintShares.clone();
                self._mint_40817(ctx, __arg_0, __arg_1)?
            };
        }
        Ok(())
    }
    pub fn request_withdraw_52866(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if !(comparison::gt(
                &shares.clone(),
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
                    Value::String("Zero shares".to_string()).to_string_val(),
                ));
            };
            if !(comparison::ge(
                &{
                    let __arg_0 = ctx.msg_sender();
                    self.balance_of_40563(ctx, __arg_0)?
                },
                &{
                    let __l =
                        (mapping::value_mapping_get(&self.withdraw_requests, &ctx.msg_sender()))
                            .get_field("shares");
                    let __r = shares.clone();
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                },
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Insufficient free".to_string()).to_string_val(),
                ));
            };
            {
                let __val = {
                    let __lhs =
                        (mapping::value_mapping_get(&self.withdraw_requests, &ctx.msg_sender()))
                            .get_field("shares");
                    let __rhs = shares.clone();
                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                {
                    let mut __storage_val =
                        mapping::value_mapping_get(&self.withdraw_requests, &ctx.msg_sender());
                    __storage_val.set_field("shares", __val.clone());
                    mapping::value_mapping_set(
                        &mut self.withdraw_requests,
                        &ctx.msg_sender(),
                        __storage_val,
                    );
                };
            };
            {
                let __val = ctx.block_timestamp();
                {
                    let mut __storage_val =
                        mapping::value_mapping_get(&self.withdraw_requests, &ctx.msg_sender());
                    __storage_val.set_field("timestamp", __val.clone());
                    mapping::value_mapping_set(
                        &mut self.withdraw_requests,
                        &ctx.msg_sender(),
                        __storage_val,
                    );
                };
            };
            self.total_locked_shares = {
                let __lhs = self.total_locked_shares.clone();
                let __rhs = shares.clone();
                arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
            };
            if !(comparison::ge(
                &(mapping::value_mapping_get(&self.withdraw_requests, &ctx.msg_sender()))
                    .get_field("shares"),
                &self.minimal_withdraw.clone(),
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Below minimal".to_string()).to_string_val(),
                ));
            };
        }
        Ok(())
    }
    pub fn complete_withdraw_52979(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut req: Value =
                mapping::value_mapping_get(&self.withdraw_requests.clone(), &ctx.msg_sender());
            if !(comparison::gt(
                &(req.clone()).get_field("shares"),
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
                    Value::String("No request".to_string()).to_string_val(),
                ));
            };
            if !(comparison::ge(
                &ctx.block_timestamp(),
                &{
                    let __l = (req.clone()).get_field("timestamp");
                    let __r = self.withdraw_delay.clone();
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                },
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Too early".to_string()).to_string_val(),
                ));
            };
            let mut shares: Value = (req.clone()).get_field("shares");
            {
                {
                    let __val = Value::Default;
                    mapping::value_mapping_set(
                        &mut self.withdraw_requests,
                        &ctx.msg_sender(),
                        __val.clone(),
                    );
                };
                Value::Default
            };
            self.total_locked_shares = {
                let __lhs = self.total_locked_shares.clone();
                let __rhs = shares.clone();
                arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
            };
            let mut supply: Value = { self.total_supply_40550(ctx)? };
            let mut n: Value = match &self.supported_assets.clone() {
                Value::Array(a) => Value::uint(256, U256::from(a.len())),
                Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                Value::String(s) => Value::uint(256, U256::from(s.len())),
                Value::Uint { val, .. } if !val.is_zero() => {
                    Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                }
                _ => Value::uint(256, U256::ZERO),
            };
            {
                let __arg_0 = ctx.msg_sender();
                let __arg_1 = shares.clone();
                self._burn_40850(ctx, __arg_0, __arg_1)?
            };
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
                        let __c = comparison::lt(&i.clone(), &n.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            let mut asset: Value = array::value_array_get(
                                &self.supported_assets.clone(),
                                &i.clone(),
                                &mut ctx.mem,
                            )?;
                            let mut prev: Value = mapping::value_mapping_get(
                                &self.internal_balance.clone(),
                                &asset.clone(),
                            );
                            let mut out: Value = {
                                let __l = {
                                    let __l = shares.clone();
                                    let __r = prev.clone();
                                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                                };
                                let __r = supply.clone();
                                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                            };
                            {
                                let __val = {
                                    let __l = prev.clone();
                                    let __r = out.clone();
                                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                };
                                mapping::value_mapping_set(
                                    &mut self.internal_balance,
                                    &asset.clone(),
                                    __val.clone(),
                                );
                            };
                            {
                                let __arg_0 = asset.clone();
                                let __arg_1 = ctx.msg_sender();
                                let __arg_2 = out.clone();
                                SafeERC20::safe_transfer_41864(ctx, __arg_0, __arg_1, __arg_2)?
                            };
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
        }
        Ok(())
    }
    pub fn liquidate_bad_debt_53197(
        &mut self,
        ctx: &mut ExecCtx,
        mut manager: Value,
        mut user: Value,
        mut assetType: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut collateralShares = Value::uint(256u16, U256::ZERO);
        let mut receivedAmount = Value::uint(256u16, U256::ZERO);
        {
            let mut fac: Value = self.factory.clone();
            let mut count: Value = {
                let __target = (fac.clone()).to_address();
                let __calldata =
                    abi::abi_encode_with_selector(abi::function_selector("getTrioCount()"), &[]);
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
            let mut found: Value = Value::Bool(false);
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
                        let __c = comparison::lt(&i.clone(), &count.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            let __tup_14 = {
                                let __target = (fac.clone()).to_address();
                                let __calldata = abi::abi_encode_with_selector(
                                    abi::function_selector("getTrio(uint256)"),
                                    &[i.clone()],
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
                                    let __types: Vec<abi::AbiType> = vec![
                                        abi::parse_abi_type("address")
                                            .unwrap_or(abi::AbiType::Uint(256)),
                                        abi::parse_abi_type("address")
                                            .unwrap_or(abi::AbiType::Uint(256)),
                                        abi::parse_abi_type("address")
                                            .unwrap_or(abi::AbiType::Uint(256)),
                                    ];
                                    let __vals = abi::abi_decode(&__result.return_data, &__types)
                                        .unwrap_or_default();
                                    if __vals.len() == 1 {
                                        __vals.into_iter().next().unwrap()
                                    } else {
                                        Value::Tuple(__vals)
                                    }
                                }
                            };
                            let mut m = __tup_14.tuple_get(0usize);
                            if (comparison::eq(
                                &cast::uint_to_address(&(m.clone()))?,
                                &cast::uint_to_address(&(manager.clone()))?,
                            ))
                            .is_true()
                            {
                                found = Value::Bool(true);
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
            if !(found.clone()).is_true() {
                return Err(Revert::error(
                    Value::String("Unknown manager".to_string()).to_string_val(),
                ));
            };
            let mut lm: Value = manager.clone();
            if !(Value::Bool(
                (mapping::value_mapping_get(&self.is_supported.clone(), &{
                    let __target = (lm.clone()).to_address();
                    let __calldata =
                        abi::abi_encode_with_selector(abi::function_selector("assetA()"), &[]);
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
                }))
                .is_true()
                    && (mapping::value_mapping_get(&self.is_supported.clone(), &{
                        let __target = (lm.clone()).to_address();
                        let __calldata =
                            abi::abi_encode_with_selector(abi::function_selector("assetB()"), &[]);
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
                                vec![abi::parse_abi_type("address")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    }))
                    .is_true(),
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Assets not supported".to_string()).to_string_val(),
                ));
            };
            if !({
                let __target = (lm.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("isBadDebt(uint8,address)"),
                    &[assetType.clone(), user.clone()],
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
                    Value::String("Not bad debt".to_string()).to_string_val(),
                ));
            };
            let mut debtToken: Value = Value::Default;
            let mut collateralToken: Value = Value::Default;
            let mut collateralPool: Value = Value::Default;
            if (comparison::eq(&assetType.clone(), &Value::Enum(AssetType::A))).is_true() {
                debtToken = {
                    let __target = (lm.clone()).to_address();
                    let __calldata =
                        abi::abi_encode_with_selector(abi::function_selector("assetA()"), &[]);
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
                collateralToken = {
                    let __target = (lm.clone()).to_address();
                    let __calldata =
                        abi::abi_encode_with_selector(abi::function_selector("assetB()"), &[]);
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
                collateralPool = {
                    let __target = (lm.clone()).to_address();
                    let __calldata =
                        abi::abi_encode_with_selector(abi::function_selector("poolB()"), &[]);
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
            } else {
                debtToken = {
                    let __target = (lm.clone()).to_address();
                    let __calldata =
                        abi::abi_encode_with_selector(abi::function_selector("assetB()"), &[]);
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
                collateralToken = {
                    let __target = (lm.clone()).to_address();
                    let __calldata =
                        abi::abi_encode_with_selector(abi::function_selector("assetA()"), &[]);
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
                collateralPool = {
                    let __target = (lm.clone()).to_address();
                    let __calldata =
                        abi::abi_encode_with_selector(abi::function_selector("poolA()"), &[]);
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
            }
            let mut debtAmount: Value = {
                let __target = (lm.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("getDebt(uint8,address)"),
                    &[assetType.clone(), user.clone()],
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
            {
                let __arg_0 = debtToken.clone();
                let __arg_1 = cast::uint_to_address(&(manager.clone()))?;
                let __arg_2 = debtAmount.clone();
                SafeERC20::force_approve_42065(ctx, __arg_0, __arg_1, __arg_2)?
            };
            collateralShares = {
                let __target = (lm.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("liquidate(uint8,address)"),
                    &[assetType.clone(), user.clone()],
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
            {
                let __val = {
                    let __lhs = mapping::value_mapping_get(
                        &self.internal_balance.clone(),
                        &debtToken.clone(),
                    );
                    let __rhs = debtAmount.clone();
                    arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(
                    &mut self.internal_balance,
                    &debtToken.clone(),
                    __val.clone(),
                );
            };
            receivedAmount = {
                let __target = (collateralPool.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("redeem(uint256,address,address)"),
                    &[
                        collateralShares.clone(),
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
                    let __types =
                        vec![abi::parse_abi_type("uint256").unwrap_or(abi::AbiType::Uint(256))];
                    let __vals =
                        abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                    __vals.into_iter().next().unwrap_or(Value::Default)
                }
            };
            {
                let __val = {
                    let __lhs = mapping::value_mapping_get(
                        &self.internal_balance.clone(),
                        &collateralToken.clone(),
                    );
                    let __rhs = receivedAmount.clone();
                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(
                    &mut self.internal_balance,
                    &collateralToken.clone(),
                    __val.clone(),
                );
            };
            return Ok(Value::Tuple(vec![
                collateralShares.clone(),
                receivedAmount.clone(),
            ]));
        }
        Ok(Value::Tuple(vec![collateralShares, receivedAmount]))
    }
    pub fn free_balance_of_53215(
        &mut self,
        ctx: &mut ExecCtx,
        mut user: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __l = {
                    let __arg_0 = user.clone();
                    self.balance_of_40563(ctx, __arg_0)?
                };
                let __r =
                    (mapping::value_mapping_get(&self.withdraw_requests.clone(), &user.clone()))
                        .get_field("shares");
                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
            });
        }
        Ok(Value::Default)
    }
    pub fn free_supply_53227(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __l = { self.total_supply_40550(ctx)? };
                let __r = self.total_locked_shares.clone();
                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
            });
        }
        Ok(Value::Default)
    }
    pub fn _update_53431(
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
                let mut locked: Value =
                    (mapping::value_mapping_get(&self.withdraw_requests.clone(), &from.clone()))
                        .get_field("shares");
                if !(comparison::ge(
                    &{
                        let __arg_0 = from.clone();
                        self.balance_of_40563(ctx, __arg_0)?
                    },
                    &{
                        let __l = locked.clone();
                        let __r = value.clone();
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    },
                    false,
                ))
                .is_true()
                {
                    return Err(Revert::error(
                        Value::String("Transfer exceeds free balance".to_string()).to_string_val(),
                    ));
                };
            }
            self.__ERC20__update_40784(ctx, from.clone(), to.clone(), value.clone())?;
            let mut totalFree: Value = { self.free_supply_53227(ctx)? };
            if (Value::Bool(
                (comparison::eq(&from.clone(), &to.clone())).is_true()
                    && (comparison::ne(
                        &from.clone(),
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
                let mut free: Value = {
                    let __l = {
                        let __arg_0 = from.clone();
                        self.balance_of_40563(ctx, __arg_0)?
                    };
                    let __r = (mapping::value_mapping_get(
                        &self.withdraw_requests.clone(),
                        &from.clone(),
                    ))
                    .get_field("shares");
                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                };
                match (|| -> EngineResult<Value> {
                    Ok({
                        let __target = (self.reward_distributor.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("updateReward(address,uint256,uint256)"),
                            &[from.clone(), free.clone(), totalFree.clone()],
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
                    })
                })() {
                    Ok(_) => {}
                    Err(__e) => {}
                }
                return Ok(());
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
                let mut delta: Value = Value::int(256u16, {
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
                let mut originalShares: Value =
                    (mapping::value_mapping_get(&self.withdraw_requests, &from.clone()))
                        .get_field("shares");
                if (comparison::gt(
                    &originalShares.clone(),
                    &{
                        let __arg_0 = from.clone();
                        self.balance_of_40563(ctx, __arg_0)?
                    },
                    false,
                ))
                .is_true()
                {
                    delta = {
                        let __l = originalShares.clone();
                        let __r = {
                            let __arg_0 = from.clone();
                            self.balance_of_40563(ctx, __arg_0)?
                        };
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    self.total_locked_shares = {
                        let __lhs = self.total_locked_shares.clone();
                        let __rhs = delta.clone();
                        arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    {
                        let __val = {
                            let __lhs = (mapping::value_mapping_get(
                                &self.withdraw_requests,
                                &from.clone(),
                            ))
                            .get_field("shares");
                            let __rhs = delta.clone();
                            arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                        };
                        {
                            let mut __storage_val =
                                mapping::value_mapping_get(&self.withdraw_requests, &from.clone());
                            __storage_val.set_field("shares", __val.clone());
                            mapping::value_mapping_set(
                                &mut self.withdraw_requests,
                                &from.clone(),
                                __storage_val,
                            );
                        };
                    };
                    if (comparison::eq(
                        &(mapping::value_mapping_get(&self.withdraw_requests, &from.clone()))
                            .get_field("shares"),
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
                        {
                            {
                                let __val = Value::Default;
                                mapping::value_mapping_set(
                                    &mut self.withdraw_requests,
                                    &from.clone(),
                                    __val.clone(),
                                );
                            };
                            Value::Default
                        };
                    }
                }
                let mut freeFrom: Value = {
                    let __l = {
                        let __l = {
                            let __arg_0 = from.clone();
                            self.balance_of_40563(ctx, __arg_0)?
                        };
                        let __r = value.clone();
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = originalShares.clone();
                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                };
                match (|| -> EngineResult<Value> {
                    Ok({
                        let __target = (self.reward_distributor.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("updateReward(address,uint256,uint256)"),
                            &[from.clone(), freeFrom.clone(), totalFree.clone()],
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
                    })
                })() {
                    Ok(_) => {}
                    Err(__e) => {}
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
                let mut freeTo: Value = {
                    let __l = {
                        let __l = {
                            let __arg_0 = to.clone();
                            self.balance_of_40563(ctx, __arg_0)?
                        };
                        let __r = (mapping::value_mapping_get(
                            &self.withdraw_requests.clone(),
                            &to.clone(),
                        ))
                        .get_field("shares");
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = value.clone();
                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                };
                match (|| -> EngineResult<Value> {
                    Ok({
                        let __target = (self.reward_distributor.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("updateReward(address,uint256,uint256)"),
                            &[to.clone(), freeTo.clone(), totalFree.clone()],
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
                    })
                })() {
                    Ok(_) => {}
                    Err(__e) => {}
                }
            }
        }
        Ok(())
    }
    pub fn factory_63466(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_factory());
        Ok(Value::Default)
    }
    pub fn reward_distributor_63472(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_reward_distributor());
        Ok(Value::Default)
    }
    pub fn withdraw_delay_63477(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_withdraw_delay());
        Ok(Value::Default)
    }
    pub fn minimal_withdraw_63482(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_minimal_withdraw());
        Ok(Value::Default)
    }
    pub fn supported_assets_63490(
        &mut self,
        ctx: &mut ExecCtx,
        mut index: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_supported_assets(index));
        Ok(Value::Default)
    }
    pub fn is_supported_63498(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_is_supported(token));
        Ok(Value::Default)
    }
    pub fn withdraw_requests_63507(
        &mut self,
        ctx: &mut ExecCtx,
        mut user: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut shares = Value::uint(256u16, U256::ZERO);
        let mut timestamp = Value::uint(256u16, U256::ZERO);
        return Ok(self.__get_withdraw_requests(user));
        Ok(Value::Tuple(vec![shares, timestamp]))
    }
    pub fn total_locked_shares_63512(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_total_locked_shares());
        Ok(Value::Default)
    }
    pub fn internal_balance_63520(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_internal_balance(token));
        Ok(Value::Default)
    }
    pub fn __ICommunityInsurance_total_assets_63526(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "totalAssets")));
    }
    pub fn __ICommunityInsurance_free_balance_of_63533(
        &mut self,
        ctx: &mut ExecCtx,
        mut user: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "freeBalanceOf"
        )));
    }
    pub fn __ICommunityInsurance_free_supply_63538(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "freeSupply")));
    }
    pub fn __ICommunityInsurance_deposit_63544(
        &mut self,
        ctx: &mut ExecCtx,
        mut amounts: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "deposit")));
        Ok(())
    }
    pub fn __ICommunityInsurance_request_withdraw_63549(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "requestWithdraw"
        )));
        Ok(())
    }
    pub fn __ICommunityInsurance_complete_withdraw_63552(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "completeWithdraw"
        )));
        Ok(())
    }
    pub fn __ICommunityInsurance_liquidate_bad_debt_63567(
        &mut self,
        ctx: &mut ExecCtx,
        mut manager: Value,
        mut user: Value,
        mut assetType: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut collateralShares = Value::uint(256u16, U256::ZERO);
        let mut receivedAmount = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "liquidateBadDebt"
        )));
        Ok(Value::Tuple(vec![collateralShares, receivedAmount]))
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
    pub fn decimals_40541(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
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
        Ok(Value::Default)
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
                self._update_53431(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn __ERC20__update_40784(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<()> {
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
                self._update_53431(ctx, __arg_0, __arg_1, __arg_2)?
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
                self._update_53431(ctx, __arg_0, __arg_1, __arg_2)?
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
                let __k0_15 = owner.clone();
                let __k1_16 = spender.clone();
                let mut __t0_17 =
                    mapping::value_mapping_get(&self.__ERC20__allowances.clone(), &__k0_15);
                let __val = value.clone();
                mapping::value_mapping_set(&mut __t0_17, &__k1_16, __val.clone());
                mapping::value_mapping_set(&mut self.__ERC20__allowances, &__k0_15, __t0_17);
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
    pub fn __get_factory(&self) -> Value {
        self.factory.clone()
    }
    pub fn __get_reward_distributor(&self) -> Value {
        self.reward_distributor.clone()
    }
    pub fn __get_withdraw_delay(&self) -> Value {
        self.withdraw_delay.clone()
    }
    pub fn __get_minimal_withdraw(&self) -> Value {
        self.minimal_withdraw.clone()
    }
    pub fn __get_total_locked_shares(&self) -> Value {
        self.total_locked_shares.clone()
    }
    pub fn __get_supported_assets(&self, __key0: Value) -> Value {
        array::value_array_get(
            &self.supported_assets.clone(),
            &__key0,
            &mut sol_sym_engine::memory::Memory::default(),
        )
        .unwrap_or(Value::Default)
    }
    pub fn __get_is_supported(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.is_supported.clone(), &__key0)
    }
    pub fn __get_withdraw_requests(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.withdraw_requests.clone(), &__key0)
    }
    pub fn __get_internal_balance(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.internal_balance.clone(), &__key0)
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
            [1u8, 225u8, 209u8, 20u8] => {
                let __result = self.total_assets_52663(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [89u8, 139u8, 142u8, 113u8] => {
                let __types = vec![abi::AbiType::Array(Box::new(abi::AbiType::Uint(256u16)))];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.deposit_52806(ctx, __p0)?;
                Ok(vec![])
            }
            [116u8, 84u8, 0u8, 201u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.request_withdraw_52866(ctx, __p0)?;
                Ok(vec![])
            }
            [247u8, 86u8, 250u8, 33u8] => {
                self.complete_withdraw_52979(ctx)?;
                Ok(vec![])
            }
            [2u8, 100u8, 99u8, 243u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Uint(8u16),
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __result = self.liquidate_bad_debt_53197(ctx, __p0, __p1, __p2)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [84u8, 62u8, 153u8, 84u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.free_balance_of_53215(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [36u8, 166u8, 171u8, 12u8] => {
                let __result = self.free_supply_53227(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [196u8, 90u8, 1u8, 85u8] => {
                let __result = self.__get_factory();
                Ok(abi::abi_encode_return(&__result))
            }
            [172u8, 194u8, 22u8, 106u8] => {
                let __result = self.__get_reward_distributor();
                Ok(abi::abi_encode_return(&__result))
            }
            [2u8, 136u8, 163u8, 156u8] => {
                let __result = self.__get_withdraw_delay();
                Ok(abi::abi_encode_return(&__result))
            }
            [164u8, 213u8, 98u8, 196u8] => {
                let __result = self.__get_minimal_withdraw();
                Ok(abi::abi_encode_return(&__result))
            }
            [198u8, 141u8, 187u8, 55u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_supported_assets(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [79u8, 18u8, 156u8, 83u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_is_supported(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [82u8, 223u8, 73u8, 236u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_withdraw_requests(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [129u8, 195u8, 155u8, 236u8] => {
                let __result = self.__get_total_locked_shares();
                Ok(abi::abi_encode_return(&__result))
            }
            [246u8, 157u8, 191u8, 85u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_internal_balance(__p0);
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
            [49u8, 60u8, 229u8, 103u8] => {
                let __result = self.decimals_40541(ctx)?;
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
impl calls::CallHandler for CommunityInsurance {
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
impl recon_transpile::dsl::Constructable for CommunityInsurance {
    fn construct(&mut self, ctx: &mut ExecCtx, args: Vec<Value>) -> EngineResult<()> {
        self.__constructor(
            ctx,
            args[0].clone(),
            args[1].clone(),
            args[2].clone(),
            args[3].clone(),
            args[4].clone(),
            args[5].clone(),
            args[6].clone(),
        )
    }
}
impl Default for CommunityInsurance {
    fn default() -> Self {
        Self::new()
    }
}
pub struct CommunityInsuranceApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for CommunityInsuranceApi {
    type Handler = CommunityInsurance;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
        self.addr
    }
}
impl CommunityInsuranceApi {
    pub fn total_assets(&self) -> recon_transpile::dsl::TypedCallBuilder<Vec<U256>> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "totalAssets()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn deposit(&self, p0: Value) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "deposit(uint256[])").args(vec![p0]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn request_withdraw(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "requestWithdraw(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn complete_withdraw(&self) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "completeWithdraw()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn liquidate_bad_debt(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
        p2: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<(U256, U256)> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "liquidateBadDebt(address,address,uint8)",
        )
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn free_balance_of(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "freeBalanceOf(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn free_supply(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "freeSupply()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn factory(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "factory()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn reward_distributor(
        &self,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "rewardDistributor()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn withdraw_delay(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "withdrawDelay()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn minimal_withdraw(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "minimalWithdraw()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn supported_assets(
        &self,
        p0: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "supportedAssets(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn is_supported(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "isSupported(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn withdraw_requests(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<WithdrawRequest::Returns> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "withdrawRequests(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn total_locked_shares(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "totalLockedShares()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn internal_balance(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "internalBalance(address)")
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
    pub fn decimals(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "decimals()");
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
