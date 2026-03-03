/// Strategy descriptors for Solidity type -> proptest code generation.

/// Strategy descriptor for generating a Solidity value.
/// This is a template that the scaffold generator uses to emit proptest code.
/// We don't depend on proptest directly — we generate code that uses it.
#[derive(Debug, Clone)]
pub enum ValueStrategy {
    /// address: select from known pool + random
    Address,
    /// uint<bits>: weighted edge cases + random
    Uint { bits: u16 },
    /// int<bits>: weighted signed edge cases + random
    Int { bits: u16 },
    /// bool
    Bool,
    /// bytes (dynamic)
    Bytes,
    /// bytes<N> (fixed)
    FixedBytes { size: u8 },
    /// string
    StringVal,
    /// T[] dynamic array
    Array { element: Box<ValueStrategy> },
    /// T[N] fixed array
    FixedArray { element: Box<ValueStrategy>, size: usize },
    /// enum with N variants
    Enum { variant_count: u8 },
    /// struct with named fields
    Struct { fields: Vec<(String, ValueStrategy)> },
    /// tuple of strategies
    Tuple { elements: Vec<ValueStrategy> },
}

/// Parse a Solidity type string into a ValueStrategy.
pub fn strategy_for_type(type_string: &str) -> ValueStrategy {
    let s = type_string.trim();

    // Dynamic array: T[]
    if s.ends_with("[]") {
        let inner = &s[..s.len() - 2];
        return ValueStrategy::Array {
            element: Box::new(strategy_for_type(inner)),
        };
    }

    // Fixed array: T[N]
    if s.ends_with(']') {
        if let Some(bracket_pos) = s.rfind('[') {
            let inner = &s[..bracket_pos];
            let size_str = &s[bracket_pos + 1..s.len() - 1];
            if let Ok(size) = size_str.parse::<usize>() {
                return ValueStrategy::FixedArray {
                    element: Box::new(strategy_for_type(inner)),
                    size,
                };
            }
        }
    }

    // Mapping — not directly fuzzable, skip
    if s.starts_with("mapping(") {
        return ValueStrategy::Uint { bits: 256 }; // fallback
    }

    // Elementary types
    match s {
        "address" | "address payable" => return ValueStrategy::Address,
        "bool" => return ValueStrategy::Bool,
        "string" | "string memory" | "string calldata" => return ValueStrategy::StringVal,
        "bytes" | "bytes memory" | "bytes calldata" => return ValueStrategy::Bytes,
        _ => {}
    }

    // uint<N>
    if s.starts_with("uint") {
        let bits_str = &s[4..];
        let bits: u16 = if bits_str.is_empty() {
            256
        } else {
            bits_str.parse().unwrap_or(256)
        };
        return ValueStrategy::Uint { bits };
    }

    // int<N>
    if s.starts_with("int") {
        let bits_str = &s[3..];
        let bits: u16 = if bits_str.is_empty() {
            256
        } else {
            bits_str.parse().unwrap_or(256)
        };
        return ValueStrategy::Int { bits };
    }

    // bytes<N>
    if s.starts_with("bytes") {
        let size_str = &s[5..];
        if let Ok(size) = size_str.parse::<u8>() {
            if size >= 1 && size <= 32 {
                return ValueStrategy::FixedBytes { size };
            }
        }
    }

    // Default fallback: treat as uint256
    ValueStrategy::Uint { bits: 256 }
}

