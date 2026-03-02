use std::collections::HashSet;
use crate::ast::node_id::NodeId;
use super::types::*;

/// Detect multiplication-after-division patterns in a path's constraints.
///
/// This is a post-inlining analysis pass. It walks the constraint list and
/// tracks which variables hold division results, then checks if those variables
/// (or expressions derived from them) are later multiplied.
///
/// Patterns detected:
/// - Direct: `x = a / b; ... y = x * c;`
/// - Through assignment chains: `x = a / b; y = x; z = y * c;`
/// - In expressions: `(a / b) * c` within a single ConstraintExpr
/// - Across inlined calls: callee returns `a / b`, caller does `ret * c`
///   (detected via DivisionTruncation constraint followed by multiplication)
///
/// Returns new `CheckedArith { MulAfterDiv }` constraints to append.
pub fn detect_mul_after_div(constraints: &[Constraint]) -> Vec<Constraint> {
    let mut result = Vec::new();

    // Track VarRefs that hold division/right-shift results
    let mut div_tainted: HashSet<VarRefKey> = HashSet::new();

    // After seeing DivisionTruncation, taint ReturnValue assignments that follow.
    // This handles the cross-call pattern: callee divides, result flows through
    // ReturnValue into the caller's variable, which is then multiplied.
    let mut seen_div_truncation = false;

    // Track op_nodes that already have MulAfterDiv to avoid duplicates
    let mut emitted: HashSet<NodeId> = HashSet::new();

    for constraint in constraints {
        match constraint {
            Constraint::Assign { target, value, .. } => {
                // Check if the assigned value contains a division
                if expr_contains_div(value) {
                    div_tainted.insert(VarRefKey::from(target));
                } else if expr_references_any(&div_tainted, value) {
                    // Propagate taint through assignment chains
                    div_tainted.insert(VarRefKey::from(target));
                } else if seen_div_truncation && expr_contains_return_value(value) {
                    // Cross-call taint: a DivisionTruncation was seen earlier
                    // (from an inlined callee), and this assignment receives a
                    // ReturnValue — taint the target so subsequent multiplications
                    // of this variable are detected.
                    div_tainted.insert(VarRefKey::from(target));
                }

                // Check: is a div-tainted value being multiplied in this expression?
                if find_mul_of_div_in_expr(value, &div_tainted).is_some() {
                    if emitted.insert(0) {
                        result.push(Constraint::CheckedArith {
                            op_node: 0,
                            check: ArithCheck::MulAfterDiv,
                            bound: value.clone(),
                        });
                    }
                }
            }

            Constraint::CheckedArith { check, bound, op_node } => {
                match check {
                    ArithCheck::DivisionTruncation | ArithCheck::RightShiftTruncation => {
                        seen_div_truncation = true;
                        // Taint variables that appear as the LHS of the division.
                        // This handles compound assignment `/=` where the Assign
                        // constraint only records the RHS, not the full `a / b`.
                        taint_div_lhs_vars(bound, &mut div_tainted);
                    }
                    // Check if overflow/underflow bound expressions contain
                    // mul-of-tainted-div patterns (direct taint or cross-call via ReturnValue)
                    ArithCheck::Overflow | ArithCheck::Underflow => {
                        let found_taint = find_mul_of_div_in_expr(bound, &div_tainted).is_some();
                        let found_cross_call = seen_div_truncation
                            && expr_contains_mul_of_return_value(bound);
                        if (found_taint || found_cross_call) && emitted.insert(*op_node) {
                            result.push(Constraint::CheckedArith {
                                op_node: *op_node,
                                check: ArithCheck::MulAfterDiv,
                                bound: bound.clone(),
                            });
                        }
                    }
                    _ => {}
                }
            }

            Constraint::Assert { expr, .. } | Constraint::AssertNot { expr, .. } => {
                let found_taint = find_mul_of_div_in_expr(expr, &div_tainted).is_some();
                let found_cross_call = seen_div_truncation
                    && expr_contains_mul_of_return_value(expr);
                if (found_taint || found_cross_call) && emitted.insert(0) {
                    result.push(Constraint::CheckedArith {
                        op_node: 0,
                        check: ArithCheck::MulAfterDiv,
                        bound: expr.clone(),
                    });
                }
            }

            Constraint::Havoc { target: Some(t), .. } => {
                div_tainted.remove(&VarRefKey::from(t));
            }

            _ => {}
        }
    }

    // Also scan all expressions for inline div-then-mul patterns
    // (e.g., `(a / b) * c` within a single ConstraintExpr)
    for constraint in constraints {
        let exprs = constraint_exprs(constraint);
        for expr in exprs {
            if find_inline_div_mul(expr).is_some() && !result.iter().any(|c| {
                matches!(c, Constraint::CheckedArith { check: ArithCheck::MulAfterDiv, .. })
                    && constraint_exprs_match(c, expr)
            }) {
                result.push(Constraint::CheckedArith {
                    op_node: 0,
                    check: ArithCheck::MulAfterDiv,
                    bound: expr.clone(),
                });
            }
        }
    }

    result
}

