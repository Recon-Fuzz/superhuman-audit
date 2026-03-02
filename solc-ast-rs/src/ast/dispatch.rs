use std::collections::HashSet;

use crate::ast::constants::{FunctionKind, StateVariableVisibility};
use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::*;

// ─── Signature helpers ───────────────────────────────────────────────────────

/// Build a canonical signature string for a function-like definition.
///
/// Uses parameter `type_string` fields to build `name(type1,type2,...)`.
/// This mirrors the TS `signature()` from `typeIdentifiers/signature.ts`.
fn build_signature_for_node(node: &ASTNode, ctx: &ASTContext) -> Option<String> {
    match node {
        ASTNode::FunctionDefinition(f) => {
            let param_types = get_parameter_type_strings(ctx, f.parameters);
            Some(format!("{}({})", f.name, param_types.join(",")))
        }
        ASTNode::EventDefinition(e) => {
            let param_types = get_parameter_type_strings(ctx, e.parameters);
            Some(format!("{}({})", e.name, param_types.join(",")))
        }
        ASTNode::ErrorDefinition(e) => {
            let param_types = get_parameter_type_strings(ctx, e.parameters);
            Some(format!("{}({})", e.name, param_types.join(",")))
        }
        ASTNode::ModifierDefinition(m) => {
            let param_types = get_parameter_type_strings(ctx, m.parameters);
            Some(format!("{}({})", m.name, param_types.join(",")))
        }
        ASTNode::VariableDeclaration(v) => {
            // For state variables, the "signature" is just the name (no overloading).
            Some(v.name.clone())
        }
        _ => None,
    }
}

/// Compute the 4-byte selector hash for a node's signature.
fn signature_hash(node: &ASTNode, ctx: &ASTContext) -> Option<[u8; 4]> {
    let sig = build_signature_for_node(node, ctx)?;
    Some(crate::types::function_selector(&sig))
}

/// Get the hex-encoded signature hash as a dedup key.
///
/// For VariableDeclarations, uses the name as the key (no overloading).
/// For function-like definitions, uses the hex-encoded 4-byte selector.
fn resolvable_identifier(node: &ASTNode, ctx: &ASTContext) -> Option<String> {
    match node {
        ASTNode::VariableDeclaration(v) => Some(v.name.clone()),
        _ => {
            let hash = signature_hash(node, ctx)?;
            Some(format!("{:02x}{:02x}{:02x}{:02x}", hash[0], hash[1], hash[2], hash[3]))
        }
    }
}

/// Extract parameter type_string values from a ParameterList node.
fn get_parameter_type_strings(ctx: &ASTContext, param_list_id: NodeId) -> Vec<String> {
    let pl = match ctx.locate(param_list_id) {
        Some(ASTNode::ParameterList(p)) => p,
        _ => return vec![],
    };

    pl.parameters
        .iter()
        .filter_map(|&param_id| {
            if let Some(ASTNode::VariableDeclaration(vd)) = ctx.locate(param_id) {
                Some(vd.type_string.clone())
            } else {
                None
            }
        })
        .collect()
}

// ─── Core resolution functions ───────────────────────────────────────────────

/// Resolve a function/variable in a contract using C3 linearization.
///
/// This mirrors the TypeScript `resolve()` from dispatch.ts.
/// For function-like types (FunctionDefinition, EventDefinition, ErrorDefinition,
/// ModifierDefinition), matching is done by signature hash rather than just name.
/// For VariableDeclarations, matching is by name.
pub fn resolve_in_contract(
    ctx: &ASTContext,
    contract_id: NodeId,
    name: &str,
) -> Option<NodeId> {
    let contract = match ctx.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return None,
    };

    // Walk linearized base contracts in C3 order
    for &base_id in &contract.linearized_base_contracts {
        if let Some(ASTNode::ContractDefinition(base)) = ctx.locate(base_id) {
            // Search children for matching name
            for &child_id in &base.children {
                match ctx.locate(child_id) {
                    Some(ASTNode::FunctionDefinition(f)) if f.name == name => {
                        return Some(child_id);
                    }
                    Some(ASTNode::VariableDeclaration(v)) if v.name == name && v.state_variable => {
                        return Some(child_id);
                    }
                    Some(ASTNode::EventDefinition(e)) if e.name == name => {
                        return Some(child_id);
                    }
                    Some(ASTNode::ErrorDefinition(e)) if e.name == name => {
                        return Some(child_id);
                    }
                    Some(ASTNode::ModifierDefinition(m)) if m.name == name => {
                        return Some(child_id);
                    }
                    Some(ASTNode::StructDefinition(s)) if s.name == name => {
                        return Some(child_id);
                    }
                    Some(ASTNode::EnumDefinition(e)) if e.name == name => {
                        return Some(child_id);
                    }
                    Some(ASTNode::UserDefinedValueTypeDefinition(u)) if u.name == name => {
                        return Some(child_id);
                    }
                    _ => {}
                }
            }
        }
    }
    None
}

