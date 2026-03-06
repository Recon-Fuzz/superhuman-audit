use crate::*;
pub mod Panic {
    use super::*;
    #[allow(non_snake_case)]
    pub fn GENERIC() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(
                256u16,
                I256::from_raw(U256::from_str_radix("00", 16).unwrap()),
            ))
        })()
        .expect("constant evaluation failed")
    }
    #[allow(non_snake_case)]
    pub fn ASSERT() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(
                256u16,
                I256::from_raw(U256::from_str_radix("01", 16).unwrap()),
            ))
        })()
        .expect("constant evaluation failed")
    }
    #[allow(non_snake_case)]
    pub fn UNDER_OVERFLOW() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(
                256u16,
                I256::from_raw(U256::from_str_radix("11", 16).unwrap()),
            ))
        })()
        .expect("constant evaluation failed")
    }
    #[allow(non_snake_case)]
    pub fn DIVISION_BY_ZERO() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(
                256u16,
                I256::from_raw(U256::from_str_radix("12", 16).unwrap()),
            ))
        })()
        .expect("constant evaluation failed")
    }
    #[allow(non_snake_case)]
    pub fn ENUM_CONVERSION_ERROR() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(
                256u16,
                I256::from_raw(U256::from_str_radix("21", 16).unwrap()),
            ))
        })()
        .expect("constant evaluation failed")
    }
    #[allow(non_snake_case)]
    pub fn STORAGE_ENCODING_ERROR() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(
                256u16,
                I256::from_raw(U256::from_str_radix("22", 16).unwrap()),
            ))
        })()
        .expect("constant evaluation failed")
    }
    #[allow(non_snake_case)]
    pub fn EMPTY_ARRAY_POP() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(
                256u16,
                I256::from_raw(U256::from_str_radix("31", 16).unwrap()),
            ))
        })()
        .expect("constant evaluation failed")
    }
    #[allow(non_snake_case)]
    pub fn ARRAY_OUT_OF_BOUNDS() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(
                256u16,
                I256::from_raw(U256::from_str_radix("32", 16).unwrap()),
            ))
        })()
        .expect("constant evaluation failed")
    }
    #[allow(non_snake_case)]
    pub fn RESOURCE_ERROR() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(
                256u16,
                I256::from_raw(U256::from_str_radix("41", 16).unwrap()),
            ))
        })()
        .expect("constant evaluation failed")
    }
    #[allow(non_snake_case)]
    pub fn INVALID_INTERNAL_FUNCTION() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(
                256u16,
                I256::from_raw(U256::from_str_radix("51", 16).unwrap()),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn panic_44872(ctx: &mut ExecCtx, mut code: Value) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    {
                        let __yul_arg_0 = U256::from_str_radix("00", 16).unwrap();
                        let __yul_arg_1 = U256::from_str_radix("4e487b71", 16).unwrap();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("20", 16).unwrap();
                        let __yul_arg_1 = code.to_u256();
                        yul_ops::mstore(&mut __mem, __yul_arg_0, __yul_arg_1)
                    };
                    {
                        let __yul_arg_0 = U256::from_str_radix("1c", 16).unwrap();
                        let __yul_arg_1 = U256::from_str_radix("24", 16).unwrap();
                        {
                            let (__o, __s) = (__yul_arg_0, __yul_arg_1);
                            return Err(yul_ops::yul_revert(&mut __mem, __o, __s));
                        }
                    };
                }
                ctx.mem = __mem;
            }
        }
        Ok(())
    }
}
