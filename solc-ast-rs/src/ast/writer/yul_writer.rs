use super::formatter::SourceFormatter;
use super::SrcDesc;
use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::*;

// ─── Helper: write a Yul child node ─────────────────────────────────────────

fn yul_child(ctx: &ASTContext, id: NodeId) -> String {
    match ctx.locate(id) {
        Some(node) => {
            let desc =
                super::solidity_writer::write_node_inner(node, id, ctx, &super::SpacelessFormatter, "");
            desc.to_plain_string()
        }
        None => format!("/* missing {id} */"),
    }
}

fn yul_children_join(ctx: &ASTContext, ids: &[NodeId], sep: &str) -> String {
    ids.iter()
        .map(|id| yul_child(ctx, *id))
        .collect::<Vec<_>>()
        .join(sep)
}

// ─── Yul Node Writers ───────────────────────────────────────────────────────

/// Write a Yul block: `{ stmt1 stmt2 ... }`
pub fn write_yul_block(
    n: &YulBlock,
    ctx: &ASTContext,
    fmt: &dyn SourceFormatter,
) -> SrcDesc {
    if n.statements.is_empty() {
        return SrcDesc::Text("{ }".to_string());
    }
    let wrap = fmt.render_wrap();
    let indent = fmt.render_indent();
    // We need increased indent for children - approximate with extra spaces
    let child_indent = format!("{}    ", indent);

    let stmts: Vec<String> = n
        .statements
        .iter()
        .map(|id| format!("{}{}", child_indent, yul_child(ctx, *id)))
        .collect();

    SrcDesc::Text(format!(
        "{{{wrap}{}{wrap}{indent}}}",
        stmts.join(&wrap),
    ))
}

/// Write a Yul literal: number, string, bool, or hex value.
pub fn write_yul_literal(n: &YulLiteral) -> SrcDesc {
    let val = if let Some(ref v) = n.value {
        match n.kind.as_str() {
            "string" => format!("\"{}\"", v),
            _ => v.clone(),
        }
    } else if let Some(ref hex) = n.hex_value {
        format!("hex\"{}\"", hex)
    } else {
        "0".to_string()
    };

    // Append type annotation if present and not default
    let text = match &n.yul_type {
        Some(t) if !t.is_empty() && t != "bool" && t != "u256" => {
            format!("{}:{}", val, t)
        }
        _ => val,
    };

    SrcDesc::Text(text)
}

/// Write a Yul typed name: `name` or `name:type`.
pub fn write_yul_typed_name(n: &YulTypedName) -> SrcDesc {
    let text = match &n.yul_type {
        Some(t) if !t.is_empty() => format!("{}:{}", n.name, t),
        _ => n.name.clone(),
    };
    SrcDesc::Text(text)
}

/// Write a Yul function call: `name(arg1, arg2, ...)`.
pub fn write_yul_function_call(n: &YulFunctionCall, ctx: &ASTContext) -> SrcDesc {
    let name = yul_child(ctx, n.function_name);
    let args = yul_children_join(ctx, &n.arguments, ", ");
    SrcDesc::Text(format!("{}({})", name, args))
}

/// Write a Yul variable declaration: `let x := val` or `let x, y := val`.
pub fn write_yul_variable_declaration(
    n: &YulVariableDeclaration,
    ctx: &ASTContext,
) -> SrcDesc {
    let vars = yul_children_join(ctx, &n.variables, ", ");
    let text = match n.value {
        Some(val_id) => format!("let {} := {}", vars, yul_child(ctx, val_id)),
        None => format!("let {}", vars),
    };
    SrcDesc::Text(text)
}

/// Write a Yul expression statement.
pub fn write_yul_expression_statement(
    n: &YulExpressionStatement,
    ctx: &ASTContext,
) -> SrcDesc {
    SrcDesc::Text(yul_child(ctx, n.expression))
}

/// Write a Yul assignment: `x := val` or `x, y := val`.
pub fn write_yul_assignment(n: &YulAssignment, ctx: &ASTContext) -> SrcDesc {
    let vars = yul_children_join(ctx, &n.variable_names, ", ");
    SrcDesc::Text(format!("{} := {}", vars, yul_child(ctx, n.value)))
}

