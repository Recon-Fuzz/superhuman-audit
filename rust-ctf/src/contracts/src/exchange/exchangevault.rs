pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::IERC20;
pub use crate::contracts::src::interfaces::iexchangevault::*;
pub use crate::contracts::src::interfaces::ipool::IPool;
use crate::*;
pub mod ExchangeSafeCast {
    use super::*;
    pub fn to_int256_52058(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut __mem = sol_sym_engine::memory::Memory::new();
        let mut result = Value::int(256u16, I256::ZERO);
        {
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
        }
        Ok(result)
    }
    pub fn to_uint256_52068(ctx: &mut ExecCtx, mut value: Value) -> EngineResult<Value> {
        let mut __mem = sol_sym_engine::memory::Memory::new();
        let mut result = Value::uint(256u16, U256::ZERO);
        {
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
            fee_recipient: Value::Address(Address::ZERO),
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
            Ok(Value::uint(
                256u16,
                U256::from_str_radix("10000", 10).unwrap_or(U256::ZERO),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn MAX_FEE() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::uint(
                256u16,
                U256::from_str_radix("10", 10).unwrap_or(U256::ZERO),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut _feeRecipient: Value,
        mut _fee: Value,
    ) -> EngineResult<()> {
        {
            if !(comparison::ne(
                &_feeRecipient.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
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
    pub fn set_fee_52253(&mut self, ctx: &mut ExecCtx, mut newFee: Value) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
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
    pub fn settle_52289(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut credit: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                if !(Value::Bool(!(self.locked.clone()).is_true())).is_true() {
                    return Err(Revert::error(
                        Value::String("Reentrant".to_string()).to_string_val(),
                    ));
                };
                self.locked = Value::Bool(true);
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        {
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
                                    self._supply_credit_53309(ctx, __arg_0, __arg_1)?
                                };
                                break '__mod_body Some(Ok(credit.clone()));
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
    pub fn send_to_52318(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                if !(Value::Bool(!(self.locked.clone()).is_true())).is_true() {
                    return Err(Revert::error(
                        Value::String("Reentrant".to_string()).to_string_val(),
                    ));
                };
                self.locked = Value::Bool(true);
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        {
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
                                    self._take_debt_53326(ctx, __arg_0, __arg_1)?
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
    pub fn register_pool_52455(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut tokens: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if !(comparison::ne(
                &cast::uint_to_address(&(pool.clone()))?,
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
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
                _ => Value::uint(256, U256::ZERO),
            };
            if !(comparison::gt(
                &len.clone(),
                &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("No tokens provided".to_string()).to_string_val(),
                ));
            };
            {
                let mut i: Value =
                    Value::uint(256u16, U256::from_str_radix("1", 10).unwrap_or(U256::ZERO));
                loop {
                    if !({
                        let __c = comparison::lt(&i.clone(), &len.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    {
                        if !(comparison::lt(
                            &cast::uint_to_address(
                                &(array::value_array_get(&tokens.clone(), &{
                                    let __l = i.clone();
                                    let __r = Value::uint(
                                        256u16,
                                        U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                                    );
                                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                })?),
                            )?,
                            &cast::uint_to_address(
                                &(array::value_array_get(&tokens.clone(), &i.clone())?),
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
                    {
                        let __old_val = i.clone();
                        let __new_val = arithmetic::increment(ctx, &__old_val, 256u16, false)?;
                        i = __new_val;
                        __old_val
                    };
                }
            }
            {
                let __val =
                    Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO));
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
                let mut i: Value =
                    Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO));
                loop {
                    if !({
                        let __c = comparison::lt(&i.clone(), &len.clone(), false);
                        __c.is_true()
                    }) {
                        break;
                    }
                    {
                        {
                            let __val = array::value_array_get(&tokens.clone(), &i.clone())?;
                            let mut __field_val =
                                (mapping::value_mapping_get(&self.pools, &pool.clone()))
                                    .get_field("tokens");
                            array::value_array_set(&mut __field_val, &i.clone(), __val.clone())?;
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
                            let __k0_59 = pool.clone();
                            let __k1_60 = array::value_array_get(&tokens.clone(), &i.clone())?;
                            let mut __t0_61 =
                                mapping::value_mapping_get(&self.pool_balances.clone(), &__k0_59);
                            let __val = Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            );
                            mapping::value_mapping_set(&mut __t0_61, &__k1_60, __val.clone());
                            mapping::value_mapping_set(&mut self.pool_balances, &__k0_59, __t0_61);
                        };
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
    pub fn add_liquidity_to_pool_52596(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut amounts: Value,
        mut to: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                if !(Value::Bool(!(self.locked.clone()).is_true())).is_true() {
                    return Err(Revert::error(
                        Value::String("Reentrant".to_string()).to_string_val(),
                    ));
                };
                self.locked = Value::Bool(true);
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        {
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
                                let mut len: Value =
                                    match &(mapping::value_mapping_get(&self.pools, &pool.clone()))
                                        .get_field("tokens")
                                    {
                                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                                        _ => Value::uint(256, U256::ZERO),
                                    };
                                if !(comparison::eq(
                                    &match &amounts.clone() {
                                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                                        Value::String(s) => Value::uint(256, U256::from(s.len())),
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
                                let mut currentBalances: Value = Value::Array(vec![
                                    Value::Default;
                                    (len.clone()).to_u256().as_limbs()[0]
                                        as usize
                                ]);
                                {
                                    let mut i: Value = Value::uint(
                                        256u16,
                                        U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                    );
                                    loop {
                                        if !({
                                            let __c =
                                                comparison::lt(&i.clone(), &len.clone(), false);
                                            __c.is_true()
                                        }) {
                                            break;
                                        }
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
                                                    )?,
                                                );
                                                array::value_array_set(
                                                    &mut currentBalances,
                                                    &i.clone(),
                                                    __val.clone(),
                                                )?;
                                            };
                                            let mut feeAmount: Value = {
                                                let __l = {
                                                    let __l = array::value_array_get(
                                                        &amounts.clone(),
                                                        &i.clone(),
                                                    )?;
                                                    let __r = self.fee.clone();
                                                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                                                };
                                                let __r = Self::PERCENT_DIVISOR();
                                                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                                            };
                                            {
                                                let __arg_0 = array::value_array_get(
                                                    &(mapping::value_mapping_get(
                                                        &self.pools,
                                                        &pool.clone(),
                                                    ))
                                                    .get_field("tokens"),
                                                    &i.clone(),
                                                )?;
                                                let __arg_1 = {
                                                    let __l = array::value_array_get(
                                                        &amounts.clone(),
                                                        &i.clone(),
                                                    )?;
                                                    let __r = feeAmount.clone();
                                                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                                                };
                                                self._take_debt_53326(ctx, __arg_0, __arg_1)?
                                            };
                                            {
                                                let __k0_62 = pool.clone();
                                                let __k1_63 = array::value_array_get(
                                                    &(mapping::value_mapping_get(
                                                        &self.pools,
                                                        &pool.clone(),
                                                    ))
                                                    .get_field("tokens"),
                                                    &i.clone(),
                                                )?;
                                                let mut __t0_64 = mapping::value_mapping_get(
                                                    &self.pool_balances.clone(),
                                                    &__k0_62,
                                                );
                                                let __val = {
                                                    let __rhs = array::value_array_get(
                                                        &amounts.clone(),
                                                        &i.clone(),
                                                    )?;
                                                    arithmetic::add(
                                                        ctx,
                                                        &mapping::value_mapping_get(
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
                                                            )?,
                                                        ),
                                                        &__rhs,
                                                        256u16,
                                                        false,
                                                    )?
                                                };
                                                mapping::value_mapping_set(
                                                    &mut __t0_64,
                                                    &__k1_63,
                                                    __val.clone(),
                                                );
                                                mapping::value_mapping_set(
                                                    &mut self.pool_balances,
                                                    &__k0_62,
                                                    __t0_64,
                                                );
                                            };
                                            {
                                                let __val = {
                                                    let __rhs = feeAmount.clone();
                                                    arithmetic::add(
                                                        ctx,
                                                        &mapping::value_mapping_get(
                                                            &self.accrued_fees.clone(),
                                                            &array::value_array_get(
                                                                &(mapping::value_mapping_get(
                                                                    &self.pools,
                                                                    &pool.clone(),
                                                                ))
                                                                .get_field("tokens"),
                                                                &i.clone(),
                                                            )?,
                                                        ),
                                                        &__rhs,
                                                        256u16,
                                                        false,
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
                                                    )?,
                                                    __val.clone(),
                                                );
                                            };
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
                                    self._mint_tokens_52968(ctx, __arg_0, __arg_1, __arg_2)?
                                };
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
    pub fn remove_liquidity_from_pool_52776(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut lpAmount: Value,
        mut from: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                if !(Value::Bool(!(self.locked.clone()).is_true())).is_true() {
                    return Err(Revert::error(
                        Value::String("Reentrant".to_string()).to_string_val(),
                    ));
                };
                self.locked = Value::Bool(true);
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        {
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
                                if (comparison::ne(&ctx.msg_sender(), &from.clone())).is_true() {
                                    let mut currentAllowance: Value = mapping::value_mapping_get(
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
                                        let __k0_65 = pool.clone();
                                        let __k1_66 = from.clone();
                                        let __k2_67 = ctx.msg_sender();
                                        let mut __t0_68 = mapping::value_mapping_get(
                                            &self.lp_allowances.clone(),
                                            &__k0_65,
                                        );
                                        let mut __t1_69 =
                                            mapping::value_mapping_get(&__t0_68, &__k1_66);
                                        let __val = {
                                            let __l = currentAllowance.clone();
                                            let __r = lpAmount.clone();
                                            arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                        };
                                        mapping::value_mapping_set(
                                            &mut __t1_69,
                                            &__k2_67,
                                            __val.clone(),
                                        );
                                        mapping::value_mapping_set(&mut __t0_68, &__k1_66, __t1_69);
                                        mapping::value_mapping_set(
                                            &mut self.lp_allowances,
                                            &__k0_65,
                                            __t0_68,
                                        );
                                    };
                                }
                                let mut currentBalances: Value = Value::Array(vec![
                                    Value::Default;
                                    (match &(mapping::value_mapping_get(&self.pools, &pool.clone()))
                                        .get_field("tokens")
                                    {
                                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                                        _ => Value::uint(256, U256::ZERO),
                                    })
                                    .to_u256()
                                    .as_limbs()[0]
                                        as usize
                                ]);
                                {
                                    let mut i: Value = Value::uint(
                                        256u16,
                                        U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                    );
                                    loop {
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
                                                    _ => Value::uint(256, U256::ZERO),
                                                },
                                                false,
                                            );
                                            __c.is_true()
                                        }) {
                                            break;
                                        }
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
                                                    )?,
                                                );
                                                array::value_array_set(
                                                    &mut currentBalances,
                                                    &i.clone(),
                                                    __val.clone(),
                                                )?;
                                            };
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
                                    let __calldata = abi::abi_encode_with_selector(
                                        abi::function_selector(
                                            "calculateLiquidityRemoval(uint256[],uint256,uint256)",
                                        ),
                                        &[
                                            currentBalances.clone(),
                                            lpAmount.clone(),
                                            (mapping::value_mapping_get(
                                                &self.pools,
                                                &pool.clone(),
                                            ))
                                            .get_field("totalSupply"),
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
                                    _ => Value::uint(256, U256::ZERO),
                                };
                                {
                                    let mut i: Value = Value::uint(
                                        256u16,
                                        U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                    );
                                    loop {
                                        if !({
                                            let __c =
                                                comparison::lt(&i.clone(), &len.clone(), false);
                                            __c.is_true()
                                        }) {
                                            break;
                                        }
                                        {
                                            {
                                                let __arg_0 = array::value_array_get(
                                                    &(mapping::value_mapping_get(
                                                        &self.pools,
                                                        &pool.clone(),
                                                    ))
                                                    .get_field("tokens"),
                                                    &i.clone(),
                                                )?;
                                                let __arg_1 = array::value_array_get(
                                                    &amountsOut.clone(),
                                                    &i.clone(),
                                                )?;
                                                self._supply_credit_53309(ctx, __arg_0, __arg_1)?
                                            };
                                            {
                                                let __k0_70 = pool.clone();
                                                let __k1_71 = array::value_array_get(
                                                    &(mapping::value_mapping_get(
                                                        &self.pools,
                                                        &pool.clone(),
                                                    ))
                                                    .get_field("tokens"),
                                                    &i.clone(),
                                                )?;
                                                let mut __t0_72 = mapping::value_mapping_get(
                                                    &self.pool_balances.clone(),
                                                    &__k0_70,
                                                );
                                                let __val = {
                                                    let __l = array::value_array_get(
                                                        &currentBalances.clone(),
                                                        &i.clone(),
                                                    )?;
                                                    let __r = array::value_array_get(
                                                        &amountsOut.clone(),
                                                        &i.clone(),
                                                    )?;
                                                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                                };
                                                mapping::value_mapping_set(
                                                    &mut __t0_72,
                                                    &__k1_71,
                                                    __val.clone(),
                                                );
                                                mapping::value_mapping_set(
                                                    &mut self.pool_balances,
                                                    &__k0_70,
                                                    __t0_72,
                                                );
                                            };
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
                                    self._burn_tokens_53011(ctx, __arg_0, __arg_1, __arg_2)?
                                };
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
    pub fn get_pool_tokens_52799(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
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
    }
    pub fn swap_in_pool_52936(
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
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        {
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
                                let mut currentBalances: Value = Value::Array(vec![
                                    Value::Default;
                                    (match &(mapping::value_mapping_get(&self.pools, &pool.clone()))
                                        .get_field("tokens")
                                    {
                                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                                        _ => Value::uint(256, U256::ZERO),
                                    })
                                    .to_u256()
                                    .as_limbs()[0]
                                        as usize
                                ]);
                                {
                                    let mut i: Value = Value::uint(
                                        256u16,
                                        U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                    );
                                    loop {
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
                                                    _ => Value::uint(256, U256::ZERO),
                                                },
                                                false,
                                            );
                                            __c.is_true()
                                        }) {
                                            break;
                                        }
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
                                                    )?,
                                                );
                                                array::value_array_set(
                                                    &mut currentBalances,
                                                    &i.clone(),
                                                    __val.clone(),
                                                )?;
                                            };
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
                                    self._take_debt_53326(ctx, __arg_0, __arg_1)?
                                };
                                {
                                    let __k0_73 = pool.clone();
                                    let __k1_74 = tokenIn.clone();
                                    let mut __t0_75 = mapping::value_mapping_get(
                                        &self.pool_balances.clone(),
                                        &__k0_73,
                                    );
                                    let __val = {
                                        let __rhs = inputAmount.clone();
                                        arithmetic::add(
                                            ctx,
                                            &mapping::value_mapping_get(
                                                &mapping::value_mapping_get(
                                                    &self.pool_balances.clone(),
                                                    &pool.clone(),
                                                ),
                                                &tokenIn.clone(),
                                            ),
                                            &__rhs,
                                            256u16,
                                            false,
                                        )?
                                    };
                                    mapping::value_mapping_set(
                                        &mut __t0_75,
                                        &__k1_74,
                                        __val.clone(),
                                    );
                                    mapping::value_mapping_set(
                                        &mut self.pool_balances,
                                        &__k0_73,
                                        __t0_75,
                                    );
                                };
                                outputAmount = {
                                    let __target = (pool.clone()).to_address();
                                    let __calldata = abi::abi_encode_with_selector(
                                        abi::function_selector(
                                            "computeSwapAmount(uint256[],uint256,address,address)",
                                        ),
                                        &[
                                            currentBalances.clone(),
                                            inputAmount.clone(),
                                            tokenIn.clone(),
                                            tokenOut.clone(),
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
                                    let __k0_76 = pool.clone();
                                    let __k1_77 = tokenOut.clone();
                                    let mut __t0_78 = mapping::value_mapping_get(
                                        &self.pool_balances.clone(),
                                        &__k0_76,
                                    );
                                    let __val = {
                                        let __rhs = outputAmount.clone();
                                        arithmetic::sub(
                                            ctx,
                                            &mapping::value_mapping_get(
                                                &mapping::value_mapping_get(
                                                    &self.pool_balances.clone(),
                                                    &pool.clone(),
                                                ),
                                                &tokenOut.clone(),
                                            ),
                                            &__rhs,
                                            256u16,
                                            false,
                                        )?
                                    };
                                    mapping::value_mapping_set(
                                        &mut __t0_78,
                                        &__k1_77,
                                        __val.clone(),
                                    );
                                    mapping::value_mapping_set(
                                        &mut self.pool_balances,
                                        &__k0_76,
                                        __t0_78,
                                    );
                                };
                                {
                                    let __arg_0 = tokenOut.clone();
                                    let __arg_1 = outputAmount.clone();
                                    self._supply_credit_53309(ctx, __arg_0, __arg_1)?
                                };
                                {
                                    let __val = {
                                        let __rhs = feeAmount.clone();
                                        arithmetic::add(
                                            ctx,
                                            &mapping::value_mapping_get(
                                                &self.accrued_fees.clone(),
                                                &tokenIn.clone(),
                                            ),
                                            &__rhs,
                                            256u16,
                                            false,
                                        )?
                                    };
                                    mapping::value_mapping_set(
                                        &mut self.accrued_fees,
                                        &tokenIn.clone(),
                                        __val.clone(),
                                    );
                                };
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
    pub fn _mint_tokens_52968(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __k0_79 = pool.clone();
                let __k1_80 = to.clone();
                let mut __t0_81 =
                    mapping::value_mapping_get(&self.pool_lp_balances.clone(), &__k0_79);
                let __val = {
                    let __rhs = amount.clone();
                    arithmetic::add(
                        ctx,
                        &mapping::value_mapping_get(
                            &mapping::value_mapping_get(
                                &self.pool_lp_balances.clone(),
                                &pool.clone(),
                            ),
                            &to.clone(),
                        ),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(&mut __t0_81, &__k1_80, __val.clone());
                mapping::value_mapping_set(&mut self.pool_lp_balances, &__k0_79, __t0_81);
            };
            {
                let __val = {
                    let __rhs = amount.clone();
                    arithmetic::add(
                        ctx,
                        &(mapping::value_mapping_get(&self.pools.clone(), &pool.clone()))
                            .get_field("totalSupply"),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                let mut __elem = mapping::value_mapping_get(&self.pools.clone(), &pool.clone());
                __elem.set_field("totalSupply", __val.clone());
                mapping::value_mapping_set(&mut self.pools, &pool.clone(), __elem);
            };
            self.emit_lp_minted_62196(ctx, &pool.clone(), &to.clone(), &amount.clone());
        }
        Ok(())
    }
    pub fn _burn_tokens_53011(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut from: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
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
                let __k0_82 = pool.clone();
                let __k1_83 = from.clone();
                let mut __t0_84 =
                    mapping::value_mapping_get(&self.pool_lp_balances.clone(), &__k0_82);
                let __val = {
                    let __rhs = amount.clone();
                    arithmetic::sub(
                        ctx,
                        &mapping::value_mapping_get(
                            &mapping::value_mapping_get(
                                &self.pool_lp_balances.clone(),
                                &pool.clone(),
                            ),
                            &from.clone(),
                        ),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(&mut __t0_84, &__k1_83, __val.clone());
                mapping::value_mapping_set(&mut self.pool_lp_balances, &__k0_82, __t0_84);
            };
            {
                let __val = {
                    let __rhs = amount.clone();
                    arithmetic::sub(
                        ctx,
                        &(mapping::value_mapping_get(&self.pools.clone(), &pool.clone()))
                            .get_field("totalSupply"),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                let mut __elem = mapping::value_mapping_get(&self.pools.clone(), &pool.clone());
                __elem.set_field("totalSupply", __val.clone());
                mapping::value_mapping_set(&mut self.pools, &pool.clone(), __elem);
            };
            self.emit_lp_burned_62205(ctx, &pool.clone(), &from.clone(), &amount.clone());
        }
        Ok(())
    }
    pub fn total_supply_53032(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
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
    }
    pub fn balance_of_53049(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut account: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(mapping::value_mapping_get(
                &mapping::value_mapping_get(&self.pool_lp_balances.clone(), &pool.clone()),
                &account.clone(),
            ));
        }
    }
    pub fn allowance_53070(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(mapping::value_mapping_get(
                &mapping::value_mapping_get(
                    &mapping::value_mapping_get(&self.lp_allowances.clone(), &pool.clone()),
                    &owner.clone(),
                ),
                &spender.clone(),
            ));
        }
    }
    pub fn approve_53104(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut spender: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __k0_85 = pool.clone();
                let __k1_86 = ctx.msg_sender();
                let __k2_87 = spender.clone();
                let mut __t0_88 = mapping::value_mapping_get(&self.lp_allowances.clone(), &__k0_85);
                let mut __t1_89 = mapping::value_mapping_get(&__t0_88, &__k1_86);
                let __val = amount.clone();
                mapping::value_mapping_set(&mut __t1_89, &__k2_87, __val.clone());
                mapping::value_mapping_set(&mut __t0_88, &__k1_86, __t1_89);
                mapping::value_mapping_set(&mut self.lp_allowances, &__k0_85, __t0_88);
            };
            self.emit_lp_approval_62227(
                ctx,
                &pool.clone(),
                &ctx.msg_sender(),
                &spender.clone(),
                &amount.clone(),
            );
            return Ok(Value::Bool(true));
        }
    }
    pub fn transfer_53156(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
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
                let __k0_90 = pool.clone();
                let __k1_91 = ctx.msg_sender();
                let mut __t0_92 =
                    mapping::value_mapping_get(&self.pool_lp_balances.clone(), &__k0_90);
                let __val = {
                    let __rhs = amount.clone();
                    arithmetic::sub(
                        ctx,
                        &mapping::value_mapping_get(
                            &mapping::value_mapping_get(
                                &self.pool_lp_balances.clone(),
                                &pool.clone(),
                            ),
                            &ctx.msg_sender(),
                        ),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(&mut __t0_92, &__k1_91, __val.clone());
                mapping::value_mapping_set(&mut self.pool_lp_balances, &__k0_90, __t0_92);
            };
            {
                let __k0_93 = pool.clone();
                let __k1_94 = to.clone();
                let mut __t0_95 =
                    mapping::value_mapping_get(&self.pool_lp_balances.clone(), &__k0_93);
                let __val = {
                    let __rhs = amount.clone();
                    arithmetic::add(
                        ctx,
                        &mapping::value_mapping_get(
                            &mapping::value_mapping_get(
                                &self.pool_lp_balances.clone(),
                                &pool.clone(),
                            ),
                            &to.clone(),
                        ),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(&mut __t0_95, &__k1_94, __val.clone());
                mapping::value_mapping_set(&mut self.pool_lp_balances, &__k0_93, __t0_95);
            };
            self.emit_lp_transfer_62216(
                ctx,
                &pool.clone(),
                &ctx.msg_sender(),
                &to.clone(),
                &amount.clone(),
            );
            return Ok(Value::Bool(true));
        }
    }
    pub fn transfer_from_53238(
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
                let __k0_96 = pool.clone();
                let __k1_97 = from.clone();
                let __k2_98 = ctx.msg_sender();
                let mut __t0_99 = mapping::value_mapping_get(&self.lp_allowances.clone(), &__k0_96);
                let mut __t1_100 = mapping::value_mapping_get(&__t0_99, &__k1_97);
                let __val = {
                    let __l = currentAllowance.clone();
                    let __r = amount.clone();
                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                };
                mapping::value_mapping_set(&mut __t1_100, &__k2_98, __val.clone());
                mapping::value_mapping_set(&mut __t0_99, &__k1_97, __t1_100);
                mapping::value_mapping_set(&mut self.lp_allowances, &__k0_96, __t0_99);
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
                let __k0_101 = pool.clone();
                let __k1_102 = from.clone();
                let mut __t0_103 =
                    mapping::value_mapping_get(&self.pool_lp_balances.clone(), &__k0_101);
                let __val = {
                    let __rhs = amount.clone();
                    arithmetic::sub(
                        ctx,
                        &mapping::value_mapping_get(
                            &mapping::value_mapping_get(
                                &self.pool_lp_balances.clone(),
                                &pool.clone(),
                            ),
                            &from.clone(),
                        ),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(&mut __t0_103, &__k1_102, __val.clone());
                mapping::value_mapping_set(&mut self.pool_lp_balances, &__k0_101, __t0_103);
            };
            {
                let __k0_104 = pool.clone();
                let __k1_105 = to.clone();
                let mut __t0_106 =
                    mapping::value_mapping_get(&self.pool_lp_balances.clone(), &__k0_104);
                let __val = {
                    let __rhs = amount.clone();
                    arithmetic::add(
                        ctx,
                        &mapping::value_mapping_get(
                            &mapping::value_mapping_get(
                                &self.pool_lp_balances.clone(),
                                &pool.clone(),
                            ),
                            &to.clone(),
                        ),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(&mut __t0_106, &__k1_105, __val.clone());
                mapping::value_mapping_set(&mut self.pool_lp_balances, &__k0_104, __t0_106);
            };
            self.emit_lp_transfer_62216(
                ctx,
                &pool.clone(),
                &from.clone(),
                &to.clone(),
                &amount.clone(),
            );
            return Ok(Value::Bool(true));
        }
    }
    pub fn unlock_53278(&mut self, ctx: &mut ExecCtx, mut data: Value) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let mut result = Value::Bytes(Vec::new());
        let mut __mem = sol_sym_engine::memory::Memory::new();
        {
            {
                let mut wasUnlocked: Value = self.unlocked.clone();
                if (Value::Bool(!(wasUnlocked.clone()).is_true())).is_true() {
                    self.unlocked = Value::Bool(true);
                }
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        let __tup_107 = {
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
                        let mut success = __tup_107.tuple_get(0usize);
                        let mut returnData = __tup_107.tuple_get(1usize);
                        if (Value::Bool(!(success.clone()).is_true())).is_true() {
                            if (comparison::gt(
                                &match &returnData.clone() {
                                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                                    _ => Value::uint(256, U256::ZERO),
                                },
                                &Value::uint(
                                    256u16,
                                    U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                ),
                                false,
                            ))
                            .is_true()
                            {
                                {
                                    let mut returnData: U256 = {
                                        let __bytes_data = returnData.to_bytes();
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
                                        __ptr
                                    };
                                    {
                                        let mut returndata_size: U256 = {
                                            let __yul_arg_0 = returnData;
                                            yul_ops::mload(&mut __mem, __yul_arg_0)
                                        };
                                        {
                                            let __yul_arg_0 = yul_ops::add(
                                                U256::from_str_radix("32", 10)
                                                    .unwrap_or(U256::ZERO),
                                                returnData,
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
                        &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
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
    pub fn token_delta_53291(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(mapping::value_mapping_get(
                &self.token_deltas.clone(),
                &token.clone(),
            ));
        }
    }
    pub fn _supply_credit_53309(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut credit: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = token.clone();
                let __arg_1 = {
                    let __neg_val = {
                        let __arg_0 = credit.clone();
                        ExchangeSafeCast::to_int256_52058(ctx, __arg_0)?
                    };
                    arithmetic::neg(ctx, &__neg_val, 256u16)?
                };
                self._account_delta_53382(ctx, __arg_0, __arg_1)?
            };
        }
        Ok(())
    }
    pub fn _take_debt_53326(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut debt: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = token.clone();
                let __arg_1 = {
                    let __arg_0 = debt.clone();
                    ExchangeSafeCast::to_int256_52058(ctx, __arg_0)?
                };
                self._account_delta_53382(ctx, __arg_0, __arg_1)?
            };
        }
        Ok(())
    }
    pub fn _account_delta_53382(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut delta: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &delta.clone(),
                &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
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
                    &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                ))
                .is_true()
                    && (comparison::ne(
                        &next.clone(),
                        &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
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
                        &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    ))
                    .is_true()
                        && (comparison::eq(
                            &next.clone(),
                            &Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            ),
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
    pub fn redeem_fees_53423(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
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
                    let __rhs = amount.clone();
                    arithmetic::sub(
                        ctx,
                        &mapping::value_mapping_get(&self.accrued_fees.clone(), &token.clone()),
                        &__rhs,
                        256u16,
                        false,
                    )?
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
    pub fn fee_recipient_61965(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_fee_recipient());
    }
    pub fn fee_61970(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_fee());
    }
    pub fn global_swap_fee_61975(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_global_swap_fee());
    }
    pub fn percent_divisor_61980(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_percent_divisor());
    }
    pub fn max_fee_61985(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_max_fee());
    }
    pub fn accrued_fees_61993(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        return Ok(self.__get_accrued_fees(token));
    }
    pub fn is_pool_registered_62001(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
    ) -> EngineResult<Value> {
        return Ok(self.__get_is_pool_registered(pool));
    }
    pub fn __IExchangeVault_get_pool_tokens_62011(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getPoolTokens"
        )));
    }
    pub fn pool_balances_62022(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut token: Value,
    ) -> EngineResult<Value> {
        return Ok(self.__get_pool_balances(pool, token));
    }
    pub fn __IExchangeVault_total_supply_62030(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "totalSupply")));
    }
    pub fn __IExchangeVault_balance_of_62040(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut account: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "balanceOf")));
    }
    pub fn __IExchangeVault_allowance_62052(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "allowance")));
    }
    pub fn __IExchangeVault_token_delta_62060(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "tokenDelta")));
    }
    pub fn __IExchangeVault_set_fee_62065(
        &mut self,
        ctx: &mut ExecCtx,
        mut newFee: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "setFee")));
        Ok(())
    }
    pub fn __IExchangeVault_settle_62075(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut credit: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "settle")));
    }
    pub fn __IExchangeVault_send_to_62085(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "sendTo")));
        Ok(())
    }
    pub fn __IExchangeVault_register_pool_62095(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut tokens: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "registerPool"
        )));
        Ok(())
    }
    pub fn __IExchangeVault_add_liquidity_to_pool_62106(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut amounts: Value,
        mut to: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "addLiquidityToPool"
        )));
        Ok(())
    }
    pub fn __IExchangeVault_remove_liquidity_from_pool_62116(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut lpAmount: Value,
        mut from: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "removeLiquidityFromPool"
        )));
        Ok(())
    }
    pub fn __IExchangeVault_swap_in_pool_62134(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut tokenIn: Value,
        mut tokenOut: Value,
        mut inputAmount: Value,
        mut minOutputAmount: Value,
    ) -> EngineResult<Value> {
        let mut outputAmount = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "swapInPool")));
        Ok(outputAmount)
    }
    pub fn __IExchangeVault_approve_62146(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut spender: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "approve")));
    }
    pub fn __IExchangeVault_transfer_62158(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "transfer")));
    }
    pub fn __IExchangeVault_transfer_from_62172(
        &mut self,
        ctx: &mut ExecCtx,
        mut pool: Value,
        mut from: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFrom"
        )));
    }
    pub fn __IExchangeVault_unlock_62179(
        &mut self,
        ctx: &mut ExecCtx,
        mut data: Value,
    ) -> EngineResult<Value> {
        let mut result = Value::Bytes(Vec::new());
        return Err(Revert::error(format!("not implemented: {}", "unlock")));
        Ok(result)
    }
    pub fn __IExchangeVault_redeem_fees_62187(
        &mut self,
        ctx: &mut ExecCtx,
        mut token: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "redeemFees")));
        Ok(())
    }
    pub fn emit_lp_minted_62196(
        &self,
        ctx: &mut ExecCtx,
        pool: &Value,
        to: &Value,
        amount: &Value,
    ) {
        events::emit_event(
            ctx,
            "LPMinted",
            "",
            &[("pool", pool.clone()), ("to", to.clone())],
            &[("amount", amount.clone())],
        );
    }
    pub fn emit_lp_burned_62205(
        &self,
        ctx: &mut ExecCtx,
        pool: &Value,
        from: &Value,
        amount: &Value,
    ) {
        events::emit_event(
            ctx,
            "LPBurned",
            "",
            &[("pool", pool.clone()), ("from", from.clone())],
            &[("amount", amount.clone())],
        );
    }
    pub fn emit_lp_transfer_62216(
        &self,
        ctx: &mut ExecCtx,
        pool: &Value,
        from: &Value,
        to: &Value,
        amount: &Value,
    ) {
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
        );
    }
    pub fn emit_lp_approval_62227(
        &self,
        ctx: &mut ExecCtx,
        pool: &Value,
        owner: &Value,
        spender: &Value,
        amount: &Value,
    ) {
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
        );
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
            return Ok(vec![]);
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
                self.set_fee_52253(ctx, __p0)?;
                Ok(vec![])
            }
            [21u8, 175u8, 212u8, 9u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.settle_52289(ctx, __p0, __p1)?;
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
                self.send_to_52318(ctx, __p0, __p1, __p2)?;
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
                self.register_pool_52455(ctx, __p0, __p1)?;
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
                self.add_liquidity_to_pool_52596(ctx, __p0, __p1, __p2)?;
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
                self.remove_liquidity_from_pool_52776(ctx, __p0, __p1, __p2)?;
                Ok(vec![])
            }
            [202u8, 79u8, 40u8, 3u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.get_pool_tokens_52799(ctx, __p0)?;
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
                let __result = self.swap_in_pool_52936(ctx, __p0, __p1, __p2, __p3, __p4)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [228u8, 220u8, 42u8, 164u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.total_supply_53032(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [247u8, 136u8, 138u8, 236u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.balance_of_53049(ctx, __p0, __p1)?;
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
                let __result = self.allowance_53070(ctx, __p0, __p1, __p2)?;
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
                let __result = self.approve_53104(ctx, __p0, __p1, __p2)?;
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
                let __result = self.transfer_53156(ctx, __p0, __p1, __p2)?;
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
                let __result = self.transfer_from_53238(ctx, __p0, __p1, __p2, __p3)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [72u8, 200u8, 148u8, 145u8] => {
                let __types = vec![abi::AbiType::Bytes];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.unlock_53278(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [76u8, 12u8, 121u8, 145u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.token_delta_53291(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [107u8, 114u8, 92u8, 233u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.redeem_fees_53423(ctx, __p0, __p1)?;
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
    pub addr: Address,
}
impl recon_transpile::dsl::ContractApi for ExchangeVaultApi {
    type Handler = ExchangeVault;
    fn at(addr: Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> Address {
        self.addr
    }
}
impl ExchangeVaultApi {
    pub fn set_fee(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "setFee(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn settle(&self, p0: Address, p1: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "settle(address,uint256)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn send_to(
        &self,
        p0: Address,
        p1: Address,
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
        p0: Address,
        p1: Value,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "registerPool(address,address[])")
                .args(vec![sol_sym_engine::value::IntoValue::into_value(p0), p1]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn add_liquidity_to_pool(
        &self,
        p0: Address,
        p1: Value,
        p2: Address,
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
        p0: Address,
        p1: U256,
        p2: Address,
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
    pub fn get_pool_tokens(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getPoolTokens(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn swap_in_pool(
        &self,
        p0: Address,
        p1: Address,
        p2: Address,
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
    pub fn total_supply(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "totalSupply(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn balance_of(
        &self,
        p0: Address,
        p1: Address,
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
        p0: Address,
        p1: Address,
        p2: Address,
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
        p0: Address,
        p1: Address,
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
        p0: Address,
        p1: Address,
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
        p0: Address,
        p1: Address,
        p2: Address,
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
    pub fn token_delta(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<I256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "tokenDelta(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn redeem_fees(&self, p0: Address, p1: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "redeemFees(address,uint256)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn fee_recipient(&self) -> recon_transpile::dsl::TypedCallBuilder<Address> {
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
    pub fn accrued_fees(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "accruedFees(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn is_pool_registered(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "isPoolRegistered(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn pool_balances(
        &self,
        p0: Address,
        p1: Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "poolBalances(address,address)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn pools(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<Pool::Returns> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "pools(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
}
