use super::formatter::SourceFormatter;
use super::SrcDesc;
use crate::ast::constants::*;
use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::*;

use semver::{Version, VersionReq};

/// Parse a version string into a semver::Version, returning None if parsing fails.
fn parse_version(version: &str) -> Option<Version> {
    // Strip leading 'v' or '^' or '~' and any surrounding whitespace
    let cleaned = version.trim().trim_start_matches(|c| c == 'v' || c == '^' || c == '~');
    Version::parse(cleaned).ok()
}

/// Check if version >= the given major.minor.patch.
fn version_gte(version: &str, major: u64, minor: u64, patch: u64) -> bool {
    match parse_version(version) {
        Some(v) => {
            let req_str = format!(">={major}.{minor}.{patch}");
            match VersionReq::parse(&req_str) {
                Ok(req) => req.matches(&v),
                Err(_) => false,
            }
        }
        None => {
            // If we can't parse the version, default to modern behavior
            true
        }
    }
}

/// Write a node's inner content as a SrcDesc.
///
/// This is the main dispatch function that handles all 77 node types.
/// Mirrors the 100+ node writers in the TypeScript ast_mapping.ts.
pub fn write_node_inner(
    node: &ASTNode,
    _node_id: NodeId,
    ctx: &ASTContext,
    fmt: &dyn SourceFormatter,
    version: &str,
) -> SrcDesc {
    match node {
        ASTNode::SourceUnit(n) => write_source_unit(n, ctx, fmt, version),
        ASTNode::PragmaDirective(n) => write_pragma(n),
        ASTNode::ImportDirective(n) => write_import(n, ctx, version),
        ASTNode::ContractDefinition(n) => write_contract(n, ctx, fmt, version),
        ASTNode::FunctionDefinition(n) => write_function(n, ctx, fmt, version),
        ASTNode::VariableDeclaration(n) => write_variable_declaration(n, ctx, version),
        ASTNode::ModifierDefinition(n) => write_modifier_def(n, ctx, fmt, version),
        ASTNode::StructDefinition(n) => write_struct_def(n, ctx, fmt, version),
        ASTNode::EnumDefinition(n) => write_enum_def(n, ctx, fmt, version),
        ASTNode::EnumValue(n) => SrcDesc::Text(n.name.clone()),
        ASTNode::ErrorDefinition(n) => write_error_def(n, ctx, version),
        ASTNode::EventDefinition(n) => write_event_def(n, ctx, version),
        ASTNode::UserDefinedValueTypeDefinition(n) => write_udvt_def(n, ctx, version),
        ASTNode::ParameterList(n) => write_parameter_list(n, ctx, version),
        ASTNode::StructuredDocumentation(n) => write_structured_doc(n),
        ASTNode::IdentifierPath(n) => SrcDesc::Text(n.name.clone()),
        ASTNode::InheritanceSpecifier(n) => write_inheritance(n, ctx, version),
        ASTNode::ModifierInvocation(n) => write_modifier_invocation(n, ctx, version),
        ASTNode::OverrideSpecifier(n) => write_override(n, ctx, version),
        ASTNode::UsingForDirective(n) => write_using_for(n, ctx, version),

        // Expressions
        ASTNode::Identifier(n) => SrcDesc::Text(n.name.clone()),
        ASTNode::Literal(n) => write_literal(n),
        ASTNode::BinaryOperation(n) => write_binary_op(n, ctx, version),
        ASTNode::UnaryOperation(n) => write_unary_op(n, ctx, version),
        ASTNode::Assignment(n) => write_assignment(n, ctx, version),
        ASTNode::Conditional(n) => write_conditional(n, ctx, version),
        ASTNode::FunctionCall(n) => write_function_call(n, ctx, version),
        ASTNode::FunctionCallOptions(n) => write_function_call_options(n, ctx, version),
        ASTNode::MemberAccess(n) => write_member_access(n, ctx, version),
        ASTNode::IndexAccess(n) => write_index_access(n, ctx, version),
        ASTNode::IndexRangeAccess(n) => write_index_range_access(n, ctx, version),
        ASTNode::NewExpression(n) => write_new_expr(n, ctx, version),
        ASTNode::TupleExpression(n) => write_tuple_expr(n, ctx, version),
        ASTNode::ElementaryTypeNameExpression(n) => write_elementary_type_name_expr(n, ctx, version),

        // Statements
        ASTNode::Block(n) => write_block(n, ctx, fmt, version),
        ASTNode::ExpressionStatement(n) => write_expr_stmt(n, ctx, version),
        ASTNode::IfStatement(n) => write_if_stmt(n, ctx, fmt, version),
        ASTNode::WhileStatement(n) => write_while_stmt(n, ctx, fmt, version),
        ASTNode::DoWhileStatement(n) => write_do_while_stmt(n, ctx, fmt, version),
        ASTNode::ForStatement(n) => write_for_stmt(n, ctx, fmt, version),
        ASTNode::Break(_) => SrcDesc::Text("break;".to_string()),
        ASTNode::Continue(_) => SrcDesc::Text("continue;".to_string()),
        ASTNode::Return(n) => write_return(n, ctx, version),
        ASTNode::Throw(_) => SrcDesc::Text(String::new()), // deprecated, no output
        ASTNode::EmitStatement(n) => write_emit(n, ctx, version),
        ASTNode::RevertStatement(n) => write_revert(n, ctx, version),
        ASTNode::TryStatement(n) => write_try_stmt(n, ctx, fmt, version),
        ASTNode::TryCatchClause(n) => write_try_catch_clause(n, ctx, fmt, version),
        ASTNode::VariableDeclarationStatement(n) => write_var_decl_stmt(n, ctx, version),
        ASTNode::InlineAssembly(n) => write_inline_assembly(n, ctx, fmt, version),
        ASTNode::PlaceholderStatement(_) => SrcDesc::Text("_;".to_string()),
        ASTNode::UncheckedBlock(n) => write_unchecked_block(n, ctx, fmt, version),

        // Type Names
        ASTNode::ElementaryTypeName(n) => write_elementary_type_name(n),
        ASTNode::ArrayTypeName(n) => write_array_type_name(n, ctx, version),
        ASTNode::FunctionTypeName(n) => write_function_type_name(n, ctx, version),
        ASTNode::Mapping(n) => write_mapping(n, ctx, version),
        ASTNode::UserDefinedTypeName(n) => write_user_defined_type_name(n, ctx, version),

        // Yul - delegate to yul_writer
        ASTNode::YulBlock(n) => super::yul_writer::write_yul_block(n, ctx, fmt),
        ASTNode::YulLiteral(n) => super::yul_writer::write_yul_literal(n),
        ASTNode::YulIdentifier(n) => SrcDesc::Text(n.name.clone()),
        ASTNode::YulTypedName(n) => super::yul_writer::write_yul_typed_name(n),
        ASTNode::YulFunctionCall(n) => super::yul_writer::write_yul_function_call(n, ctx),
        ASTNode::YulVariableDeclaration(n) => {
            super::yul_writer::write_yul_variable_declaration(n, ctx)
        }
        ASTNode::YulExpressionStatement(n) => {
            super::yul_writer::write_yul_expression_statement(n, ctx)
        }
        ASTNode::YulAssignment(n) => super::yul_writer::write_yul_assignment(n, ctx),
        ASTNode::YulIf(n) => super::yul_writer::write_yul_if(n, ctx, fmt),
        ASTNode::YulCase(n) => super::yul_writer::write_yul_case(n, ctx, fmt),
        ASTNode::YulSwitch(n) => super::yul_writer::write_yul_switch(n, ctx, fmt),
        ASTNode::YulContinue(_) => SrcDesc::Text("continue".to_string()),
        ASTNode::YulBreak(_) => SrcDesc::Text("break".to_string()),
        ASTNode::YulLeave(_) => SrcDesc::Text("leave".to_string()),
        ASTNode::YulForLoop(n) => super::yul_writer::write_yul_for_loop(n, ctx, fmt),
        ASTNode::YulFunctionDefinition(n) => {
            super::yul_writer::write_yul_function_definition(n, ctx, fmt)
        }
    }
}

