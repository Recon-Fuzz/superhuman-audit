use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: ierc721 :: { IERC721 } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: extensions :: ierc721metadata :: { IERC721Metadata } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc721 :: utils :: erc721utils :: { ERC721Utils } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: { Context } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: strings :: { Strings } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: introspection :: ierc165 :: { IERC165 } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: introspection :: erc165 :: { ERC165 } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: draft_ierc6093 :: { IERC721Errors } ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: introspection :: ierc165 :: * ;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ERC721 {
    pub name: Value,
    pub symbol: Value,
    pub owners: Value,
    pub balances: Value,
    pub token_approvals: Value,
    pub operator_approvals: Value,
}
impl ERC721 {
    pub fn new() -> Self {
        Self {
            name: Value::String(String::new()),
            symbol: Value::String(String::new()),
            owners: mapping::value_mapping_default(),
            balances: mapping::value_mapping_default(),
            token_approvals: mapping::value_mapping_default(),
            operator_approvals: mapping::value_mapping_default(),
        }
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut name_: Value,
        mut symbol_: Value,
    ) -> EngineResult<()> {
        {
            self.name = name_.clone();
            self.symbol = symbol_.clone();
        }
        Ok(())
    }
    pub fn supports_interface_42235(
        &mut self,
        ctx: &mut ExecCtx,
        mut interfaceId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(Value::Bool(
                (Value::Bool(
                    (comparison::eq(&interfaceId.clone(), &{
                        let mut __val = [0u8; 32];
                        __val[0] = 128u8;
                        __val[1] = 172u8;
                        __val[2] = 88u8;
                        __val[3] = 205u8;
                        Value::FixedBytes {
                            size: 4,
                            val: __val,
                        }
                    }))
                    .is_true()
                        || (comparison::eq(&interfaceId.clone(), &{
                            let mut __val = [0u8; 32];
                            __val[0] = 91u8;
                            __val[1] = 94u8;
                            __val[2] = 19u8;
                            __val[3] = 159u8;
                            Value::FixedBytes {
                                size: 4,
                                val: __val,
                            }
                        }))
                        .is_true(),
                ))
                .is_true()
                    || (self.__ERC165_supports_interface_44907(ctx, interfaceId.clone())?)
                        .is_true(),
            ));
        }
    }
    pub fn balance_of_42263(&mut self, ctx: &mut ExecCtx, mut owner: Value) -> EngineResult<Value> {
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
                    "ERC721InvalidOwner",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            return Ok(mapping::value_mapping_get(
                &self.balances.clone(),
                &owner.clone(),
            ));
        }
    }
    pub fn owner_of_42276(&mut self, ctx: &mut ExecCtx, mut tokenId: Value) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = tokenId.clone();
                self._require_owned_43090(ctx, __arg_0)?
            });
        }
    }
    pub fn name_42285(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.name.clone());
        }
    }
    pub fn symbol_42294(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.symbol.clone());
        }
    }
    pub fn token_uri_42330(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = tokenId.clone();
                self._require_owned_43090(ctx, __arg_0)?
            };
            let mut baseURI: Value = { self._base_uri_42339(ctx)? };
            return Ok(
                if (comparison::gt(
                    &match &baseURI.clone() {
                        Value::Array(a) => Value::uint(256, U256::from(a.len())),
                        Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                        Value::String(s) => Value::uint(256, U256::from(s.len())),
                        _ => Value::uint(256, U256::ZERO),
                    },
                    &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    false,
                ))
                .is_true()
                {
                    {
                        let mut __result = Vec::new();
                        __result.extend_from_slice(&(baseURI.clone()).to_bytes());
                        __result.extend_from_slice(
                            &({
                                let __arg_0 = tokenId.clone();
                                Strings::to_string_43596(ctx, __arg_0)?
                            })
                            .to_bytes(),
                        );
                        Value::Bytes(__result)
                    }
                } else {
                    Value::String("".to_string())
                },
            );
        }
    }
    pub fn _base_uri_42339(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(Value::String("".to_string()));
        }
    }
    pub fn approve_42355(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = { self._msg_sender_43343(ctx)? };
                self._approve_42958(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn get_approved_42372(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = tokenId.clone();
                self._require_owned_43090(ctx, __arg_0)?
            };
            return Ok({
                let __arg_0 = tokenId.clone();
                self._get_approved_42525(ctx, __arg_0)?
            });
        }
    }
    pub fn set_approval_for_all_42388(
        &mut self,
        ctx: &mut ExecCtx,
        mut operator: Value,
        mut approved: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = { self._msg_sender_43343(ctx)? };
                let __arg_1 = operator.clone();
                let __arg_2 = approved.clone();
                self._set_approval_for_all_43061(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn is_approved_for_all_42405(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut operator: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(mapping::value_mapping_get(
                &mapping::value_mapping_get(&self.operator_approvals.clone(), &owner.clone()),
                &operator.clone(),
            ));
        }
    }
    pub fn transfer_from_42451(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &to.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721InvalidReceiver",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            let mut previousOwner: Value = {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = { self._msg_sender_43343(ctx)? };
                self._update_42704(ctx, __arg_0, __arg_1, __arg_2)?
            };
            if (comparison::ne(&previousOwner.clone(), &from.clone())).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC721IncorrectOwner",
                    &[from.clone(), tokenId.clone(), previousOwner.clone()],
                ));
            }
        }
        Ok(())
    }
    pub fn safe_transfer_from_42469(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = tokenId.clone();
                let __arg_3 = Value::String("".to_string());
                self.safe_transfer_from_42499(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn safe_transfer_from_42499(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = tokenId.clone();
                self.transfer_from_42451(ctx, __arg_0, __arg_1, __arg_2)?
            };
            {
                let __arg_0 = { self._msg_sender_43343(ctx)? };
                let __arg_1 = from.clone();
                let __arg_2 = to.clone();
                let __arg_3 = tokenId.clone();
                let __arg_4 = data.clone();
                ERC721Utils::check_on_erc721_received_43330(
                    ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4,
                )?
            };
        }
        Ok(())
    }
    pub fn _owner_of_42512(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(mapping::value_mapping_get(
                &self.owners.clone(),
                &tokenId.clone(),
            ));
        }
    }
    pub fn _get_approved_42525(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(mapping::value_mapping_get(
                &self.token_approvals.clone(),
                &tokenId.clone(),
            ));
        }
    }
    pub fn _is_authorized_42561(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(Value::Bool(
                (comparison::ne(
                    &spender.clone(),
                    &cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?,
                ))
                .is_true()
                    && (Value::Bool(
                        (Value::Bool(
                            (comparison::eq(&owner.clone(), &spender.clone())).is_true()
                                || ({
                                    let __arg_0 = owner.clone();
                                    let __arg_1 = spender.clone();
                                    self.is_approved_for_all_42405(ctx, __arg_0, __arg_1)?
                                })
                                .is_true(),
                        ))
                        .is_true()
                            || (comparison::eq(
                                &{
                                    let __arg_0 = tokenId.clone();
                                    self._get_approved_42525(ctx, __arg_0)?
                                },
                                &spender.clone(),
                            ))
                            .is_true(),
                    ))
                    .is_true(),
            ));
        }
    }
    pub fn _check_authorized_42598(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (Value::Bool(
                !({
                    let __arg_0 = owner.clone();
                    let __arg_1 = spender.clone();
                    let __arg_2 = tokenId.clone();
                    self._is_authorized_42561(ctx, __arg_0, __arg_1, __arg_2)?
                })
                .is_true(),
            ))
            .is_true()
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
                        "ERC721NonexistentToken",
                        &[tokenId.clone()],
                    ));
                } else {
                    return Err(abi::encode_custom_error(
                        "ERC721InsufficientApproval",
                        &[spender.clone(), tokenId.clone()],
                    ));
                }
            }
        }
        Ok(())
    }
    pub fn _increase_balance_42614(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __saved_arith = ctx.arith_mode;
                ctx.arith_mode = ArithMode::Unchecked;
                {
                    let __val = {
                        let __rhs = value.clone();
                        arithmetic::add(
                            ctx,
                            &mapping::value_mapping_get(&self.balances.clone(), &account.clone()),
                            &__rhs,
                            256u16,
                            false,
                        )?
                    };
                    mapping::value_mapping_set(&mut self.balances, &account.clone(), __val.clone());
                };
                ctx.arith_mode = __saved_arith;
            }
        }
        Ok(())
    }
    pub fn _update_42704(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
        mut auth: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut from: Value = {
                let __arg_0 = tokenId.clone();
                self._owner_of_42512(ctx, __arg_0)?
            };
            if (comparison::ne(
                &auth.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                {
                    let __arg_0 = from.clone();
                    let __arg_1 = auth.clone();
                    let __arg_2 = tokenId.clone();
                    self._check_authorized_42598(ctx, __arg_0, __arg_1, __arg_2)?
                };
            }
            if (comparison::ne(
                &from.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                {
                    let __arg_0 = cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?;
                    let __arg_1 = tokenId.clone();
                    let __arg_2 = cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?;
                    let __arg_3 = Value::Bool(false);
                    self._approve_43024(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                };
                {
                    let __saved_arith = ctx.arith_mode;
                    ctx.arith_mode = ArithMode::Unchecked;
                    {
                        let __val = {
                            let __rhs = Value::uint(
                                256u16,
                                U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                            );
                            arithmetic::sub(
                                ctx,
                                &mapping::value_mapping_get(&self.balances.clone(), &from.clone()),
                                &__rhs,
                                256u16,
                                false,
                            )?
                        };
                        mapping::value_mapping_set(
                            &mut self.balances,
                            &from.clone(),
                            __val.clone(),
                        );
                    };
                    ctx.arith_mode = __saved_arith;
                }
            }
            if (comparison::ne(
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
                    {
                        let __val = {
                            let __rhs = Value::uint(
                                256u16,
                                U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                            );
                            arithmetic::add(
                                ctx,
                                &mapping::value_mapping_get(&self.balances.clone(), &to.clone()),
                                &__rhs,
                                256u16,
                                false,
                            )?
                        };
                        mapping::value_mapping_set(&mut self.balances, &to.clone(), __val.clone());
                    };
                    ctx.arith_mode = __saved_arith;
                }
            }
            {
                let __val = to.clone();
                mapping::value_mapping_set(&mut self.owners, &tokenId.clone(), __val.clone());
            };
            self.emit_transfer_43107(ctx, &from.clone(), &to.clone(), &tokenId.clone());
            return Ok(from.clone());
        }
    }
    pub fn _mint_42754(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &to.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721InvalidReceiver",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            let mut previousOwner: Value = {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?;
                self._update_42704(ctx, __arg_0, __arg_1, __arg_2)?
            };
            if (comparison::ne(
                &previousOwner.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721InvalidSender",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
        }
        Ok(())
    }
    pub fn _safe_mint_42769(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = Value::String("".to_string());
                self._safe_mint_42799(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _safe_mint_42799(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                self._mint_42754(ctx, __arg_0, __arg_1)?
            };
            {
                let __arg_0 = { self._msg_sender_43343(ctx)? };
                let __arg_1 = cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?;
                let __arg_2 = to.clone();
                let __arg_3 = tokenId.clone();
                let __arg_4 = data.clone();
                ERC721Utils::check_on_erc721_received_43330(
                    ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4,
                )?
            };
        }
        Ok(())
    }
    pub fn _burn_42832(&mut self, ctx: &mut ExecCtx, mut tokenId: Value) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut previousOwner: Value = {
                let __arg_0 = cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?;
                let __arg_1 = tokenId.clone();
                let __arg_2 = cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?;
                self._update_42704(ctx, __arg_0, __arg_1, __arg_2)?
            };
            if (comparison::eq(
                &previousOwner.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721NonexistentToken",
                    &[tokenId.clone()],
                ));
            }
        }
        Ok(())
    }
    pub fn _transfer_42892(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &to.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721InvalidReceiver",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            let mut previousOwner: Value = {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?;
                self._update_42704(ctx, __arg_0, __arg_1, __arg_2)?
            };
            if (comparison::eq(
                &previousOwner.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721NonexistentToken",
                    &[tokenId.clone()],
                ));
            } else {
                if (comparison::ne(&previousOwner.clone(), &from.clone())).is_true() {
                    return Err(abi::encode_custom_error(
                        "ERC721IncorrectOwner",
                        &[from.clone(), tokenId.clone(), previousOwner.clone()],
                    ));
                }
            }
        }
        Ok(())
    }
    pub fn _safe_transfer_42910(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = tokenId.clone();
                let __arg_3 = Value::String("".to_string());
                self._safe_transfer_42940(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn _safe_transfer_42940(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = tokenId.clone();
                self._transfer_42892(ctx, __arg_0, __arg_1, __arg_2)?
            };
            {
                let __arg_0 = { self._msg_sender_43343(ctx)? };
                let __arg_1 = from.clone();
                let __arg_2 = to.clone();
                let __arg_3 = tokenId.clone();
                let __arg_4 = data.clone();
                ERC721Utils::check_on_erc721_received_43330(
                    ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4,
                )?
            };
        }
        Ok(())
    }
    pub fn _approve_42958(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
        mut auth: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = to.clone();
                let __arg_1 = tokenId.clone();
                let __arg_2 = auth.clone();
                let __arg_3 = Value::Bool(true);
                self._approve_43024(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn _approve_43024(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
        mut auth: Value,
        mut emitEvent: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (Value::Bool(
                (emitEvent.clone()).is_true()
                    || (comparison::ne(
                        &auth.clone(),
                        &cast::uint_to_address(
                            &(Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            )),
                        )?,
                    ))
                    .is_true(),
            ))
            .is_true()
            {
                let mut owner: Value = {
                    let __arg_0 = tokenId.clone();
                    self._require_owned_43090(ctx, __arg_0)?
                };
                if (Value::Bool(
                    (Value::Bool(
                        (comparison::ne(
                            &auth.clone(),
                            &cast::uint_to_address(
                                &(Value::uint(
                                    256u16,
                                    U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                )),
                            )?,
                        ))
                        .is_true()
                            && (comparison::ne(&owner.clone(), &auth.clone())).is_true(),
                    ))
                    .is_true()
                        && (Value::Bool(
                            !({
                                let __arg_0 = owner.clone();
                                let __arg_1 = auth.clone();
                                self.is_approved_for_all_42405(ctx, __arg_0, __arg_1)?
                            })
                            .is_true(),
                        ))
                        .is_true(),
                ))
                .is_true()
                {
                    return Err(abi::encode_custom_error(
                        "ERC721InvalidApprover",
                        &[auth.clone()],
                    ));
                }
                if (emitEvent.clone()).is_true() {
                    self.emit_approval_43116(ctx, &owner.clone(), &to.clone(), &tokenId.clone());
                }
            }
            {
                let __val = to.clone();
                mapping::value_mapping_set(
                    &mut self.token_approvals,
                    &tokenId.clone(),
                    __val.clone(),
                );
            };
        }
        Ok(())
    }
    pub fn _set_approval_for_all_43061(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut operator: Value,
        mut approved: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &operator.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721InvalidOperator",
                    &[operator.clone()],
                ));
            }
            {
                let __k0_25 = owner.clone();
                let __k1_26 = operator.clone();
                let mut __t0_27 =
                    mapping::value_mapping_get(&self.operator_approvals.clone(), &__k0_25);
                let __val = approved.clone();
                mapping::value_mapping_set(&mut __t0_27, &__k1_26, __val.clone());
                mapping::value_mapping_set(&mut self.operator_approvals, &__k0_25, __t0_27);
            };
            self.emit_approval_for_all_43125(
                ctx,
                &owner.clone(),
                &operator.clone(),
                &approved.clone(),
            );
        }
        Ok(())
    }
    pub fn _require_owned_43090(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut owner: Value = {
                let __arg_0 = tokenId.clone();
                self._owner_of_42512(ctx, __arg_0)?
            };
            if (comparison::eq(
                &owner.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC721NonexistentToken",
                    &[tokenId.clone()],
                ));
            }
            return Ok(owner.clone());
        }
    }
    pub fn __IERC721Metadata_name_43239(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "name")));
    }
    pub fn __IERC721Metadata_symbol_43245(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "symbol")));
    }
    pub fn __IERC721Metadata_token_uri_43253(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "tokenURI")));
    }
    pub fn __IERC721_balance_of_43133(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let mut balance = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "balanceOf")));
        Ok(balance)
    }
    pub fn __IERC721_owner_of_43141(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        let mut owner = Value::Address(Address::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "ownerOf")));
        Ok(owner)
    }
    pub fn __IERC721_safe_transfer_from_43153(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "safeTransferFrom"
        )));
        Ok(())
    }
    pub fn __IERC721_safe_transfer_from_43163(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "safeTransferFrom"
        )));
        Ok(())
    }
    pub fn __IERC721_transfer_from_43173(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFrom"
        )));
        Ok(())
    }
    pub fn __IERC721_approve_43181(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut tokenId: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "approve")));
        Ok(())
    }
    pub fn __IERC721_set_approval_for_all_43189(
        &mut self,
        ctx: &mut ExecCtx,
        mut operator: Value,
        mut approved: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setApprovalForAll"
        )));
        Ok(())
    }
    pub fn __IERC721_get_approved_43197(
        &mut self,
        ctx: &mut ExecCtx,
        mut tokenId: Value,
    ) -> EngineResult<Value> {
        let mut operator = Value::Address(Address::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "getApproved")));
        Ok(operator)
    }
    pub fn __IERC721_is_approved_for_all_43207(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut operator: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "isApprovedForAll"
        )));
    }
    pub fn __ERC165_supports_interface_44907(
        &mut self,
        ctx: &mut ExecCtx,
        mut interfaceId: Value,
    ) -> EngineResult<Value> {
        {
            return Ok(comparison::eq(&interfaceId.clone(), &{
                let mut __val = [0u8; 32];
                __val[0] = 1u8;
                __val[1] = 255u8;
                __val[2] = 201u8;
                __val[3] = 167u8;
                Value::FixedBytes {
                    size: 4,
                    val: __val,
                }
            }));
        }
    }
    pub fn __IERC165_supports_interface_44919(
        &mut self,
        ctx: &mut ExecCtx,
        mut interfaceId: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "supportsInterface"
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
    pub fn ERROR_ERC721INVALIDOWNER() -> [u8; 4] {
        abi::function_selector("ERC721InvalidOwner(address)")
    }
    pub fn ERROR_ERC721NONEXISTENTTOKEN() -> [u8; 4] {
        abi::function_selector("ERC721NonexistentToken(uint256)")
    }
    pub fn ERROR_ERC721INCORRECTOWNER() -> [u8; 4] {
        abi::function_selector("ERC721IncorrectOwner(address,uint256,address)")
    }
    pub fn ERROR_ERC721INVALIDSENDER() -> [u8; 4] {
        abi::function_selector("ERC721InvalidSender(address)")
    }
    pub fn ERROR_ERC721INVALIDRECEIVER() -> [u8; 4] {
        abi::function_selector("ERC721InvalidReceiver(address)")
    }
    pub fn ERROR_ERC721INSUFFICIENTAPPROVAL() -> [u8; 4] {
        abi::function_selector("ERC721InsufficientApproval(address,uint256)")
    }
    pub fn ERROR_ERC721INVALIDAPPROVER() -> [u8; 4] {
        abi::function_selector("ERC721InvalidApprover(address)")
    }
    pub fn ERROR_ERC721INVALIDOPERATOR() -> [u8; 4] {
        abi::function_selector("ERC721InvalidOperator(address)")
    }
    pub fn emit_transfer_43107(
        &self,
        ctx: &mut ExecCtx,
        from: &Value,
        to: &Value,
        tokenId: &Value,
    ) {
        events::emit_event(
            ctx,
            "Transfer",
            "",
            &[
                ("from", from.clone()),
                ("to", to.clone()),
                ("tokenId", tokenId.clone()),
            ],
            &[],
        );
    }
    pub fn emit_approval_43116(
        &self,
        ctx: &mut ExecCtx,
        owner: &Value,
        approved: &Value,
        tokenId: &Value,
    ) {
        events::emit_event(
            ctx,
            "Approval",
            "",
            &[
                ("owner", owner.clone()),
                ("approved", approved.clone()),
                ("tokenId", tokenId.clone()),
            ],
            &[],
        );
    }
    pub fn emit_approval_for_all_43125(
        &self,
        ctx: &mut ExecCtx,
        owner: &Value,
        operator: &Value,
        approved: &Value,
    ) {
        events::emit_event(
            ctx,
            "ApprovalForAll",
            "",
            &[("owner", owner.clone()), ("operator", operator.clone())],
            &[("approved", approved.clone())],
        );
    }
}
