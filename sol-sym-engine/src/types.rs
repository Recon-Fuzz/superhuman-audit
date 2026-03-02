/// Metadata about a Solidity type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SolType {
    Uint(u16),       // 8,16,...,256
    Int(u16),        // 8,16,...,256
    Bool,
    Address,
    FixedBytes(u8),  // 1..32
    Bytes,
    String,
    Enum,
    Struct(String),  // fully-qualified name
    Array(Box<SolType>),
    FixedArray(Box<SolType>, usize),
    Mapping(Box<SolType>, Box<SolType>),
    Tuple(Vec<SolType>),
    UserDefinedValueType(Box<SolType>), // underlying type
    Function,
}

impl SolType {
    /// Bit width for numeric types.
    pub fn bits(&self) -> u16 {
        match self {
            SolType::Uint(b) | SolType::Int(b) => *b,
            SolType::Bool => 8,
            SolType::Address => 160,
            SolType::FixedBytes(s) => (*s as u16) * 8,
            SolType::Enum => 8,
            _ => 256,
        }
    }

    /// Whether this is a signed integer type.
    pub fn is_signed(&self) -> bool {
        matches!(self, SolType::Int(_))
    }

    /// Whether this type fits in a single storage slot.
    pub fn is_value_type(&self) -> bool {
        matches!(
            self,
            SolType::Uint(_)
                | SolType::Int(_)
                | SolType::Bool
                | SolType::Address
                | SolType::FixedBytes(_)
                | SolType::Enum
                | SolType::Function
                | SolType::UserDefinedValueType(_)
        )
    }

    /// Storage size in bytes (for slot packing).
    pub fn storage_bytes(&self) -> usize {
        match self {
            SolType::Uint(b) | SolType::Int(b) => (*b as usize) / 8,
            SolType::Bool => 1,
            SolType::Address => 20,
            SolType::FixedBytes(s) => *s as usize,
            SolType::Enum => 1,
            SolType::Function => 24,
            SolType::UserDefinedValueType(inner) => inner.storage_bytes(),
            // Reference types occupy full slot (pointer)
            _ => 32,
        }
    }
}
