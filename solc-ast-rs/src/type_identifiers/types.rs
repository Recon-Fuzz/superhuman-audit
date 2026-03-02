use crate::ast::constants::DataLocation;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::ASTNode;
use num_bigint::BigInt;
use serde::{Deserialize, Serialize};

use super::parser::parse_type_identifier;

// ─── Pre-built singleton TypeIdentifier constants ────────────────────────────
// Mirrors solc-typed-ast/src/typeIdentifiers/constants.ts

/// `uint256`
pub fn uint256_tid() -> TypeIdentifier {
    TypeIdentifier::Int { n_bits: 256, signed: false }
}

/// `uint8`
pub fn uint8_tid() -> TypeIdentifier {
    TypeIdentifier::Int { n_bits: 8, signed: false }
}

/// `int256`
pub fn int256_tid() -> TypeIdentifier {
    TypeIdentifier::Int { n_bits: 256, signed: true }
}

/// `int8`
pub fn int8_tid() -> TypeIdentifier {
    TypeIdentifier::Int { n_bits: 8, signed: true }
}

/// `bytes1`
pub fn bytes1_tid() -> TypeIdentifier {
    TypeIdentifier::FixedBytes { size: 1 }
}

/// `bytes2`
pub fn bytes2_tid() -> TypeIdentifier {
    TypeIdentifier::FixedBytes { size: 2 }
}

/// `bytes4`
pub fn bytes4_tid() -> TypeIdentifier {
    TypeIdentifier::FixedBytes { size: 4 }
}

/// `bytes20`
pub fn bytes20_tid() -> TypeIdentifier {
    TypeIdentifier::FixedBytes { size: 20 }
}

/// `bytes24`
pub fn bytes24_tid() -> TypeIdentifier {
    TypeIdentifier::FixedBytes { size: 24 }
}

/// `bytes32`
pub fn bytes32_tid() -> TypeIdentifier {
    TypeIdentifier::FixedBytes { size: 32 }
}

/// `address` (non-payable)
pub fn address_tid() -> TypeIdentifier {
    TypeIdentifier::Address { payable: false }
}

/// Dynamic `bytes`
pub fn bytes_tid() -> TypeIdentifier {
    TypeIdentifier::Bytes
}

/// `string`
pub fn string_tid() -> TypeIdentifier {
    TypeIdentifier::StringType
}

/// `string memory` pointer
pub fn mem_string_ptr_tid() -> TypeIdentifier {
    TypeIdentifier::Pointer {
        to: Box::new(TypeIdentifier::StringType),
        location: DataLocation::Memory,
        is_pointer: true,
    }
}

/// `bytes memory` pointer
pub fn mem_bytes_ptr_tid() -> TypeIdentifier {
    TypeIdentifier::Pointer {
        to: Box::new(TypeIdentifier::Bytes),
        location: DataLocation::Memory,
        is_pointer: true,
    }
}

/// `bool`
pub fn bool_tid() -> TypeIdentifier {
    TypeIdentifier::Bool
}

// ─── TypeIdentifier enum ────────────────────────────────────────────────────

