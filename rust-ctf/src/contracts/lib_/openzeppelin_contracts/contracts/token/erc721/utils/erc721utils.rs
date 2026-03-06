pub use crate::contracts::lib_::openzeppelin_contracts::contracts::interfaces::draft_ierc6093::IERC721Errors;
pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc721::ierc721receiver::IERC721Receiver;
use crate::*;
pub mod ERC721Utils {
    use super::*;
    pub fn check_on_erc721_received_43481(
        ctx: &mut ExecCtx,
        mut operator: Value,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if (comparison::gt(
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
                false,
            ))
            .is_true()
            {
                match (|| -> EngineResult<Value> {
                    Ok({
                        let __target = (to.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector(
                                "onERC721Received(address,address,uint256,bytes)",
                            ),
                            &[
                                operator.clone(),
                                from.clone(),
                                tokenId.clone(),
                                data.clone(),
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
                                vec![abi::parse_abi_type("bytes4")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    })
                })() {
                    Ok(retval) => {
                        if (comparison::ne(&retval.clone(), &{
                            let __sel = abi::function_selector(
                                "onERC721Received(address,address,uint256,bytes)",
                            );
                            let mut __val = [0u8; 32];
                            __val[0] = __sel[0];
                            __val[1] = __sel[1];
                            __val[2] = __sel[2];
                            __val[3] = __sel[3];
                            Value::FixedBytes {
                                size: 4,
                                val: __val,
                            }
                        }))
                        .is_true()
                        {
                            return Err(abi::encode_custom_error(
                                "ERC721InvalidReceiver",
                                &[to.clone()],
                            ));
                        }
                    }
                    Err(__e) => {
                        let mut reason = match &__e {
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
                            if (comparison::eq(
                                &match &reason.clone() {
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
                            ))
                            .is_true()
                            {
                                return Err(abi::encode_custom_error(
                                    "ERC721InvalidReceiver",
                                    &[to.clone()],
                                ));
                            } else {
                                {
                                    let mut __mem = std::mem::take(&mut ctx.mem);
                                    reason = match &reason {
                                        Value::Uint { .. } => reason.clone(),
                                        _ => {
                                            let __bytes_data = reason.to_bytes();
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
                                        {
                                            let __yul_arg_0 = yul_ops::add(
                                                reason.to_u256(),
                                                U256::from_str_radix("20", 16).unwrap(),
                                            );
                                            let __yul_arg_1 = {
                                                let __yul_arg_0 = reason.to_u256();
                                                yul_ops::mload(&mut __mem, __yul_arg_0)
                                            };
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
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
