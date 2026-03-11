use alloy_primitives::{Address, U256, I256};
use indexmap::IndexMap;
use rustc_hash::FxHashMap;
use std::sync::Arc;

/// Wrapper for function pointers stored in Value.
/// Wraps `Arc<dyn Fn>` with Debug/Clone/Serialize/Deserialize support.
#[derive(Clone)]
pub struct FnPointer(pub Arc<dyn Fn(&mut crate::ExecCtx, Vec<Value>) -> crate::errors::EngineResult<Value> + Send + Sync>);

impl std::fmt::Debug for FnPointer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<function>")
    }
}

impl serde::Serialize for FnPointer {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str("<function>")
    }
}

impl<'de> serde::Deserialize<'de> for FnPointer {
    fn deserialize<D: serde::Deserializer<'de>>(_deserializer: D) -> Result<Self, D::Error> {
        Err(serde::de::Error::custom("cannot deserialize function pointers"))
    }
}

/// Intern a runtime String into a `&'static str` by leaking.
/// Used only during deserialization (cold path). In normal operation,
/// struct field names are compile-time string literals.
fn intern_str(s: std::string::String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// Deserialize an `IndexMap<&'static str, Value>` from string-keyed JSON.
fn deserialize_struct_fields<'de, D>(deserializer: D) -> Result<IndexMap<&'static str, Value>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::Deserialize;
    let map: IndexMap<std::string::String, Value> = IndexMap::deserialize(deserializer)?;
    Ok(map.into_iter().map(|(k, v)| (intern_str(k), v)).collect())
}

/// Runtime value representing any Solidity type.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum Value {
    /// uint8..uint256
    Uint { bits: u16, val: U256 },
    /// int8..int256
    Int { bits: u16, val: I256 },
    /// bool
    Bool(bool),
    /// address / address payable
    Address(Address),
    /// bytes1..bytes32
    FixedBytes { size: u8, val: [u8; 32] },
    /// dynamic bytes
    Bytes(Vec<u8>),
    /// string
    String(String),
    /// tuple (a, b, c)
    Tuple(Vec<Value>),
    /// memory array
    Array(Vec<Value>),
    /// struct with named fields (preserves insertion order)
    Struct(#[serde(deserialize_with = "deserialize_struct_fields")] IndexMap<&'static str, Value>),
    /// enum as uint8
    Enum(u8),
    /// mapping (key → value) stored in-memory
    Mapping(FxHashMap<U256, Value>),
    /// Internal function pointer.
    /// Represents Solidity `function(...) returns(...)` types passed as values.
    Function(FnPointer),
    /// zero/uninitialized default value
    Default,
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Uint { bits: b1, val: v1 }, Value::Uint { bits: b2, val: v2 }) => b1 == b2 && v1 == v2,
            (Value::Int { bits: b1, val: v1 }, Value::Int { bits: b2, val: v2 }) => b1 == b2 && v1 == v2,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Address(a), Value::Address(b)) => a == b,
            (Value::FixedBytes { size: s1, val: v1 }, Value::FixedBytes { size: s2, val: v2 }) => s1 == s2 && v1 == v2,
            (Value::Bytes(a), Value::Bytes(b)) => a == b,
            (Value::String(a), Value::String(b)) => a == b,
            (Value::Tuple(a), Value::Tuple(b)) => a == b,
            (Value::Array(a), Value::Array(b)) => a == b,
            (Value::Struct(a), Value::Struct(b)) => a == b,
            (Value::Enum(a), Value::Enum(b)) => a == b,
            (Value::Mapping(a), Value::Mapping(b)) => a == b,
            (Value::Function(_), Value::Function(_)) => false, // closures are never equal
            (Value::Default, Value::Default) => true,
            _ => false,
        }
    }
}

impl Eq for Value {}

impl Value {
    /// The zero address: `address(0)`.
    pub const ADDRESS_ZERO: Value = Value::Address(Address::ZERO);

    // --- Constructors ---

    /// Create a function pointer value from a closure.
    pub fn function<F>(f: F) -> Self
    where
        F: Fn(&mut crate::ExecCtx, Vec<Value>) -> crate::errors::EngineResult<Value> + Send + Sync + 'static,
    {
        Value::Function(FnPointer(Arc::new(f)))
    }

    /// Call this value as a function pointer.
    pub fn call_fn(&self, ctx: &mut crate::ExecCtx, args: Vec<Value>) -> crate::errors::EngineResult<Value> {
        match self {
            Value::Function(fp) => (fp.0)(ctx, args),
            _ => Err(crate::errors::Revert::Error { message: "not a function".into() }),
        }
    }

    pub fn uint(bits: u16, val: U256) -> Self {
        debug_assert!(bits >= 8 && bits <= 256 && bits % 8 == 0);
        Value::Uint {
            bits,
            val: mask_uint(val, bits),
        }
    }

    pub fn uint_from_u64(bits: u16, v: u64) -> Self {
        Self::uint(bits, U256::from(v))
    }

