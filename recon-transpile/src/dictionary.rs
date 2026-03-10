//! Type-keyed value dictionary for coverage-guided fuzzing.
//!
//! Thread-local dictionary seeded with DeFi constants, actor addresses,
//! and harvested return values / storage slots. Used by `random_value()`
//! to bias 15% of generated values toward previously-observed interesting values.

use std::cell::RefCell;
use std::collections::HashMap;

use alloy_primitives::{Address, U256};
use rand::Rng;
use sol_sym_engine::value::Value;

use crate::runtime::HarnessConfig;

/// Type-keyed value store.
pub struct Dictionary {
    entries: HashMap<String, Vec<Value>>,
    /// Max entries per type key (evict oldest when exceeded).
    max_per_type: usize,
}

impl Dictionary {
    fn new(max_per_type: usize) -> Self {
        Self {
            entries: HashMap::new(),
            max_per_type,
        }
    }

    fn insert(&mut self, type_key: &str, value: Value) {
        let bucket = self.entries.entry(type_key.to_string()).or_default();
        // Dedup: don't insert if already present
        if bucket.contains(&value) {
            return;
        }
        if bucket.len() >= self.max_per_type {
            bucket.remove(0); // evict oldest
        }
        bucket.push(value);
    }

    fn pick<R: Rng>(&self, rng: &mut R, type_key: &str) -> Option<Value> {
        if let Some(bucket) = self.entries.get(type_key) {
            if !bucket.is_empty() {
                let idx = rng.gen_range(0..bucket.len());
                return Some(bucket[idx].clone());
            }
        }
        None
    }

    fn len(&self) -> usize {
        self.entries.values().map(|v| v.len()).sum()
    }
}

thread_local! {
    static DICTIONARY: RefCell<Dictionary> = RefCell::new(Dictionary::new(256));
}

/// Seed the dictionary with actors, DeFi constants, and deployed addresses.
pub fn init_dictionary(config: &HarnessConfig) {
    DICTIONARY.with(|d| {
        let mut dict = d.borrow_mut();
        *dict = Dictionary::new(256);

        // Actor addresses
        for addr in &config.actors {
            dict.insert("address", Value::Address(*addr));
        }

        // Common DeFi constants for uint256
        let defi_constants: &[U256] = &[
            U256::ZERO,
            U256::from(1u64),
            U256::from(100u64),
            U256::from(1_000_000u64),           // 1e6 (USDC decimals)
            U256::from(1_000_000_000u64),       // 1e9 (gwei)
            U256::from(1_000_000_000_000_000_000u64), // 1e18 (ETH/token decimals)
            U256::from(10u64).pow(U256::from(27u64)),   // 1e27 (RAY)
            U256::MAX,
            U256::MAX / U256::from(2u64),
            // Common basis points / percentages
            U256::from(10_000u64),              // 100% in bps
            U256::from(100u64),                 // 1% in bps
            U256::from(50u64),                  // 0.5% in bps
            U256::from(3000u64),                // 30% in bps (common fee)
        ];
        for &val in defi_constants {
            dict.insert("uint256", Value::uint(256, val));
        }

        // Seed smaller uint types with small constants too
        for bits in [8u16, 16, 32, 64, 128] {
            let max = if bits >= 128 {
                U256::MAX >> (256 - bits)
            } else {
                (U256::from(1u64) << bits) - U256::from(1u64)
            };
            dict.insert(&format!("uint{}", bits), Value::uint(bits, U256::ZERO));
            dict.insert(&format!("uint{}", bits), Value::uint(bits, U256::from(1u64)));
            dict.insert(&format!("uint{}", bits), Value::uint(bits, max));
        }

        // bytes32 zero
        dict.insert("bytes32", Value::FixedBytes { size: 32, val: [0u8; 32] });

        // User-provided seed constants
        for (type_key, value) in &config.seed_constants {
            dict.insert(type_key, value.clone());
        }
    });
}

/// Add a value to the dictionary. Thread-safe via thread-local.
pub fn add_to_dictionary(type_key: &str, value: Value) {
    DICTIONARY.with(|d| {
        d.borrow_mut().insert(type_key, value);
    });
}

