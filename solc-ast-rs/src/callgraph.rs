//! Bidirectional call graph for Solidity contracts.
//!
//! Built by walking all FunctionDefinition bodies for FunctionCall nodes,
//! resolving each to its callee via `resolve_internal_callee()`.

use std::collections::{HashMap, HashSet};

use crate::ast::context::ASTContext;
use crate::ast::node_id::{NodeId, BUILTIN_ID};
use crate::ast::nodes::ASTNode;
use crate::ast::constants::*;
use crate::constraints::resolve_internal_callee;
use crate::constraints::ExternalCallKind;

/// Sentinel NodeId for external call targets (not resolvable to a FunctionDefinition).
pub const EXTERNAL_SENTINEL: NodeId = -999;

/// A single call edge in the call graph.
#[derive(Debug, Clone)]
pub struct CallEdge {
    /// The FunctionCall AST node.
    pub call_site: NodeId,
    /// The resolved callee FunctionDefinition NodeId (EXTERNAL_SENTINEL for external).
    pub callee: NodeId,
    /// Whether this is an external call (cross-contract).
    pub is_external: bool,
    /// External call metadata (only set when is_external is true).
    pub external_info: Option<ExternalCallInfo>,
}

/// Metadata about an external call.
#[derive(Debug, Clone)]
pub struct ExternalCallInfo {
    /// The kind of external call.
    pub call_kind: ExternalCallKind,
    /// The type of the target (e.g., "address", "contract IERC20").
    pub target_type: String,
    /// The member name being called (e.g., "call", "transfer", "balanceOf").
    pub member_name: String,
}

/// Bidirectional call graph.
///
/// Forward: function -> outgoing calls.
/// Reverse: function -> (call_site, caller_func).
#[derive(Debug)]
pub struct CallGraph {
    /// Function -> outgoing call edges.
    forward: HashMap<NodeId, Vec<CallEdge>>,
    /// Function -> incoming calls: (call_site, caller_func).
    reverse: HashMap<NodeId, Vec<(NodeId, NodeId)>>,
    /// All known function NodeIds.
    functions: HashSet<NodeId>,
}

impl CallGraph {
    /// Build a call graph from the AST context.
    ///
    /// Walks all FunctionDefinition nodes with bodies, finds FunctionCall
    /// nodes in their subtrees, and resolves callees.
    pub fn build(ctx: &ASTContext) -> Self {
        Self::build_scoped(ctx, None)
    }

    /// Build call graph, optionally scoped to allowed functions only.
    pub fn build_scoped(ctx: &ASTContext, allowed_functions: Option<&HashSet<NodeId>>) -> Self {
        let mut forward: HashMap<NodeId, Vec<CallEdge>> = HashMap::new();
        let mut reverse: HashMap<NodeId, Vec<(NodeId, NodeId)>> = HashMap::new();
        let mut functions: HashSet<NodeId> = HashSet::new();

        // Collect function definitions with bodies (filtered if scoped)
        let func_ids: Vec<NodeId> = ctx.iter()
            .filter_map(|(&id, node)| {
                if let ASTNode::FunctionDefinition(f) = node {
                    if f.body.is_some() {
                        if let Some(allowed) = allowed_functions {
                            if !allowed.contains(&id) {
                                return None;
                            }
                        }
                        return Some(id);
                    }
                }
                None
            })
            .collect();

        for &func_id in &func_ids {
            functions.insert(func_id);
            let func = match ctx.locate(func_id) {
                Some(ASTNode::FunctionDefinition(f)) => f,
                _ => continue,
            };
            let body_id = match func.body {
                Some(b) => b,
                None => continue,
            };

            // Find all FunctionCall nodes in the body subtree
            let edges = collect_calls_in_subtree(body_id, ctx);

            for edge in &edges {
                if !edge.is_external {
                    reverse.entry(edge.callee)
                        .or_default()
                        .push((edge.call_site, func_id));
                }
            }

            forward.insert(func_id, edges);
        }

        CallGraph { forward, reverse, functions }
    }

