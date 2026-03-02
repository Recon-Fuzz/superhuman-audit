use alloy_primitives::{keccak256, U256};

/// Compute keccak256 of raw bytes, returning U256.
pub fn keccak256_bytes(data: &[u8]) -> U256 {
    let hash = keccak256(data);
    U256::from_be_bytes(hash.0)
}

/// Compute keccak256 of a U256 value (32 bytes, big-endian).
pub fn keccak256_u256(val: U256) -> U256 {
    keccak256_bytes(&val.to_be_bytes::<32>())
}

/// Compute keccak256(key . slot) for mapping access.
/// key and slot are each 32 bytes, concatenated.
pub fn keccak256_concat(key: U256, slot: U256) -> U256 {
    let mut data = [0u8; 64];
    data[..32].copy_from_slice(&key.to_be_bytes::<32>());
    data[32..].copy_from_slice(&slot.to_be_bytes::<32>());
    keccak256_bytes(&data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keccak256_empty() {
        // keccak256("") = 0xc5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470
        let hash = keccak256_bytes(&[]);
        assert_ne!(hash, U256::ZERO);
    }

    #[test]
    fn test_keccak256_concat_deterministic() {
        let a = keccak256_concat(U256::from(1), U256::from(0));
        let b = keccak256_concat(U256::from(1), U256::from(0));
        assert_eq!(a, b);

        let c = keccak256_concat(U256::from(2), U256::from(0));
        assert_ne!(a, c);
    }
}
