use solc_ast_rs::ast::context::ASTContext;
use solc_ast_rs::ast::nodes::*;
use solc_ast_rs::ast::node_id::NodeId;

use crate::type_mapping;

/// Slot assignment for a single state variable.
#[derive(Debug, Clone)]
pub struct SlotAssignment {
    pub var_id: NodeId,
    pub var_name: String,
    pub type_string: String,
    pub slot: u64,
    pub offset: u64,
    pub size_bytes: u64,
}

/// Compute the storage layout for a contract (including inherited state vars).
/// Follows Solidity's storage layout rules:
/// - Each slot is 32 bytes
/// - Value types pack into a single slot if they fit
/// - Structs and arrays always start a new slot
/// - Mappings and dynamic arrays always occupy a full slot (slot stores length/sentinel)
pub fn compute_layout(ast: &ASTContext, contract_id: NodeId) -> Vec<SlotAssignment> {
    let contract = match ast.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return vec![],
    };

    let mut assignments = Vec::new();
    let mut current_slot: u64 = 0;
    let mut current_offset: u64 = 0;

    // Walk linearization in reverse (base-first) for correct storage order
    let mut seen_ids = std::collections::HashSet::new();
    for &base_id in contract.linearized_base_contracts.iter().rev() {
        if let Some(ASTNode::ContractDefinition(base)) = ast.locate(base_id) {
            for &child_id in &base.children {
                if let Some(ASTNode::VariableDeclaration(var)) = ast.locate(child_id) {
                    if var.state_variable && !var.constant && !seen_ids.contains(&child_id) {
                        seen_ids.insert(child_id);
                        let size = storage_size_bytes(&var.type_string);

                        // Mappings and dynamic arrays always take a full slot
                        if is_full_slot_type(&var.type_string) {
                            if current_offset > 0 {
                                current_slot += 1;
                                current_offset = 0;
                            }
                            assignments.push(SlotAssignment {
                                var_id: child_id,
                                var_name: var.name.clone(),
                                type_string: var.type_string.clone(),
                                slot: current_slot,
                                offset: 0,
                                size_bytes: 32,
                            });
                            current_slot += 1;
                            continue;
                        }

                        // Check if it fits in the current slot
                        if current_offset + size > 32 {
                            // Start a new slot
                            current_slot += 1;
                            current_offset = 0;
                        }

                        assignments.push(SlotAssignment {
                            var_id: child_id,
                            var_name: var.name.clone(),
                            type_string: var.type_string.clone(),
                            slot: current_slot,
                            offset: current_offset,
                            size_bytes: size,
                        });

                        current_offset += size;
                        if current_offset >= 32 {
                            current_slot += 1;
                            current_offset = 0;
                        }
                    }
                }
            }
        }
    }

    assignments
}

/// Get the storage size in bytes for a type string.
fn storage_size_bytes(type_string: &str) -> u64 {
    let info = type_mapping::sol_type_to_rust(type_string);
    match info.kind {
        type_mapping::TypeKind::Uint | type_mapping::TypeKind::Int => {
            (info.bits as u64 + 7) / 8
        }
        type_mapping::TypeKind::Bool => 1,
        type_mapping::TypeKind::Address => 20,
        type_mapping::TypeKind::FixedBytes(n) => n as u64,
        // Complex types take a full slot
        _ => 32,
    }
}

/// Check if a type always occupies a full storage slot.
fn is_full_slot_type(type_string: &str) -> bool {
    type_string.starts_with("mapping(")
        || type_string.contains("[]")
        || type_string == "bytes"
        || type_string == "string"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_storage_sizes() {
        assert_eq!(storage_size_bytes("uint256"), 32);
        assert_eq!(storage_size_bytes("uint128"), 16);
        assert_eq!(storage_size_bytes("uint8"), 1);
        assert_eq!(storage_size_bytes("bool"), 1);
        assert_eq!(storage_size_bytes("address"), 20);
        assert_eq!(storage_size_bytes("bytes32"), 32);
        assert_eq!(storage_size_bytes("bytes1"), 1);
    }

    #[test]
    fn test_full_slot_types() {
        assert!(is_full_slot_type("mapping(address => uint256)"));
        assert!(is_full_slot_type("uint256[]"));
        assert!(is_full_slot_type("bytes"));
        assert!(is_full_slot_type("string"));
        assert!(!is_full_slot_type("uint256"));
        assert!(!is_full_slot_type("address"));
    }
}