/// TypeIdentifier AST - a parallel type system parsed from Solc's `typeIdentifier` strings.
///
/// These are the string-encoded types that appear in `typeDescriptions.typeIdentifier`
/// fields of the Solc AST output, e.g.:
/// - `t_uint256`
/// - `t_mapping$_t_address_$_t_uint256_$`
/// - `t_array$_t_uint256_$dyn_$_storage`
///
/// Mirrors the TypeScript typeIdentifiers/ast/* classes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TypeIdentifier {
    /// Integer type (uint8..uint256, int8..int256).
    Int {
        n_bits: u16,
        signed: bool,
    },
    /// Fixed-point type (fixedMxN, ufixedMxN).
    FixedPoint {
        m: u16,
        n: u16,
        signed: bool,
    },
    /// Boolean type.
    Bool,
    /// Address type.
    Address {
        payable: bool,
    },
    /// Fixed-size bytes (bytes1..bytes32).
    FixedBytes {
        size: u8,
    },
    /// Dynamic bytes.
    Bytes,
    /// String type.
    StringType,
    /// String literal type.
    StringLiteral {
        /// Hash of the literal value.
        hash: Option<String>,
    },
    /// Array type.
    Array {
        element_type: Box<TypeIdentifier>,
        size: Option<BigInt>,
    },
    /// Array slice type.
    ArraySlice {
        base_type: Box<TypeIdentifier>,
    },
    /// Pointer/reference type with location.
    Pointer {
        to: Box<TypeIdentifier>,
        location: DataLocation,
        /// Whether this is a pointer (true) or a ref (false).
        is_pointer: bool,
    },
    /// Mapping type.
    Mapping {
        key_type: Box<TypeIdentifier>,
        value_type: Box<TypeIdentifier>,
    },
    /// Tuple type.
    Tuple {
        components: Vec<Option<TypeIdentifier>>,
    },
    /// Function type.
    Function {
        parameters: Vec<TypeIdentifier>,
        returns: Vec<TypeIdentifier>,
        visibility: Option<String>,
        state_mutability: Option<String>,
        gas_set: bool,
        value_set: bool,
        salt_set: bool,
        bound_first_arg: Option<Box<TypeIdentifier>>,
    },
    /// Struct type.
    Struct {
        name: String,
        id: NodeId,
    },
    /// Contract type.
    Contract {
        name: String,
        id: NodeId,
    },
    /// Enum type.
    Enum {
        name: String,
        id: NodeId,
    },
    /// Error type.
    Error,
    /// Event type.
    Event {
        name: String,
        id: NodeId,
    },
    /// Modifier type (parameterized, not named).
    Modifier {
        parameters: Vec<TypeIdentifier>,
    },
    /// User-defined value type.
    UserDefinedValueType {
        name: String,
        id: NodeId,
    },
    /// type(X) expression.
    Type {
        actual: Box<TypeIdentifier>,
    },
    /// Super type (named + id, like contract/struct/enum).
    Super {
        name: String,
        id: NodeId,
    },
    /// Magic type (msg, block, tx, abi).
    Magic {
        name: String,
    },
    /// Module type (imported source unit).
    Module {
        id: NodeId,
    },
    /// Rational number type.
    RationalNumber {
        numerator: Option<BigInt>,
        denominator: Option<BigInt>,
        /// Legacy fallback value string.
        value: Option<String>,
    },
    /// Integer constant type.
    IntConst {
        value: Option<BigInt>,
    },
    /// MetaType: t_magic_meta_type_<inner>
    MetaType {
        inner: Box<TypeIdentifier>,
    },
}