/// Pick a random value from the dictionary for the given type key.
/// For `uint{N<256}`, falls back to `uint256` bucket with masking.
pub fn pick_from_dictionary<R: Rng>(rng: &mut R, type_key: &str) -> Option<Value> {
    DICTIONARY.with(|d| {
        let dict = d.borrow();
        // Try exact match first
        if let Some(v) = dict.pick(rng, type_key) {
            return Some(v);
        }
        // For uint types smaller than 256, try falling back to uint256 with mask
        if let Some(bits_str) = type_key.strip_prefix("uint") {
            if let Ok(bits) = bits_str.parse::<u16>() {
                if bits < 256 {
                    if let Some(v) = dict.pick(rng, "uint256") {
                        if let Value::Uint { val, .. } = &v {
                            let mask = (U256::from(1u64) << bits) - U256::from(1u64);
                            return Some(Value::uint(bits, *val & mask));
                        }
                    }
                }
            }
        }
        // For int types, try uint of same size
        if let Some(bits_str) = type_key.strip_prefix("int") {
            if let Ok(bits) = bits_str.parse::<u16>() {
                let uint_key = format!("uint{}", bits);
                if let Some(v) = dict.pick(rng, &uint_key) {
                    if let Value::Uint { val, .. } = &v {
                        return Some(Value::int(
                            bits,
                            alloy_primitives::I256::from_raw(*val),
                        ));
                    }
                }
            }
        }
        None
    })
}

/// Total number of entries across all type keys.
pub fn dictionary_len() -> usize {
    DICTIONARY.with(|d| d.borrow().len())
}

/// Convert current dictionary entries into LibAFL `Tokens` for token-level mutations.
/// U256 → 32-byte big-endian, Address → 20 bytes, etc.
pub fn to_libafl_tokens() -> libafl::mutators::token_mutations::Tokens {
    use libafl::mutators::token_mutations::Tokens;

    let mut tokens = Tokens::new();
    DICTIONARY.with(|d| {
        let dict = d.borrow();
        for (_type_key, values) in &dict.entries {
            for value in values {
                let bytes = value_to_token_bytes(value);
                if !bytes.is_empty() {
                    tokens.add_token(&bytes);
                }
            }
        }
    });
    tokens
}

/// Convert a Value to raw bytes for token mutation.
fn value_to_token_bytes(value: &Value) -> Vec<u8> {
    match value {
        Value::Uint { val, .. } => val.to_be_bytes::<32>().to_vec(),
        Value::Int { val, .. } => val.into_raw().to_be_bytes::<32>().to_vec(),
        Value::Address(addr) => addr.as_slice().to_vec(),
        Value::FixedBytes { size, val } => val[..*size as usize].to_vec(),
        Value::Bytes(b) => b.clone(),
        Value::String(s) => s.as_bytes().to_vec(),
        Value::Bool(b) => vec![if *b { 1 } else { 0 }],
        _ => vec![],
    }
}

/// Write a libfuzzer-format dictionary file with DeFi constants and actor addresses.
/// Format: `key="<hex bytes>"` — one per line. Values are 32-byte big-endian encoded.
pub fn write_libfuzzer_dictionary(path: &std::path::Path, actors: &[Address]) {
    use std::io::Write;

    let defi_constants: &[U256] = &[
        U256::ZERO,
        U256::from(1u64),
        U256::from(100u64),
        U256::from(1_000_000u64),
        U256::from(1_000_000_000u64),
        U256::from(1_000_000_000_000_000_000u64),
        U256::from(10u64).pow(U256::from(27u64)),
        U256::MAX,
        U256::MAX / U256::from(2u64),
        U256::from(10_000u64),
        U256::from(3000u64),
    ];

    let mut f = std::fs::File::create(path).expect("create dictionary file");
    writeln!(f, "# Auto-generated libfuzzer dictionary for recon").unwrap();
    writeln!(f, "# DeFi constants (32-byte big-endian)").unwrap();

    for (i, val) in defi_constants.iter().enumerate() {
        let bytes = val.to_be_bytes::<32>();
        let hex = alloy_primitives::hex::encode(bytes);
        writeln!(f, "defi_const_{}=\"\\x{}\"", i,
            hex.as_bytes().chunks(2).map(|c| std::str::from_utf8(c).unwrap())
                .collect::<Vec<_>>().join("\\x")
        ).unwrap();
    }

    writeln!(f, "# Actor addresses (20-byte)").unwrap();
    for (i, addr) in actors.iter().enumerate() {
        let hex = alloy_primitives::hex::encode(addr);
        writeln!(f, "actor_{}=\"\\x{}\"", i,
            hex.as_bytes().chunks(2).map(|c| std::str::from_utf8(c).unwrap())
                .collect::<Vec<_>>().join("\\x")
        ).unwrap();
    }
}

/// Derive a dictionary type key from a concrete `Value`.
fn value_type_key(value: &Value) -> String {
    match value {
        Value::Uint { bits, .. } => format!("uint{}", bits),
        Value::Int { bits, .. } => format!("int{}", bits),
        Value::Address(_) => "address".into(),
        Value::Bool(_) => "bool".into(),
        Value::FixedBytes { size, .. } => format!("bytes{}", size),
        Value::Bytes(_) => "bytes".into(),
        Value::String(_) => "string".into(),
        Value::Enum(_) => "uint8".into(),
        Value::Struct(fields) => {
            let keys: Vec<String> = fields.values().map(value_type_key).collect();
            format!("struct({})", keys.join(","))
        }
        Value::Tuple(items) => {
            let keys: Vec<String> = items.iter().map(value_type_key).collect();
            format!("tuple({})", keys.join(","))
        }
        Value::Array(items) => {
            if items.is_empty() { "array()".into() }
            else { format!("array({})", value_type_key(&items[0])) }
        }
        Value::Mapping(_) | Value::Function(_) | Value::Default => String::new(),
    }
}

