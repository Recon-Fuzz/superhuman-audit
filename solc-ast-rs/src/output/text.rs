use crate::analysis::FunctionAnalysis;
use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::ASTNode;
use crate::ast::writer::{SpacelessFormatter, write_node_inner};
use crate::constraints::{Constraint, ConstraintExpr, VarRef, ArithCheck};
use crate::paths::{Path, PathExit};
use std::fmt::Write;

/// Format analysis results as human-readable text.
pub fn format_analysis_text(results: &[FunctionAnalysis]) -> String {
    let mut out = String::new();

    for analysis in results {
        let qualified_name = if let Some(ref contract) = analysis.contract_name {
            format!("{}.{}", contract, analysis.function_name)
        } else {
            analysis.function_name.clone()
        };

        writeln!(out, "=== {} ===", qualified_name).unwrap();
        writeln!(out).unwrap();

        // Path counts
        writeln!(out, "  Intra-procedural paths: {}", analysis.intra_paths).unwrap();

        if analysis.inter_paths != analysis.intra_paths {
            writeln!(out, "  Inter-procedural paths: {} (after inlining)", analysis.inter_paths).unwrap();
            let expansion = if analysis.intra_paths > 0 {
                format!("{:.1}x", analysis.inter_paths as f64 / analysis.intra_paths as f64)
            } else {
                "N/A".into()
            };
            writeln!(out, "  Expansion factor: {}", expansion).unwrap();
        }

        if analysis.infeasible_paths > 0 {
            writeln!(out, "  Infeasible paths: {} (filtered)", analysis.infeasible_paths).unwrap();
        }

        writeln!(out, "  Feasible paths: {}", analysis.feasible_paths).unwrap();
        writeln!(out, "    Return: {}", analysis.return_paths).unwrap();
        writeln!(out, "    Revert: {}", analysis.revert_paths).unwrap();

        // Inlined callees
        if !analysis.inlined_callees.is_empty() {
            writeln!(out).unwrap();
            writeln!(out, "  Inlined callees:").unwrap();
            for (name, paths) in &analysis.inlined_callees {
                writeln!(out, "    {} ({} paths)", name, paths).unwrap();
            }
        }

        // Detailed paths
        writeln!(out).unwrap();
        writeln!(out, "  Paths:").unwrap();

        let feasible_paths: Vec<&Path> = analysis.paths.iter().filter(|p| p.feasible).collect();
        let infeasible_paths: Vec<&Path> = analysis.paths.iter().filter(|p| !p.feasible).collect();

        for (i, path) in feasible_paths.iter().enumerate() {
            write_path_summary(&mut out, i + 1, path, true);
        }

        if !infeasible_paths.is_empty() {
            writeln!(out).unwrap();
            writeln!(out, "  Infeasible paths (pruned):").unwrap();
            for (i, path) in infeasible_paths.iter().enumerate() {
                write_path_summary(&mut out, i + 1, path, false);
            }
        }

        writeln!(out).unwrap();
    }

    out
}

/// Format analysis results with detailed path statements.
/// Each path's constraints are rendered as Solidity-like statements
/// (branch conditions become require(), assignments shown as-is, etc.)
pub fn format_path_statements(analysis: &FunctionAnalysis, ctx: &ASTContext) -> String {
    let mut out = String::new();

    let qualified_name = if let Some(ref contract) = analysis.contract_name {
        format!("{}.{}", contract, analysis.function_name)
    } else {
        analysis.function_name.clone()
    };

    writeln!(out, "=== {} ===", qualified_name).unwrap();

    for (i, path) in analysis.paths.iter().enumerate() {
        let exit_str = match path.exit {
            PathExit::Return => "RETURN",
            PathExit::Revert => "REVERT",
            PathExit::Truncated => "TRUNCATED",
        };
        let feasibility = if path.feasible { "" } else { " [INFEASIBLE]" };
        writeln!(out).unwrap();
        writeln!(out, "  Path #{} ({}{}):", i + 1, exit_str, feasibility).unwrap();

        if !path.inlined_calls.is_empty() {
            let names: Vec<&str> = path.inlined_calls.iter().map(|ic| ic.callee_name.as_str()).collect();
            writeln!(out, "    [inlined: {}]", names.join(", ")).unwrap();
        }

        let stmts = render_path_statements(path, ctx);
        for stmt in &stmts {
            writeln!(out, "    {}", stmt).unwrap();
        }
    }

    out
}

