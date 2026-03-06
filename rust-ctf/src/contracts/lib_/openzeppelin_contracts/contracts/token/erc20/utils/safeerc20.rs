pub use crate::contracts::lib_::openzeppelin_contracts::contracts::interfaces::ierc1363::IERC1363;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::IERC20;
use crate::*;
pub mod SafeERC20 {
    use super::*;
    pub fn ERROR_SAFEERC20FAILEDOPERATION() -> [u8; 4] {
        abi::function_selector("SafeERC20FailedOperation(address)")
    }
    pub fn ERROR_SAFEERC20FAILEDDECREASEALLOWANCE() -> [u8; 4] {
        abi::function_selector("SafeERC20FailedDecreaseAllowance(address,uint256,uint256)")
    }
    pub fn safe_transfer_41864(
        ctx: &mut ExecCtx,
        mut token: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (Value::Bool(
                !({
                    let __arg_0 = token.clone();
                    let __arg_1 = to.clone();
                    let __arg_2 = value.clone();
                    let __arg_3 = Value::Bool(true);
                    _safe_transfer_42221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                })
                .is_true(),
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeERC20FailedOperation",
                    &[cast::uint_to_address(&(token.clone()))?],
                ));
            }
        }
        Ok(())
    }
    pub fn safe_transfer_from_41895(
        ctx: &mut ExecCtx,
        mut token: Value,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (Value::Bool(
                !({
                    let __arg_0 = token.clone();
                    let __arg_1 = from.clone();
                    let __arg_2 = to.clone();
                    let __arg_3 = value.clone();
                    let __arg_4 = Value::Bool(true);
                    _safe_transfer_from_42246(ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4)?
                })
                .is_true(),
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "SafeERC20FailedOperation",
                    &[cast::uint_to_address(&(token.clone()))?],
                ));
            }
        }
        Ok(())
    }
    pub fn try_safe_transfer_41916(
        ctx: &mut ExecCtx,
        mut token: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = token.clone();
                let __arg_1 = to.clone();
                let __arg_2 = value.clone();
                let __arg_3 = Value::Bool(false);
                _safe_transfer_42221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            });
        }
        Ok(Value::Default)
    }
    pub fn try_safe_transfer_from_41940(
        ctx: &mut ExecCtx,
        mut token: Value,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = token.clone();
                let __arg_1 = from.clone();
                let __arg_2 = to.clone();
                let __arg_3 = value.clone();
                let __arg_4 = Value::Bool(false);
                _safe_transfer_from_42246(ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4)?
            });
        }
        Ok(Value::Default)
    }
    pub fn safe_increase_allowance_41971(
        ctx: &mut ExecCtx,
        mut token: Value,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut oldAllowance: Value = {
                let __target = (token.clone()).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    abi::function_selector("allowance(address,address)"),
                    &[
                        cast::uint_to_address(&(Value::Address(ctx.this)))?,
                        spender.clone(),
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
                let __arg_0 = token.clone();
                let __arg_1 = spender.clone();
                let __arg_2 = {
                    let __l = oldAllowance.clone();
                    let __r = value.clone();
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                force_approve_42065(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn safe_decrease_allowance_42014(
        ctx: &mut ExecCtx,
        mut token: Value,
        mut spender: Value,
        mut requestedDecrease: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arith_guard = unsafe { ArithGuard::enter_unchecked(&mut ctx.arith_mode) };
                let mut currentAllowance: Value = {
                    let __target = (token.clone()).to_address();
                    let __calldata = abi::abi_encode_with_selector(
                        abi::function_selector("allowance(address,address)"),
                        &[
                            cast::uint_to_address(&(Value::Address(ctx.this)))?,
                            spender.clone(),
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
                if (comparison::lt(&currentAllowance.clone(), &requestedDecrease.clone(), false))
                    .is_true()
                {
                    return Err(abi::encode_custom_error(
                        "SafeERC20FailedDecreaseAllowance",
                        &[
                            spender.clone(),
                            currentAllowance.clone(),
                            requestedDecrease.clone(),
                        ],
                    ));
                }
                {
                    let __arg_0 = token.clone();
                    let __arg_1 = spender.clone();
                    let __arg_2 = {
                        let __l = currentAllowance.clone();
                        let __r = requestedDecrease.clone();
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    force_approve_42065(ctx, __arg_0, __arg_1, __arg_2)?
                };
            }
        }
        Ok(())
    }
    pub fn force_approve_42065(
        ctx: &mut ExecCtx,
        mut token: Value,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (Value::Bool(
                !({
                    let __arg_0 = token.clone();
                    let __arg_1 = spender.clone();
                    let __arg_2 = value.clone();
                    let __arg_3 = Value::Bool(false);
                    _safe_approve_42269(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                })
                .is_true(),
            ))
            .is_true()
            {
                if (Value::Bool(
                    !({
                        let __arg_0 = token.clone();
                        let __arg_1 = spender.clone();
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
                        let __arg_3 = Value::Bool(true);
                        _safe_approve_42269(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                    })
                    .is_true(),
                ))
                .is_true()
                {
                    return Err(abi::encode_custom_error(
                        "SafeERC20FailedOperation",
                        &[cast::uint_to_address(&(token.clone()))?],
                    ));
                }
                if (Value::Bool(
                    !({
                        let __arg_0 = token.clone();
                        let __arg_1 = spender.clone();
                        let __arg_2 = value.clone();
                        let __arg_3 = Value::Bool(true);
                        _safe_approve_42269(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                    })
                    .is_true(),
                ))
                .is_true()
                {
                    return Err(abi::encode_custom_error(
                        "SafeERC20FailedOperation",
                        &[cast::uint_to_address(&(token.clone()))?],
                    ));
                }
            }
        }
        Ok(())
    }
    pub fn transfer_and_call_relaxed_42108(
        ctx: &mut ExecCtx,
        mut token: Value,
        mut to: Value,
        mut value: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::eq(
                &match &Value::Bytes(ctx.code_bytes((to.clone()).to_address()).to_vec()) {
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
            ))
            .is_true()
            {
                {
                    let __arg_0 = token.clone();
                    let __arg_1 = to.clone();
                    let __arg_2 = value.clone();
                    safe_transfer_41864(ctx, __arg_0, __arg_1, __arg_2)?
                };
            } else {
                if (Value::Bool(
                    !({
                        let __target = (token.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("transferAndCall(address,uint256,bytes)"),
                            &[to.clone(), value.clone(), data.clone()],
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
                    .is_true(),
                ))
                .is_true()
                {
                    return Err(abi::encode_custom_error(
                        "SafeERC20FailedOperation",
                        &[cast::uint_to_address(&(token.clone()))?],
                    ));
                }
            }
        }
        Ok(())
    }
    pub fn transfer_from_and_call_relaxed_42155(
        ctx: &mut ExecCtx,
        mut token: Value,
        mut from: Value,
        mut to: Value,
        mut value: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::eq(
                &match &Value::Bytes(ctx.code_bytes((to.clone()).to_address()).to_vec()) {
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
            ))
            .is_true()
            {
                {
                    let __arg_0 = token.clone();
                    let __arg_1 = from.clone();
                    let __arg_2 = to.clone();
                    let __arg_3 = value.clone();
                    safe_transfer_from_41895(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                };
            } else {
                if (Value::Bool(
                    !({
                        let __target = (token.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector(
                                "transferFromAndCall(address,address,uint256,bytes)",
                            ),
                            &[from.clone(), to.clone(), value.clone(), data.clone()],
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
                    .is_true(),
                ))
                .is_true()
                {
                    return Err(abi::encode_custom_error(
                        "SafeERC20FailedOperation",
                        &[cast::uint_to_address(&(token.clone()))?],
                    ));
                }
            }
        }
        Ok(())
    }
    pub fn approve_and_call_relaxed_42198(
        ctx: &mut ExecCtx,
        mut token: Value,
        mut to: Value,
        mut value: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::eq(
                &match &Value::Bytes(ctx.code_bytes((to.clone()).to_address()).to_vec()) {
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
            ))
            .is_true()
            {
                {
                    let __arg_0 = token.clone();
                    let __arg_1 = to.clone();
                    let __arg_2 = value.clone();
                    force_approve_42065(ctx, __arg_0, __arg_1, __arg_2)?
                };
            } else {
                if (Value::Bool(
                    !({
                        let __target = (token.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("approveAndCall(address,uint256,bytes)"),
                            &[to.clone(), value.clone(), data.clone()],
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
                    .is_true(),
                ))
                .is_true()
                {
                    return Err(abi::encode_custom_error(
                        "SafeERC20FailedOperation",
                        &[cast::uint_to_address(&(token.clone()))?],
                    ));
                }
            }
        }
        Ok(())
    }
    pub fn _safe_transfer_42221(
        ctx: &mut ExecCtx,
        mut token: Value,
        mut to: Value,
        mut value: Value,
        mut bubble: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        {
            let mut selector: Value = {
                let __sel = abi::function_selector("transfer(address,uint256)");
                let mut __val = [0u8; 32];
                __val[0] = __sel[0];
                __val[1] = __sel[1];
                __val[2] = __sel[2];
                __val[3] = __sel[3];
                Value::FixedBytes {
                    size: 4,
                    val: __val,
                }
            };
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    let mut fmp: U256 = {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_1 = selector.to_u256();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("04", 16).unwrap();
                        let __yul_arg_1 = yul_ops::and(
                            to.to_u256(),
                            yul_ops::shr(
                                U256::from_str_radix("96", 10).unwrap_or(U256::ZERO),
                                yul_ops::not(U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                            ),
                        );
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("24", 16).unwrap();
                        let __yul_arg_1 = value.to_u256();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    success = Value::uint(256u16, {
                        let __yul_arg_0 = yul_ops::gas(ctx);
                        let __yul_arg_1 = token.to_u256();
                        let __yul_arg_2 = U256::from_str_radix("0", 10).unwrap_or(U256::ZERO);
                        let __yul_arg_3 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_4 = U256::from_str_radix("44", 16).unwrap();
                        let __yul_arg_5 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_6 = U256::from_str_radix("20", 16).unwrap();
                        {
                            let (__g, __a, __v, __ao, __al, __ro, __rl) = (
                                __yul_arg_0,
                                __yul_arg_1,
                                __yul_arg_2,
                                __yul_arg_3,
                                __yul_arg_4,
                                __yul_arg_5,
                                __yul_arg_6,
                            );
                            yul_ops::yul_call(
                                ctx, &mut __mem, __g, __a, __v, __ao, __al, __ro, __rl,
                            )
                        }
                    });
                    if !yul_ops::iszero(yul_ops::and(
                        success.to_u256(),
                        yul_ops::eq(
                            {
                                let __yul_arg_0 = U256::from_str_radix("00", 16).unwrap();
                                yul_ops::mload(&mut __mem, __yul_arg_0)
                            },
                            U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                        ),
                    ))
                    .is_zero()
                    {
                        if !yul_ops::and(yul_ops::iszero(success.to_u256()), bubble.to_u256())
                            .is_zero()
                        {
                            {
                                let __yul_arg_0 = fmp;
                                let __yul_arg_1 = U256::from_str_radix("00", 16).unwrap();
                                let __yul_arg_2 = yul_ops::returndatasize(ctx);
                                yul_ops::returndatacopy(
                                    ctx,
                                    &mut __mem,
                                    __yul_arg_0,
                                    __yul_arg_1,
                                    __yul_arg_2,
                                )?
                            };
                            {
                                let __yul_arg_0 = fmp;
                                let __yul_arg_1 = yul_ops::returndatasize(ctx);
                                {
                                    let (__o, __s) = (__yul_arg_0, __yul_arg_1);
                                    return Err(yul_ops::yul_revert(&mut __mem, __o, __s));
                                }
                            };
                        }
                        success = Value::uint(
                            256u16,
                            yul_ops::and(
                                success.to_u256(),
                                yul_ops::and(
                                    yul_ops::iszero(yul_ops::returndatasize(ctx)),
                                    yul_ops::gt(
                                        yul_ops::extcodesize(ctx, token.to_u256()),
                                        U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                    ),
                                ),
                            ),
                        );
                    }
                    {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        let __yul_arg_1 = fmp;
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                }
                if let Value::Uint { val: __v, .. } = &selector {
                    let __be = __v.to_be_bytes::<32>();
                    selector = Value::FixedBytes { size: 4, val: __be };
                }
                ctx.mem = __mem;
            }
        }
        Ok(success)
    }
    pub fn _safe_transfer_from_42246(
        ctx: &mut ExecCtx,
        mut token: Value,
        mut from: Value,
        mut to: Value,
        mut value: Value,
        mut bubble: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        {
            let mut selector: Value = {
                let __sel = abi::function_selector("transferFrom(address,address,uint256)");
                let mut __val = [0u8; 32];
                __val[0] = __sel[0];
                __val[1] = __sel[1];
                __val[2] = __sel[2];
                __val[3] = __sel[3];
                Value::FixedBytes {
                    size: 4,
                    val: __val,
                }
            };
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    let mut fmp: U256 = {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_1 = selector.to_u256();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("04", 16).unwrap();
                        let __yul_arg_1 = yul_ops::and(
                            from.to_u256(),
                            yul_ops::shr(
                                U256::from_str_radix("96", 10).unwrap_or(U256::ZERO),
                                yul_ops::not(U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                            ),
                        );
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("24", 16).unwrap();
                        let __yul_arg_1 = yul_ops::and(
                            to.to_u256(),
                            yul_ops::shr(
                                U256::from_str_radix("96", 10).unwrap_or(U256::ZERO),
                                yul_ops::not(U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                            ),
                        );
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("44", 16).unwrap();
                        let __yul_arg_1 = value.to_u256();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    success = Value::uint(256u16, {
                        let __yul_arg_0 = yul_ops::gas(ctx);
                        let __yul_arg_1 = token.to_u256();
                        let __yul_arg_2 = U256::from_str_radix("0", 10).unwrap_or(U256::ZERO);
                        let __yul_arg_3 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_4 = U256::from_str_radix("64", 16).unwrap();
                        let __yul_arg_5 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_6 = U256::from_str_radix("20", 16).unwrap();
                        {
                            let (__g, __a, __v, __ao, __al, __ro, __rl) = (
                                __yul_arg_0,
                                __yul_arg_1,
                                __yul_arg_2,
                                __yul_arg_3,
                                __yul_arg_4,
                                __yul_arg_5,
                                __yul_arg_6,
                            );
                            yul_ops::yul_call(
                                ctx, &mut __mem, __g, __a, __v, __ao, __al, __ro, __rl,
                            )
                        }
                    });
                    if !yul_ops::iszero(yul_ops::and(
                        success.to_u256(),
                        yul_ops::eq(
                            {
                                let __yul_arg_0 = U256::from_str_radix("00", 16).unwrap();
                                yul_ops::mload(&mut __mem, __yul_arg_0)
                            },
                            U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                        ),
                    ))
                    .is_zero()
                    {
                        if !yul_ops::and(yul_ops::iszero(success.to_u256()), bubble.to_u256())
                            .is_zero()
                        {
                            {
                                let __yul_arg_0 = fmp;
                                let __yul_arg_1 = U256::from_str_radix("00", 16).unwrap();
                                let __yul_arg_2 = yul_ops::returndatasize(ctx);
                                yul_ops::returndatacopy(
                                    ctx,
                                    &mut __mem,
                                    __yul_arg_0,
                                    __yul_arg_1,
                                    __yul_arg_2,
                                )?
                            };
                            {
                                let __yul_arg_0 = fmp;
                                let __yul_arg_1 = yul_ops::returndatasize(ctx);
                                {
                                    let (__o, __s) = (__yul_arg_0, __yul_arg_1);
                                    return Err(yul_ops::yul_revert(&mut __mem, __o, __s));
                                }
                            };
                        }
                        success = Value::uint(
                            256u16,
                            yul_ops::and(
                                success.to_u256(),
                                yul_ops::and(
                                    yul_ops::iszero(yul_ops::returndatasize(ctx)),
                                    yul_ops::gt(
                                        yul_ops::extcodesize(ctx, token.to_u256()),
                                        U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                    ),
                                ),
                            ),
                        );
                    }
                    {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        let __yul_arg_1 = fmp;
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("60", 16).unwrap();
                        let __yul_arg_1 = U256::from_str_radix("0", 10).unwrap_or(U256::ZERO);
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                }
                if let Value::Uint { val: __v, .. } = &selector {
                    let __be = __v.to_be_bytes::<32>();
                    selector = Value::FixedBytes { size: 4, val: __be };
                }
                ctx.mem = __mem;
            }
        }
        Ok(success)
    }
    pub fn _safe_approve_42269(
        ctx: &mut ExecCtx,
        mut token: Value,
        mut spender: Value,
        mut value: Value,
        mut bubble: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut success = Value::Bool(false);
        {
            let mut selector: Value = {
                let __sel = abi::function_selector("approve(address,uint256)");
                let mut __val = [0u8; 32];
                __val[0] = __sel[0];
                __val[1] = __sel[1];
                __val[2] = __sel[2];
                __val[3] = __sel[3];
                Value::FixedBytes {
                    size: 4,
                    val: __val,
                }
            };
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    let mut fmp: U256 = {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        yul_ops::mload(&mut __mem, __yul_arg_0)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_1 = selector.to_u256();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("04", 16).unwrap();
                        let __yul_arg_1 = yul_ops::and(
                            spender.to_u256(),
                            yul_ops::shr(
                                U256::from_str_radix("96", 10).unwrap_or(U256::ZERO),
                                yul_ops::not(U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                            ),
                        );
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("24", 16).unwrap();
                        let __yul_arg_1 = value.to_u256();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    success = Value::uint(256u16, {
                        let __yul_arg_0 = yul_ops::gas(ctx);
                        let __yul_arg_1 = token.to_u256();
                        let __yul_arg_2 = U256::from_str_radix("0", 10).unwrap_or(U256::ZERO);
                        let __yul_arg_3 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_4 = U256::from_str_radix("44", 16).unwrap();
                        let __yul_arg_5 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_6 = U256::from_str_radix("20", 16).unwrap();
                        {
                            let (__g, __a, __v, __ao, __al, __ro, __rl) = (
                                __yul_arg_0,
                                __yul_arg_1,
                                __yul_arg_2,
                                __yul_arg_3,
                                __yul_arg_4,
                                __yul_arg_5,
                                __yul_arg_6,
                            );
                            yul_ops::yul_call(
                                ctx, &mut __mem, __g, __a, __v, __ao, __al, __ro, __rl,
                            )
                        }
                    });
                    if !yul_ops::iszero(yul_ops::and(
                        success.to_u256(),
                        yul_ops::eq(
                            {
                                let __yul_arg_0 = U256::from_str_radix("00", 16).unwrap();
                                yul_ops::mload(&mut __mem, __yul_arg_0)
                            },
                            U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                        ),
                    ))
                    .is_zero()
                    {
                        if !yul_ops::and(yul_ops::iszero(success.to_u256()), bubble.to_u256())
                            .is_zero()
                        {
                            {
                                let __yul_arg_0 = fmp;
                                let __yul_arg_1 = U256::from_str_radix("00", 16).unwrap();
                                let __yul_arg_2 = yul_ops::returndatasize(ctx);
                                yul_ops::returndatacopy(
                                    ctx,
                                    &mut __mem,
                                    __yul_arg_0,
                                    __yul_arg_1,
                                    __yul_arg_2,
                                )?
                            };
                            {
                                let __yul_arg_0 = fmp;
                                let __yul_arg_1 = yul_ops::returndatasize(ctx);
                                {
                                    let (__o, __s) = (__yul_arg_0, __yul_arg_1);
                                    return Err(yul_ops::yul_revert(&mut __mem, __o, __s));
                                }
                            };
                        }
                        success = Value::uint(
                            256u16,
                            yul_ops::and(
                                success.to_u256(),
                                yul_ops::and(
                                    yul_ops::iszero(yul_ops::returndatasize(ctx)),
                                    yul_ops::gt(
                                        yul_ops::extcodesize(ctx, token.to_u256()),
                                        U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                    ),
                                ),
                            ),
                        );
                    }
                    {
                        let __yul_arg_0 = U256::from_str_radix("40", 16).unwrap();
                        let __yul_arg_1 = fmp;
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                }
                if let Value::Uint { val: __v, .. } = &selector {
                    let __be = __v.to_be_bytes::<32>();
                    selector = Value::FixedBytes { size: 4, val: __be };
                }
                ctx.mem = __mem;
            }
        }
        Ok(success)
    }
}
