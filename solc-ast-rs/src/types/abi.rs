use alloy_primitives::{B256, FixedBytes};

use crate::ast::constants::{DataLocation, FunctionVisibility, FunctionStateMutability};
use crate::ast::context::ASTContext;
use crate::ast::nodes::ASTNode;
use super::type_node::*;

/// ABI encoder version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ABIEncoderVersion {
    V1,
    V2,
}

/// Convert a TypeNode to its ABI canonical name for signature encoding.
///
/// This is used for computing function/event/error selectors.
/// **Note**: UserDefined and Mapping types should be resolved before calling this.
/// Use `to_abi_encoded_type` + this function, or `abi_type_to_canonical_name_with_ctx` directly.
pub fn abi_type_to_canonical_name(t: &TypeNode) -> String {
    match t {
        TypeNode::Int(it) => it.pp(),
        TypeNode::Bool => "bool".to_string(),
        TypeNode::Address(_) => "address".to_string(),
        TypeNode::FixedBytes(fb) => format!("bytes{}", fb.size),
        TypeNode::Bytes(_) => "bytes".to_string(),
        TypeNode::StringType(_) => "string".to_string(),
        TypeNode::Array(arr) => match &arr.size {
            Some(size) => format!("{}[{}]", abi_type_to_canonical_name(&arr.element_type), size),
            None => format!("{}[]", abi_type_to_canonical_name(&arr.element_type)),
        },
        TypeNode::Tuple(tup) => {
            let parts: Vec<String> = tup
                .elements
                .iter()
                .map(|e| match e {
                    Some(t) => abi_type_to_canonical_name(t),
                    None => String::new(),
                })
                .collect();
            format!("({})", parts.join(","))
        }
        TypeNode::Pointer(p) => abi_type_to_canonical_name(&p.to),
        TypeNode::FixedPoint(fp) => fp.pp(),
        TypeNode::Function(_) => "function".to_string(), // External function = bytes24
        _ => String::new(),
    }
}

/// Normalize a TypeNode for ABI encoding by resolving UserDefined types (structs, enums,
/// contracts, UDVTs) into their ABI-encodable representations.
///
/// - `UserDefined(StructDef)` -> `Tuple` of member types (recursively resolved)
/// - `UserDefined(EnumDef)` -> `Int(uint8)` (or wider if >256 members)
/// - `UserDefined(ContractDef)` -> `Address(non-payable)`
/// - `UserDefined(UDVT)` -> underlying elementary type
/// - `Pointer(inner)` -> recurse on inner
/// - `Array(elem, size)` -> `Array(to_abi_encoded_type(elem), size)`
/// - `Mapping` -> `None` (not ABI encodable)
/// - Everything else -> pass through
pub fn to_abi_encoded_type(t: &TypeNode, ctx: &ASTContext) -> Option<TypeNode> {
    match t {
        TypeNode::Pointer(p) => to_abi_encoded_type(&p.to, ctx),
        TypeNode::UserDefined(ud) => {
            match ctx.locate(ud.definition) {
                Some(ASTNode::StructDefinition(sd)) => {
                    // Expand struct to tuple of member types
                    let mut elements = Vec::new();
                    for &member_id in &sd.members {
                        if let Some(ASTNode::VariableDeclaration(vd)) = ctx.locate(member_id) {
                            // Use InferType to resolve member type, but we don't have a version here.
                            // Instead, resolve the type_name directly using a lightweight approach.
                            let member_type = resolve_type_name_for_abi(vd.type_name, &vd.type_string, ctx)?;
                            let abi_type = to_abi_encoded_type(&member_type, ctx)?;
                            elements.push(Some(abi_type));
                        } else {
                            return None;
                        }
                    }
                    Some(TypeNode::Tuple(TupleType { elements }))
                }
                Some(ASTNode::EnumDefinition(ed)) => {
                    Some(TypeNode::Int(super::utils::enum_to_int_type(ed.members.len())))
                }
                Some(ASTNode::ContractDefinition(_)) => {
                    Some(TypeNode::Address(AddressType { payable: false }))
                }
                Some(ASTNode::UserDefinedValueTypeDefinition(udvt)) => {
                    // Resolve the underlying elementary type
                    let underlying = resolve_type_name_for_abi(Some(udvt.underlying_type), &String::new(), ctx)?;
                    to_abi_encoded_type(&underlying, ctx)
                }
                _ => None,
            }
        }
        TypeNode::Array(arr) => {
            let elem = to_abi_encoded_type(&arr.element_type, ctx)?;
            Some(TypeNode::Array(ArrayType {
                element_type: Box::new(elem),
                size: arr.size.clone(),
            }))
        }
        TypeNode::Mapping(_) => None, // Not ABI encodable
        // Everything else passes through as-is
        _ => Some(t.clone()),
    }
}