/// Check if two constraint expressions are structurally the "same" (by debug repr).
fn constraint_exprs_match(constraint: &Constraint, expr: &ConstraintExpr) -> bool {
    if let Constraint::CheckedArith { bound, .. } = constraint {
        format!("{:?}", bound) == format!("{:?}", expr)
    } else {
        false
    }
}

/// A hashable key for VarRef.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum VarRefKey {
    Parameter(NodeId, usize),
    Local(NodeId),
    StateVar(NodeId),
    StorageSlot(NodeId),
    ReturnValue(NodeId),
    Temp(NodeId),
}

impl VarRefKey {
    fn from(vr: &VarRef) -> Self {
        match vr {
            VarRef::Parameter(id, idx) => VarRefKey::Parameter(*id, *idx),
            VarRef::Local(id) => VarRefKey::Local(*id),
            VarRef::StateVar(id) => VarRefKey::StateVar(*id),
            VarRef::StorageSlot(id) => VarRefKey::StorageSlot(*id),
            VarRef::ReturnValue(id) => VarRefKey::ReturnValue(*id),
            VarRef::Temp(id) => VarRefKey::Temp(*id),
            VarRef::Builtin(_) => VarRefKey::Temp(0), // builtins don't participate in precision loss
        }
    }

    fn matches_var_ref(&self, vr: &VarRef) -> bool {
        match (self, vr) {
            (VarRefKey::Parameter(a, ai), VarRef::Parameter(b, bi)) => a == b && ai == bi,
            (VarRefKey::Local(a), VarRef::Local(b)) => a == b,
            (VarRefKey::StateVar(a), VarRef::StateVar(b)) => a == b,
            (VarRefKey::StorageSlot(a), VarRef::StorageSlot(b)) => a == b,
            (VarRefKey::ReturnValue(a), VarRef::ReturnValue(b)) => a == b,
            (VarRefKey::Temp(a), VarRef::Temp(b)) => a == b,
            _ => false,
        }
    }
}

/// Extract and taint variables from the LHS of Div/Shr operations in a bound expression.
/// For `a / b`, taints `a`. For `(a + b) / c`, taints nothing (non-trivial LHS).
/// This handles compound `/=` where the assignment target gets the div result.
fn taint_div_lhs_vars(expr: &ConstraintExpr, tainted: &mut HashSet<VarRefKey>) {
    match expr {
        ConstraintExpr::BinOp { op: BinOpKind::Div | BinOpKind::Shr, left, .. } => {
            if let ConstraintExpr::Var(vr) = left.as_ref() {
                tainted.insert(VarRefKey::from(vr));
            }
        }
        ConstraintExpr::BinOp { left, right, .. } => {
            taint_div_lhs_vars(left, tainted);
            taint_div_lhs_vars(right, tainted);
        }
        ConstraintExpr::UnOp { operand, .. } => {
            taint_div_lhs_vars(operand, tainted);
        }
        _ => {}
    }
}

/// Check if a ConstraintExpr contains a Div or Shr operation.
fn expr_contains_div(expr: &ConstraintExpr) -> bool {
    match expr {
        ConstraintExpr::BinOp { op: BinOpKind::Div, .. } => true,
        ConstraintExpr::BinOp { op: BinOpKind::Shr, .. } => true,
        ConstraintExpr::BinOp { left, right, .. } => {
            expr_contains_div(left) || expr_contains_div(right)
        }
        ConstraintExpr::UnOp { operand, .. } => expr_contains_div(operand),
        _ => false,
    }
}

