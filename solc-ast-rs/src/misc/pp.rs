//! Pretty printing utilities for AST nodes.

use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::*;
use crate::types::TypeNode;
use std::collections::{HashMap, HashSet};

/// Pretty-print an AST node as a concise debug string.
pub fn pp(node_id: NodeId, ctx: &ASTContext) -> String {
    match ctx.locate(node_id) {
        Some(node) => pp_node(node, ctx),
        None => format!("<unknown node {}>", node_id),
    }
}

/// Pretty-print an array/Vec of node IDs: `"[pp(a), pp(b), pp(c)]"`.
///
/// Mirrors the TypeScript `ppArr()` helper.
pub fn pp_arr(arr: &[NodeId], ctx: &ASTContext) -> String {
    let parts: Vec<String> = arr.iter().map(|&id| pp(id, ctx)).collect();
    format!("[{}]", parts.join(","))
}

/// Pretty-print an iterator of node IDs: `"[pp(a), pp(b)]"`.
///
/// Mirrors the TypeScript `ppIter()` helper.
pub fn pp_iter(iter: impl IntoIterator<Item = NodeId>, ctx: &ASTContext) -> String {
    let parts: Vec<String> = iter.into_iter().map(|id| pp(id, ctx)).collect();
    format!("[{}]", parts.join(","))
}

/// Pretty-print a HashSet of node IDs: `"{pp(a), pp(b)}"`.
///
/// Mirrors the TypeScript `ppSet()` helper.
pub fn pp_set(set: &HashSet<NodeId>, ctx: &ASTContext) -> String {
    let parts: Vec<String> = set.iter().map(|&id| pp(id, ctx)).collect();
    format!("{{{}}}", parts.join(","))
}

/// Pretty-print a HashMap of string keys to node ID values: `"{key1: pp(val1), key2: pp(val2)}"`.
///
/// Mirrors the TypeScript `ppMap()` helper.
pub fn pp_map(map: &HashMap<String, NodeId>, ctx: &ASTContext) -> String {
    let parts: Vec<String> = map
        .iter()
        .map(|(k, &v)| format!("{}:{}", k, pp(v, ctx)))
        .collect();
    format!("{{{}}}", parts.join(","))
}

/// Pretty-print a TypeNode.
///
/// Convenience wrapper that delegates to `TypeNode::pp()`.
pub fn pp_type(t: &TypeNode) -> String {
    t.pp()
}

/// Pretty-print an ASTNode.
fn pp_node(node: &ASTNode, ctx: &ASTContext) -> String {
    match node {
        ASTNode::SourceUnit(n) => format!(
            "SourceUnit#{} ({} children)",
            n.base.id,
            n.children.len()
        ),
        ASTNode::PragmaDirective(n) => {
            format!("PragmaDirective#{}", n.base.id)
        }
        ASTNode::ImportDirective(n) => {
            format!("ImportDirective#{} \"{}\"", n.base.id, n.file)
        }
        ASTNode::ContractDefinition(n) => {
            format!("ContractDefinition#{} {} {}", n.base.id, n.kind, n.name)
        }
        ASTNode::FunctionDefinition(n) => {
            let params = pp_param_list(n.parameters, ctx);
            format!(
                "FunctionDefinition#{} {} {}({})",
                n.base.id, n.kind, n.name, params
            )
        }
        ASTNode::ModifierDefinition(n) => {
            format!("ModifierDefinition#{} {}", n.base.id, n.name)
        }
        ASTNode::VariableDeclaration(n) => {
            format!(
                "VariableDeclaration#{} {} {}",
                n.base.id, n.type_string, n.name
            )
        }
        ASTNode::StructDefinition(n) => {
            format!("StructDefinition#{} {}", n.base.id, n.name)
        }
        ASTNode::EnumDefinition(n) => {
            format!("EnumDefinition#{} {}", n.base.id, n.name)
        }
        ASTNode::EnumValue(n) => {
            format!("EnumValue#{} {}", n.base.id, n.name)
        }
        ASTNode::ErrorDefinition(n) => {
            format!("ErrorDefinition#{} {}", n.base.id, n.name)
        }
        ASTNode::EventDefinition(n) => {
            format!("EventDefinition#{} {}", n.base.id, n.name)
        }
        ASTNode::UserDefinedValueTypeDefinition(n) => {
            format!("UserDefinedValueTypeDefinition#{} {}", n.base.id, n.name)
        }
        ASTNode::Identifier(n) => {
            format!("Identifier#{} \"{}\"", n.base.id, n.name)
        }
        ASTNode::Literal(n) => {
            let val = n
                .value
                .as_deref()
                .unwrap_or(&n.hex_value);
            format!("Literal#{} {} {:?}", n.base.id, n.kind, val)
        }
        ASTNode::BinaryOperation(n) => {
            format!("BinaryOperation#{} {}", n.base.id, n.operator)
        }
        ASTNode::UnaryOperation(n) => {
            format!(
                "UnaryOperation#{} {}{}",
                n.base.id,
                if n.prefix { &n.operator } else { "" },
                if !n.prefix { &n.operator } else { "" }
            )
        }
        ASTNode::Assignment(n) => {
            format!("Assignment#{} {}", n.base.id, n.operator)
        }
        ASTNode::FunctionCall(n) => {
            format!("FunctionCall#{} ({} args)", n.base.id, n.arguments.len())
        }
        ASTNode::MemberAccess(n) => {
            format!("MemberAccess#{} .{}", n.base.id, n.member_name)
        }
        ASTNode::IndexAccess(n) => {
            format!("IndexAccess#{}", n.base.id)
        }
        ASTNode::Return(n) => {
            format!("Return#{}", n.base.id)
        }
        ASTNode::Block(n) => {
            format!("Block#{} ({} stmts)", n.base.id, n.statements.len())
        }
        // Default fallback for all other nodes
        _ => format!("{}#{}", node.node_type(), node.id()),
    }
}

