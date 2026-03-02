//! Function summaries and global context-sensitive ranges.
//!
//! After analyzing all functions, summaries extract:
//! - State variable write ranges (what values can be written to each state var)
//! - Return value ranges (what a function can return)
//! - Parameter constraints from require() patterns
//!
//! Global ranges are the union across all write sites for state variables.
//! These can seed the feasibility checker for more precise pruning.

use std::collections::HashMap;

use crate::ast::node_id::NodeId;
use crate::constraints::{Constraint, ConstraintExpr, VarRef, BinOpKind};
use crate::paths::feasibility::{IntDomain, AbsValue};
use crate::paths::{Path, PathExit};

/// Summary of a single function's behavior.
#[derive(Debug, Clone)]
pub struct FunctionSummary {
    pub function_id: NodeId,
    /// State variables written and their possible value ranges.
    pub state_writes: HashMap<NodeId, IntDomain>,
    /// Return value range (union across all return paths).
    pub return_range: Option<IntDomain>,
    /// Parameter constraints from require() patterns.
    pub param_ranges: HashMap<usize, IntDomain>,
}

/// Global ranges for state variables across all functions.
#[derive(Debug)]
pub struct GlobalRanges {
    /// Union of all possible values for each state variable.
    pub state_ranges: HashMap<NodeId, IntDomain>,
    /// Per-function summaries.
    pub summaries: HashMap<NodeId, FunctionSummary>,
}

impl GlobalRanges {
    /// Build global ranges from analyzed function paths.
    ///
    /// Walks each feasible path's constraints and extracts:
    /// - State variable writes -> union into global state ranges
    /// - Return values -> union into function return range
    /// - Parameter bounds from Assert patterns
    pub fn build(
        function_paths: &[(NodeId, &[Path])],
    ) -> Self {
        let mut state_ranges: HashMap<NodeId, IntDomain> = HashMap::new();
        let mut summaries: HashMap<NodeId, FunctionSummary> = HashMap::new();

        for &(func_id, paths) in function_paths {
            let mut summary = FunctionSummary {
                function_id: func_id,
                state_writes: HashMap::new(),
                return_range: None,
                param_ranges: HashMap::new(),
            };

            for path in paths {
                if !path.feasible {
                    continue;
                }

                for constraint in &path.constraints {
                    match constraint {
                        Constraint::Assign { target: VarRef::StateVar(var_id), value, .. } => {
                            if let Some(range) = extract_int_range(value) {
                                // Join into summary's state_writes
                                let entry = summary.state_writes.entry(*var_id)
                                    .or_insert_with(IntDomain::empty);
                                *entry = entry.union(&range);

                                // Also join into global state ranges
                                let global = state_ranges.entry(*var_id)
                                    .or_insert_with(IntDomain::empty);
                                *global = global.union(&range);
                            }
                        }
                        Constraint::Assert { expr, .. } => {
                            // Extract parameter bounds from require(param op literal)
                            extract_param_bounds(expr, true, &mut summary.param_ranges);
                        }
                        Constraint::AssertNot { expr, .. } => {
                            extract_param_bounds(expr, false, &mut summary.param_ranges);
                        }
                        _ => {}
                    }
                }

                // Track return value range
                if path.exit == PathExit::Return {
                    // Look for the last Assign or Stmt that has a return value
                    for constraint in path.constraints.iter().rev() {
                        if let Constraint::Assign { target: VarRef::ReturnValue(_), value, .. } = constraint {
                            if let Some(range) = extract_int_range(value) {
                                summary.return_range = Some(match &summary.return_range {
                                    Some(existing) => existing.union(&range),
                                    None => range,
                                });
                            }
                            break;
                        }
                    }
                }
            }

            summaries.insert(func_id, summary);
        }

        GlobalRanges { state_ranges, summaries }
    }

    /// Convert global state ranges to an initial environment for the feasibility checker.
    pub fn to_initial_env(&self) -> HashMap<VarRef, AbsValue> {
        let mut env = HashMap::new();
        for (&var_id, range) in &self.state_ranges {
            env.insert(VarRef::StateVar(var_id), AbsValue::IntDomain(range.clone()));
        }
        env
    }
}

/// Try to extract an IntDomain from a ConstraintExpr.
fn extract_int_range(expr: &ConstraintExpr) -> Option<IntDomain> {
    match expr {
        ConstraintExpr::IntLit(v) => Some(IntDomain::new_point(*v)),
        ConstraintExpr::Havoc(_) => None, // Unknown, can't bound
        ConstraintExpr::BoolLit(_) => None,
        _ => None, // TODO: could evaluate symbolically
    }
}