// ─── Helper: write a child node as text ──────────────────────────────────────

fn write_child(ctx: &ASTContext, id: NodeId, version: &str) -> String {
    match ctx.locate(id) {
        Some(node) => {
            let desc = write_node_inner(node, id, ctx, &super::SpacelessFormatter, version);
            desc.to_plain_string()
        }
        None => format!("/* missing {id} */"),
    }
}

/// Write a child node preserving its SrcDesc::Node wrapper for source mapping.
fn write_child_srcdesc(ctx: &ASTContext, id: NodeId, version: &str) -> SrcDesc {
    match ctx.locate(id) {
        Some(node) => {
            let inner = write_node_inner(node, id, ctx, &super::SpacelessFormatter, version);
            SrcDesc::Node(id, vec![inner])
        }
        None => SrcDesc::Text(format!("/* missing {id} */")),
    }
}

fn write_children_join(ctx: &ASTContext, ids: &[NodeId], sep: &str, version: &str) -> String {
    ids.iter()
        .map(|id| write_child(ctx, *id, version))
        .collect::<Vec<_>>()
        .join(sep)
}

/// Check if an expression needs parentheses based on its parent context.
fn needs_parenthesis(node_id: NodeId, ctx: &ASTContext) -> bool {
    let parent_id = match ctx.locate(node_id).and_then(|n| n.parent_id()) {
        Some(pid) => pid,
        None => return false,
    };
    let parent = match ctx.locate(parent_id) {
        Some(p) => p,
        None => return false,
    };
    let node = ctx.locate(node_id).unwrap();
    match (node, parent) {
        (ASTNode::BinaryOperation(_), ASTNode::BinaryOperation(_))
        | (ASTNode::BinaryOperation(_), ASTNode::UnaryOperation(_))
        | (ASTNode::UnaryOperation(_), ASTNode::UnaryOperation(_))
        | (ASTNode::Conditional(_), ASTNode::BinaryOperation(_))
        | (ASTNode::Conditional(_), ASTNode::UnaryOperation(_))
        | (ASTNode::Conditional(_), ASTNode::Conditional(_)) => true,
        _ => false,
    }
}

/// Wrap text with parentheses if needed.
fn wrap_parens(text: String, node_id: NodeId, ctx: &ASTContext) -> String {
    if needs_parenthesis(node_id, ctx) {
        format!("({text})")
    } else {
        text
    }
}