impl TypeIdentifier {
    /// Pretty-print the type identifier.
    pub fn pp(&self) -> String {
        match self {
            TypeIdentifier::Int { n_bits, signed } => {
                if *signed {
                    format!("t_int{n_bits}")
                } else {
                    format!("t_uint{n_bits}")
                }
            }
            TypeIdentifier::FixedPoint { m, n, signed } => {
                if *signed {
                    format!("t_fixed{m}x{n}")
                } else {
                    format!("t_ufixed{m}x{n}")
                }
            }
            TypeIdentifier::Bool => "t_bool".to_string(),
            TypeIdentifier::Address { payable } => {
                if *payable {
                    "t_address_payable".to_string()
                } else {
                    "t_address".to_string()
                }
            }
            TypeIdentifier::FixedBytes { size } => format!("t_bytes{size}"),
            TypeIdentifier::Bytes => "t_bytes".to_string(),
            TypeIdentifier::StringType => "t_string".to_string(),
            TypeIdentifier::StringLiteral { hash } => match hash {
                Some(h) => format!("t_stringliteral_{h}"),
                None => "t_stringliteral".to_string(),
            },
            TypeIdentifier::Array {
                element_type,
                size,
            } => match size {
                Some(s) => format!("t_array$_{}_${s}", element_type.pp()),
                None => format!("t_array$_{}_$dyn", element_type.pp()),
            },
            TypeIdentifier::Pointer { to, location, is_pointer } => {
                if *is_pointer {
                    format!("{}_{location}_ptr", to.pp())
                } else {
                    format!("{}_{location}", to.pp())
                }
            }
            TypeIdentifier::Mapping {
                key_type,
                value_type,
            } => format!(
                "t_mapping$_{}_$_{}_$",
                key_type.pp(),
                value_type.pp()
            ),
            TypeIdentifier::Tuple { components } => {
                let parts: Vec<String> = components
                    .iter()
                    .map(|c| match c {
                        Some(t) => t.pp(),
                        None => "".to_string(),
                    })
                    .collect();
                format!("t_tuple$_{}_$", parts.join("_$_"))
            }
            TypeIdentifier::Struct { name, id } => format!("t_struct$_{}_${id}", name.replace('$', "$$$")),
            TypeIdentifier::Contract { name, id } => format!("t_contract$_{}_${id}", name.replace('$', "$$$")),
            TypeIdentifier::Enum { name, id } => format!("t_enum$_{}_${id}", name.replace('$', "$$$")),
            TypeIdentifier::Error => "t_error".to_string(),
            TypeIdentifier::UserDefinedValueType { name, id } => {
                format!("t_userDefinedValueType$_{}_${id}", name.replace('$', "$$$"))
            }
            TypeIdentifier::Type { actual } => format!("t_type$_{}_$", actual.pp()),
            TypeIdentifier::Super { name, id } => format!("t_super$_{}_${id}", name.replace('$', "$$$")),
            TypeIdentifier::Magic { name } => format!("t_magic_{name}"),
            TypeIdentifier::Function {
                parameters, returns, visibility, state_mutability,
                gas_set, value_set, salt_set, bound_first_arg,
            } => {
                let vis = visibility.as_deref().unwrap_or("internal");
                let mut_ = state_mutability.as_deref().unwrap_or("nonpayable");
                let params: Vec<String> = parameters.iter().map(|p| p.pp()).collect();
                let rets: Vec<String> = returns.iter().map(|r| r.pp()).collect();
                let mut result = format!("t_function_{vis}_{mut_}$_{}_$returns$_{}_$", params.join("_$_"), rets.join("_$_"));
                if *gas_set { result.push_str("gas"); }
                if *value_set { result.push_str("value"); }
                if *salt_set { result.push_str("salt"); }
                if let Some(bound) = bound_first_arg {
                    result.push_str(&format!("attached_to$_{}_$", bound.pp()));
                }
                result
            }
            TypeIdentifier::Event { name, id } => format!("t_event${name}_{id}"),
            TypeIdentifier::Modifier { parameters } => {
                let params: Vec<String> = parameters.iter().map(|p| p.pp()).collect();
                format!("t_modifier$_{}_$", params.join("_$_"))
            }
            TypeIdentifier::Module { id } => format!("t_module_{id}"),
            TypeIdentifier::RationalNumber { numerator, denominator, value } => {
                match (numerator, denominator) {
                    (Some(num), Some(den)) => {
                        let neg = if *num < BigInt::from(0) { "minus_" } else { "" };
                        let abs_num = if *num < BigInt::from(0) { -num } else { num.clone() };
                        format!("t_rational_{neg}{abs_num}_by_{den}")
                    }
                    _ => match value {
                        Some(v) => format!("t_rational_{v}_by_1"),
                        None => "t_rational".to_string(),
                    },
                }
            }
            TypeIdentifier::IntConst { value } => match value {
                Some(v) => format!("t_int_const_{v}"),
                None => "t_int_const".to_string(),
            },
            TypeIdentifier::ArraySlice { base_type } => format!("{}_slice", base_type.pp()),
            TypeIdentifier::MetaType { inner } => format!("t_magic_meta_type_{}", inner.pp()),
        }
    }
}

// ─── Utility functions ──────────────────────────────────────────────────────

/// Change the data location of a type identifier (recursive).
pub fn change_location_to(t: &TypeIdentifier, loc: DataLocation) -> TypeIdentifier {
    match t {
        TypeIdentifier::Pointer { to, is_pointer, .. } => TypeIdentifier::Pointer {
            to: Box::new(change_location_to(to, loc.clone())),
            location: loc,
            is_pointer: *is_pointer,
        },
        TypeIdentifier::Array { element_type, size } => TypeIdentifier::Array {
            element_type: Box::new(change_location_to(element_type, loc)),
            size: size.clone(),
        },
        TypeIdentifier::ArraySlice { base_type } => TypeIdentifier::ArraySlice {
            base_type: Box::new(change_location_to(base_type, loc)),
        },
        TypeIdentifier::Mapping { key_type, value_type } => TypeIdentifier::Mapping {
            key_type: Box::new(change_location_to(key_type, loc.clone())),
            value_type: Box::new(change_location_to(value_type, loc)),
        },
        TypeIdentifier::Tuple { components } => TypeIdentifier::Tuple {
            components: components.iter().map(|c| c.as_ref().map(|t| change_location_to(t, loc.clone()))).collect(),
        },
        TypeIdentifier::MetaType { inner } => TypeIdentifier::MetaType {
            inner: Box::new(change_location_to(inner, loc)),
        },
        _ => t.clone(),
    }
}

