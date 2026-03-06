use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: { IERC20 } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: { IERC20Metadata } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: erc20 :: { ERC20 } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: utils :: safeerc20 :: { SafeERC20 } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: ierc4626 :: { IERC4626 } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: lowlevelcall :: { LowLevelCall } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: memory :: { Memory } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: math :: math :: { Math } ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: draft_ierc6093 :: * ;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ERC4626 {
    pub __ERC20__balances: Value,
    pub __ERC20__allowances: Value,
    pub __ERC20__total_supply: Value,
    pub __ERC20__name: Value,
    pub __ERC20__symbol: Value,
    pub asset: Value,
    pub underlying_decimals: Value,
}
impl ERC4626 {
    pub fn new() -> Self {
        Self {
            __ERC20__balances: mapping::value_mapping_default(),
            __ERC20__allowances: mapping::value_mapping_default(),
            __ERC20__total_supply: Value::uint(256u16, U256::ZERO),
            __ERC20__name: Value::String(String::new()),
            __ERC20__symbol: Value::String(String::new()),
            asset: Value::Default,
            underlying_decimals: Value::uint(8u16, U256::ZERO),
        }
    }
    pub fn __constructor(&mut self, ctx: &mut ExecCtx, mut asset_: Value) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut name_ = Value::Default;
        let mut symbol_ = Value::Default;
        {
            let mut name_ = Value::Default;
            let mut symbol_ = Value::Default;
            {
                self.__ERC20__name = name_.clone();
                self.__ERC20__symbol = symbol_.clone();
            }
        }
        {
            let __tup_115 = {
                let __arg_0 = asset_.clone();
                self._try_get_asset_decimals_41225(ctx, __arg_0)?
            };
            let mut success = __tup_115.tuple_get(0usize);
            let mut assetDecimals = __tup_115.tuple_get(1usize);
            self.underlying_decimals = if (success.clone()).is_true() {
                assetDecimals.clone()
            } else {
                Value::int(256u16, {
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
                })
            };
            self.asset = asset_.clone();
        }
        Ok(())
    }
    pub fn _try_get_asset_decimals_41225(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset_: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut ok = Value::Bool(false);
        let mut assetDecimals = Value::uint(8u16, U256::ZERO);
        {
            let mut ptr: Value = { Memory::get_free_memory_pointer_44490(ctx)? };
            let __tup_116 = {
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
            let mut success = __tup_116.tuple_get(0usize);
            let mut returnedDecimals = __tup_116.tuple_get(1usize);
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
                                &Value::int(256u16, {
                                    let __s: &str = "32";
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
                    Value::Tuple(vec![
                        Value::Bool(false),
                        Value::int(256u16, {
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
                    ])
                },
            );
        }
        Ok(Value::Tuple(vec![ok, assetDecimals]))
    }
    pub fn decimals_41240(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __l = self.underlying_decimals.clone();
                let __r = { self._decimals_offset_41788(ctx)? };
                arithmetic::add(ctx, &__l, &__r, 8u16, false)?
            });
        }
        Ok(Value::Default)
    }
    pub fn asset_41252(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(cast::uint_to_address(&(self.asset.clone()))?);
        }
        Ok(Value::Default)
    }
    pub fn total_assets_41270(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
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
        Ok(Value::Default)
    }
    pub fn convert_to_shares_41286(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = assets.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_shares_41634(ctx, __arg_0, __arg_1)?
            });
        }
        Ok(Value::Default)
    }
    pub fn convert_to_assets_41302(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = shares.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_assets_41662(ctx, __arg_0, __arg_1)?
            });
        }
        Ok(Value::Default)
    }
    pub fn max_deposit_41317(
        &mut self,
        ctx: &mut ExecCtx,
        mut _param_41305: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(Value::uint(256, U256::MAX));
        }
        Ok(Value::Default)
    }
    pub fn max_mint_41332(
        &mut self,
        ctx: &mut ExecCtx,
        mut _param_41320: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok(Value::uint(256, U256::MAX));
        }
        Ok(Value::Default)
    }
    pub fn max_withdraw_41347(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = {
                    let __arg_0 = owner.clone();
                    self.max_redeem_41360(ctx, __arg_0)?
                };
                self.preview_redeem_41424(ctx, __arg_0)?
            });
        }
        Ok(Value::Default)
    }
    pub fn max_redeem_41360(&mut self, ctx: &mut ExecCtx, mut owner: Value) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = owner.clone();
                self.balance_of_40563(ctx, __arg_0)?
            });
        }
        Ok(Value::Default)
    }
    pub fn preview_deposit_41376(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = assets.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_shares_41634(ctx, __arg_0, __arg_1)?
            });
        }
        Ok(Value::Default)
    }
    pub fn preview_mint_41392(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = shares.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Ceil);
                self._convert_to_assets_41662(ctx, __arg_0, __arg_1)?
            });
        }
        Ok(Value::Default)
    }
    pub fn preview_withdraw_41408(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = assets.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Ceil);
                self._convert_to_shares_41634(ctx, __arg_0, __arg_1)?
            });
        }
        Ok(Value::Default)
    }
    pub fn preview_redeem_41424(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = shares.clone();
                let __arg_1 = Value::Enum(Math::Rounding::Floor);
                self._convert_to_assets_41662(ctx, __arg_0, __arg_1)?
            });
        }
        Ok(Value::Default)
    }
    pub fn deposit_41468(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut maxAssets: Value = {
                let __arg_0 = receiver.clone();
                self.max_deposit_41317(ctx, __arg_0)?
            };
            if (comparison::gt(&assets.clone(), &maxAssets.clone(), false)).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC4626ExceededMaxDeposit",
                    &[receiver.clone(), assets.clone(), maxAssets.clone()],
                ));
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
        Ok(Value::Default)
    }
    pub fn mint_41512(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut maxShares: Value = {
                let __arg_0 = receiver.clone();
                self.max_mint_41332(ctx, __arg_0)?
            };
            if (comparison::gt(&shares.clone(), &maxShares.clone(), false)).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC4626ExceededMaxMint",
                    &[receiver.clone(), shares.clone(), maxShares.clone()],
                ));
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
        Ok(Value::Default)
    }
    pub fn withdraw_41559(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut maxAssets: Value = {
                let __arg_0 = owner.clone();
                self.max_withdraw_41347(ctx, __arg_0)?
            };
            if (comparison::gt(&assets.clone(), &maxAssets.clone(), false)).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC4626ExceededMaxWithdraw",
                    &[owner.clone(), assets.clone(), maxAssets.clone()],
                ));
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
        Ok(Value::Default)
    }
    pub fn redeem_41606(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            let mut maxShares: Value = {
                let __arg_0 = owner.clone();
                self.max_redeem_41360(ctx, __arg_0)?
            };
            if (comparison::gt(&shares.clone(), &maxShares.clone(), false)).is_true() {
                return Err(abi::encode_custom_error(
                    "ERC4626ExceededMaxRedeem",
                    &[owner.clone(), shares.clone(), maxShares.clone()],
                ));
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
        Ok(Value::Default)
    }
    pub fn _convert_to_shares_41634(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut rounding: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = assets.clone();
                let __arg_1 = {
                    let __l = { self.total_supply_40550(ctx)? };
                    let __r = {
                        let __l = Value::int(256u16, {
                            let __s: &str = "10";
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
                        let __r = { self._decimals_offset_41788(ctx)? };
                        arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_2 = {
                    let __l = { self.total_assets_41270(ctx)? };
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
                let __arg_3 = rounding.clone();
                Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            });
        }
        Ok(Value::Default)
    }
    pub fn _convert_to_assets_41662(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut rounding: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            return Ok({
                let __arg_0 = shares.clone();
                let __arg_1 = {
                    let __l = { self.total_assets_41270(ctx)? };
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
                let __arg_2 = {
                    let __l = { self.total_supply_40550(ctx)? };
                    let __r = {
                        let __l = Value::int(256u16, {
                            let __s: &str = "10";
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
                        let __r = { self._decimals_offset_41788(ctx)? };
                        arithmetic::exp(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __arg_3 = rounding.clone();
                Math::mul_div_47221(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            });
        }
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
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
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
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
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
        }
        Ok(())
    }
    pub fn _transfer_in_41760(
        &mut self,
        ctx: &mut ExecCtx,
        mut from: Value,
        mut assets: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = { self.asset_41252(ctx)? };
                let __arg_1 = from.clone();
                let __arg_2 = cast::uint_to_address(&(Value::Address(ctx.this)))?;
                let __arg_3 = assets.clone();
                SafeERC20::safe_transfer_from_41895(ctx, __arg_0, __arg_1, __arg_2, __arg_3)?
            };
        }
        Ok(())
    }
    pub fn _transfer_out_41780(
        &mut self,
        ctx: &mut ExecCtx,
        mut to: Value,
        mut assets: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let __arg_0 = { self.asset_41252(ctx)? };
                let __arg_1 = to.clone();
                let __arg_2 = assets.clone();
                SafeERC20::safe_transfer_41864(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _decimals_offset_41788(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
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
    pub fn __ERC20_decimals_40541(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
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
                self._update_40784(ctx, __arg_0, __arg_1, __arg_2)?
            };
        }
        Ok(())
    }
    pub fn _update_40784(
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
                self._update_40784(ctx, __arg_0, __arg_1, __arg_2)?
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
                self._update_40784(ctx, __arg_0, __arg_1, __arg_2)?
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
                let __k0_117 = owner.clone();
                let __k1_118 = spender.clone();
                let mut __t0_119 =
                    mapping::value_mapping_get(&self.__ERC20__allowances.clone(), &__k0_117);
                let __val = value.clone();
                mapping::value_mapping_set(&mut __t0_119, &__k1_118, __val.clone());
                mapping::value_mapping_set(&mut self.__ERC20__allowances, &__k0_117, __t0_119);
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
}
