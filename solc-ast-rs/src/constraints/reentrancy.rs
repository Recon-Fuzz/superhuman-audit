//! Reentrancy detection via Checks-Effects-Interactions (CEI) pattern analysis.
//!
//! Walks a path's constraint list sequentially and detects:
//! - State writes that occur after external calls (classic reentrancy)
//! - State reads before external calls where the same var is written by another function (read-only reentrancy)

use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::ASTNode;
use super::types::*;
use crate::paths::Path;

/// Severity of a reentrancy finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

impl std::fmt::Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Severity::Low => write!(f, "Low"),
            Severity::Medium => write!(f, "Medium"),
            Severity::High => write!(f, "High"),
            Severity::Critical => write!(f, "Critical"),
        }
    }
}

/// A reentrancy finding on a specific path.
#[derive(Debug, Clone)]
pub struct ReentrancyFinding {
    /// The external call AST node.
    pub external_call: NodeId,
    /// What kind of external call triggered this.
    pub call_kind: ExternalCallKind,
    /// State variables written after the external call: (var_decl_id, var_name).
    pub state_writes_after: Vec<(NodeId, String)>,
    /// State variables read before the external call that may be stale.
    pub state_reads_before: Vec<(NodeId, String)>,
    /// Finding severity.
    pub severity: Severity,
}

/// Check a single path for reentrancy violations (CEI pattern).
///
/// Walk the constraint list in order:
/// 1. Track state variable reads (from Assign sources or Assert/AssertNot with StateVar refs)
/// 2. When hitting an ExternalCall, record position + all state vars read so far
/// 3. After ExternalCall, track state variable writes (Assign to StateVar targets)
/// 4. If any state write appears after an external call → finding
pub fn check_reentrancy(path: &Path, ctx: &ASTContext) -> Vec<ReentrancyFinding> {
    if !path.feasible {
        return vec![];
    }

    let mut findings = Vec::new();

    // Track external calls seen so far on this path
    struct ExternalCallSeen {
        call_node: NodeId,
        call_kind: ExternalCallKind,
        state_reads_before: Vec<(NodeId, String)>,
    }

    let mut external_calls: Vec<ExternalCallSeen> = Vec::new();
    let mut state_reads: Vec<(NodeId, String)> = Vec::new();

    for constraint in &path.constraints {
        match constraint {
            // Track state variable reads
            Constraint::Assert { expr, .. } | Constraint::AssertNot { expr, .. } => {
                collect_state_var_reads(expr, ctx, &mut state_reads);
            }

            Constraint::Assign { target, value, .. } => {
                // Track state reads from the value expression
                collect_state_var_reads(value, ctx, &mut state_reads);

                // Check for state writes after external calls
                if let VarRef::StateVar(var_id) = target {
                    if !external_calls.is_empty() {
                        let var_name = resolve_var_name(*var_id, ctx);
                        for ext in &external_calls {
                            let severity = if ext.call_kind.can_reenter() {
                                Severity::High
                            } else {
                                Severity::Low // staticcall
                            };

                            findings.push(ReentrancyFinding {
                                external_call: ext.call_node,
                                call_kind: ext.call_kind,
                                state_writes_after: vec![(*var_id, var_name.clone())],
                                state_reads_before: ext.state_reads_before.clone(),
                                severity,
                            });
                        }
                    }
                }
            }

            // Record external call position
            Constraint::ExternalCall { call_node, call_kind, .. } => {
                external_calls.push(ExternalCallSeen {
                    call_node: *call_node,
                    call_kind: *call_kind,
                    state_reads_before: state_reads.clone(),
                });
            }

            _ => {}
        }
    }

    // Deduplicate: merge findings with the same external call
    deduplicate_findings(&mut findings);
    findings
}

/// Collect state variable references from a constraint expression.
fn collect_state_var_reads(expr: &ConstraintExpr, ctx: &ASTContext, out: &mut Vec<(NodeId, String)>) {
    match expr {
        ConstraintExpr::Var(VarRef::StateVar(id)) => {
            let name = resolve_var_name(*id, ctx);
            if !out.iter().any(|(oid, _)| oid == id) {
                out.push((*id, name));
            }
        }
        ConstraintExpr::BinOp { left, right, .. } => {
            collect_state_var_reads(left, ctx, out);
            collect_state_var_reads(right, ctx, out);
        }
        ConstraintExpr::UnOp { operand, .. } => {
            collect_state_var_reads(operand, ctx, out);
        }
        _ => {}
    }
}

/// Merge findings that reference the same external call node.
fn deduplicate_findings(findings: &mut Vec<ReentrancyFinding>) {
    if findings.len() <= 1 {
        return;
    }
    // Group by external_call
    let mut merged: Vec<ReentrancyFinding> = Vec::new();
    for f in findings.drain(..) {
        if let Some(existing) = merged.iter_mut().find(|m| m.external_call == f.external_call) {
            // Merge state writes
            for (id, name) in &f.state_writes_after {
                if !existing.state_writes_after.iter().any(|(eid, _)| eid == id) {
                    existing.state_writes_after.push((*id, name.clone()));
                }
            }
            // Take higher severity
            if f.severity > existing.severity {
                existing.severity = f.severity;
            }
        } else {
            merged.push(f);
        }
    }
    *findings = merged;
}

/// Resolve a variable declaration NodeId to its name.
fn resolve_var_name(var_id: NodeId, ctx: &ASTContext) -> String {
    match ctx.locate(var_id) {
        Some(ASTNode::VariableDeclaration(vd)) => vd.name.clone(),
        _ => format!("var#{}", var_id),
    }
}