/// Generalize a type by removing storage location specificity (recursive).
///
/// Returns `None` for ArraySlice and Mapping types, which cannot be generalized
/// (matching the TS version which throws for these types).
pub fn generalize(t: &TypeIdentifier) -> Option<TypeIdentifier> {
    match t {
        TypeIdentifier::Pointer { to, .. } => generalize(to),
        TypeIdentifier::Array { element_type, size } => {
            Some(TypeIdentifier::Array {
                element_type: Box::new(generalize(element_type)?),
                size: size.clone(),
            })
        }
        TypeIdentifier::ArraySlice { .. } | TypeIdentifier::Mapping { .. } => None,
        TypeIdentifier::Tuple { components } => {
            let mut new_components = Vec::with_capacity(components.len());
            for c in components {
                match c {
                    None => new_components.push(None),
                    Some(t) => new_components.push(Some(generalize(t)?)),
                }
            }
            Some(TypeIdentifier::Tuple { components: new_components })
        }
        _ => Some(t.clone()),
    }
}

/// Specialize a type by adding a data location (recursive).
///
/// Returns `None` for ArraySlice, Pointer, and Mapping types, which cannot be specialized
/// (matching the TS version which throws for these types).
pub fn specialize(t: &TypeIdentifier, loc: DataLocation) -> Option<TypeIdentifier> {
    match t {
        TypeIdentifier::ArraySlice { .. }
        | TypeIdentifier::Pointer { .. }
        | TypeIdentifier::Mapping { .. } => None,
        TypeIdentifier::Array { element_type, size } => {
            let inner = TypeIdentifier::Array {
                element_type: Box::new(specialize(element_type, loc.clone())?),
                size: size.clone(),
            };
            Some(TypeIdentifier::Pointer {
                to: Box::new(inner),
                location: loc,
                is_pointer: true,
            })
        }
        TypeIdentifier::Bytes | TypeIdentifier::StringType => Some(TypeIdentifier::Pointer {
            to: Box::new(t.clone()),
            location: loc,
            is_pointer: true,
        }),
        TypeIdentifier::Tuple { components } => {
            let mut new_components = Vec::with_capacity(components.len());
            for c in components {
                match c {
                    None => new_components.push(None),
                    Some(t) => new_components.push(Some(specialize(t, loc.clone())?)),
                }
            }
            Some(TypeIdentifier::Tuple { components: new_components })
        }
        _ => Some(t.clone()),
    }
}

/// Check if a type identifier represents a storage type.
pub fn is_type_in_storage(t: &TypeIdentifier) -> bool {
    matches!(
        t,
        TypeIdentifier::Pointer {
            location: DataLocation::Storage,
            ..
        } | TypeIdentifier::Mapping { .. }
    )
}

// ─── type_of: parse TypeIdentifier from AST node ────────────────────────────

/// Parse the `TypeIdentifier` from an AST node's typeIdentifier string.
///
/// Equivalent to `typeOf(nd)` in the TS version. Works for Expression,
/// VariableDeclaration, and TypeName nodes.
///
/// Returns `None` if the node has no typeIdentifier or if parsing fails.
pub fn type_of_node(node: &ASTNode) -> Option<TypeIdentifier> {
    let tid_str = node.type_identifier_str()?;
    parse_type_identifier(tid_str)
}

/// Parse a TypeIdentifier from a raw typeIdentifier string.
///
/// This is a convenience wrapper around `parse_type_identifier` for use in
/// the type identifier utilities.
pub fn type_of_str(tid_str: &str) -> Option<TypeIdentifier> {
    parse_type_identifier(tid_str)
}

// ─── ABI conversion ─────────────────────────────────────────────────────────

/// Return the integer TypeIdentifier that best fits an enum with `member_count` members.
///
/// Iterates n = 8, 16, 24, 32 and returns `uint{n}` when `member_count <= 2^n`.
/// Returns `None` if member_count exceeds 2^32.
pub fn enum_to_int_tid(member_count: usize) -> Option<TypeIdentifier> {
    for n_bits in [8u16, 16, 24, 32] {
        if member_count <= (1usize << n_bits) {
            return Some(TypeIdentifier::Int { n_bits, signed: false });
        }
    }
    None
}