/// Lightweight type resolution from a type_name NodeId, without needing InferType.
/// Used internally by `to_abi_encoded_type` to resolve struct member types.
pub fn resolve_type_name_for_abi(type_name_id: Option<crate::ast::node_id::NodeId>, type_string: &str, ctx: &ASTContext) -> Option<TypeNode> {
    if let Some(tn_id) = type_name_id {
        if let Some(node) = ctx.locate(tn_id) {
            match node {
                ASTNode::ElementaryTypeName(etn) => {
                    return super::infer::elementary_type_name_string_to_type_node(&etn.name);
                }
                ASTNode::ArrayTypeName(atn) => {
                    let elem = resolve_type_name_for_abi(Some(atn.base_type), &String::new(), ctx)?;
                    let size = atn.length.and_then(|len_id| {
                        super::eval_const::eval_constant_expr(len_id, ctx)
                            .and_then(|v| match v {
                                crate::ast::nodes::LiteralValue::Integer(n) => Some(n),
                                _ => None,
                            })
                    });
                    return Some(TypeNode::Array(ArrayType {
                        element_type: Box::new(elem),
                        size,
                    }));
                }
                ASTNode::UserDefinedTypeName(udtn) => {
                    let def_id = udtn.referenced_declaration;
                    let name = match ctx.locate(def_id) {
                        Some(ASTNode::ContractDefinition(cd)) => cd.name.clone(),
                        Some(ASTNode::StructDefinition(sd)) => sd.name.clone(),
                        Some(ASTNode::EnumDefinition(ed)) => ed.name.clone(),
                        Some(ASTNode::UserDefinedValueTypeDefinition(udvt)) => udvt.name.clone(),
                        _ => udtn.name.clone().unwrap_or_default(),
                    };
                    return Some(TypeNode::UserDefined(UserDefinedType {
                        name,
                        definition: def_id,
                    }));
                }
                ASTNode::Mapping(m) => {
                    let key_t = resolve_type_name_for_abi(Some(m.key_type), &String::new(), ctx)?;
                    let val_t = resolve_type_name_for_abi(Some(m.value_type), &String::new(), ctx)?;
                    return Some(TypeNode::Mapping(MappingType {
                        key_type: Box::new(key_t),
                        value_type: Box::new(val_t),
                    }));
                }
                ASTNode::FunctionTypeName(_) => {
                    return Some(TypeNode::Function(FunctionType {
                        name: None,
                        parameters: vec![],
                        returns: vec![],
                        visibility: FunctionVisibility::External,
                        state_mutability: FunctionStateMutability::NonPayable,
                        implicit_first_arg: false,
                    }));
                }
                _ => {}
            }
        }
    }
    // Fallback to type_string parsing
    if !type_string.is_empty() {
        return super::infer::type_from_type_string(type_string);
    }
    None
}

/// Convert a TypeNode to its ABI canonical name, resolving UserDefined types via context.
///
/// This is the preferred function for computing signatures. It first resolves
/// UserDefined types (structs -> tuples, enums -> uint8, etc.) and then
/// produces the canonical name string.
pub fn abi_type_to_canonical_name_with_ctx(t: &TypeNode, ctx: &ASTContext) -> Option<String> {
    let resolved = to_abi_encoded_type(t, ctx)?;
    Some(abi_type_to_canonical_name(&resolved))
}

/// Encode a function signature string (e.g., "transfer(address,uint256)").
pub fn encode_function_signature(name: &str, param_types: &[TypeNode]) -> String {
    let params: Vec<String> = param_types.iter().map(abi_type_to_canonical_name).collect();
    format!("{}({})", name, params.join(","))
}

/// Encode an event signature string.
pub fn encode_event_signature(name: &str, param_types: &[TypeNode]) -> String {
    encode_function_signature(name, param_types) // Same format
}

