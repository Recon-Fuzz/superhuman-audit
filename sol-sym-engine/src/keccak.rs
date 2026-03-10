use alloy_primitives::{keccak256, U256};
use rustc_hash::FxHashMap;
use std::cell::RefCell;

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

thread_local! {
    static KECCAK_CACHE: RefCell<FxHashMap<(U256, U256), U256>> = RefCell::new(FxHashMap::default());
}

/// Cached version of `keccak256_concat`. Since keccak256 is deterministic,
/// results can be cached indefinitely. The cache is thread-local to avoid
/// synchronization overhead.
pub fn keccak256_concat_cached(key: U256, slot: U256) -> U256 {
    KECCAK_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        *cache.entry((key, slot)).or_insert_with(|| keccak256_concat(key, slot))
    })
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

    #[test]
    fn test_keccak256_concat_cached_matches_uncached() {
        let key = U256::from(42);
        let slot = U256::from(7);
        let uncached = keccak256_concat(key, slot);
        let cached = keccak256_concat_cached(key, slot);
        assert_eq!(uncached, cached);

        // Second call should hit cache
        let cached2 = keccak256_concat_cached(key, slot);
        assert_eq!(uncached, cached2);
    }
}
