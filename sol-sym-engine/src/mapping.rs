use alloy_primitives::U256;
use crate::keccak;
use crate::storage::Storage;
use crate::value::Value;

/// Compute the storage slot for mapping[key] at base slot.
/// Solidity: keccak256(abi.encode(key, slot)) — key left-padded to 32 bytes, slot left-padded to 32 bytes.
pub fn mapping_slot(key: U256, base_slot: U256) -> U256 {
    keccak::keccak256_concat_cached(key, base_slot)
}

/// Compute slot for nested mapping: mapping[k1][k2].
pub fn nested_mapping_slot(keys: &[U256], base_slot: U256) -> U256 {
    let mut slot = base_slot;
    for key in keys {
        slot = mapping_slot(*key, slot);
    }
    slot
}

/// Mapping access helper — wraps storage for convenient get/set by key.
#[derive(Debug, Clone)]
pub struct MappingAccess {
    pub base_slot: U256,
}

impl MappingAccess {
    pub fn new(base_slot: U256) -> Self {
        Self { base_slot }
    }

    /// Get value at key from storage.
    pub fn get(&self, storage: &Storage, key: U256) -> Value {
        let slot = mapping_slot(key, self.base_slot);
        storage.load_value(slot)
    }

    /// Set value at key in storage.
    pub fn set(&self, storage: &mut Storage, key: U256, val: &Value) {
        let slot = mapping_slot(key, self.base_slot);
        storage.store_value(slot, val);
    }

    /// Get value at nested keys.
    pub fn get_nested(&self, storage: &Storage, keys: &[U256]) -> Value {
        let slot = nested_mapping_slot(keys, self.base_slot);
        storage.load_value(slot)
    }

    /// Set value at nested keys.
    pub fn set_nested(&self, storage: &mut Storage, keys: &[U256], val: &Value) {
        let slot = nested_mapping_slot(keys, self.base_slot);
        storage.store_value(slot, val);
    }
}

// --- Value-level mapping helpers (for transpiled code using in-memory mappings) ---

/// Get a value from a Value::Mapping by key. Returns Value::Default if not found.
pub fn value_mapping_get(map: &Value, key: &Value) -> Value {
    match map {
        Value::Mapping(m) => m.get(&key.to_u256()).cloned().unwrap_or(Value::Default),
        _ => Value::Default,
    }
}

/// Set a value in a Value::Mapping by key.
/// If `map` is `Value::Default`, it is auto-promoted to an empty `Value::Mapping` first.
pub fn value_mapping_set(map: &mut Value, key: &Value, val: Value) {
    if matches!(map, Value::Default) {
        *map = value_mapping_default();
    }
    if let Value::Mapping(ref mut m) = map {
        m.insert(key.to_u256(), val);
    }
}

/// Create a new empty Value::Mapping.
pub fn value_mapping_default() -> Value {
    Value::Mapping(rustc_hash::FxHashMap::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mapping_slot_deterministic() {
        let s1 = mapping_slot(U256::from(1), U256::from(0));
        let s2 = mapping_slot(U256::from(1), U256::from(0));
        assert_eq!(s1, s2);
    }

    #[test]
    fn test_mapping_different_keys() {
        let s1 = mapping_slot(U256::from(1), U256::from(0));
        let s2 = mapping_slot(U256::from(2), U256::from(0));
        assert_ne!(s1, s2);
    }

    #[test]
    fn test_mapping_get_set() {
        let mut storage = Storage::new();
        let m = MappingAccess::new(U256::from(0));

        // Default is zero
        let v = m.get(&storage, U256::from(42));
        assert_eq!(v.to_u256(), U256::ZERO);

        // Set and get
        m.set(&mut storage, U256::from(42), &Value::uint(256, U256::from(100)));
        let v = m.get(&storage, U256::from(42));
        assert_eq!(v.to_u256(), U256::from(100));
    }

    #[test]
    fn test_nested_mapping() {
        let mut storage = Storage::new();
        let m = MappingAccess::new(U256::from(5));

        // mapping(address => mapping(address => uint256)) at slot 5
        let keys = &[U256::from(0xAA), U256::from(0xBB)];
        m.set_nested(&mut storage, keys, &Value::uint(256, U256::from(999)));
        let v = m.get_nested(&storage, keys);
        assert_eq!(v.to_u256(), U256::from(999));
    }

    #[test]
    fn test_value_mapping_get_set() {
        let mut map = value_mapping_default();

        // Default get returns Value::Default
        let v = value_mapping_get(&map, &Value::uint(256, U256::from(42)));
        assert_eq!(v.to_u256(), U256::ZERO);

        // Set and get
        value_mapping_set(&mut map, &Value::uint(256, U256::from(42)), Value::uint(256, U256::from(100)));
        let v = value_mapping_get(&map, &Value::uint(256, U256::from(42)));
        assert_eq!(v.to_u256(), U256::from(100));
    }

    #[test]
    fn test_value_mapping_default() {
        let map = value_mapping_default();
        assert!(matches!(map, Value::Mapping(_)));
    }
}