/// Compute the 4-byte function selector from a signature.
pub fn function_selector(signature: &str) -> [u8; 4] {
    let hash = alloy_primitives::keccak256(signature.as_bytes());
    let mut selector = [0u8; 4];
    selector.copy_from_slice(&hash[..4]);
    selector
}

/// Compute the 4-byte function selector as `alloy_primitives::FixedBytes<4>`.
pub fn function_selector_fixed(signature: &str) -> FixedBytes<4> {
    FixedBytes::from(function_selector(signature))
}

/// Compute the 32-byte event topic from a signature.
pub fn event_topic(signature: &str) -> [u8; 32] {
    let hash = alloy_primitives::keccak256(signature.as_bytes());
    hash.0
}

/// Compute the 32-byte event topic as `alloy_primitives::B256`.
pub fn event_topic_b256(signature: &str) -> B256 {
    alloy_primitives::keccak256(signature.as_bytes())
}

/// Convert a type to its ABI canonical name for library function signatures.
///
/// For structs, this uses the fully qualified name (Library.StructName) instead of "tuple".
/// This matches the Solidity compiler's behavior for library function selectors.
pub fn abi_type_to_library_canonical_name(t: &TypeNode, ctx: &ASTContext) -> String {
    match t {
        TypeNode::Int(int_t) => {
            if int_t.signed {
                format!("int{}", int_t.n_bits)
            } else {
                format!("uint{}", int_t.n_bits)
            }
        }
        TypeNode::Bool => "bool".to_string(),
        TypeNode::Address(_) => "address".to_string(),
        TypeNode::FixedBytes(fb) => format!("bytes{}", fb.size),
        TypeNode::Bytes(_) => "bytes".to_string(),
        TypeNode::StringType(_) => "string".to_string(),
        TypeNode::Array(arr) => {
            let elem = abi_type_to_library_canonical_name(&arr.element_type, ctx);
            match &arr.size {
                Some(s) => format!("{elem}[{s}]"),
                None => format!("{elem}[]"),
            }
        }
        TypeNode::Pointer(ptr) => {
            let to_name = abi_type_to_library_canonical_name(&ptr.to, ctx);
            // Library signatures include "storage" suffix for storage pointers
            if ptr.location == DataLocation::Storage {
                format!("{to_name} storage")
            } else {
                to_name
            }
        }
        TypeNode::Tuple(tup) => {
            let parts: Vec<String> = tup.elements.iter()
                .filter_map(|e| e.as_ref().map(|t| abi_type_to_library_canonical_name(t, ctx)))
                .collect();
            format!("({})", parts.join(","))
        }
        TypeNode::UserDefined(ud) => {
            // Fully qualified name for structs
            if let Some(ASTNode::StructDefinition(sd)) = ctx.locate(ud.definition) {
                if let Some(parent_id) = sd.base.parent {
                    if let Some(ASTNode::ContractDefinition(cd)) = ctx.locate(parent_id) {
                        return format!("{}.{}", cd.name, sd.name);
                    }
                }
                return sd.name.clone();
            }
            // Enum → uint8
            if let Some(ASTNode::EnumDefinition(_)) = ctx.locate(ud.definition) {
                return "uint8".to_string();
            }
            // Contract → address
            if let Some(ASTNode::ContractDefinition(_)) = ctx.locate(ud.definition) {
                return "address".to_string();
            }
            "tuple".to_string()
        }
        TypeNode::Mapping(m) => {
            let key_name = abi_type_to_library_canonical_name(&m.key_type, ctx);
            let val_name = abi_type_to_library_canonical_name(&m.value_type, ctx);
            format!("mapping({key_name} => {val_name})")
        }
        TypeNode::Function(_) => "function".to_string(),
        _ => t.pp(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Port of TS `encodeFuncSignature()` tests from utils.spec.ts
    #[test]
    fn test_function_selector_encoding() {
        // doA(uint256) → 0x092f1b5f
        let sel = function_selector("doA(uint256)");
        assert_eq!(hex_encode(&sel), "092f1b5f");

        // transferFrom(address,address,uint256) → 0x23b872dd
        let sel = function_selector("transferFrom(address,address,uint256)");
        assert_eq!(hex_encode(&sel), "23b872dd");
    }

    /// Port of TS `encodeEventSignature()` tests from utils.spec.ts
    #[test]
    fn test_event_topic_encoding() {
        // EventA(uint256)
        let topic = event_topic("EventA(uint256)");
        assert_eq!(
            hex_encode(&topic),
            "13ecd826c2d05bf4a27a762c70d15391aae2c82d6a9fb8e94fa63fd3b4a90ca4"
        );

        // SomeX(address,address,uint256)
        let topic = event_topic("SomeX(address,address,uint256)");
        assert_eq!(
            hex_encode(&topic),
            "1475e221874fac5042ef18d9b8e74d6e604889fbb0d8ddcdb87e620c04ce31af"
        );
    }

    fn hex_encode(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{:02x}", b)).collect()
    }
}

/// Check if a type is supported by the ABI encoder V1.
///
/// Returns `false` for:
/// - Structs (UserDefined referencing a StructDefinition)
/// - Nested arrays (array whose base element is a dynamic array)
/// - Types containing the above
///
/// This mirrors the TS `isSupportedByEncoderV1()` function.
pub fn is_supported_by_encoder_v1(t: &TypeNode) -> bool {
    match t {
        TypeNode::Pointer(p) => is_supported_by_encoder_v1(&p.to),
        TypeNode::UserDefined(_) => {
            // In the TS version, this checks `type.definition instanceof StructDefinition`.
            // Without context here, we conservatively return false for all UserDefined types.
            // Callers with context should check the definition type before calling.
            false
        }
        TypeNode::Array(arr) => {
            let (base_t, _) = generalize_type(&arr.element_type);
            // The base element must itself be encoder-v1 supported,
            // AND it must not be a dynamic array (nested dynamic arrays are not v1-supported).
            is_supported_by_encoder_v1(&base_t)
                && !matches!(&base_t, TypeNode::Array(inner) if inner.size.is_none())
        }
        _ => true,
    }
}

/// Check if a type is supported by the ABI encoder V1, with context to resolve UserDefined types.
///
/// This is the context-aware version that can distinguish struct UserDefined types
/// from enum/contract/UDVT UserDefined types.
pub fn is_supported_by_encoder_v1_with_ctx(t: &TypeNode, ctx: &ASTContext) -> bool {
    match t {
        TypeNode::Pointer(p) => is_supported_by_encoder_v1_with_ctx(&p.to, ctx),
        TypeNode::UserDefined(ud) => {
            // Only structs are unsupported by V1
            !matches!(ctx.locate(ud.definition), Some(ASTNode::StructDefinition(_)))
        }
        TypeNode::Array(arr) => {
            let (base_t, _) = generalize_type(&arr.element_type);
            is_supported_by_encoder_v1_with_ctx(&base_t, ctx)
                && !matches!(&base_t, TypeNode::Array(inner) if inner.size.is_none())
        }
        _ => true,
    }
}

/// Determine the ABI encoder version from a compiler version string.
///
/// If a `source_unit_id` and `ctx` are provided, checks the SourceUnit's pragmas first:
/// - `pragma abicoder v1` / `pragma abicoder v2`
/// - `pragma experimental ABIEncoderV2`
/// Falls back to compiler version: `>=0.8.0` → V2, else V1.
pub fn get_abi_encoder_version(compiler_version: &str) -> ABIEncoderVersion {
    if super::builtins::version_satisfies(compiler_version, ">=0.8.0") {
        ABIEncoderVersion::V2
    } else {
        ABIEncoderVersion::V1
    }
}

/// Version-aware ABI encoder version that checks SourceUnit pragmas first.
pub fn get_abi_encoder_version_for_unit(
    source_unit_id: crate::ast::node_id::NodeId,
    ctx: &ASTContext,
    compiler_version: &str,
) -> ABIEncoderVersion {
    if let Some(ASTNode::SourceUnit(su)) = ctx.locate(source_unit_id) {
        for &child_id in &su.children {
            if let Some(ASTNode::PragmaDirective(pragma)) = ctx.locate(child_id) {
                let ident = pragma.identifier();
                let value = pragma.value();
                // pragma abicoder v1 / v2
                if ident == "abicoder" {
                    if value.contains("v2") {
                        return ABIEncoderVersion::V2;
                    } else if value.contains("v1") {
                        return ABIEncoderVersion::V1;
                    }
                }
                // pragma experimental ABIEncoderV2
                if ident == "experimental" && value.contains("ABIEncoderV2") {
                    return ABIEncoderVersion::V2;
                }
            }
        }
    }
    get_abi_encoder_version(compiler_version)
}
