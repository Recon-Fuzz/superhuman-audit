/// Strategy descriptors for Solidity type → ValueStrategy mapping,
/// plus `ClampRange` for per-action value clamping.

use alloy_primitives::{I256, U256};
use sol_sym_engine::value::Value;

/// Clamping range for fuzzed values.
///
/// Applied after random generation to constrain values within a domain-specific range.
#[derive(Debug, Clone)]
pub enum ClampRange {
    U256Range(U256, U256),
    I256Range(I256, I256),
    /// Enum variant count — clamps to 0..variant_count-1.
    EnumRange(u8),
}

impl From<std::ops::RangeInclusive<u64>> for ClampRange {
    fn from(r: std::ops::RangeInclusive<u64>) -> Self {
        ClampRange::U256Range(U256::from(*r.start()), U256::from(*r.end()))
    }
}

impl From<std::ops::RangeInclusive<U256>> for ClampRange {
    fn from(r: std::ops::RangeInclusive<U256>) -> Self {
        ClampRange::U256Range(*r.start(), *r.end())
    }
}

/// Clamp a fuzzed `Value` to the given range (modular reduction).
pub fn clamp_value(val: &mut Value, range: &ClampRange) {
    match range {
        ClampRange::U256Range(lo, hi) => {
            let v = val.to_u256();
            if hi >= lo {
                let span = hi - lo + U256::from(1u64);
                let clamped = lo + (v % span);
                *val = Value::uint(256u16, clamped);
            }
        }
        ClampRange::I256Range(lo, hi) => {
            let v = val.to_i256();
            if v < *lo {
                *val = Value::int(256u16, *lo);
            } else if v > *hi {
                *val = Value::int(256u16, *hi);
            }
        }
        ClampRange::EnumRange(count) => {
            let v = val.to_u256();
            let clamped = v % U256::from(*count);
            *val = Value::uint(256u16, clamped);
        }
    }
}

/// Strategy descriptor for generating a Solidity value.
/// Used by encoding.rs and fuzzer.rs to determine byte layout and random generation.
#[derive(Debug, Clone)]
pub enum ValueStrategy {
    /// address: select from known pool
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

    // Tuple type: (T1,T2,...) — split by commas respecting nested parens
    if s.starts_with('(') && s.ends_with(')') {
        let inner = &s[1..s.len() - 1];
        if inner.is_empty() {
            return ValueStrategy::Tuple { elements: vec![] };
        }
        let mut elements = Vec::new();
        let mut depth = 0;
        let mut start = 0;
        for (i, c) in inner.char_indices() {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                ',' if depth == 0 => {
                    elements.push(strategy_for_type(inner[start..i].trim()));
                    start = i + 1;
                }
                _ => {}
            }
        }
        elements.push(strategy_for_type(inner[start..].trim()));
        return ValueStrategy::Tuple { elements };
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
}