/// Harvest interesting values from a `Value`, recursively handling complex types.
/// Extracts uint, address, and other typed values from structs, arrays, tuples, etc.
pub fn harvest_value(value: &Value) {
    match value {
        Value::Uint { bits, val } => {
            if *val > U256::from(1u64) {
                add_to_dictionary(&format!("uint{}", bits), value.clone());
                // Also add to uint256 bucket for cross-size pollination
                if *bits < 256 {
                    add_to_dictionary("uint256", Value::uint(256, *val));
                }
            }
        }
        Value::Int { bits, val } => {
            if *val != alloy_primitives::I256::ZERO {
                add_to_dictionary(&format!("int{}", bits), value.clone());
            }
        }
        Value::Address(addr) => {
            if *addr != Address::ZERO {
                add_to_dictionary("address", value.clone());
            }
        }
        Value::FixedBytes { size, .. } => {
            add_to_dictionary(&format!("bytes{}", size), value.clone());
        }
        Value::Bool(_) => {} // not useful to dictionary
        Value::Bytes(b) => {
            if !b.is_empty() {
                add_to_dictionary("bytes", value.clone());
            }
        }
        Value::String(s) => {
            if !s.is_empty() {
                add_to_dictionary("string", value.clone());
            }
        }
        // Store whole complex types AND recurse into their fields
        Value::Array(items) => {
            if !items.is_empty() {
                let inner_key = value_type_key(&items[0]);
                if !inner_key.is_empty() {
                    add_to_dictionary(&format!("array({})", inner_key), value.clone());
                }
            }
            for item in items {
                harvest_value(item);
            }
        }
        Value::Tuple(items) => {
            let elem_keys: Vec<String> = items.iter().map(value_type_key).collect();
            let key = format!("tuple({})", elem_keys.join(","));
            add_to_dictionary(&key, value.clone());
            for item in items {
                harvest_value(item);
            }
        }
        Value::Struct(fields) => {
            let field_keys: Vec<String> = fields.values().map(value_type_key).collect();
            let key = format!("struct({})", field_keys.join(","));
            add_to_dictionary(&key, value.clone());
            for (_, v) in fields {
                harvest_value(v);
            }
        }
        Value::Enum(v) => {
            add_to_dictionary("uint8", Value::uint(8, U256::from(*v)));
        }
        Value::Mapping(_) | Value::Function(_) | Value::Default => {}
    }
}

/// Harvest interesting values from raw ABI-encoded return data (32-byte chunks).
/// Extracts uint256 values and potential addresses.
pub fn harvest_return_data(data: &[u8]) {
    for chunk in data.chunks(32) {
        if chunk.len() == 32 {
            let val = U256::from_be_slice(chunk);
            if val > U256::from(1u64) {
                add_to_dictionary("uint256", Value::uint(256, val));
                // If value fits in 20 bytes, also add as address
                if val.leading_zeros() >= 96 {
                    use alloy_primitives::B256;
                    add_to_dictionary(
                        "address",
                        Value::Address(Address::from_word(B256::from(val.to_be_bytes::<32>()))),
                    );
                }
            }
        }
    }
}

/// Harvest interesting values from revert data.
/// Skips the first 4 bytes (error selector) and parses remaining as 32-byte chunks.
pub fn harvest_revert_data(data: &[u8]) {
    if data.len() <= 4 {
        return;
    }
    let payload = &data[4..];
    for chunk in payload.chunks(32) {
        if chunk.len() == 32 {
            let val = U256::from_be_slice(chunk);
            if val > U256::from(1u64) {
                add_to_dictionary("uint256", Value::uint(256, val));
                if val.leading_zeros() >= 96 {
                    use alloy_primitives::B256;
                    add_to_dictionary(
                        "address",
                        Value::Address(Address::from_word(B256::from(val.to_be_bytes::<32>()))),
                    );
                }
            }
        }
    }
}

