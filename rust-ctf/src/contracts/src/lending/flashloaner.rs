pub use crate::contracts::lib_::openzeppelin_contracts::contracts::access::ownable::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::utils::safeerc20::*;
use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::context::*;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::reentrancyguard::*;
pub use crate::contracts::src::interfaces::iflashloaner::*;
pub use crate::contracts::src::interfaces::ilendingfactory::*;
pub use crate::contracts::src::interfaces::ilendingpool::*;
use crate::*;
pub mod PoolWithdrawal {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("pool".to_string(), Value::Default);
        map.insert(
            "withdrawnAmount".to_string(),
            Value::uint(256u16, U256::ZERO),
        );
        Value::Struct(map)
    }
    pub fn new(pool: impl IntoValue, withdrawn_amount: impl IntoValue) -> Value {
        let mut map = IndexMap::new();
        map.insert("pool".to_string(), IntoValue::into_value(pool));
        map.insert(
            "withdrawnAmount".to_string(),
            IntoValue::into_value(withdrawn_amount),
        );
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
            map.insert("pool".to_string(), values[0usize].clone());
            map.insert("withdrawnAmount".to_string(), values[1usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["pool", "withdrawnAmount"];
}
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct FlashLoaner {
    pub __Ownable__owner: Value,
    pub factory: Value,
    pub flashloan_fee: Value,
    pub flashloan_fee_recipient: Value,
    pub accrued_fees: Value,
}
impl FlashLoaner {
    pub fn new() -> Self {
        Self {
            __Ownable__owner: Value::Address(alloy_primitives::Address::ZERO),
            factory: Value::Default,
            flashloan_fee: Value::uint(256u16, U256::ZERO),
            flashloan_fee_recipient: Value::Address(alloy_primitives::Address::ZERO),
            accrued_fees: mapping::value_mapping_default(),
        }
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut _factory: Value,
        mut _flashloanFee: Value,
        mut _flashloanFeeRecipient: Value,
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
            if !(comparison::ne(
                &_flashloanFeeRecipient.clone(),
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
                    Value::String("FlashLoaner: Invalid fee recipient".to_string()).to_string_val(),
                ));
            };
            self.factory = _factory.clone();
            self.flashloan_fee = _flashloanFee.clone();
            self.flashloan_fee_recipient = _flashloanFeeRecipient.clone();
        }
        Ok(())
    }
    pub fn flashloan_58556(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
        mut amount: Value,
        mut receiver: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut trioCount: Value = {
                let __target = (self.factory.clone()).to_address();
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
            let mut totalWithdrawn: Value = Value::int(256u16, {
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
            let mut withdrawals: Value = Value::Array(vec![
                Value::Default;
                ({
                    let __l = Value::int(256u16, {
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
                    });
                    let __r = trioCount.clone();
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                })
                .to_u256()
                .as_limbs()[0] as usize
            ]);
            let mut wIndex: Value = Value::int(256u16, {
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
                        let __c = Value::Bool(
                            (comparison::lt(&i.clone(), &trioCount.clone(), false)).is_true()
                                && (comparison::lt(
                                    &totalWithdrawn.clone(),
                                    &amount.clone(),
                                    false,
                                ))
                                .is_true(),
                        );
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            let __tup_9 = {
                                let __target = (self.factory.clone()).to_address();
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
                            let mut poolA = __tup_9.tuple_get(1usize);
                            let mut poolB = __tup_9.tuple_get(2usize);
                            if (comparison::eq(
                                &cast::uint_to_address(
                                    &({
                                        let __target = (poolA.clone()).to_address();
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
                                            let __vals =
                                                abi::abi_decode(&__result.return_data, &__types)
                                                    .unwrap_or_default();
                                            __vals.into_iter().next().unwrap_or(Value::Default)
                                        }
                                    }),
                                )?,
                                &cast::uint_to_address(&(asset.clone()))?,
                            ))
                            .is_true()
                            {
                                let mut poolCash: Value = {
                                    let __target = (poolA.clone()).to_address();
                                    let __calldata = abi::abi_encode_with_selector(
                                        abi::function_selector("getCash()"),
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
                                        let __vals =
                                            abi::abi_decode(&__result.return_data, &__types)
                                                .unwrap_or_default();
                                        __vals.into_iter().next().unwrap_or(Value::Default)
                                    }
                                };
                                if (comparison::gt(
                                    &poolCash.clone(),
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
                                    let mut amountToGet: Value = {
                                        let __l = amount.clone();
                                        let __r = totalWithdrawn.clone();
                                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                    };
                                    let mut toWithdraw: Value = if (comparison::lt(
                                        &amountToGet.clone(),
                                        &poolCash.clone(),
                                        false,
                                    ))
                                    .is_true()
                                    {
                                        amountToGet.clone()
                                    } else {
                                        poolCash.clone()
                                    };
                                    let mut withdrawn: Value = {
                                        let __target = (poolA.clone()).to_address();
                                        let __calldata = abi::abi_encode_with_selector(
                                            abi::function_selector("flashloanWithdraw(uint256)"),
                                            &[toWithdraw.clone()],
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
                                    totalWithdrawn = {
                                        let __lhs = totalWithdrawn.clone();
                                        let __rhs = withdrawn.clone();
                                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                                    };
                                    {
                                        let __val = {
                                            let mut __map = IndexMap::new();
                                            __map.insert("pool".to_string(), poolA.clone());
                                            __map.insert(
                                                "withdrawnAmount".to_string(),
                                                withdrawn.clone(),
                                            );
                                            Value::Struct(__map)
                                        };
                                        array::value_array_set(
                                            &mut withdrawals,
                                            &wIndex.clone(),
                                            __val.clone(),
                                            &mut ctx.mem,
                                        )?;
                                    };
                                    {
                                        let __old_val = wIndex.clone();
                                        let __new_val =
                                            arithmetic::increment(ctx, &__old_val, 256u16, false)?;
                                        wIndex = __new_val;
                                        __old_val
                                    };
                                }
                            }
                            if (comparison::lt(&totalWithdrawn.clone(), &amount.clone(), false))
                                .is_true()
                            {
                                if (comparison::eq(
                                    &cast::uint_to_address(
                                        &({
                                            let __target = (poolB.clone()).to_address();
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
                                                let __vals = abi::abi_decode(
                                                    &__result.return_data,
                                                    &__types,
                                                )
                                                .unwrap_or_default();
                                                __vals.into_iter().next().unwrap_or(Value::Default)
                                            }
                                        }),
                                    )?,
                                    &cast::uint_to_address(&(asset.clone()))?,
                                ))
                                .is_true()
                                {
                                    let mut poolCash: Value = {
                                        let __target = (poolB.clone()).to_address();
                                        let __calldata = abi::abi_encode_with_selector(
                                            abi::function_selector("getCash()"),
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
                                            let __vals =
                                                abi::abi_decode(&__result.return_data, &__types)
                                                    .unwrap_or_default();
                                            __vals.into_iter().next().unwrap_or(Value::Default)
                                        }
                                    };
                                    if (comparison::gt(
                                        &poolCash.clone(),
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
                                    {
                                        let mut amountToGet: Value = {
                                            let __l = amount.clone();
                                            let __r = totalWithdrawn.clone();
                                            arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                        };
                                        let mut toWithdraw: Value = if (comparison::lt(
                                            &amountToGet.clone(),
                                            &poolCash.clone(),
                                            false,
                                        ))
                                        .is_true()
                                        {
                                            amountToGet.clone()
                                        } else {
                                            poolCash.clone()
                                        };
                                        let mut withdrawn: Value = {
                                            let __target = (poolB.clone()).to_address();
                                            let __calldata = abi::abi_encode_with_selector(
                                                abi::function_selector(
                                                    "flashloanWithdraw(uint256)",
                                                ),
                                                &[toWithdraw.clone()],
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
                                                let __vals = abi::abi_decode(
                                                    &__result.return_data,
                                                    &__types,
                                                )
                                                .unwrap_or_default();
                                                __vals.into_iter().next().unwrap_or(Value::Default)
                                            }
                                        };
                                        totalWithdrawn = {
                                            let __lhs = totalWithdrawn.clone();
                                            let __rhs = withdrawn.clone();
                                            arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                                        };
                                        {
                                            let __val = {
                                                let mut __map = IndexMap::new();
                                                __map.insert("pool".to_string(), poolB.clone());
                                                __map.insert(
                                                    "withdrawnAmount".to_string(),
                                                    withdrawn.clone(),
                                                );
                                                Value::Struct(__map)
                                            };
                                            array::value_array_set(
                                                &mut withdrawals,
                                                &wIndex.clone(),
                                                __val.clone(),
                                                &mut ctx.mem,
                                            )?;
                                        };
                                        {
                                            let __old_val = wIndex.clone();
                                            let __new_val = arithmetic::increment(
                                                ctx, &__old_val, 256u16, false,
                                            )?;
                                            wIndex = __new_val;
                                            __old_val
                                        };
                                    }
                                }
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
            if !(comparison::ge(&totalWithdrawn.clone(), &amount.clone(), false)).is_true() {
                return Err(Revert::error(
                    Value::String("FlashLoaner: Insufficient liquidity".to_string())
                        .to_string_val(),
                ));
            };
            let mut token: Value = asset.clone();
            let mut initialBalance: Value = {
                let __target = (token.clone()).to_address();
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
            let mut fee: Value = {
                let __l = {
                    let __l = {
                        let __l = amount.clone();
                        let __r = self.flashloan_fee.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = Value::int(256u16, {
                        let __s: &str = "10000";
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
                };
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
            {
                let __arg_0 = token.clone();
                let __arg_1 = receiver.clone();
                let __arg_2 = amount.clone();
                SafeERC20::safe_transfer_41864(ctx, __arg_0, __arg_1, __arg_2)?
            };
            match (|| -> EngineResult<Value> {
                Ok({
                    let __target = (receiver.clone()).to_address();
                    let __calldata = abi::abi_encode_with_selector(
                        abi::function_selector("onCallback(bytes)"),
                        &[data.clone()],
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
                Err(__e) => {
                    if let Revert::Error { message: ref __msg } = __e {
                        let mut reason = Value::String(__msg.clone());
                        {
                            return Err(Revert::error(
                                {
                                    let mut __result = Vec::new();
                                    __result.extend_from_slice(
                                        &(Value::String(
                                            "FlashLoanReceiver callback failed: ".to_string(),
                                        ))
                                        .to_bytes(),
                                    );
                                    __result.extend_from_slice(&(reason.clone()).to_bytes());
                                    Value::Bytes(__result)
                                }
                                .to_string_val(),
                            ));
                        }
                    } else {
                        let mut lowLevelData = match &__e {
                            Revert::Error { message } => {
                                Value::Bytes(abi::encode_error_string(message))
                            }
                            Revert::Panic { code } => Value::Bytes(abi::encode_panic(*code)),
                            Revert::Custom { selector, data } => {
                                let mut __full = selector.to_vec();
                                __full.extend_from_slice(data);
                                Value::Bytes(__full)
                            }
                            Revert::Raw { data } => Value::Bytes(data.clone()),
                        };
                        {
                            {
                                let mut __mem = std::mem::take(&mut ctx.mem);
                                lowLevelData = match &lowLevelData {
                                    Value::Uint { .. } => lowLevelData.clone(),
                                    _ => {
                                        let __bytes_data = lowLevelData.to_bytes();
                                        let __ptr = yul_ops::mload(&mut __mem, U256::from(0x40u64));
                                        let __ptr = if __ptr.is_zero() {
                                            U256::from(0x80u64)
                                        } else {
                                            __ptr
                                        };
                                        yul_ops::mstore(
                                            &mut __mem,
                                            __ptr,
                                            U256::from(__bytes_data.len()),
                                        );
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
                                    let mut returndata_size: U256 = {
                                        let __yul_arg_0 = lowLevelData.to_u256();
                                        yul_ops::mload(&mut __mem, __yul_arg_0)
                                    };
                                    {
                                        let __yul_arg_0 = yul_ops::add(
                                            lowLevelData.to_u256(),
                                            U256::from_str_radix("32", 10).unwrap_or(U256::ZERO),
                                        );
                                        let __yul_arg_1 = returndata_size;
                                        {
                                            let (__o, __s) = (__yul_arg_0, __yul_arg_1);
                                            return Err(yul_ops::yul_revert(&mut __mem, __o, __s));
                                        }
                                    };
                                }
                                ctx.mem = __mem;
                            }
                        }
                    }
                }
            }
            if !(comparison::ge(
                &{
                    let __target = (token.clone()).to_address();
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
                },
                &{
                    let __l = initialBalance.clone();
                    let __r = fee.clone();
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                },
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("FlashLoaner: Insufficient repayment".to_string())
                        .to_string_val(),
                ));
            };
            {
                let mut j: Value = Value::int(256u16, {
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
                        let __c = comparison::lt(&j.clone(), &wIndex.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            {
                                let __arg_0 = token.clone();
                                let __arg_1 = cast::uint_to_address(
                                    &((array::value_array_get(
                                        &withdrawals.clone(),
                                        &j.clone(),
                                        &mut ctx.mem,
                                    )?)
                                    .get_field("pool")),
                                )?;
                                let __arg_2 = (array::value_array_get(
                                    &withdrawals.clone(),
                                    &j.clone(),
                                    &mut ctx.mem,
                                )?)
                                .get_field("withdrawnAmount");
                                SafeERC20::safe_transfer_41864(ctx, __arg_0, __arg_1, __arg_2)?
                            };
                            {
                                let __target = ((array::value_array_get(
                                    &withdrawals.clone(),
                                    &j.clone(),
                                    &mut ctx.mem,
                                )?)
                                .get_field("pool"))
                                .to_address();
                                let __calldata = abi::abi_encode_with_selector(
                                    abi::function_selector("flashloanReturn(uint256)"),
                                    &[(array::value_array_get(
                                        &withdrawals.clone(),
                                        &j.clone(),
                                        &mut ctx.mem,
                                    )?)
                                    .get_field("withdrawnAmount")],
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
                    {
                        let __old_val = j.clone();
                        let __new_val = arithmetic::increment(ctx, &__old_val, 256u16, false)?;
                        j = __new_val;
                        __old_val
                    };
                }
            }
            let mut feeBalance: Value = {
                let __target = (token.clone()).to_address();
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
            if (comparison::gt(
                &feeBalance.clone(),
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
                    let __val = {
                        let __lhs =
                            mapping::value_mapping_get(&self.accrued_fees.clone(), &asset.clone());
                        let __rhs = feeBalance.clone();
                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                    };
                    mapping::value_mapping_set(
                        &mut self.accrued_fees,
                        &asset.clone(),
                        __val.clone(),
                    );
                };
            }
        }
        Ok(())
    }
    pub fn get_max_flash_loan_amount_58635(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut maxAmount = Value::uint(256u16, U256::ZERO);
        {
            let mut trioCount: Value = {
                let __target = (self.factory.clone()).to_address();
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
                        let __c = comparison::lt(&i.clone(), &trioCount.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            let __tup_10 = {
                                let __target = (self.factory.clone()).to_address();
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
                            let mut poolA = __tup_10.tuple_get(1usize);
                            let mut poolB = __tup_10.tuple_get(2usize);
                            if (comparison::eq(
                                &cast::uint_to_address(
                                    &({
                                        let __target = (poolA.clone()).to_address();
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
                                            let __vals =
                                                abi::abi_decode(&__result.return_data, &__types)
                                                    .unwrap_or_default();
                                            __vals.into_iter().next().unwrap_or(Value::Default)
                                        }
                                    }),
                                )?,
                                &cast::uint_to_address(&(asset.clone()))?,
                            ))
                            .is_true()
                            {
                                maxAmount = {
                                    let __lhs = maxAmount.clone();
                                    let __rhs = {
                                        let __target = (poolA.clone()).to_address();
                                        let __calldata = abi::abi_encode_with_selector(
                                            abi::function_selector("getCash()"),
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
                                            let __vals =
                                                abi::abi_decode(&__result.return_data, &__types)
                                                    .unwrap_or_default();
                                            __vals.into_iter().next().unwrap_or(Value::Default)
                                        }
                                    };
                                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                                };
                            }
                            if (comparison::eq(
                                &cast::uint_to_address(
                                    &({
                                        let __target = (poolB.clone()).to_address();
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
                                            let __vals =
                                                abi::abi_decode(&__result.return_data, &__types)
                                                    .unwrap_or_default();
                                            __vals.into_iter().next().unwrap_or(Value::Default)
                                        }
                                    }),
                                )?,
                                &cast::uint_to_address(&(asset.clone()))?,
                            ))
                            .is_true()
                            {
                                maxAmount = {
                                    let __lhs = maxAmount.clone();
                                    let __rhs = {
                                        let __target = (poolB.clone()).to_address();
                                        let __calldata = abi::abi_encode_with_selector(
                                            abi::function_selector("getCash()"),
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
                                            let __vals =
                                                abi::abi_decode(&__result.return_data, &__types)
                                                    .unwrap_or_default();
                                            __vals.into_iter().next().unwrap_or(Value::Default)
                                        }
                                    };
                                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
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
            return Ok(maxAmount.clone());
        }
        Ok(maxAmount)
    }
    pub fn withdraw_fees_58671(&mut self, ctx: &mut ExecCtx, mut asset: Value) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                if !(comparison::eq(&ctx.msg_sender(), &self.flashloan_fee_recipient.clone()))
                    .is_true()
                {
                    return Err(Revert::error(
                        Value::String("FlashLoaner: Caller is not the fee recipient".to_string())
                            .to_string_val(),
                    ));
                };
                {
                    let mut fees: Value =
                        mapping::value_mapping_get(&self.accrued_fees.clone(), &asset.clone());
                    if !(comparison::gt(
                        &fees.clone(),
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
                            Value::String("FlashLoaner: No fees to withdraw".to_string())
                                .to_string_val(),
                        ));
                    };
                    {
                        let __val = Value::int(256u16, {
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
                        mapping::value_mapping_set(
                            &mut self.accrued_fees,
                            &asset.clone(),
                            __val.clone(),
                        );
                    };
                    {
                        let __arg_0 = asset.clone();
                        let __arg_1 = self.flashloan_fee_recipient.clone();
                        let __arg_2 = fees.clone();
                        SafeERC20::safe_transfer_41864(ctx, __arg_0, __arg_1, __arg_2)?
                    };
                }
            }
        }
        Ok(())
    }
    pub fn factory_64017(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_factory());
        Ok(Value::Default)
    }
    pub fn flashloan_fee_64022(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_flashloan_fee());
        Ok(Value::Default)
    }
    pub fn flashloan_fee_recipient_64027(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_flashloan_fee_recipient());
        Ok(Value::Default)
    }
    pub fn accrued_fees_64035(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_accrued_fees(asset));
        Ok(Value::Default)
    }
    pub fn __IFlashLoaner_get_max_flash_loan_amount_64043(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getMaxFlashLoanAmount"
        )));
    }
    pub fn __IFlashLoaner_flashloan_64055(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
        mut amount: Value,
        mut receiver: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "flashloan")));
        Ok(())
    }
    pub fn __IFlashLoaner_withdraw_fees_64061(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "withdrawFees"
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
    pub fn __get_factory(&self) -> Value {
        self.factory.clone()
    }
    pub fn __get_flashloan_fee(&self) -> Value {
        self.flashloan_fee.clone()
    }
    pub fn __get_flashloan_fee_recipient(&self) -> Value {
        self.flashloan_fee_recipient.clone()
    }
    pub fn __get_accrued_fees(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.accrued_fees.clone(), &__key0)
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
            [196u8, 159u8, 72u8, 166u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Address,
                    abi::AbiType::Bytes,
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __p3 = __decoded[3usize].clone();
                self.flashloan_58556(ctx, __p0, __p1, __p2, __p3)?;
                Ok(vec![])
            }
            [144u8, 235u8, 175u8, 95u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.get_max_flash_loan_amount_58635(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [22u8, 78u8, 104u8, 222u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.withdraw_fees_58671(ctx, __p0)?;
                Ok(vec![])
            }
            [196u8, 90u8, 1u8, 85u8] => {
                let __result = self.__get_factory();
                Ok(abi::abi_encode_return(&__result))
            }
            [91u8, 160u8, 246u8, 232u8] => {
                let __result = self.__get_flashloan_fee();
                Ok(abi::abi_encode_return(&__result))
            }
            [15u8, 211u8, 209u8, 7u8] => {
                let __result = self.__get_flashloan_fee_recipient();
                Ok(abi::abi_encode_return(&__result))
            }
            [7u8, 49u8, 18u8, 131u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_accrued_fees(__p0);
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
impl calls::CallHandler for FlashLoaner {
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
impl recon_transpile::dsl::Constructable for FlashLoaner {
    fn construct(&mut self, ctx: &mut ExecCtx, args: Vec<Value>) -> EngineResult<()> {
        self.__constructor(ctx, args[0].clone(), args[1].clone(), args[2].clone())
    }
}
impl Default for FlashLoaner {
    fn default() -> Self {
        Self::new()
    }
}
pub struct FlashLoanerApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for FlashLoanerApi {
    type Handler = FlashLoaner;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
        self.addr
    }
}
impl FlashLoanerApi {
    pub fn flashloan(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
        p2: alloy_primitives::Address,
        p3: Vec<u8>,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "flashloan(address,uint256,address,bytes)",
        )
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
            sol_sym_engine::value::IntoValue::into_value(p3),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_max_flash_loan_amount(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "getMaxFlashLoanAmount(address)")
                .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn withdraw_fees(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "withdrawFees(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn factory(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "factory()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn flashloan_fee(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "flashloanFee()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn flashloan_fee_recipient(
        &self,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "flashloanFeeRecipient()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn accrued_fees(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "accruedFees(address)")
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