/// Convert a TypeIdentifier to its ABI-encoded form.
///
/// Mirrors `toABIType(from, ctx)` in the TS version. Since we don't have full
/// ASTContext access here (no struct/enum resolution), this handles the cases
/// that can be resolved without context:
///
/// - Bool, Bytes, String, FixedBytes, Int -> pass through unchanged
/// - Address, Contract -> address
/// - Storage pointers -> uint256 (storage slot)
/// - Pointers (non-storage) -> recurse into inner type
/// - Arrays with size -> tuple of repeated element ABI types
/// - Arrays without size -> array of element ABI type
/// - External functions -> bytes24
///
/// For types requiring context resolution (UserDefinedValueType, Enum, Struct),
/// returns `None`. Use `to_abi_type_with_resolver` for those cases.
pub fn to_abi_type(from: &TypeIdentifier) -> Option<TypeIdentifier> {
    match from {
        // Simple pass-through types
        TypeIdentifier::Bool
        | TypeIdentifier::Bytes
        | TypeIdentifier::StringType
        | TypeIdentifier::FixedBytes { .. }
        | TypeIdentifier::Int { .. } => Some(from.clone()),

        // Contracts and addresses normalize to address
        TypeIdentifier::Address { .. } | TypeIdentifier::Contract { .. } => {
            Some(address_tid())
        }

        // Storage pointers become uint256 (storage slot reference)
        _ if is_type_in_storage(from) => Some(uint256_tid()),

        // Non-storage pointers: recurse into inner type
        TypeIdentifier::Pointer { to, location, is_pointer } => {
            assert!(
                *location != DataLocation::Storage,
                "Unexpected storage pointer in to_abi_type"
            );
            let inner_abi = to_abi_type(to)?;
            if matches!(inner_abi, TypeIdentifier::Tuple { .. }) {
                Some(inner_abi)
            } else {
                Some(TypeIdentifier::Pointer {
                    to: Box::new(inner_abi),
                    location: location.clone(),
                    is_pointer: *is_pointer,
                })
            }
        }

        // Sized arrays become tuples, unsized arrays stay as arrays
        TypeIdentifier::Array { element_type, size } => {
            let el_abi = to_abi_type(element_type)?;
            match size {
                None => Some(TypeIdentifier::Array {
                    element_type: Box::new(el_abi),
                    size: None,
                }),
                Some(s) => {
                    let count = s.try_into().unwrap_or(0usize);
                    Some(TypeIdentifier::Tuple {
                        components: vec![Some(el_abi); count],
                    })
                }
            }
        }

        // External functions become bytes24
        TypeIdentifier::Function { visibility, .. }
            if visibility.as_deref() == Some("external") =>
        {
            Some(bytes24_tid())
        }

        // Types requiring context resolution return None
        TypeIdentifier::UserDefinedValueType { .. }
        | TypeIdentifier::Enum { .. }
        | TypeIdentifier::Struct { .. } => None,

        _ => None,
    }
}

// ─── Signature utilities ─────────────────────────────────────────────────────

/// Convert a TypeIdentifier to its form for function signatures.
///
/// Mirrors `toSignatureType(from, ctx, isLibrary)` in the TS version.
/// Handles cases that don't require context resolution.
///
/// For types requiring context (UserDefinedValueType, Enum, Struct in non-library),
/// returns `None`.
pub fn to_signature_type(from: &TypeIdentifier, is_library: bool) -> Option<TypeIdentifier> {
    match from {
        // Normalize payable -> address
        TypeIdentifier::Address { .. } => Some(address_tid()),

        // Simple pass-through types
        TypeIdentifier::Bool
        | TypeIdentifier::Bytes
        | TypeIdentifier::StringType
        | TypeIdentifier::FixedBytes { .. }
        | TypeIdentifier::Int { .. } => Some(from.clone()),

        // Pointers: unwrap and recurse
        TypeIdentifier::Pointer { to, .. } => to_signature_type(to, is_library),

        // Arrays: recurse into element type
        TypeIdentifier::Array { element_type, size } => {
            let el_sig = to_signature_type(element_type, is_library)?;
            Some(TypeIdentifier::Array {
                element_type: Box::new(el_sig),
                size: size.clone(),
            })
        }

        // Contracts: address for non-library, keep for library
        TypeIdentifier::Contract { .. } => {
            if is_library {
                Some(from.clone())
            } else {
                Some(address_tid())
            }
        }

        // Enums: keep for library, need context resolution for non-library
        TypeIdentifier::Enum { .. } => {
            if is_library {
                Some(from.clone())
            } else {
                None // needs context to resolve enum member count
            }
        }

        // Structs: keep for library, need context resolution for non-library
        TypeIdentifier::Struct { .. } => {
            if is_library {
                Some(from.clone())
            } else {
                None // needs context to resolve struct fields
            }
        }

        // External functions stay as-is in signatures
        TypeIdentifier::Function { visibility, .. }
            if visibility.as_deref() == Some("external") =>
        {
            Some(from.clone())
        }

        // Mappings: recurse into key and value types
        TypeIdentifier::Mapping { key_type, value_type } => {
            let key_sig = to_signature_type(
                &change_location_to(key_type, DataLocation::Memory),
                is_library,
            )?;
            let val_sig = to_signature_type(
                &change_location_to(value_type, DataLocation::Memory),
                is_library,
            )?;
            Some(TypeIdentifier::Mapping {
                key_type: Box::new(key_sig),
                value_type: Box::new(val_sig),
            })
        }

        // UserDefinedValueType always needs context
        TypeIdentifier::UserDefinedValueType { .. } => None,

        _ => None,
    }
}