/// Render a single path's constraints as human-readable Solidity-like statements.
pub fn render_path_statements(path: &Path, ctx: &ASTContext) -> Vec<String> {
    let mut stmts = Vec::new();

    for constraint in &path.constraints {
        match constraint {
            Constraint::Assert { expr, source } => {
                let expr_str = if let Some(id) = source {
                    render_ast_expr(*id, ctx)
                } else {
                    render_constraint_expr(expr, ctx)
                };
                stmts.push(format!("require({});", expr_str));
            }
            Constraint::AssertNot { expr, source } => {
                let expr_str = if let Some(id) = source {
                    render_ast_expr(*id, ctx)
                } else {
                    render_constraint_expr(expr, ctx)
                };
                stmts.push(format!("require(!({}));", expr_str));
            }
            Constraint::Assign { target, value, .. } => {
                let target_str = render_var_ref(target, ctx);
                let value_str = render_constraint_expr(value, ctx);
                stmts.push(format!("{} = {};", target_str, value_str));
            }
            Constraint::InternalCall { callee_function_id, arguments, .. } => {
                let name = resolve_function_name(*callee_function_id, ctx);
                let args: Vec<String> = arguments.iter()
                    .map(|a| render_constraint_expr(a, ctx))
                    .collect();
                stmts.push(format!("/* pending call */ {}({});", name, args.join(", ")));
            }
            Constraint::Havoc { target, reason, .. } => {
                if let Some(t) = target {
                    let target_str = render_var_ref(t, ctx);
                    stmts.push(format!("{} = /* havoc: {} */;", target_str, reason));
                } else {
                    stmts.push(format!("/* havoc: {} */", reason));
                }
            }
            Constraint::CheckedArith { check, bound, .. } => {
                let check_str = match check {
                    ArithCheck::Overflow => "overflow",
                    ArithCheck::Underflow => "underflow",
                    ArithCheck::DivByZero => "div-by-zero",
                    ArithCheck::ExpOverflow => "exp-overflow",
                    ArithCheck::DowncastTruncation => "downcast",
                    ArithCheck::DivisionTruncation => "division-precision-loss",
                    ArithCheck::RightShiftTruncation => "right-shift-precision-loss",
                    ArithCheck::MulAfterDiv => "mul-after-div-precision-loss",
                    ArithCheck::UncheckedReturn => "unchecked-return",
                };
                let bound_str = render_constraint_expr(bound, ctx);
                stmts.push(format!("/* checked {}: require({}) */", check_str, bound_str));
            }
            Constraint::ExternalCall { call_kind, call_node, .. } => {
                let call_str = render_ast_node(*call_node, ctx);
                stmts.push(format!("/* external {} */ {}", call_kind, call_str));
            }
            Constraint::Stmt(id) => {
                let stmt_str = render_ast_node(*id, ctx);
                stmts.push(stmt_str);
            }
        }
    }

    stmts
}

/// Render a ConstraintExpr as a Solidity-like expression string.
pub fn render_constraint_expr(expr: &ConstraintExpr, ctx: &ASTContext) -> String {
    match expr {
        ConstraintExpr::BoolLit(true) => "true".to_string(),
        ConstraintExpr::BoolLit(false) => "false".to_string(),
        ConstraintExpr::IntLit(v) => v.to_string(),
        ConstraintExpr::Var(var_ref) => render_var_ref(var_ref, ctx),
        ConstraintExpr::BinOp { op, left, right } => {
            let left_str = render_constraint_expr(left, ctx);
            let right_str = render_constraint_expr(right, ctx);
            format!("({} {} {})", left_str, op, right_str)
        }
        ConstraintExpr::UnOp { op, operand } => {
            let operand_str = render_constraint_expr(operand, ctx);
            format!("{}({})", op, operand_str)
        }
        ConstraintExpr::Havoc(reason) => format!("/* {} */", reason),
    }
}

