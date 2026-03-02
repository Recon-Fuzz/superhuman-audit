//! Access control analysis for Solidity functions.
//!
//! Identifies public/external functions that mutate state without checking `msg.sender`.
//! This catches missing access control modifiers (onlyOwner, hasRole, etc.).

use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::ASTNode;
use crate::ast::constants::*;
use super::types::*;
use super::reentrancy::Severity;
use crate::paths::Path;

/// An access control finding for a function.
#[derive(Debug, Clone)]
pub struct AccessControlFinding {
    /// The FunctionDefinition node ID.
    pub function_id: NodeId,
    /// Function name.
    pub function_name: String,
    /// Visibility (public/external).
    pub visibility: String,
    /// State variables written by this function.
    pub state_mutations: Vec<String>,
    /// Whether any path has a msg.sender check.
    pub has_sender_check: bool,
    /// The detected role pattern if any (e.g., "onlyOwner", "require(msg.sender == ...)").
    pub role_pattern: Option<String>,
    /// Finding severity.
    pub severity: Severity,
}

/// Check if a function has adequate access control.
///
/// Returns a finding if the function is public/external, mutates state,
/// and has no `msg.sender` check on any path.
pub fn check_access_control(
    func_id: NodeId,
    paths: &[Path],
    ctx: &ASTContext,
) -> Option<AccessControlFinding> {
    let func = match ctx.locate(func_id) {
        Some(ASTNode::FunctionDefinition(f)) => f,
        _ => return None,
    };

    // Only check public/external functions
    let visibility = match func.visibility {
        FunctionVisibility::Public => "public",
        FunctionVisibility::External => "external",
        _ => return None, // internal/private don't need access control
    };

    // Skip view/pure functions (they don't mutate state)
    match func.state_mutability {
        FunctionStateMutability::View | FunctionStateMutability::Pure => return None,
        _ => {}
    }

    // Skip receive() and fallback() — they're meant to be callable by anyone
    if func.kind == FunctionKind::Receive || func.kind == FunctionKind::Fallback {
        return None;
    }

    // Collect state mutations across all feasible paths
    let mut state_mutations: Vec<String> = Vec::new();
    let mut has_sender_check = false;
    let mut role_pattern: Option<String> = None;

    for path in paths {
        if !path.feasible {
            continue;
        }

        let mut path_mutates_state = false;
        let mut path_has_sender_check = false;

        for constraint in &path.constraints {
            match constraint {
                // State write
                Constraint::Assign { target: VarRef::StateVar(var_id), .. } => {
                    path_mutates_state = true;
                    let name = resolve_var_name(*var_id, ctx);
                    if !state_mutations.contains(&name) {
                        state_mutations.push(name);
                    }
                }

                // Check for msg.sender patterns in assertions
                Constraint::Assert { expr, .. } => {
                    if let Some(pattern) = detect_sender_check(expr) {
                        path_has_sender_check = true;
                        if role_pattern.is_none() {
                            role_pattern = Some(pattern);
                        }
                    }
                }
                Constraint::AssertNot { expr, .. } => {
                    if let Some(pattern) = detect_sender_check(expr) {
                        path_has_sender_check = true;
                        if role_pattern.is_none() {
                            role_pattern = Some(pattern);
                        }
                    }
                }

                _ => {}
            }
        }

        if path_has_sender_check {
            has_sender_check = true;
        }

        // If this path mutates state without a sender check, we don't short-circuit.
        // We want to know if ALL paths that mutate state have a check.
        let _ = path_mutates_state;
    }

    // No state mutations → no access control needed
    if state_mutations.is_empty() {
        return None;
    }

    // If all paths have sender checks, no finding
    if has_sender_check {
        return None;
    }

    // Determine severity
    let severity = if is_initializer(&func.name) {
        Severity::Critical
    } else {
        Severity::High
    };

    let display_name = if func.name.is_empty() {
        if func.is_constructor { "constructor".to_string() } else { "<fallback>".to_string() }
    } else {
        func.name.clone()
    };

    Some(AccessControlFinding {
        function_id: func_id,
        function_name: display_name,
        visibility: visibility.to_string(),
        state_mutations,
        has_sender_check,
        role_pattern,
        severity,
    })
}

/// Detect if a constraint expression contains a msg.sender check.
/// Returns the pattern name if found.
fn detect_sender_check(expr: &ConstraintExpr) -> Option<String> {
    match expr {
        // Direct: msg.sender == X or X == msg.sender
        ConstraintExpr::BinOp { op: BinOpKind::Eq, left, right, .. } => {
            if is_msg_sender(left) || is_msg_sender(right) {
                return Some("require(msg.sender == ...)".to_string());
            }
            // Recurse into sub-expressions
            if let Some(p) = detect_sender_check(left) { return Some(p); }
            if let Some(p) = detect_sender_check(right) { return Some(p); }
            None
        }
        ConstraintExpr::BinOp { op: BinOpKind::NotEq, left, right, .. } => {
            if is_msg_sender(left) || is_msg_sender(right) {
                return Some("require(msg.sender != ...)".to_string());
            }
            if let Some(p) = detect_sender_check(left) { return Some(p); }
            if let Some(p) = detect_sender_check(right) { return Some(p); }
            None
        }
        // AND/OR: recurse
        ConstraintExpr::BinOp { left, right, .. } => {
            if let Some(p) = detect_sender_check(left) { return Some(p); }
            detect_sender_check(right)
        }
        ConstraintExpr::UnOp { operand, .. } => {
            detect_sender_check(operand)
        }
        _ => None,
    }
}

/// Check if a constraint expression references msg.sender.
fn is_msg_sender(expr: &ConstraintExpr) -> bool {
    match expr {
        ConstraintExpr::Var(VarRef::Builtin(name)) => name == "msg.sender",
        ConstraintExpr::Havoc(reason) => reason.contains("msg.sender"),
        _ => false,
    }
}

/// Check if a function name looks like an initializer.
fn is_initializer(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower == "initialize" || lower == "init" || lower == "setup"
}

/// Resolve a variable declaration NodeId to its name.
fn resolve_var_name(var_id: NodeId, ctx: &ASTContext) -> String {
    match ctx.locate(var_id) {
        Some(ASTNode::VariableDeclaration(vd)) => vd.name.clone(),
        _ => format!("var#{}", var_id),
    }
}