    /// Parse a decimal string into a `Value::Uint`.
    /// Handles clean decimal strings (scientific notation / underscores already normalized by codegen).
    pub fn parse_uint(bits: u16, s: &str) -> Self {
        Self::uint(bits, U256::from_str_radix(s, 10).unwrap_or(U256::ZERO))
    }

    /// Parse a decimal string into a `Value::Int`.
    /// Handles negative values via two's complement wrapping, large values via U256 fallback.
    pub fn parse_int(bits: u16, s: &str) -> Self {
        let val = if s.starts_with('-') {
            let abs = U256::from_str_radix(&s[1..], 10).unwrap_or(U256::ZERO);
            I256::from_raw(U256::ZERO.wrapping_sub(abs))
        } else if let Ok(v) = s.parse::<i128>() {
            I256::try_from(v).unwrap()
        } else {
            let u = U256::from_str_radix(s, 10).unwrap_or(U256::ZERO);
            I256::from_raw(u)
        };
        Self::int(bits, val)
    }

    pub fn int(bits: u16, val: I256) -> Self {
        debug_assert!(bits >= 8 && bits <= 256 && bits % 8 == 0);
        Value::Int {
            bits,
            val: mask_int(val, bits),
        }
    }

    pub fn bool(v: bool) -> Self {
        Value::Bool(v)
    }

    pub fn address(addr: Address) -> Self {
        Value::Address(addr)
    }

    pub fn fixed_bytes(size: u8, data: &[u8]) -> Self {
        debug_assert!(size >= 1 && size <= 32);
        let mut val = [0u8; 32];
        let len = data.len().min(size as usize);
        val[..len].copy_from_slice(&data[..len]);
        Value::FixedBytes { size, val }
    }

    pub fn default_for_bits(bits: u16, signed: bool) -> Self {
        if signed {
            Value::Int {
                bits,
                val: I256::ZERO,
            }
        } else {
            Value::Uint {
                bits,
                val: U256::ZERO,
            }
        }
    }

    // --- Accessors ---

