//! Common type singletons to avoid repeated allocations during type inference.

use crate::ast::constants::*;
use super::type_node::*;

/// `bool`
pub const BOOL: TypeNode = TypeNode::Bool;

/// `uint256`
pub fn uint256() -> TypeNode {
    TypeNode::Int(IntType {
        n_bits: 256,
        signed: false,
    })
}

/// `int256`
pub fn int256() -> TypeNode {
    TypeNode::Int(IntType {
        n_bits: 256,
        signed: true,
    })
}

/// `uint8`
pub fn uint8() -> TypeNode {
    TypeNode::Int(IntType {
        n_bits: 8,
        signed: false,
    })
}

/// `address`
pub fn address() -> TypeNode {
    TypeNode::Address(AddressType { payable: false })
}

/// `address payable`
pub fn address_payable() -> TypeNode {
    TypeNode::Address(AddressType { payable: true })
}

/// `bytes32`
pub fn bytes32() -> TypeNode {
    TypeNode::FixedBytes(FixedBytesType { size: 32 })
}

/// `bytes4`
pub fn bytes4() -> TypeNode {
    TypeNode::FixedBytes(FixedBytesType { size: 4 })
}

/// `bytes` (dynamic, memory) — wrapped in Pointer to match TS semantics.
pub fn bytes_memory() -> TypeNode {
    TypeNode::Pointer(PointerType {
        to: Box::new(TypeNode::Bytes(BytesLocationType {
            location: DataLocation::Memory,
        })),
        location: DataLocation::Memory,
        kind: PointerKind::Pointer,
    })
}

/// `string` (memory) — wrapped in Pointer to match TS semantics.
pub fn string_memory() -> TypeNode {
    TypeNode::Pointer(PointerType {
        to: Box::new(TypeNode::StringType(StringLocationType {
            location: DataLocation::Memory,
        })),
        location: DataLocation::Memory,
        kind: PointerKind::Pointer,
    })
}

/// Build a uint type with given bits.
pub fn uint(n_bits: u16) -> TypeNode {
    TypeNode::Int(IntType {
        n_bits,
        signed: false,
    })
}

/// Build a signed int type with given bits.
pub fn int(n_bits: u16) -> TypeNode {
    TypeNode::Int(IntType {
        n_bits,
        signed: true,
    })
}

/// Build a fixed-size bytes type.
pub fn fixed_bytes(size: u8) -> TypeNode {
    TypeNode::FixedBytes(FixedBytesType { size })
}

/// `bytes20`
pub fn bytes20() -> TypeNode {
    TypeNode::FixedBytes(FixedBytesType { size: 20 })
}

/// `uint160`
pub fn uint160() -> TypeNode {
    TypeNode::Int(IntType {
        n_bits: 160,
        signed: false,
    })
}

/// `byte` (alias for `bytes1`, pre-0.8.0)
pub fn byte() -> TypeNode {
    TypeNode::FixedBytes(FixedBytesType { size: 1 })
}

/// Empty tuple type (represents `void` / no type).
pub fn no_type() -> TypeNode {
    TypeNode::Tuple(TupleType { elements: vec![] })
}

/// `bytes` (calldata)
pub fn bytes_calldata() -> TypeNode {
    TypeNode::Pointer(PointerType {
        to: Box::new(TypeNode::Bytes(BytesLocationType {
            location: DataLocation::CallData,
        })),
        location: DataLocation::CallData,
        kind: PointerKind::Pointer,
    })
}

/// Type-of-type sentinel (used for `type(X)` expressions).
/// Represented as an empty built-in function since we lack a dedicated TypeOfType variant.
pub fn type_of_type() -> TypeNode {
    TypeNode::BuiltinFunction(BuiltinFunctionType {
        name: String::new(),
        parameters: vec![],
        returns: vec![],
    })
}

/// Built-in error sentinel (approximation using empty tuple since we lack BuiltinErrorType).
pub fn builtin_error() -> TypeNode {
    TypeNode::Tuple(TupleType { elements: vec![] })
}
