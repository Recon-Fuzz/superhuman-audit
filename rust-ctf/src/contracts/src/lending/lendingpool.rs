use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: erc4626 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: utils :: safeerc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: reentrancyguard :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: math :: math :: * ; pub use crate :: contracts :: src :: interfaces :: ilendingpool :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: ierc4626 :: * ; use crate :: contracts :: src :: interfaces :: ilendingmanager :: * ; use crate :: contracts :: src :: interfaces :: iflashloaner :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: erc20 :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: utils :: context :: * ; use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: interfaces :: draft_ierc6093 :: * ;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct LendingPool {
    pub __ERC20__balances: Value,
    pub __ERC20__allowances: Value,
    pub __ERC20__total_supply: Value,
    pub __ERC20__name: Value,
    pub __ERC20__symbol: Value,
    pub __ERC4626__asset: Value,
    pub __ERC4626__underlying_decimals: Value,
    pub __ReentrancyGuard__status: Value,
    pub rate_min: Value,
    pub rate_optimal: Value,
    pub rate_max: Value,
    pub util_optimal: Value,
    pub index: Value,
    pub last_update: Value,
    pub total_borrow_normalized: Value,
    pub lending_manager: Value,
    pub fee_beneficiary: Value,
    pub fee_percentage: Value,
    pub flashloan_contract: Value,
    pub pool_cash: Value,
    pub flashloan_amount: Value,
}
impl LendingPool {
    pub fn new() -> Self {
        Self {
            __ERC20__balances: mapping::value_mapping_default(),
            __ERC20__allowances: mapping::value_mapping_default(),
            __ERC20__total_supply: Value::uint(256u16, U256::ZERO),
            __ERC20__name: Value::String(String::new()),
            __ERC20__symbol: Value::String(String::new()),
            __ERC4626__asset: Value::Default,
            __ERC4626__underlying_decimals: Value::uint(8u16, U256::ZERO),
            __ReentrancyGuard__status: Value::uint(256u16, U256::ZERO),
            rate_min: Value::uint(256u16, U256::ZERO),
            rate_optimal: Value::uint(256u16, U256::ZERO),
            rate_max: Value::uint(256u16, U256::ZERO),
            util_optimal: Value::uint(256u16, U256::ZERO),
            index: Value::uint(256u16, U256::ZERO),
            last_update: Value::uint(256u16, U256::ZERO),
            total_borrow_normalized: Value::uint(256u16, U256::ZERO),
            lending_manager: Value::Default,
            fee_beneficiary: Value::Address(Address::ZERO),
            fee_percentage: Value::uint(256u16, U256::ZERO),
            flashloan_contract: Value::Default,
            pool_cash: Value::uint(256u16, U256::ZERO),
            flashloan_amount: Value::uint(256u16, U256::ZERO),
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
    pub fn __constructor(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
        mut name: Value,
        mut symbol: Value,
        mut _rateMin: Value,
        mut _rateOptimal: Value,
        mut _rateMax: Value,
        mut _utilOptimal: Value,
        mut _lendingManager: Value,
        mut _feeBeneficiary: Value,
        mut _feePercentage: Value,
        mut _flashloanContract: Value,
    ) -> EngineResult<()> {
        {
            let mut name_ = name.clone();
            let mut symbol_ = symbol.clone();
            {
                self.__ERC20__name = name_.clone();
                self.__ERC20__symbol = symbol_.clone();
            }
        }
        {
            let mut asset_ = asset.clone();
            {
                let __tup_45 = {
                    let __arg_0 = asset_.clone();
                    self.__ERC4626__try_get_asset_decimals_41105(ctx, __arg_0)?
                };
                let mut success = __tup_45.tuple_get(0usize);
                let mut assetDecimals = __tup_45.tuple_get(1usize);
                self.__ERC4626__underlying_decimals = if (success.clone()).is_true() {
                    assetDecimals.clone()
                } else {
                    Value::uint(256u16, U256::from_str_radix("18", 10).unwrap_or(U256::ZERO))
                };
                self.__ERC4626__asset = asset_.clone();
            }
        }
        {
            {
                self.__ReentrancyGuard__status = ReentrancyGuard::NOT_ENTERED();
            }
        }
        {
            if !(Value::Bool(
                (comparison::ge(&_rateMax.clone(), &_rateOptimal.clone(), false)).is_true()
                    && (comparison::ge(&_rateOptimal.clone(), &_rateMin.clone(), false)).is_true(),
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("LendingPool: Rate ordering invalid".to_string()).to_string_val(),
                ));
            };
            if !(Value::Bool(
                (comparison::ge(
                    &_utilOptimal.clone(),
                    &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    false,
                ))
                .is_true()
                    && (comparison::lt(
                        &_utilOptimal.clone(),
                        &Value::uint(
                            256u16,
                            U256::from_str_radix("1000000000000000000", 10).unwrap_or(U256::ZERO),
                        ),
                        false,
                    ))
                    .is_true(),
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("LendingPool: Invalid utilOptimal".to_string()).to_string_val(),
                ));
            };
            if !(comparison::le(
                &_feePercentage.clone(),
                &Value::uint(
                    256u16,
                    U256::from_str_radix("20000000000000000", 10).unwrap_or(U256::ZERO),
                ),
                false,
            ))
            .is_true()
            {
                return Err(Revert::error(
                    Value::String("LendingPool: Fee exceeds 2%".to_string()).to_string_val(),
                ));
            };
            self.rate_min = _rateMin.clone();
            self.rate_optimal = _rateOptimal.clone();
            self.rate_max = _rateMax.clone();
            self.util_optimal = _utilOptimal.clone();
            self.lending_manager = _lendingManager.clone();
            self.fee_beneficiary = _feeBeneficiary.clone();
            self.fee_percentage = _feePercentage.clone();
            self.flashloan_contract = _flashloanContract.clone();
            self.index = Value::uint(
                256u16,
                U256::from_str_radix("1000000000000000000", 10).unwrap_or(U256::ZERO),
            );
            self.last_update = ctx.block_timestamp();
            self.pool_cash =
                Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO));
        }
        Ok(())
    }
    pub fn is_flashloan_active_59223(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(comparison::gt(
                &self.flashloan_amount.clone(),
                &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                false,
            ));
        }
    }
    pub fn get_cash_59231(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(self.pool_cash.clone());
        }
    }
    pub fn get_annual_rate_59312(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let mut annualRate = Value::uint(256u16, U256::ZERO);
        {
            let mut poolCash: Value = self.pool_cash.clone();
            let mut currentDebt: Value = {
                let __l = {
                    let __l = self.total_borrow_normalized.clone();
                    let __r = self.index.clone();
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                };
                let __r = Value::uint(
                    256u16,
                    U256::from_str_radix("1000000000000000000", 10).unwrap_or(U256::ZERO),
                );
                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
            };
            let mut totalSupplied: Value = {
                let __l = poolCash.clone();
                let __r = currentDebt.clone();
                arithmetic::add(ctx, &__l, &__r, 256u16, false)?
            };
            let mut utilization: Value = if (comparison::gt(
                &totalSupplied.clone(),
                &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                false,
            ))
            .is_true()
            {
                {
                    let __l = {
                        let __l = currentDebt.clone();
                        let __r = Value::uint(
                            256u16,
                            U256::from_str_radix("1000000000000000000", 10).unwrap_or(U256::ZERO),
                        );
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = totalSupplied.clone();
                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                }
            } else {
                Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))
            };
            if (comparison::le(&utilization.clone(), &self.util_optimal.clone(), false)).is_true() {
                annualRate = {
                    let __l = self.rate_min.clone();
                    let __r = {
                        let __l = {
                            let __l = {
                                let __l = self.rate_optimal.clone();
                                let __r = self.rate_min.clone();
                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                            };
                            let __r = utilization.clone();
                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                        };
                        let __r = self.util_optimal.clone();
                        arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
            } else {
                annualRate = {
                    let __l = self.rate_optimal.clone();
                    let __r = {
                        let __l = {
                            let __l = {
                                let __l = self.rate_max.clone();
                                let __r = self.rate_optimal.clone();
                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                            };
                            let __r = {
                                let __l = utilization.clone();
                                let __r = self.util_optimal.clone();
                                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                            };
                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                        };
                        let __r = {
                            let __l = Value::uint(
                                256u16,
                                U256::from_str_radix("1000000000000000000", 10)
                                    .unwrap_or(U256::ZERO),
                            );
                            let __r = self.util_optimal.clone();
                            arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                        };
                        arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
            }
            return Ok(annualRate.clone());
        }
        Ok(annualRate)
    }
    pub fn rpow_59362(
        &mut self,
        ctx: &mut ExecCtx,
        mut x: Value,
        mut n: Value,
        mut base: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        let mut result = Value::uint(256u16, U256::ZERO);
        {
            result = base.clone();
            while {
                let __c = comparison::gt(
                    &n.clone(),
                    &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    false,
                );
                __c.is_true()
            }  {
                if (comparison::eq(
                    &bitwise::and(
                        &n.clone(),
                        &Value::uint(256u16, U256::from_str_radix("1", 10).unwrap_or(U256::ZERO)),
                        256u16,
                    ),
                    &Value::uint(256u16, U256::from_str_radix("1", 10).unwrap_or(U256::ZERO)),
                ))
                .is_true()
                {
                    result = {
                        let __l = {
                            let __l = result.clone();
                            let __r = x.clone();
                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                        };
                        let __r = base.clone();
                        arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                    };
                }
                x = {
                    let __l = {
                        let __l = x.clone();
                        let __r = x.clone();
                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                    };
                    let __r = base.clone();
                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                };
                n = bitwise::shr(
                    &n.clone(),
                    &Value::uint(256u16, U256::from_str_radix("1", 10).unwrap_or(U256::ZERO)),
                    256u16,
                );
            }
        }
        Ok(result)
    }
    pub fn ln1p_59401(&mut self, ctx: &mut ExecCtx, mut x: Value) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            let mut x2: Value = {
                let __l = {
                    let __l = x.clone();
                    let __r = x.clone();
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                };
                let __r = Value::uint(
                    256u16,
                    U256::from_str_radix("1000000000000000000", 10).unwrap_or(U256::ZERO),
                );
                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
            };
            let mut x3: Value = {
                let __l = {
                    let __l = x2.clone();
                    let __r = x.clone();
                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                };
                let __r = Value::uint(
                    256u16,
                    U256::from_str_radix("1000000000000000000", 10).unwrap_or(U256::ZERO),
                );
                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
            };
            return Ok({
                let __l = {
                    let __l = x.clone();
                    let __r = {
                        let __l = x3.clone();
                        let __r = Value::uint(
                            256u16,
                            U256::from_str_radix("3", 10).unwrap_or(U256::ZERO),
                        );
                        arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                    };
                    arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                };
                let __r = {
                    let __l = x2.clone();
                    let __r =
                        Value::uint(256u16, U256::from_str_radix("2", 10).unwrap_or(U256::ZERO));
                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                };
                arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
            });
        }
    }
    pub fn update_index_59536(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                if !(Value::Bool(!({ self.is_flashloan_active_59223(ctx)? }).is_true())).is_true() {
                    return Err(Revert::error(
                        Value::String(
                            "LendingPool: Operation not allowed during flashloan".to_string(),
                        )
                        .to_string_val(),
                    ));
                };
                {
                    let mut timeElapsed: Value = {
                        let __l = ctx.block_timestamp();
                        let __r = self.last_update.clone();
                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                    };
                    if (comparison::eq(
                        &timeElapsed.clone(),
                        &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                    ))
                    .is_true()
                    {
                        return Ok(());
                    }
                    let mut poolCash: Value = self.pool_cash.clone();
                    let mut currentDebt: Value = {
                        let __l = {
                            let __l = self.total_borrow_normalized.clone();
                            let __r = self.index.clone();
                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                        };
                        let __r = Value::uint(
                            256u16,
                            U256::from_str_radix("1000000000000000000", 10).unwrap_or(U256::ZERO),
                        );
                        arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                    };
                    let mut totalSupplied: Value = {
                        let __l = poolCash.clone();
                        let __r = currentDebt.clone();
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    };
                    let mut utilization: Value = if (comparison::gt(
                        &totalSupplied.clone(),
                        &Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO)),
                        false,
                    ))
                    .is_true()
                    {
                        {
                            let __l = {
                                let __l = currentDebt.clone();
                                let __r = Value::uint(
                                    256u16,
                                    U256::from_str_radix("1000000000000000000", 10)
                                        .unwrap_or(U256::ZERO),
                                );
                                arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                            };
                            let __r = totalSupplied.clone();
                            arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                        }
                    } else {
                        Value::uint(256u16, U256::from_str_radix("0", 10).unwrap_or(U256::ZERO))
                    };
                    let mut annualRate: Value = Value::uint(256u16, U256::ZERO);
                    if (comparison::le(&utilization.clone(), &self.util_optimal.clone(), false))
                        .is_true()
                    {
                        annualRate = {
                            let __l = self.rate_min.clone();
                            let __r = {
                                let __l = {
                                    let __l = {
                                        let __l = self.rate_optimal.clone();
                                        let __r = self.rate_min.clone();
                                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                    };
                                    let __r = utilization.clone();
                                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                                };
                                let __r = self.util_optimal.clone();
                                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                            };
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        };
                    } else {
                        annualRate = {
                            let __l = self.rate_optimal.clone();
                            let __r = {
                                let __l = {
                                    let __l = {
                                        let __l = self.rate_max.clone();
                                        let __r = self.rate_optimal.clone();
                                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                    };
                                    let __r = {
                                        let __l = utilization.clone();
                                        let __r = self.util_optimal.clone();
                                        arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                    };
                                    arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                                };
                                let __r = {
                                    let __l = Value::uint(
                                        256u16,
                                        U256::from_str_radix("1000000000000000000", 10)
                                            .unwrap_or(U256::ZERO),
                                    );
                                    let __r = self.util_optimal.clone();
                                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                };
                                arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                            };
                            arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                        };
                    }
                    let mut perSecondLogRate: Value = {
                        let __arg_0 = annualRate.clone();
                        self.ln1p_59401(ctx, __arg_0)?
                    };
                    let mut perSecondRate: Value = {
                        let __l = perSecondLogRate.clone();
                        let __r = Value::uint(
                            256u16,
                            U256::from_str_radix("31536000", 10).unwrap_or(U256::ZERO),
                        );
                        arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                    };
                    let mut perSecondFactor: Value = {
                        let __l = Value::uint(
                            256u16,
                            U256::from_str_radix("1000000000000000000", 10).unwrap_or(U256::ZERO),
                        );
                        let __r = perSecondRate.clone();
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    };
                    let mut compoundedFactor: Value = {
                        let __arg_0 = perSecondFactor.clone();
                        let __arg_1 = timeElapsed.clone();
                        let __arg_2 = Value::uint(
                            256u16,
                            U256::from_str_radix("1000000000000000000", 10).unwrap_or(U256::ZERO),
                        );
                        self.rpow_59362(ctx, __arg_0, __arg_1, __arg_2)?
                    };
                    self.index = {
                        let __l = {
                            let __l = self.index.clone();
                            let __r = compoundedFactor.clone();
                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                        };
                        let __r = Value::uint(
                            256u16,
                            U256::from_str_radix("1000000000000000000", 10).unwrap_or(U256::ZERO),
                        );
                        arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                    };
                    self.last_update = ctx.block_timestamp();
                }
            }
        }
        Ok(())
    }
    pub fn total_assets_59565(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                if !(Value::Bool(!({ self.is_flashloan_active_59223(ctx)? }).is_true())).is_true() {
                    return Err(Revert::error(
                        Value::String(
                            "LendingPool: Operation not allowed during flashloan".to_string(),
                        )
                        .to_string_val(),
                    ));
                };
                {
                    let mut poolCash: Value = self.pool_cash.clone();
                    let mut currentDebt: Value = {
                        let __l = {
                            let __l = self.total_borrow_normalized.clone();
                            let __r = self.index.clone();
                            arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                        };
                        let __r = Value::uint(
                            256u16,
                            U256::from_str_radix("1000000000000000000", 10).unwrap_or(U256::ZERO),
                        );
                        arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                    };
                    return Ok({
                        let __l = poolCash.clone();
                        let __r = currentDebt.clone();
                        arithmetic::add(ctx, &__l, &__r, 256u16, false)?
                    });
                }
            }
        }
        Ok(Default::default())
    }
    pub fn borrow_59618(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
        mut to: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        {
                            if !(Value::Bool(!({ self.is_flashloan_active_59223(ctx)? }).is_true()))
                                .is_true()
                            {
                                return Err(Revert::error(
                                    Value::String(
                                        "LendingPool: Operation not allowed during flashloan"
                                            .to_string(),
                                    )
                                    .to_string_val(),
                                ));
                            };
                            {
                                {
                                    if !(comparison::eq(
                                        &ctx.msg_sender(),
                                        &cast::uint_to_address(&(self.lending_manager.clone()))?,
                                    ))
                                    .is_true()
                                    {
                                        return Err(Revert::error(
                                            Value::String(
                                                "LendingPool: Caller is not lending manager"
                                                    .to_string(),
                                            )
                                            .to_string_val(),
                                        ));
                                    };
                                    {
                                        {
                                            self.update_index_59536(ctx)?
                                        };
                                        if !(comparison::le(
                                            &amount.clone(),
                                            &self.pool_cash.clone(),
                                            false,
                                        ))
                                        .is_true()
                                        {
                                            return Err(Revert::error(
                                                Value::String(
                                                    "LendingPool: Insufficient liquidity"
                                                        .to_string(),
                                                )
                                                .to_string_val(),
                                            ));
                                        };
                                        let mut normalizedDebt: Value = {
                                            let __arg_0 = amount.clone();
                                            let __arg_1 = Value::uint(
                                                256u16,
                                                U256::from_str_radix("1000000000000000000", 10)
                                                    .unwrap_or(U256::ZERO),
                                            );
                                            let __arg_2 = self.index.clone();
                                            let __arg_3 = Value::Enum(Math::Rounding::Ceil);
                                            Math::mul_div_45484(
                                                ctx, __arg_0, __arg_1, __arg_2, __arg_3,
                                            )?
                                        };
                                        self.total_borrow_normalized = {
                                            let __rhs = normalizedDebt.clone();
                                            arithmetic::add(
                                                ctx,
                                                &self.total_borrow_normalized.clone(),
                                                &__rhs,
                                                256u16,
                                                false,
                                            )?
                                        };
                                        self.pool_cash = {
                                            let __rhs = amount.clone();
                                            arithmetic::sub(
                                                ctx,
                                                &self.pool_cash.clone(),
                                                &__rhs,
                                                256u16,
                                                false,
                                            )?
                                        };
                                        {
                                            let __arg_0 = { self.asset_41132(ctx)? };
                                            let __arg_1 = to.clone();
                                            let __arg_2 = amount.clone();
                                            SafeERC20::safe_transfer_41715(
                                                ctx, __arg_0, __arg_1, __arg_2,
                                            )?
                                        };
                                    }
                                }
                            }
                        }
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
    pub fn repay_59676(&mut self, ctx: &mut ExecCtx, mut amount: Value) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        {
                            if !(Value::Bool(!({ self.is_flashloan_active_59223(ctx)? }).is_true()))
                                .is_true()
                            {
                                return Err(Revert::error(
                                    Value::String(
                                        "LendingPool: Operation not allowed during flashloan"
                                            .to_string(),
                                    )
                                    .to_string_val(),
                                ));
                            };
                            {
                                {
                                    if !(comparison::eq(
                                        &ctx.msg_sender(),
                                        &cast::uint_to_address(&(self.lending_manager.clone()))?,
                                    ))
                                    .is_true()
                                    {
                                        return Err(Revert::error(
                                            Value::String(
                                                "LendingPool: Caller is not lending manager"
                                                    .to_string(),
                                            )
                                            .to_string_val(),
                                        ));
                                    };
                                    {
                                        {
                                            self.update_index_59536(ctx)?
                                        };
                                        {
                                            let __arg_0 = { self.asset_41132(ctx)? };
                                            let __arg_1 = ctx.msg_sender();
                                            let __arg_2 =
                                                cast::uint_to_address(&(Value::Address(ctx.this)))?;
                                            let __arg_3 = amount.clone();
                                            SafeERC20::safe_transfer_from_41742(
                                                ctx, __arg_0, __arg_1, __arg_2, __arg_3,
                                            )?
                                        };
                                        self.pool_cash = {
                                            let __rhs = amount.clone();
                                            arithmetic::add(
                                                ctx,
                                                &self.pool_cash.clone(),
                                                &__rhs,
                                                256u16,
                                                false,
                                            )?
                                        };
                                        let mut normalizedRepay: Value = {
                                            let __arg_0 = amount.clone();
                                            let __arg_1 = Value::uint(
                                                256u16,
                                                U256::from_str_radix("1000000000000000000", 10)
                                                    .unwrap_or(U256::ZERO),
                                            );
                                            let __arg_2 = self.index.clone();
                                            let __arg_3 = Value::Enum(Math::Rounding::Floor);
                                            Math::mul_div_45484(
                                                ctx, __arg_0, __arg_1, __arg_2, __arg_3,
                                            )?
                                        };
                                        if (comparison::gt(
                                            &normalizedRepay.clone(),
                                            &self.total_borrow_normalized.clone(),
                                            false,
                                        ))
                                        .is_true()
                                        {
                                            normalizedRepay = self.total_borrow_normalized.clone();
                                        }
                                        self.total_borrow_normalized = {
                                            let __rhs = normalizedRepay.clone();
                                            arithmetic::sub(
                                                ctx,
                                                &self.total_borrow_normalized.clone(),
                                                &__rhs,
                                                256u16,
                                                false,
                                            )?
                                        };
                                    }
                                }
                            }
                        }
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
    pub fn mint_59710(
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
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        {
                            if !(Value::Bool(!({ self.is_flashloan_active_59223(ctx)? }).is_true()))
                                .is_true()
                            {
                                return Err(Revert::error(
                                    Value::String(
                                        "LendingPool: Operation not allowed during flashloan"
                                            .to_string(),
                                    )
                                    .to_string_val(),
                                ));
                            };
                            {
                                {
                                    self.update_index_59536(ctx)?
                                };
                                assets = self.__ERC4626_mint_41395(
                                    ctx,
                                    shares.clone(),
                                    receiver.clone(),
                                )?;
                                self.pool_cash = {
                                    let __rhs = assets.clone();
                                    arithmetic::add(
                                        ctx,
                                        &self.pool_cash.clone(),
                                        &__rhs,
                                        256u16,
                                        false,
                                    )?
                                };
                                break '__mod_body Some(Ok(assets.clone()));
                            }
                        }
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
        Ok(assets)
    }
    pub fn deposit_59744(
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
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        {
                            if !(Value::Bool(!({ self.is_flashloan_active_59223(ctx)? }).is_true()))
                                .is_true()
                            {
                                return Err(Revert::error(
                                    Value::String(
                                        "LendingPool: Operation not allowed during flashloan"
                                            .to_string(),
                                    )
                                    .to_string_val(),
                                ));
                            };
                            {
                                {
                                    self.update_index_59536(ctx)?
                                };
                                shares = self.__ERC4626_deposit_41351(
                                    ctx,
                                    assets.clone(),
                                    receiver.clone(),
                                )?;
                                self.pool_cash = {
                                    let __rhs = assets.clone();
                                    arithmetic::add(
                                        ctx,
                                        &self.pool_cash.clone(),
                                        &__rhs,
                                        256u16,
                                        false,
                                    )?
                                };
                                break '__mod_body Some(Ok(shares.clone()));
                            }
                        }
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
        Ok(shares)
    }
    pub fn withdraw_59817(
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
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        {
                            if !(Value::Bool(!({ self.is_flashloan_active_59223(ctx)? }).is_true()))
                                .is_true()
                            {
                                return Err(Revert::error(
                                    Value::String(
                                        "LendingPool: Operation not allowed during flashloan"
                                            .to_string(),
                                    )
                                    .to_string_val(),
                                ));
                            };
                            {
                                {
                                    self.update_index_59536(ctx)?
                                };
                                let mut fee: Value = {
                                    let __l = {
                                        let __l = assets.clone();
                                        let __r = self.fee_percentage.clone();
                                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                                    };
                                    let __r = Value::uint(
                                        256u16,
                                        U256::from_str_radix("1000000000000000000", 10)
                                            .unwrap_or(U256::ZERO),
                                    );
                                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                                };
                                let mut netAssets: Value = {
                                    let __l = assets.clone();
                                    let __r = fee.clone();
                                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                };
                                shares = self.__ERC4626_withdraw_41442(
                                    ctx,
                                    assets.clone(),
                                    cast::uint_to_address(&(Value::Address(ctx.this)))?,
                                    owner.clone(),
                                )?;
                                self.pool_cash = {
                                    let __rhs = assets.clone();
                                    arithmetic::sub(
                                        ctx,
                                        &self.pool_cash.clone(),
                                        &__rhs,
                                        256u16,
                                        false,
                                    )?
                                };
                                {
                                    let __arg_0 = { self.asset_41132(ctx)? };
                                    let __arg_1 = receiver.clone();
                                    let __arg_2 = netAssets.clone();
                                    SafeERC20::safe_transfer_41715(ctx, __arg_0, __arg_1, __arg_2)?
                                };
                                {
                                    let __arg_0 = { self.asset_41132(ctx)? };
                                    let __arg_1 = self.fee_beneficiary.clone();
                                    let __arg_2 = fee.clone();
                                    SafeERC20::safe_transfer_41715(ctx, __arg_0, __arg_1, __arg_2)?
                                };
                                break '__mod_body Some(Ok(shares.clone()));
                            }
                        }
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
        Ok(shares)
    }
    pub fn redeem_59890(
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
            {
                {
                    self.__ReentrancyGuard__non_reentrant_before_43462(ctx)?
                };
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = '__mod_body: {
                    {
                        {
                            if !(Value::Bool(!({ self.is_flashloan_active_59223(ctx)? }).is_true()))
                                .is_true()
                            {
                                return Err(Revert::error(
                                    Value::String(
                                        "LendingPool: Operation not allowed during flashloan"
                                            .to_string(),
                                    )
                                    .to_string_val(),
                                ));
                            };
                            {
                                {
                                    self.update_index_59536(ctx)?
                                };
                                assets = self.__ERC4626_redeem_41489(
                                    ctx,
                                    shares.clone(),
                                    cast::uint_to_address(&(Value::Address(ctx.this)))?,
                                    owner.clone(),
                                )?;
                                let mut fee: Value = {
                                    let __l = {
                                        let __l = assets.clone();
                                        let __r = self.fee_percentage.clone();
                                        arithmetic::mul(ctx, &__l, &__r, 256u16, false)?
                                    };
                                    let __r = Value::uint(
                                        256u16,
                                        U256::from_str_radix("1000000000000000000", 10)
                                            .unwrap_or(U256::ZERO),
                                    );
                                    arithmetic::div(ctx, &__l, &__r, 256u16, false)?
                                };
                                let mut netAssets: Value = {
                                    let __l = assets.clone();
                                    let __r = fee.clone();
                                    arithmetic::sub(ctx, &__l, &__r, 256u16, false)?
                                };
                                self.pool_cash = {
                                    let __rhs = assets.clone();
                                    arithmetic::sub(
                                        ctx,
                                        &self.pool_cash.clone(),
                                        &__rhs,
                                        256u16,
                                        false,
                                    )?
                                };
                                {
                                    let __arg_0 = { self.asset_41132(ctx)? };
                                    let __arg_1 = receiver.clone();
                                    let __arg_2 = netAssets.clone();
                                    SafeERC20::safe_transfer_41715(ctx, __arg_0, __arg_1, __arg_2)?
                                };
                                {
                                    let __arg_0 = { self.asset_41132(ctx)? };
                                    let __arg_1 = self.fee_beneficiary.clone();
                                    let __arg_2 = fee.clone();
                                    SafeERC20::safe_transfer_41715(ctx, __arg_0, __arg_1, __arg_2)?
                                };
                                break '__mod_body Some(Ok(assets.clone()));
                            }
                        }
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
        Ok(assets)
    }
    pub fn flashloan_withdraw_59930(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                if !(comparison::eq(
                    &ctx.msg_sender(),
                    &cast::uint_to_address(&(self.flashloan_contract.clone()))?,
                ))
                .is_true()
                {
                    return Err(Revert::error(
                        Value::String("LendingPool: Caller is not flashloan contract".to_string())
                            .to_string_val(),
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
                                if !(comparison::le(
                                    &amount.clone(),
                                    &self.pool_cash.clone(),
                                    false,
                                ))
                                .is_true()
                                {
                                    return Err(Revert::error(
                                        Value::String(
                                            "LendingPool: Not enough cash for flashloan"
                                                .to_string(),
                                        )
                                        .to_string_val(),
                                    ));
                                };
                                self.flashloan_amount = {
                                    let __rhs = amount.clone();
                                    arithmetic::add(
                                        ctx,
                                        &self.flashloan_amount.clone(),
                                        &__rhs,
                                        256u16,
                                        false,
                                    )?
                                };
                                self.pool_cash = {
                                    let __rhs = amount.clone();
                                    arithmetic::sub(
                                        ctx,
                                        &self.pool_cash.clone(),
                                        &__rhs,
                                        256u16,
                                        false,
                                    )?
                                };
                                {
                                    let __arg_0 = { self.asset_41132(ctx)? };
                                    let __arg_1 = ctx.msg_sender();
                                    let __arg_2 = amount.clone();
                                    SafeERC20::safe_transfer_41715(ctx, __arg_0, __arg_1, __arg_2)?
                                };
                                break '__mod_body Some(Ok(amount.clone()));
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
        Ok(Default::default())
    }
    pub fn flashloan_return_59949(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<()> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            {
                if !(comparison::eq(
                    &ctx.msg_sender(),
                    &cast::uint_to_address(&(self.flashloan_contract.clone()))?,
                ))
                .is_true()
                {
                    return Err(Revert::error(
                        Value::String("LendingPool: Caller is not flashloan contract".to_string())
                            .to_string_val(),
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
                                self.pool_cash = {
                                    let __rhs = amount.clone();
                                    arithmetic::add(
                                        ctx,
                                        &self.pool_cash.clone(),
                                        &__rhs,
                                        256u16,
                                        false,
                                    )?
                                };
                                self.flashloan_amount = {
                                    let __rhs = amount.clone();
                                    arithmetic::sub(
                                        ctx,
                                        &self.flashloan_amount.clone(),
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
        Ok(())
    }
    pub fn rate_min_63107(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_rate_min());
    }
    pub fn rate_optimal_63112(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_rate_optimal());
    }
    pub fn rate_max_63117(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_rate_max());
    }
    pub fn util_optimal_63122(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_util_optimal());
    }
    pub fn index_63127(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_index());
    }
    pub fn last_update_63132(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_last_update());
    }
    pub fn total_borrow_normalized_63137(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_total_borrow_normalized());
    }
    pub fn lending_manager_63143(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_lending_manager());
    }
    pub fn fee_beneficiary_63148(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_fee_beneficiary());
    }
    pub fn fee_percentage_63153(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_fee_percentage());
    }
    pub fn flashloan_contract_63159(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Ok(self.__get_flashloan_contract());
    }
    pub fn __ILendingPool_get_cash_63164(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "getCash")));
    }
    pub fn __ILendingPool_get_annual_rate_63169(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getAnnualRate"
        )));
    }
    pub fn __ILendingPool_update_index_63172(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "updateIndex")));
        Ok(())
    }
    pub fn __ILendingPool_borrow_63179(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
        mut to: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "borrow")));
        Ok(())
    }
    pub fn __ILendingPool_repay_63184(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "repay")));
        Ok(())
    }
    pub fn __ILendingPool_flashloan_withdraw_63191(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "flashloanWithdraw"
        )));
    }
    pub fn __ILendingPool_flashloan_return_63196(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "flashloanReturn"
        )));
        Ok(())
    }
    pub fn __ILendingPool_is_flashloan_active_63201(
        &mut self,
        ctx: &mut ExecCtx,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "isFlashloanActive"
        )));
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
    pub fn __ERC4626__try_get_asset_decimals_41105(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset_: Value,
    ) -> EngineResult<Value> {
        let mut ok = Value::Bool(false);
        let mut assetDecimals = Value::uint(8u16, U256::ZERO);
        {
            let __tup_46 = {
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
            let mut success = __tup_46.tuple_get(0usize);
            let mut encodedDecimals = __tup_46.tuple_get(1usize);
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
    pub fn max_deposit_41197(
        &mut self,
        ctx: &mut ExecCtx,
        mut _param_41185: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
        {
            return Ok(Value::uint(256, U256::MAX));
        }
    }
    pub fn max_mint_41212(
        &mut self,
        ctx: &mut ExecCtx,
        mut _param_41200: Value,
    ) -> EngineResult<Value> {
        if ctx.msg_value().to_u256() > U256::ZERO {
            return Err(Revert::error("non-payable function received ether"));
        }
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
                self.max_deposit_41197(ctx, __arg_0)?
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
                self.max_mint_41212(ctx, __arg_0)?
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
                    let __l = { self.total_assets_59565(ctx)? };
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
                    let __l = { self.total_assets_59565(ctx)? };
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
                let __k0_47 = owner.clone();
                let __k1_48 = spender.clone();
                let mut __t0_49 =
                    mapping::value_mapping_get(&self.__ERC20__allowances.clone(), &__k0_47);
                let __val = value.clone();
                mapping::value_mapping_set(&mut __t0_49, &__k1_48, __val.clone());
                mapping::value_mapping_set(&mut self.__ERC20__allowances, &__k0_47, __t0_49);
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
    pub fn ERROR_REENTRANCYGUARDREENTRANTCALL() -> [u8; 4] {
        abi::function_selector("ReentrancyGuardReentrantCall()")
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
    pub fn __get_rate_min(&self) -> Value {
        self.rate_min.clone()
    }
    pub fn __get_rate_optimal(&self) -> Value {
        self.rate_optimal.clone()
    }
    pub fn __get_rate_max(&self) -> Value {
        self.rate_max.clone()
    }
    pub fn __get_util_optimal(&self) -> Value {
        self.util_optimal.clone()
    }
    pub fn __get_index(&self) -> Value {
        self.index.clone()
    }
    pub fn __get_last_update(&self) -> Value {
        self.last_update.clone()
    }
    pub fn __get_total_borrow_normalized(&self) -> Value {
        self.total_borrow_normalized.clone()
    }
    pub fn __get_lending_manager(&self) -> Value {
        self.lending_manager.clone()
    }
    pub fn __get_fee_beneficiary(&self) -> Value {
        self.fee_beneficiary.clone()
    }
    pub fn __get_fee_percentage(&self) -> Value {
        self.fee_percentage.clone()
    }
    pub fn __get_flashloan_contract(&self) -> Value {
        self.flashloan_contract.clone()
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
            [64u8, 130u8, 10u8, 111u8] => {
                let __result = self.is_flashloan_active_59223(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [59u8, 29u8, 33u8, 162u8] => {
                let __result = self.get_cash_59231(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [13u8, 73u8, 242u8, 46u8] => {
                let __result = self.get_annual_rate_59312(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [185u8, 244u8, 18u8, 176u8] => {
                self.update_index_59536(ctx)?;
                Ok(vec![])
            }
            [1u8, 225u8, 209u8, 20u8] => {
                let __result = self.total_assets_59565(ctx)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [75u8, 63u8, 209u8, 72u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                self.borrow_59618(ctx, __p0, __p1)?;
                Ok(vec![])
            }
            [55u8, 31u8, 216u8, 230u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.repay_59676(ctx, __p0)?;
                Ok(vec![])
            }
            [148u8, 191u8, 128u8, 77u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.mint_59710(ctx, __p0, __p1)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [110u8, 85u8, 63u8, 101u8] => {
                let __types = vec![abi::AbiType::Uint(256u16), abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __p1 = __decoded[1usize].clone();
                let __result = self.deposit_59744(ctx, __p0, __p1)?;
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
                let __result = self.withdraw_59817(ctx, __p0, __p1, __p2)?;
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
                let __result = self.redeem_59890(ctx, __p0, __p1, __p2)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [175u8, 142u8, 147u8, 146u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.flashloan_withdraw_59930(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [117u8, 221u8, 253u8, 79u8] => {
                let __types = vec![abi::AbiType::Uint(256u16)];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                self.flashloan_return_59949(ctx, __p0)?;
                Ok(vec![])
            }
            [155u8, 5u8, 40u8, 226u8] => {
                let __result = self.__get_rate_min();
                Ok(abi::abi_encode_return(&__result))
            }
            [89u8, 139u8, 86u8, 0u8] => {
                let __result = self.__get_rate_optimal();
                Ok(abi::abi_encode_return(&__result))
            }
            [222u8, 182u8, 112u8, 85u8] => {
                let __result = self.__get_rate_max();
                Ok(abi::abi_encode_return(&__result))
            }
            [242u8, 210u8, 22u8, 126u8] => {
                let __result = self.__get_util_optimal();
                Ok(abi::abi_encode_return(&__result))
            }
            [41u8, 134u8, 192u8, 229u8] => {
                let __result = self.__get_index();
                Ok(abi::abi_encode_return(&__result))
            }
            [192u8, 70u8, 55u8, 17u8] => {
                let __result = self.__get_last_update();
                Ok(abi::abi_encode_return(&__result))
            }
            [208u8, 148u8, 44u8, 81u8] => {
                let __result = self.__get_total_borrow_normalized();
                Ok(abi::abi_encode_return(&__result))
            }
            [158u8, 59u8, 119u8, 175u8] => {
                let __result = self.__get_lending_manager();
                Ok(abi::abi_encode_return(&__result))
            }
            [73u8, 47u8, 179u8, 67u8] => {
                let __result = self.__get_fee_beneficiary();
                Ok(abi::abi_encode_return(&__result))
            }
            [160u8, 1u8, 236u8, 221u8] => {
                let __result = self.__get_fee_percentage();
                Ok(abi::abi_encode_return(&__result))
            }
            [66u8, 63u8, 189u8, 180u8] => {
                let __result = self.__get_flashloan_contract();
                Ok(abi::abi_encode_return(&__result))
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
            [64u8, 45u8, 38u8, 125u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.max_deposit_41197(ctx, __p0)?;
                Ok(abi::abi_encode_return(&__result))
            }
            [198u8, 61u8, 117u8, 182u8] => {
                let __types = vec![abi::AbiType::Address];
                let __decoded = abi::abi_decode(__params, &__types)?;
                let __p0 = __decoded[0usize].clone();
                let __result = self.max_mint_41212(ctx, __p0)?;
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
impl calls::CallHandler for LendingPool {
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
impl recon_transpile::dsl::Constructable for LendingPool {
    fn construct(&mut self, ctx: &mut ExecCtx, args: Vec<Value>) -> EngineResult<()> {
        self.__constructor(
            ctx,
            args[0].clone(),
            args[1].clone(),
            args[2].clone(),
            args[3].clone(),
            args[4].clone(),
            args[5].clone(),
            args[6].clone(),
            args[7].clone(),
            args[8].clone(),
            args[9].clone(),
            args[10].clone(),
        )
    }
}
impl Default for LendingPool {
    fn default() -> Self {
        Self::new()
    }
}
pub struct LendingPoolApi {
    pub addr: Address,
}
impl recon_transpile::dsl::ContractApi for LendingPoolApi {
    type Handler = LendingPool;
    fn at(addr: Address) -> Self {
        Self { addr }
    }
    fn address(&self) -> Address {
        self.addr
    }
}
impl LendingPoolApi {
    pub fn is_flashloan_active(&self) -> recon_transpile::dsl::TypedCallBuilder<bool> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "isFlashloanActive()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_cash(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getCash()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn get_annual_rate(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "getAnnualRate()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn update_index(&self) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "updateIndex()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn total_assets(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "totalAssets()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn borrow(&self, p0: U256, p1: Address) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "borrow(uint256,address)")
            .args(vec![
                sol_sym_engine::value::IntoValue::into_value(p0),
                sol_sym_engine::value::IntoValue::into_value(p1),
            ]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn repay(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "repay(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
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
    pub fn deposit(&self, p0: U256, p1: Address) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "deposit(uint256,address)")
            .args(vec![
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
    pub fn flashloan_withdraw(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "flashloanWithdraw(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn flashloan_return(&self, p0: U256) -> recon_transpile::dsl::TypedCallBuilder<()> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "flashloanReturn(uint256)")
            .args(vec![sol_sym_engine::value::IntoValue::into_value(p0)]);
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn rate_min(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "rateMin()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn rate_optimal(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "rateOptimal()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn rate_max(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "rateMax()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn util_optimal(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "utilOptimal()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn index(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "index()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn last_update(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "lastUpdate()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn total_borrow_normalized(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "totalBorrowNormalized()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn lending_manager(&self) -> recon_transpile::dsl::TypedCallBuilder<Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "lendingManager()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn fee_beneficiary(&self) -> recon_transpile::dsl::TypedCallBuilder<Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "feeBeneficiary()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn fee_percentage(&self) -> recon_transpile::dsl::TypedCallBuilder<U256> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "feePercentage()");
        recon_transpile::dsl::TypedCallBuilder::new(__cb)
    }
    pub fn flashloan_contract(&self) -> recon_transpile::dsl::TypedCallBuilder<Address> {
        let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, "flashloanContract()");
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