    pub fn is_true(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Uint { val, .. } => !val.is_zero(),
            Value::Int { val, .. } => !val.is_zero(),
            Value::Address(a) => !a.is_zero(),
            _ => false,
        }
    }

    pub fn is_zero(&self) -> bool {
        !self.is_true()
    }

    /// Extract U256 value (works for Uint, Bool, Address, Enum).
    pub fn to_u256(&self) -> U256 {
        match self {
            Value::Uint { val, .. } => *val,
            Value::Bool(b) => {
                if *b {
                    U256::from(1)
                } else {
                    U256::ZERO
                }
            }
            Value::Address(a) => U256::from_be_slice(a.as_slice()),
            Value::Enum(e) => U256::from(*e),
            Value::Int { val, .. } => val.into_raw(),
            Value::FixedBytes { val, .. } => {
                // Convert fixed bytes to U256 (big-endian, left-aligned like Solidity)
                // val is [u8; 32] with data left-aligned, so interpret all 32 bytes
                U256::from_be_bytes(*val)
            }
            Value::String(s) => {
                // Left-aligned bytes interpretation (like Solidity bytes/string → uint cast)
                let bytes = s.as_bytes();
                let mut buf = [0u8; 32];
                let len = bytes.len().min(32);
                buf[..len].copy_from_slice(&bytes[..len]);
                U256::from_be_bytes(buf)
            }
            Value::Bytes(b) => {
                // Left-aligned bytes interpretation
                let mut buf = [0u8; 32];
                let len = b.len().min(32);
                buf[..len].copy_from_slice(&b[..len]);
                U256::from_be_bytes(buf)
            }
            _ => U256::ZERO,
        }
    }

    /// Extract I256 value.
    pub fn to_i256(&self) -> I256 {
        match self {
            Value::Int { val, .. } => *val,
            Value::Uint { val, .. } => I256::from_raw(*val),
            Value::Bool(b) => {
                if *b {
                    I256::try_from(1i64).unwrap()
                } else {
                    I256::ZERO
                }
            }
            _ => I256::ZERO,
        }
    }

    /// Get the bit width (for numeric types).
    pub fn bits(&self) -> u16 {
        match self {
            Value::Uint { bits, .. } | Value::Int { bits, .. } => *bits,
            Value::Bool(_) => 8,
            Value::Address(_) => 160,
            Value::Enum(_) => 8,
            _ => 256,
        }
    }

    /// Whether this is a signed integer type.
    pub fn is_signed(&self) -> bool {
        matches!(self, Value::Int { .. })
    }

    /// Extract as Address.
    pub fn to_address(&self) -> Address {
        match self {
            Value::Address(a) => *a,
            Value::Uint { val, .. } => {
                let bytes = val.to_be_bytes::<32>();
                Address::from_slice(&bytes[12..])
            }
            _ => Address::ZERO,
        }
    }

    /// Extract as byte vector (ABI-style).
    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            Value::Bytes(b) => b.clone(),
            Value::String(s) => s.as_bytes().to_vec(),
            Value::FixedBytes { size, val } => val[..*size as usize].to_vec(),
            Value::Uint { val, .. } => val.to_be_bytes::<32>().to_vec(),
            Value::Int { val, .. } => val.into_raw().to_be_bytes::<32>().to_vec(),
            Value::Address(a) => a.as_slice().to_vec(),
            Value::Bool(b) => vec![if *b { 1 } else { 0 }],
            _ => vec![],
        }
    }

    /// Extract as Vec<Address> (for Array of addresses).
    pub fn to_address_vec(&self) -> Vec<Address> {
        match self {
            Value::Array(arr) => arr.iter().map(|v| v.to_address()).collect(),
            _ => vec![],
        }
    }

    /// Extract as Vec<U256> (for Array of uint values).
    pub fn to_u256_vec(&self) -> Vec<U256> {
        match self {
            Value::Array(arr) => arr.iter().map(|v| v.to_u256()).collect(),
            _ => vec![],
        }
    }

    /// Extract element from a Tuple by index.
    pub fn tuple_get(&self, idx: usize) -> Value {
        match self {
            Value::Tuple(v) => v.get(idx).cloned().unwrap_or(Value::Default),
            _ => Value::Default,
        }
    }

    /// Extract as string (for String values).
    pub fn to_string_val(&self) -> std::string::String {
        match self {
            Value::String(s) => s.clone(),
            Value::Bytes(b) => std::string::String::from_utf8_lossy(b).to_string(),
            _ => format!("{:?}", self),
        }
    }

    /// Extract boolean value.
    pub fn to_bool(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Uint { val, .. } => !val.is_zero(),
            _ => false,
        }
    }

    /// Extract raw fixed bytes array.
    pub fn to_fixed_bytes_raw(&self) -> [u8; 32] {
        match self {
            Value::FixedBytes { val, .. } => *val,
            Value::Uint { val, .. } => val.to_be_bytes::<32>(),
            _ => [0u8; 32],
        }
    }

    /// Extract as 32-byte big-endian array (for FixedBytes, Uint, Int, Address).
    pub fn to_fixed_bytes_32(&self) -> [u8; 32] {
        match self {
            Value::FixedBytes { val, .. } => *val,
            Value::Uint { val, .. } => val.to_be_bytes::<32>(),
            Value::Int { val, .. } => val.into_raw().to_be_bytes::<32>(),
            Value::Address(a) => {
                let mut bytes = [0u8; 32];
                bytes[12..].copy_from_slice(a.as_slice());
                bytes
            }
            _ => [0u8; 32],
        }
    }

    /// Push to array (for dynamic arrays).
    pub fn push(&mut self, val: Value) {
        if let Value::Array(ref mut arr) = self {
            arr.push(val);
        }
    }

    /// Get struct field by name (cloned).
    /// Returns `Value::Default` for missing fields (Solidity zero-init semantics).
    pub fn get_field(&self, name: &str) -> Value {
        match self {
            Value::Struct(map) => map.get(name).cloned().unwrap_or(Value::Default),
            _ => Value::Default,
        }
    }

    /// Get struct field by name, panicking if the struct has fields but the
    /// requested one doesn't exist. Use this in hand-written code (invariants,
    /// tests) to catch typos / non-existent field accesses early.
    pub fn expect_field(&self, name: &str) -> Value {
        match self {
            Value::Struct(map) => {
                if !map.is_empty() && !map.contains_key(name) {
                    panic!(
                        "expect_field: field '{}' not found in struct with keys: {:?}",
                        name,
                        map.keys().collect::<Vec<_>>()
                    );
                }
                map.get(name).cloned().unwrap_or(Value::Default)
            }
            Value::Default => Value::Default,
            other => panic!(
                "expect_field: called on non-struct value: {:?}",
                std::mem::discriminant(other)
            ),
        }
    }

    /// Get struct field by reference (no clone). Returns `&Value::Default` if not found.
    #[inline]
    pub fn get_field_ref(&self, name: &str) -> &Value {
        static DEFAULT: Value = Value::Default;
        match self {
            Value::Struct(map) => map.get(name).unwrap_or(&DEFAULT),
            _ => &DEFAULT,
        }
    }

    /// Convert tuples to structs recursively using the given field names.
    /// For Array values, applies the conversion to each element.
    pub fn wrap_tuples_as_structs(self, field_names: &[&'static str]) -> Value {
        match self {
            Value::Tuple(t) => {
                let mut map = indexmap::IndexMap::new();
                for (i, name) in field_names.iter().enumerate() {
                    if i < t.len() {
                        map.insert(*name, t[i].clone());
                    }
                }
                Value::Struct(map)
            }
            Value::Array(arr) => Value::Array(
                arr.into_iter()
                    .map(|v| v.wrap_tuples_as_structs(field_names))
                    .collect(),
            ),
            other => other,
        }
    }

    /// Get a mutable reference to a struct field.
    /// Auto-promotes Default to Struct, and creates the field if it doesn't exist.
    pub fn get_field_mut(&mut self, name: &'static str) -> &mut Value {
        if matches!(self, Value::Default) {
            *self = Value::Struct(indexmap::IndexMap::new());
        }
        if let Value::Struct(ref mut map) = self {
            map.entry(name).or_insert(Value::Default)
        } else {
            // For non-struct values, we can't return a mutable reference to a field.
            // Fallback: convert to struct.
            *self = Value::Struct(indexmap::IndexMap::new());
            if let Value::Struct(ref mut map) = self {
                map.entry(name).or_insert(Value::Default)
            } else {
                unreachable!()
            }
        }
    }

    /// Set struct field by name.
    pub fn set_field(&mut self, name: &'static str, val: Value) {
        // Auto-promote Default to Struct (for mapping entries not yet initialized)
        if matches!(self, Value::Default) {
            *self = Value::Struct(indexmap::IndexMap::new());
        }
        if let Value::Struct(ref mut map) = self {
            map.insert(name, val);
        }
    }
}

