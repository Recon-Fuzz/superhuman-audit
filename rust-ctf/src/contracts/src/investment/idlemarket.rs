use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: erc4626 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: access :: ownable :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: reentrancyguard :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: math :: math :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: erc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: src :: interfaces :: iidlemarket :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: ierc4626 :: * ; use crate :: contracts :: src :: interfaces :: iinvestmentvaultfactory :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: storageslot :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: utils :: safeerc20 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: lowlevelcall :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: memory :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: draft_ierc6093 :: * ;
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
    pub total_assets_internal: Value,
    pub flashloan_fee: Value,
    pub factory: Value,
}
#[rt_contract(skip_api)]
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
            __Ownable__owner: Value::Address(alloy_primitives::Address::ZERO),
            total_assets_internal: Value::uint(256u16, U256::ZERO),
            flashloan_fee: Value::uint(256u16, U256::ZERO),
            factory: Value::Default,
        }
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
        (|| -> EngineResult<Value> { Ok(Value::parse_int(256u16, "1")) })()
            .expect("constant evaluation failed")
    }
    pub fn ENTERED() -> Value {
        (|| -> EngineResult<Value> { Ok(Value::parse_int(256u16, "2")) })()
            .expect("constant evaluation failed")
    }
    pub fn _is_authorized_protocol_56017(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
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
                            vec![abi::parse_abi_type("address").unwrap_or(abi::AbiType::Uint(256))];
                        let __vals =
                            abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                        __vals.into_iter().next().unwrap_or(Value::Default)
                    }
                }),
            )?,
            &{ self.asset_41252(ctx)? },
        ));
        Ok(Value::Default)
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
        fn_guard!(ctx, payable, checked);
        let mut initialOwner = _owner.clone();
        let mut asset_ = _asset.clone();
        let mut name_ = _name.clone();
        let mut symbol_ = _symbol.clone();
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
                let __tup_65 = {
                    let __arg_0 = asset_.clone();
                    self.__ERC4626__try_get_asset_decimals_41225(ctx, __arg_0)?
                };
                let mut success = __tup_65.tuple_get(0usize);
                let mut assetDecimals = __tup_65.tuple_get(1usize);
                self.__ERC4626__underlying_decimals = if (success.clone()).is_true() {
                    assetDecimals.clone()
                } else {
                    Value::parse_int(256u16, "18")
                };
                self.__ERC4626__asset = asset_.clone();
            }
        }
        {
            let mut initialOwner = _owner.clone();
            {
                if (comparison::eq(&initialOwner.clone(), &Value::ADDRESS_ZERO)).is_true() {
                    revert!("OwnableInvalidOwner", Value::ADDRESS_ZERO);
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
        if !(comparison::ne(&_factory.clone(), &Value::ADDRESS_ZERO)).is_true() {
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
            let __result =
                calls::external_call(ctx, calls::CallKind::Call, __target, U256::ZERO, __calldata)?;
            if !__result.success {
                return Err(Revert::raw(__result.return_data));
            }
            {
                let __types =
                    vec![abi::parse_abi_type("uint256").unwrap_or(abi::AbiType::Uint(256))];
                let __vals = abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                __vals.into_iter().next().unwrap_or(Value::Default)
            }
        };
        Ok(())
    }
    #[sig("totalAssets()")]
    pub fn total_assets_56095(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(self.total_assets_internal.clone());
        Ok(Value::Default)
    }
    #[sig("setFlashloanFee(uint256)")]
    pub fn set_flashloan_fee_56108(
        &mut self,
        ctx: &mut ExecCtx,
        mut _fee: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    self.flashloan_fee = _fee.clone();
                }
            }
        }
        Ok(())
    }
    #[sig("maxDeposit(address)")]
    pub fn max_deposit_56131(
        &mut self,
        ctx: &mut ExecCtx,
        mut depositor: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        if (Value::Bool(
            !({
                let __arg_0 = depositor.clone();
                self._is_authorized_protocol_56017(ctx, __arg_0)?
            })
            .is_true(),
        ))
        .is_true()
        {
            return Ok(Value::parse_int(256u16, "0"));
        }
        return Ok(self.__ERC4626_max_deposit_41317(ctx, depositor.clone())?);
        Ok(Value::Default)
    }
    #[sig("maxMint(address)")]
    pub fn max_mint_56154(
        &mut self,
        ctx: &mut ExecCtx,
        mut depositor: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        if (Value::Bool(
            !({
                let __arg_0 = depositor.clone();
                self._is_authorized_protocol_56017(ctx, __arg_0)?
            })
            .is_true(),
        ))
        .is_true()
        {
            return Ok(Value::parse_int(256u16, "0"));
        }
        return Ok(self.__ERC4626_max_mint_41332(ctx, depositor.clone())?);
        Ok(Value::Default)
    }
    #[sig("deposit(uint256,address)")]
    pub fn deposit_56185(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut shares = Value::uint(256u16, U256::ZERO);
        {
            let __mod_66_account: Value = ctx.msg_sender();
            {
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_1: {
                    if !({
                        let __arg_0 = __mod_66_account.clone();
                        self._is_authorized_protocol_56017(ctx, __arg_0)?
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
                                self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                            };
                            #[allow(unreachable_code)]
                            let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                                {
                                    shares = self.__ERC4626_deposit_41468(
                                        ctx,
                                        assets.clone(),
                                        receiver.clone(),
                                    )?;
                                    self.total_assets_internal = {
                                        let __lhs = self.total_assets_internal.clone();
                                        let __rhs = assets.clone();
                                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                                    };
                                }
                                None
                            };
                            {
                                self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                            };
                            if let Some(__rv) = __mod_result {
                                break '__mod_body_1 Some(__rv);
                            }
                        }
                    }
                    None
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(shares)
    }
    #[sig("mint(uint256,address)")]
    pub fn mint_56216(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut assets = Value::uint(256u16, U256::ZERO);
        {
            let __mod_67_account: Value = ctx.msg_sender();
            {
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_1: {
                    if !({
                        let __arg_0 = __mod_67_account.clone();
                        self._is_authorized_protocol_56017(ctx, __arg_0)?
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
                                self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                            };
                            #[allow(unreachable_code)]
                            let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                                {
                                    assets = self.__ERC4626_mint_41512(
                                        ctx,
                                        shares.clone(),
                                        receiver.clone(),
                                    )?;
                                    self.total_assets_internal = {
                                        let __lhs = self.total_assets_internal.clone();
                                        let __rhs = assets.clone();
                                        arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                                    };
                                }
                                None
                            };
                            {
                                self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                            };
                            if let Some(__rv) = __mod_result {
                                break '__mod_body_1 Some(__rv);
                            }
                        }
                    }
                    None
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(assets)
    }
    #[sig("withdraw(uint256,address,address)")]
    pub fn withdraw_56253(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut shares = Value::uint(256u16, U256::ZERO);
        {
            let __mod_68_account: Value = ctx.msg_sender();
            {
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_1: {
                    if !({
                        let __arg_0 = __mod_68_account.clone();
                        self._is_authorized_protocol_56017(ctx, __arg_0)?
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
                                self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                            };
                            #[allow(unreachable_code)]
                            let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                                {
                                    shares = self.__ERC4626_withdraw_41559(
                                        ctx,
                                        assets.clone(),
                                        receiver.clone(),
                                        owner.clone(),
                                    )?;
                                    self.total_assets_internal = {
                                        let __arg_0 = self.total_assets_internal.clone();
                                        let __arg_1 = assets.clone();
                                        self._zero_floor_sub_56420(ctx, __arg_0, __arg_1)?
                                    };
                                }
                                None
                            };
                            {
                                self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                            };
                            if let Some(__rv) = __mod_result {
                                break '__mod_body_1 Some(__rv);
                            }
                        }
                    }
                    None
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(shares)
    }
    #[sig("redeem(uint256,address,address)")]
    pub fn redeem_56290(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut assets = Value::uint(256u16, U256::ZERO);
        {
            let __mod_69_account: Value = ctx.msg_sender();
            {
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_1: {
                    if !({
                        let __arg_0 = __mod_69_account.clone();
                        self._is_authorized_protocol_56017(ctx, __arg_0)?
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
                                self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                            };
                            #[allow(unreachable_code)]
                            let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                                {
                                    assets = self.__ERC4626_redeem_41606(
                                        ctx,
                                        shares.clone(),
                                        receiver.clone(),
                                        owner.clone(),
                                    )?;
                                    self.total_assets_internal = {
                                        let __arg_0 = self.total_assets_internal.clone();
                                        let __arg_1 = assets.clone();
                                        self._zero_floor_sub_56420(ctx, __arg_0, __arg_1)?
                                    };
                                }
                                None
                            };
                            {
                                self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                            };
                            if let Some(__rv) = __mod_result {
                                break '__mod_body_1 Some(__rv);
                            }
                        }
                    }
                    None
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(assets)
    }
    #[sig("flashloan(uint256,address,bytes)")]
    pub fn flashloan_56401(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
        mut receiver: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_44950(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body_0: {
                    {
                        let mut initialBalance: Value = {
                            let __target = ({ self.asset_41252(ctx)? }).to_address();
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
                            let __target = ({ self.asset_41252(ctx)? }).to_address();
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
                        let __tup_70 = {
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
                        let mut success = __tup_70.tuple_get(0usize);
                        let mut returnData = __tup_70.tuple_get(1usize);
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
                                &Value::parse_int(256u16, "0"),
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
                                let __r = Value::parse_int(256u16, "10000");
                                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                            };
                            let __r = Value::parse_int(256u16, "1");
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        };
                        let mut finalBalance: Value = {
                            let __target = ({ self.asset_41252(ctx)? }).to_address();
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
                            let __lhs = self.total_assets_internal.clone();
                            let __rhs = feeAmount.clone();
                            arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
                        };
                        {
                            let __emit_arg_0 = ctx.msg_sender();
                            let __emit_arg_1 = amount.clone();
                            let __emit_arg_2 = feeAmount.clone();
                            self.emit_flashloan_executed_64109(
                                ctx,
                                &__emit_arg_0,
                                &__emit_arg_1,
                                &__emit_arg_2,
                            )?;
                        }
                    }
                    None
                };
                {
                    self.__ReentrancyGuard__non_reentrant_after_44962(ctx)?
                };
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        }
        Ok(())
    }
    pub fn _zero_floor_sub_56420(
        &mut self,
        ctx: &mut ExecCtx,
        mut a: Value,
        mut b: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(
            if (comparison::gt(&a.clone(), &b.clone(), false)).is_true() {
                {
                    let __l = a.clone();
                    let __r = b.clone();
                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                }
            } else {
                Value::parse_int(256u16, "0")
            },
        );
        Ok(Value::Default)
    }
    #[sig("flashloanFee()")]
    pub fn flashloan_fee_64081(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_flashloan_fee());
        Ok(Value::Default)
    }
    #[sig("factory()")]
    pub fn factory_64087(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_factory());
        Ok(Value::Default)
    }
    pub fn __IIdleMarket_set_flashloan_fee_64092(
        &mut self,
        ctx: &mut ExecCtx,
        mut _fee: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "setFlashloanFee"
        )));
        Ok(())
    }
    pub fn __IIdleMarket_flashloan_64101(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
        mut receiver: Value,
        mut data: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "flashloan")));
        Ok(())
    }
    pub fn __ReentrancyGuard__non_reentrant_before_view_44935(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            if ({ self._reentrancy_guard_entered_44977(ctx)? }).is_true() {
                revert!("ReentrancyGuardReentrantCall");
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
        fn_guard!(ctx, non_payable, checked);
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
        Ok(Value::Default)
    }
    pub fn _reentrancy_guard_storage_slot_44985(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(ReentrancyGuard::REENTRANCY_GUARD_STORAGE());
        Ok(Value::Default)
    }
    #[sig("owner()")]
    pub fn owner_39985(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(self.__Ownable__owner.clone());
        Ok(Value::Default)
    }
    pub fn _check_owner_40002(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::ne(&{ self.owner_39985(ctx)? }, &{
            self._msg_sender_44295(ctx)?
        }))
        .is_true()
        {
            revert!("OwnableUnauthorizedAccount", {
                self._msg_sender_44295(ctx)?
            });
        }
        Ok(())
    }
    #[sig("renounceOwnership()")]
    pub fn renounce_ownership_40016(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    {
                        let __arg_0 = Value::ADDRESS_ZERO;
                        self._transfer_ownership_40064(ctx, __arg_0)?
                    };
                }
            }
        }
        Ok(())
    }
    #[sig("transferOwnership(address)")]
    pub fn transfer_ownership_40044(
        &mut self,
        ctx: &mut ExecCtx,
        mut newOwner: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            {
                {
                    self._check_owner_40002(ctx)?
                };
                {
                    if (comparison::eq(&newOwner.clone(), &Value::ADDRESS_ZERO)).is_true() {
                        revert!("OwnableInvalidOwner", Value::ADDRESS_ZERO);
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
        fn_guard!(ctx, non_payable, checked);
        let mut oldOwner: Value = self.__Ownable__owner.clone();
        self.__Ownable__owner = newOwner.clone();
        {
            let __emit_arg_0 = oldOwner.clone();
            let __emit_arg_1 = newOwner.clone();
            self.emit_ownership_transferred_39942(ctx, &__emit_arg_0, &__emit_arg_1)?;
        }
        Ok(())
    }
    pub fn __ERC4626__try_get_asset_decimals_41225(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset_: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut ok = Value::Bool(false);
        let mut assetDecimals = Value::uint(8u16, U256::ZERO);
        {
            let mut ptr: Value = { Memory::get_free_memory_pointer_44490(ctx)? };
            let __tup_71 = {
                let __arg_0 = cast::uint_to_address(&(asset_.clone()))?;
                let __arg_1 = {
                    let __sel = abi::function_selector("decimals()");
                    let __args = Value::Tuple(vec![]);
                    let __spread = match &__args {
                        Value::Tuple(v) => v.clone(),
                        other => vec![other.clone()],
                    };
                    Value::Bytes(abi::abi_encode_with_selector(__sel, &__spread))
                };
                LowLevelCall::staticcall_return64_bytes_44414(ctx, __arg_0, __arg_1)?
            };
            let mut success = __tup_71.tuple_get(0usize);
            let mut returnedDecimals = __tup_71.tuple_get(1usize);
            {
                let __arg_0 = ptr.clone();
                Memory::unsafe_set_free_memory_pointer_44499(ctx, __arg_0)?
            };
            return Ok(
                if (Value::Bool(
                    (Value::Bool(
                        (success.clone()).is_true()
                            && (comparison::ge(
                                &{ LowLevelCall::return_data_size_44450(ctx)? },
                                &Value::parse_int(256u16, "32"),
                                false,
                            ))
                            .is_true(),
                    ))
                    .is_true()
                        && (comparison::le(
                            &cast::cast_uint(&(returnedDecimals.clone()), 256u16)?,
                            &Value::uint(8u16, (U256::from(1u64) << 8u16) - U256::from(1u64)),
                            false,
                        ))
                        .is_true(),
                ))
                .is_true()
                {
                    Value::Tuple(vec![
                        Value::Bool(true),
                        cast::cast_uint(
                            &(cast::cast_uint(&(returnedDecimals.clone()), 256u16)?),
                            8u16,
                        )?,
                    ])
                } else {
                    Value::Tuple(vec![Value::Bool(false), Value::parse_int(256u16, "0")])
                },
            );
        }
        Ok(Value::Tuple(vec![ok, assetDecimals]))
    }
    #[sig("decimals()")]
    pub fn decimals_41240(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok({
            let __l = self.__ERC4626__underlying_decimals.clone();
            let __r = { self._decimals_offset_41788(ctx)? };
            arithmetic::add(ctx, &__l, &__r, 8u16, false)?
        });
        Ok(Value::Default)
    }
    #[sig("asset()")]
    pub fn asset_41252(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(cast::uint_to_address(&(self.__ERC4626__asset.clone()))?);
        Ok(Value::Default)
    }
    pub fn __ERC4626_total_assets_41270(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __target = ({ self.asset_41252(ctx)? }).to_address();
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
    #[sig("convertToShares(uint256)")]
    pub fn convert_to_shares_41286(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok({
            let __arg_0 = assets.clone();
            let __arg_1 = Value::Enum(Math::Rounding::Floor);
            self._convert_to_shares_41634(ctx, __arg_0, __arg_1)?
        });
        Ok(Value::Default)
    }
    #[sig("convertToAssets(uint256)")]
    pub fn convert_to_assets_41302(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok({
            let __arg_0 = shares.clone();
            let __arg_1 = Value::Enum(Math::Rounding::Floor);
            self._convert_to_assets_41662(ctx, __arg_0, __arg_1)?
        });
        Ok(Value::Default)
    }
    pub fn __ERC4626_max_deposit_41317(
        &mut self,
        ctx: &mut ExecCtx,
        mut _param_41305: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(Value::uint(256, U256::MAX));
        }
    }
    pub fn __ERC4626_max_mint_41332(
        &mut self,
        ctx: &mut ExecCtx,
        mut _param_41320: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(Value::uint(256, U256::MAX));
        }
    }
    #[sig("maxWithdraw(address)")]
    pub fn max_withdraw_41347(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok({
            let __arg_0 = {
                let __arg_0 = owner.clone();
                self.max_redeem_41360(ctx, __arg_0)?
            };
            self.preview_redeem_41424(ctx, __arg_0)?
        });
        Ok(Value::Default)
    }
    #[sig("maxRedeem(address)")]
    pub fn max_redeem_41360(&mut self, ctx: &mut ExecCtx, mut owner: Value) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok({
            let __arg_0 = owner.clone();
            self.balance_of_40563(ctx, __arg_0)?
        });
        Ok(Value::Default)
    }
    #[sig("previewDeposit(uint256)")]
    pub fn preview_deposit_41376(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok({
            let __arg_0 = assets.clone();
            let __arg_1 = Value::Enum(Math::Rounding::Floor);
            self._convert_to_shares_41634(ctx, __arg_0, __arg_1)?
        });
        Ok(Value::Default)
    }
    #[sig("previewMint(uint256)")]
    pub fn preview_mint_41392(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok({
            let __arg_0 = shares.clone();
            let __arg_1 = Value::Enum(Math::Rounding::Ceil);
            self._convert_to_assets_41662(ctx, __arg_0, __arg_1)?
        });
        Ok(Value::Default)
    }
    #[sig("previewWithdraw(uint256)")]
    pub fn preview_withdraw_41408(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok({
            let __arg_0 = assets.clone();
            let __arg_1 = Value::Enum(Math::Rounding::Ceil);
            self._convert_to_shares_41634(ctx, __arg_0, __arg_1)?
        });
        Ok(Value::Default)
    }
    #[sig("previewRedeem(uint256)")]
    pub fn preview_redeem_41424(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok({
            let __arg_0 = shares.clone();
            let __arg_1 = Value::Enum(Math::Rounding::Floor);
            self._convert_to_assets_41662(ctx, __arg_0, __arg_1)?
        });
        Ok(Value::Default)
    }
    pub fn __ERC4626_deposit_41468(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut maxAssets: Value = {
                let __arg_0 = receiver.clone();
                self.max_deposit_56131(ctx, __arg_0)?
            };
            if (comparison::gt(&assets.clone(), &maxAssets.clone(), false)).is_true() {
                revert!(
                    "ERC4626ExceededMaxDeposit",
                    receiver.clone(),
                    assets.clone(),
                    maxAssets.clone()
                );
            }
            let mut shares: Value = {
                let __arg_0 = assets.clone();
                self.preview_deposit_41376(ctx, __arg_0)?
            };
            {
                let __arg_0 = { self._msg_sender_44295(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = assets.clone();
                let __arg_3 = shares.clone();
                self._deposit_41692(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
            return Ok(shares.clone());
        }
    }
    pub fn __ERC4626_mint_41512(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut maxShares: Value = {
                let __arg_0 = receiver.clone();
                self.max_mint_56154(ctx, __arg_0)?
            };
            if (comparison::gt(&shares.clone(), &maxShares.clone(), false)).is_true() {
                revert!(
                    "ERC4626ExceededMaxMint",
                    receiver.clone(),
                    shares.clone(),
                    maxShares.clone()
                );
            }
            let mut assets: Value = {
                let __arg_0 = shares.clone();
                self.preview_mint_41392(ctx, __arg_0)?
            };
            {
                let __arg_0 = { self._msg_sender_44295(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = assets.clone();
                let __arg_3 = shares.clone();
                self._deposit_41692(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
            return Ok(assets.clone());
        }
    }
    pub fn __ERC4626_withdraw_41559(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut maxAssets: Value = {
                let __arg_0 = owner.clone();
                self.max_withdraw_41347(ctx, __arg_0)?
            };
            if (comparison::gt(&assets.clone(), &maxAssets.clone(), false)).is_true() {
                revert!(
                    "ERC4626ExceededMaxWithdraw",
                    owner.clone(),
                    assets.clone(),
                    maxAssets.clone()
                );
            }
            let mut shares: Value = {
                let __arg_0 = assets.clone();
                self.preview_withdraw_41408(ctx, __arg_0)?
            };
            {
                let __arg_0 = { self._msg_sender_44295(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = owner.clone();
                let __arg_3 = assets.clone();
                let __arg_4 = shares.clone();
                self._withdraw_41736(ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4)?
            };
            return Ok(shares.clone());
        }
    }
    pub fn __ERC4626_redeem_41606(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut maxShares: Value = {
                let __arg_0 = owner.clone();
                self.max_redeem_41360(ctx, __arg_0)?
            };
            if (comparison::gt(&shares.clone(), &maxShares.clone(), false)).is_true() {
                revert!(
                    "ERC4626ExceededMaxRedeem",
                    owner.clone(),
                    shares.clone(),
                    maxShares.clone()
                );
            }
            let mut assets: Value = {
                let __arg_0 = shares.clone();
                self.preview_redeem_41424(ctx, __arg_0)?
            };
            {
                let __arg_0 = { self._msg_sender_44295(ctx)? };
                let __arg_1 = receiver.clone();
                let __arg_2 = owner.clone();
                let __arg_3 = assets.clone();
                let __arg_4 = shares.clone();
                self._withdraw_41736(ctx, __arg_0, __arg_1, __arg_2, __arg_3, __arg_4)?
            };
            return Ok(assets.clone());
        }
    }
    pub fn _convert_to_shares_41634(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut rounding: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok({
            let __arg_0 = assets.clone();
            let __arg_1 = {
                let __l = { self.total_supply_40550(ctx)? };
                let __r = {
                    let __l = Value::parse_int(256u16, "10");
                    let __r = { self._decimals_offset_41788(ctx)? };
                    arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                };
                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
            };
            let __arg_2 = {
                let __l = { self.total_assets_56095(ctx)? };
                let __r = Value::parse_int(256u16, "1");
                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
            };
            let __arg_3 = rounding.clone();
            Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        });
        Ok(Value::Default)
    }
    pub fn _convert_to_assets_41662(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut rounding: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok({
            let __arg_0 = shares.clone();
            let __arg_1 = {
                let __l = { self.total_assets_56095(ctx)? };
                let __r = Value::parse_int(256u16, "1");
                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
            };
            let __arg_2 = {
                let __l = { self.total_supply_40550(ctx)? };
                let __r = {
                    let __l = Value::parse_int(256u16, "10");
                    let __r = { self._decimals_offset_41788(ctx)? };
                    arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                };
                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
            };
            let __arg_3 = rounding.clone();
            Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        });
        Ok(Value::Default)
    }
    pub fn _deposit_41692(
        &mut self,
        ctx: &mut ExecCtx,
        mut caller: Value,
        mut receiver: Value,
        mut assets: Value,
        mut shares: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = caller.clone();
            let __arg_1 = assets.clone();
            self._transfer_in_41760(ctx, __arg_0, __arg_1)?
        };
        {
            let __arg_0 = receiver.clone();
            let __arg_1 = shares.clone();
            self._mint_40817(ctx, __arg_0, __arg_1)?
        };
        {
            let __emit_arg_0 = caller.clone();
            let __emit_arg_1 = receiver.clone();
            let __emit_arg_2 = assets.clone();
            let __emit_arg_3 = shares.clone();
            self.emit_deposit_40176(
                ctx,
                &__emit_arg_0,
                &__emit_arg_1,
                &__emit_arg_2,
                &__emit_arg_3,
            )?;
        }
        Ok(())
    }
    pub fn _withdraw_41736(
        &mut self,
        ctx: &mut ExecCtx,
        mut caller: Value,
        mut receiver: Value,
        mut owner: Value,
        mut assets: Value,
        mut shares: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::ne(&caller.clone(), &owner.clone())).is_true() {
            {
                let __arg_0 = owner.clone();
                let __arg_1 = caller.clone();
                let __arg_2 = shares.clone();
                self._spend_allowance_40976(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        {
            let __arg_0 = owner.clone();
            let __arg_1 = shares.clone();
            self._burn_40850(ctx, __arg_0, __arg_1)?
        };
        {
            let __arg_0 = receiver.clone();
            let __arg_1 = assets.clone();
            self._transfer_out_41780(ctx, __arg_0, __arg_1)?
        };
        {
            let __emit_arg_0 = caller.clone();
            let __emit_arg_1 = receiver.clone();
            let __emit_arg_2 = owner.clone();
            let __emit_arg_3 = assets.clone();
            let __emit_arg_4 = shares.clone();
            self.emit_withdraw_40188(
                ctx,
                &__emit_arg_0,
                &__emit_arg_1,
                &__emit_arg_2,
                &__emit_arg_3,
                &__emit_arg_4,
            )?;
        }
        Ok(())
    }
    pub fn _transfer_in_41760(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut assets: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = { self.asset_41252(ctx)? };
            let __arg_1 = from.clone();
            let __arg_2 = cast::uint_to_address(&(Value::Address(ctx.this)))?;
            let __arg_3 = assets.clone();
            SafeERC20::safe_transfer_from_41895(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
        Ok(())
    }
    pub fn _transfer_out_41780(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut assets: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = { self.asset_41252(ctx)? };
            let __arg_1 = to.clone();
            let __arg_2 = assets.clone();
            SafeERC20::safe_transfer_41864(ctx, __arg_0, __arg_1, __arg_2)?
        };
        Ok(())
    }
    pub fn _decimals_offset_41788(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(Value::parse_int(256u16, "0"));
        Ok(Value::Default)
    }
    pub fn __IERC4626_asset_40194(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut assetTokenAddress = Value::Address(alloy_primitives::Address::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "asset")));
        Ok(assetTokenAddress)
    }
    pub fn __IERC4626_total_assets_40200(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut totalManagedAssets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "totalAssets")));
        Ok(totalManagedAssets)
    }
    pub fn __IERC4626_convert_to_shares_40208(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "convertToShares"
        )));
        Ok(shares)
    }
    pub fn __IERC4626_convert_to_assets_40216(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "convertToAssets"
        )));
        Ok(assets)
    }
    pub fn __IERC4626_max_deposit_40224(
        &mut self,
        ctx: &mut ExecCtx,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut maxAssets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxDeposit")));
        Ok(maxAssets)
    }
    pub fn __IERC4626_preview_deposit_40232(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "previewDeposit"
        )));
        Ok(shares)
    }
    pub fn __IERC4626_deposit_40242(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "deposit")));
        Ok(shares)
    }
    pub fn __IERC4626_max_mint_40250(
        &mut self,
        ctx: &mut ExecCtx,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut maxShares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxMint")));
        Ok(maxShares)
    }
    pub fn __IERC4626_preview_mint_40258(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "previewMint")));
        Ok(assets)
    }
    pub fn __IERC4626_mint_40268(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "mint")));
        Ok(assets)
    }
    pub fn __IERC4626_max_withdraw_40276(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut maxAssets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxWithdraw")));
        Ok(maxAssets)
    }
    pub fn __IERC4626_preview_withdraw_40284(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "previewWithdraw"
        )));
        Ok(shares)
    }
    pub fn __IERC4626_withdraw_40296(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "withdraw")));
        Ok(shares)
    }
    pub fn __IERC4626_max_redeem_40304(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut maxShares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxRedeem")));
        Ok(maxShares)
    }
    pub fn __IERC4626_preview_redeem_40312(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "previewRedeem"
        )));
        Ok(assets)
    }
    pub fn __IERC4626_redeem_40324(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "redeem")));
        Ok(assets)
    }
    #[sig("name()")]
    pub fn name_40523(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(self.__ERC20__name.clone());
        Ok(Value::Default)
    }
    #[sig("symbol()")]
    pub fn symbol_40532(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(self.__ERC20__symbol.clone());
        Ok(Value::Default)
    }
    pub fn __ERC20_decimals_40541(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(Value::parse_int(256u16, "18"));
        }
    }
    #[sig("totalSupply()")]
    pub fn total_supply_40550(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(self.__ERC20__total_supply.clone());
        Ok(Value::Default)
    }
    #[sig("balanceOf(address)")]
    pub fn balance_of_40563(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(mapping::value_mapping_get(
            &self.__ERC20__balances.clone(),
            &account.clone(),
        ));
        Ok(Value::Default)
    }
    #[sig("transfer(address,uint256)")]
    pub fn transfer_40587(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut owner: Value = { self._msg_sender_44295(ctx)? };
        {
            let __arg_0 = owner.clone();
            let __arg_1 = to.clone();
            let __arg_2 = value.clone();
            self._transfer_40707(ctx, __arg_0, __arg_1, __arg_2)?
        };
        return Ok(Value::Bool(true));
        Ok(Value::Default)
    }
    #[sig("allowance(address,address)")]
    pub fn allowance_40604(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(mapping::value_mapping_get(
            &mapping::value_mapping_get(&self.__ERC20__allowances.clone(), &owner.clone()),
            &spender.clone(),
        ));
        Ok(Value::Default)
    }
    #[sig("approve(address,uint256)")]
    pub fn approve_40628(
        &mut self,
        ctx: &mut ExecCtx,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        let mut owner: Value = { self._msg_sender_44295(ctx)? };
        {
            let __arg_0 = owner.clone();
            let __arg_1 = spender.clone();
            let __arg_2 = value.clone();
            self._approve_40868(ctx, __arg_0, __arg_1, __arg_2)?
        };
        return Ok(Value::Bool(true));
        Ok(Value::Default)
    }
    #[sig("transferFrom(address,address,uint256)")]
    pub fn transfer_from_40660(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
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
        Ok(Value::Default)
    }
    pub fn _transfer_40707(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::eq(&from.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC20InvalidSender", Value::ADDRESS_ZERO);
        }
        if (comparison::eq(&to.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC20InvalidReceiver", Value::ADDRESS_ZERO);
        }
        {
            let __arg_0 = from.clone();
            let __arg_1 = to.clone();
            let __arg_2 = value.clone();
            self._update_40784(ctx, __arg_0, __arg_1, __arg_2)?
        };
        Ok(())
    }
    pub fn _update_40784(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut to: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::eq(&from.clone(), &Value::ADDRESS_ZERO)).is_true() {
            self.__ERC20__total_supply = {
                let __lhs = self.__ERC20__total_supply.clone();
                let __rhs = value.clone();
                arithmetic::add(ctx, &__lhs, &__rhs, 256u16, false)?
            };
        } else {
            let mut fromBalance: Value =
                mapping::value_mapping_get(&self.__ERC20__balances.clone(), &from.clone());
            if (comparison::lt(&fromBalance.clone(), &value.clone(), false)).is_true() {
                revert!(
                    "ERC20InsufficientBalance",
                    from.clone(),
                    fromBalance.clone(),
                    value.clone()
                );
            }
            unchecked!(ctx, {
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
            });
        }
        if (comparison::eq(&to.clone(), &Value::ADDRESS_ZERO)).is_true() {
            unchecked!(ctx, {
                self.__ERC20__total_supply = {
                    let __lhs = self.__ERC20__total_supply.clone();
                    let __rhs = value.clone();
                    arithmetic::sub(ctx, &__lhs, &__rhs, 256u16, false)?
                };
            });
        } else {
            unchecked!(ctx, {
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
            });
        }
        {
            let __emit_arg_0 = from.clone();
            let __emit_arg_1 = to.clone();
            let __emit_arg_2 = value.clone();
            self.emit_transfer_40989(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
        }
        Ok(())
    }
    pub fn _mint_40817(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::eq(&account.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC20InvalidReceiver", Value::ADDRESS_ZERO);
        }
        {
            let __arg_0 = Value::ADDRESS_ZERO;
            let __arg_1 = account.clone();
            let __arg_2 = value.clone();
            self._update_40784(ctx, __arg_0, __arg_1, __arg_2)?
        };
        Ok(())
    }
    pub fn _burn_40850(
        &mut self,
        ctx: &mut ExecCtx,
        mut account: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        if (comparison::eq(&account.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC20InvalidSender", Value::ADDRESS_ZERO);
        }
        {
            let __arg_0 = account.clone();
            let __arg_1 = Value::ADDRESS_ZERO;
            let __arg_2 = value.clone();
            self._update_40784(ctx, __arg_0, __arg_1, __arg_2)?
        };
        Ok(())
    }
    pub fn _approve_40868(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
        mut spender: Value,
        mut value: Value,
    ) -> EngineResult<()> {
        fn_guard!(ctx, non_payable, checked);
        {
            let __arg_0 = owner.clone();
            let __arg_1 = spender.clone();
            let __arg_2 = value.clone();
            let __arg_3 = Value::Bool(true);
            self._approve_40928(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
        };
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
        fn_guard!(ctx, non_payable, checked);
        if (comparison::eq(&owner.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC20InvalidApprover", Value::ADDRESS_ZERO);
        }
        if (comparison::eq(&spender.clone(), &Value::ADDRESS_ZERO)).is_true() {
            revert!("ERC20InvalidSpender", Value::ADDRESS_ZERO);
        }
        {
            let __k0_72 = owner.clone();
            let __k1_73 = spender.clone();
            let mut __t0_74 =
                mapping::value_mapping_get(&self.__ERC20__allowances.clone(), &__k0_72);
            let __val = value.clone();
            mapping::value_mapping_set(&mut __t0_74, &__k1_73, __val.clone());
            mapping::value_mapping_set(&mut self.__ERC20__allowances, &__k0_72, __t0_74);
        };
        if (emitEvent.clone()).is_true() {
            {
                let __emit_arg_0 = owner.clone();
                let __emit_arg_1 = spender.clone();
                let __emit_arg_2 = value.clone();
                self.emit_approval_40998(ctx, &__emit_arg_0, &__emit_arg_1, &__emit_arg_2)?;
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
        fn_guard!(ctx, non_payable, checked);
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
                revert!(
                    "ERC20InsufficientAllowance",
                    spender.clone(),
                    currentAllowance.clone(),
                    value.clone()
                );
            }
            unchecked!(ctx, {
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
            });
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
        fn_guard!(ctx, non_payable, checked);
        return Ok(ctx.msg_sender());
        Ok(Value::Default)
    }
    pub fn _msg_data_44304(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(Value::Bytes(ctx.msg.data.clone()));
        Ok(Value::Default)
    }
    pub fn _context_suffix_length_44312(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, non_payable, checked);
        return Ok(Value::parse_int(256u16, "0"));
        Ok(Value::Default)
    }
    pub fn emit_flashloan_executed_64109(
        &self,
        ctx: &mut ExecCtx,
        receiver: &Value,
        amount: &Value,
        fee: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "FlashloanExecuted",
            "",
            &[("receiver", receiver.clone())],
            &[("amount", amount.clone()), ("fee", fee.clone())],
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
    pub fn emit_deposit_40176(
        &self,
        ctx: &mut ExecCtx,
        sender: &Value,
        owner: &Value,
        assets: &Value,
        shares: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "Deposit",
            "",
            &[("sender", sender.clone()), ("owner", owner.clone())],
            &[("assets", assets.clone()), ("shares", shares.clone())],
        )
    }
    pub fn emit_withdraw_40188(
        &self,
        ctx: &mut ExecCtx,
        sender: &Value,
        receiver: &Value,
        owner: &Value,
        assets: &Value,
        shares: &Value,
    ) -> EngineResult<()> {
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
        )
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
    #[getter]
    #[sig("flashloanFee()")]
    pub fn __get_flashloan_fee(&self) -> Value {
        self.flashloan_fee.clone()
    }
    #[getter]
    #[sig("factory()")]
    pub fn __get_factory(&self) -> Value {
        self.factory.clone()
    }
}
pub struct IdleMarketApi {
    pub addr: alloy_primitives::Address,
}
impl recon_transpile::dsl::ContractApi for IdleMarketApi {
    type Handler = IdleMarket;
    fn at(addr: alloy_primitives::Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> alloy_primitives::Address {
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
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_deposit(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "maxDeposit(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_mint(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "maxMint(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn deposit(
        &self,
        p0: U256,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "deposit(uint256,address)")
            .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn mint(
        &self,
        p0: U256,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "mint(uint256,address)")
            .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn withdraw(
        &self,
        p0: U256,
        p1: alloy_primitives::Address,
        p2: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "withdraw(uint256,address,address)")
                .args(vec![p0.into_value(), p1.into_value(), p2.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn redeem(
        &self,
        p0: U256,
        p1: alloy_primitives::Address,
        p2: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "redeem(uint256,address,address)")
                .args(vec![p0.into_value(), p1.into_value(), p2.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn flashloan(
        &self,
        p0: U256,
        p1: alloy_primitives::Address,
        p2: Vec<u8>,
    ) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb =
            recon_transpile::dsl::CallBuilder::new(self.addr, "flashloan(uint256,address,bytes)")
                .args(vec![p0.into_value(), p1.into_value(), p2.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn flashloan_fee(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "flashloanFee()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn factory(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "factory()");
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
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn decimals(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "decimals()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn asset(&self) -> recon_transpile::dsl::TypedCallBuilder<alloy_primitives::Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "asset()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn convert_to_shares(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "convertToShares(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn convert_to_assets(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "convertToAssets(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_withdraw(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "maxWithdraw(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn max_redeem(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "maxRedeem(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn preview_deposit(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "previewDeposit(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn preview_mint(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "previewMint(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn preview_withdraw(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "previewWithdraw(uint256)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn preview_redeem(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "previewRedeem(uint256)")
            .args(vec![p0.into_value()]);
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
    pub fn balance_of(
        &self,
        p0: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "balanceOf(address)")
            .args(vec![p0.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn transfer(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "transfer(address,uint256)")
            .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn allowance(
        &self,
        p0: alloy_primitives::Address,
        p1: alloy_primitives::Address,
    ) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "allowance(address,address)")
            .args(vec![p0.into_value(), p1.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn approve(
        &self,
        p0: alloy_primitives::Address,
        p1: U256,
    ) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "approve(address,uint256)")
            .args(vec![p0.into_value(), p1.into_value()]);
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
        .args(vec![p0.into_value(), p1.into_value(), p2.into_value()]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
}