/// Write preceding documentation for a node.
fn write_doc(documentation: &Option<Documentation>, ctx: &ASTContext, version: &str) -> String {
    match documentation {
        Some(Documentation::String(s)) => {
            if s.is_empty() {
                String::new()
            } else {
                format!("/// {}\n", s.replace('\n', "\n/// "))
            }
        }
        Some(Documentation::Node(id)) => {
            format!("{}\n", write_child(ctx, *id, version))
        }
        None => String::new(),
    }
}

/// Escape a string for Solidity string literal output (like JSON.stringify).
/// Handles standard escape sequences and hex-encodes other control characters.
fn escape_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\0' => out.push_str("\\0"),
            c if (c as u32) < 0x20 => {
                // Other control characters: encode as \xHH
                out.push_str(&format!("\\x{:02x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

// ─── Individual Writers ──────────────────────────────────────────────────────

fn write_source_unit(n: &SourceUnit, ctx: &ASTContext, _fmt: &dyn SourceFormatter, version: &str) -> SrcDesc {
    let mut parts = Vec::new();

    // Write children grouped by type, matching TS SourceUnitWriter ordering:
    // pragmas, imports, type defs, using directives, variables, other defs

    // Collect children by category
    let mut pragmas = Vec::new();
    let mut imports = Vec::new();
    let mut type_defs = Vec::new(); // enums, UDVTs, structs
    let mut using_for = Vec::new();
    let mut variables = Vec::new();
    let mut other_defs = Vec::new(); // errors, events, functions, contracts

    for id in &n.children {
        match ctx.locate(*id) {
            Some(ASTNode::PragmaDirective(_)) => pragmas.push(*id),
            Some(ASTNode::ImportDirective(_)) => imports.push(*id),
            Some(ASTNode::EnumDefinition(_))
            | Some(ASTNode::UserDefinedValueTypeDefinition(_))
            | Some(ASTNode::StructDefinition(_)) => type_defs.push(*id),
            Some(ASTNode::UsingForDirective(_)) => using_for.push(*id),
            Some(ASTNode::VariableDeclaration(_)) => variables.push(*id),
            _ => other_defs.push(*id),
        }
    }

    for id in &pragmas {
        parts.push(write_child(ctx, *id, version));
    }
    for id in &imports {
        parts.push(write_child(ctx, *id, version));
    }
    for id in &type_defs {
        parts.push(write_child(ctx, *id, version));
    }
    for id in &using_for {
        parts.push(write_child(ctx, *id, version));
    }
    for id in &variables {
        // State variables at file level need a semicolon (like TS does)
        parts.push(format!("{};", write_child(ctx, *id, version)));
    }
    for id in &other_defs {
        parts.push(write_child(ctx, *id, version));
    }

    // Only prepend SPDX license if not already present in the output
    let has_spdx = parts.iter().any(|p| p.contains("SPDX-License-Identifier"));
    if let Some(ref license) = n.license {
        if !has_spdx {
            parts.insert(0, format!("/// SPDX-License-Identifier: {license}"));
        }
    }

    SrcDesc::Text(parts.join("\n\n"))
}

fn write_pragma(n: &PragmaDirective) -> SrcDesc {
    // literals: ["solidity", "^", "0.8.0"] → "pragma solidity ^0.8.0;"
    // First literal is the identifier, rest is value
    if n.literals.len() >= 2 {
        let identifier = &n.literals[0];
        let value: String = n.literals[1..].join("");
        SrcDesc::Text(format!("pragma {identifier} {value};"))
    } else {
        SrcDesc::Text(format!("pragma {};", n.literals.join("")))
    }
}

fn write_import(n: &ImportDirective, ctx: &ASTContext, version: &str) -> SrcDesc {
    if !n.symbol_aliases.is_empty() {
        let aliases: Vec<String> = n
            .symbol_aliases
            .iter()
            .map(|a| {
                let name = write_child(ctx, a.foreign, version);
                match &a.local {
                    Some(local) => format!("{name} as {local}"),
                    None => name,
                }
            })
            .collect();
        SrcDesc::Text(format!(
            "import {{ {} }} from \"{}\";",
            aliases.join(", "),
            n.file
        ))
    } else if !n.unit_alias.is_empty() {
        SrcDesc::Text(format!(
            "import \"{}\" as {};",
            n.file, n.unit_alias
        ))
    } else {
        SrcDesc::Text(format!("import \"{}\";", n.file))
    }
}

fn write_contract(
    n: &ContractDefinition,
    ctx: &ASTContext,
    _fmt: &dyn SourceFormatter,
    version: &str,
) -> SrcDesc {
    let mut parts = Vec::new();

    // Documentation
    let doc = write_doc(&n.documentation, ctx, version);
    if !doc.is_empty() {
        parts.push(doc);
    }

    // abstract keyword only for >= 0.6.0 (mirrors TS)
    if n.is_abstract && version_gte(version, 0, 6, 0) {
        parts.push("abstract ".to_string());
    }
    parts.push(format!("{} {}", n.kind, n.name));

    // Inheritance
    let inheritance: Vec<String> = n
        .children
        .iter()
        .filter_map(|id| {
            if let Some(ASTNode::InheritanceSpecifier(_)) = ctx.locate(*id) {
                Some(write_child(ctx, *id, version))
            } else {
                None
            }
        })
        .collect();
    if !inheritance.is_empty() {
        parts.push(format!(" is {}", inheritance.join(", ")));
    }

    // Base slot expression (Solidity 0.8.20+)
    if let Some(bse) = n.base_slot_expression {
        parts.push(format!(" layout at {}", write_child(ctx, bse, version)));
    }

    parts.push(" {\n".to_string());

    // Body members (skip InheritanceSpecifier children)
    let members: Vec<String> = n
        .children
        .iter()
        .filter_map(|id| {
            if let Some(ASTNode::InheritanceSpecifier(_)) = ctx.locate(*id) {
                None
            } else {
                Some(format!("    {}", write_child(ctx, *id, version)))
            }
        })
        .collect();
    parts.push(members.join("\n"));

    parts.push("\n}".to_string());

    SrcDesc::Text(parts.join(""))
}

fn write_function(
    n: &FunctionDefinition,
    ctx: &ASTContext,
    _fmt: &dyn SourceFormatter,
    version: &str,
) -> SrcDesc {
    let mut parts = Vec::new();

    let is_gte_06 = version_gte(version, 0, 6, 0);
    let is_gte_07 = version_gte(version, 0, 7, 0);
    let is_file_level = matches!(n.kind, FunctionKind::Free);

    // Documentation
    let doc = write_doc(&n.documentation, ctx, version);
    if !doc.is_empty() {
        parts.push(doc);
    }

    // Function name/kind header (version-aware)
    if is_gte_06 {
        match n.kind {
            FunctionKind::Function | FunctionKind::Free => {
                parts.push(format!("function {}", n.name));
            }
            _ => {
                // Constructor, Receive, Fallback use their kind as the keyword
                parts.push(format!("{}", n.kind));
            }
        }
    } else {
        // Pre-0.6.0: constructors with empty name use "constructor", otherwise "function name"
        if n.kind == FunctionKind::Constructor && n.name.is_empty() {
            parts.push("constructor".to_string());
        } else {
            parts.push(format!("function {}", n.name));
        }
    }

    parts.push(format!("({})", write_child(ctx, n.parameters, version)));

    // Virtual and override only for >= 0.6.0
    if is_gte_06 {
        if n.is_virtual {
            parts.push(" virtual".to_string());
        }
        if let Some(ov) = n.override_specifier {
            parts.push(format!(" {}", write_child(ctx, ov, version)));
        }
    }

    // Visibility: skip for constructors >= 0.7.0 and free functions
    if !((is_gte_07 && n.kind == FunctionKind::Constructor) || is_file_level) {
        if !matches!(n.visibility, FunctionVisibility::Default) {
            parts.push(format!(" {}", n.visibility));
        }
    }

    // State mutability
    if !matches!(n.state_mutability, FunctionStateMutability::NonPayable) {
        parts.push(format!(" {}", n.state_mutability));
    }

    // Modifiers
    for &mod_id in &n.modifiers {
        parts.push(format!(" {}", write_child(ctx, mod_id, version)));
    }

    // Return parameters
    if let Some(ASTNode::ParameterList(pl)) = ctx.locate(n.return_parameters) {
        if !pl.parameters.is_empty() {
            parts.push(format!(" returns ({})", write_child(ctx, n.return_parameters, version)));
        }
    }

    // Body
    match n.body {
        Some(body) => {
            let header = SrcDesc::Text(format!("{} ", parts.join("")));
            let body_desc = write_child_srcdesc(ctx, body, version);
            return SrcDesc::Seq(vec![header, body_desc]);
        }
        None => parts.push(";".to_string()),
    }

    SrcDesc::Text(parts.join(""))
}

fn write_variable_declaration(n: &VariableDeclaration, ctx: &ASTContext, version: &str) -> SrcDesc {
    let mut parts = Vec::new();

    if let Some(tn) = n.type_name {
        parts.push(write_child(ctx, tn, version));
    }

    if !matches!(n.storage_location, DataLocation::Default) {
        parts.push(format!(" {}", n.storage_location));
    }

    // indexed keyword goes after type (and data location), before name
    // This is the Solidity event parameter syntax: `uint256 indexed amount`
    if n.indexed {
        parts.push(" indexed".to_string());
    }

    // Visibility for state variables
    if n.state_variable && !matches!(n.visibility, StateVariableVisibility::Default) {
        parts.push(format!(" {}", n.visibility));
    }

    // Constant/immutable
    if n.constant {
        parts.push(" constant".to_string());
    }
    if matches!(n.mutability, Mutability::Immutable) {
        parts.push(" immutable".to_string());
    }

    // Override
    if let Some(ov) = n.override_specifier {
        parts.push(format!(" {}", write_child(ctx, ov, version)));
    }

    if !n.name.is_empty() {
        parts.push(format!(" {}", n.name));
    }

    if let Some(val) = n.value {
        parts.push(format!(" = {}", write_child(ctx, val, version)));
    }

    SrcDesc::Text(parts.join(""))
}

fn write_modifier_def(
    n: &ModifierDefinition,
    ctx: &ASTContext,
    _fmt: &dyn SourceFormatter,
    version: &str,
) -> SrcDesc {
    let doc = write_doc(&n.documentation, ctx, version);
    let mut s = format!("{doc}modifier {}({})", n.name, write_child(ctx, n.parameters, version));
    // Virtual/override only for >= 0.6.0 (mirrors TS)
    if version_gte(version, 0, 6, 0) {
        if n.is_virtual {
            s.push_str(" virtual");
        }
        if let Some(ov) = n.override_specifier {
            s.push_str(&format!(" {}", write_child(ctx, ov, version)));
        }
    }
    if let Some(body) = n.body {
        s.push_str(&format!(" {}", write_child(ctx, body, version)));
    } else {
        s.push(';');
    }
    SrcDesc::Text(s)
}

fn write_struct_def(
    n: &StructDefinition,
    ctx: &ASTContext,
    _fmt: &dyn SourceFormatter,
    version: &str,
) -> SrcDesc {
    let doc = write_doc(&n.documentation, ctx, version);
    let members: Vec<String> = n
        .members
        .iter()
        .map(|id| format!("    {};", write_child(ctx, *id, version)))
        .collect();
    SrcDesc::Text(format!(
        "{doc}struct {} {{\n{}\n}}",
        n.name,
        members.join("\n")
    ))
}

fn write_enum_def(n: &EnumDefinition, ctx: &ASTContext, _fmt: &dyn SourceFormatter, version: &str) -> SrcDesc {
    let doc = write_doc(&n.documentation, ctx, version);
    let members = write_children_join(ctx, &n.members, ", ", version);
    SrcDesc::Text(format!("{doc}enum {} {{ {} }}", n.name, members))
}

fn write_error_def(n: &ErrorDefinition, ctx: &ASTContext, version: &str) -> SrcDesc {
    let doc = write_doc(&n.documentation, ctx, version);
    SrcDesc::Text(format!(
        "{doc}error {}({});",
        n.name,
        write_child(ctx, n.parameters, version)
    ))
}

fn write_event_def(n: &EventDefinition, ctx: &ASTContext, version: &str) -> SrcDesc {
    let doc = write_doc(&n.documentation, ctx, version);
    let anon = if n.anonymous { " anonymous" } else { "" };
    SrcDesc::Text(format!(
        "{doc}event {}({}){};",
        n.name,
        write_child(ctx, n.parameters, version),
        anon
    ))
}

fn write_udvt_def(n: &UserDefinedValueTypeDefinition, ctx: &ASTContext, version: &str) -> SrcDesc {
    SrcDesc::Text(format!(
        "type {} is {};",
        n.name,
        write_child(ctx, n.underlying_type, version)
    ))
}

fn write_parameter_list(n: &ParameterList, ctx: &ASTContext, version: &str) -> SrcDesc {
    SrcDesc::Text(write_children_join(ctx, &n.parameters, ", ", version))
}

fn write_structured_doc(n: &StructuredDocumentationNode) -> SrcDesc {
    SrcDesc::Text(format!("/// {}", n.text.replace('\n', "\n/// ")))
}

fn write_inheritance(n: &InheritanceSpecifier, ctx: &ASTContext, version: &str) -> SrcDesc {
    let base = write_child(ctx, n.base_type, version);
    if n.arguments.is_empty() {
        SrcDesc::Text(base)
    } else {
        let args = write_children_join(ctx, &n.arguments, ", ", version);
        SrcDesc::Text(format!("{base}({args})"))
    }
}

fn write_modifier_invocation(n: &ModifierInvocation, ctx: &ASTContext, version: &str) -> SrcDesc {
    let name = write_child(ctx, n.modifier_name, version);
    if n.arguments.is_empty() {
        SrcDesc::Text(name)
    } else {
        let args = write_children_join(ctx, &n.arguments, ", ", version);
        SrcDesc::Text(format!("{name}({args})"))
    }
}

fn write_override(n: &OverrideSpecifier, ctx: &ASTContext, version: &str) -> SrcDesc {
    if n.overrides.is_empty() {
        SrcDesc::Text("override".to_string())
    } else {
        let types = write_children_join(ctx, &n.overrides, ", ", version);
        SrcDesc::Text(format!("override({types})"))
    }
}

fn write_using_for(n: &UsingForDirective, ctx: &ASTContext, version: &str) -> SrcDesc {
    let lib = if let Some(id) = n.library_name {
        write_child(ctx, id, version)
    } else if let Some(ref fns) = n.function_list {
        // Function list form: { func1, func2 as operator+ }
        let entries: Vec<String> = fns
            .iter()
            .map(|entry| match entry {
                UsingForFunctionEntry::Plain(id) => write_child(ctx, *id, version),
                UsingForFunctionEntry::Operator(op) => {
                    format!("{} as {}", write_child(ctx, op.definition, version), op.operator)
                }
            })
            .collect();
        format!("{{ {} }}", entries.join(", "))
    } else {
        "{ }".to_string()
    };
    let type_name = match n.type_name {
        Some(id) => write_child(ctx, id, version),
        None => "*".to_string(),
    };
    let global = if n.is_global { " global" } else { "" };
    SrcDesc::Text(format!("using {lib} for {type_name}{global};"))
}

// ─── Expression Writers ──────────────────────────────────────────────────────

fn write_literal(n: &Literal) -> SrcDesc {
    let val = match n.kind {
        LiteralKind::String => {
            // When value is null (None), fall back to hex representation.
            // This matches the TS: node.value === null ? 'hex"' + node.hexValue + '"' : JSON.stringify(node.value)
            match &n.value {
                Some(v) => format!("\"{}\"", escape_string(v)),
                None => format!("hex\"{}\"", n.hex_value),
            }
        }
        LiteralKind::HexString => format!("hex\"{}\"", n.hex_value),
        LiteralKind::UnicodeString => format!(
            "unicode\"{}\"",
            escape_string(n.value.as_deref().unwrap_or(""))
        ),
        LiteralKind::Bool => n.value.as_deref().unwrap_or("false").to_string(),
        LiteralKind::Number => n.value.as_deref().unwrap_or("0").to_string(),
    };
    let sub = match &n.subdenomination {
        Some(s) => format!(" {s}"),
        None => String::new(),
    };
    SrcDesc::Text(format!("{val}{sub}"))
}

fn write_binary_op(n: &BinaryOperation, ctx: &ASTContext, version: &str) -> SrcDesc {
    let text = format!(
        "{} {} {}",
        write_child(ctx, n.left_expression, version),
        n.operator,
        write_child(ctx, n.right_expression, version)
    );
    SrcDesc::Text(wrap_parens(text, n.base.id, ctx))
}

fn write_unary_op(n: &UnaryOperation, ctx: &ASTContext, version: &str) -> SrcDesc {
    let sub = write_child(ctx, n.sub_expression, version);
    let text = if n.operator == "delete" {
        // "delete" needs a space before the operand
        format!("delete {sub}")
    } else if n.prefix {
        format!("{}{sub}", n.operator)
    } else {
        format!("{sub}{}", n.operator)
    };
    SrcDesc::Text(wrap_parens(text, n.base.id, ctx))
}

fn write_assignment(n: &Assignment, ctx: &ASTContext, version: &str) -> SrcDesc {
    SrcDesc::Text(format!(
        "{} {} {}",
        write_child(ctx, n.left_hand_side, version),
        n.operator,
        write_child(ctx, n.right_hand_side, version)
    ))
}

fn write_conditional(n: &Conditional, ctx: &ASTContext, version: &str) -> SrcDesc {
    let text = format!(
        "{} ? {} : {}",
        write_child(ctx, n.condition, version),
        write_child(ctx, n.true_expression, version),
        write_child(ctx, n.false_expression, version)
    );
    SrcDesc::Text(wrap_parens(text, n.base.id, ctx))
}

fn write_function_call(n: &FunctionCall, ctx: &ASTContext, version: &str) -> SrcDesc {
    let expr = write_child(ctx, n.expression, version);
    if !n.names.is_empty() && n.names.len() == n.arguments.len() {
        // Named arguments: foo({a: 1, b: 2})
        let named_args: Vec<String> = n
            .names
            .iter()
            .zip(n.arguments.iter())
            .map(|(name, id)| format!("{name}: {}", write_child(ctx, *id, version)))
            .collect();
        SrcDesc::Text(format!("{expr}({{{}}})", named_args.join(", ")))
    } else {
        let args = write_children_join(ctx, &n.arguments, ", ", version);
        SrcDesc::Text(format!("{expr}({args})"))
    }
}

fn write_function_call_options(n: &FunctionCallOptions, ctx: &ASTContext, version: &str) -> SrcDesc {
    let expr = write_child(ctx, n.expression, version);
    let opts: Vec<String> = n
        .options
        .iter()
        .map(|(name, id)| format!("{name}: {}", write_child(ctx, *id, version)))
        .collect();
    SrcDesc::Text(format!("{expr}{{{}}}", opts.join(", ")))
}

fn write_member_access(n: &MemberAccess, ctx: &ASTContext, version: &str) -> SrcDesc {
    SrcDesc::Text(format!(
        "{}.{}",
        write_child(ctx, n.expression, version),
        n.member_name
    ))
}

fn write_index_access(n: &IndexAccess, ctx: &ASTContext, version: &str) -> SrcDesc {
    let base = write_child(ctx, n.base_expression, version);
    let idx = match n.index_expression {
        Some(id) => write_child(ctx, id, version),
        None => String::new(),
    };
    SrcDesc::Text(format!("{base}[{idx}]"))
}

fn write_index_range_access(n: &IndexRangeAccess, ctx: &ASTContext, version: &str) -> SrcDesc {
    let base = write_child(ctx, n.base_expression, version);
    let start = n
        .start_expression
        .map(|id| write_child(ctx, id, version))
        .unwrap_or_default();
    let end = n
        .end_expression
        .map(|id| write_child(ctx, id, version))
        .unwrap_or_default();
    SrcDesc::Text(format!("{base}[{start}:{end}]"))
}

fn write_new_expr(n: &NewExpression, ctx: &ASTContext, version: &str) -> SrcDesc {
    SrcDesc::Text(format!("new {}", write_child(ctx, n.type_name, version)))
}

fn write_tuple_expr(n: &TupleExpression, ctx: &ASTContext, version: &str) -> SrcDesc {
    let parts: Vec<String> = n
        .components
        .iter()
        .map(|c| match c {
            Some(id) => write_child(ctx, *id, version),
            None => String::new(),
        })
        .collect();
    let open = if n.is_inline_array { "[" } else { "(" };
    let close = if n.is_inline_array { "]" } else { ")" };
    SrcDesc::Text(format!("{open}{}{close}", parts.join(", ")))
}

fn write_elementary_type_name_expr(
    n: &ElementaryTypeNameExpression,
    ctx: &ASTContext,
    version: &str,
) -> SrcDesc {
    match &n.type_name {
        ElementaryTypeNameOrString::String(s) => SrcDesc::Text(s.clone()),
        ElementaryTypeNameOrString::Node(id) => SrcDesc::Text(write_child(ctx, *id, version)),
    }
}

// ─── Statement Writers ───────────────────────────────────────────────────────

fn write_block(n: &Block, ctx: &ASTContext, fmt: &dyn SourceFormatter, version: &str) -> SrcDesc {
    if n.statements.is_empty() {
        return SrcDesc::Text("{}".to_string());
    }
    let indent = fmt.render_indent();
    let inner_indent = if indent.is_empty() {
        "    ".to_string()
    } else {
        format!("{}    ", indent)
    };
    let mut children: Vec<SrcDesc> = vec![SrcDesc::Text("{\n".to_string())];
    for (i, &stmt_id) in n.statements.iter().enumerate() {
        children.push(SrcDesc::Text(inner_indent.clone()));
        children.push(write_child_srcdesc(ctx, stmt_id, version));
        if i < n.statements.len() - 1 {
            children.push(SrcDesc::Text("\n".to_string()));
        }
    }
    children.push(SrcDesc::Text(format!("\n{}}}", indent)));
    SrcDesc::Seq(children)
}

fn write_expr_stmt(n: &ExpressionStatement, ctx: &ASTContext, version: &str) -> SrcDesc {
    // Skip semicolon if this is the loop_expression of a ForStatement parent
    let skip_semi = n
        .base
        .parent
        .and_then(|pid| ctx.locate(pid))
        .map(|parent| {
            if let ASTNode::ForStatement(fs) = parent {
                fs.loop_expression == Some(n.base.id)
            } else {
                false
            }
        })
        .unwrap_or(false);

    let text = write_child(ctx, n.expression, version);
    if skip_semi {
        SrcDesc::Text(text)
    } else {
        SrcDesc::Text(format!("{text};"))
    }
}

fn write_if_stmt(n: &IfStatement, ctx: &ASTContext, _fmt: &dyn SourceFormatter, version: &str) -> SrcDesc {
    let cond = write_child(ctx, n.condition, version);
    let mut parts: Vec<SrcDesc> = vec![
        SrcDesc::Text(format!("if ({cond}) ")),
        write_child_srcdesc(ctx, n.true_body, version),
    ];
    if let Some(false_body) = n.false_body {
        parts.push(SrcDesc::Text(" else ".to_string()));
        parts.push(write_child_srcdesc(ctx, false_body, version));
    }
    SrcDesc::Seq(parts)
}

fn write_while_stmt(n: &WhileStatement, ctx: &ASTContext, _fmt: &dyn SourceFormatter, version: &str) -> SrcDesc {
    let cond = write_child(ctx, n.condition, version);
    SrcDesc::Seq(vec![
        SrcDesc::Text(format!("while ({cond}) ")),
        write_child_srcdesc(ctx, n.body, version),
    ])
}

fn write_do_while_stmt(
    n: &DoWhileStatement,
    ctx: &ASTContext,
    _fmt: &dyn SourceFormatter,
    version: &str,
) -> SrcDesc {
    let cond = write_child(ctx, n.condition, version);
    SrcDesc::Seq(vec![
        SrcDesc::Text("do ".to_string()),
        write_child_srcdesc(ctx, n.body, version),
        SrcDesc::Text(format!(" while ({cond});")),
    ])
}

fn write_for_stmt(n: &ForStatement, ctx: &ASTContext, _fmt: &dyn SourceFormatter, version: &str) -> SrcDesc {
    // For initialization: include the init statement (which ends with ;) or just ";"
    let init = match n.initialization_expression {
        Some(id) => write_child(ctx, id, version),
        None => ";".to_string(),
    };
    let cond = n
        .condition
        .map(|id| write_child(ctx, id, version))
        .unwrap_or_default();
    // Loop expression is an ExpressionStatement that skips its own semicolon
    let update = n
        .loop_expression
        .map(|id| write_child(ctx, id, version))
        .unwrap_or_default();
    SrcDesc::Seq(vec![
        SrcDesc::Text(format!("for ({init} {cond}; {update}) ")),
        write_child_srcdesc(ctx, n.body, version),
    ])
}

fn write_return(n: &Return, ctx: &ASTContext, version: &str) -> SrcDesc {
    match n.expression {
        Some(expr) => SrcDesc::Text(format!("return {};", write_child(ctx, expr, version))),
        None => SrcDesc::Text("return;".to_string()),
    }
}

fn write_emit(n: &EmitStatement, ctx: &ASTContext, version: &str) -> SrcDesc {
    SrcDesc::Text(format!("emit {};", write_child(ctx, n.event_call, version)))
}

fn write_revert(n: &RevertStatement, ctx: &ASTContext, version: &str) -> SrcDesc {
    SrcDesc::Text(format!("revert {};", write_child(ctx, n.error_call, version)))
}

fn write_try_stmt(n: &TryStatement, ctx: &ASTContext, _fmt: &dyn SourceFormatter, version: &str) -> SrcDesc {
    let call = write_child(ctx, n.external_call, version);
    let mut parts: Vec<SrcDesc> = vec![SrcDesc::Text(format!("try {call} "))];
    for (i, &clause_id) in n.clauses.iter().enumerate() {
        if i > 0 {
            parts.push(SrcDesc::Text(" ".to_string()));
        }
        parts.push(write_child_srcdesc(ctx, clause_id, version));
    }
    SrcDesc::Seq(parts)
}

fn write_try_catch_clause(
    n: &TryCatchClause,
    ctx: &ASTContext,
    _fmt: &dyn SourceFormatter,
    version: &str,
) -> SrcDesc {
    let params = match n.parameters {
        Some(p) => format!("({})", write_child(ctx, p, version)),
        None => String::new(),
    };
    let block_desc = write_child_srcdesc(ctx, n.block, version);

    // Determine if this is the success clause (first clause) or a catch clause.
    // The success clause has empty error_name and is the first sibling after the try call.
    if n.error_name.is_empty() {
        // Check if this is the success clause by looking at parent context
        let is_success = n
            .base
            .parent
            .and_then(|pid| ctx.locate(pid))
            .map(|parent| {
                if let ASTNode::TryStatement(ts) = parent {
                    ts.clauses.first() == Some(&n.base.id)
                } else {
                    false
                }
            })
            .unwrap_or(false);

        if is_success {
            SrcDesc::Seq(vec![SrcDesc::Text(format!("returns {params} ")), block_desc])
        } else {
            SrcDesc::Seq(vec![SrcDesc::Text(format!("catch {params} ")), block_desc])
        }
    } else {
        SrcDesc::Seq(vec![SrcDesc::Text(format!("catch {}{params} ", n.error_name)), block_desc])
    }
}

fn write_var_decl_stmt(n: &VariableDeclarationStatement, ctx: &ASTContext, version: &str) -> SrcDesc {
    let has_multiple = n.declarations.len() > 1
        || n.declarations.iter().any(|d| d.is_none());

    let decls: Vec<String> = n
        .declarations
        .iter()
        .map(|d| match d {
            Some(id) => write_child(ctx, *id, version),
            None => String::new(),
        })
        .collect();

    let decl_str = if has_multiple {
        format!("({})", decls.join(", "))
    } else {
        decls.into_iter().next().unwrap_or_default()
    };

    match n.initial_value {
        Some(val) => SrcDesc::Text(format!("{decl_str} = {};", write_child(ctx, val, version))),
        None => SrcDesc::Text(format!("{decl_str};")),
    }
}

fn write_inline_assembly(
    n: &InlineAssembly,
    ctx: &ASTContext,
    _fmt: &dyn SourceFormatter,
    version: &str,
) -> SrcDesc {
    let flags = match &n.flags {
        Some(f) if !f.is_empty() => format!(" (\"{}\")", f.join("\", \"")),
        _ => String::new(),
    };
    let body = match n.yul_body {
        Some(yul) => write_child(ctx, yul, version),
        None => n.operations.as_deref().unwrap_or("{}").to_string(),
    };
    SrcDesc::Text(format!("assembly{flags} {body}"))
}

fn write_unchecked_block(n: &UncheckedBlock, ctx: &ASTContext, fmt: &dyn SourceFormatter, version: &str) -> SrcDesc {
    let block = write_block(
        &Block {
            base: n.base.clone(),
            documentation: None,
            dangling_documentation: None,
            statements: n.statements.clone(),
        },
        ctx,
        fmt,
        version,
    );
    SrcDesc::Seq(vec![SrcDesc::Text("unchecked ".to_string()), block])
}

// ─── Type Name Writers ───────────────────────────────────────────────────────

fn write_elementary_type_name(n: &ElementaryTypeName) -> SrcDesc {
    let mut s = n.name.clone();
    if n.name == "address" && matches!(n.state_mutability, AddressPayability::Payable) {
        s.push_str(" payable");
    }
    SrcDesc::Text(s)
}

fn write_array_type_name(n: &ArrayTypeName, ctx: &ASTContext, version: &str) -> SrcDesc {
    let base = write_child(ctx, n.base_type, version);
    let len = match n.length {
        Some(id) => write_child(ctx, id, version),
        None => String::new(),
    };
    SrcDesc::Text(format!("{base}[{len}]"))
}

fn write_function_type_name(n: &FunctionTypeName, ctx: &ASTContext, version: &str) -> SrcDesc {
    let params = write_child(ctx, n.parameter_types, version);
    let mut s = format!("function({params})");
    if !matches!(n.visibility, FunctionVisibility::Default) {
        s.push_str(&format!(" {}", n.visibility));
    }
    if !matches!(n.state_mutability, FunctionStateMutability::NonPayable) {
        s.push_str(&format!(" {}", n.state_mutability));
    }
    if let Some(ASTNode::ParameterList(pl)) = ctx.locate(n.return_parameter_types) {
        if !pl.parameters.is_empty() {
            s.push_str(&format!(
                " returns ({})",
                write_child(ctx, n.return_parameter_types, version)
            ));
        }
    }
    SrcDesc::Text(s)
}

fn write_mapping(n: &Mapping, ctx: &ASTContext, version: &str) -> SrcDesc {
    SrcDesc::Text(format!(
        "mapping({} => {})",
        write_child(ctx, n.key_type, version),
        write_child(ctx, n.value_type, version)
    ))
}

fn write_user_defined_type_name(n: &UserDefinedTypeName, ctx: &ASTContext, version: &str) -> SrcDesc {
    // Prefer path (IdentifierPath) over raw name
    if let Some(path) = n.path {
        SrcDesc::Text(write_child(ctx, path, version))
    } else {
        SrcDesc::Text(n.name.clone().unwrap_or_default())
    }
}