impl Default for Value {
    fn default() -> Self {
        Value::Default
    }
}

// --- Conversion traits for ergonomic DSL ---

/// Convert a Rust type into a `Value` for use as a call argument.
pub trait IntoValue {
    fn into_value(self) -> Value;
}

impl IntoValue for Value {
    fn into_value(self) -> Value {
        self
    }
}

impl IntoValue for Address {
    fn into_value(self) -> Value {
        Value::Address(self)
    }
}

impl IntoValue for U256 {
    fn into_value(self) -> Value {
        Value::Uint { bits: 256, val: self }
    }
}

impl IntoValue for I256 {
    fn into_value(self) -> Value {
        Value::Int { bits: 256, val: self }
    }
}

impl IntoValue for bool {
    fn into_value(self) -> Value {
        Value::Bool(self)
    }
}

impl IntoValue for String {
    fn into_value(self) -> Value {
        Value::String(self)
    }
}

impl IntoValue for u8 {
    fn into_value(self) -> Value {
        Value::Uint { bits: 8, val: U256::from(self) }
    }
}

impl IntoValue for u16 {
    fn into_value(self) -> Value {
        Value::Uint { bits: 16, val: U256::from(self) }
    }
}

impl IntoValue for u32 {
    fn into_value(self) -> Value {
        Value::Uint { bits: 32, val: U256::from(self) }
    }
}

impl IntoValue for u64 {
    fn into_value(self) -> Value {
        Value::Uint { bits: 64, val: U256::from(self) }
    }
}

impl IntoValue for u128 {
    fn into_value(self) -> Value {
        Value::Uint { bits: 128, val: U256::from(self) }
    }
}

impl IntoValue for i8 {
    fn into_value(self) -> Value {
        Value::Int { bits: 8, val: I256::try_from(self as i64).unwrap() }
    }
}

impl IntoValue for i16 {
    fn into_value(self) -> Value {
        Value::Int { bits: 16, val: I256::try_from(self as i64).unwrap() }
    }
}

impl IntoValue for i32 {
    fn into_value(self) -> Value {
        Value::Int { bits: 32, val: I256::try_from(self as i64).unwrap() }
    }
}

impl IntoValue for i64 {
    fn into_value(self) -> Value {
        Value::Int { bits: 64, val: I256::try_from(self).unwrap() }
    }
}

impl IntoValue for i128 {
    fn into_value(self) -> Value {
        Value::Int { bits: 128, val: I256::try_from(self).unwrap() }
    }
}

impl IntoValue for &str {
    fn into_value(self) -> Value {
        Value::String(self.to_string())
    }
}

impl IntoValue for Vec<u8> {
    fn into_value(self) -> Value {
        Value::Bytes(self)
    }
}

impl IntoValue for [u8; 4] {
    fn into_value(self) -> Value {
        Value::fixed_bytes(4, &self)
    }
}

impl IntoValue for [u8; 20] {
    fn into_value(self) -> Value {
        Value::fixed_bytes(20, &self)
    }
}

impl IntoValue for [u8; 32] {
    fn into_value(self) -> Value {
        Value::fixed_bytes(32, &self)
    }
}

impl IntoValue for Vec<Value> {
    fn into_value(self) -> Value {
        Value::Array(self)
    }
}

impl IntoValue for Vec<U256> {
    fn into_value(self) -> Value {
        Value::Array(self.into_iter().map(|v| v.into_value()).collect())
    }
}

impl IntoValue for Vec<Address> {
    fn into_value(self) -> Value {
        Value::Array(self.into_iter().map(|v| v.into_value()).collect())
    }
}

impl IntoValue for Vec<bool> {
    fn into_value(self) -> Value {
        Value::Array(self.into_iter().map(|v| v.into_value()).collect())
    }
}

impl IntoValue for Vec<I256> {
    fn into_value(self) -> Value {
        Value::Array(self.into_iter().map(|v| v.into_value()).collect())
    }
}

impl IntoValue for Vec<String> {
    fn into_value(self) -> Value {
        Value::Array(self.into_iter().map(|v| v.into_value()).collect())
    }
}

impl IntoValue for Vec<Vec<u8>> {
    fn into_value(self) -> Value {
        Value::Array(self.into_iter().map(|v| v.into_value()).collect())
    }
}

