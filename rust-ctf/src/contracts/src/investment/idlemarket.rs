use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: erc4626 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: access :: ownable :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: reentrancyguard :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: math :: math :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: erc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: src :: interfaces :: iidlemarket :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: ierc4626 :: * ; use crate :: contracts :: src :: interfaces :: iinvestmentvaultfactory :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: utils :: safeerc20 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: draft_ierc6093 :: * ;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IdleMarket {
    pub __ERC20__balances: Value,
    pub __ERC20__allowances: Value,
    pub __ERC20__total_supply: Value,
    pub __ERC20__name: Value,
    pub __ERC20__symbol: Value,
    pub __ERC4626__asset: Value,
    pub __ERC4626__underlying_decimals: Value,
    pub __Ownable__owner: Value,
    pub __ReentrancyGuard__status: Value,
    pub total_assets_internal: Value,
    pub flashloan_fee: Value,
    pub factory: Value,
}
impl IdleMarket {
    pub fn new() -> Self {
        Self {
            __ERC20__balances: mapping::value_mapping_default(),
            __ERC20__allowances: mapping::value_mapping_default(),
            __ERC20__total_supply: Value::uint(256u16, U256::ZERO),
            __ERC20__name: Value::String(String::new()),
            __ERC20__symbol: Value::String(String::new()),
            __ERC4626__asset: Value::Default,
            __ERC4626__underlying_decimals: Value::uint(8u16, U256::ZERO),
            __Ownable__owner: Value::Address(Address::ZERO),
            __ReentrancyGuard__status: Value::uint(256u16, U256::ZERO),
            total_assets_internal: Value::uint(256u16, U256::ZERO),
            flashloan_fee: Value::uint(256u16, U256::ZERO),
            factory: Value::Default,
        }
    }
    pub fn NOT_ENTERED() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::uint(
                256u16,
                U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn ENTERED() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::uint(
                256u16,
                U256::from_str_radix("2", 10).unwrap_or(U256::ZERO),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn _is_authorized_protocol_54245(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(comparison::eq(
                &cast::uint_to_address(
                    &({
                        let __target = (self.factory.clone()).to_address();
                        let __calldata = abi::abi_encode_with_selector(
                            abi::function_selector("protocolToAsset(address)"),
                            &[account.clone()],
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
                                vec![abi::parse_abi_type("address")
                                    .unwrap_or(abi::AbiType::Uint(256))];
                            let __vals = abi::abi_decode(&__result.return_data, &__types)
                                .unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    }),
                )?,
                &{ self.asset_41132(ctx)? },
            ));
        }
    }
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut _owner: Value,
        mut _factory: Value,
        mut _asset: Value,
        mut _name: Value,
        mut _symbol: Value,
    ) -> EngineResult<()> {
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
                let __tup_36 = {
                    let __arg_0 = asset_.clone();
                    self.__ERC4626__try_get_asset_decimals_41105(ctx, __arg_0)?
                };
                let mut success = __tup_36.tuple_get(0usize);
                let mut assetDecimals = __tup_36.tuple_get(1usize);
                self.__ERC4626__underlying_decimals = if (success.clone()).is_true() {
                    assetDecimals.clone()
                } else {
                    Value::uint(256u16, U256::from_str_radix("18", 10).unwrap_or(U256::ZERO))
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
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?,
                ))
                .is_true()
                {
                    return Err(abi::encode_custom_error(
                        "OwnableInvalidOwner",
                        &[cast::uint_to_address(
                            &(Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            )),
                        )?],
                    ));
                }
                {
                    let __arg_0 = initialOwner.clone();
                    self._transfer_ownership_39959(ctx, __arg_0)?
                };
            }
        }
        {
            {
                self.__ReentrancyGuard__status = ReentrancyGuard::NOT_ENTERED();
            }
        }
        {
            if !(comparison::ne(
                &_factory.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("Factory address zero".to_string()).to_string_val(),
                ));
            };
            self.factory = _factory.clone();
            self.total_assets_internal = {
                let __target = (_asset.clone()).to_address();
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
        }
        Ok(())
    }
    pub fn total_assets_54323(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.total_assets_internal.clone());
        }
    }
    pub fn set_flashloan_fee_54336(
        &mut self,
        ctx: &mut ExecCtx,
        mut _fee: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                {
                    self._check_owner_39897(ctx)?
                };
                {
                    self.flashloan_fee = _fee.clone();
                }
            }
        }
        Ok(())
    }
    pub fn max_deposit_54359(
        &mut self,
        ctx: &mut ExecCtx,
        mut depositor: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (Value::Bool(
                !({
                    let __arg_0 = depositor.clone();
                    self._is_authorized_protocol_54245(ctx, __arg_0)?
                })
                .is_true(),
            ))
            .is_true()
            {
                return Ok(Value::uint(
                    256u16,
                    U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                ));
            }
            return Ok(self.__ERC4626_max_deposit_41197(ctx, depositor.clone())?);
        }
    }
    pub fn max_mint_54382(
        &mut self,
        ctx: &mut ExecCtx,
        mut depositor: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (Value::Bool(
                !({
                    let __arg_0 = depositor.clone();
                    self._is_authorized_protocol_54245(ctx, __arg_0)?
                })
                .is_true(),
            ))
            .is_true()
            {
                return Ok(Value::uint(
                    256u16,
                    U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                ));
            }
            return Ok(self.__ERC4626_max_mint_41212(ctx, depositor.clone())?);
        }
    }
    pub fn deposit_54413(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let mut shares = Value::uint(256u16, U256::ZERO);
        {
            let account: Value = ctx.msg_sender();
            {
                if !({
                    let __arg_0 = account.clone();
                    self._is_authorized_protocol_54245(ctx, __arg_0)?
                })
                .is_true()
                {
                    return Err(Revert::error(
                        Value::String("Not authorized".to_string()).to_string_val(),
                    ));
                };
                {
                    {
                        {
                            self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                        };
                        #[allow(unreachable_code)]
                        let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                            {
                                shares = self.__ERC4626_deposit_41351(
                                    ctx,
                                    assets.clone(),
                                    receiver.clone(),
                                )?;
                                self.total_assets_internal = {
                                    let __rhs = assets.clone();
                                    arithmetic::add(
                                        ctx,
                                        &self.total_assets_internal.clone(),
                                        &__rhs,
                                        256u16,
                                        false,
                                    )?
                                };
                            }
                            None
                        };
                        {
                            self.__ReentrancyGuard__non_reentrant_after_43470(ctx)?
                        };
                        if let Some(__rv) = __mod_result {
                            return __rv;
                        }
                    }
                }
            }
        }
        Ok(shares)
    }
    pub fn mint_54444(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let mut assets = Value::uint(256u16, U256::ZERO);
        {
            let account: Value = ctx.msg_sender();
            {
                if !({
                    let __arg_0 = account.clone();
                    self._is_authorized_protocol_54245(ctx, __arg_0)?
                })
                .is_true()
                {
                    return Err(Revert::error(
                        Value::String("Not authorized".to_string()).to_string_val(),
                    ));
                };
                {
                    {
                        {
                            self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                        };
                        #[allow(unreachable_code)]
                        let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                            {
                                assets = self.__ERC4626_mint_41395(
                                    ctx,
                                    shares.clone(),
                                    receiver.clone(),
                                )?;
                                self.total_assets_internal = {
                                    let __rhs = assets.clone();
                                    arithmetic::add(
                                        ctx,
                                        &self.total_assets_internal.clone(),
                                        &__rhs,
                                        256u16,
                                        false,
                                    )?
                                };
                            }
                            None
                        };
                        {
                            self.__ReentrancyGuard__non_reentrant_after_43470(ctx)?
                        };
                        if let Some(__rv) = __mod_result {
                            return __rv;
                        }
                    }
                }
            }
        }
        Ok(assets)
    }
    pub fn withdraw_54481(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let mut shares = Value::uint(256u16, U256::ZERO);
        {
            let account: Value = ctx.msg_sender();
            {
                if !({
                    let __arg_0 = account.clone();
                    self._is_authorized_protocol_54245(ctx, __arg_0)?
                })
                .is_true()
                {
                    return Err(Revert::error(
                        Value::String("Not authorized".to_string()).to_string_val(),
                    ));
                };
                {
                    {
                        {
                            self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                        };
                        #[allow(unreachable_code)]
                        let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                            {
                                shares = self.__ERC4626_withdraw_41442(
                                    ctx,
                                    assets.clone(),
                                    receiver.clone(),
                                    owner.clone(),
                                )?;
                                self.total_assets_internal = {
                                    let __arg_0 = self.total_assets_internal.clone();
                                    let __arg_1 = assets.clone();
                                    self._zero_floor_sub_54648(ctx, __arg_0, __arg_1)?
                                };
                            }
                            None
                        };
                        {
                            self.__ReentrancyGuard__non_reentrant_after_43470(ctx)?
                        };
                        if let Some(__rv) = __mod_result {
                            return __rv;
                        }
                    }
                }
            }
        }
        Ok(shares)
    }
    pub fn redeem_54518(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let mut assets = Value::uint(256u16, U256::ZERO);
        {
            let account: Value = ctx.msg_sender();
            {
                if !({
                    let __arg_0 = account.clone();
                    self._is_authorized_protocol_54245(ctx, __arg_0)?
                })
                .is_true()
                {
                    return Err(Revert::error(
                        Value::String("Not authorized".to_string()).to_string_val(),
                    ));
                };
                {
                    {
                        {
                            self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                        };
                        #[allow(unreachable_code)]
                        let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                            {
                                assets = self.__ERC4626_redeem_41489(
                                    ctx,
                                    shares.clone(),
                                    receiver.clone(),
                                    owner.clone(),
                                )?;
                                self.total_assets_internal = {
                                    let __arg_0 = self.total_assets_internal.clone();
                                    let __arg_1 = assets.clone();
                                    self._zero_floor_sub_54648(ctx, __arg_0, __arg_1)?
                                };
                            }
                            None
                        };
                        {
                            self.__ReentrancyGuard__non_reentrant_after_43470(ctx)?
                        };
                        if let Some(__rv) = __mod_result {
                            return __rv;
                        }
                    }
                }
            }
        }
        Ok(assets)
    }
    pub fn flashloan_54629(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
        mut receiver: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let mut __mem = sol_sym_engine::memory::Memory::new();
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        let mut initialBalance: Value = {
                            let __target = ({ self.asset_41132(ctx)? }).to_address();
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
                                let __vals = abi::abi_decode(&__result.return_data, &__types)
                                    .unwrap_or_default();
                                __vals.into_iter().next().unwrap_or(Value::Default)
                            }
                        };
                        if !(comparison::ge(&initialBalance.clone(), &amount.clone(), false))
                            .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Not enough liquidity".to_string()).to_string_val(),
                            ));
                        };
                        {
                            let __target = ({ self.asset_41132(ctx)? }).to_address();
                            let __calldata = abi::abi_encode_with_selector(
                                abi::function_selector("transfer(address,uint256)"),
                                &[receiver.clone(), amount.clone()],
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
                                    vec![abi::parse_abi_type("bool")
                                        .unwrap_or(abi::AbiType::Uint(256))];
                                let __vals = abi::abi_decode(&__result.return_data, &__types)
                                    .unwrap_or_default();
                                __vals.into_iter().next().unwrap_or(Value::Default)
                            }
                        };
                        let __tup_37 = {
                            let __target = (receiver.clone()).to_address();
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
                        let mut success = __tup_37.tuple_get(0usize);
                        let mut returnData = __tup_37.tuple_get(1usize);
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
                                        "IdleMarket -Flashloan callback failed with no reason"
                                            .to_string(),
                                    )
                                    .to_string_val(),
                                ));
                            }
                        }
                        let mut feeAmount: Value = {
                            let __l = {
                                let __l = {
                                    let __l = amount.clone();
                                    let __r = self.flashloan_fee.clone();
                                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                                };
                                let __r = Value::uint(
                                    256u16,
                                    U256::from_str_radix("10000", 10).unwrap_or(U256::ZERO),
                                );
                                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                            };
                            let __r = Value::uint(
                                256u16,
                                U256::from_str_radix("1", 10).unwrap_or(U256::ZERO),
                            );
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        };
                        let mut finalBalance: Value = {
                            let __target = ({ self.asset_41132(ctx)? }).to_address();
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
                                let __vals = abi::abi_decode(&__result.return_data, &__types)
                                    .unwrap_or_default();
                                __vals.into_iter().next().unwrap_or(Value::Default)
                            }
                        };
                        if !(comparison::ge(
                            &finalBalance.clone(),
                            &{
                                let __l = initialBalance.clone();
                                let __r = feeAmount.clone();
                                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                            },
                            false,
                        ))
                        .is_true()
                        {
                            return Err(Revert::error(
                                Value::String("Flashloan not repaid with fee".to_string())
                                    .to_string_val(),
                            ));
                        };
                        self.total_assets_internal = {
                            let __rhs = feeAmount.clone();
                            arithmetic::add(
                                ctx,
                                &self.total_assets_internal.clone(),
                                &__rhs,
                                256u16,
                                false,
                            )?
                        };
                        self.emit_flashloan_executed_62337(
                            ctx,
                            &ctx.msg_sender(),
                            &amount.clone(),
                            &feeAmount.clone(),
                        );
                    }
                    None
                };
                {
                    self.__ReentrancyGuard__non_reentrant_after_43470(ctx)?
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(())
    }
    pub fn _zero_floor_sub_54648(
        &mut self,
        ctx: &mut ExecCtx,
        mut a: Value,
        mut b: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(
                if (comparison::gt(&a.clone(), &b.clone(), false)).is_true() {
                    {
                        let __l = a.clone();
                        let __r = b.clone();
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    }
                } else {
                    Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))
                },
            );
        }
    }
    pub fn flashloan_fee_62309(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_flashloan_fee());
    }
    pub fn factory_62315(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_factory());
    }
    pub fn __IIdleMarket_set_flashloan_fee_62320(
        &mut self,
        ctx: &mut ExecCtx,
        mut _fee: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setFlashloanFee"
        )));
        Ok(())
    }
    pub fn __IIdleMarket_flashloan_62329(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
        mut receiver: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "flashloan")));
        Ok(())
    }
    pub fn __ReentrancyGuard__non_reentrant_before_43462(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<()> {
        {
            if (comparison::eq(
                &self.__ReentrancyGuard__status.clone(),
                &ReentrancyGuard::ENTERED(),
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ReentrancyGuardReentrantCall",
                    &[],
                ));
            }
            self.__ReentrancyGuard__status = ReentrancyGuard::ENTERED();
        }
        Ok(())
    }
    pub fn __ReentrancyGuard__non_reentrant_after_43470(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<()> {
        {
            self.__ReentrancyGuard__status = ReentrancyGuard::NOT_ENTERED();
        }
        Ok(())
    }
    pub fn _reentrancy_guard_entered_43481(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(comparison::eq(
                &self.__ReentrancyGuard__status.clone(),
                &ReentrancyGuard::ENTERED(),
            ));
        }
    }
    pub fn owner_39880(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.__Ownable__owner.clone());
        }
    }
    pub fn _check_owner_39897(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::ne(&{ self.owner_39880(ctx)? }, &{
                self._msg_sender_43343(ctx)?
            }))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "OwnableUnauthorizedAccount",
                    &[{ self._msg_sender_43343(ctx)? }],
                ));
            }
        }
        Ok(())
    }
    pub fn renounce_ownership_39911(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                {
                    self._check_owner_39897(ctx)?
                };
                {
                    {
                        let __arg_0 = cast::uint_to_address(
                            &(Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            )),
                        )?;
                        self._transfer_ownership_39959(ctx, __arg_0)?
                    };
                }
            }
        }
        Ok(())
    }
    pub fn transfer_ownership_39939(
        &mut self,
        ctx: &mut ExecCtx,
        mut newOwner: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                {
                    self._check_owner_39897(ctx)?
                };
                {
                    if (comparison::eq(
                        &newOwner.clone(),
                        &cast::uint_to_address(
                            &(Value::uint(
                                256u16,
                                U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                            )),
                        )?,
                    ))
                    .is_true()
                    {
                        return Err(abi::encode_custom_error(
                            "OwnableInvalidOwner",
                            &[cast::uint_to_address(
                                &(Value::uint(
                                    256u16,
                                    U256::from_str_radix("0", 10).unwrap_or(U256::ZERO),
                                )),
                            )?],
                        ));
                    }
                    {
                        let __arg_0 = newOwner.clone();
                        self._transfer_ownership_39959(ctx, __arg_0)?
                    };
                }
            }
        }
        Ok(())
    }
    pub fn _transfer_ownership_39959(
        &mut self,
        ctx: &mut ExecCtx,
        mut newOwner: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut oldOwner: Value = self.__Ownable__owner.clone();
            self.__Ownable__owner = newOwner.clone();
            self.emit_ownership_transferred_39837(ctx, &oldOwner.clone(), &newOwner.clone());
        }
        Ok(())
    }
    pub fn __ERC4626__try_get_asset_decimals_41105(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset_: Value,
    ) -> EngineResult<Value> {
        let mut ok = Value::Bool(false);
        let mut assetDecimals = Value::uint(8u16, U256::ZERO);
        {
            let __tup_38 = {
                let __target = (cast::uint_to_address(&(asset_.clone()))?).to_address();
                let __calldata = ({
                    let __sel = abi::function_selector("decimals()");
                    let __args = Value::Tuple(vec![]);
                    let __spread = match &__args {
                        Value::Tuple(v) => v.clone(),
                        other => vec![other.clone()],
                    };
                    Value::Bytes(abi::abi_encode_with_selector(__sel, &__spread))
                })
                .to_bytes();
                let __result = calls::external_call(
                    ctx,
                    calls::CallKind::StaticCall,
                    __target,
                    U256::ZERO,
                    __calldata,
                )?;
                Value::Tuple(vec![
                    Value::Bool(__result.success),
                    Value::Bytes(__result.return_data),
                ])
            };
            let mut success = __tup_38.tuple_get(0usize);
            let mut encodedDecimals = __tup_38.tuple_get(1usize);
            if (Value::Bool(
                (success.clone()).is_true()
                    && (comparison::ge(
                        &match &encodedDecimals.clone() {
                            Value::Array(a) => Value::uint(256, U256::from(a.len())),
                            Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                            Value::String(s) => Value::uint(256, U256::from(s.len())),
                            _ => Value::uint(256, U256::ZERO),
                        },
                        &Value::uint(256u16, U256::from_str_radix("32", 10).unwrap_or(U256::ZERO)),
                        false,
                    ))
                    .is_true(),
            ))
            .is_true()
            {
                let mut returnedDecimals: Value = {
                    let __types: Vec<abi::AbiType> =
                        vec![abi::parse_abi_type("uint256").unwrap_or(abi::AbiType::Uint(256))];
                    let __values =
                        abi::abi_decode(&(encodedDecimals.clone()).to_bytes(), &__types)?;
                    if __values.len() == 1 {
                        __values.into_iter().next().unwrap()
                    } else if __values.is_empty() {
                        Value::Default
                    } else {
                        Value::Tuple(__values)
                    }
                };
                if (comparison::le(
                    &returnedDecimals.clone(),
                    &Value::uint(8u16, (U256::from(1u64) << 8u16) - U256::from(1u64)),
                    false,
                ))
                .is_true()
                {
                    return Ok(Value::Tuple(vec![
                        Value::Bool(true),
                        cast::cast_uint(&(returnedDecimals.clone()), 8u16)?,
                    ]));
                }
            }
            return Ok(Value::Tuple(vec![
                Value::Bool(false),
                Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
            ]));
        }
        Ok(Value::Tuple(vec![ok, assetDecimals]))
    }
    pub fn decimals_41120(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __l = self.__ERC4626__underlying_decimals.clone();
                let __r = { self._decimals_offset_41643(ctx)? };
                arithmetic::add(ctx, &__l, &__r, 8u16, false)?
            });
        }
    }
    pub fn asset_41132(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(cast::uint_to_address(&(self.__ERC4626__asset.clone()))?);
        }
    }
    pub fn __ERC4626_total_assets_41150(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        {
            return Ok({
                let __target = ({ self.asset_41132(ctx)? }).to_address();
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
    pub fn convert_to_shares_41166(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = assets.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_shares_41517(ctx, __arg_0, __arg_1)?
            });
        }
    }
    pub fn convert_to_assets_41182(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = shares.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_assets_41545(ctx, __arg_0, __arg_1)?
            });
        }
    }
    pub fn __ERC4626_max_deposit_41197(
        &mut self,
        ctx: &mut ExecCtx,
        mut _param_41185: Value,
    ) -> EngineResult<Value> {
        {
            return Ok(Value::uint(256, U256::MAX));
        }
    }
    pub fn __ERC4626_max_mint_41212(
        &mut self,
        ctx: &mut ExecCtx,
        mut _param_41200: Value,
    ) -> EngineResult<Value> {
        {
            return Ok(Value::uint(256, U256::MAX));
        }
    }
    pub fn max_withdraw_41230(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = {
                    let __arg_0 = owner.clone();
                    self.balance_of_40458(ctx, __arg_0)?
                };
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_assets_41545(ctx, __arg_0, __arg_1)?
            });
        }
    }
    pub fn max_redeem_41243(&mut self, ctx: &mut ExecCtx, mut owner: Value) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = owner.clone();
                self.balance_of_40458(ctx, __arg_0)?
            });
        }
    }
    pub fn preview_deposit_41259(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = assets.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_shares_41517(ctx, __arg_0, __arg_1)?
            });
        }
    }
    pub fn preview_mint_41275(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = shares.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Ceil);
                self._convert_to_assets_41545(ctx, __arg_0, __arg_1)?
            });
        }
    }
    pub fn preview_withdraw_41291(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = assets.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Ceil);
                self._convert_to_shares_41517(ctx, __arg_0, __arg_1)?
            });
        }
    }
    pub fn preview_redeem_41307(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = shares.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_assets_41545(ctx, __arg_0, __arg_1)?
            });
        }
    }
    pub fn __ERC4626_deposit_41351(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        {
            let mut maxAssets: Value = {
                let __arg_0 = receiver.clone();
                self.max_deposit_54359(ctx, __arg_0)?
            };
            if (comparison::gt(&assets.clone(), &maxAssets.clone(), false)).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC4626ExceededMaxDeposit",
                    &[receiver.clone(), assets.clone(), maxAssets.clone()],
                ));
            }
            let mut shares: Value = {
                let __arg_0 = assets.clone();
                self.preview_deposit_41259(ctx, __arg_0)?
            };
            {
                let __arg_0 = { self._msg_sender_43343(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = assets.clone();
                let __arg_3 = shares.clone();
                self._deposit_41585(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
            return Ok(shares.clone());
        }
    }
    pub fn __ERC4626_mint_41395(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        {
            let mut maxShares: Value = {
                let __arg_0 = receiver.clone();
                self.max_mint_54382(ctx, __arg_0)?
            };
            if (comparison::gt(&shares.clone(), &maxShares.clone(), false)).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC4626ExceededMaxMint",
                    &[receiver.clone(), shares.clone(), maxShares.clone()],
                ));
            }
            let mut assets: Value = {
                let __arg_0 = shares.clone();
                self.preview_mint_41275(ctx, __arg_0)?
            };
            {
                let __arg_0 = { self._msg_sender_43343(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = assets.clone();
                let __arg_3 = shares.clone();
                self._deposit_41585(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
            return Ok(assets.clone());
        }
    }
    pub fn __ERC4626_withdraw_41442(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        {
            let mut maxAssets: Value = {
                let __arg_0 = owner.clone();
                self.max_withdraw_41230(ctx, __arg_0)?
            };
            if (comparison::gt(&assets.clone(), &maxAssets.clone(), false)).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC4626ExceededMaxWithdraw",
                    &[owner.clone(), assets.clone(), maxAssets.clone()],
                ));
            }
            let mut shares: Value = {
                let __arg_0 = assets.clone();
                self.preview_withdraw_41291(ctx, __arg_0)?
            };
            {
                let __arg_0 = { self._msg_sender_43343(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = owner.clone();
                let __arg_3 = assets.clone();
                let __arg_4 = shares.clone();
                self._withdraw_41635(ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4)?
            };
            return Ok(shares.clone());
        }
    }
    pub fn __ERC4626_redeem_41489(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        {
            let mut maxShares: Value = {
                let __arg_0 = owner.clone();
                self.max_redeem_41243(ctx, __arg_0)?
            };
            if (comparison::gt(&shares.clone(), &maxShares.clone(), false)).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC4626ExceededMaxRedeem",
                    &[owner.clone(), shares.clone(), maxShares.clone()],
                ));
            }
            let mut assets: Value = {
                let __arg_0 = shares.clone();
                self.preview_redeem_41307(ctx, __arg_0)?
            };
            {
                let __arg_0 = { self._msg_sender_43343(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = owner.clone();
                let __arg_3 = assets.clone();
                let __arg_4 = shares.clone();
                self._withdraw_41635(ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4)?
            };
            return Ok(assets.clone());
        }
    }
    pub fn _convert_to_shares_41517(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut rounding: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = assets.clone();
                let __arg_1 = {
                    let __l = { self.total_supply_40445(ctx)? };
                    let __r = {
                        let __l = Value::uint(
                            256u16,
                            U256::from_str_radix("10", 10).unwrap_or(U256::ZERO),
                        );
                        let __r = { self._decimals_offset_41643(ctx)? };
                        arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_2 = {
                    let __l = { self.total_assets_54323(ctx)? };
                    let __r =
                        Value::uint(256u16, U256::from_str_radix("1", 10).unwrap_or(U256::ZERO));
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_3 = rounding.clone();
                Math::mul_div_45484(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            });
        }
    }
    pub fn _convert_to_assets_41545(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut rounding: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok({
                let __arg_0 = shares.clone();
                let __arg_1 = {
                    let __l = { self.total_assets_54323(ctx)? };
                    let __r =
                        Value::uint(256u16, U256::from_str_radix("1", 10).unwrap_or(U256::ZERO));
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_2 = {
                    let __l = { self.total_supply_40445(ctx)? };
                    let __r = {
                        let __l = Value::uint(
                            256u16,
                            U256::from_str_radix("10", 10).unwrap_or(U256::ZERO),
                        );
                        let __r = { self._decimals_offset_41643(ctx)? };
                        arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_3 = rounding.clone();
                Math::mul_div_45484(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            });
        }
    }
    pub fn _deposit_41585(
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
        {
            {
                let __arg_0 = { self.asset_41132(ctx)? };
                let __arg_1 = caller.clone();
                let __arg_2 = cast::uint_to_address(&(Value::Address(ctx.this)))?;
                let __arg_3 = assets.clone();
                SafeERC20::safe_transfer_from_41742(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
            {
                let __arg_0 = receiver.clone();
                let __arg_1 = shares.clone();
                self._mint_40712(ctx, __arg_0, __arg_1)?
            };
            self.emit_deposit_40071(
                ctx,
                &caller.clone(),
                &receiver.clone(),
                &assets.clone(),
                &shares.clone(),
            );
        }
        Ok(())
    }
    pub fn _withdraw_41635(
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
        {
            if (comparison::ne(&caller.clone(), &owner.clone())).is_true() {
                {
                    let __arg_0 = owner.clone();
                    let __arg_1 = caller.clone();
                    let __arg_2 = shares.clone();
                    self._spend_allowance_40871(ctx, __arg_0, __arg_1, __arg_2)?
                };
            }
            {
                let __arg_0 = owner.clone();
                let __arg_1 = shares.clone();
                self._burn_40745(ctx, __arg_0, __arg_1)?
            };
            {
                let __arg_0 = { self.asset_41132(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = assets.clone();
                SafeERC20::safe_transfer_41715(ctx, __arg_0, __arg_1, __arg_2)?
            };
            self.emit_withdraw_40083(
                ctx,
                &caller.clone(),
                &receiver.clone(),
                &owner.clone(),
                &assets.clone(),
                &shares.clone(),
            );
        }
        Ok(())
    }
    pub fn _decimals_offset_41643(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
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
    pub fn __IERC4626_asset_40089(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let mut assetTokenAddress = Value::Address(Address::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "asset")));
        Ok(assetTokenAddress)
    }
    pub fn __IERC4626_total_assets_40095(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let mut totalManagedAssets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "totalAssets")));
        Ok(totalManagedAssets)
    }
    pub fn __IERC4626_convert_to_shares_40103(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "convertToShares"
        )));
        Ok(shares)
    }
    pub fn __IERC4626_convert_to_assets_40111(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "convertToAssets"
        )));
        Ok(assets)
    }
    pub fn __IERC4626_max_deposit_40119(
        &mut self,
        ctx: &mut ExecCtx,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let mut maxAssets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxDeposit")));
        Ok(maxAssets)
    }
    pub fn __IERC4626_preview_deposit_40127(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "previewDeposit"
        )));
        Ok(shares)
    }
    pub fn __IERC4626_deposit_40137(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "deposit")));
        Ok(shares)
    }
    pub fn __IERC4626_max_mint_40145(
        &mut self,
        ctx: &mut ExecCtx,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let mut maxShares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxMint")));
        Ok(maxShares)
    }
    pub fn __IERC4626_preview_mint_40153(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "previewMint")));
        Ok(assets)
    }
    pub fn __IERC4626_mint_40163(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "mint")));
        Ok(assets)
    }
    pub fn __IERC4626_max_withdraw_40171(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let mut maxAssets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxWithdraw")));
        Ok(maxAssets)
    }
    pub fn __IERC4626_preview_withdraw_40179(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "previewWithdraw"
        )));
        Ok(shares)
    }
    pub fn __IERC4626_withdraw_40191(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "withdraw")));
        Ok(shares)
    }
    pub fn __IERC4626_max_redeem_40199(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let mut maxShares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxRedeem")));
        Ok(maxShares)
    }
    pub fn __IERC4626_preview_redeem_40207(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "previewRedeem"
        )));
        Ok(assets)
    }
    pub fn __IERC4626_redeem_40219(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "redeem")));
        Ok(assets)
    }
    pub fn name_40418(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.__ERC20__name.clone());
        }
    }
    pub fn symbol_40427(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.__ERC20__symbol.clone());
        }
    }
    pub fn __ERC20_decimals_40436(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        {
            return Ok(Value::uint(
                256u16,
                U256::from_str_radix("18", 10).unwrap_or(U256::ZERO),
            ));
        }
    }
    pub fn total_supply_40445(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.__ERC20__total_supply.clone());
        }
    }
    pub fn balance_of_40458(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(mapping::value_mapping_get(
                &self.__ERC20__balances.clone(),
                &account.clone(),
            ));
        }
    }
    pub fn transfer_40482(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut owner: Value = { self._msg_sender_43343(ctx)? };
            {
                let __arg_0 = owner.clone();
                let __arg_1 = to.clone();
                let __arg_2 = value.clone();
                self._transfer_40602(ctx, __arg_0, __arg_1, __arg_2)?
            };
            return Ok(Value::Bool(true));
        }
    }
    pub fn allowance_40499(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(mapping::value_mapping_get(
                &mapping::value_mapping_get(&self.__ERC20__allowances.clone(), &owner.clone()),
                &spender.clone(),
            ));
        }
    }
    pub fn approve_40523(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut owner: Value = { self._msg_sender_43343(ctx)? };
            {
                let __arg_0 = owner.clone();
                let __arg_1 = spender.clone();
                let __arg_2 = value.clone();
                self._approve_40763(ctx, __arg_0, __arg_1, __arg_2)?
            };
            return Ok(Value::Bool(true));
        }
    }
    pub fn transfer_from_40555(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut spender: Value = { self._msg_sender_43343(ctx)? };
            {
                let __arg_0 = from.clone();
                let __arg_1 = spender.clone();
                let __arg_2 = value.clone();
                self._spend_allowance_40871(ctx, __arg_0, __arg_1, __arg_2)?
            };
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = value.clone();
                self._transfer_40602(ctx, __arg_0, __arg_1, __arg_2)?
            };
            return Ok(Value::Bool(true));
        }
    }
    pub fn _transfer_40602(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &from.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC20InvalidSender",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            if (comparison::eq(
                &to.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC20InvalidReceiver",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            {
                let __arg_0 = from.clone();
                let __arg_1 = to.clone();
                let __arg_2 = value.clone();
                self._update_40679(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _update_40679(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &from.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                self.__ERC20__total_supply = {
                    let __rhs = value.clone();
                    arithmetic::add(
                        ctx,
                        &self.__ERC20__total_supply.clone(),
                        &__rhs,
                        256u16,
                        false,
                    )?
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
                    let __saved_arith = ctx.arith_mode;
                    ctx.arith_mode = ArithMode::Unchecked;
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
                    ctx.arith_mode = __saved_arith;
                }
            }
            if (comparison::eq(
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
                    self.__ERC20__total_supply = {
                        let __rhs = value.clone();
                        arithmetic::sub(
                            ctx,
                            &self.__ERC20__total_supply.clone(),
                            &__rhs,
                            256u16,
                            false,
                        )?
                    };
                    ctx.arith_mode = __saved_arith;
                }
            } else {
                {
                    let __saved_arith = ctx.arith_mode;
                    ctx.arith_mode = ArithMode::Unchecked;
                    {
                        let __val = {
                            let __rhs = value.clone();
                            arithmetic::add(
                                ctx,
                                &mapping::value_mapping_get(
                                    &self.__ERC20__balances.clone(),
                                    &to.clone(),
                                ),
                                &__rhs,
                                256u16,
                                false,
                            )?
                        };
                        mapping::value_mapping_set(
                            &mut self.__ERC20__balances,
                            &to.clone(),
                            __val.clone(),
                        );
                    };
                    ctx.arith_mode = __saved_arith;
                }
            }
            self.emit_transfer_40884(ctx, &from.clone(), &to.clone(), &value.clone());
        }
        Ok(())
    }
    pub fn _mint_40712(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &account.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC20InvalidReceiver",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            {
                let __arg_0 = cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?;
                let __arg_1 = account.clone();
                let __arg_2 = value.clone();
                self._update_40679(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _burn_40745(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            if (comparison::eq(
                &account.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC20InvalidSender",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            {
                let __arg_0 = account.clone();
                let __arg_1 = cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?;
                let __arg_2 = value.clone();
                self._update_40679(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _approve_40763(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                let __arg_0 = owner.clone();
                let __arg_1 = spender.clone();
                let __arg_2 = value.clone();
                let __arg_3 = Value::Bool(true);
                self._approve_40823(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn _approve_40823(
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
                    "ERC20InvalidApprover",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            if (comparison::eq(
                &spender.clone(),
                &cast::uint_to_address(
                    &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                )?,
            ))
            .is_true()
            {
                return Err(abi::encode_custom_error(
                    "ERC20InvalidSpender",
                    &[cast::uint_to_address(
                        &(Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))),
                    )?],
                ));
            }
            {
                let __k0_39 = owner.clone();
                let __k1_40 = spender.clone();
                let mut __t0_41 =
                    mapping::value_mapping_get(&self.__ERC20__allowances.clone(), &__k0_39);
                let __val = value.clone();
                mapping::value_mapping_set(&mut __t0_41, &__k1_40, __val.clone());
                mapping::value_mapping_set(&mut self.__ERC20__allowances, &__k0_39, __t0_41);
            };
            if (emitEvent.clone()).is_true() {
                self.emit_approval_40893(ctx, &owner.clone(), &spender.clone(), &value.clone());
            }
        }
        Ok(())
    }
    pub fn _spend_allowance_40871(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut currentAllowance: Value = {
                let __arg_0 = owner.clone();
                let __arg_1 = spender.clone();
                self.allowance_40499(ctx, __arg_0, __arg_1)?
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
                    let __saved_arith = ctx.arith_mode;
                    ctx.arith_mode = ArithMode::Unchecked;
                    {
                        let __arg_0 = owner.clone();
                        let __arg_1 = spender.clone();
                        let __arg_2 = {
                            let __l = currentAllowance.clone();
                            let __r = value.clone();
                            arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                        };
                        let __arg_3 = Value::Bool(false);
                        self._approve_40823(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
                    };
                    ctx.arith_mode = __saved_arith;
                }
            }
        }
        Ok(())
    }
    pub fn __IERC20Metadata_name_41657(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "name")));
    }
    pub fn __IERC20Metadata_symbol_41663(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "symbol")));
    }
    pub fn __IERC20Metadata_decimals_41669(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "decimals")));
    }
    pub fn __IERC20_total_supply_40899(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "totalSupply")));
    }
    pub fn __IERC20_balance_of_40907(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "balanceOf")));
    }
    pub fn __IERC20_transfer_40917(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "transfer")));
    }
    pub fn __IERC20_allowance_40927(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "allowance")));
    }
    pub fn __IERC20_approve_40937(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "approve")));
    }
    pub fn __IERC20_transfer_from_40949(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "transferFrom"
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
    pub fn emit_flashloan_executed_62337(
        &self,
        ctx: &mut ExecCtx,
        receiver: &Value,
        amount: &Value,
        fee: &Value,
    ) {
        events::emit_event(
            ctx,
            "FlashloanExecuted",
            "",
            &[("receiver", receiver.clone())],
            &[("amount", amount.clone()), ("fee", fee.clone())],
        );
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
    pub fn emit_ownership_transferred_39837(
        &self,
        ctx: &mut ExecCtx,
        previousOwner: &Value,
        newOwner: &Value,
    ) {
        events::emit_event(
            ctx,
            "OwnershipTransferred",
            "",
            &[
                ("previousOwner", previousOwner.clone()),
                ("newOwner", newOwner.clone()),
            ],
            &[],
        );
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
    pub fn emit_deposit_40071(
        &self,
        ctx: &mut ExecCtx,
        sender: &Value,
        owner: &Value,
        assets: &Value,
        shares: &Value,
    ) {
        events::emit_event(
            ctx,
            "Deposit",
            "",
            &[("sender", sender.clone()), ("owner", owner.clone())],
            &[("assets", assets.clone()), ("shares", shares.clone())],
        );
    }
    pub fn emit_withdraw_40083(
        &self,
        ctx: &mut ExecCtx,
        sender: &Value,
        receiver: &Value,
        owner: &Value,
        assets: &Value,
        shares: &Value,
    ) {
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
        );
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
    pub fn emit_transfer_40884(&self, ctx: &mut ExecCtx, from: &Value, to: &Value, value: &Value) {
        events::emit_event(
            ctx,
            "Transfer",
            "",
            &[("from", from.clone()), ("to", to.clone())],
            &[("value", value.clone())],
        );
    }
    pub fn emit_approval_40893(
        &self,
        ctx: &mut ExecCtx,
        owner: &Value,
        spender: &Value,
        value: &Value,
    ) {
        events::emit_event(
            ctx,
            "Approval",
            "",
            &[("owner", owner.clone()), ("spender", spender.clone())],
            &[("value", value.clone())],
        );
    }
    pub fn __get_flashloan_fee(&self) -> Value {
        self.flashloan_fee.clone()
    }
    pub fn __get_factory(&self) -> Value {
        self.factory.clone()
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
            [1u8, 225u8, 209u8, 20u8] => {
                let __result = self.total_assets_54323(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [49u8, 31u8, 70u8, 63u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.set_flashloan_fee_54336(ctx, __p0)?;
                Ok(vec![])
            }
            [64u8, 45u8, 38u8, 125u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.max_deposit_54359(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [198u8, 61u8, 117u8, 182u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.max_mint_54382(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [110u8, 85u8, 63u8, 101u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.deposit_54413(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [148u8, 191u8, 128u8, 77u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.mint_54444(ctx, __p0, __p1)?;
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
                let __result = self.withdraw_54481(ctx, __p0, __p1, __p2)?;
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
                let __result = self.redeem_54518(ctx, __p0, __p1, __p2)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [76u8, 22u8, 239u8, 52u8] => {
                let __types = vec![
                    abi::AbiType::Uint(256u16),
                    abi::AbiType::Address,
                    abi::AbiType::Bytes,
                ];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __p2 = __decoded[2usize].clone();
                self.flashloan_54629(ctx, __p0, __p1, __p2)?;
                Ok(vec![])
            }
            [91u8, 160u8, 246u8, 232u8] => {
                let __result = self.__get_flashloan_fee();
                Ok(abi::abi_encode_return(&__result))
            }
            [196u8, 90u8, 1u8, 85u8] => {
                let __result = self.__get_factory();
                Ok(abi::abi_encode_return(&__result))
            }
            [141u8, 165u8, 203u8, 91u8] => {
                let __result = self.owner_39880(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [113u8, 80u8, 24u8, 166u8] => {
                self.renounce_ownership_39911(ctx)?;
                Ok(vec![])
            }
            [242u8, 253u8, 227u8, 139u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.transfer_ownership_39939(ctx, __p0)?;
                Ok(vec![])
            }
            [49u8, 60u8, 229u8, 103u8] => {
                let __result = self.decimals_41120(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [56u8, 213u8, 46u8, 15u8] => {
                let __result = self.asset_41132(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [198u8, 230u8, 245u8, 146u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.convert_to_shares_41166(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [7u8, 162u8, 209u8, 58u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.convert_to_assets_41182(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [206u8, 150u8, 203u8, 119u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.max_withdraw_41230(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [217u8, 5u8, 119u8, 126u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.max_redeem_41243(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [239u8, 139u8, 48u8, 247u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.preview_deposit_41259(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [179u8, 215u8, 246u8, 185u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.preview_mint_41275(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [10u8, 40u8, 164u8, 119u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.preview_withdraw_41291(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [76u8, 218u8, 213u8, 6u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.preview_redeem_41307(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [6u8, 253u8, 222u8, 3u8] => {
                let __result = self.name_40418(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [149u8, 216u8, 155u8, 65u8] => {
                let __result = self.symbol_40427(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [24u8, 22u8, 13u8, 221u8] => {
                let __result = self.total_supply_40445(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [112u8, 160u8, 130u8, 49u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.balance_of_40458(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [169u8, 5u8, 156u8, 187u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.transfer_40482(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [221u8, 98u8, 237u8, 62u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.allowance_40499(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [9u8, 94u8, 167u8, 179u8] => {
                let __types = vec![abi::AbiType::Address, abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.approve_40523(ctx, __p0, __p1)?;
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
                let __result = self.transfer_from_40555(ctx, __p0, __p1, __p2)?;
                Ok(abi::abi_encode_return(&__result))
            }
            _ => Err(Revert::error("unknown selector")),
        }
    }
}
impl calls::CallHandler for IdleMarket {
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
impl recon_transpile::dsl::Constructable for IdleMarket {
    fn construct(&mut self, ctx: &mut ExecCtx, args: Vec<Value>) -> EngineResult<()> {
        self.__constructor(
            ctx,
            args[0].clone(),
            args[1].clone(),
            args[2].clone(),
            args[3].clone(),
            args[4].clone(),
        )
    }
}
impl Default for IdleMarket {
    fn default() -> Self {
        Self::new()
    }
}
pub struct IdleMarketApi {
    pub addr: Address,
}
impl recon_transpile::dsl::ContractApi for IdleMarketApi {
    type Handler = IdleMarket;
    fn at(addr: Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> Address {
        self.addr
    }
}
impl IdleMarketApi {
    pub fn total_assets(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "totalAssets()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn set_flashloan_fee(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "setFlashloanFee(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_deposit(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "maxDeposit(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_mint(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "maxMint(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn deposit(&self, p0: U256, p1: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "deposit(uint256,address)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn mint(&self, p0: U256, p1: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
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
        p1: Address,
        p2: Address,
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
        p1: Address,
        p2: Address,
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
    pub fn flashloan(
        &self,
        p0: U256,
        p1: Address,
        p2: Vec<u8>,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "flashloan(uint256,address,bytes)")
                .args(vec![
                    sol_sym_engine::value::IntoValue::into_value(p0),
                    sol_sym_engine::value::IntoValue::into_value(p1),
                    sol_sym_engine::value::IntoValue::into_value(p2),
                ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn flashloan_fee(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "flashloanFee()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn factory(&self) -> recon_transpile::dsl::TypedCallBuilder<Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "factory()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn owner(&self) -> recon_transpile::dsl::TypedCallBuilder<Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "owner()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn renounce_ownership(&self) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "renounceOwnership()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer_ownership(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "transferOwnership(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn decimals(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "decimals()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn asset(&self) -> recon_transpile::dsl::TypedCallBuilder<Address> {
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
    pub fn max_withdraw(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "maxWithdraw(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_redeem(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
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
    pub fn balance_of(&self, p0: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "balanceOf(address)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer(&self, p0: Address, p1: U256) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "transfer(address,uint256)")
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
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "allowance(address,address)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn approve(&self, p0: Address, p1: U256) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "approve(address,uint256)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer_from(
        &self,
        p0: Address,
        p1: Address,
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