/// Resolve a target definition in a contract by signature hash.
///
/// This mirrors the TS `resolve(scope, target)` which matches by signature hash
/// for function-like types and by name for variable declarations.
pub fn resolve_by_signature(
    ctx: &ASTContext,
    contract_id: NodeId,
    target_id: NodeId,
    only_parents: bool,
) -> Option<NodeId> {
    let contract = match ctx.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return None,
    };

    let target_node = ctx.locate(target_id)?;

    // For VariableDeclarations, match by name
    if let ASTNode::VariableDeclaration(v) = target_node {
        let target_name = &v.name;
        for &base_id in &contract.linearized_base_contracts {
            if only_parents && base_id == contract_id {
                continue;
            }
            if let Some(ASTNode::ContractDefinition(base)) = ctx.locate(base_id) {
                for &child_id in &base.children {
                    if let Some(ASTNode::VariableDeclaration(cv)) = ctx.locate(child_id) {
                        if cv.name == *target_name && cv.state_variable {
                            return Some(child_id);
                        }
                    }
                }
            }
        }
        return None;
    }

    // For function-like types, match by signature hash
    let target_hash = signature_hash(target_node, ctx)?;

    for &base_id in &contract.linearized_base_contracts {
        if only_parents && base_id == contract_id {
            continue;
        }
        if let Some(ASTNode::ContractDefinition(base)) = ctx.locate(base_id) {
            for &child_id in &base.children {
                if let Some(child_node) = ctx.locate(child_id) {
                    // Only match same kind of node
                    if std::mem::discriminant(child_node) != std::mem::discriminant(target_node) {
                        continue;
                    }
                    if let Some(child_hash) = signature_hash(child_node, ctx) {
                        if child_hash == target_hash {
                            return Some(child_id);
                        }
                    }
                }
            }
        }
    }
    None
}

/// Resolve a function by name in a contract, returning all overloads.
///
/// Mirrors `resolveByName()` from dispatch.ts.
/// Results are deduplicated by signature hash to avoid returning
/// the same overload from multiple base contracts.
pub fn resolve_by_name(
    ctx: &ASTContext,
    contract_id: NodeId,
    name: &str,
) -> Vec<NodeId> {
    resolve_by_name_ext(ctx, contract_id, name, false)
}

/// Extended version of `resolve_by_name` with `only_parents` flag.
pub fn resolve_by_name_ext(
    ctx: &ASTContext,
    contract_id: NodeId,
    name: &str,
    only_parents: bool,
) -> Vec<NodeId> {
    let contract = match ctx.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return vec![],
    };

    let mut results = Vec::new();
    let mut seen = HashSet::new();

    for &base_id in &contract.linearized_base_contracts {
        if only_parents && base_id == contract_id {
            continue;
        }
        if let Some(ASTNode::ContractDefinition(base)) = ctx.locate(base_id) {
            for &child_id in &base.children {
                if let Some(child_node) = ctx.locate(child_id) {
                    let child_name = match child_node {
                        ASTNode::FunctionDefinition(f) => Some(f.name.as_str()),
                        ASTNode::EventDefinition(e) => Some(e.name.as_str()),
                        ASTNode::ErrorDefinition(e) => Some(e.name.as_str()),
                        ASTNode::ModifierDefinition(m) => Some(m.name.as_str()),
                        ASTNode::VariableDeclaration(v) if v.state_variable => Some(v.name.as_str()),
                        _ => None,
                    };

                    if child_name == Some(name) {
                        // Dedup by signature hash
                        let ident = resolvable_identifier(child_node, ctx)
                            .unwrap_or_else(|| format!("{}", child_id));
                        if !seen.contains(&ident) {
                            results.push(child_id);
                            seen.insert(ident);
                        }
                    }
                }
            }
        }
    }
    results
}