// IntoValue for tuples — converts to Value::Tuple for ABI encoding.
macro_rules! impl_into_value_tuple {
    ($($idx:tt : $T:ident),+) => {
        impl<$($T: IntoValue),+> IntoValue for ($($T,)+) {
            fn into_value(self) -> Value {
                Value::Tuple(vec![$( self.$idx.into_value() ),+])
            }
        }
    };
}

impl_into_value_tuple!(0: A, 1: B);
impl_into_value_tuple!(0: A, 1: B, 2: C);
impl_into_value_tuple!(0: A, 1: B, 2: C, 3: D);
impl_into_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E);
impl_into_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F);
impl_into_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G);
impl_into_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H);
impl_into_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I);
impl_into_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J);
impl_into_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K);
impl_into_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L);

// --- FromAbiValue: typed extraction from decoded ABI Value ---

/// Trait for converting a decoded ABI `Value` into a concrete Rust type.
pub trait FromAbiValue: Sized {
    fn from_abi_value(v: &Value) -> Self;
}

impl FromAbiValue for Value {
    fn from_abi_value(v: &Value) -> Self { v.clone() }
}

impl FromAbiValue for U256 {
    fn from_abi_value(v: &Value) -> Self { v.to_u256() }
}

impl FromAbiValue for I256 {
    fn from_abi_value(v: &Value) -> Self { v.to_i256() }
}

impl FromAbiValue for Address {
    fn from_abi_value(v: &Value) -> Self { v.to_address() }
}

impl FromAbiValue for bool {
    fn from_abi_value(v: &Value) -> Self { v.is_true() }
}

impl FromAbiValue for String {
    fn from_abi_value(v: &Value) -> Self { v.to_string_val() }
}

impl FromAbiValue for Vec<u8> {
    fn from_abi_value(v: &Value) -> Self { v.to_bytes() }
}

impl FromAbiValue for Vec<Address> {
    fn from_abi_value(v: &Value) -> Self { v.to_address_vec() }
}

impl FromAbiValue for Vec<U256> {
    fn from_abi_value(v: &Value) -> Self { v.to_u256_vec() }
}

impl FromAbiValue for Vec<I256> {
    fn from_abi_value(v: &Value) -> Self {
        match v {
            Value::Array(arr) => arr.iter().map(|v| v.to_i256()).collect(),
            _ => vec![],
        }
    }
}

impl FromAbiValue for Vec<bool> {
    fn from_abi_value(v: &Value) -> Self {
        match v {
            Value::Array(arr) => arr.iter().map(|v| v.is_true()).collect(),
            _ => vec![],
        }
    }
}

impl FromAbiValue for Vec<String> {
    fn from_abi_value(v: &Value) -> Self {
        match v {
            Value::Array(arr) => arr.iter().map(|v| v.to_string_val()).collect(),
            _ => vec![],
        }
    }
}

/// FromAbiValue for tuples — destructures Value::Tuple into typed fields.
/// Handles structs (decoded as Tuple) and inline tuples.
macro_rules! impl_from_abi_value_tuple {
    ($($idx:tt : $T:ident),+) => {
        impl<$($T: FromAbiValue),+> FromAbiValue for ($($T,)+) {
            fn from_abi_value(v: &Value) -> Self {
                match v {
                    Value::Tuple(fields) => ($(
                        $T::from_abi_value(fields.get($idx).unwrap_or(&Value::Default)),
                    )+),
                    _ => ($(
                        $T::from_abi_value({ let _ = $idx; &Value::Default }),
                    )+),
                }
            }
        }
    };
}

impl_from_abi_value_tuple!(0: A, 1: B);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O, 15: P);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O, 15: P, 16: Q);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O, 15: P, 16: Q, 17: R);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O, 15: P, 16: Q, 17: R, 18: S);
impl_from_abi_value_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O, 15: P, 16: Q, 17: R, 18: S, 19: T);

/// FromAbiValue for Vec of tuples — handles arrays of structs/tuples.
/// e.g. `Vec<(U256, Address)>` for `(uint256, address)[]`
macro_rules! impl_from_abi_value_vec_tuple {
    ($($idx:tt : $T:ident),+) => {
        impl<$($T: FromAbiValue),+> FromAbiValue for Vec<($($T,)+)> {
            fn from_abi_value(v: &Value) -> Self {
                match v {
                    Value::Array(arr) => arr.iter().map(|elem| {
                        <($($T,)+) as FromAbiValue>::from_abi_value(elem)
                    }).collect(),
                    _ => vec![],
                }
            }
        }
    };
}

impl_from_abi_value_vec_tuple!(0: A, 1: B);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D, 4: E);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O, 15: P);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O, 15: P, 16: Q);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O, 15: P, 16: Q, 17: R);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O, 15: P, 16: Q, 17: R, 18: S);
impl_from_abi_value_vec_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O, 15: P, 16: Q, 17: R, 18: S, 19: T);

/// Trait for destructuring a `Vec<Value>` into a typed result (top-level decode result).
///
/// For single-value returns, use the concrete type directly:
/// ```ignore
/// let addr: Address = abi::decode_as(&data, "address")?;
/// ```
/// For multi-value returns, use a tuple:
/// ```ignore
/// let (a, b): (U256, Address) = abi::decode_as(&data, "uint256,address")?;
/// ```
pub trait FromAbiValues: Sized {
    fn from_abi_values(values: &[Value]) -> Self;
}

