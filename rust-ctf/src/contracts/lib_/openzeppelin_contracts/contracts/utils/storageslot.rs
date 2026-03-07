use crate::*;
pub mod StorageSlot {
    use super::*;
    sol_struct ! (AddressSlot { "value" : value => Value :: Address (alloy_primitives :: Address :: ZERO) => sol_sym_engine :: abi :: AbiType :: Address });
    sol_struct ! (BooleanSlot { "value" : value => Value :: Bool (false) => sol_sym_engine :: abi :: AbiType :: Bool });
    sol_struct ! (Bytes32Slot { "value" : value => Value :: fixed_bytes (32u8 , & []) => sol_sym_engine :: abi :: AbiType :: FixedBytes (32u8) });
    sol_struct ! (Uint256Slot { "value" : value => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) });
    sol_struct ! (Int256Slot { "value" : value => Value :: int (256u16 , I256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Int (256u16) });
    sol_struct ! (StringSlot { "value" : value => Value :: String (String :: new ()) => sol_sym_engine :: abi :: AbiType :: String });
    sol_struct ! (BytesSlot { "value" : value => Value :: Bytes (Vec :: new ()) => sol_sym_engine :: abi :: AbiType :: Bytes });
    pub fn get_address_slot_45021(ctx: &mut ExecCtx, mut slot: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
            let mut __mem = std::mem::take(&mut ctx.mem);
            {
                r = Value::uint(256u16, slot.to_u256());
            }
            if let Value::Uint { val: __v, .. } = &slot {
                let __be = __v.to_be_bytes::<32>();
                slot = Value::FixedBytes {
                    size: 32,
                    val: __be,
                };
            }
            ctx.mem = __mem;
        }
        Ok(r)
    }
    pub fn get_boolean_slot_45032(ctx: &mut ExecCtx, mut slot: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
            let mut __mem = std::mem::take(&mut ctx.mem);
            {
                r = Value::uint(256u16, slot.to_u256());
            }
            if let Value::Uint { val: __v, .. } = &slot {
                let __be = __v.to_be_bytes::<32>();
                slot = Value::FixedBytes {
                    size: 32,
                    val: __be,
                };
            }
            ctx.mem = __mem;
        }
        Ok(r)
    }
    pub fn get_bytes32_slot_45043(ctx: &mut ExecCtx, mut slot: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
            let mut __mem = std::mem::take(&mut ctx.mem);
            {
                r = Value::uint(256u16, slot.to_u256());
            }
            if let Value::Uint { val: __v, .. } = &slot {
                let __be = __v.to_be_bytes::<32>();
                slot = Value::FixedBytes {
                    size: 32,
                    val: __be,
                };
            }
            ctx.mem = __mem;
        }
        Ok(r)
    }
    pub fn get_uint256_slot_45054(ctx: &mut ExecCtx, mut slot: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
            let mut __mem = std::mem::take(&mut ctx.mem);
            {
                r = Value::uint(256u16, slot.to_u256());
            }
            if let Value::Uint { val: __v, .. } = &slot {
                let __be = __v.to_be_bytes::<32>();
                slot = Value::FixedBytes {
                    size: 32,
                    val: __be,
                };
            }
            ctx.mem = __mem;
        }
        Ok(r)
    }
    pub fn get_int256_slot_45065(ctx: &mut ExecCtx, mut slot: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
            let mut __mem = std::mem::take(&mut ctx.mem);
            {
                r = Value::uint(256u16, slot.to_u256());
            }
            if let Value::Uint { val: __v, .. } = &slot {
                let __be = __v.to_be_bytes::<32>();
                slot = Value::FixedBytes {
                    size: 32,
                    val: __be,
                };
            }
            ctx.mem = __mem;
        }
        Ok(r)
    }
    pub fn get_string_slot_45076(ctx: &mut ExecCtx, mut slot: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
            let mut __mem = std::mem::take(&mut ctx.mem);
            {
                r = Value::uint(256u16, slot.to_u256());
            }
            if let Value::Uint { val: __v, .. } = &slot {
                let __be = __v.to_be_bytes::<32>();
                slot = Value::FixedBytes {
                    size: 32,
                    val: __be,
                };
            }
            ctx.mem = __mem;
        }
        Ok(r)
    }
    pub fn get_string_slot_45087(ctx: &mut ExecCtx, store: &mut Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
            let mut __mem = std::mem::take(&mut ctx.mem);
            {
                r = Value::uint(256u16, ctx.resolve_storage_ref("store", &store));
            }
            ctx.mem = __mem;
        }
        Ok(r)
    }
    pub fn get_bytes_slot_45098(ctx: &mut ExecCtx, mut slot: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
            let mut __mem = std::mem::take(&mut ctx.mem);
            {
                r = Value::uint(256u16, slot.to_u256());
            }
            if let Value::Uint { val: __v, .. } = &slot {
                let __be = __v.to_be_bytes::<32>();
                slot = Value::FixedBytes {
                    size: 32,
                    val: __be,
                };
            }
            ctx.mem = __mem;
        }
        Ok(r)
    }
    pub fn get_bytes_slot_45109(ctx: &mut ExecCtx, store: &mut Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
            let mut __mem = std::mem::take(&mut ctx.mem);
            {
                r = Value::uint(256u16, ctx.resolve_storage_ref("store", &store));
            }
            ctx.mem = __mem;
        }
        Ok(r)
    }
}
pub use StorageSlot::AddressSlot;
pub use StorageSlot::BooleanSlot;
pub use StorageSlot::Bytes32Slot;
pub use StorageSlot::BytesSlot;
pub use StorageSlot::Int256Slot;
pub use StorageSlot::StringSlot;
pub use StorageSlot::Uint256Slot;