/// Extract parameter bounds from assert/require patterns.
///
/// Handles patterns like:
/// - `require(param_0 >= 10)` -> param 0 min bound 10
/// - `require(param_1 < 100)` -> param 1 max bound 99
fn extract_param_bounds(
    expr: &ConstraintExpr,
    positive: bool,
    param_ranges: &mut HashMap<usize, IntDomain>,
) {
    match expr {
        ConstraintExpr::BinOp { op: BinOpKind::And, left, right } if positive => {
            extract_param_bounds(left, true, param_ranges);
            extract_param_bounds(right, true, param_ranges);
        }
        ConstraintExpr::BinOp { op, left, right } => {
            // Check if LHS is a parameter
            if let ConstraintExpr::Var(VarRef::Parameter(_, idx)) = left.as_ref() {
                if let ConstraintExpr::IntLit(v) = right.as_ref() {
                    let range = compute_param_range(*op, *v, positive);
                    if let Some(r) = range {
                        let entry = param_ranges.entry(*idx)
                            .or_insert_with(|| IntDomain::new_range(i128::MIN, i128::MAX));
                        *entry = entry.intersect(&r);
                    }
                }
            }
            // Check if RHS is a parameter (swap comparison direction)
            if let ConstraintExpr::Var(VarRef::Parameter(_, idx)) = right.as_ref() {
                if let ConstraintExpr::IntLit(v) = left.as_ref() {
                    let flipped_op = flip_comparison(*op);
                    if let Some(fop) = flipped_op {
                        let range = compute_param_range(fop, *v, positive);
                        if let Some(r) = range {
                            let entry = param_ranges.entry(*idx)
                                .or_insert_with(|| IntDomain::new_range(i128::MIN, i128::MAX));
                            *entry = entry.intersect(&r);
                        }
                    }
                }
            }
        }
        ConstraintExpr::UnOp { op: crate::constraints::UnOpKind::Not, operand } => {
            extract_param_bounds(operand, !positive, param_ranges);
        }
        _ => {}
    }
}

/// Compute an IntDomain range from a comparison op and literal value.
fn compute_param_range(op: BinOpKind, v: i128, positive: bool) -> Option<IntDomain> {
    if positive {
        match op {
            BinOpKind::GtEq => Some(IntDomain::new_range(v, i128::MAX)),
            BinOpKind::Gt => v.checked_add(1).map(|v1| IntDomain::new_range(v1, i128::MAX)),
            BinOpKind::LtEq => Some(IntDomain::new_range(i128::MIN, v)),
            BinOpKind::Lt => v.checked_sub(1).map(|v1| IntDomain::new_range(i128::MIN, v1)),
            BinOpKind::Eq => Some(IntDomain::new_point(v)),
            BinOpKind::NotEq => {
                let mut d = IntDomain::new_range(i128::MIN, i128::MAX);
                d = d.narrow_ne(v);
                Some(d)
            }
            _ => None,
        }
    } else {
        // Negated assertion: NOT(x op v)
        match op {
            BinOpKind::GtEq => v.checked_sub(1).map(|v1| IntDomain::new_range(i128::MIN, v1)), // NOT(x >= v) -> x < v
            BinOpKind::Gt => Some(IntDomain::new_range(i128::MIN, v)), // NOT(x > v) -> x <= v
            BinOpKind::LtEq => v.checked_add(1).map(|v1| IntDomain::new_range(v1, i128::MAX)), // NOT(x <= v) -> x > v
            BinOpKind::Lt => Some(IntDomain::new_range(v, i128::MAX)), // NOT(x < v) -> x >= v
            BinOpKind::Eq => {
                let mut d = IntDomain::new_range(i128::MIN, i128::MAX);
                d = d.narrow_ne(v);
                Some(d)
            }
            BinOpKind::NotEq => Some(IntDomain::new_point(v)), // NOT(x != v) -> x == v
            _ => None,
        }
    }
}

/// Flip comparison direction (for when the literal is on the LHS).
fn flip_comparison(op: BinOpKind) -> Option<BinOpKind> {
    Some(match op {
        BinOpKind::Gt => BinOpKind::Lt,
        BinOpKind::Lt => BinOpKind::Gt,
        BinOpKind::GtEq => BinOpKind::LtEq,
        BinOpKind::LtEq => BinOpKind::GtEq,
        BinOpKind::Eq => BinOpKind::Eq,
        BinOpKind::NotEq => BinOpKind::NotEq,
        _ => return None,
    })
}
