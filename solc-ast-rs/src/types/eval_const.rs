//! Constant expression evaluator — full constant folding engine.
//!
//! Ports the TS `eval_const.ts` functionality for compile-time evaluation
//! of constant expressions in Solidity ASTs.

use num_bigint::BigInt;
use num_traits::{One, Zero};

use crate::ast::constants::*;
use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::*;
use crate::types::infer::InferType;
use crate::types::type_node::*;

/// Check if an expression node is evaluable at compile time.
pub fn is_constant(node_id: NodeId, ctx: &ASTContext) -> bool {
    let node = match ctx.locate(node_id) {
        Some(n) => n,
        None => return false,
    };

    match node {
        ASTNode::Literal(_) => true,
        ASTNode::UnaryOperation(op) => is_constant(op.sub_expression, ctx),
        ASTNode::BinaryOperation(op) => {
            is_constant(op.left_expression, ctx) && is_constant(op.right_expression, ctx)
        }
        ASTNode::Conditional(c) => {
            is_constant(c.condition, ctx)
                && is_constant(c.true_expression, ctx)
                && is_constant(c.false_expression, ctx)
        }
        ASTNode::Identifier(ident) => {
            // Check if it references a constant variable
            if ctx.is_builtin_reference(ident.referenced_declaration) {
                return false;
            }
            match ctx.locate(ident.referenced_declaration) {
                Some(ASTNode::VariableDeclaration(vd)) => {
                    vd.constant && vd.value.map_or(false, |v| is_constant(v, ctx))
                }
                Some(ASTNode::EnumValue(_)) => true,
                _ => false,
            }
        }
        ASTNode::MemberAccess(ma) => {
            if ctx.is_builtin_reference(ma.referenced_declaration) {
                return false;
            }
            match ctx.locate(ma.referenced_declaration) {
                Some(ASTNode::VariableDeclaration(vd)) => {
                    vd.constant && vd.value.map_or(false, |v| is_constant(v, ctx))
                }
                Some(ASTNode::EnumValue(_)) => true,
                _ => false,
            }
        }
        ASTNode::TupleExpression(te) => {
            // Single-element tuple (not inline array): pass through
            if !te.is_inline_array && te.components.len() == 1 {
                te.components[0].map_or(false, |c| is_constant(c, ctx))
            } else {
                false
            }
        }
        ASTNode::FunctionCall(fc) => {
            // Type conversions of constant expressions
            matches!(fc.kind, FunctionCallKind::TypeConversion)
                && fc.arguments.len() == 1
                && is_constant(fc.arguments[0], ctx)
        }
        ASTNode::IndexAccess(ia) => {
            is_constant(ia.base_expression, ctx)
                && ia
                    .index_expression
                    .map_or(false, |idx| is_constant(idx, ctx))
        }
        _ => false,
    }
}

/// Evaluate a constant expression to a `LiteralValue`.
///
/// Returns `None` if the expression is not constant or evaluation fails.
/// Optionally accepts a compiler version for type-aware evaluation (uses InferType
/// to determine result types and cast accordingly).
pub fn eval_constant_expr(node_id: NodeId, ctx: &ASTContext) -> Option<LiteralValue> {
    eval_constant_expr_typed(node_id, ctx, None)
}

/// Type-aware constant expression evaluation.
///
/// When `version` is provided, uses InferType to determine expression types
/// and cast results accordingly (e.g., wrapping uint8 arithmetic).
/// This matches the TS `evalConstantExpr` which always takes an InferType,
/// performing pre-operation type casting for binary/unary ops.
pub fn eval_constant_expr_typed(
    node_id: NodeId,
    ctx: &ASTContext,
    version: Option<&str>,
) -> Option<LiteralValue> {
    let infer = version.map(|ver| InferType::new(ctx, ver));
    eval_constant_expr_inner(node_id, ctx, infer.as_ref())
}

/// Internal recursive evaluator that threads InferType through all sub-evaluations.
fn eval_constant_expr_inner(
    node_id: NodeId,
    ctx: &ASTContext,
    infer: Option<&InferType>,
) -> Option<LiteralValue> {
    let node = ctx.locate(node_id)?;

    match node {
        ASTNode::Literal(lit) => lit.computed_value.clone().or_else(|| eval_literal(lit)),
        ASTNode::UnaryOperation(op) => eval_unary_typed(op, ctx, infer),
        ASTNode::BinaryOperation(op) => eval_binary_typed(op, ctx, infer),
        ASTNode::Conditional(c) => eval_conditional_typed(c, ctx, infer),
        ASTNode::Identifier(ident) => eval_identifier_ref(ident.referenced_declaration, ctx),
        ASTNode::MemberAccess(ma) => eval_identifier_ref(ma.referenced_declaration, ctx),
        ASTNode::TupleExpression(te) => {
            if te.components.len() == 1 {
                te.components[0].and_then(|c| eval_constant_expr_inner(c, ctx, infer))
            } else {
                None
            }
        }
        ASTNode::FunctionCall(fc) => {
            if matches!(fc.kind, FunctionCallKind::TypeConversion) && fc.arguments.len() == 1 {
                let val = eval_constant_expr_inner(fc.arguments[0], ctx, infer)?;
                // If we have type inference, apply the type conversion
                if let Some(inf) = infer {
                    let from_t = inf.type_of(fc.arguments[0]);
                    let to_t = inf.type_of(node_id);
                    if let (Some(from_type), Some(to_type)) = (from_t, to_t) {
                        return cast_to_type(&val, &from_type, &to_type);
                    }
                }
                Some(val)
            } else {
                None
            }
        }
        ASTNode::IndexAccess(ia) => eval_index_access_typed(ia, ctx, infer),
        _ => None,
    }
}

