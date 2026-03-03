use alloy_primitives::FixedBytes;

/// EVM revert reasons.
#[derive(Debug, Clone, thiserror::Error)]
pub enum Revert {
    /// Solidity panic code (0x01=assert, 0x11=overflow, 0x12=div-by-zero, 0x21=enum, 0x31=pop-empty, 0x32=oob, 0x41=alloc, 0x51=zero-fn-ptr).
    #[error("Panic(0x{code:02x})")]
    Panic { code: u8 },

    /// `revert("message")` or `require(false, "message")`.
    #[error("revert: {message}")]
    Error { message: String },

    /// Custom error with selector + ABI-encoded data.
    #[error("custom error {selector}")]
    Custom {
        selector: FixedBytes<4>,
        data: Vec<u8>,
    },

    /// Low-level revert with raw data.
    #[error("revert (raw)")]
    Raw { data: Vec<u8> },
}

impl Revert {
    pub fn panic(code: u8) -> Self {
        Revert::Panic { code }
    }

    /// Arithmetic overflow (0x11).
    pub fn overflow() -> Self {
        Revert::Panic { code: 0x11 }
    }

    /// Division by zero (0x12).
    pub fn div_by_zero() -> Self {
        Revert::Panic { code: 0x12 }
    }

    /// Enum out of range (0x21).
    pub fn enum_out_of_range() -> Self {
        Revert::Panic { code: 0x21 }
    }

    /// Array out of bounds (0x32).
    pub fn out_of_bounds() -> Self {
        Revert::Panic { code: 0x32 }
    }

    /// Pop empty array (0x31).
    pub fn pop_empty() -> Self {
        Revert::Panic { code: 0x31 }
    }

    pub fn error(msg: impl Into<String>) -> Self {
        Revert::Error {
            message: msg.into(),
        }
    }

    pub fn raw(data: Vec<u8>) -> Self {
        Revert::Raw { data }
    }

    pub fn custom(selector: [u8; 4], data: Vec<u8>) -> Self {
        Revert::Custom {
            selector: FixedBytes::new(selector),
            data,
        }
    }

    /// Encode the revert reason as raw bytes (matching EVM returndata on revert).
    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            Revert::Panic { code } => {
                // Panic(uint256): selector 0x4e487b71 + uint256 code
                let mut data = vec![0x4e, 0x48, 0x7b, 0x71];
                data.extend_from_slice(&alloy_primitives::U256::from(*code).to_be_bytes::<32>());
                data
            }
            Revert::Error { message } => {
                // Error(string): selector 0x08c379a0 + abi-encoded string
                let mut data = vec![0x08, 0xc3, 0x79, 0xa0];
                // offset (32) + length + padded string
                data.extend_from_slice(&alloy_primitives::U256::from(32).to_be_bytes::<32>());
                data.extend_from_slice(&alloy_primitives::U256::from(message.len()).to_be_bytes::<32>());
                data.extend_from_slice(message.as_bytes());
                // Pad to 32-byte boundary
                let pad = (32 - (message.len() % 32)) % 32;
                data.extend(std::iter::repeat(0u8).take(pad));
                data
            }
            Revert::Custom { selector, data } => {
                let mut out = selector.to_vec();
                out.extend_from_slice(data);
                out
            }
            Revert::Raw { data } => data.clone(),
        }
    }
}

/// Result type for engine operations.
pub type EngineResult<T> = Result<T, Revert>;