/// Harvest interesting values from emitted events (topics + data).
pub fn harvest_events(events: &[sol_sym_engine::context::EmittedEvent]) {
    for event in events {
        // Topics[1..] contain indexed parameters
        for topic in event.topics.iter().skip(1) {
            let val = U256::from_be_bytes(*topic);
            if val > U256::from(1u64) {
                add_to_dictionary("uint256", Value::uint(256, val));
                if val.leading_zeros() >= 96 {
                    use alloy_primitives::B256;
                    add_to_dictionary(
                        "address",
                        Value::Address(Address::from_word(B256::from(val.to_be_bytes::<32>()))),
                    );
                }
            }
        }
        // Event data as 32-byte chunks
        for chunk in event.data.chunks(32) {
            if chunk.len() == 32 {
                let val = U256::from_be_slice(chunk);
                if val > U256::from(1u64) {
                    add_to_dictionary("uint256", Value::uint(256, val));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn test_dictionary_seed_and_pick() {
        let actors = crate::runtime::build_actors(3);
        let config = HarnessConfig {
            actors,
            actions: vec![],
            invariants: vec![],
            optimizations: vec![],
            deploy_fn: Box::new(|_| Address::ZERO),
            before_hook: None,
            after_hook: None,
            phases: None,
            allowed_reverts: vec![],
            must_succeed_predicates: vec![],
            native_invariants: vec![],
            native_before_hook: None,
            native_after_hook: None,
            native_actions: vec![],
            dispatch_target: None,
            weights: vec![],
            preconditions: vec![], seed_constants: vec![],
            state_reset_fn: None,
            coverage_edge_count: 0, ctx_actions: vec![],
        };
        init_dictionary(&config);

        let mut rng = rand::rngs::SmallRng::seed_from_u64(42);
        // Should find addresses
        let addr_val = pick_from_dictionary(&mut rng, "address");
        assert!(addr_val.is_some());
        // Should find uint256 constants
        let uint_val = pick_from_dictionary(&mut rng, "uint256");
        assert!(uint_val.is_some());
        // uint128 should fall back to uint256 with mask
        let uint128_val = pick_from_dictionary(&mut rng, "uint128");
        assert!(uint128_val.is_some());
        // Total length should be non-zero
        assert!(dictionary_len() > 0);
    }

    #[test]
    fn test_dictionary_dedup() {
        DICTIONARY.with(|d| *d.borrow_mut() = Dictionary::new(256));
        add_to_dictionary("uint256", Value::uint(256, U256::from(42u64)));
        add_to_dictionary("uint256", Value::uint(256, U256::from(42u64)));
        assert_eq!(dictionary_len(), 1);
    }

    #[test]
    fn test_dictionary_eviction() {
        DICTIONARY.with(|d| *d.borrow_mut() = Dictionary::new(3));
        add_to_dictionary("uint256", Value::uint(256, U256::from(1u64)));
        add_to_dictionary("uint256", Value::uint(256, U256::from(2u64)));
        add_to_dictionary("uint256", Value::uint(256, U256::from(3u64)));
        add_to_dictionary("uint256", Value::uint(256, U256::from(4u64)));
        // Should have evicted the oldest (1)
        assert_eq!(dictionary_len(), 3);
        let mut rng = rand::rngs::SmallRng::seed_from_u64(0);
        // All picks should be 2, 3, or 4
        for _ in 0..20 {
            if let Some(Value::Uint { val, .. }) = pick_from_dictionary(&mut rng, "uint256") {
                assert!(val >= U256::from(2u64));
            }
        }
    }

    #[test]
    fn test_harvest_value_complex() {
        DICTIONARY.with(|d| *d.borrow_mut() = Dictionary::new(256));
        // Harvest a struct with nested values
        let mut fields = indexmap::IndexMap::new();
        fields.insert("amount".to_string(), Value::uint(256, U256::from(1000u64)));
        fields.insert("recipient".to_string(), Value::Address(Address::repeat_byte(0xAB)));
        let s = Value::Struct(fields);
        harvest_value(&s);
        assert!(dictionary_len() >= 2); // uint256 + address

        // Harvest array
        let arr = Value::Array(vec![
            Value::uint(128, U256::from(999u64)),
            Value::uint(128, U256::from(888u64)),
        ]);
        harvest_value(&arr);
        // Should have added uint128 entries + uint256 cross-pollination
        assert!(dictionary_len() >= 4);

        // Harvest tuple
        let tup = Value::Tuple(vec![
            Value::Bool(true),
            Value::uint(64, U256::from(42u64)),
        ]);
        harvest_value(&tup);
        assert!(dictionary_len() >= 5);
    }

    #[test]
    fn test_int_fallback() {
        DICTIONARY.with(|d| *d.borrow_mut() = Dictionary::new(256));
        add_to_dictionary("uint256", Value::uint(256, U256::from(100u64)));
        let mut rng = rand::rngs::SmallRng::seed_from_u64(42);
        let int_val = pick_from_dictionary(&mut rng, "int256");
        assert!(int_val.is_some());
        if let Some(Value::Int { val, .. }) = int_val {
            assert_eq!(val, alloy_primitives::I256::try_from(100i64).unwrap());
        }
    }
}
