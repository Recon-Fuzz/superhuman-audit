//! State variable read/write analysis.
//!
//! AST-level pass that walks function bodies to determine which functions
//! read and write each state variable. Used for compositional analysis
//! (coupling detection, reentrancy risk, etc.).

use std::collections::{HashMap, HashSet};

use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::ASTNode;

/// Information about how a state variable is accessed across all functions.
#[derive(Debug, Clone)]
pub struct StateVarAccessInfo {
    /// State variable declaration NodeId.
    pub var_id: NodeId,
    /// Variable name.
    pub var_name: String,
    /// Type string.
    pub type_string: String,
    /// Containing contract NodeId.
    pub contract_id: NodeId,
    /// Containing contract name.
    pub contract_name: String,
    /// Functions that read this state variable.
    pub readers: Vec<NodeId>,
    /// Functions that write this state variable.
    pub writers: Vec<NodeId>,
}

/// Result of state variable access analysis.
#[derive(Debug)]
pub struct StateVarAccessMap {
    /// Per state variable: access info.
    pub vars: HashMap<NodeId, StateVarAccessInfo>,
}

/// Analyze all state variable read/write patterns across the AST.
pub fn analyze_state_access(ctx: &ASTContext) -> StateVarAccessMap {
    analyze_state_access_scoped(ctx, None, None)
}

/// Analyze state variable access, optionally scoped to allowed contracts/functions.
pub fn analyze_state_access_scoped(
    ctx: &ASTContext,
    allowed_contracts: Option<&HashSet<NodeId>>,
    allowed_functions: Option<&HashSet<NodeId>>,
) -> StateVarAccessMap {
    // Step 1: Collect all state variable declarations (only from allowed contracts).
    let mut state_vars: HashMap<NodeId, StateVarAccessInfo> = HashMap::new();

    for (&id, node) in ctx.iter() {
        if let ASTNode::VariableDeclaration(vd) = node {
            if !vd.state_variable {
                continue;
            }
            // Skip constant and immutable variables — they cannot change
            // and are not relevant for compositional (coupling/reentrancy) analysis.
            if vd.constant || vd.mutability == crate::ast::constants::Mutability::Immutable {
                continue;
            }
            // Find parent contract.
            let (contract_id, contract_name) = match vd.base.parent.and_then(|pid| ctx.locate(pid)) {
                Some(ASTNode::ContractDefinition(c)) => (c.base.id, c.name.clone()),
                _ => continue,
            };

            // Skip if contract is not in allowed set.
            if let Some(allowed) = allowed_contracts {
                if !allowed.contains(&contract_id) {
                    continue;
                }
            }

            state_vars.insert(id, StateVarAccessInfo {
                var_id: id,
                var_name: vd.name.clone(),
                type_string: vd.type_string.clone(),
                contract_id,
                contract_name,
                readers: Vec::new(),
                writers: Vec::new(),
            });
        }
    }

    if state_vars.is_empty() {
        return StateVarAccessMap { vars: state_vars };
    }

    let state_var_ids: HashSet<NodeId> = state_vars.keys().copied().collect();

    // Step 2: Walk each function body and detect reads/writes.
    for (&_id, node) in ctx.iter() {
        let func = match node {
            ASTNode::FunctionDefinition(f) => f,
            _ => continue,
        };
        let body_id = match func.body {
            Some(b) => b,
            None => continue,
        };
        let func_id = func.base.id;

        // Skip functions not in allowed set.
        if let Some(allowed) = allowed_functions {
            if !allowed.contains(&func_id) {
                continue;
            }
        }

        let mut reads: HashSet<NodeId> = HashSet::new();
        let mut writes: HashSet<NodeId> = HashSet::new();

        // Walk the body subtree.
        ctx.walk_with_id(body_id, &mut |node_id, child_node| {
            match child_node {
                // Identifier referencing a state variable = read.
                ASTNode::Identifier(ident) => {
                    if state_var_ids.contains(&ident.referenced_declaration) {
                        // Check if this identifier is on the LHS of an assignment.
                        if is_write_target(node_id, ctx) {
                            writes.insert(ident.referenced_declaration);
                        } else {
                            reads.insert(ident.referenced_declaration);
                        }
                    }
                }
                // MemberAccess referencing a state variable.
                ASTNode::MemberAccess(ma) => {
                    if state_var_ids.contains(&ma.referenced_declaration) {
                        if is_write_target(node_id, ctx) {
                            writes.insert(ma.referenced_declaration);
                        } else {
                            reads.insert(ma.referenced_declaration);
                        }
                    }
                }
                // UnaryOperation (++/--) on a state variable is a write AND read.
                ASTNode::UnaryOperation(uop) => {
                    if uop.operator == "++" || uop.operator == "--" {
                        if let Some(ref_id) = get_referenced_state_var(uop.sub_expression, ctx, &state_var_ids) {
                            writes.insert(ref_id);
                            reads.insert(ref_id);
                        }
                    }
                    if uop.operator == "delete" {
                        if let Some(ref_id) = get_referenced_state_var(uop.sub_expression, ctx, &state_var_ids) {
                            writes.insert(ref_id);
                        }
                    }
                }
                _ => {}
            }
        });

        // Record results.
        for var_id in reads {
            if let Some(info) = state_vars.get_mut(&var_id) {
                info.readers.push(func_id);
            }
        }
        for var_id in writes {
            if let Some(info) = state_vars.get_mut(&var_id) {
                info.writers.push(func_id);
            }
        }
    }

    StateVarAccessMap { vars: state_vars }
}

/// Check if a node is the LHS of an assignment (write target).
fn is_write_target(node_id: NodeId, ctx: &ASTContext) -> bool {
    let parent_id = match ctx.locate(node_id).and_then(|n| n.parent_id()) {
        Some(pid) => pid,
        None => return false,
    };

    match ctx.locate(parent_id) {
        Some(ASTNode::Assignment(asgn)) => {
            // This node is a write if it's the LHS of an assignment.
            asgn.left_hand_side == node_id
        }
        // Compound assignments like `a[i] = x` — the IndexAccess is LHS, walk up.
        Some(ASTNode::IndexAccess(_)) => is_write_target(parent_id, ctx),
        Some(ASTNode::MemberAccess(_)) => is_write_target(parent_id, ctx),
        _ => false,
    }
}

/// If the expression is an Identifier or MemberAccess referencing a state var, return its ID.
fn get_referenced_state_var(
    expr_id: NodeId,
    ctx: &ASTContext,
    state_var_ids: &HashSet<NodeId>,
) -> Option<NodeId> {
    match ctx.locate(expr_id)? {
        ASTNode::Identifier(ident) => {
            if state_var_ids.contains(&ident.referenced_declaration) {
                Some(ident.referenced_declaration)
            } else {
                None
            }
        }
        ASTNode::MemberAccess(ma) => {
            if state_var_ids.contains(&ma.referenced_declaration) {
                Some(ma.referenced_declaration)
            } else {
                None
            }
        }
        _ => None,
    }
}