/// Write a Yul if: `if cond { ... }`.
pub fn write_yul_if(
    n: &YulIf,
    ctx: &ASTContext,
    fmt: &dyn SourceFormatter,
) -> SrcDesc {
    let cond = yul_child(ctx, n.condition);
    let body = match ctx.locate(n.body) {
        Some(ASTNode::YulBlock(blk)) => write_yul_block(blk, ctx, fmt).to_plain_string(),
        _ => yul_child(ctx, n.body),
    };
    SrcDesc::Text(format!("if {} {}", cond, body))
}

/// Write a Yul case: `case <val> { ... }` or `default { ... }`.
pub fn write_yul_case(
    n: &YulCase,
    ctx: &ASTContext,
    fmt: &dyn SourceFormatter,
) -> SrcDesc {
    let body = match ctx.locate(n.body) {
        Some(ASTNode::YulBlock(blk)) => write_yul_block(blk, ctx, fmt).to_plain_string(),
        _ => yul_child(ctx, n.body),
    };
    let text = match &n.value {
        YulCaseValue::Default => format!("default {}", body),
        YulCaseValue::Node(id) => format!("case {} {}", yul_child(ctx, *id), body),
    };
    SrcDesc::Text(text)
}

/// Write a Yul switch: `switch expr case ... default ...`.
pub fn write_yul_switch(
    n: &YulSwitch,
    ctx: &ASTContext,
    fmt: &dyn SourceFormatter,
) -> SrcDesc {
    let wrap = fmt.render_wrap();
    let expr = yul_child(ctx, n.expression);
    let cases: Vec<String> = n
        .cases
        .iter()
        .map(|id| match ctx.locate(*id) {
            Some(ASTNode::YulCase(c)) => write_yul_case(c, ctx, fmt).to_plain_string(),
            _ => yul_child(ctx, *id),
        })
        .collect();
    SrcDesc::Text(format!("switch {}{}{}", expr, wrap, cases.join(&wrap)))
}

/// Write a Yul for loop: `for { pre } cond { post } { body }`.
pub fn write_yul_for_loop(
    n: &YulForLoop,
    ctx: &ASTContext,
    fmt: &dyn SourceFormatter,
) -> SrcDesc {
    let pre = match ctx.locate(n.pre) {
        Some(ASTNode::YulBlock(blk)) => write_yul_block(blk, ctx, fmt).to_plain_string(),
        _ => yul_child(ctx, n.pre),
    };
    let cond = yul_child(ctx, n.condition);
    let post = match ctx.locate(n.post) {
        Some(ASTNode::YulBlock(blk)) => write_yul_block(blk, ctx, fmt).to_plain_string(),
        _ => yul_child(ctx, n.post),
    };
    let body = match ctx.locate(n.body) {
        Some(ASTNode::YulBlock(blk)) => write_yul_block(blk, ctx, fmt).to_plain_string(),
        _ => yul_child(ctx, n.body),
    };
    SrcDesc::Text(format!("for {} {} {} {}", pre, cond, post, body))
}

/// Write a Yul function definition: `function name(params) -> rets { body }`.
pub fn write_yul_function_definition(
    n: &YulFunctionDefinition,
    ctx: &ASTContext,
    fmt: &dyn SourceFormatter,
) -> SrcDesc {
    let params = yul_children_join(ctx, &n.parameters, ", ");
    let body = match ctx.locate(n.body) {
        Some(ASTNode::YulBlock(blk)) => write_yul_block(blk, ctx, fmt).to_plain_string(),
        _ => yul_child(ctx, n.body),
    };

    let text = if n.return_variables.is_empty() {
        format!("function {}({}) {}", n.name, params, body)
    } else {
        let rets = yul_children_join(ctx, &n.return_variables, ", ");
        format!("function {}({}) -> {} {}", n.name, params, rets, body)
    };
    SrcDesc::Text(text)
}
