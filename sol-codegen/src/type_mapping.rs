use proc_macro2::TokenStream;
use quote::quote;

/// Map a Solidity type string to the corresponding Rust type representation.
/// In our transpiled code, most things are `Value`, but we need type info
/// for the engine calls (bit width, signedness).
pub fn sol_type_to_rust(type_string: &str) -> TypeInfo {
    let s = type_string.trim();

    // Constant type strings from solc AST (e.g. "int_const -4", "rational_const 1 / 3")
    if s.starts_with("int_const") {
        return TypeInfo::int(256);
    }
    if s.starts_with("rational_const") {
        // Rational constants that end up in integer context are treated as int256
        return TypeInfo::int(256);
    }

    // Elementary types
    if let Some(bits) = parse_uint(s) {
        return TypeInfo::uint(bits);
    }
    if let Some(bits) = parse_int(s) {
        return TypeInfo::int(bits);
    }
    if s == "bool" {
        return TypeInfo::bool();
    }
    if s == "address" || s == "address payable" {
        return TypeInfo::address();
    }
    if let Some(size) = parse_bytes_fixed(s) {
        return TypeInfo::fixed_bytes(size);
    }
    if s == "bytes" {
        return TypeInfo::dynamic_bytes();
    }
    if s == "string" {
        return TypeInfo::string();
    }

    // Arrays
    if s.ends_with("[]") {
        let inner = &s[..s.len() - 2];
        return TypeInfo::dynamic_array(Box::new(sol_type_to_rust(inner)));
    }
    if let Some(idx) = s.rfind('[') {
        if s.ends_with(']') {
            let inner = &s[..idx];
            let len_str = &s[idx + 1..s.len() - 1];
            let inner_type = Box::new(sol_type_to_rust(inner));
            if let Ok(size) = len_str.parse::<usize>() {
                return TypeInfo::fixed_array(inner_type, size);
            }
            return TypeInfo::dynamic_array(inner_type);
        }
    }

    // Mapping
    if s.starts_with("mapping(") {
        return TypeInfo::mapping();
    }

    // Tuple
    if s.starts_with("tuple(") || s.starts_with("(") {
        return TypeInfo::tuple();
    }

    // Fallback: treat as struct/user-defined
    TypeInfo::value_type()
}

/// Parse "uintN" → Some(N).
fn parse_uint(s: &str) -> Option<u16> {
    if s == "uint" {
        return Some(256);
    }
    s.strip_prefix("uint").and_then(|n| n.parse().ok())
}

/// Parse "intN" → Some(N).
fn parse_int(s: &str) -> Option<u16> {
    if s == "int" {
        return Some(256);
    }
    s.strip_prefix("int").and_then(|n| n.parse().ok())
}

/// Parse "bytesN" → Some(N) for fixed bytes.
pub(crate) fn parse_bytes_fixed(s: &str) -> Option<u8> {
    if s == "bytes" {
        return None; // dynamic bytes, not fixed
    }
    let n: u8 = s.strip_prefix("bytes")?.parse().ok()?;
    if n >= 1 && n <= 32 {
        Some(n)
    } else {
        None
    }
}

/// Type information needed for codegen.
#[derive(Debug, Clone)]
pub struct TypeInfo {
    pub bits: u16,
    pub signed: bool,
    pub kind: TypeKind,
}

#[derive(Debug, Clone)]
pub enum TypeKind {
    Uint,
    Int,
    Bool,
    Address,
    FixedBytes(u8),
    DynamicBytes,
    String,
    DynamicArray(Box<TypeInfo>),
    FixedArray(Box<TypeInfo>, usize),
    Mapping,
    Tuple,
    /// Generic Value type (structs, enums, UDVT, etc.)
    Value,
}

impl TypeInfo {
    pub fn uint(bits: u16) -> Self {
        Self { bits, signed: false, kind: TypeKind::Uint }
    }
    pub fn int(bits: u16) -> Self {
        Self { bits, signed: true, kind: TypeKind::Int }
    }
    pub fn bool() -> Self {
        Self { bits: 8, signed: false, kind: TypeKind::Bool }
    }
    pub fn address() -> Self {
        Self { bits: 160, signed: false, kind: TypeKind::Address }
    }
    pub fn fixed_bytes(size: u8) -> Self {
        Self { bits: (size as u16) * 8, signed: false, kind: TypeKind::FixedBytes(size) }
    }
    pub fn dynamic_bytes() -> Self {
        Self { bits: 0, signed: false, kind: TypeKind::DynamicBytes }
    }
    pub fn string() -> Self {
        Self { bits: 0, signed: false, kind: TypeKind::String }
    }
    pub fn dynamic_array(inner: Box<TypeInfo>) -> Self {
        Self { bits: 0, signed: false, kind: TypeKind::DynamicArray(inner) }
    }
    pub fn fixed_array(inner: Box<TypeInfo>, size: usize) -> Self {
        Self { bits: 0, signed: false, kind: TypeKind::FixedArray(inner, size) }
    }
    pub fn mapping() -> Self {
        Self { bits: 0, signed: false, kind: TypeKind::Mapping }
    }
    pub fn tuple() -> Self {
        Self { bits: 0, signed: false, kind: TypeKind::Tuple }
    }
    pub fn value_type() -> Self {
        Self { bits: 256, signed: false, kind: TypeKind::Value }
    }