/// Single-value FromAbiValues impls (non-tuple types).
macro_rules! impl_from_abi_values_single {
    ($T:ty) => {
        impl FromAbiValues for $T {
            fn from_abi_values(values: &[Value]) -> Self {
                <$T as FromAbiValue>::from_abi_value(values.first().unwrap_or(&Value::Default))
            }
        }
    };
}

impl_from_abi_values_single!(Value);
impl_from_abi_values_single!(U256);
impl_from_abi_values_single!(I256);
impl_from_abi_values_single!(Address);
impl_from_abi_values_single!(bool);
impl_from_abi_values_single!(String);
impl_from_abi_values_single!(Vec<u8>);
impl_from_abi_values_single!(Vec<Address>);
impl_from_abi_values_single!(Vec<U256>);
impl_from_abi_values_single!(Vec<I256>);
impl_from_abi_values_single!(Vec<bool>);
impl_from_abi_values_single!(Vec<String>);

macro_rules! impl_from_abi_values_tuple {
    ($($idx:tt : $T:ident),+) => {
        impl<$($T: FromAbiValue),+> FromAbiValues for ($($T,)+) {
            fn from_abi_values(values: &[Value]) -> Self {
                ($( $T::from_abi_value(values.get($idx).unwrap_or(&Value::Default)), )+)
            }
        }
    };
}

impl_from_abi_values_tuple!(0: A, 1: B);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D, 4: E);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O, 15: P);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O, 15: P, 16: Q);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O, 15: P, 16: Q, 17: R);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O, 15: P, 16: Q, 17: R, 18: S);
impl_from_abi_values_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L, 12: M, 13: N, 14: O, 15: P, 16: Q, 17: R, 18: S, 19: T);

// --- AbiReturn: typed ABI decoding from raw return bytes ---

use crate::abi::AbiType;

/// Trait for types that can be decoded from ABI-encoded return data.
///
/// Uses the full ABI decoder (`abi_decode`) which properly handles dynamic types
/// (string, bytes, arrays) and their offset-based encoding — including inside tuples.
pub trait AbiReturn: Sized {
    /// The ABI type descriptors for decoding this return type.
    fn abi_types() -> Vec<AbiType>;

    /// Decode from ABI-decoded Values.
    fn from_abi_values(values: &[Value]) -> Self;

    /// Decode from raw ABI-encoded bytes. Uses `abi_decode` for proper offset handling.
    fn decode_return(data: &[u8]) -> crate::errors::EngineResult<Self> {
        let types = Self::abi_types();
        if types.is_empty() {
            return Ok(Self::from_abi_values(&[]));
        }
        let values = crate::abi::abi_decode(data, &types)?;
        Ok(Self::from_abi_values(&values))
    }
}

impl AbiReturn for () {
    fn abi_types() -> Vec<AbiType> { vec![] }
    fn from_abi_values(_: &[Value]) -> Self {}
}

impl AbiReturn for U256 {
    fn abi_types() -> Vec<AbiType> { vec![AbiType::Uint(256)] }
    fn from_abi_values(values: &[Value]) -> Self {
        values.first().map(|v| v.to_u256()).unwrap_or(U256::ZERO)
    }
}

impl AbiReturn for I256 {
    fn abi_types() -> Vec<AbiType> { vec![AbiType::Int(256)] }
    fn from_abi_values(values: &[Value]) -> Self {
        values.first().map(|v| v.to_i256()).unwrap_or(I256::ZERO)
    }
}

impl AbiReturn for Address {
    fn abi_types() -> Vec<AbiType> { vec![AbiType::Address] }
    fn from_abi_values(values: &[Value]) -> Self {
        values.first().map(|v| v.to_address()).unwrap_or(Address::ZERO)
    }
}

impl AbiReturn for bool {
    fn abi_types() -> Vec<AbiType> { vec![AbiType::Bool] }
    fn from_abi_values(values: &[Value]) -> Self {
        values.first().map(|v| v.is_true()).unwrap_or(false)
    }
}

impl AbiReturn for String {
    fn abi_types() -> Vec<AbiType> { vec![AbiType::String] }
    fn from_abi_values(values: &[Value]) -> Self {
        values.first().map(|v| v.to_string_val()).unwrap_or_default()
    }
}

impl AbiReturn for Vec<u8> {
    fn abi_types() -> Vec<AbiType> { vec![AbiType::Bytes] }
    fn from_abi_values(values: &[Value]) -> Self {
        values.first().map(|v| v.to_bytes()).unwrap_or_default()
    }
}

impl AbiReturn for Vec<U256> {
    fn abi_types() -> Vec<AbiType> { vec![AbiType::Array(Box::new(AbiType::Uint(256)))] }
    fn from_abi_values(values: &[Value]) -> Self {
        values.first().map(|v| v.to_u256_vec()).unwrap_or_default()
    }
}

