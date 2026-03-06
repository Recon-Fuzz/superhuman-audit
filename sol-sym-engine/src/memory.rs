use alloy_primitives::U256;
use crate::value::Value;

/// Byte-addressable EVM memory.
#[derive(Debug, Clone, Default)]
pub struct Memory {
    data: Vec<u8>,
}

impl Memory {
    pub fn new() -> Self {
        // EVM initializes the free memory pointer at 0x40 to 0x80.
        let mut data = vec![0u8; 0x80];
        let fmp = U256::from(0x80u64).to_be_bytes::<32>();
        data[0x40..0x60].copy_from_slice(&fmp);
        Self { data }
    }

    /// Ensure memory is at least `offset + size` bytes, zero-extending.
    fn ensure_size(&mut self, offset: usize, size: usize) {
        let needed = offset + size;
        if needed > self.data.len() {
            self.data.resize(needed, 0);
        }
    }

    /// MLOAD: read 32 bytes from offset as U256.
    pub fn mload(&mut self, offset: U256) -> U256 {
        let off = offset.to::<u64>() as usize;
        self.ensure_size(off, 32);
        let mut bytes = [0u8; 32];
        bytes.copy_from_slice(&self.data[off..off + 32]);
        U256::from_be_bytes(bytes)
    }

    /// MSTORE: write 32-byte U256 to offset.
    pub fn mstore(&mut self, offset: U256, value: U256) {
        let off = offset.to::<u64>() as usize;
        self.ensure_size(off, 32);
        let bytes = value.to_be_bytes::<32>();
        self.data[off..off + 32].copy_from_slice(&bytes);
    }

    /// MSTORE8: write single byte to offset.
    pub fn mstore8(&mut self, offset: U256, value: U256) {
        let off = offset.to::<u64>() as usize;
        self.ensure_size(off, 1);
        self.data[off] = value.to_be_bytes::<32>()[31];
    }

    /// MSIZE: current memory size in bytes (rounded up to 32-byte words).
    pub fn msize(&self) -> U256 {
        let len = self.data.len();
        let rounded = (len + 31) / 32 * 32;
        U256::from(rounded)
    }

    /// Read arbitrary bytes from memory.
    pub fn read_bytes(&mut self, offset: usize, size: usize) -> Vec<u8> {
        self.ensure_size(offset, size);
        self.data[offset..offset + size].to_vec()
    }

    /// Write arbitrary bytes to memory.
    pub fn write_bytes(&mut self, offset: usize, data: &[u8]) {
        self.ensure_size(offset, data.len());
        self.data[offset..offset + data.len()].copy_from_slice(data);
    }

    /// CALLDATACOPY / CODECOPY / RETURNDATACOPY helper.
    pub fn copy_from_slice(&mut self, dest_offset: usize, src: &[u8], src_offset: usize, size: usize) {
        self.ensure_size(dest_offset, size);
        for i in 0..size {
            self.data[dest_offset + i] = if src_offset + i < src.len() {
                src[src_offset + i]
            } else {
                0
            };
        }
    }

    /// Get a Value from memory at offset.
    pub fn load_value(&mut self, offset: U256) -> Value {
        let v = self.mload(offset);
        Value::Uint { bits: 256, val: v }
    }

    /// Store a Value to memory at offset.
    pub fn store_value(&mut self, offset: U256, val: &Value) {
        self.mstore(offset, val.to_u256());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mstore_mload() {
        let mut mem = Memory::new();
        mem.mstore(U256::from(0), U256::from(42));
        assert_eq!(mem.mload(U256::from(0)), U256::from(42));
    }

    #[test]
    fn test_mstore8() {
        let mut mem = Memory::new();
        mem.mstore8(U256::from(0), U256::from(0xAB));
        let val = mem.mload(U256::from(0));
        // 0xAB at byte 0 → big-endian U256 has 0xAB in the MSB
        let bytes = val.to_be_bytes::<32>();
        assert_eq!(bytes[0], 0xAB);
    }

    #[test]
    fn test_msize() {
        let mem = Memory::new();
        // Memory starts with 0x80 bytes (EVM free memory pointer initialization)
        assert_eq!(mem.msize(), U256::from(0x80));

        let mut mem2 = Memory::new();
        mem2.mstore(U256::from(0x80), U256::from(1));
        assert_eq!(mem2.msize(), U256::from(0xA0)); // 0x80 + 32
    }

    #[test]
    fn test_auto_extend() {
        let mut mem = Memory::new();
        mem.mstore(U256::from(64), U256::from(99));
        assert!(mem.data.len() >= 96);
        assert_eq!(mem.mload(U256::from(64)), U256::from(99));
    }
}
