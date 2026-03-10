use alloy_primitives::U256;
use rustc_hash::FxHashMap;
use crate::value::Value;
use crate::keccak;

/// Per-contract slot-based storage.
#[derive(Debug, Clone, Default)]
pub struct Storage {
    slots: FxHashMap<U256, U256>,
}

impl Storage {
    pub fn new() -> Self {
        Self {
            slots: FxHashMap::default(),
        }
    }

    /// SLOAD: read slot value (default 0).
    pub fn sload(&self, slot: U256) -> U256 {
        self.slots.get(&slot).copied().unwrap_or(U256::ZERO)
    }

    /// SSTORE: write slot value.
    pub fn sstore(&mut self, slot: U256, value: U256) {
        if value.is_zero() {
            self.slots.remove(&slot);
        } else {
            self.slots.insert(slot, value);
        }
    }

    /// Read a Value from a storage slot.
    pub fn load_value(&self, slot: U256) -> Value {
        Value::Uint {
            bits: 256,
            val: self.sload(slot),
        }
    }

    /// Store a Value into a storage slot.
    pub fn store_value(&mut self, slot: U256, val: &Value) {
        self.sstore(slot, val.to_u256());
    }

    /// Compute keccak256(slot) — base slot for dynamic arrays and mappings.
    pub fn keccak_slot(slot: U256) -> U256 {
        keccak::keccak256_u256(slot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sload_default() {
        let s = Storage::new();
        assert_eq!(s.sload(U256::from(0)), U256::ZERO);
        assert_eq!(s.sload(U256::from(99)), U256::ZERO);
    }

    #[test]
    fn test_sstore_sload() {
        let mut s = Storage::new();
        s.sstore(U256::from(5), U256::from(42));
        assert_eq!(s.sload(U256::from(5)), U256::from(42));
    }

    #[test]
    fn test_sstore_zero_removes() {
        let mut s = Storage::new();
        s.sstore(U256::from(1), U256::from(100));
        assert_eq!(s.sload(U256::from(1)), U256::from(100));
        s.sstore(U256::from(1), U256::ZERO);
        assert_eq!(s.sload(U256::from(1)), U256::ZERO);
    }
}
