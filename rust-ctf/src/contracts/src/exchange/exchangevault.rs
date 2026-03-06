pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::IERC20;
pub use crate::contracts::src::interfaces::iexchangevault::*;
pub use crate::contracts::src::interfaces::ipool::IPool;
use crate::*;
pub mod ExchangeSafeCast {
    use super::*;
    pub fn to_int256_53830(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut result = Value::int(256u16, I256::ZERO);
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    let mut max: U256 = yul_ops::shl(
                        U256::from_str_radix("255", 10).unwrap_or(U256::ZERO),
                        U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                    );
                    if !yul_ops::gt(value.to_u256(), max).is_zero() {
                        {
                            let __yul_arg_0 = U256::from_str_radix("0", 10).unwrap_or(U256::ZERO);
                            let __yul_arg_1 = U256::from_str_radix("0", 10).unwrap_or(U256::ZERO);
                            {
                                let (__o, __s) = (__yul_arg_0, __yul_arg_1);
                                return Err(yul_ops::yul_revert(&mut __mem, __o, __s));
                            }
                        };
                    }
                    result = Value::Int {
                        bits: 256,
                        val: alloy_primitives::I256::from_raw(value.to_u256()),
                    };
                }
                ctx.mem = __mem;
            }
        }
        Ok(result)
    }
    pub fn to_uint256_53840(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut result = Value::uint(256u16, U256::ZERO);
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    if !yul_ops::slt(
                        value.to_u256(),
                        U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                    )
                    .is_zero()
                    {
                        {
                            let __yul_arg_0 = U256::from_str_radix("0", 10).unwrap_or(U256::ZERO);
                            let __yul_arg_1 = U256::from_str_radix("0", 10).unwrap_or(U256::ZERO);
                            {
                                let (__o, __s) = (__yul_arg_0, __yul_arg_1);
                                return Err(yul_ops::yul_revert(&mut __mem, __o, __s));
                            }
                        };
                    }
                    result = Value::uint(256u16, value.to_u256());
                }
                ctx.mem = __mem;
            }
        }
        Ok(result)
    }
}
pub mod Pool {
    use super::*;
    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("tokens".to_string(), Value::Array(Vec::new()));
        map.insert("totalSupply".to_string(), Value::uint(256u16, U256::ZERO));
        Value::Struct(map)
    }
    pub fn new(tokens: impl IntoValue, total_supply: impl IntoValue) -> Value {
        let mut map = IndexMap::new();
        map.insert("tokens".to_string(), IntoValue::into_value(tokens));
        map.insert(
            "totalSupply".to_string(),
            IntoValue::into_value(total_supply),
        );
        Value::Struct(map)
    }
    #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
    #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
    pub struct Returns(pub Value);
    impl sol_sym_engine::value::AbiReturn for Returns {
        fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
            vec![
                sol_sym_engine::abi::AbiType::Array(Box::new(sol_sym_engine::abi::AbiType::Uint(
                    256,
                ))),
                sol_sym_engine::abi::AbiType::Uint(256u16),
            ]
        }
        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("tokens".to_string(), values[0usize].clone());
            map.insert("totalSupply".to_string(), values[1usize].clone());
            Returns(Value::Struct(map))
        }
    }
    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
    #[doc = r" The Solidity field names in order, for schema-based decoding."]
    pub const FIELD_NAMES: &[&str] = &["tokens", "totalSupply"];
}
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ExchangeVault {
    pub fee_recipient: Value,
    pub fee: Value,
    pub accrued_fees: Value,
    pub token_deltas: Value,
    pub unlocked: Value,
    pub non_zero_delta_count: Value,
    pub locked: Value,
    pub pools: Value,
    pub is_pool_registered: Value,
    pub pool_balances: Value,
    pub pool_lp_balances: Value,
    pub lp_allowances: Value,
    pub global_swap_fee: Value,
}
impl ExchangeVault {
    pub fn new() -> Self {
        Self {
            fee_recipient: Value::Address(alloy_primitives::Address::ZERO),
            fee: Value::uint(256u16, U256::ZERO),
            accrued_fees: mapping::value_mapping_default(),
            token_deltas: mapping::value_mapping_default(),
            unlocked: Value::Bool(false),
            non_zero_delta_count: Value::uint(256u16, U256::ZERO),
            locked: Value::Bool(false),
            pools: mapping::value_mapping_default(),
            is_pool_registered: mapping::value_mapping_default(),
            pool_balances: mapping::value_mapping_default(),
            pool_lp_balances: mapping::value_mapping_default(),
            lp_allowances: mapping::value_mapping_default(),
            global_swap_fee: Value::uint(256u16, U256::ZERO),
        }
    }
    pub fn PERCENT_DIVISOR() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(256u16, {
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
            }))
        })()
        .expect("constant evaluation failed")
    }
    pub fn MAX_FEE() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(256u16, {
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
        })()
        .expect("constant evaluation failed")
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut _feeRecipient: Value,
        mut _fee: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if !(comparison::ne(
                &_feeRecipient.clone(),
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
                    Value::String("Invalid fee recipient".to_string()).to_string_val(),
                ));
            };
            self.fee_recipient = _feeRecipient.clone();
            if !(comparison::le(&_fee.clone(), &Self::MAX_FEE(), false)).is_true() {
                return Err(Revert::error(
                    Value::String("Fee too high".to_string()).to_string_val(),
                ));
            };
            self.fee = _fee.clone();
        }
        Ok(())
    }
    pub fn set_fee_54025(&mut self, ctx: &mut ExecCtx, mut newFee: Value) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if !(comparison::eq(&ctx.msg_sender(), &self.fee_recipient.clone())).is_true() {
                return Err(Revert::error(
                    Value::String("Only feeRecipient can set fee".to_string()).to_string_val(),
                ));
            };
            if !(comparison::le(&newFee.clone(), &Self::MAX_FEE(), false)).is_true() {
                return Err(Revert::error(
                    Value::String("Fee exceeds maximum".to_string()).to_string_val(),
                ));
            };
            self.fee = newFee.clone();
        }
        Ok(())
    }
    pub fn settle_54061(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut credit: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                if !(Value::Bool(!(self.locked.clone()).is_true())).is_true() {
                    return Err(Revert::error(
                        Value::String("Reentrant".to_string()).to_string_val(),
                    ));
                };
                self.locked = Value::Bool(true);
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_1: {
                    {
                        {
                            #[allow(unreachable_code)]
                            let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                                if !(self.unlocked.clone()).is_true() {
                                    return Err(Revert::error(
                                        Value::String("Vault is not unlocked".to_string())
                                            .to_string_val(),
                                    ));
                                };
                                {
                                    if !({
                                        let __target = (token.clone()).to_address();
                                        let __calldata = abi::abi_encode_with_selector(
                                            abi::function_selector(
                                                "transferFrom(address,address,uint256)",
                                            ),
                                            &[
                                                ctx.msg_sender(),
                                                cast::uint_to_address(&(Value::Address(ctx.this)))?,
                                                credit.clone(),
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
                                            let __types = vec![abi::parse_abi_type("bool")
                                                .unwrap_or(abi::AbiType::Uint(256))];
                                            let __vals =
                                                abi::abi_decode(&__result.return_data, &__types)
                                                    .unwrap_or_default();
                                            __vals.into_iter().next().unwrap_or(Value::Default)
                                        }
                                    })
                                    .is_true()
                                    {
                                        return Err(Revert::error(
                                            Value::String("Transfer failed".to_string())
                                                .to_string_val(),
                                        ));
                                    };
                                    {
                                        let __arg_0 = token.clone();
                                        let __arg_1 = credit.clone();
                                        self._supply_credit_55081(ctx, __arg_0, __arg_1)?
                                    };
                                    break '__mod_body_0 Some(Ok(credit.clone()));
                                }
                                None
                            };
                            if let Some(__rv) = __mod_result {
                                break '__mod_body_1 Some(__rv);
                            }
                        }
                    }
                    None
                };
                self.locked = Value::Bool(false);
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(Default::default())
    }
    pub fn send_to_54090(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                if !(Value::Bool(!(self.locked.clone()).is_true())).is_true() {
                    return Err(Revert::error(
                        Value::String("Reentrant".to_string()).to_string_val(),
                    ));
                };
                self.locked = Value::Bool(true);
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_1: {
                    {
                        {
                            #[allow(unreachable_code)]
                            let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                                if !(self.unlocked.clone()).is_true() {
                                    return Err(Revert::error(
                                        Value::String("Vault is not unlocked".to_string())
                                            .to_string_val(),
                                    ));
                                };
                                {
                                    {
                                        let __arg_0 = token.clone();
                                        let __arg_1 = amount.clone();
                                        self._take_debt_55098(ctx, __arg_0, __arg_1)?
                                    };
                                    if !({
                                        let __target = (token.clone()).to_address();
                                        let __calldata = abi::abi_encode_with_selector(
                                            abi::function_selector("transfer(address,uint256)"),
                                            &[to.clone(), amount.clone()],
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
                                            let __types = vec![abi::parse_abi_type("bool")
                                                .unwrap_or(abi::AbiType::Uint(256))];
                                            let __vals =
                                                abi::abi_decode(&__result.return_data, &__types)
                                                    .unwrap_or_default();
                                            __vals.into_iter().next().unwrap_or(Value::Default)
                                        }
                                    })
                                    .is_true()
                                    {
                                        return Err(Revert::error(
                                            Value::String("Transfer failed".to_string())
                                                .to_string_val(),
                                        ));
                                    };
                                }
                                None
                            };
                            if let Some(__rv) = __mod_result {
                                break '__mod_body_1 Some(__rv);
                            }
                        }
                    }
                    None
                };
                self.locked = Value::Bool(false);
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(())
    }
    pub fn register_pool_54227(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut tokens: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if !(comparison::ne(
                &cast::uint_to_address(&(pool.clone()))?,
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
                    Value::String("Invalid pool".to_string()).to_string_val(),
                ));
            };
            if !(Value::Bool(
                !(mapping::value_mapping_get(&self.is_pool_registered.clone(), &pool.clone()))
                    .is_true(),
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Pool already registered".to_string()).to_string_val(),
                ));
            };
            let mut len: Value = match &tokens.clone() {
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
                    Value::String("No tokens provided".to_string()).to_string_val(),
                ));
            };
            {
                let mut i: Value = Value::int(256u16, {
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
                '__for_loop_0: loop {
                    if !({
                        let __c = comparison::lt(&i.clone(), &len.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            if !(comparison::lt(
                                &cast::uint_to_address(
                                    &(array::value_array_get(
                                        &tokens.clone(),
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
                                                    let __u = U256::from_str_radix(__s, 10)
                                                        .unwrap_or(U256::ZERO);
                                                    I256::from_raw(__u)
                                                }
                                            });
                                            arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                        },
                                        &mut ctx.mem,
                                    )?),
                                )?,
                                &cast::uint_to_address(
                                    &(array::value_array_get(
                                        &tokens.clone(),
                                        &i.clone(),
                                        &mut ctx.mem,
                                    )?),
                                )?,
                                false,
                            ))
                            .is_true()
                            {
                                return Err(Revert::error(
                                    Value::String("Tokens not sorted".to_string()).to_string_val(),
                                ));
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
                    let mut __storage_val = mapping::value_mapping_get(&self.pools, &pool.clone());
                    __storage_val.set_field("totalSupply", __val.clone());
                    mapping::value_mapping_set(&mut self.pools, &pool.clone(), __storage_val);
                };
            };
            {
                let __val = Value::Array(vec![
                    Value::Default;
                    (len.clone()).to_u256().as_limbs()[0] as usize
                ]);
                {
                    let mut __storage_val = mapping::value_mapping_get(&self.pools, &pool.clone());
                    __storage_val.set_field("tokens", __val.clone());
                    mapping::value_mapping_set(&mut self.pools, &pool.clone(), __storage_val);
                };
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
                        let __c = comparison::lt(&i.clone(), &len.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    '__for_body_0: {
                        {
                            {
                                let __val = array::value_array_get(
                                    &tokens.clone(),
                                    &i.clone(),
                                    &mut ctx.mem,
                                )?;
                                let mut __field_val =
                                    (mapping::value_mapping_get(&self.pools, &pool.clone()))
                                        .get_field("tokens");
                                array::value_array_set(
                                    &mut __field_val,
                                    &i.clone(),
                                    __val.clone(),
                                    &mut ctx.mem,
                                )?;
                                {
                                    let mut __storage_val =
                                        mapping::value_mapping_get(&self.pools, &pool.clone());
                                    __storage_val.set_field("tokens", __field_val);
                                    mapping::value_mapping_set(
                                        &mut self.pools,
                                        &pool.clone(),
                                        __storage_val,
                                    );
                                };
                            };
                            {
                                let __k0_50 = pool.clone();
                                let __k1_51 = array::value_array_get(
                                    &tokens.clone(),
                                    &i.clone(),
                                    &mut ctx.mem,
                                )?;
                                let mut __t0_52 = mapping::value_mapping_get(
                                    &self.pool_balances.clone(),
                                    &__k0_50,
                                );
                                let __val = Value::int(256u16, {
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
                                });
                                mapping::value_mapping_set(&mut __t0_52, &__k1_51, __val.clone());
                                mapping::value_mapping_set(
                                    &mut self.pool_balances,
                                    &__k0_50,
                                    __t0_52,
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
                let __val = Value::Bool(true);
                mapping::value_mapping_set(
                    &mut self.is_pool_registered,
                    &pool.clone(),
                    __val.clone(),
                );
            };
        }
        Ok(())
    }
    pub fn add_liquidity_to_pool_54368(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut amounts: Value,
        mut to: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                if !(Value::Bool(!(self.locked.clone()).is_true())).is_true() {
                    return Err(Revert::error(
                        Value::String("Reentrant".to_string()).to_string_val(),
                    ));
                };
                self.locked = Value::Bool(true);
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_1: {
                    {
                        {
                            #[allow(unreachable_code)]
                            let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                                if !(self.unlocked.clone()).is_true() {
                                    return Err(Revert::error(
                                        Value::String("Vault is not unlocked".to_string())
                                            .to_string_val(),
                                    ));
                                };
                                {
                                    if !(mapping::value_mapping_get(
                                        &self.is_pool_registered.clone(),
                                        &pool.clone(),
                                    ))
                                    .is_true()
                                    {
                                        return Err(Revert::error(
                                            Value::String("Pool not registered".to_string())
                                                .to_string_val(),
                                        ));
                                    };
                                    let mut len: Value = match &(mapping::value_mapping_get(
                                        &self.pools,
                                        &pool.clone(),
                                    ))
                                    .get_field("tokens")
                                    {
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
                                            Value::Array(a) => {
                                                Value::uint(256, U256::from(a.len()))
                                            }
                                            Value::Bytes(b) => {
                                                Value::uint(256, U256::from(b.len()))
                                            }
                                            Value::String(s) => {
                                                Value::uint(256, U256::from(s.len()))
                                            }
                                            Value::Uint { val, .. } if !val.is_zero() => {
                                                Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                                            }
                                            _ => Value::uint(256, U256::ZERO),
                                        },
                                        &len.clone(),
                                    ))
                                    .is_true()
                                    {
                                        return Err(Revert::error(
                                            Value::String("Amounts length mismatch".to_string())
                                                .to_string_val(),
                                        ));
                                    };
                                    let mut currentBalances: Value =
                                        Value::Array(vec![
                                            Value::Default;
                                            (len.clone()).to_u256().as_limbs()[0]
                                                as usize
                                        ]);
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
                                                let __c =
                                                    comparison::lt(&i.clone(), &len.clone(), false);
                                                __c.is_true()
                                            }) {
                                                break;
                                            }
                                            '__for_body_0: {
                                                {
                                                    {
                                                        let __val = mapping::value_mapping_get(
                                                            &mapping::value_mapping_get(
                                                                &self.pool_balances.clone(),
                                                                &pool.clone(),
                                                            ),
                                                            &array::value_array_get(
                                                                &(mapping::value_mapping_get(
                                                                    &self.pools,
                                                                    &pool.clone(),
                                                                ))
                                                                .get_field("tokens"),
                                                                &i.clone(),
                                                                &mut ctx.mem,
                                                            )?,
                                                        );
                                                        array::value_array_set(
                                                            &mut currentBalances,
                                                            &i.clone(),
                                                            __val.clone(),
                                                            &mut ctx.mem,
                                                        )?;
                                                    };
                                                    let mut feeAmount: Value = {
                                                        let __l = {
                                                            let __l = array::value_array_get(
                                                                &amounts.clone(),
                                                                &i.clone(),
                                                                &mut ctx.mem,
                                                            )?;
                                                            let __r = self.fee.clone();
                                                            arithmetic::mul(
                                                                ctx, &__l, &__r, 256u16, false,
                                                            )?
                                                        };
                                                        let __r = Self::PERCENT_DIVISOR();
                                                        arithmetic::div(
                                                            ctx, &__l, &__r, 256u16, false,
                                                        )?
                                                    };
                                                    {
                                                        let __arg_0 = array::value_array_get(
                                                            &(mapping::value_mapping_get(
                                                                &self.pools,
                                                                &pool.clone(),
                                                            ))
                                                            .get_field("tokens"),
                                                            &i.clone(),
                                                            &mut ctx.mem,
                                                        )?;
                                                        let __arg_1 = {
                                                            let __l = array::value_array_get(
                                                                &amounts.clone(),
                                                                &i.clone(),
                                                                &mut ctx.mem,
                                                            )?;
                                                            let __r = feeAmount.clone();
                                                            arithmetic::add(
                                                                ctx, &__l, &__r, 256u16, false,
                                                            )?
                                                        };
                                                        self._take_debt_55098(
                                                            ctx, __arg_0, __arg_1,
                                                        )?
                                                    };
                                                    {
                                                        let __k0_53 = pool.clone();
                                                        let __k1_54 = array::value_array_get(
                                                            &(mapping::value_mapping_get(
                                                                &self.pools,
                                                                &pool.clone(),
                                                            ))
                                                            .get_field("tokens"),
                                                            &i.clone(),
                                                            &mut ctx.mem,
                                                        )?;
                                                        let mut __t0_55 =
                                                            mapping::value_mapping_get(
                                                                &self.pool_balances.clone(),
                                                                &__k0_53,
                                                            );
                                                        let __val = {
                                                            let __lhs = mapping::value_mapping_get(
                                                                &mapping::value_mapping_get(
                                                                    &self.pool_balances.clone(),
                                                                    &pool.clone(),
                                                                ),
                                                                &array::value_array_get(
                                                                    &(mapping::value_mapping_get(
                                                                        &self.pools,
                                                                        &pool.clone(),
                                                                    ))
                                                                    .get_field("tokens"),
                                                                    &i.clone(),
                                                                    &mut ctx.mem,
                                                                )?,
                                                            );
                                                            let __rhs = array::value_array_get(
                                                                &amounts.clone(),
                                                                &i.clone(),
                                                                &mut ctx.mem,
                                                            )?;
                                                            arithmetic::add(
                                                                ctx, &__lhs, &__rhs, 256u16, false,
                                                            )?
                                                        };
                                                        mapping::value_mapping_set(
                                                            &mut __t0_55,
                                                            &__k1_54,
                                                            __val.clone(),
                                                        );
                                                        mapping::value_mapping_set(
                                                            &mut self.pool_balances,
                                                            &__k0_53,
                                                            __t0_55,
                                                        );
                                                    };
                                                    {
                                                        let __val = {
                                                            let __lhs = mapping::value_mapping_get(
                                                                &self.accrued_fees.clone(),
                                                                &array::value_array_get(
                                                                    &(mapping::value_mapping_get(
                                                                        &self.pools,
                                                                        &pool.clone(),
                                                                    ))
                                                                    .get_field("tokens"),
                                                                    &i.clone(),
                                                                    &mut ctx.mem,
                                                                )?,
                                                            );
                                                            let __rhs = feeAmount.clone();
                                                            arithmetic::add(
                                                                ctx, &__lhs, &__rhs, 256u16, false,
                                                            )?
                                                        };
                                                        mapping::value_mapping_set(
                                                            &mut self.accrued_fees,
                                                            &array::value_array_get(
                                                                &(mapping::value_mapping_get(
                                                                    &self.pools,
                                                                    &pool.clone(),
                                                                ))
                                                                .get_field("tokens"),
                                                                &i.clone(),
                                                                &mut ctx.mem,
                                                            )?,
                                                            __val.clone(),
                                                        );
                                                    };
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
                                    let mut lpMint: Value = {
                                        let __target = (pool.clone()).to_address();
                                        let __calldata = abi :: abi_encode_with_selector (abi :: function_selector ("calculateLiquidityAddition(uint256[],uint256[],uint256)") , & [currentBalances . clone () , amounts . clone () , (mapping :: value_mapping_get (& self . pools , & pool . clone ())) . get_field ("totalSupply")] ,) ;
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
                                    {
                                        let __arg_0 = pool.clone();
                                        let __arg_1 = to.clone();
                                        let __arg_2 = lpMint.clone();
                                        self._mint_tokens_54740(ctx, __arg_0, __arg_1, __arg_2)?
                                    };
                                }
                                None
                            };
                            if let Some(__rv) = __mod_result {
                                break '__mod_body_1 Some(__rv);
                            }
                        }
                    }
                    None
                };
                self.locked = Value::Bool(false);
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(())
    }
    pub fn remove_liquidity_from_pool_54548(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut lpAmount: Value,
        mut from: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                if !(Value::Bool(!(self.locked.clone()).is_true())).is_true() {
                    return Err(Revert::error(
                        Value::String("Reentrant".to_string()).to_string_val(),
                    ));
                };
                self.locked = Value::Bool(true);
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_1: {
                    {
                        {
                            #[allow(unreachable_code)]
                            let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                                if !(self.unlocked.clone()).is_true() {
                                    return Err(Revert::error(
                                        Value::String("Vault is not unlocked".to_string())
                                            .to_string_val(),
                                    ));
                                };
                                {
                                    if !(mapping::value_mapping_get(
                                        &self.is_pool_registered.clone(),
                                        &pool.clone(),
                                    ))
                                    .is_true()
                                    {
                                        return Err(Revert::error(
                                            Value::String("Pool not registered".to_string())
                                                .to_string_val(),
                                        ));
                                    };
                                    if !(comparison::ge(
                                        &mapping::value_mapping_get(
                                            &mapping::value_mapping_get(
                                                &self.pool_lp_balances.clone(),
                                                &pool.clone(),
                                            ),
                                            &from.clone(),
                                        ),
                                        &lpAmount.clone(),
                                        false,
                                    ))
                                    .is_true()
                                    {
                                        return Err(Revert::error(
                                            Value::String("Insufficient LP tokens".to_string())
                                                .to_string_val(),
                                        ));
                                    };
                                    if (comparison::ne(&ctx.msg_sender(), &from.clone())).is_true()
                                    {
                                        let mut currentAllowance: Value =
                                            mapping::value_mapping_get(
                                                &mapping::value_mapping_get(
                                                    &mapping::value_mapping_get(
                                                        &self.lp_allowances.clone(),
                                                        &pool.clone(),
                                                    ),
                                                    &from.clone(),
                                                ),
                                                &ctx.msg_sender(),
                                            );
                                        if !(comparison::ge(
                                            &currentAllowance.clone(),
                                            &lpAmount.clone(),
                                            false,
                                        ))
                                        .is_true()
                                        {
                                            return Err(Revert::error(
                                                Value::String("Allowance exceeded".to_string())
                                                    .to_string_val(),
                                            ));
                                        };
                                        {
                                            let __k0_56 = pool.clone();
                                            let __k1_57 = from.clone();
                                            let __k2_58 = ctx.msg_sender();
                                            let mut __t0_59 = mapping::value_mapping_get(
                                                &self.lp_allowances.clone(),
                                                &__k0_56,
                                            );
                                            let mut __t1_60 =
                                                mapping::value_mapping_get(&__t0_59, &__k1_57);
                                            let __val = {
                                                let __l = currentAllowance.clone();
                                                let __r = lpAmount.clone();
                                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                            };
                                            mapping::value_mapping_set(
                                                &mut __t1_60,
                                                &__k2_58,
                                                __val.clone(),
                                            );
                                            mapping::value_mapping_set(
                                                &mut __t0_59,
                                                &__k1_57,
                                                __t1_60,
                                            );
                                            mapping::value_mapping_set(
                                                &mut self.lp_allowances,
                                                &__k0_56,
                                                __t0_59,
                                            );
                                        };
                                    }
                                    let mut currentBalances: Value =
                                        Value::Array(vec![
                                            Value::Default;
                                            (match &(mapping::value_mapping_get(
                                                &self.pools,
                                                &pool.clone()
                                            ))
                                            .get_field("tokens")
                                            {
                                                Value::Array(a) =>
                                                    Value::uint(256, U256::from(a.len())),
                                                Value::Bytes(b) =>
                                                    Value::uint(256, U256::from(b.len())),
                                                Value::String(s) =>
                                                    Value::uint(256, U256::from(s.len())),
                                                Value::Uint { val, .. } if !val.is_zero() => {
                                                    Value::uint(
                                                        256,
                                                        yul_ops::mload(&mut ctx.mem, *val),
                                                    )
                                                }
                                                _ => Value::uint(256, U256::ZERO),
                                            })
                                            .to_u256()
                                            .as_limbs()[0]
                                                as usize
                                        ]);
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
                                                    &match &(mapping::value_mapping_get(
                                                        &self.pools,
                                                        &pool.clone(),
                                                    ))
                                                    .get_field("tokens")
                                                    {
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
                                                    {
                                                        let __val = mapping::value_mapping_get(
                                                            &mapping::value_mapping_get(
                                                                &self.pool_balances.clone(),
                                                                &pool.clone(),
                                                            ),
                                                            &array::value_array_get(
                                                                &(mapping::value_mapping_get(
                                                                    &self.pools,
                                                                    &pool.clone(),
                                                                ))
                                                                .get_field("tokens"),
                                                                &i.clone(),
                                                                &mut ctx.mem,
                                                            )?,
                                                        );
                                                        array::value_array_set(
                                                            &mut currentBalances,
                                                            &i.clone(),
                                                            __val.clone(),
                                                            &mut ctx.mem,
                                                        )?;
                                                    };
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
                                    let mut amountsOut: Value = {
                                        let __target = (pool.clone()).to_address();
                                        let __calldata = abi :: abi_encode_with_selector (abi :: function_selector ("calculateLiquidityRemoval(uint256[],uint256,uint256)") , & [currentBalances . clone () , lpAmount . clone () , (mapping :: value_mapping_get (& self . pools , & pool . clone ())) . get_field ("totalSupply")] ,) ;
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
                                            let __types = vec![abi::parse_abi_type("uint256[]")
                                                .unwrap_or(abi::AbiType::Uint(256))];
                                            let __vals =
                                                abi::abi_decode(&__result.return_data, &__types)
                                                    .unwrap_or_default();
                                            __vals.into_iter().next().unwrap_or(Value::Default)
                                        }
                                    };
                                    let mut len: Value = match &amountsOut.clone() {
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
                                                let __c =
                                                    comparison::lt(&i.clone(), &len.clone(), false);
                                                __c.is_true()
                                            }) {
                                                break;
                                            }
                                            '__for_body_0: {
                                                {
                                                    {
                                                        let __arg_0 = array::value_array_get(
                                                            &(mapping::value_mapping_get(
                                                                &self.pools,
                                                                &pool.clone(),
                                                            ))
                                                            .get_field("tokens"),
                                                            &i.clone(),
                                                            &mut ctx.mem,
                                                        )?;
                                                        let __arg_1 = array::value_array_get(
                                                            &amountsOut.clone(),
                                                            &i.clone(),
                                                            &mut ctx.mem,
                                                        )?;
                                                        self._supply_credit_55081(
                                                            ctx, __arg_0, __arg_1,
                                                        )?
                                                    };
                                                    {
                                                        let __k0_61 = pool.clone();
                                                        let __k1_62 = array::value_array_get(
                                                            &(mapping::value_mapping_get(
                                                                &self.pools,
                                                                &pool.clone(),
                                                            ))
                                                            .get_field("tokens"),
                                                            &i.clone(),
                                                            &mut ctx.mem,
                                                        )?;
                                                        let mut __t0_63 =
                                                            mapping::value_mapping_get(
                                                                &self.pool_balances.clone(),
                                                                &__k0_61,
                                                            );
                                                        let __val = {
                                                            let __l = array::value_array_get(
                                                                &currentBalances.clone(),
                                                                &i.clone(),
                                                                &mut ctx.mem,
                                                            )?;
                                                            let __r = array::value_array_get(
                                                                &amountsOut.clone(),
                                                                &i.clone(),
                                                                &mut ctx.mem,
                                                            )?;
                                                            arithmetic::sub(
                                                                ctx, &__l, &__r, 256u16, false,
                                                            )?
                                                        };
                                                        mapping::value_mapping_set(
                                                            &mut __t0_63,
                                                            &__k1_62,
                                                            __val.clone(),
                                                        );
                                                        mapping::value_mapping_set(
                                                            &mut self.pool_balances,
                                                            &__k0_61,
                                                            __t0_63,
                                                        );
                                                    };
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
                                    {
                                        let __arg_0 = pool.clone();
                                        let __arg_1 = from.clone();
                                        let __arg_2 = lpAmount.clone();
                                        self._burn_tokens_54783(ctx, __arg_0, __arg_1, __arg_2)?
                                    };
                                }
                                None
                            };
                            if let Some(__rv) = __mod_result {
                                break '__mod_body_1 Some(__rv);
                            }
                        }
                    }
                    None
                };
                self.locked = Value::Bool(false);
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(())
    }
    pub fn get_pool_tokens_54571(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if !(mapping::value_mapping_get(&self.is_pool_registered.clone(), &pool.clone()))
                .is_true()
            {
                return Err(Revert::error(
                    Value::String("Pool not registered".to_string()).to_string_val(),
                ));
            };
            return Ok(
                (mapping::value_mapping_get(&self.pools.clone(), &pool.clone()))
                    .get_field("tokens"),
            );
        }
        Ok(Value::Default)
    }
    pub fn swap_in_pool_54708(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut tokenIn: Value,
        mut tokenOut: Value,
        mut inputAmount: Value,
        mut minOutputAmount: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut outputAmount = Value::uint(256u16, U256::ZERO);
        {
            {
                if !(Value::Bool(!(self.locked.clone()).is_true())).is_true() {
                    return Err(Revert::error(
                        Value::String("Reentrant".to_string()).to_string_val(),
                    ));
                };
                self.locked = Value::Bool(true);
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_1: {
                    {
                        {
                            #[allow(unreachable_code)]
                            let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                                if !(self.unlocked.clone()).is_true() {
                                    return Err(Revert::error(
                                        Value::String("Vault is not unlocked".to_string())
                                            .to_string_val(),
                                    ));
                                };
                                {
                                    if !(mapping::value_mapping_get(
                                        &self.is_pool_registered.clone(),
                                        &pool.clone(),
                                    ))
                                    .is_true()
                                    {
                                        return Err(Revert::error(
                                            Value::String("Pool not registered".to_string())
                                                .to_string_val(),
                                        ));
                                    };
                                    let mut currentBalances: Value =
                                        Value::Array(vec![
                                            Value::Default;
                                            (match &(mapping::value_mapping_get(
                                                &self.pools,
                                                &pool.clone()
                                            ))
                                            .get_field("tokens")
                                            {
                                                Value::Array(a) =>
                                                    Value::uint(256, U256::from(a.len())),
                                                Value::Bytes(b) =>
                                                    Value::uint(256, U256::from(b.len())),
                                                Value::String(s) =>
                                                    Value::uint(256, U256::from(s.len())),
                                                Value::Uint { val, .. } if !val.is_zero() => {
                                                    Value::uint(
                                                        256,
                                                        yul_ops::mload(&mut ctx.mem, *val),
                                                    )
                                                }
                                                _ => Value::uint(256, U256::ZERO),
                                            })
                                            .to_u256()
                                            .as_limbs()[0]
                                                as usize
                                        ]);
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
                                                    &match &(mapping::value_mapping_get(
                                                        &self.pools,
                                                        &pool.clone(),
                                                    ))
                                                    .get_field("tokens")
                                                    {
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
                                                    {
                                                        let __val = mapping::value_mapping_get(
                                                            &mapping::value_mapping_get(
                                                                &self.pool_balances.clone(),
                                                                &pool.clone(),
                                                            ),
                                                            &array::value_array_get(
                                                                &(mapping::value_mapping_get(
                                                                    &self.pools,
                                                                    &pool.clone(),
                                                                ))
                                                                .get_field("tokens"),
                                                                &i.clone(),
                                                                &mut ctx.mem,
                                                            )?,
                                                        );
                                                        array::value_array_set(
                                                            &mut currentBalances,
                                                            &i.clone(),
                                                            __val.clone(),
                                                            &mut ctx.mem,
                                                        )?;
                                                    };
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
                                    let mut feeAmount: Value = {
                                        let __l = {
                                            let __l = inputAmount.clone();
                                            let __r = self.fee.clone();
                                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                                        };
                                        let __r = Self::PERCENT_DIVISOR();
                                        arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                                    };
                                    {
                                        let __arg_0 = tokenIn.clone();
                                        let __arg_1 = {
                                            let __l = inputAmount.clone();
                                            let __r = feeAmount.clone();
                                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                                        };
                                        self._take_debt_55098(ctx, __arg_0, __arg_1)?
                                    };
                                    {
                                        let __k0_64 = pool.clone();
                                        let __k1_65 = tokenIn.clone();
                                        let mut __t0_66 = mapping::value_mapping_get(
                                            &self.pool_balances.clone(),
                                            &__k0_64,
                                        );
                                        let __val = {
                                            let __lhs = mapping::value_mapping_get(
                                                &mapping::value_mapping_get(
                                                    &self.pool_balances.clone(),
                                                    &pool.clone(),
                                                ),
                                                &tokenIn.clone(),
                                            );
                                            let __rhs = inputAmount.clone();
                                            arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                                        };
                                        mapping::value_mapping_set(
                                            &mut __t0_66,
                                            &__k1_65,
                                            __val.clone(),
                                        );
                                        mapping::value_mapping_set(
                                            &mut self.pool_balances,
                                            &__k0_64,
                                            __t0_66,
                                        );
                                    };
                                    outputAmount = {
                                        let __target = (pool.clone()).to_address();
                                        let __calldata = abi :: abi_encode_with_selector (abi :: function_selector ("computeSwapAmount(uint256[],uint256,address,address)") , & [currentBalances . clone () , inputAmount . clone () , tokenIn . clone () , tokenOut . clone ()] ,) ;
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
                                    if !(comparison::ge(
                                        &outputAmount.clone(),
                                        &minOutputAmount.clone(),
                                        false,
                                    ))
                                    .is_true()
                                    {
                                        return Err(Revert::error(
                                            Value::String("Slippage".to_string()).to_string_val(),
                                        ));
                                    };
                                    {
                                        let __k0_67 = pool.clone();
                                        let __k1_68 = tokenOut.clone();
                                        let mut __t0_69 = mapping::value_mapping_get(
                                            &self.pool_balances.clone(),
                                            &__k0_67,
                                        );
                                        let __val = {
                                            let __lhs = mapping::value_mapping_get(
                                                &mapping::value_mapping_get(
                                                    &self.pool_balances.clone(),
                                                    &pool.clone(),
                                                ),
                                                &tokenOut.clone(),
                                            );
                                            let __rhs = outputAmount.clone();
                                            arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                                        };
                                        mapping::value_mapping_set(
                                            &mut __t0_69,
                                            &__k1_68,
                                            __val.clone(),
                                        );
                                        mapping::value_mapping_set(
                                            &mut self.pool_balances,
                                            &__k0_67,
                                            __t0_69,
                                        );
                                    };
                                    {
                                        let __arg_0 = tokenOut.clone();
                                        let __arg_1 = outputAmount.clone();
                                        self._supply_credit_55081(ctx, __arg_0, __arg_1)?
                                    };
                                    {
                                        let __val = {
                                            let __lhs = mapping::value_mapping_get(
                                                &self.accrued_fees.clone(),
                                                &tokenIn.clone(),
                                            );
                                            let __rhs = feeAmount.clone();
                                            arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                                        };
                                        mapping::value_mapping_set(
                                            &mut self.accrued_fees,
                                            &tokenIn.clone(),
                                            __val.clone(),
                                        );
                                    };
                                }
                                None
                            };
                            if let Some(__rv) = __mod_result {
                                break '__mod_body_1 Some(__rv);
                            }
                        }
                    }
                    None
                };
                self.locked = Value::Bool(false);
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(outputAmount)
    }
    pub fn _mint_tokens_54740(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __k0_70 = pool.clone();
                let __k1_71 = to.clone();
                let mut __t0_72 =
                    mapping::value_mapping_get(&self.pool_lp_balances.clone(), &__k0_70);
                let __val = {
                    let __lhs = mapping::value_mapping_get(
                        &mapping::value_mapping_get(&self.pool_lp_balances.clone(), &pool.clone()),
                        &to.clone(),
                    );
                    let __rhs = amount.clone();
                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(&mut __t0_72, &__k1_71, __val.clone());
                mapping::value_mapping_set(&mut self.pool_lp_balances, &__k0_70, __t0_72);
            };
            {
                let __val = {
                    let __lhs = (mapping::value_mapping_get(&self.pools.clone(), &pool.clone()))
                        .get_field("totalSupply");
                    let __rhs = amount.clone();
                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                let mut __elem = mapping::value_mapping_get(&self.pools.clone(), &pool.clone());
                __elem.set_field("totalSupply", __val.clone());
                mapping::value_mapping_set(&mut self.pools, &pool.clone(), __elem);
            };
            {
                let __emit_arg_0 = pool.clone();
                let __emit_arg_1 = to.clone();
                let __emit_arg_2 = amount.clone();
                self.emit_lp_minted_63968(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
            }
        }
        Ok(())
    }
    pub fn _burn_tokens_54783(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut from: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if !(comparison::ge(
                &mapping::value_mapping_get(
                    &mapping::value_mapping_get(&self.pool_lp_balances.clone(), &pool.clone()),
                    &from.clone(),
                ),
                &amount.clone(),
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Insufficient LP tokens".to_string()).to_string_val(),
                ));
            };
            {
                let __k0_73 = pool.clone();
                let __k1_74 = from.clone();
                let mut __t0_75 =
                    mapping::value_mapping_get(&self.pool_lp_balances.clone(), &__k0_73);
                let __val = {
                    let __lhs = mapping::value_mapping_get(
                        &mapping::value_mapping_get(&self.pool_lp_balances.clone(), &pool.clone()),
                        &from.clone(),
                    );
                    let __rhs = amount.clone();
                    arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(&mut __t0_75, &__k1_74, __val.clone());
                mapping::value_mapping_set(&mut self.pool_lp_balances, &__k0_73, __t0_75);
            };
            {
                let __val = {
                    let __lhs = (mapping::value_mapping_get(&self.pools.clone(), &pool.clone()))
                        .get_field("totalSupply");
                    let __rhs = amount.clone();
                    arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                let mut __elem = mapping::value_mapping_get(&self.pools.clone(), &pool.clone());
                __elem.set_field("totalSupply", __val.clone());
                mapping::value_mapping_set(&mut self.pools, &pool.clone(), __elem);
            };
            {
                let __emit_arg_0 = pool.clone();
                let __emit_arg_1 = from.clone();
                let __emit_arg_2 = amount.clone();
                self.emit_lp_burned_63977(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
            }
        }
        Ok(())
    }
    pub fn total_supply_54804(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if !(mapping::value_mapping_get(&self.is_pool_registered.clone(), &pool.clone()))
                .is_true()
            {
                return Err(Revert::error(
                    Value::String("Pool not registered".to_string()).to_string_val(),
                ));
            };
            return Ok(
                (mapping::value_mapping_get(&self.pools.clone(), &pool.clone()))
                    .get_field("totalSupply"),
            );
        }
        Ok(Value::Default)
    }
    pub fn balance_of_54821(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut account: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(mapping::value_mapping_get(
                &mapping::value_mapping_get(&self.pool_lp_balances.clone(), &pool.clone()),
                &account.clone(),
            ));
        }
        Ok(Value::Default)
    }
    pub fn allowance_54842(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(mapping::value_mapping_get(
                &mapping::value_mapping_get(
                    &mapping::value_mapping_get(&self.lp_allowances.clone(), &pool.clone()),
                    &owner.clone(),
                ),
                &spender.clone(),
            ));
        }
        Ok(Value::Default)
    }
    pub fn approve_54876(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut spender: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __k0_76 = pool.clone();
                let __k1_77 = ctx.msg_sender();
                let __k2_78 = spender.clone();
                let mut __t0_79 = mapping::value_mapping_get(&self.lp_allowances.clone(), &__k0_76);
                let mut __t1_80 = mapping::value_mapping_get(&__t0_79, &__k1_77);
                let __val = amount.clone();
                mapping::value_mapping_set(&mut __t1_80, &__k2_78, __val.clone());
                mapping::value_mapping_set(&mut __t0_79, &__k1_77, __t1_80);
                mapping::value_mapping_set(&mut self.lp_allowances, &__k0_76, __t0_79);
            };
            {
                let __emit_arg_0 = pool.clone();
                let __emit_arg_1 = ctx.msg_sender();
                let __emit_arg_2 = spender.clone();
                let __emit_arg_3 = amount.clone();
                self.emit_lp_approval_63999(
                    ctx,
                    &__emit_arg_0,
                    &__emit_arg_1,
                    &__emit_arg_2,
                    &__emit_arg_3,
                )?;
            }
            return Ok(Value::Bool(true));
        }
        Ok(Value::Default)
    }
    pub fn transfer_54928(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if !(comparison::ge(
                &mapping::value_mapping_get(
                    &mapping::value_mapping_get(&self.pool_lp_balances.clone(), &pool.clone()),
                    &ctx.msg_sender(),
                ),
                &amount.clone(),
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Insufficient LP tokens".to_string()).to_string_val(),
                ));
            };
            {
                let __k0_81 = pool.clone();
                let __k1_82 = ctx.msg_sender();
                let mut __t0_83 =
                    mapping::value_mapping_get(&self.pool_lp_balances.clone(), &__k0_81);
                let __val = {
                    let __lhs = mapping::value_mapping_get(
                        &mapping::value_mapping_get(&self.pool_lp_balances.clone(), &pool.clone()),
                        &ctx.msg_sender(),
                    );
                    let __rhs = amount.clone();
                    arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(&mut __t0_83, &__k1_82, __val.clone());
                mapping::value_mapping_set(&mut self.pool_lp_balances, &__k0_81, __t0_83);
            };
            {
                let __k0_84 = pool.clone();
                let __k1_85 = to.clone();
                let mut __t0_86 =
                    mapping::value_mapping_get(&self.pool_lp_balances.clone(), &__k0_84);
                let __val = {
                    let __lhs = mapping::value_mapping_get(
                        &mapping::value_mapping_get(&self.pool_lp_balances.clone(), &pool.clone()),
                        &to.clone(),
                    );
                    let __rhs = amount.clone();
                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(&mut __t0_86, &__k1_85, __val.clone());
                mapping::value_mapping_set(&mut self.pool_lp_balances, &__k0_84, __t0_86);
            };
            {
                let __emit_arg_0 = pool.clone();
                let __emit_arg_1 = ctx.msg_sender();
                let __emit_arg_2 = to.clone();
                let __emit_arg_3 = amount.clone();
                self.emit_lp_transfer_63988(
                    ctx,
                    &__emit_arg_0,
                    &__emit_arg_1,
                    &__emit_arg_2,
                    &__emit_arg_3,
                )?;
            }
            return Ok(Value::Bool(true));
        }
        Ok(Value::Default)
    }
    pub fn transfer_from_55010(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut from: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut currentAllowance: Value = mapping::value_mapping_get(
                &mapping::value_mapping_get(
                    &mapping::value_mapping_get(&self.lp_allowances.clone(), &pool.clone()),
                    &from.clone(),
                ),
                &ctx.msg_sender(),
            );
            if !(comparison::ge(&currentAllowance.clone(), &amount.clone(), false)).is_true() {
                return Err(Revert::error(
                    Value::String("Allowance exceeded".to_string()).to_string_val(),
                ));
            };
            {
                let __k0_87 = pool.clone();
                let __k1_88 = from.clone();
                let __k2_89 = ctx.msg_sender();
                let mut __t0_90 = mapping::value_mapping_get(&self.lp_allowances.clone(), &__k0_87);
                let mut __t1_91 = mapping::value_mapping_get(&__t0_90, &__k1_88);
                let __val = {
                    let __l = currentAllowance.clone();
                    let __r = amount.clone();
                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                };
                mapping::value_mapping_set(&mut __t1_91, &__k2_89, __val.clone());
                mapping::value_mapping_set(&mut __t0_90, &__k1_88, __t1_91);
                mapping::value_mapping_set(&mut self.lp_allowances, &__k0_87, __t0_90);
            };
            if !(comparison::ge(
                &mapping::value_mapping_get(
                    &mapping::value_mapping_get(&self.pool_lp_balances.clone(), &pool.clone()),
                    &from.clone(),
                ),
                &amount.clone(),
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Insufficient LP tokens".to_string()).to_string_val(),
                ));
            };
            {
                let __k0_92 = pool.clone();
                let __k1_93 = from.clone();
                let mut __t0_94 =
                    mapping::value_mapping_get(&self.pool_lp_balances.clone(), &__k0_92);
                let __val = {
                    let __lhs = mapping::value_mapping_get(
                        &mapping::value_mapping_get(&self.pool_lp_balances.clone(), &pool.clone()),
                        &from.clone(),
                    );
                    let __rhs = amount.clone();
                    arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(&mut __t0_94, &__k1_93, __val.clone());
                mapping::value_mapping_set(&mut self.pool_lp_balances, &__k0_92, __t0_94);
            };
            {
                let __k0_95 = pool.clone();
                let __k1_96 = to.clone();
                let mut __t0_97 =
                    mapping::value_mapping_get(&self.pool_lp_balances.clone(), &__k0_95);
                let __val = {
                    let __lhs = mapping::value_mapping_get(
                        &mapping::value_mapping_get(&self.pool_lp_balances.clone(), &pool.clone()),
                        &to.clone(),
                    );
                    let __rhs = amount.clone();
                    arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(&mut __t0_97, &__k1_96, __val.clone());
                mapping::value_mapping_set(&mut self.pool_lp_balances, &__k0_95, __t0_97);
            };
            {
                let __emit_arg_0 = pool.clone();
                let __emit_arg_1 = from.clone();
                let __emit_arg_2 = to.clone();
                let __emit_arg_3 = amount.clone();
                self.emit_lp_transfer_63988(
                    ctx,
                    &__emit_arg_0,
                    &__emit_arg_1,
                    &__emit_arg_2,
                    &__emit_arg_3,
                )?;
            }
            return Ok(Value::Bool(true));
        }
        Ok(Value::Default)
    }
    pub fn unlock_55050(&mut self, ctx: &mut ExecCtx, mut data: Value) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut result = Value::Bytes(Vec::new());
        {
            {
                let mut wasUnlocked: Value = self.unlocked.clone();
                if (Value::Bool(!(wasUnlocked.clone()).is_true())).is_true() {
                    self.unlocked = Value::Bool(true);
                }
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                    {
                        let __tup_98 = {
                            let __target = (ctx.msg_sender()).to_address();
                            let __calldata = (data.clone()).to_bytes();
                            let __result = calls::external_call(
                                ctx,
                                calls::CallKind::Call,
                                __target,
                                ctx.msg.value,
                                __calldata,
                            )?;
                            Value::Tuple(vec![
                                Value::Bool(__result.success),
                                Value::Bytes(__result.return_data),
                            ])
                        };
                        let mut success = __tup_98.tuple_get(0usize);
                        let mut returnData = __tup_98.tuple_get(1usize);
                        if (Value::Bool(!(success.clone()).is_true())).is_true() {
                            if (comparison::gt(
                                &match &returnData.clone() {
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
                                {
                                    let mut __mem = std::mem::take(&mut ctx.mem);
                                    returnData = match &returnData {
                                        Value::Uint { .. } => returnData.clone(),
                                        _ => {
                                            let __bytes_data = returnData.to_bytes();
                                            let __ptr =
                                                yul_ops::mload(&mut __mem, U256::from(0x40u64));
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
                                            yul_ops::mstore(
                                                &mut __mem,
                                                U256::from(0x40u64),
                                                __new_fp,
                                            );
                                            Value::uint(256u16, __ptr)
                                        }
                                    };
                                    {
                                        let mut returndata_size: U256 = {
                                            let __yul_arg_0 = returnData.to_u256();
                                            yul_ops::mload(&mut __mem, __yul_arg_0)
                                        };
                                        {
                                            let __yul_arg_0 = yul_ops::add(
                                                U256::from_str_radix("32", 10)
                                                    .unwrap_or(U256::ZERO),
                                                returnData.to_u256(),
                                            );
                                            let __yul_arg_1 = returndata_size;
                                            {
                                                let (__o, __s) = (__yul_arg_0, __yul_arg_1);
                                                return Err(yul_ops::yul_revert(
                                                    &mut __mem, __o, __s,
                                                ));
                                            }
                                        };
                                    }
                                    ctx.mem = __mem;
                                }
                            } else {
                                return Err(Revert::error(
                                    Value::String(
                                        "Exchange Vault - External call failed with no reason"
                                            .to_string(),
                                    )
                                    .to_string_val(),
                                ));
                            }
                        }
                        result = returnData.clone();
                    }
                    None
                };
                if (Value::Bool(!(wasUnlocked.clone()).is_true())).is_true() {
                    if !(comparison::eq(
                        &self.non_zero_delta_count.clone(),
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
                            Value::String("Balance not settled".to_string()).to_string_val(),
                        ));
                    };
                    self.unlocked = Value::Bool(false);
                }
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(result)
    }
    pub fn token_delta_55063(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(mapping::value_mapping_get(
                &self.token_deltas.clone(),
                &token.clone(),
            ));
        }
        Ok(Value::Default)
    }
    pub fn _supply_credit_55081(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut credit: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = token.clone();
                let __arg_1 = {
                    let __neg_val = {
                        let __arg_0 = credit.clone();
                        ExchangeSafeCast::to_int256_53830(ctx, __arg_0)?
                    };
                    arithmetic::neg(ctx, &__neg_val, 256u16)?
                };
                self._account_delta_55154(ctx, __arg_0, __arg_1)?
            };
        }
        Ok(())
    }
    pub fn _take_debt_55098(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut debt: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = token.clone();
                let __arg_1 = {
                    let __arg_0 = debt.clone();
                    ExchangeSafeCast::to_int256_53830(ctx, __arg_0)?
                };
                self._account_delta_55154(ctx, __arg_0, __arg_1)?
            };
        }
        Ok(())
    }
    pub fn _account_delta_55154(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut delta: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::eq(
                &delta.clone(),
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
                return Ok(());
            }
            let mut current: Value =
                mapping::value_mapping_get(&self.token_deltas.clone(), &token.clone());
            let mut next: Value = {
                let __l = current.clone();
                let __r = delta.clone();
                arithmetic::add(ctx, &__l, &__r, 256u16, true)?
            };
            if (Value::Bool(
                (comparison::eq(
                    &current.clone(),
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
                    && (comparison::ne(
                        &next.clone(),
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
                    .is_true(),
            ))
            .is_true()
            {
                {
                    let __old_val = self.non_zero_delta_count.clone();
                    let __new_val = arithmetic::increment(ctx, &__old_val, 256u16, false)?;
                    self.non_zero_delta_count = __new_val;
                    __old_val
                };
            } else {
                if (Value::Bool(
                    (comparison::ne(
                        &current.clone(),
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
                        && (comparison::eq(
                            &next.clone(),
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
                        .is_true(),
                ))
                .is_true()
                {
                    {
                        let __old_val = self.non_zero_delta_count.clone();
                        let __new_val = arithmetic::decrement(ctx, &__old_val, 256u16, false)?;
                        self.non_zero_delta_count = __new_val;
                        __old_val
                    };
                }
            }
            {
                let __val = next.clone();
                mapping::value_mapping_set(&mut self.token_deltas, &token.clone(), __val.clone());
            };
        }
        Ok(())
    }
    pub fn redeem_fees_55195(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if !(comparison::eq(&ctx.msg_sender(), &self.fee_recipient.clone())).is_true() {
                return Err(Revert::error(
                    Value::String("Not fee recipient".to_string()).to_string_val(),
                ));
            };
            if !(comparison::ge(
                &mapping::value_mapping_get(&self.accrued_fees.clone(), &token.clone()),
                &amount.clone(),
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Insufficient accrued fees".to_string()).to_string_val(),
                ));
            };
            {
                let __val = {
                    let __lhs =
                        mapping::value_mapping_get(&self.accrued_fees.clone(), &token.clone());
                    let __rhs = amount.clone();
                    arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                };
                mapping::value_mapping_set(&mut self.accrued_fees, &token.clone(), __val.clone());
            };
            if !({
                let __target = (token.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("transfer(address,uint256)"),
                    &[self.fee_recipient.clone(), amount.clone()],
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
                    Value::String("Transfer failed".to_string()).to_string_val(),
                ));
            };
        }
        Ok(())
    }
    pub fn fee_recipient_63737(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_fee_recipient());
        Ok(Value::Default)
    }
    pub fn fee_63742(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_fee());
        Ok(Value::Default)
    }
    pub fn global_swap_fee_63747(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_global_swap_fee());
        Ok(Value::Default)
    }
    pub fn percent_divisor_63752(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_percent_divisor());
        Ok(Value::Default)
    }
    pub fn max_fee_63757(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_max_fee());
        Ok(Value::Default)
    }
    pub fn accrued_fees_63765(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_accrued_fees(token));
        Ok(Value::Default)
    }
    pub fn is_pool_registered_63773(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_is_pool_registered(pool));
        Ok(Value::Default)
    }
    pub fn __IExchangeVault_get_pool_tokens_63783(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getPoolTokens"
        )));
    }
    pub fn pool_balances_63794(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut token: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Ok(self.__get_pool_balances(pool, token));
        Ok(Value::Default)
    }
    pub fn __IExchangeVault_total_supply_63802(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "totalSupply")));
    }
    pub fn __IExchangeVault_balance_of_63812(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut account: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "balanceOf")));
    }
    pub fn __IExchangeVault_allowance_63824(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "allowance")));
    }
    pub fn __IExchangeVault_token_delta_63832(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "tokenDelta")));
    }
    pub fn __IExchangeVault_set_fee_63837(
        &mut self,
        ctx: &mut ExecCtx,
        mut newFee: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "setFee")));
        Ok(())
    }
    pub fn __IExchangeVault_settle_63847(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut credit: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "settle")));
    }
    pub fn __IExchangeVault_send_to_63857(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "sendTo")));
        Ok(())
    }
    pub fn __IExchangeVault_register_pool_63867(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut tokens: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "registerPool"
        )));
        Ok(())
    }
    pub fn __IExchangeVault_add_liquidity_to_pool_63878(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut amounts: Value,
        mut to: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "addLiquidityToPool"
        )));
        Ok(())
    }
    pub fn __IExchangeVault_remove_liquidity_from_pool_63888(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut lpAmount: Value,
        mut from: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "removeLiquidityFromPool"
        )));
        Ok(())
    }
    pub fn __IExchangeVault_swap_in_pool_63906(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut tokenIn: Value,
        mut tokenOut: Value,
        mut inputAmount: Value,
        mut minOutputAmount: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut outputAmount = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "swapInPool")));
        Ok(outputAmount)
    }
    pub fn __IExchangeVault_approve_63918(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut spender: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "approve")));
    }
    pub fn __IExchangeVault_transfer_63930(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "transfer")));
    }
    pub fn __IExchangeVault_transfer_from_63944(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut from: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFrom"
        )));
    }
    pub fn __IExchangeVault_unlock_63951(
        &mut self,
        ctx: &mut ExecCtx,
        mut data: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut result = Value::Bytes(Vec::new());
        return Err(Revert::error(format!("not implemented: {}", "unlock")));
        Ok(result)
    }
    pub fn __IExchangeVault_redeem_fees_63959(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "redeemFees")));
        Ok(())
    }
    pub fn emit_lp_minted_63968(
        &self,
        ctx: &mut ExecCtx,
        pool: &Value,
        to: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "LPMinted",
            "",
            &[("pool", pool.clone()), ("to", to.clone())],
            &[("amount", amount.clone())],
        )
    }
    pub fn emit_lp_burned_63977(
        &self,
        ctx: &mut ExecCtx,
        pool: &Value,
        from: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "LPBurned",
            "",
            &[("pool", pool.clone()), ("from", from.clone())],
            &[("amount", amount.clone())],
        )
    }
    pub fn emit_lp_transfer_63988(
        &self,
        ctx: &mut ExecCtx,
        pool: &Value,
        from: &Value,
        to: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "LPTransfer",
            "",
            &[
                ("pool", pool.clone()),
                ("from", from.clone()),
                ("to", to.clone()),
            ],
            &[("amount", amount.clone())],
        )
    }
    pub fn emit_lp_approval_63999(
        &self,
        ctx: &mut ExecCtx,
        pool: &Value,
        owner: &Value,
        spender: &Value,
        amount: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "LPApproval",
            "",
            &[
                ("pool", pool.clone()),
                ("owner", owner.clone()),
                ("spender", spender.clone()),
            ],
            &[("amount", amount.clone())],
        )
    }
    pub fn __get_fee_recipient(&self) -> Value {
        self.fee_recipient.clone()
    }
    pub fn __get_fee(&self) -> Value {
        self.fee.clone()
    }
    pub fn __get_percent_divisor(&self) -> Value {
        Self::PERCENT_DIVISOR()
    }
    pub fn __get_max_fee(&self) -> Value {
        Self::MAX_FEE()
    }
    pub fn __get_accrued_fees(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.accrued_fees.clone(), &__key0)
    }
    pub fn __get_pools(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.pools.clone(), &__key0)
    }
    pub fn __get_is_pool_registered(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.is_pool_registered.clone(), &__key0)
    }
    pub fn __get_pool_balances(&self, __key0: Value, __key1: Value) -> Value {
        mapping::value_mapping_get(
            &mapping::value_mapping_get(&self.pool_balances.clone(), &__key0),
            &__key1,
        )
    }
    pub fn __get_global_swap_fee(&self) -> Value {
        self.global_swap_fee.clone()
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
            [105u8, 254u8, 14u8, 45u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.set_fee_54025(ctx, __p0)?;
                Ok(vec![])
            }
            [21u8, 175u8, 212u8, 9u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.settle_54061(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [174u8, 99u8, 147u8, 41u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                self.send_to_54090(ctx, __p0, __p1, __p2)?;
                Ok(vec![])
            }
            [170u8, 49u8, 197u8, 234u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Array(Box::new(abi::AbiType::Address)),
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.register_pool_54227(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [183u8, 77u8, 21u8, 248u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Array(Box::new(abi::AbiType::Uint(256u16))),
                    abi::AbiType::Address,
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                self.add_liquidity_to_pool_54368(ctx, __p0, __p1, __p2)?;
                Ok(vec![])
            }
            [201u8, 208u8, 78u8, 124u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Address,
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                self.remove_liquidity_from_pool_54548(ctx, __p0, __p1, __p2)?;
                Ok(vec![])
            }
            [202u8, 79u8, 40u8, 3u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.get_pool_tokens_54571(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [250u8, 254u8, 181u8, 181u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Uint(256u16),
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __p3 = __decoded[3usize].clone();
                let __p4 = __decoded[4usize].clone();
                let __result = self.swap_in_pool_54708(ctx, __p0, __p1, __p2, __p3, __p4)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [228u8, 220u8, 42u8, 164u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.total_supply_54804(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [247u8, 136u8, 138u8, 236u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.balance_of_54821(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [146u8, 125u8, 161u8, 5u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __result = self.allowance_54842(ctx, __p0, __p1, __p2)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [225u8, 242u8, 28u8, 103u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __result = self.approve_54876(ctx, __p0, __p1, __p2)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [190u8, 171u8, 172u8, 200u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __result = self.transfer_54928(ctx, __p0, __p1, __p2)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [21u8, 218u8, 203u8, 234u8] => {
                let __types = vec![
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256u16),
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                let __p3 = __decoded[3usize].clone();
                let __result = self.transfer_from_55010(ctx, __p0, __p1, __p2, __p3)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [72u8, 200u8, 148u8, 145u8] => {
                let __types = vec![abi::AbiType::Bytes];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.unlock_55050(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [76u8, 12u8, 121u8, 145u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.token_delta_55063(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [107u8, 114u8, 92u8, 233u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.redeem_fees_55195(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [70u8, 144u8, 72u8, 64u8] => {
                let __result = self.__get_fee_recipient();
                Ok(abi::abi_encode_return(&__result))
            }
            [221u8, 202u8, 63u8, 67u8] => {
                let __result = self.__get_fee();
                Ok(abi::abi_encode_return(&__result))
            }
            [98u8, 195u8, 153u8, 128u8] => {
                let __result = self.__get_global_swap_fee();
                Ok(abi::abi_encode_return(&__result))
            }
            [72u8, 112u8, 221u8, 154u8] => {
                let __result = self.__get_percent_divisor();
                Ok(abi::abi_encode_return(&__result))
            }
            [188u8, 6u8, 62u8, 26u8] => {
                let __result = self.__get_max_fee();
                Ok(abi::abi_encode_return(&__result))
            }
            [7u8, 49u8, 18u8, 131u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_accrued_fees(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [198u8, 115u8, 189u8, 175u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_is_pool_registered(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            [59u8, 44u8, 22u8, 128u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.__get_pool_balances(__p0, __p1);
                Ok(abi::abi_encode_return(&__result))
            }
            [164u8, 6u8, 61u8, 188u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.__get_pools(__p0);
                Ok(abi::abi_encode_return(&__result))
            }
            _ => Err(Revert::error("unknown selector")),
        }
    }
}
impl calls::CallHandler for ExchangeVault {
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
impl recon_transpile::dsl::Constructable for ExchangeVault {
    fn construct(&mut self, ctx: &mut ExecCtx, args: Vec<Value>) -> EngineResult<()> {
        self.__constructor(ctx, args[0].clone(), args[1].clone())
    }
}
impl Default for ExchangeVault {
    fn default() -> Self {
        Self::new()
    }
}
pub struct ExchangeVaultApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for ExchangeVaultApi {
    type Handler = ExchangeVault;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
        self.addr
    }
}
impl ExchangeVaultApi {
    pub fn set_fee(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "setFee(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn settle(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "settle(address,uint256)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn send_to(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
        p2: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "sendTo(address,address,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                    sol_sym_engine::value::IntoValue::into_value(p2),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn register_pool(
        &self,
        p0: alloy_primitives::Address,
        p1: Value,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "registerPool(address,address[])")
                .args(vec![sol_sym_engine::value::IntoValue::into_value(p0), p1]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn add_liquidity_to_pool(
        &self,
        p0: alloy_primitives::Address,
        p1: Value,
        p2: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "addLiquidityToPool(address,uint256[],address)",
        )
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            p1,
            sol_sym_engine::value::IntoValue::into_value(p2),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn remove_liquidity_from_pool(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
        p2: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "removeLiquidityFromPool(address,uint256,address)",
        )
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_pool_tokens(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getPoolTokens(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn swap_in_pool(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
        p2: alloy_primitives::Address,
        p3: U256,
        p4: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "swapInPool(address,address,address,uint256,uint256)",
        )
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
            sol_sym_engine::value::IntoValue::into_value(p3),
            sol_sym_engine::value::IntoValue::into_value(p4),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn total_supply(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "totalSupply(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn balance_of(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "balanceOf(address,address)")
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
        p2: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "allowance(address,address,address)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                    sol_sym_engine::value::IntoValue::into_value(p2),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn approve(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
        p2: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "approve(address,address,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                    sol_sym_engine::value::IntoValue::into_value(p2),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
        p2: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "transfer(address,address,uint256)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                    sol_sym_engine::value::IntoValue::into_value(p2),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer_from(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
        p2: alloy_primitives::Address,
        p3: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(
            self.addr,
            "transferFrom(address,address,address,uint256)",
        )
        .args(vec![
            sol_sym_engine::value::IntoValue::into_value(p0),
            sol_sym_engine::value::IntoValue::into_value(p1),
            sol_sym_engine::value::IntoValue::into_value(p2),
            sol_sym_engine::value::IntoValue::into_value(p3),
        ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn unlock(&self, p0: Vec<u8>) -> recon_transpile::dsl::TypedCallBuilder<Vec<u8>> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "unlock(bytes)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn token_delta(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<I256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "tokenDelta(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn redeem_fees(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "redeemFees(address,uint256)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn fee_recipient(
        &self,
    ) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "feeRecipient()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn fee(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "fee()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn global_swap_fee(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "globalSwapFee()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn percent_divisor(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "PERCENT_DIVISOR()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_fee(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "MAX_FEE()");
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
    pub fn is_pool_registered(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "isPoolRegistered(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn pool_balances(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "poolBalances(address,address)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn pools(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<Pool::Returns> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "pools(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
}