/// Resolve a callable (function or public state variable) by signature hash
/// across linearized base contracts.
///
/// Mirrors `resolveCallable()` from dispatch.ts.
/// Matches functions and public state variables by their 4-byte selector.
pub fn resolve_callable(
    ctx: &ASTContext,
    contract_id: NodeId,
    target_id: NodeId,
    only_parents: bool,
) -> Option<NodeId> {
    let contract = match ctx.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return None,
    };

    let target_node = ctx.locate(target_id)?;
    let target_hash = signature_hash(target_node, ctx)?;

    for &base_id in &contract.linearized_base_contracts {
        if only_parents && base_id == contract_id {
            continue;
        }
        if let Some(ASTNode::ContractDefinition(base)) = ctx.locate(base_id) {
            // Check functions
            for &child_id in &base.children {
                if let Some(ASTNode::FunctionDefinition(_)) = ctx.locate(child_id) {
                    if let Some(child_node) = ctx.locate(child_id) {
                        if let Some(child_hash) = signature_hash(child_node, ctx) {
                            if child_hash == target_hash {
                                return Some(child_id);
                            }
                        }
                    }
                }
            }
            // Check public state variables (they generate getters with selectors)
            for &child_id in &base.children {
                if let Some(ASTNode::VariableDeclaration(v)) = ctx.locate(child_id) {
                    if matches!(v.visibility, StateVariableVisibility::Public) {
                        if let Some(child_node) = ctx.locate(child_id) {
                            if let Some(child_hash) = signature_hash(child_node, ctx) {
                                if child_hash == target_hash {
                                    return Some(child_id);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

/// Resolve an event by name in a contract.
///
/// Mirrors `resolveEvent()` from dispatch.ts.
/// For explicitly bound events (e.g. `ContractName.EventName`), returns the
/// event definition directly. Otherwise resolves through the linearized bases.
pub fn resolve_event(
    ctx: &ASTContext,
    contract_id: NodeId,
    name: &str,
) -> Option<NodeId> {
    let contract = match ctx.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return None,
    };

    for &base_id in &contract.linearized_base_contracts {
        if let Some(ASTNode::ContractDefinition(base)) = ctx.locate(base_id) {
            for &child_id in &base.children {
                if let Some(ASTNode::EventDefinition(e)) = ctx.locate(child_id) {
                    if e.name == name {
                        return Some(child_id);
                    }
                }
            }
        }
    }
    None
}

/// Resolve an event by signature hash in a contract.
///
/// This is the signature-based variant that mirrors the TS `resolveEvent()`
/// behavior of matching by event definition identity via `resolve()`.
pub fn resolve_event_by_definition(
    ctx: &ASTContext,
    contract_id: NodeId,
    event_def_id: NodeId,
) -> Option<NodeId> {
    resolve_by_signature(ctx, contract_id, event_def_id, false)
}

/// Get the constructor of a contract.
pub fn get_constructor(ctx: &ASTContext, contract_id: NodeId) -> Option<NodeId> {
    let contract = match ctx.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return None,
    };

    for &child_id in &contract.children {
        if let Some(ASTNode::FunctionDefinition(f)) = ctx.locate(child_id) {
            if matches!(f.kind, FunctionKind::Constructor) {
                return Some(child_id);
            }
        }
    }
    None
}

/// Get fallback and receive functions of a contract.
pub fn get_fallback_receive(ctx: &ASTContext, contract_id: NodeId) -> (Option<NodeId>, Option<NodeId>) {
    let contract = match ctx.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return (None, None),
    };

    let mut fallback = None;
    let mut receive = None;

    for &child_id in &contract.children {
        if let Some(ASTNode::FunctionDefinition(f)) = ctx.locate(child_id) {
            match f.kind {
                FunctionKind::Fallback => fallback = Some(child_id),
                FunctionKind::Receive => receive = Some(child_id),
                _ => {}
            }
        }
    }

    (fallback, receive)
}