/// Resolve an identifier reference to a constant value.
fn eval_identifier_ref(ref_id: NodeId, ctx: &ASTContext) -> Option<LiteralValue> {
    match ctx.locate(ref_id)? {
        ASTNode::VariableDeclaration(vd) if vd.constant => {
            vd.value.and_then(|v| eval_constant_expr(v, ctx))
        }
        ASTNode::EnumValue(_) => {
            // Find the enum's index
            let parent_id = ctx.locate(ref_id)?.parent_id()?;
            if let ASTNode::EnumDefinition(enum_def) = ctx.locate(parent_id)? {
                let idx = enum_def.members.iter().position(|m| *m == ref_id)?;
                Some(LiteralValue::Integer(BigInt::from(idx)))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Type-aware unary evaluation matching TS `evalUnary`.
///
/// When `infer` is available:
/// 1. Get the type of the sub-expression
/// 2. If it's a numeric literal type, evaluate without casting (unbounded precision)
/// 3. Otherwise, evaluate and cast the result to the inferred result type
fn eval_unary_typed(
    op: &UnaryOperation,
    ctx: &ASTContext,
    infer: Option<&InferType>,
) -> Option<LiteralValue> {
    let val = eval_constant_expr_inner(op.sub_expression, ctx, infer)?;

    // Check if sub-expression is a numeric literal type (unbounded precision)
    let sub_is_numeric_lit = infer
        .and_then(|inf| inf.type_of(op.sub_expression))
        .map(|t| is_numeric_literal_type(&t))
        .unwrap_or(true); // default to true (no casting) when no infer

    let result = eval_unary_impl(op, &val)?;

    if sub_is_numeric_lit || infer.is_none() {
        // Numeric literal type: return raw result without casting
        Some(result)
    } else {
        // Concrete type: cast result to inferred result type
        let res_t = infer.unwrap().type_of(op.base.id)?;
        cast_to_type(&result, &res_t, &res_t).or(Some(result))
    }
}

/// Core unary evaluation logic (pure computation, no type casting).
fn eval_unary_impl(op: &UnaryOperation, val: &LiteralValue) -> Option<LiteralValue> {
    match op.operator.as_str() {
        "!" => match val {
            LiteralValue::Bool(b) => Some(LiteralValue::Bool(!b)),
            _ => None,
        },
        "-" => match val {
            LiteralValue::Integer(n) => Some(LiteralValue::Integer(-n.clone())),
            LiteralValue::Rational {
                numerator,
                denominator,
            } => Some(LiteralValue::Rational {
                numerator: -numerator.clone(),
                denominator: denominator.clone(),
            }),
            _ => None,
        },
        "+" => match val {
            LiteralValue::Integer(_) | LiteralValue::Rational { .. } => Some(val.clone()),
            _ => None,
        },
        "~" => match val {
            LiteralValue::Integer(n) => {
                // Bitwise NOT: ~x = -(x+1) for arbitrary precision
                Some(LiteralValue::Integer(-(n.clone() + BigInt::one())))
            }
            _ => None,
        },
        _ => None,
    }
}

/// Type-aware binary evaluation matching TS `evalBinary`.
///
/// When `infer` is available:
/// 1. Get types of left and right operands
/// 2. If both are numeric literal types, evaluate without casting (unbounded precision)
/// 3. Otherwise, for non-shift/power ops, cast both operands to common type first
/// 4. Evaluate the operation
/// 5. Cast the result to the inferred result type
fn eval_binary_typed(
    op: &BinaryOperation,
    ctx: &ASTContext,
    infer: Option<&InferType>,
) -> Option<LiteralValue> {
    let mut left = eval_constant_expr_inner(op.left_expression, ctx, infer)?;
    let mut right = eval_constant_expr_inner(op.right_expression, ctx, infer)?;

    if let Some(inf) = infer {
        let left_t = inf.type_of(op.left_expression);
        let right_t = inf.type_of(op.right_expression);

        let left_is_numeric_lit = left_t.as_ref().map_or(false, |t| is_numeric_literal_type(t));
        let right_is_numeric_lit = right_t.as_ref().map_or(false, |t| is_numeric_literal_type(t));

        if left_is_numeric_lit && right_is_numeric_lit {
            // Both numeric literals: evaluate with unbounded precision, no casting
            return eval_binary_impl(op, &left, &right);
        }

        // For non-shift/power operators, cast both operands to common type before evaluation
        if !matches!(op.operator.as_str(), "**" | ">>" | "<<") {
            if let (Some(lt), Some(rt)) = (&left_t, &right_t) {
                if let Some(common_t) = inf.infer_common_type(lt, rt) {
                    if let Some(cast_left) = cast_to_type(&left, lt, &common_t) {
                        left = cast_left;
                    }
                    if let Some(cast_right) = cast_to_type(&right, rt, &common_t) {
                        right = cast_right;
                    }
                }
            }
        }

        let result = eval_binary_impl(op, &left, &right)?;

        // Cast result to inferred result type
        let res_t = inf.type_of(op.base.id)?;
        return cast_to_type(&result, &res_t, &res_t).or(Some(result));
    }

    // No InferType: evaluate without type casting
    eval_binary_impl(op, &left, &right)
}

/// Core binary evaluation logic (pure computation, no type casting).
fn eval_binary_impl(op: &BinaryOperation, left: &LiteralValue, right: &LiteralValue) -> Option<LiteralValue> {
    match op.operator.as_str() {
        // Arithmetic (with string/bytes concatenation for "+")
        "+" => match (&left, &right) {
            (LiteralValue::String(a), LiteralValue::String(b)) => {
                Some(LiteralValue::String(format!("{}{}", a, b)))
            }
            (LiteralValue::Bytes(a), LiteralValue::Bytes(b)) => {
                let mut result = a.clone();
                result.extend_from_slice(b);
                Some(LiteralValue::Bytes(result))
            }
            _ => eval_arith(&left, &right, |a, b| a + b),
        },
        "-" => eval_arith(&left, &right, |a, b| a - b),
        "*" => eval_arith_rational_mul(&left, &right),
        "/" => {
            match (&left, &right) {
                (LiteralValue::Integer(a), LiteralValue::Integer(b)) => {
                    if b.is_zero() {
                        None
                    } else {
                        // Use rational arithmetic (exact division) like TS version.
                        // Downstream cast_to_type will truncate when needed.
                        Some(simplify_rational(a.clone(), b.clone()))
                    }
                }
                _ => eval_arith_rational_div(&left, &right),
            }
        }
        "%" => {
            match (&left, &right) {
                (LiteralValue::Integer(a), LiteralValue::Integer(b)) => {
                    if b.is_zero() {
                        None
                    } else {
                        Some(LiteralValue::Integer(a % b))
                    }
                }
                _ => eval_arith_rational_mod(&left, &right),
            }
        }
        "**" => {
            match (&left, &right) {
                (LiteralValue::Integer(base), LiteralValue::Integer(exp)) => {
                    let exp_u32: u32 = exp.try_into().ok()?;
                    Some(LiteralValue::Integer(base.pow(exp_u32)))
                }
                _ => None,
            }
        }

        // Bitwise
        "<<" => {
            match (&left, &right) {
                (LiteralValue::Integer(a), LiteralValue::Integer(b)) => {
                    let shift: u64 = b.try_into().ok()?;
                    Some(LiteralValue::Integer(a << shift))
                }
                _ => None,
            }
        }
        ">>" => {
            match (&left, &right) {
                (LiteralValue::Integer(a), LiteralValue::Integer(b)) => {
                    let shift: u64 = b.try_into().ok()?;
                    Some(LiteralValue::Integer(a >> shift))
                }
                _ => None,
            }
        }
        "&" => int_binop(&left, &right, |a, b| a & b),
        "|" => int_binop(&left, &right, |a, b| a | b),
        "^" => int_binop(&left, &right, |a, b| a ^ b),

        // Logical
        "&&" => match (&left, &right) {
            (LiteralValue::Bool(a), LiteralValue::Bool(b)) => Some(LiteralValue::Bool(*a && *b)),
            _ => None,
        },
        "||" => match (&left, &right) {
            (LiteralValue::Bool(a), LiteralValue::Bool(b)) => Some(LiteralValue::Bool(*a || *b)),
            _ => None,
        },

        // Comparison
        "<" => numeric_cmp(&left, &right, |o| o.is_lt()),
        ">" => numeric_cmp(&left, &right, |o| o.is_gt()),
        "<=" => numeric_cmp(&left, &right, |o| o.is_le()),
        ">=" => numeric_cmp(&left, &right, |o| o.is_ge()),
        "==" => eval_equality(&left, &right, false),
        "!=" => eval_equality(&left, &right, true),

        _ => None,
    }
}

/// Arithmetic on integer or rational values.
fn eval_arith<F>(left: &LiteralValue, right: &LiteralValue, op: F) -> Option<LiteralValue>
where
    F: Fn(BigInt, BigInt) -> BigInt,
{
    match (left, right) {
        (LiteralValue::Integer(a), LiteralValue::Integer(b)) => {
            Some(LiteralValue::Integer(op(a.clone(), b.clone())))
        }
        // Mixed and rational arithmetic: promote to rational and operate on numerators
        // For +/-/*: (a/b) op (c/d) = (a*d op c*b) / (b*d)
        (left_val, right_val) => {
            let (ln, ld) = to_rational(left_val)?;
            let (rn, rd) = to_rational(right_val)?;
            let new_num = op(ln * rd.clone(), rn * ld.clone());
            let new_den = ld * rd;
            Some(simplify_rational(new_num, new_den))
        }
    }
}

/// Convert a LiteralValue to a rational (numerator, denominator) pair.
fn to_rational(val: &LiteralValue) -> Option<(BigInt, BigInt)> {
    match val {
        LiteralValue::Integer(n) => Some((n.clone(), BigInt::one())),
        LiteralValue::Rational {
            numerator,
            denominator,
        } => Some((numerator.clone(), denominator.clone())),
        _ => None,
    }
}

/// Simplify a rational value. If denominator divides evenly, return Integer.
fn simplify_rational(num: BigInt, den: BigInt) -> LiteralValue {
    if den.is_one() {
        return LiteralValue::Integer(num);
    }
    if den.is_zero() {
        // Should not happen, but guard
        return LiteralValue::Rational {
            numerator: num,
            denominator: den,
        };
    }
    let g = gcd_bigint(&num, &den);
    let sn = &num / &g;
    let sd = &den / &g;
    // Normalize sign: denominator always positive
    let (sn, sd) = if sd < BigInt::zero() {
        (-sn, -sd)
    } else {
        (sn, sd)
    };
    if sd.is_one() {
        LiteralValue::Integer(sn)
    } else {
        LiteralValue::Rational {
            numerator: sn,
            denominator: sd,
        }
    }
}

/// GCD for BigInt (always returns positive).
fn gcd_bigint(a: &BigInt, b: &BigInt) -> BigInt {
    let mut a = if *a < BigInt::zero() {
        -a.clone()
    } else {
        a.clone()
    };
    let mut b = if *b < BigInt::zero() {
        -b.clone()
    } else {
        b.clone()
    };
    while !b.is_zero() {
        let t = b.clone();
        b = &a % &b;
        a = t;
    }
    a
}

/// Evaluate rational multiplication: (a/b) * (c/d) = (a*c) / (b*d).
fn eval_arith_rational_mul(
    left: &LiteralValue,
    right: &LiteralValue,
) -> Option<LiteralValue> {
    match (left, right) {
        (LiteralValue::Integer(a), LiteralValue::Integer(b)) => {
            Some(LiteralValue::Integer(a * b))
        }
        _ => {
            let (ln, ld) = to_rational(left)?;
            let (rn, rd) = to_rational(right)?;
            let new_num = ln * rn;
            let new_den = ld * rd;
            Some(simplify_rational(new_num, new_den))
        }
    }
}

/// Evaluate rational division: (a/b) / (c/d) = (a*d) / (b*c).
fn eval_arith_rational_div(
    left: &LiteralValue,
    right: &LiteralValue,
) -> Option<LiteralValue> {
    let (ln, ld) = to_rational(left)?;
    let (rn, rd) = to_rational(right)?;
    if rn.is_zero() {
        return None;
    }
    let new_num = ln * rd;
    let new_den = ld * rn;
    Some(simplify_rational(new_num, new_den))
}

/// Evaluate rational modulo: convert to common denominator, mod numerators.
fn eval_arith_rational_mod(
    left: &LiteralValue,
    right: &LiteralValue,
) -> Option<LiteralValue> {
    let (ln, ld) = to_rational(left)?;
    let (rn, rd) = to_rational(right)?;
    if rn.is_zero() {
        return None;
    }
    // (a/b) % (c/d) = ((a*d) % (c*b)) / (b*d)
    let common_left = ln * rd.clone();
    let common_right = rn * ld.clone();
    let new_num = &common_left % &common_right;
    let new_den = ld * rd;
    Some(simplify_rational(new_num, new_den))
}

/// Integer-only binary operation.
fn int_binop<F>(left: &LiteralValue, right: &LiteralValue, op: F) -> Option<LiteralValue>
where
    F: Fn(BigInt, BigInt) -> BigInt,
{
    match (left, right) {
        (LiteralValue::Integer(a), LiteralValue::Integer(b)) => {
            Some(LiteralValue::Integer(op(a.clone(), b.clone())))
        }
        _ => None,
    }
}

/// Numeric comparison (integers and rationals).
///
/// For rationals, cross-multiply to compare: a/b vs c/d => a*d vs c*b
/// (with sign adjustment for negative denominators).
fn numeric_cmp<F>(left: &LiteralValue, right: &LiteralValue, op: F) -> Option<LiteralValue>
where
    F: Fn(std::cmp::Ordering) -> bool,
{
    match (left, right) {
        (LiteralValue::Integer(a), LiteralValue::Integer(b)) => {
            Some(LiteralValue::Bool(op(a.cmp(b))))
        }
        _ => {
            let (ln, ld) = to_rational(left)?;
            let (rn, rd) = to_rational(right)?;
            // Compare a/b vs c/d by comparing a*d vs c*b
            // (flipping comparison if a denominator is negative)
            let lhs = &ln * &rd;
            let rhs = &rn * &ld;
            // Both denominators should be positive after simplification,
            // but handle sign just in case
            let sign = if (&ld * &rd) < BigInt::zero() {
                // One denominator negative: flip comparison
                rhs.cmp(&lhs)
            } else {
                lhs.cmp(&rhs)
            };
            Some(LiteralValue::Bool(op(sign)))
        }
    }
}

/// Equality comparison that handles all value types.
///
/// For numeric types (Integer and Rational), normalizes to a common representation
/// before comparing. For booleans, compares directly. Strings are not comparable
/// via == in Solidity (matches TS behavior which throws for strings).
fn eval_equality(left: &LiteralValue, right: &LiteralValue, negate: bool) -> Option<LiteralValue> {
    let is_equal = match (left, right) {
        // Bool == Bool
        (LiteralValue::Bool(a), LiteralValue::Bool(b)) => a == b,
        // String comparison not allowed in Solidity
        (LiteralValue::String(_), LiteralValue::String(_)) => return None,
        // Bytes == Bytes
        (LiteralValue::Bytes(a), LiteralValue::Bytes(b)) => a == b,
        // Numeric types: normalize to rational and compare
        _ => {
            if let (Some((ln, ld)), Some((rn, rd))) = (to_rational(left), to_rational(right)) {
                // a/b == c/d iff a*d == c*b
                ln * rd == rn * ld
            } else {
                // Mixed incompatible types
                return None;
            }
        }
    };
    if negate {
        Some(LiteralValue::Bool(!is_equal))
    } else {
        Some(LiteralValue::Bool(is_equal))
    }
}

/// Check if a TypeNode represents a numeric literal type (unbounded precision).
fn is_numeric_literal_type(t: &TypeNode) -> bool {
    matches!(t, TypeNode::IntLiteral(_) | TypeNode::RationalLiteral(_))
}

/// Type-aware conditional evaluation.
fn eval_conditional_typed(c: &Conditional, ctx: &ASTContext, infer: Option<&InferType>) -> Option<LiteralValue> {
    let cond = eval_constant_expr_inner(c.condition, ctx, infer)?;
    match cond {
        LiteralValue::Bool(true) => eval_constant_expr_inner(c.true_expression, ctx, infer),
        LiteralValue::Bool(false) => eval_constant_expr_inner(c.false_expression, ctx, infer),
        _ => None,
    }
}

/// Type-aware IndexAccess evaluation.
///
/// For integer base: convert to big-endian hex representation,
/// extract the byte at the given index.
fn eval_index_access_typed(ia: &IndexAccess, ctx: &ASTContext, infer: Option<&InferType>) -> Option<LiteralValue> {
    let base = eval_constant_expr_inner(ia.base_expression, ctx, infer)?;
    let index = ia
        .index_expression
        .and_then(|idx| eval_constant_expr_inner(idx, ctx, infer))?;

    match (&base, &index) {
        (LiteralValue::Integer(base_val), LiteralValue::Integer(idx_val)) => {
            // Convert base integer to big-endian bytes (unsigned representation)
            let (_sign, bytes_be) = base_val.to_bytes_be();
            let idx_usize: usize = idx_val.try_into().ok()?;
            if idx_usize >= bytes_be.len() {
                // Out of range: byte is zero
                Some(LiteralValue::Integer(BigInt::zero()))
            } else {
                Some(LiteralValue::Integer(BigInt::from(bytes_be[idx_usize])))
            }
        }
        (LiteralValue::Bytes(bytes), LiteralValue::Integer(idx_val)) => {
            let idx_usize: usize = idx_val.try_into().ok()?;
            if idx_usize >= bytes.len() {
                None
            } else {
                Some(LiteralValue::Integer(BigInt::from(bytes[idx_usize])))
            }
        }
        _ => None,
    }
}

/// Cast a LiteralValue from one type to another at compile time.
pub fn cast_to_type(
    val: &LiteralValue,
    _from_t: &TypeNode,
    to_t: &TypeNode,
) -> Option<LiteralValue> {
    match to_t {
        TypeNode::Int(int_type) => {
            let int_val = match val {
                LiteralValue::Integer(n) => n.clone(),
                LiteralValue::Rational {
                    numerator,
                    denominator,
                } => {
                    if denominator.is_zero() {
                        return None;
                    }
                    // Round toward zero
                    numerator / denominator
                }
                _ => return None,
            };
            // Clamp to bit width using mask
            let n_bits = int_type.n_bits as u64;
            if int_type.signed {
                // Signed: value must fit in [-2^(n-1), 2^(n-1)-1]
                let modulus: BigInt = BigInt::one() << n_bits;
                let half: BigInt = BigInt::one() << (n_bits - 1);
                // Wrap into range via modular arithmetic
                let wrapped = ((int_val % &modulus) + &modulus) % &modulus;
                if wrapped >= half {
                    Some(LiteralValue::Integer(wrapped - modulus))
                } else {
                    Some(LiteralValue::Integer(wrapped))
                }
            } else {
                // Unsigned: mask to n_bits
                let mask: BigInt = (BigInt::one() << n_bits) - BigInt::one();
                Some(LiteralValue::Integer(int_val & mask))
            }
        }
        TypeNode::FixedBytes(fb) => {
            let size = fb.size as usize;
            match val {
                LiteralValue::Integer(n) => {
                    // Check if upcasting from smaller FixedBytes (pad with trailing zeros)
                    if let TypeNode::FixedBytes(from_fb) = _from_t {
                        if (from_fb.size as usize) < size {
                            let (_sign, bytes_be) = n.to_bytes_be();
                            // Right-pad with zeros to target size
                            let mut padded = bytes_be;
                            padded.resize(size, 0);
                            return Some(LiteralValue::Bytes(padded));
                        }
                    }
                    // Normal int → FixedBytes: convert to bytes
                    let (_sign, mut bytes_be) = n.to_bytes_be();
                    if bytes_be.len() < size {
                        let mut padded = vec![0u8; size - bytes_be.len()];
                        padded.append(&mut bytes_be);
                        bytes_be = padded;
                    } else if bytes_be.len() > size {
                        bytes_be = bytes_be[bytes_be.len() - size..].to_vec();
                    }
                    Some(LiteralValue::Bytes(bytes_be))
                }
                LiteralValue::String(s) => {
                    // String → FixedBytes: UTF-8 encode, pad or truncate
                    let bytes = s.as_bytes();
                    if bytes.is_empty() {
                        return Some(LiteralValue::Integer(BigInt::zero()));
                    }
                    let mut result_bytes = vec![0u8; size];
                    let copy_len = std::cmp::min(bytes.len(), size);
                    result_bytes[..copy_len].copy_from_slice(&bytes[..copy_len]);
                    let hex_str = result_bytes.iter().map(|b| format!("{:02x}", b)).collect::<String>();
                    let result = BigInt::parse_bytes(hex_str.as_bytes(), 16)
                        .unwrap_or_else(BigInt::zero);
                    Some(LiteralValue::Integer(result))
                }
                LiteralValue::Bytes(b) => {
                    // Bytes → FixedBytes: pad or truncate
                    if b.is_empty() {
                        return Some(LiteralValue::Integer(BigInt::zero()));
                    }
                    let mut result_bytes = vec![0u8; size];
                    let copy_len = std::cmp::min(b.len(), size);
                    result_bytes[..copy_len].copy_from_slice(&b[..copy_len]);
                    let hex_str = result_bytes.iter().map(|b| format!("{:02x}", b)).collect::<String>();
                    let result = BigInt::parse_bytes(hex_str.as_bytes(), 16)
                        .unwrap_or_else(BigInt::zero);
                    Some(LiteralValue::Integer(result))
                }
                _ => None,
            }
        }
        TypeNode::Address(_) => {
            let int_val = match val {
                LiteralValue::Integer(n) => n.clone(),
                _ => return None,
            };
            // Clamp to uint160
            let mask: BigInt = (BigInt::one() << 160u32) - BigInt::one();
            Some(LiteralValue::Integer(int_val & mask))
        }
        TypeNode::StringType(_) => {
            match val {
                LiteralValue::String(_) => Some(val.clone()),
                LiteralValue::Bytes(b) => {
                    // Bytes → String: UTF-8 decode
                    Some(LiteralValue::String(String::from_utf8_lossy(b).to_string()))
                }
                _ => None,
            }
        }
        TypeNode::Bytes(_) => {
            match val {
                LiteralValue::Bytes(_) => Some(val.clone()),
                LiteralValue::String(s) => {
                    // String → Bytes: UTF-8 encode
                    Some(LiteralValue::Bytes(s.as_bytes().to_vec()))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::context::ASTContext;

    fn make_int_literal(ctx: &mut ASTContext, id: NodeId, val: i64) -> NodeId {
        let lit = Literal {
            base: NodeBase::new(id, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: "uint256".to_string(),
                type_identifier: None,
            },
            kind: LiteralKind::Number,
            hex_value: String::new(),
            value: Some(val.to_string()),
            subdenomination: None,
            computed_value: Some(LiteralValue::Integer(BigInt::from(val))),
        };
        ctx.register_or_replace(ASTNode::Literal(lit));
        id
    }

    #[test]
    fn test_literal_eval() {
        let mut ctx = ASTContext::new();
        let id = make_int_literal(&mut ctx, 1, 42);
        let result = eval_constant_expr(id, &ctx);
        assert_eq!(result, Some(LiteralValue::Integer(BigInt::from(42))));
    }

    #[test]
    fn test_binary_add() {
        let mut ctx = ASTContext::new();
        let left = make_int_literal(&mut ctx, 1, 10);
        let right = make_int_literal(&mut ctx, 2, 32);

        let binop = BinaryOperation {
            base: NodeBase::new(3, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: "uint256".to_string(),
                type_identifier: None,
            },
            operator: "+".to_string(),
            left_expression: left,
            right_expression: right,
            user_function: None,
        };
        ctx.register_or_replace(ASTNode::BinaryOperation(binop));

        let result = eval_constant_expr(3, &ctx);
        assert_eq!(result, Some(LiteralValue::Integer(BigInt::from(42))));
    }

    #[test]
    fn test_unary_negate() {
        let mut ctx = ASTContext::new();
        make_int_literal(&mut ctx, 1, 42);

        let unop = UnaryOperation {
            base: NodeBase::new(2, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: "int256".to_string(),
                type_identifier: None,
            },
            prefix: true,
            operator: "-".to_string(),
            sub_expression: 1,
            user_function: None,
        };
        ctx.register_or_replace(ASTNode::UnaryOperation(unop));

        let result = eval_constant_expr(2, &ctx);
        assert_eq!(result, Some(LiteralValue::Integer(BigInt::from(-42))));
    }

    // --- Phase 6a tests ---

    fn make_rational_literal(
        ctx: &mut ASTContext,
        id: NodeId,
        num: i64,
        den: i64,
    ) -> NodeId {
        let lit = Literal {
            base: NodeBase::new(id, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: "rational_const".to_string(),
                type_identifier: None,
            },
            kind: LiteralKind::Number,
            hex_value: String::new(),
            value: Some(format!("{}/{}", num, den)),
            subdenomination: None,
            computed_value: Some(LiteralValue::Rational {
                numerator: BigInt::from(num),
                denominator: BigInt::from(den),
            }),
        };
        ctx.register_or_replace(ASTNode::Literal(lit));
        id
    }

    #[test]
    fn test_rational_add() {
        let mut ctx = ASTContext::new();
        // 1/2 + 1/3 = 5/6
        let left = make_rational_literal(&mut ctx, 1, 1, 2);
        let right = make_rational_literal(&mut ctx, 2, 1, 3);

        let binop = BinaryOperation {
            base: NodeBase::new(3, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: "rational_const".to_string(),
                type_identifier: None,
            },
            operator: "+".to_string(),
            left_expression: left,
            right_expression: right,
            user_function: None,
        };
        ctx.register_or_replace(ASTNode::BinaryOperation(binop));

        let result = eval_constant_expr(3, &ctx).unwrap();
        assert_eq!(
            result,
            LiteralValue::Rational {
                numerator: BigInt::from(5),
                denominator: BigInt::from(6),
            }
        );
    }

    #[test]
    fn test_rational_mul_simplifies_to_integer() {
        let mut ctx = ASTContext::new();
        // 1/2 * 4 = 2 (integer)
        let left = make_rational_literal(&mut ctx, 1, 1, 2);
        let right = make_int_literal(&mut ctx, 2, 4);

        let binop = BinaryOperation {
            base: NodeBase::new(3, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: "rational_const".to_string(),
                type_identifier: None,
            },
            operator: "*".to_string(),
            left_expression: left,
            right_expression: right,
            user_function: None,
        };
        ctx.register_or_replace(ASTNode::BinaryOperation(binop));

        let result = eval_constant_expr(3, &ctx).unwrap();
        assert_eq!(result, LiteralValue::Integer(BigInt::from(2)));
    }

    #[test]
    fn test_rational_division() {
        let mut ctx = ASTContext::new();
        // (1/3) / (2/3) = 1/2
        let left = make_rational_literal(&mut ctx, 1, 1, 3);
        let right = make_rational_literal(&mut ctx, 2, 2, 3);

        let binop = BinaryOperation {
            base: NodeBase::new(3, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: "rational_const".to_string(),
                type_identifier: None,
            },
            operator: "/".to_string(),
            left_expression: left,
            right_expression: right,
            user_function: None,
        };
        ctx.register_or_replace(ASTNode::BinaryOperation(binop));

        let result = eval_constant_expr(3, &ctx).unwrap();
        assert_eq!(
            result,
            LiteralValue::Rational {
                numerator: BigInt::from(1),
                denominator: BigInt::from(2),
            }
        );
    }

    #[test]
    fn test_rational_modulo() {
        let mut ctx = ASTContext::new();
        // (5/2) % (1/1) = (5 % 2) / 2 = 1/2
        let left = make_rational_literal(&mut ctx, 1, 5, 2);
        let right = make_rational_literal(&mut ctx, 2, 1, 1);

        let binop = BinaryOperation {
            base: NodeBase::new(3, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: "rational_const".to_string(),
                type_identifier: None,
            },
            operator: "%".to_string(),
            left_expression: left,
            right_expression: right,
            user_function: None,
        };
        ctx.register_or_replace(ASTNode::BinaryOperation(binop));

        let result = eval_constant_expr(3, &ctx).unwrap();
        assert_eq!(
            result,
            LiteralValue::Rational {
                numerator: BigInt::from(1),
                denominator: BigInt::from(2),
            }
        );
    }

    #[test]
    fn test_cast_to_uint8() {
        let val = LiteralValue::Integer(BigInt::from(256));
        let from_t = TypeNode::Int(IntType {
            n_bits: 256,
            signed: false,
        });
        let to_t = TypeNode::Int(IntType {
            n_bits: 8,
            signed: false,
        });
        let result = cast_to_type(&val, &from_t, &to_t).unwrap();
        // 256 & 0xFF = 0
        assert_eq!(result, LiteralValue::Integer(BigInt::from(0)));
    }

    #[test]
    fn test_cast_to_int8() {
        let val = LiteralValue::Integer(BigInt::from(200));
        let from_t = TypeNode::Int(IntType {
            n_bits: 256,
            signed: false,
        });
        let to_t = TypeNode::Int(IntType {
            n_bits: 8,
            signed: true,
        });
        let result = cast_to_type(&val, &from_t, &to_t).unwrap();
        // 200 in int8 = -56
        assert_eq!(result, LiteralValue::Integer(BigInt::from(-56)));
    }

    #[test]
    fn test_cast_rational_to_int() {
        // 7/2 = 3.5 -> rounds toward zero -> 3
        let val = LiteralValue::Rational {
            numerator: BigInt::from(7),
            denominator: BigInt::from(2),
        };
        let from_t = TypeNode::Int(IntType {
            n_bits: 256,
            signed: false,
        });
        let to_t = TypeNode::Int(IntType {
            n_bits: 256,
            signed: false,
        });
        let result = cast_to_type(&val, &from_t, &to_t).unwrap();
        assert_eq!(result, LiteralValue::Integer(BigInt::from(3)));
    }

    #[test]
    fn test_cast_to_bytes4() {
        let val = LiteralValue::Integer(BigInt::from(0xDEADBEEFu64));
        let from_t = TypeNode::Int(IntType {
            n_bits: 256,
            signed: false,
        });
        let to_t = TypeNode::FixedBytes(FixedBytesType { size: 4 });
        let result = cast_to_type(&val, &from_t, &to_t).unwrap();
        assert_eq!(result, LiteralValue::Bytes(vec![0xDE, 0xAD, 0xBE, 0xEF]));
    }

    #[test]
    fn test_cast_to_address() {
        // Large number gets clamped to 160 bits
        let val = LiteralValue::Integer(BigInt::one() << 200u32);
        let from_t = TypeNode::Int(IntType {
            n_bits: 256,
            signed: false,
        });
        let to_t = TypeNode::Address(AddressType { payable: false });
        let result = cast_to_type(&val, &from_t, &to_t).unwrap();
        assert_eq!(result, LiteralValue::Integer(BigInt::zero()));
    }

    #[test]
    fn test_index_access_eval() {
        let mut ctx = ASTContext::new();
        // Base: 0xAABB (integer = 43707)
        let base = make_int_literal(&mut ctx, 1, 0xAABB);
        let index = make_int_literal(&mut ctx, 2, 0);

        let ia = IndexAccess {
            base: NodeBase::new(3, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: "uint8".to_string(),
                type_identifier: None,
            },
            base_expression: base,
            index_expression: Some(index),
        };
        ctx.register_or_replace(ASTNode::IndexAccess(ia));

        let result = eval_constant_expr(3, &ctx).unwrap();
        // 0xAABB big-endian bytes = [0xAA, 0xBB], index 0 = 0xAA = 170
        assert_eq!(result, LiteralValue::Integer(BigInt::from(0xAA)));
    }

    #[test]
    fn test_index_access_is_constant() {
        let mut ctx = ASTContext::new();
        let base = make_int_literal(&mut ctx, 1, 0xFF);
        let index = make_int_literal(&mut ctx, 2, 0);

        let ia = IndexAccess {
            base: NodeBase::new(3, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: "uint8".to_string(),
                type_identifier: None,
            },
            base_expression: base,
            index_expression: Some(index),
        };
        ctx.register_or_replace(ASTNode::IndexAccess(ia));

        assert!(is_constant(3, &ctx));
    }
}