/// Depth-limited AST node formatter.
///
/// Mirrors the TS `ASTNodeFormatter` for structured debug output.
/// Uses serde_json serialization to enumerate ALL fields of every node type
/// automatically, without requiring per-type manual field listing.
///
/// The TS version:
/// 1. Uses `getFieldValues()` to enumerate all fields, skipping internal ones
/// 2. Formats values recursively: ASTNode references as `Type #id`, arrays as `Array(N) [...]`
/// 3. Uses `max_depth` to control child recursion depth
pub struct ASTNodeFormatter<'ctx> {
    ctx: &'ctx ASTContext,
    max_depth: usize,
}

/// Fields to skip in formatted output (internal/structural, shown in the header or irrelevant).
const SKIP_FIELDS: &[&str] = &["id", "src", "nodeType", "base", "raw"];

impl<'ctx> ASTNodeFormatter<'ctx> {
    pub fn new(ctx: &'ctx ASTContext, max_depth: usize) -> Self {
        Self { ctx, max_depth }
    }

    /// Format a node using `max_depth` to limit recursion into children.
    pub fn format(&self, node_id: NodeId) -> String {
        let mut out = String::new();
        self.format_impl(node_id, 0, &mut out);
        out
    }

    fn format_impl(&self, node_id: NodeId, level: usize, out: &mut String) {
        let indent = "    ".repeat(level);
        let node = match self.ctx.locate(node_id) {
            Some(n) => n,
            None => {
                out.push_str(&format!("{indent}<unknown #{node_id}>\n"));
                return;
            }
        };

        // Print node header: "NodeType #id"
        out.push_str(&format!("{indent}{} #{}\n", node.node_type(), node.id()));

        if level >= self.max_depth {
            return;
        }

        // Serialize node to JSON and enumerate fields
        if let Ok(json_val) = serde_json::to_value(node) {
            if let serde_json::Value::Object(map) = json_val {
                // The serde output for an enum is { "VariantName": { fields... } }
                // Get the inner object
                let fields = if map.len() == 1 {
                    map.into_iter()
                        .next()
                        .and_then(|(_, v)| {
                            if let serde_json::Value::Object(inner) = v {
                                Some(inner)
                            } else {
                                None
                            }
                        })
                } else {
                    Some(map)
                };

                if let Some(fields) = fields {
                    let field_indent = "    ".repeat(level + 1);
                    for (key, value) in &fields {
                        if SKIP_FIELDS.contains(&key.as_str()) {
                            continue;
                        }
                        let formatted = self.format_value(value, level + 1);
                        out.push_str(&format!("{field_indent}{key}: {formatted}\n"));
                    }
                }
            }
        }

        // Recurse into children
        let children = node.children_ids();
        if !children.is_empty() {
            let child_indent = "    ".repeat(level + 1);
            out.push_str(&format!("{child_indent}children:\n"));
            for &child_id in &children {
                self.format_impl(child_id, level + 1, out);
            }
        }
    }

    /// Format a JSON value for display, resolving node ID references where possible.
    fn format_value(&self, value: &serde_json::Value, _level: usize) -> String {
        match value {
            serde_json::Value::Null => "null".to_string(),
            serde_json::Value::Bool(b) => b.to_string(),
            serde_json::Value::Number(n) => {
                // Check if this number is a node ID reference
                if let Some(id) = n.as_i64() {
                    if let Some(referenced) = self.ctx.locate(id) {
                        return format!("{} #{}", referenced.node_type(), id);
                    }
                }
                n.to_string()
            }
            serde_json::Value::String(s) => format!("\"{}\"", s),
            serde_json::Value::Array(arr) => {
                if arr.is_empty() {
                    "Array(0) []".to_string()
                } else {
                    let items: Vec<String> = arr
                        .iter()
                        .map(|v| self.format_value(v, _level))
                        .collect();
                    format!("Array({}) [{}]", arr.len(), items.join(", "))
                }
            }
            serde_json::Value::Object(map) => {
                let pairs: Vec<String> = map
                    .iter()
                    .map(|(k, v)| format!("{}: {}", k, self.format_value(v, _level)))
                    .collect();
                format!("{{ {} }}", pairs.join(", "))
            }
        }
    }
}

/// Pretty-print a parameter list.
fn pp_param_list(param_list_id: NodeId, ctx: &ASTContext) -> String {
    match ctx.locate(param_list_id) {
        Some(ASTNode::ParameterList(pl)) => pl
            .parameters
            .iter()
            .filter_map(|&id| {
                if let Some(ASTNode::VariableDeclaration(vd)) = ctx.locate(id) {
                    if vd.name.is_empty() {
                        Some(vd.type_string.clone())
                    } else {
                        Some(format!("{} {}", vd.type_string, vd.name))
                    }
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join(", "),
        _ => String::new(),
    }
}