/// Convert an ABI TypeIdentifier to its canonical name string.
///
/// Mirrors `abiTypeIdToCanonicalName(t, ctx)` in the TS version.
/// Handles cases that don't require context resolution.
///
/// For context-dependent types (Struct, Contract, Enum names), returns `None`.
pub fn abi_type_id_to_canonical_name(t: &TypeIdentifier) -> Option<String> {
    match t {
        TypeIdentifier::Int { .. }
        | TypeIdentifier::FixedBytes { .. }
        | TypeIdentifier::Bool
        | TypeIdentifier::Bytes
        | TypeIdentifier::StringType => {
            // Skip the "t_" prefix from pp()
            let pp = t.pp();
            Some(pp[2..].to_string())
        }

        // Payable is ignored in canonical names
        TypeIdentifier::Address { .. } => Some("address".to_string()),

        TypeIdentifier::Array { element_type, size } => {
            let el_name = abi_type_id_to_canonical_name(element_type)?;
            match size {
                Some(s) => Some(format!("{el_name}[{s}]")),
                None => Some(format!("{el_name}[]")),
            }
        }

        TypeIdentifier::Tuple { components } => {
            let mut names = Vec::with_capacity(components.len());
            for c in components {
                match c {
                    Some(t) => names.push(abi_type_id_to_canonical_name(t)?),
                    None => names.push(String::new()),
                }
            }
            Some(format!("({})", names.join(",")))
        }

        TypeIdentifier::Function { .. } => Some("function".to_string()),

        TypeIdentifier::Mapping { key_type, value_type } => {
            let key_name = abi_type_id_to_canonical_name(key_type)?;
            let val_name = abi_type_id_to_canonical_name(value_type)?;
            Some(format!("mapping({key_name} => {val_name})"))
        }

        // Struct, Contract, Enum names require context to resolve scoped names
        TypeIdentifier::Struct { name, .. } => Some(name.clone()),
        TypeIdentifier::Contract { name, .. } => Some(name.clone()),
        TypeIdentifier::Enum { name, .. } => Some(name.clone()),

        _ => None,
    }
}

/// Compute the function signature string from a list of parameter TypeIdentifiers
/// and a function name.
///
/// For example: `signature_from_parts("transfer", &[address_tid(), uint256_tid()])` returns
/// `Some("transfer(address,uint256)")`.
///
/// Returns `None` if any parameter type cannot be converted to a canonical name.
pub fn signature_from_parts(name: &str, param_types: &[TypeIdentifier], is_library: bool) -> Option<String> {
    let mut parts = Vec::with_capacity(param_types.len());
    for t in param_types {
        let sig_t = to_signature_type(t, is_library)?;
        let storage = is_type_in_storage(t);
        let canonical = abi_type_id_to_canonical_name(&sig_t)?;
        if storage {
            parts.push(format!("{canonical} storage"));
        } else {
            parts.push(canonical);
        }
    }
    Some(format!("{name}({})", parts.join(",")))
}

/// Compute the keccak256 hash of a function signature string.
///
/// For functions/errors/modifiers, returns the first 4 bytes (function selector).
/// For events, the caller should use the full 32-byte hash (event topic).
///
/// Returns `None` if the signature cannot be computed.
pub fn signature_hash(signature: &str) -> Vec<u8> {
    use alloy_primitives::keccak256;
    let hash = keccak256(signature.as_bytes());
    hash.to_vec()
}