impl AbiReturn for Vec<Address> {
    fn abi_types() -> Vec<AbiType> { vec![AbiType::Array(Box::new(AbiType::Address))] }
    fn from_abi_values(values: &[Value]) -> Self {
        values.first().map(|v| v.to_address_vec()).unwrap_or_default()
    }
}

impl AbiReturn for Vec<bool> {
    fn abi_types() -> Vec<AbiType> { vec![AbiType::Array(Box::new(AbiType::Bool))] }
    fn from_abi_values(values: &[Value]) -> Self {
        match values.first() {
            Some(Value::Array(arr)) => arr.iter().map(|v| v.is_true()).collect(),
            _ => vec![],
        }
    }
}

impl AbiReturn for Vec<String> {
    fn abi_types() -> Vec<AbiType> { vec![AbiType::Array(Box::new(AbiType::String))] }
    fn from_abi_values(values: &[Value]) -> Self {
        match values.first() {
            Some(Value::Array(arr)) => arr.iter().map(|v| v.to_string_val()).collect(),
            _ => vec![],
        }
    }
}

impl AbiReturn for Vec<I256> {
    fn abi_types() -> Vec<AbiType> { vec![AbiType::Array(Box::new(AbiType::Int(256)))] }
    fn from_abi_values(values: &[Value]) -> Self {
        match values.first() {
            Some(Value::Array(arr)) => arr.iter().map(|v| v.to_i256()).collect(),
            _ => vec![],
        }
    }
}

/// AbiReturn for `bytes[]` — dynamic array of dynamic bytes.
impl AbiReturn for Vec<Vec<u8>> {
    fn abi_types() -> Vec<AbiType> { vec![AbiType::Array(Box::new(AbiType::Bytes))] }
    fn from_abi_values(values: &[Value]) -> Self {
        match values.first() {
            Some(Value::Array(arr)) => arr.iter().map(|v| v.to_bytes()).collect(),
            _ => vec![],
        }
    }
}

/// AbiReturn for `Value` — generic fallback that passes raw ABI-decoded values through.
/// Used for struct arrays and complex types where a specific Rust type isn't available.
/// Decodes a single ABI element; the caller must set `abi_type_override` to decode properly.
impl AbiReturn for Value {
    fn abi_types() -> Vec<AbiType> {
        // Default: single uint256 slot. Callers should use abi_type_override for complex types.
        vec![AbiType::Uint(256)]
    }
    fn from_abi_values(values: &[Value]) -> Self {
        match values.len() {
            0 => Value::Default,
            1 => values[0].clone(),
            _ => Value::Tuple(values.to_vec()),
        }
    }
}

/// AbiReturn for tuples — each element provides its own ABI type.
macro_rules! impl_abi_return_tuple {
    ($($idx:tt : $T:ident),+) => {
        impl<$($T: AbiReturn),+> AbiReturn for ($($T,)+) {
            fn abi_types() -> Vec<AbiType> {
                let mut types = Vec::new();
                $( types.extend($T::abi_types()); )+
                types
            }
            fn from_abi_values(values: &[Value]) -> Self {
                let mut _offset = 0usize;
                ($({
                    let count = $T::abi_types().len();
                    let result = $T::from_abi_values(&values[_offset.._offset + count]);
                    _offset += count;
                    let _ = $idx; // suppress unused
                    result
                },)+)
            }
        }
    };
}

impl_abi_return_tuple!(0: A, 1: B);
impl_abi_return_tuple!(0: A, 1: B, 2: C);
impl_abi_return_tuple!(0: A, 1: B, 2: C, 3: D);
impl_abi_return_tuple!(0: A, 1: B, 2: C, 3: D, 4: E);
impl_abi_return_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F);
impl_abi_return_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G);
impl_abi_return_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H);
impl_abi_return_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I);
impl_abi_return_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J);
impl_abi_return_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K);
impl_abi_return_tuple!(0: A, 1: B, 2: C, 3: D, 4: E, 5: F, 6: G, 7: H, 8: I, 9: J, 10: K, 11: L);

// --- Bit masking utilities ---

/// Mask a U256 to `bits` width.
pub fn mask_uint(val: U256, bits: u16) -> U256 {
    if bits >= 256 {
        val
    } else {
        let mask = (U256::from(1) << bits) - U256::from(1);
        val & mask
    }
}

