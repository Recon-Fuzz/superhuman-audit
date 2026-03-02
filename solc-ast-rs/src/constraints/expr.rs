use num_bigint::BigInt;

use crate::ast::context::ASTContext;
use crate::ast::node_id::{NodeId, BUILTIN_ID};
use crate::ast::nodes::ASTNode;
use crate::ast::constants::*;
use crate::types::infer::InferType;
use crate::types::TypeNode;
use super::types::*;

/// Convert an AST expression to a constraint expression.
/// This is the core of symbolic reasoning: we try to produce real
/// narrowable expressions instead of havocing everything.
pub fn ast_expr_to_constraint(expr_id: NodeId, ctx: &ASTContext) -> ConstraintExpr {
    let node = match ctx.locate(expr_id) {
        Some(n) => n,
        None => return ConstraintExpr::Havoc(format!("missing node {expr_id}")),
    };

    match node {
        ASTNode::Literal(lit) => {
            match lit.kind {
                LiteralKind::Bool => {
                    let val = lit.value.as_deref() == Some("true");
                    ConstraintExpr::BoolLit(val)
                }
                LiteralKind::Number => {
                    if let Some(ref v) = lit.value {
                        // Fast path: try i128 first (covers 99% of cases)
                        if let Ok(n) = v.parse::<i128>() {
                            return ConstraintExpr::IntLit(n);
                        }
                        // Try hex
                        if v.starts_with("0x") || v.starts_with("0X") {
                            if let Ok(n) = i128::from_str_radix(&v[2..], 16) {
                                return ConstraintExpr::IntLit(n);
                            }
                            // Large hex: try BigInt to distinguish too-large from unparseable
                            if BigInt::parse_bytes(v[2..].as_bytes(), 16).is_some() {
                                return ConstraintExpr::Havoc(format!("large literal {}", v));
                            }
                        }
                        // Large decimal: try BigInt
                        if let Ok(_big) = v.parse::<BigInt>() {
                            return ConstraintExpr::Havoc(format!("large literal {}", v));
                        }
                    }
                    // Try hex_value field
                    if !lit.hex_value.is_empty() {
                        if let Ok(n) = i128::from_str_radix(&lit.hex_value, 16) {
                            return ConstraintExpr::IntLit(n);
                        }
                        // Large hex_value: try BigInt
                        if BigInt::parse_bytes(lit.hex_value.as_bytes(), 16).is_some() {
                            let display = lit.value.as_deref().unwrap_or(&lit.hex_value);
                            return ConstraintExpr::Havoc(format!("large literal {}", display));
                        }
                    }
                    ConstraintExpr::Havoc("unparseable number literal".into())
                }
                _ => ConstraintExpr::Havoc(format!("string/hex literal")),
            }
        }

        ASTNode::Identifier(ident) => {
            if ident.referenced_declaration == BUILTIN_ID {
                return ConstraintExpr::Havoc(format!("builtin {}", ident.name));
            }
            // Resolve what this identifier points to
            match ctx.locate(ident.referenced_declaration) {
                Some(ASTNode::VariableDeclaration(vd)) => {
                    // Resolve constant/immutable variables to their literal values
                    if (vd.constant || vd.mutability == crate::ast::constants::Mutability::Immutable) && vd.value.is_some() {
                        if let Some(val) = crate::types::eval_const::eval_constant_expr(vd.value.unwrap(), ctx) {
                            match val {
                                crate::ast::nodes::LiteralValue::Integer(n) => {
                                    if let Ok(v) = i128::try_from(&n) {
                                        return ConstraintExpr::IntLit(v);
                                    }
                                }
                                crate::ast::nodes::LiteralValue::Bool(b) => {
                                    return ConstraintExpr::BoolLit(b);
                                }
                                _ => {}
                            }
                        }
                    }
                    if vd.state_variable {
                        ConstraintExpr::Var(VarRef::StateVar(ident.referenced_declaration))
                    } else {
                        ConstraintExpr::Var(VarRef::Local(ident.referenced_declaration))
                    }
                }
                _ => ConstraintExpr::Var(VarRef::Local(ident.referenced_declaration)),
            }
        }

        ASTNode::BinaryOperation(bin_op) => {
            let left = ast_expr_to_constraint(bin_op.left_expression, ctx);
            let right = ast_expr_to_constraint(bin_op.right_expression, ctx);

            if let Some(op) = parse_bin_op(&bin_op.operator) {
                ConstraintExpr::BinOp {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                }
            } else {
                ConstraintExpr::Havoc(format!("unknown op {}", bin_op.operator))
            }
        }

        ASTNode::UnaryOperation(un_op) => {
            let operand = ast_expr_to_constraint(un_op.sub_expression, ctx);
            match un_op.operator.as_str() {
                "!" => ConstraintExpr::UnOp {
                    op: UnOpKind::Not,
                    operand: Box::new(operand),
                },
                "-" if un_op.prefix => ConstraintExpr::UnOp {
                    op: UnOpKind::Neg,
                    operand: Box::new(operand),
                },
                "~" => ConstraintExpr::UnOp {
                    op: UnOpKind::BitNot,
                    operand: Box::new(operand),
                },
                // ++x (prefix): value is x+1; x++ (postfix): value is original x
                "++" if un_op.prefix => ConstraintExpr::BinOp {
                    op: BinOpKind::Add,
                    left: Box::new(operand),
                    right: Box::new(ConstraintExpr::IntLit(1)),
                },
                "++" => operand, // postfix: expression evaluates to pre-increment value
                "--" if un_op.prefix => ConstraintExpr::BinOp {
                    op: BinOpKind::Sub,
                    left: Box::new(operand),
                    right: Box::new(ConstraintExpr::IntLit(1)),
                },
                "--" => operand, // postfix: expression evaluates to pre-decrement value
                _ => ConstraintExpr::Havoc(format!("side-effect op {}", un_op.operator)),
            }
        }

        ASTNode::FunctionCall(fc) => {
            match fc.kind {
                FunctionCallKind::TypeConversion => {
                    // Type casts are pass-through for constraint purposes
                    if !fc.arguments.is_empty() {
                        ast_expr_to_constraint(fc.arguments[0], ctx)
                    } else {
                        ConstraintExpr::Havoc("empty type conversion".into())
                    }
                }
                FunctionCallKind::FunctionCall => {
                    // For internal calls, return a ReturnValue ref instead of pure Havoc.
                    // This lets the inliner/feasibility checker track it symbolically.
                    if let Some(_callee_id) = resolve_internal_callee(fc.expression, ctx) {
                        ConstraintExpr::Var(VarRef::ReturnValue(expr_id))
                    } else {
                        ConstraintExpr::Havoc("external/builtin call".into())
                    }
                }
                FunctionCallKind::StructConstructorCall => {
                    ConstraintExpr::Havoc("struct constructor".into())
                }
            }
        }

        ASTNode::MemberAccess(ma) => {
            // Check for well-known builtin members (msg.sender, msg.value, block.timestamp, etc.)
            // These get stable VarRef::Builtin identities so they're consistent across use sites.
            if let Some(builtin_name) = classify_builtin_member(ma, ctx) {
                return ConstraintExpr::Var(VarRef::Builtin(builtin_name));
            }

            // Use the field's declaration NodeId for deterministic identity.
            // This ensures `u.age` at different source locations produces the same VarRef,
            // enabling cross-branch narrowing in the feasibility checker.
            if ma.referenced_declaration > 0 {
                ConstraintExpr::Var(VarRef::StorageSlot(ma.referenced_declaration))
            } else {
                // Builtin member (e.g., .length, .balance) — keep as expr_id
                ConstraintExpr::Var(VarRef::StorageSlot(expr_id))
            }
        }

        ASTNode::IndexAccess(_) => {
            ConstraintExpr::Var(VarRef::StorageSlot(expr_id))
        }

        ASTNode::Conditional(_) => {
            // Ternary: can't easily represent, havoc
            ConstraintExpr::Havoc("ternary expression".into())
        }

        ASTNode::TupleExpression(tuple) => {
            // Single-element tuple is just a grouping
            if tuple.components.len() == 1 {
                if let Some(comp_id) = tuple.components[0] {
                    return ast_expr_to_constraint(comp_id, ctx);
                }
            }
            ConstraintExpr::Havoc("tuple expression".into())
        }

        ASTNode::Assignment(assign) => {
            // The value of an assignment expression is the RHS
            ast_expr_to_constraint(assign.right_hand_side, ctx)
        }

        ASTNode::FunctionCallOptions(fco) => {
            // {value: ..., gas: ...} wrapper, delegate to inner expression
            ast_expr_to_constraint(fco.expression, ctx)
        }

        _ => ConstraintExpr::Havoc(format!("unsupported expr kind")),
    }
}