/// Compute the 4-byte function selector from a signature string.
pub fn function_selector(signature: &str) -> [u8; 4] {
    use alloy_primitives::keccak256;
    let hash = keccak256(signature.as_bytes());
    let mut selector = [0u8; 4];
    selector.copy_from_slice(&hash[..4]);
    selector
}

/// Compute the 32-byte event topic from a signature string.
pub fn event_topic(signature: &str) -> [u8; 32] {
    use alloy_primitives::keccak256;
    let hash = keccak256(signature.as_bytes());
    hash.0
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constants() {
        assert_eq!(uint256_tid(), TypeIdentifier::Int { n_bits: 256, signed: false });
        assert_eq!(uint8_tid(), TypeIdentifier::Int { n_bits: 8, signed: false });
        assert_eq!(int256_tid(), TypeIdentifier::Int { n_bits: 256, signed: true });
        assert_eq!(address_tid(), TypeIdentifier::Address { payable: false });
        assert_eq!(bool_tid(), TypeIdentifier::Bool);
        assert_eq!(bytes32_tid(), TypeIdentifier::FixedBytes { size: 32 });
        assert_eq!(string_tid(), TypeIdentifier::StringType);
        assert_eq!(bytes_tid(), TypeIdentifier::Bytes);
    }

    #[test]
    fn test_mem_string_ptr() {
        let t = mem_string_ptr_tid();
        assert!(matches!(t, TypeIdentifier::Pointer { location: DataLocation::Memory, is_pointer: true, .. }));
    }

    #[test]
    fn test_enum_to_int_tid() {
        // 2 members fits in uint8
        assert_eq!(enum_to_int_tid(2), Some(TypeIdentifier::Int { n_bits: 8, signed: false }));
        // 256 members fits in uint8 (2^8 = 256)
        assert_eq!(enum_to_int_tid(256), Some(TypeIdentifier::Int { n_bits: 8, signed: false }));
        // 257 members needs uint16
        assert_eq!(enum_to_int_tid(257), Some(TypeIdentifier::Int { n_bits: 16, signed: false }));
        // Too many members
        assert_eq!(enum_to_int_tid(usize::MAX), None);
    }

    #[test]
    fn test_to_abi_type_simple() {
        assert_eq!(to_abi_type(&uint256_tid()), Some(uint256_tid()));
        assert_eq!(to_abi_type(&bool_tid()), Some(bool_tid()));
        assert_eq!(to_abi_type(&address_tid()), Some(address_tid()));
        // Payable address -> address
        assert_eq!(
            to_abi_type(&TypeIdentifier::Address { payable: true }),
            Some(address_tid())
        );
        // Contract -> address
        assert_eq!(
            to_abi_type(&TypeIdentifier::Contract { name: "Foo".into(), id: 1 }),
            Some(address_tid())
        );
    }

    #[test]
    fn test_to_abi_type_storage() {
        // Storage pointer -> uint256
        let storage_ptr = TypeIdentifier::Pointer {
            to: Box::new(uint256_tid()),
            location: DataLocation::Storage,
            is_pointer: true,
        };
        assert_eq!(to_abi_type(&storage_ptr), Some(uint256_tid()));
        // Mapping -> uint256
        let mapping = TypeIdentifier::Mapping {
            key_type: Box::new(address_tid()),
            value_type: Box::new(uint256_tid()),
        };
        assert_eq!(to_abi_type(&mapping), Some(uint256_tid()));
    }

    #[test]
    fn test_to_abi_type_external_function() {
        let ext_fn = TypeIdentifier::Function {
            parameters: vec![],
            returns: vec![],
            visibility: Some("external".into()),
            state_mutability: Some("nonpayable".into()),
            gas_set: false,
            value_set: false,
            salt_set: false,
            bound_first_arg: None,
        };
        assert_eq!(to_abi_type(&ext_fn), Some(bytes24_tid()));
    }

    #[test]
    fn test_abi_type_id_to_canonical_name() {
        assert_eq!(abi_type_id_to_canonical_name(&uint256_tid()), Some("uint256".into()));
        assert_eq!(abi_type_id_to_canonical_name(&bool_tid()), Some("bool".into()));
        assert_eq!(abi_type_id_to_canonical_name(&address_tid()), Some("address".into()));
        assert_eq!(
            abi_type_id_to_canonical_name(&TypeIdentifier::Address { payable: true }),
            Some("address".into())
        );
        assert_eq!(
            abi_type_id_to_canonical_name(&TypeIdentifier::Array {
                element_type: Box::new(uint256_tid()),
                size: None,
            }),
            Some("uint256[]".into())
        );
        assert_eq!(
            abi_type_id_to_canonical_name(&TypeIdentifier::Tuple {
                components: vec![Some(address_tid()), Some(uint256_tid())],
            }),
            Some("(address,uint256)".into())
        );
    }

    #[test]
    fn test_signature_from_parts() {
        let sig = signature_from_parts(
            "transfer",
            &[address_tid(), uint256_tid()],
            false,
        );
        assert_eq!(sig, Some("transfer(address,uint256)".into()));
    }

    #[test]
    fn test_function_selector() {
        // transfer(address,uint256) selector = 0xa9059cbb
        let sel = function_selector("transfer(address,uint256)");
        assert_eq!(sel, [0xa9, 0x05, 0x9c, 0xbb]);
    }

    #[test]
    fn test_generalize_rejects_mapping() {
        let mapping = TypeIdentifier::Mapping {
            key_type: Box::new(address_tid()),
            value_type: Box::new(uint256_tid()),
        };
        assert_eq!(generalize(&mapping), None);
    }

    #[test]
    fn test_generalize_rejects_array_slice() {
        let slice = TypeIdentifier::ArraySlice {
            base_type: Box::new(TypeIdentifier::Pointer {
                to: Box::new(TypeIdentifier::Bytes),
                location: DataLocation::CallData,
                is_pointer: true,
            }),
        };
        assert_eq!(generalize(&slice), None);
    }

    #[test]
    fn test_specialize_rejects_pointer() {
        let ptr = TypeIdentifier::Pointer {
            to: Box::new(uint256_tid()),
            location: DataLocation::Memory,
            is_pointer: true,
        };
        assert_eq!(specialize(&ptr, DataLocation::Storage), None);
    }

    #[test]
    fn test_specialize_rejects_mapping() {
        let mapping = TypeIdentifier::Mapping {
            key_type: Box::new(address_tid()),
            value_type: Box::new(uint256_tid()),
        };
        assert_eq!(specialize(&mapping, DataLocation::Storage), None);
    }

    #[test]
    fn test_specialize_rejects_array_slice() {
        let slice = TypeIdentifier::ArraySlice {
            base_type: Box::new(TypeIdentifier::Pointer {
                to: Box::new(TypeIdentifier::Bytes),
                location: DataLocation::CallData,
                is_pointer: true,
            }),
        };
        assert_eq!(specialize(&slice, DataLocation::Storage), None);
    }

    #[test]
    fn test_specialize_array() {
        let arr = TypeIdentifier::Array {
            element_type: Box::new(uint256_tid()),
            size: None,
        };
        let specialized = specialize(&arr, DataLocation::Memory);
        assert!(specialized.is_some());
        let s = specialized.unwrap();
        assert!(matches!(s, TypeIdentifier::Pointer {
            location: DataLocation::Memory,
            is_pointer: true,
            ..
        }));
    }

    #[test]
    fn test_generalize_removes_pointer() {
        let ptr = TypeIdentifier::Pointer {
            to: Box::new(uint256_tid()),
            location: DataLocation::Storage,
            is_pointer: true,
        };
        assert_eq!(generalize(&ptr), Some(uint256_tid()));
    }

    #[test]
    fn test_to_signature_type_address() {
        // Payable address normalizes to non-payable
        let t = to_signature_type(&TypeIdentifier::Address { payable: true }, false);
        assert_eq!(t, Some(address_tid()));
    }

    #[test]
    fn test_to_signature_type_pointer_unwrap() {
        let ptr = TypeIdentifier::Pointer {
            to: Box::new(uint256_tid()),
            location: DataLocation::Memory,
            is_pointer: true,
        };
        assert_eq!(to_signature_type(&ptr, false), Some(uint256_tid()));
    }

    #[test]
    fn test_to_signature_type_contract_library() {
        let contract = TypeIdentifier::Contract { name: "Foo".into(), id: 1 };
        // Non-library: contract -> address
        assert_eq!(to_signature_type(&contract, false), Some(address_tid()));
        // Library: contract stays
        assert_eq!(to_signature_type(&contract, true), Some(contract.clone()));
    }
}