/// Mask an I256 to `bits` width (sign-extend).
pub fn mask_int(val: I256, bits: u16) -> I256 {
    if bits >= 256 {
        return val;
    }
    // Convert to raw U256, mask, then sign-extend
    let raw = val.into_raw();
    let masked = mask_uint(raw, bits);
    // Check sign bit
    let sign_bit = U256::from(1) << (bits - 1);
    if masked & sign_bit != U256::ZERO {
        // Negative: sign-extend by ORing high bits
        let extension = !(U256::from(1).checked_shl(bits.into()).unwrap_or(U256::ZERO).wrapping_sub(U256::from(1)));
        I256::from_raw(masked | extension)
    } else {
        I256::from_raw(masked)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_into_value_u8() {
        let v: Value = 42u8.into_value();
        match v {
            Value::Uint { bits, val } => {
                assert_eq!(bits, 8);
                assert_eq!(val, U256::from(42));
            }
            _ => panic!("expected Uint"),
        }
    }

    #[test]
    fn test_into_value_u16() {
        let v: Value = 1000u16.into_value();
        match v {
            Value::Uint { bits, val } => {
                assert_eq!(bits, 16);
                assert_eq!(val, U256::from(1000));
            }
            _ => panic!("expected Uint"),
        }
    }

    #[test]
    fn test_into_value_u32() {
        let v: Value = 100_000u32.into_value();
        match v {
            Value::Uint { bits, val } => {
                assert_eq!(bits, 32);
                assert_eq!(val, U256::from(100_000));
            }
            _ => panic!("expected Uint"),
        }
    }

    #[test]
    fn test_into_value_u64_bits() {
        let v: Value = 999u64.into_value();
        match v {
            Value::Uint { bits, .. } => assert_eq!(bits, 64),
            _ => panic!("expected Uint"),
        }
    }

    #[test]
    fn test_into_value_u128_bits() {
        let v: Value = 999u128.into_value();
        match v {
            Value::Uint { bits, .. } => assert_eq!(bits, 128),
            _ => panic!("expected Uint"),
        }
    }

    #[test]
    fn test_into_value_i8() {
        let v: Value = (-5i8).into_value();
        match v {
            Value::Int { bits, val } => {
                assert_eq!(bits, 8);
                assert_eq!(val, I256::try_from(-5i64).unwrap());
            }
            _ => panic!("expected Int"),
        }
    }

    #[test]
    fn test_into_value_i32() {
        let v: Value = (-100_000i32).into_value();
        match v {
            Value::Int { bits, val } => {
                assert_eq!(bits, 32);
                assert_eq!(val, I256::try_from(-100_000i64).unwrap());
            }
            _ => panic!("expected Int"),
        }
    }

    #[test]
    fn test_into_value_i64() {
        let v: Value = (-999i64).into_value();
        match v {
            Value::Int { bits, val } => {
                assert_eq!(bits, 64);
                assert_eq!(val, I256::try_from(-999i64).unwrap());
            }
            _ => panic!("expected Int"),
        }
    }

    #[test]
    fn test_into_value_i128() {
        let v: Value = (-1i128).into_value();
        match v {
            Value::Int { bits, .. } => assert_eq!(bits, 128),
            _ => panic!("expected Int"),
        }
    }

    #[test]
    fn test_into_value_vec_string() {
        let v: Value = vec!["hello".to_string(), "world".to_string()].into_value();
        match v {
            Value::Array(arr) => {
                assert_eq!(arr.len(), 2);
                assert!(matches!(&arr[0], Value::String(s) if s == "hello"));
                assert!(matches!(&arr[1], Value::String(s) if s == "world"));
            }
            _ => panic!("expected Array"),
        }
    }

    #[test]
    fn test_into_value_vec_bytes() {
        let v: Value = vec![vec![1u8, 2], vec![3u8]].into_value();
        match v {
            Value::Array(arr) => {
                assert_eq!(arr.len(), 2);
                assert!(matches!(&arr[0], Value::Bytes(b) if b == &[1, 2]));
                assert!(matches!(&arr[1], Value::Bytes(b) if b == &[3]));
            }
            _ => panic!("expected Array"),
        }
    }

    #[test]
    fn test_into_value_tuple_12() {
        let v: Value = (
            U256::from(1), U256::from(2), U256::from(3), U256::from(4),
            U256::from(5), U256::from(6), U256::from(7), U256::from(8),
            U256::from(9), U256::from(10), U256::from(11), U256::from(12),
        ).into_value();
        match v {
            Value::Tuple(elems) => assert_eq!(elems.len(), 12),
            _ => panic!("expected Tuple"),
        }
    }

    #[test]
    fn test_mask_uint() {
        assert_eq!(mask_uint(U256::from(256), 8), U256::from(0));
        assert_eq!(mask_uint(U256::from(255), 8), U256::from(255));
        assert_eq!(mask_uint(U256::MAX, 8), U256::from(255));
        assert_eq!(mask_uint(U256::MAX, 256), U256::MAX);
    }

    #[test]
    fn test_mask_int() {
        // -1 as int8 = 0xFF in raw, should stay -1
        let neg1 = I256::MINUS_ONE;
        let masked = mask_int(neg1, 8);
        assert_eq!(masked, I256::MINUS_ONE);

        // 127 as int8 should stay 127
        let v127 = I256::try_from(127i64).unwrap();
        assert_eq!(mask_int(v127, 8), v127);

        // 128 as int8 should become -128
        let v128 = I256::try_from(128i64).unwrap();
        let expected = I256::try_from(-128i64).unwrap();
        assert_eq!(mask_int(v128, 8), expected);
    }

    #[test]
    fn test_value_is_true() {
        assert!(Value::Bool(true).is_true());
        assert!(!Value::Bool(false).is_true());
        assert!(Value::uint(256, U256::from(1)).is_true());
        assert!(!Value::uint(256, U256::ZERO).is_true());
    }
}
