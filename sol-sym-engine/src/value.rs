use alloy_primitives::{Address, U256, I256};
use indexmap::IndexMap;
use std::collections::HashMap;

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
    Struct(IndexMap<String, Value>),
    /// enum as uint8
    Enum(u8),
    /// mapping (key → value) stored in-memory
    Mapping(HashMap<U256, Value>),
    /// zero/uninitialized default value
    Default,
}

impl Value {
    // --- Constructors ---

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

    /// Get struct field by name.
    pub fn get_field(&self, name: &str) -> Value {
        match self {
            Value::Struct(map) => map.get(name).cloned().unwrap_or(Value::Default),
            _ => Value::Default,
        }
    }

    /// Set struct field by name.
    pub fn set_field(&mut self, name: &str, val: Value) {
        // Auto-promote Default to Struct (for mapping entries not yet initialized)
        if matches!(self, Value::Default) {
            *self = Value::Struct(indexmap::IndexMap::new());
        }
        if let Value::Struct(ref mut map) = self {
            map.insert(name.to_string(), val);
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

impl IntoValue for u64 {
    fn into_value(self) -> Value {
        Value::Uint { bits: 256, val: U256::from(self) }
    }
}

impl IntoValue for u128 {
    fn into_value(self) -> Value {
        Value::Uint { bits: 256, val: U256::from(self) }
    }
}

impl IntoValue for std::string::String {
    fn into_value(self) -> Value {
        Value::String(self)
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

/// Extract a typed result from raw ABI-encoded return data.
pub trait FromReturnData: Sized {
    fn from_return_data(data: &[u8]) -> Self;
}

impl FromReturnData for () {
    fn from_return_data(_data: &[u8]) {}
}

impl FromReturnData for U256 {
    fn from_return_data(data: &[u8]) -> Self {
        if data.len() >= 32 {
            U256::from_be_slice(&data[..32])
        } else {
            U256::ZERO
        }
    }
}

impl FromReturnData for Address {
    fn from_return_data(data: &[u8]) -> Self {
        if data.len() >= 32 {
            Address::from_slice(&data[12..32])
        } else {
            Address::ZERO
        }
    }
}

impl FromReturnData for bool {
    fn from_return_data(data: &[u8]) -> Self {
        if data.len() >= 32 {
            data[31] != 0
        } else {
            false
        }
    }
}

impl FromReturnData for Vec<u8> {
    fn from_return_data(data: &[u8]) -> Self {
        data.to_vec()
    }
}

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