/// Generate proptest strategy code for a ValueStrategy.
/// Returns Rust code string that evaluates to `BoxedStrategy<Value>`.
pub fn strategy_to_code(strat: &ValueStrategy, address_pool_var: &str) -> String {
    match strat {
        ValueStrategy::Address => {
            format!(
                "prop::sample::select({addr_pool}.clone()).prop_map(Value::Address).boxed()",
                addr_pool = address_pool_var,
            )
        }
        ValueStrategy::Uint { bits } => {
            let bits = *bits;
            if bits <= 64 {
                let max = if bits == 64 {
                    "u64::MAX".to_string()
                } else {
                    format!("((1u64 << {}) - 1)", bits)
                };
                format!(
                    "prop_oneof![\
                        1 => Just(Value::uint({bits}, U256::ZERO)),\
                        1 => Just(Value::uint({bits}, U256::from(1u64))),\
                        1 => Just(Value::uint({bits}, U256::from({max}))),\
                        7 => (0u64..={max}).prop_map(move |v| Value::uint({bits}, U256::from(v)))\
                    ].boxed()",
                    bits = bits,
                    max = max,
                )
            } else {
                format!(
                    "prop_oneof![\
                        1 => Just(Value::uint({bits}, U256::ZERO)),\
                        1 => Just(Value::uint({bits}, U256::from(1u64))),\
                        8 => prop::array::uniform32(prop::num::u8::ANY).prop_map(move |bytes| {{\
                            Value::uint({bits}, U256::from_be_bytes(bytes))\
                        }})\
                    ].boxed()",
                    bits = bits,
                )
            }
        }
        ValueStrategy::Int { bits } => {
            let bits = *bits;
            format!(
                "prop_oneof![\
                    1 => Just(Value::int({bits}, I256::ZERO)),\
                    1 => Just(Value::int({bits}, I256::try_from(1i64).unwrap())),\
                    1 => Just(Value::int({bits}, I256::try_from(-1i64).unwrap())),\
                    7 => prop::array::uniform32(prop::num::u8::ANY).prop_map(move |bytes| {{\
                        Value::int({bits}, I256::from_raw(U256::from_be_bytes(bytes)))\
                    }})\
                ].boxed()",
                bits = bits,
            )
        }
        ValueStrategy::Bool => {
            "prop::bool::ANY.prop_map(Value::Bool).boxed()".to_string()
        }
        ValueStrategy::Bytes => {
            "prop::collection::vec(prop::num::u8::ANY, 0..100)\
                .prop_map(Value::Bytes).boxed()"
                .to_string()
        }
        ValueStrategy::FixedBytes { size } => {
            let size = *size;
            format!(
                "prop::array::uniform32(prop::num::u8::ANY)\
                    .prop_map(move |bytes| Value::FixedBytes {{ size: {size}, val: bytes }})\
                    .boxed()",
                size = size,
            )
        }
        ValueStrategy::StringVal => {
            "\"[a-zA-Z0-9]{{0,32}}\".prop_map(Value::String).boxed()".to_string()
        }
        ValueStrategy::Array { element } => {
            let elem_code = strategy_to_code(element, address_pool_var);
            format!(
                "prop::collection::vec({elem}, 0..10)\
                    .prop_map(Value::Array).boxed()",
                elem = elem_code,
            )
        }
        ValueStrategy::FixedArray { element, size } => {
            let elem_code = strategy_to_code(element, address_pool_var);
            format!(
                "prop::collection::vec({elem}, {size}..={size})\
                    .prop_map(Value::Array).boxed()",
                elem = elem_code,
                size = size,
            )
        }
        ValueStrategy::Enum { variant_count } => {
            format!(
                "(0u8..{count}).prop_map(Value::Enum).boxed()",
                count = variant_count,
            )
        }
        ValueStrategy::Struct { fields } => {
            if fields.is_empty() {
                return "Just(Value::Struct(IndexMap::new())).boxed()".to_string();
            }
            let mut parts = Vec::new();
            for (name, strat) in fields {
                let code = strategy_to_code(strat, address_pool_var);
                parts.push(format!("({code}).prop_map(|v| (\"{name}\".to_string(), v))"));
            }
            format!(
                "({}).prop_map(|fields| {{\
                    let mut m = IndexMap::new();\
                    // TODO: insert fields\
                    Value::Struct(m)\
                }}).boxed()",
                parts.join(", ")
            )
        }
        ValueStrategy::Tuple { elements } => {
            if elements.is_empty() {
                return "Just(Value::Tuple(vec![])).boxed()".to_string();
            }
            let parts: Vec<String> = elements
                .iter()
                .map(|e| strategy_to_code(e, address_pool_var))
                .collect();
            format!(
                "({}).prop_map(|t| Value::Tuple(vec![/* TODO */])).boxed()",
                parts.join(", "),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strategy_for_type_basic() {
        assert!(matches!(strategy_for_type("address"), ValueStrategy::Address));
        assert!(matches!(strategy_for_type("bool"), ValueStrategy::Bool));
        assert!(matches!(
            strategy_for_type("uint256"),
            ValueStrategy::Uint { bits: 256 }
        ));
        assert!(matches!(
            strategy_for_type("uint8"),
            ValueStrategy::Uint { bits: 8 }
        ));
        assert!(matches!(
            strategy_for_type("int128"),
            ValueStrategy::Int { bits: 128 }
        ));
        assert!(matches!(
            strategy_for_type("bytes32"),
            ValueStrategy::FixedBytes { size: 32 }
        ));
        assert!(matches!(
            strategy_for_type("bytes"),
            ValueStrategy::Bytes
        ));
        assert!(matches!(
            strategy_for_type("string"),
            ValueStrategy::StringVal
        ));
    }

    #[test]
    fn test_strategy_for_type_array() {
        match strategy_for_type("uint256[]") {
            ValueStrategy::Array { element } => {
                assert!(matches!(*element, ValueStrategy::Uint { bits: 256 }));
            }
            other => panic!("expected Array, got {:?}", other),
        }
    }

    #[test]
    fn test_strategy_for_type_fixed_array() {
        match strategy_for_type("address[3]") {
            ValueStrategy::FixedArray { element, size } => {
                assert!(matches!(*element, ValueStrategy::Address));
                assert_eq!(size, 3);
            }
            other => panic!("expected FixedArray, got {:?}", other),
        }
    }

    #[test]
    fn test_strategy_to_code() {
        let strat = ValueStrategy::Uint { bits: 256 };
        let code = strategy_to_code(&strat, "address_pool");
        assert!(code.contains("prop_oneof!"));
        assert!(code.contains("256"));
    }
}