/// Resolve a call expression to an internal callee FunctionDefinition NodeId.
/// Returns None for external calls, builtins, and unresolvable references.
pub fn resolve_internal_callee(call_expr_id: NodeId, ctx: &ASTContext) -> Option<NodeId> {
    let node = ctx.locate(call_expr_id)?;

    // Unwrap FunctionCallOptions wrapper
    let inner_id = match node {
        ASTNode::FunctionCallOptions(fco) => fco.expression,
        _ => call_expr_id,
    };

    let inner = ctx.locate(inner_id)?;

    let ref_decl = match inner {
        ASTNode::Identifier(ident) => {
            if ident.referenced_declaration == BUILTIN_ID {
                return None;
            }
            ident.referenced_declaration
        }
        ASTNode::MemberAccess(ma) => {
            if ma.referenced_declaration == BUILTIN_ID {
                return None;
            }
            ma.referenced_declaration
        }
        _ => return None,
    };

    // Check that the referenced declaration is a FunctionDefinition
    let target = ctx.locate(ref_decl)?;
    match target {
        ASTNode::FunctionDefinition(func) => {
            // Skip external functions
            match func.visibility {
                FunctionVisibility::External => None,
                _ => {
                    // Must have a body (implemented)
                    if func.body.is_some() {
                        Some(ref_decl)
                    } else {
                        None
                    }
                }
            }
        }
        _ => None,
    }
}

