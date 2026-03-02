#![allow(
    unused_variables,
    unused_mut,
    unused_imports,
    non_snake_case,
    dead_code
)]
use alloy_primitives::{Address, I256, U256};
use indexmap::IndexMap;
use sol_sym_engine::abi;
use sol_sym_engine::arithmetic;
use sol_sym_engine::array;
use sol_sym_engine::bitwise;
use sol_sym_engine::calls;
use sol_sym_engine::cast;
use sol_sym_engine::comparison;
use sol_sym_engine::context::{ArithMode, ExecCtx};
use sol_sym_engine::errors::{EngineResult, Revert};
use sol_sym_engine::events;
use sol_sym_engine::mapping;
use sol_sym_engine::value::Value;
use sol_sym_engine::yul_ops;
pub fn ERC20Storage() -> Value {
    let mut map = IndexMap::new();
    map.insert("balances".to_string(), mapping::value_mapping_default());
    map.insert("allowances".to_string(), mapping::value_mapping_default());
    map.insert("totalSupply".to_string(), Value::uint(256u16, U256::ZERO));
    map.insert("name".to_string(), Value::String(String::new()));
    map.insert("symbol".to_string(), Value::String(String::new()));
    Value::Struct(map)
}
/// Hand-patched: added erc20_storage field for namespaced storage persistence.
/// The transpiler currently generates `_get_erc20_storage()` as returning
/// `Value::Default` (the `$.slot := CONSTANT` assembly is a no-op). This manual
/// fix stores the ERC-7201 namespace in a struct field so reads/writes persist.
pub struct SimpleERC7201 {
    pub erc20_storage: Value,
}
impl SimpleERC7201 {
    pub fn new() -> Self {
        Self {
            erc20_storage: ERC20Storage(),
        }
    }
    pub fn ERC20STORAGELOCATION() -> Value {
        Value::uint(
            256u16,
            U256::from_str_radix(
                "52c63247e1f47db19d5ce0460030c497f067ca4cebf71ba98eeadabe20bace00",
                16,
            )
            .unwrap(),
        )
    }
    /// Hand-patched: returns clone of struct-stored namespace instead of Value::Default.
    fn _get_erc20_storage(&mut self, _ctx: &mut ExecCtx) -> EngineResult<Value> {
        Ok(self.erc20_storage.clone())
    }
    /// Hand-patched: writes __dollar back to self.erc20_storage after mutation.
    fn _set_erc20_storage(&mut self, val: Value) {
        self.erc20_storage = val;
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut _name: Value,
        mut _symbol: Value,
    ) -> EngineResult<()> {
        {
            let mut __dollar: Value = { self._get_erc20_storage(ctx)? };
            {
                let __val = _name.clone();
                __dollar.set_field("name", __val.clone());
                __val
            };
            {
                let __val = _symbol.clone();
                __dollar.set_field("symbol", __val.clone());
                __val
            };
            self._set_erc20_storage(__dollar); // write-back
        }
        Ok(())
    }
    pub fn name(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut __dollar: Value = { self._get_erc20_storage(ctx)? };
            return Ok((__dollar.clone()).get_field("name"));
        }
    }
    pub fn symbol(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut __dollar: Value = { self._get_erc20_storage(ctx)? };
            return Ok((__dollar.clone()).get_field("symbol"));
        }
    }
    pub fn decimals(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(Value::uint(
                256u16,
                U256::from_str_radix("18", 10).unwrap_or(U256::ZERO),
            ));
        }
    }
    pub fn total_supply(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut __dollar: Value = { self._get_erc20_storage(ctx)? };
            return Ok((__dollar.clone()).get_field("totalSupply"));
        }
    }
    pub fn balance_of(&mut self, ctx: &mut ExecCtx, mut account: Value) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut __dollar: Value = { self._get_erc20_storage(ctx)? };
            return Ok(mapping::value_mapping_get(
                &(__dollar.clone()).get_field("balances"),
                &account.clone(),
            ));
        }
    }
    pub fn transfer(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = ctx.msg_sender();
                let __arg_1 = to.clone();
                let __arg_2 = amount.clone();
                self._transfer(ctx, __arg_0, __arg_1, __arg_2)?
            };
            return Ok(Value::Bool(true));
        }
    }
    pub fn approve(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut amount: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut __dollar: Value = { self._get_erc20_storage(ctx)? };
            {
                let __k0_0 = ctx.msg_sender();
                let __k1_1 = spender.clone();
                let mut __allowances = __dollar.get_field("allowances");
                let mut __t0_2 = mapping::value_mapping_get(
                    &__allowances,
                    &__k0_0,
                );
                let __val = amount.clone();
                mapping::value_mapping_set(&mut __t0_2, &__k1_1, __val.clone());
                mapping::value_mapping_set(
                    &mut __allowances,
                    &__k0_0,
                    __t0_2,
                );
                __dollar.set_field("allowances", __allowances);
                __val
            };
            self._set_erc20_storage(__dollar); // write-back
            return Ok(Value::Bool(true));
        }
    }
    pub fn allowance(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut __dollar: Value = { self._get_erc20_storage(ctx)? };
            return Ok(mapping::value_mapping_get(
                &mapping::value_mapping_get(
                    &(__dollar.clone()).get_field("allowances"),
                    &owner.clone(),
                ),
                &spender.clone(),
            ));
        }
    }
    pub fn mint(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if !(comparison::ne(
                &to.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("mint to zero".to_string()).to_string_val(),
                ));
            };
            let mut __dollar: Value = { self._get_erc20_storage(ctx)? };
            {
                let __val = {
                    let __rhs = amount.clone();
                    arithmetic::add(
                        ctx,
                        &(__dollar.clone()).get_field("totalSupply"),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                __dollar.set_field("totalSupply", __val.clone());
                __val
            };
            {
                let mut __balances = __dollar.get_field("balances");
                let __val = {
                    let __rhs = amount.clone();
                    arithmetic::add(
                        ctx,
                        &mapping::value_mapping_get(
                            &__balances,
                            &to.clone(),
                        ),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(
                    &mut __balances,
                    &to.clone(),
                    __val.clone(),
                );
                __dollar.set_field("balances", __balances);
                __val
            };
            self._set_erc20_storage(__dollar); // write-back
        }
        Ok(())
    }
    pub fn burn(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if !(comparison::ne(
                &from.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("burn from zero".to_string()).to_string_val(),
                ));
            };
            let mut __dollar: Value = { self._get_erc20_storage(ctx)? };
            let __balances_check = __dollar.get_field("balances");
            if !(comparison::ge(
                &mapping::value_mapping_get(
                    &__balances_check,
                    &from.clone(),
                ),
                &amount.clone(),
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("burn exceeds balance".to_string()).to_string_val(),
                ));
            };
            {
                let mut __balances = __dollar.get_field("balances");
                let __val = {
                    let __rhs = amount.clone();
                    arithmetic::sub(
                        ctx,
                        &mapping::value_mapping_get(
                            &__balances,
                            &from.clone(),
                        ),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(
                    &mut __balances,
                    &from.clone(),
                    __val.clone(),
                );
                __dollar.set_field("balances", __balances);
                __val
            };
            {
                let __val = {
                    let __rhs = amount.clone();
                    arithmetic::sub(
                        ctx,
                        &(__dollar.clone()).get_field("totalSupply"),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                __dollar.set_field("totalSupply", __val.clone());
                __val
            };
            self._set_erc20_storage(__dollar); // write-back
        }
        Ok(())
    }
    pub fn _transfer(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if !(comparison::ne(
                &from.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("transfer from zero".to_string()).to_string_val(),
                ));
            };
            if !(comparison::ne(
                &to.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("transfer to zero".to_string()).to_string_val(),
                ));
            };
            let mut __dollar: Value = { self._get_erc20_storage(ctx)? };
            let __balances_check = __dollar.get_field("balances");
            if !(comparison::ge(
                &mapping::value_mapping_get(
                    &__balances_check,
                    &from.clone(),
                ),
                &amount.clone(),
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("transfer exceeds balance".to_string()).to_string_val(),
                ));
            };
            {
                let mut __balances = __dollar.get_field("balances");
                let __val = {
                    let __rhs = amount.clone();
                    arithmetic::sub(
                        ctx,
                        &mapping::value_mapping_get(
                            &__balances,
                            &from.clone(),
                        ),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(
                    &mut __balances,
                    &from.clone(),
                    __val.clone(),
                );
                __dollar.set_field("balances", __balances);
                __val
            };
            {
                let mut __balances = __dollar.get_field("balances");
                let __val = {
                    let __rhs = amount.clone();
                    arithmetic::add(
                        ctx,
                        &mapping::value_mapping_get(
                            &__balances,
                            &to.clone(),
                        ),
                        &__rhs,
                        256u16,
                        false,
                    )?
                };
                mapping::value_mapping_set(
                    &mut __balances,
                    &to.clone(),
                    __val.clone(),
                );
                __dollar.set_field("balances", __balances);
                __val
            };
            self._set_erc20_storage(__dollar); // write-back
        }
        Ok(())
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
            [6u8, 253u8, 222u8, 3u8] => {
                let __result = self.name(ctx)?;
                Ok(abi::abi_encode(&[__result]))
            }
            [149u8, 216u8, 155u8, 65u8] => {
                let __result = self.symbol(ctx)?;
                Ok(abi::abi_encode(&[__result]))
            }
            [49u8, 60u8, 229u8, 103u8] => {
                let __result = self.decimals(ctx)?;
                Ok(abi::abi_encode(&[__result]))
            }
            [24u8, 22u8, 13u8, 221u8] => {
                let __result = self.total_supply(ctx)?;
                Ok(abi::abi_encode(&[__result]))
            }
            [112u8, 160u8, 130u8, 49u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.balance_of(ctx, __p0)?;
                Ok(abi::abi_encode(&[__result]))
            }
            [169u8, 5u8, 156u8, 187u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.transfer(ctx, __p0, __p1)?;
                Ok(abi::abi_encode(&[__result]))
            }
            [9u8, 94u8, 167u8, 179u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.approve(ctx, __p0, __p1)?;
                Ok(abi::abi_encode(&[__result]))
            }
            [221u8, 98u8, 237u8, 62u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.allowance(ctx, __p0, __p1)?;
                Ok(abi::abi_encode(&[__result]))
            }
            [64u8, 193u8, 15u8, 25u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.mint(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [157u8, 194u8, 159u8, 172u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.burn(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            _ => Err(Revert::error("unknown selector")),
        }
    }
}