/// Check if a ConstraintExpr contains a ReturnValue VarRef.
/// Used for cross-call taint propagation: after DivisionTruncation from an
/// inlined callee, assignments from ReturnValue carry the division result.
fn expr_contains_return_value(expr: &ConstraintExpr) -> bool {
    match expr {
        ConstraintExpr::Var(VarRef::ReturnValue(_)) => true,
        ConstraintExpr::BinOp { left, right, .. } => {
            expr_contains_return_value(left) || expr_contains_return_value(right)
        }
        ConstraintExpr::UnOp { operand, .. } => expr_contains_return_value(operand),
        _ => false,
    }
}

/// Check if a ConstraintExpr contains a multiplication where at least one
/// operand involves a ReturnValue. This detects cross-call mul-after-div:
/// the division happened in an inlined callee, and its return value is
/// multiplied in the caller.
fn expr_contains_mul_of_return_value(expr: &ConstraintExpr) -> bool {
    match expr {
        ConstraintExpr::BinOp { op: BinOpKind::Mul, left, right, .. } => {
            if expr_contains_return_value(left) || expr_contains_return_value(right) {
                return true;
            }
            expr_contains_mul_of_return_value(left) || expr_contains_mul_of_return_value(right)
        }
        ConstraintExpr::BinOp { left, right, .. } => {
            expr_contains_mul_of_return_value(left) || expr_contains_mul_of_return_value(right)
        }
        ConstraintExpr::UnOp { operand, .. } => expr_contains_mul_of_return_value(operand),
        _ => false,
    }
}

/// Check if a ConstraintExpr references any of the tainted VarRefs.
fn expr_references_any(tainted: &HashSet<VarRefKey>, expr: &ConstraintExpr) -> bool {
    match expr {
        ConstraintExpr::Var(vr) => tainted.iter().any(|k| k.matches_var_ref(vr)),
        ConstraintExpr::BinOp { left, right, .. } => {
            expr_references_any(tainted, left) || expr_references_any(tainted, right)
        }
        ConstraintExpr::UnOp { operand, .. } => expr_references_any(tainted, operand),
        _ => false,
    }
}

/// Find a multiplication that uses a div-tainted variable.
fn find_mul_of_div_in_expr(expr: &ConstraintExpr, tainted: &HashSet<VarRefKey>) -> Option<NodeId> {
    match expr {
        ConstraintExpr::BinOp { op: BinOpKind::Mul, left, right, .. } => {
            if expr_references_any(tainted, left) || expr_references_any(tainted, right) {
                return Some(0);
            }
            find_mul_of_div_in_expr(left, tainted)
                .or_else(|| find_mul_of_div_in_expr(right, tainted))
        }
        ConstraintExpr::BinOp { left, right, .. } => {
            find_mul_of_div_in_expr(left, tainted)
                .or_else(|| find_mul_of_div_in_expr(right, tainted))
        }
        ConstraintExpr::UnOp { operand, .. } => find_mul_of_div_in_expr(operand, tainted),
        _ => None,
    }
}

/// Find inline `(a / b) * c` or `c * (a / b)` patterns within a single expression.
/// Also catches `(a >> b) * c`.
fn find_inline_div_mul(expr: &ConstraintExpr) -> Option<NodeId> {
    match expr {
        ConstraintExpr::BinOp { op: BinOpKind::Mul, left, right, .. } => {
            if expr_contains_div(left) || expr_contains_div(right) {
                return Some(0);
            }
            find_inline_div_mul(left).or_else(|| find_inline_div_mul(right))
        }
        ConstraintExpr::BinOp { left, right, .. } => {
            find_inline_div_mul(left).or_else(|| find_inline_div_mul(right))
        }
        ConstraintExpr::UnOp { operand, .. } => find_inline_div_mul(operand),
        _ => None,
    }
}

/// Extract all ConstraintExpr references from a Constraint.
fn constraint_exprs(constraint: &Constraint) -> Vec<&ConstraintExpr> {
    match constraint {
        Constraint::Assert { expr: e, .. } | Constraint::AssertNot { expr: e, .. } => vec![e],
        Constraint::Assign { value, .. } => vec![value],
        Constraint::CheckedArith { bound, .. } => vec![bound],
        Constraint::InternalCall { arguments, .. } => arguments.iter().collect(),
        _ => vec![],
    }
}