fn parse_bin_op(op: &str) -> Option<BinOpKind> {
    Some(match op {
        "==" => BinOpKind::Eq,
        "!=" => BinOpKind::NotEq,
        "<" => BinOpKind::Lt,
        ">" => BinOpKind::Gt,
        "<=" => BinOpKind::LtEq,
        ">=" => BinOpKind::GtEq,
        "&&" => BinOpKind::And,
        "||" => BinOpKind::Or,
        "+" => BinOpKind::Add,
        "-" => BinOpKind::Sub,
        "*" => BinOpKind::Mul,
        "/" => BinOpKind::Div,
        "%" => BinOpKind::Mod,
        "&" => BinOpKind::BitAnd,
        "|" => BinOpKind::BitOr,
        "^" => BinOpKind::BitXor,
        "<<" => BinOpKind::Shl,
        ">>" => BinOpKind::Shr,
        "**" => BinOpKind::Exp,
        _ => return None,
    })
}

/// Resolve a call expression to a callee FunctionDefinition NodeId.
///
/// First tries internal resolution (same as `resolve_internal_callee`).
/// If `include_external` is true and that fails, attempts external resolution:
///   - Gets the call expression's receiver type via InferType
///   - Extracts the ContractDefinition from the type
///   - Resolves the function by name within that contract
///
/// Returns `Some((func_id, is_external))` or `None`.
pub fn resolve_callee(
    call_expr_id: NodeId,
    ctx: &ASTContext,
    include_external: bool,
    infer: Option<&InferType>,
) -> Option<(NodeId, bool)> {
    // Try internal first
    if let Some(id) = resolve_internal_callee(call_expr_id, ctx) {
        return Some((id, false));
    }

    if !include_external {
        return None;
    }

    let infer = infer?;

    // Get the actual call expression (unwrap FunctionCallOptions)
    let inner_id = match ctx.locate(call_expr_id) {
        Some(ASTNode::FunctionCallOptions(fco)) => fco.expression,
        _ => call_expr_id,
    };

    // Must be a MemberAccess (receiver.method())
    let (receiver_id, member_name) = match ctx.locate(inner_id) {
        Some(ASTNode::MemberAccess(ma)) => (ma.expression, ma.member_name.clone()),
        _ => return None,
    };

    // Infer the type of the receiver
    let receiver_type = infer.type_of(receiver_id)?;

    // Extract ContractDefinition NodeId from the type
    let contract_id = match &receiver_type {
        TypeNode::UserDefined(ud) => ud.definition,
        _ => return None,
    };

    // Verify it's a ContractDefinition
    let contract = match ctx.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return None,
    };

    // Find the function by name in the contract (including linearized bases)
    for &child_id in &contract.linearized_base_contracts {
        let base = match ctx.locate(child_id) {
            Some(ASTNode::ContractDefinition(c)) => c,
            _ => continue,
        };
        for &member_id in &base.children {
            if let Some(ASTNode::FunctionDefinition(f)) = ctx.locate(member_id) {
                if f.name == member_name && f.body.is_some() {
                    return Some((member_id, true));
                }
            }
        }
    }

    None
}

/// Classify a MemberAccess as a well-known builtin (msg.sender, block.timestamp, etc.).
/// Returns a stable name string like "msg.sender" if recognized.
fn classify_builtin_member(ma: &crate::ast::nodes::MemberAccess, ctx: &ASTContext) -> Option<String> {
    // The receiver must be a builtin identifier (msg, block, tx)
    let receiver = ctx.locate(ma.expression)?;
    let receiver_name = match receiver {
        ASTNode::Identifier(ident) if ident.referenced_declaration == BUILTIN_ID => {
            &ident.name
        }
        _ => return None,
    };

    let full_name = format!("{}.{}", receiver_name, ma.member_name);

    // Only classify well-known builtins
    match full_name.as_str() {
        "msg.sender" | "msg.value" | "msg.data" | "msg.sig" |
        "block.timestamp" | "block.number" | "block.coinbase" |
        "block.gaslimit" | "block.basefee" | "block.chainid" | "block.prevrandao" |
        "block.difficulty" | "block.blobbasefee" |
        "tx.origin" | "tx.gasprice" => Some(full_name),
        _ => None,
    }
}