/// Render a VarRef as a human-readable name.
pub fn render_var_ref(var_ref: &VarRef, ctx: &ASTContext) -> String {
    match var_ref {
        VarRef::Parameter(func_id, idx) => {
            // Try to resolve the parameter name from the function's parameter list
            if let Some(ASTNode::FunctionDefinition(func)) = ctx.locate(*func_id) {
                if let Some(ASTNode::ParameterList(params)) = ctx.locate(func.parameters) {
                    if let Some(&param_id) = params.parameters.get(*idx) {
                        if let Some(ASTNode::VariableDeclaration(vd)) = ctx.locate(param_id) {
                            return vd.name.clone();
                        }
                    }
                }
            }
            format!("param({}, {})", func_id, idx)
        }
        VarRef::Local(id) => {
            if let Some(ASTNode::VariableDeclaration(vd)) = ctx.locate(*id) {
                vd.name.clone()
            } else {
                format!("local({})", id)
            }
        }
        VarRef::StateVar(id) => {
            if let Some(ASTNode::VariableDeclaration(vd)) = ctx.locate(*id) {
                vd.name.clone()
            } else {
                format!("state({})", id)
            }
        }
        VarRef::StorageSlot(id) => {
            // Render the AST expression directly
            render_ast_expr(*id, ctx)
        }
        VarRef::ReturnValue(id) => {
            // Render the function call expression
            format!("ret({})", render_ast_expr(*id, ctx))
        }
        VarRef::Temp(id) => {
            // Render the expression this temp is for
            render_ast_expr(*id, ctx)
        }
        VarRef::Builtin(name) => name.clone(),
    }
}

/// Render an AST node as source text using the writer.
fn render_ast_expr(id: NodeId, ctx: &ASTContext) -> String {
    match ctx.locate(id) {
        Some(node) => {
            let desc = write_node_inner(node, id, ctx, &SpacelessFormatter, "0.8.20");
            desc.to_plain_string()
        }
        None => format!("/* ? #{} */", id),
    }
}

/// Render an AST statement node as source text.
fn render_ast_node(id: NodeId, ctx: &ASTContext) -> String {
    match ctx.locate(id) {
        Some(node) => {
            let desc = write_node_inner(node, id, ctx, &SpacelessFormatter, "0.8.20");
            let text = desc.to_plain_string();
            // Trim trailing whitespace/newlines for single-line display
            text.trim().to_string()
        }
        None => format!("/* unknown stmt #{} */", id),
    }
}

/// Resolve a function NodeId to its name.
fn resolve_function_name(func_id: NodeId, ctx: &ASTContext) -> String {
    match ctx.locate(func_id) {
        Some(ASTNode::FunctionDefinition(f)) => {
            if f.name.is_empty() {
                "constructor".to_string()
            } else {
                f.name.clone()
            }
        }
        _ => format!("fn#{}", func_id),
    }
}

fn write_path_summary(out: &mut String, index: usize, path: &Path, feasible: bool) {
    let exit_str = match path.exit {
        PathExit::Return => "RETURN",
        PathExit::Revert => "REVERT",
        PathExit::Truncated => "TRUNCATED",
    };

    let constraints_count = path.constraints.len();
    let internal_calls = path.pending_internal_calls();

    write!(out, "    #{}: {} | {} constraints", index, exit_str, constraints_count).unwrap();

    if internal_calls > 0 {
        write!(out, " | {} pending calls", internal_calls).unwrap();
    }

    if !path.inlined_calls.is_empty() {
        write!(out, " | inlined: ").unwrap();
        for (i, ic) in path.inlined_calls.iter().enumerate() {
            if i > 0 { write!(out, ", ").unwrap(); }
            write!(out, "{}", ic.callee_name).unwrap();
        }
    }

    if !feasible {
        write!(out, " [INFEASIBLE]").unwrap();
    }

    writeln!(out).unwrap();
}