    /// Generate an `abi::AbiType` constructor expression for this type.
    /// Used in generated `AbiReturn` impls for struct return decoding.
    pub fn abi_type_tokens(&self) -> TokenStream {
        match &self.kind {
            TypeKind::Uint => {
                let bits = self.bits;
                quote! { sol_sym_engine::abi::AbiType::Uint(#bits) }
            }
            TypeKind::Int => {
                let bits = self.bits;
                quote! { sol_sym_engine::abi::AbiType::Int(#bits) }
            }
            TypeKind::Bool => quote! { sol_sym_engine::abi::AbiType::Bool },
            TypeKind::Address => quote! { sol_sym_engine::abi::AbiType::Address },
            TypeKind::FixedBytes(size) => {
                let s = *size;
                quote! { sol_sym_engine::abi::AbiType::FixedBytes(#s) }
            }
            TypeKind::DynamicBytes => quote! { sol_sym_engine::abi::AbiType::Bytes },
            TypeKind::String => quote! { sol_sym_engine::abi::AbiType::String },
            TypeKind::DynamicArray(inner) => {
                let inner_tokens = inner.abi_type_tokens();
                quote! { sol_sym_engine::abi::AbiType::Array(Box::new(#inner_tokens)) }
            }
            TypeKind::FixedArray(inner, size) => {
                let inner_tokens = inner.abi_type_tokens();
                let n = *size;
                quote! { sol_sym_engine::abi::AbiType::FixedArray(Box::new(#inner_tokens), #n) }
            }
            // Mappings, tuples, generic Value — fall back to uint256
            _ => quote! { sol_sym_engine::abi::AbiType::Uint(256) },
        }
    }

    /// Generate a default Value expression for this type.
    pub fn default_value_tokens(&self) -> TokenStream {
        match &self.kind {
            TypeKind::Uint => {
                let bits = self.bits;
                quote! { Value::uint(#bits, U256::ZERO) }
            }
            TypeKind::Int => {
                let bits = self.bits;
                quote! { Value::int(#bits, I256::ZERO) }
            }
            TypeKind::Bool => quote! { Value::Bool(false) },
            TypeKind::Address => quote! { Value::Address(alloy_primitives::Address::ZERO) },
            TypeKind::FixedBytes(size) => {
                let s = *size;
                quote! { Value::fixed_bytes(#s, &[]) }
            }
            TypeKind::DynamicBytes => quote! { Value::Bytes(Vec::new()) },
            TypeKind::String => quote! { Value::String(String::new()) },
            TypeKind::DynamicArray(_) => quote! { Value::Array(Vec::new()) },
            TypeKind::FixedArray(inner, size) => {
                let elem_default = inner.default_value_tokens();
                let n = *size;
                quote! { Value::Array(vec![#elem_default; #n]) }
            }
            TypeKind::Mapping => quote! { mapping::value_mapping_default() },
            TypeKind::Tuple => quote! { Value::Tuple(Vec::new()) },
            TypeKind::Value => quote! { Value::Default },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_elementary() {
        assert!(matches!(sol_type_to_rust("uint256").kind, TypeKind::Uint));
        assert_eq!(sol_type_to_rust("uint256").bits, 256);

        assert!(matches!(sol_type_to_rust("uint8").kind, TypeKind::Uint));
        assert_eq!(sol_type_to_rust("uint8").bits, 8);

        assert!(matches!(sol_type_to_rust("int128").kind, TypeKind::Int));
        assert!(sol_type_to_rust("int128").signed);

        assert!(matches!(sol_type_to_rust("bool").kind, TypeKind::Bool));
        assert!(matches!(sol_type_to_rust("address").kind, TypeKind::Address));
        assert!(matches!(sol_type_to_rust("address payable").kind, TypeKind::Address));
    }

    #[test]
    fn test_parse_bytes() {
        assert!(matches!(sol_type_to_rust("bytes32").kind, TypeKind::FixedBytes(32)));
        assert!(matches!(sol_type_to_rust("bytes1").kind, TypeKind::FixedBytes(1)));
        assert!(matches!(sol_type_to_rust("bytes").kind, TypeKind::DynamicBytes));
        assert!(matches!(sol_type_to_rust("string").kind, TypeKind::String));
    }

    #[test]
    fn test_parse_array() {
        let arr = sol_type_to_rust("uint256[]");
        assert!(matches!(arr.kind, TypeKind::DynamicArray(_)));
    }

    #[test]
    fn test_parse_fixed_array() {
        let arr = sol_type_to_rust("address[3]");
        assert!(matches!(arr.kind, TypeKind::FixedArray(_, 3)));

        let arr = sol_type_to_rust("uint256[10]");
        assert!(matches!(arr.kind, TypeKind::FixedArray(_, 10)));
    }

    #[test]
    fn test_parse_uint_default() {
        assert_eq!(sol_type_to_rust("uint").bits, 256);
        assert_eq!(sol_type_to_rust("int").bits, 256);
    }
}
