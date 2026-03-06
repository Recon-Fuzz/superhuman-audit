use crate::*;
pub mod StorageSlot {
    use super::*;
    pub mod AddressSlot {
        use super::*;
        pub fn default() -> Value {
            let mut map = IndexMap::new();
            map.insert(
                "value".to_string(),
                Value::Address(alloy_primitives::Address::ZERO),
            );
            Value::Struct(map)
        }
        pub fn new(value: impl IntoValue) -> Value {
            let mut map = IndexMap::new();
            map.insert("value".to_string(), IntoValue::into_value(value));
            Value::Struct(map)
        }
        #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
        #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
        pub struct Returns(pub Value);
        impl sol_sym_engine::value::AbiReturn for Returns {
            fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
                vec![sol_sym_engine::abi::AbiType::Address]
            }
            fn from_abi_values(values: &[Value]) -> Self {
                let mut map = IndexMap::new();
                map.insert("value".to_string(), values[0usize].clone());
                Returns(Value::Struct(map))
            }
        }
        impl IntoValue for Returns {
            fn into_value(self) -> Value {
                self.0
            }
        }
        #[doc = r" The Solidity field names in order, for schema-based decoding."]
        pub const FIELD_NAMES: &[&str] = &["value"];
    }
    pub mod BooleanSlot {
        use super::*;
        pub fn default() -> Value {
            let mut map = IndexMap::new();
            map.insert("value".to_string(), Value::Bool(false));
            Value::Struct(map)
        }
        pub fn new(value: impl IntoValue) -> Value {
            let mut map = IndexMap::new();
            map.insert("value".to_string(), IntoValue::into_value(value));
            Value::Struct(map)
        }
        #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
        #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
        pub struct Returns(pub Value);
        impl sol_sym_engine::value::AbiReturn for Returns {
            fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
                vec![sol_sym_engine::abi::AbiType::Bool]
            }
            fn from_abi_values(values: &[Value]) -> Self {
                let mut map = IndexMap::new();
                map.insert("value".to_string(), values[0usize].clone());
                Returns(Value::Struct(map))
            }
        }
        impl IntoValue for Returns {
            fn into_value(self) -> Value {
                self.0
            }
        }
        #[doc = r" The Solidity field names in order, for schema-based decoding."]
        pub const FIELD_NAMES: &[&str] = &["value"];
    }
    pub mod Bytes32Slot {
        use super::*;
        pub fn default() -> Value {
            let mut map = IndexMap::new();
            map.insert("value".to_string(), Value::fixed_bytes(32u8, &[]));
            Value::Struct(map)
        }
        pub fn new(value: impl IntoValue) -> Value {
            let mut map = IndexMap::new();
            map.insert("value".to_string(), IntoValue::into_value(value));
            Value::Struct(map)
        }
        #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
        #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
        pub struct Returns(pub Value);
        impl sol_sym_engine::value::AbiReturn for Returns {
            fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
                vec![sol_sym_engine::abi::AbiType::FixedBytes(32u8)]
            }
            fn from_abi_values(values: &[Value]) -> Self {
                let mut map = IndexMap::new();
                map.insert("value".to_string(), values[0usize].clone());
                Returns(Value::Struct(map))
            }
        }
        impl IntoValue for Returns {
            fn into_value(self) -> Value {
                self.0
            }
        }
        #[doc = r" The Solidity field names in order, for schema-based decoding."]
        pub const FIELD_NAMES: &[&str] = &["value"];
    }
    pub mod Uint256Slot {
        use super::*;
        pub fn default() -> Value {
            let mut map = IndexMap::new();
            map.insert("value".to_string(), Value::uint(256u16, U256::ZERO));
            Value::Struct(map)
        }
        pub fn new(value: impl IntoValue) -> Value {
            let mut map = IndexMap::new();
            map.insert("value".to_string(), IntoValue::into_value(value));
            Value::Struct(map)
        }
        #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
        #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
        pub struct Returns(pub Value);
        impl sol_sym_engine::value::AbiReturn for Returns {
            fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
                vec![sol_sym_engine::abi::AbiType::Uint(256u16)]
            }
            fn from_abi_values(values: &[Value]) -> Self {
                let mut map = IndexMap::new();
                map.insert("value".to_string(), values[0usize].clone());
                Returns(Value::Struct(map))
            }
        }
        impl IntoValue for Returns {
            fn into_value(self) -> Value {
                self.0
            }
        }
        #[doc = r" The Solidity field names in order, for schema-based decoding."]
        pub const FIELD_NAMES: &[&str] = &["value"];
    }
    pub mod Int256Slot {
        use super::*;
        pub fn default() -> Value {
            let mut map = IndexMap::new();
            map.insert("value".to_string(), Value::int(256u16, I256::ZERO));
            Value::Struct(map)
        }
        pub fn new(value: impl IntoValue) -> Value {
            let mut map = IndexMap::new();
            map.insert("value".to_string(), IntoValue::into_value(value));
            Value::Struct(map)
        }
        #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
        #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
        pub struct Returns(pub Value);
        impl sol_sym_engine::value::AbiReturn for Returns {
            fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
                vec![sol_sym_engine::abi::AbiType::Int(256u16)]
            }
            fn from_abi_values(values: &[Value]) -> Self {
                let mut map = IndexMap::new();
                map.insert("value".to_string(), values[0usize].clone());
                Returns(Value::Struct(map))
            }
        }
        impl IntoValue for Returns {
            fn into_value(self) -> Value {
                self.0
            }
        }
        #[doc = r" The Solidity field names in order, for schema-based decoding."]
        pub const FIELD_NAMES: &[&str] = &["value"];
    }
    pub mod StringSlot {
        use super::*;
        pub fn default() -> Value {
            let mut map = IndexMap::new();
            map.insert("value".to_string(), Value::String(String::new()));
            Value::Struct(map)
        }
        pub fn new(value: impl IntoValue) -> Value {
            let mut map = IndexMap::new();
            map.insert("value".to_string(), IntoValue::into_value(value));
            Value::Struct(map)
        }
        #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
        #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
        pub struct Returns(pub Value);
        impl sol_sym_engine::value::AbiReturn for Returns {
            fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
                vec![sol_sym_engine::abi::AbiType::String]
            }
            fn from_abi_values(values: &[Value]) -> Self {
                let mut map = IndexMap::new();
                map.insert("value".to_string(), values[0usize].clone());
                Returns(Value::Struct(map))
            }
        }
        impl IntoValue for Returns {
            fn into_value(self) -> Value {
                self.0
            }
        }
        #[doc = r" The Solidity field names in order, for schema-based decoding."]
        pub const FIELD_NAMES: &[&str] = &["value"];
    }
    pub mod BytesSlot {
        use super::*;
        pub fn default() -> Value {
            let mut map = IndexMap::new();
            map.insert("value".to_string(), Value::Bytes(Vec::new()));
            Value::Struct(map)
        }
        pub fn new(value: impl IntoValue) -> Value {
            let mut map = IndexMap::new();
            map.insert("value".to_string(), IntoValue::into_value(value));
            Value::Struct(map)
        }
        #[doc = r" Newtype for ABI-decoded struct returns. Implements `AbiReturn` so"]
        #[doc = r" `TypedCallBuilder<Returns>` can decode struct return data without turbofish."]
        pub struct Returns(pub Value);
        impl sol_sym_engine::value::AbiReturn for Returns {
            fn abi_types() -> Vec<sol_sym_engine::abi::AbiType> {
                vec![sol_sym_engine::abi::AbiType::Bytes]
            }
            fn from_abi_values(values: &[Value]) -> Self {
                let mut map = IndexMap::new();
                map.insert("value".to_string(), values[0usize].clone());
                Returns(Value::Struct(map))
            }
        }
        impl IntoValue for Returns {
            fn into_value(self) -> Value {
                self.0
            }
        }
        #[doc = r" The Solidity field names in order, for schema-based decoding."]
        pub const FIELD_NAMES: &[&str] = &["value"];
    }
    pub fn get_address_slot_45021(ctx: &mut ExecCtx, mut slot: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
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
        }
        Ok(r)
    }
    pub fn get_boolean_slot_45032(ctx: &mut ExecCtx, mut slot: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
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
        }
        Ok(r)
    }
    pub fn get_bytes32_slot_45043(ctx: &mut ExecCtx, mut slot: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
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
        }
        Ok(r)
    }
    pub fn get_uint256_slot_45054(ctx: &mut ExecCtx, mut slot: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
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
        }
        Ok(r)
    }
    pub fn get_int256_slot_45065(ctx: &mut ExecCtx, mut slot: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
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
        }
        Ok(r)
    }
    pub fn get_string_slot_45076(ctx: &mut ExecCtx, mut slot: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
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
        }
        Ok(r)
    }
    pub fn get_string_slot_45087(ctx: &mut ExecCtx, store: &mut Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    r = Value::uint(
                        256u16,
                        ctx.storage_ref_slots
                            .iter()
                            .rev()
                            .find(|(n, _)| n == "store")
                            .map(|(_, s)| *s)
                            .unwrap_or_else(|| store.to_u256()),
                    );
                }
                ctx.mem = __mem;
            }
        }
        Ok(r)
    }
    pub fn get_bytes_slot_45098(ctx: &mut ExecCtx, mut slot: Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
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
        }
        Ok(r)
    }
    pub fn get_bytes_slot_45109(ctx: &mut ExecCtx, store: &mut Value) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut r = Value::Default;
        {
            {
                let mut __mem = std::mem::take(&mut ctx.mem);
                {
                    r = Value::uint(
                        256u16,
                        ctx.storage_ref_slots
                            .iter()
                            .rev()
                            .find(|(n, _)| n == "store")
                            .map(|(_, s)| *s)
                            .unwrap_or_else(|| store.to_u256()),
                    );
                }
                ctx.mem = __mem;
            }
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