    /// Get direct callees of a function.
    pub fn callees_of(&self, func_id: NodeId) -> &[CallEdge] {
        self.forward.get(&func_id).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// Get direct callers of a function: (call_site, caller_func).
    pub fn callers_of(&self, func_id: NodeId) -> &[(NodeId, NodeId)] {
        self.reverse.get(&func_id).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// Get all transitively reachable callees (including indirect).
    pub fn transitive_callees(&self, func_id: NodeId) -> HashSet<NodeId> {
        let mut visited = HashSet::new();
        let mut stack = vec![func_id];
        while let Some(current) = stack.pop() {
            for edge in self.callees_of(current) {
                if visited.insert(edge.callee) {
                    stack.push(edge.callee);
                }
            }
        }
        visited
    }

    /// Get all transitive callers.
    pub fn transitive_callers(&self, func_id: NodeId) -> HashSet<NodeId> {
        let mut visited = HashSet::new();
        let mut stack = vec![func_id];
        while let Some(current) = stack.pop() {
            for &(_call_site, caller) in self.callers_of(current) {
                if visited.insert(caller) {
                    stack.push(caller);
                }
            }
        }
        visited
    }

    /// Check if a function is (directly or transitively) recursive.
    pub fn is_recursive(&self, func_id: NodeId) -> bool {
        self.transitive_callees(func_id).contains(&func_id)
    }

    /// Get only external call edges for a function.
    pub fn external_calls_of(&self, func_id: NodeId) -> Vec<&CallEdge> {
        self.callees_of(func_id).iter().filter(|e| e.is_external).collect()
    }

    /// All known functions.
    pub fn functions(&self) -> &HashSet<NodeId> {
        &self.functions
    }
}

/// Find all FunctionCall nodes in a subtree and resolve their callees.
/// Includes both internal and external calls.
fn collect_calls_in_subtree(
    root_id: NodeId,
    ctx: &ASTContext,
) -> Vec<CallEdge> {
    let call_ids = ctx.get_children_ids_by_type(root_id, "FunctionCall", true);
    let mut edges = Vec::new();
    for call_id in call_ids {
        if let Some(ASTNode::FunctionCall(fc)) = ctx.locate(call_id) {
            if fc.kind != FunctionCallKind::FunctionCall {
                continue;
            }
            if let Some(callee_id) = resolve_internal_callee(fc.expression, ctx) {
                edges.push(CallEdge {
                    call_site: call_id,
                    callee: callee_id,
                    is_external: false,
                    external_info: None,
                });
            } else if let Some(ext_info) = classify_external_call_from_ast(fc.expression, ctx) {
                edges.push(CallEdge {
                    call_site: call_id,
                    callee: EXTERNAL_SENTINEL,
                    is_external: true,
                    external_info: Some(ext_info),
                });
            }
        }
    }
    edges
}

/// Classify an external call from the AST expression node.
fn classify_external_call_from_ast(call_expr_id: NodeId, ctx: &ASTContext) -> Option<ExternalCallInfo> {
    // Unwrap FunctionCallOptions
    let inner_id = match ctx.locate(call_expr_id) {
        Some(ASTNode::FunctionCallOptions(fco)) => fco.expression,
        _ => call_expr_id,
    };

    match ctx.locate(inner_id) {
        Some(ASTNode::MemberAccess(ma)) => {
            let member = ma.member_name.clone();
            let target_type = get_expr_type_string(ma.expression, ctx);

            // Low-level calls on address
            let call_kind = match member.as_str() {
                "call" if ma.referenced_declaration == BUILTIN_ID || target_type.starts_with("address") => {
                    ExternalCallKind::Call
                }
                "delegatecall" if ma.referenced_declaration == BUILTIN_ID || target_type.starts_with("address") => {
                    ExternalCallKind::DelegateCall
                }
                "staticcall" if ma.referenced_declaration == BUILTIN_ID || target_type.starts_with("address") => {
                    ExternalCallKind::StaticCall
                }
                "transfer" if ma.referenced_declaration == BUILTIN_ID || target_type.starts_with("address") => {
                    ExternalCallKind::Transfer
                }
                "send" if ma.referenced_declaration == BUILTIN_ID || target_type.starts_with("address") => {
                    ExternalCallKind::Send
                }
                _ => {
                    // Check if it's an interface/contract call
                    if ma.referenced_declaration > 0 {
                        if let Some(ASTNode::FunctionDefinition(func)) = ctx.locate(ma.referenced_declaration) {
                            if func.visibility == FunctionVisibility::External {
                                ExternalCallKind::InterfaceCall
                            } else {
                                return None;
                            }
                        } else {
                            return None;
                        }
                    } else if target_type.starts_with("contract ") || target_type.starts_with("interface ") {
                        ExternalCallKind::InterfaceCall
                    } else {
                        return None;
                    }
                }
            };

            Some(ExternalCallInfo {
                call_kind,
                target_type,
                member_name: member,
            })
        }
        _ => None,
    }
}

/// Get the type_string from an expression node.
fn get_expr_type_string(expr_id: NodeId, ctx: &ASTContext) -> String {
    match ctx.locate(expr_id) {
        Some(ASTNode::Identifier(n)) => n.expr.type_string.clone(),
        Some(ASTNode::MemberAccess(n)) => n.expr.type_string.clone(),
        Some(ASTNode::FunctionCall(n)) => n.expr.type_string.clone(),
        Some(ASTNode::IndexAccess(n)) => n.expr.type_string.clone(),
        Some(ASTNode::FunctionCallOptions(n)) => n.expr.type_string.clone(),
        _ => String::new(),
    }
}
