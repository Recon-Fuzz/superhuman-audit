use super::NodeBase;
use crate::ast::node_id::NodeId;
use serde::{Deserialize, Serialize};

// ─── Yul Nodes ──────────────────────────────────────────────────────────────
//
// IMPROVEMENT over solc-typed-ast: In the TypeScript version, Yul nodes are
// represented as untyped JSON objects (YulNode interface with `[name: string]: any`).
// Here, each Yul node type is a first-class struct with:
// - A NodeBase (same id/src/raw/parent as Solidity nodes)
// - Typed fields for all properties
// - Full parent/children connectivity through the same ASTContext
// - Type-safe traversal alongside Solidity nodes
//
// This enables the same walk/query/cross-reference operations on Yul code
// that are available for Solidity AST nodes.

/// Yul block (sequence of Yul statements).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YulBlock {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Child statement node IDs.
    pub statements: Vec<NodeId>,
}

/// Yul literal (numbers, strings, booleans in Yul).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YulLiteral {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Literal kind ("number", "string", "bool").
    pub kind: String,
    /// Human-readable value.
    pub value: Option<String>,
    /// Hex-encoded value.
    pub hex_value: Option<String>,
    /// Yul type annotation (e.g., "u256").
    pub yul_type: Option<String>,
}

/// Yul identifier (variable/function reference in Yul).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YulIdentifier {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Identifier name.
    pub name: String,
}

/// Yul typed name (used in variable declarations and function parameters).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YulTypedName {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Variable name.
    pub name: String,
    /// Yul type annotation.
    pub yul_type: Option<String>,
}

/// Yul function call.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YulFunctionCall {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Function name (YulIdentifier node ID).
    pub function_name: NodeId,
    /// Argument node IDs.
    pub arguments: Vec<NodeId>,
}

/// Yul variable declaration (e.g., `let x := 1` or `let x, y := foo()`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YulVariableDeclaration {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Declared variable node IDs (YulTypedName).
    pub variables: Vec<NodeId>,
    /// Initial value expression node ID.
    pub value: Option<NodeId>,
}

/// Yul expression statement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YulExpressionStatement {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Expression node ID.
    pub expression: NodeId,
}

/// Yul assignment (e.g., `x := 1` or `x, y := foo()`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YulAssignment {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Variable names being assigned to (YulIdentifier node IDs).
    pub variable_names: Vec<NodeId>,
    /// Value expression node ID.
    pub value: NodeId,
}

/// Yul if statement (no else clause in Yul).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YulIf {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Condition expression node ID.
    pub condition: NodeId,
    /// Body (YulBlock node ID).
    pub body: NodeId,
}

/// The value of a YulCase (either "default" or a YulLiteral node).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum YulCaseValue {
    /// Default case.
    Default,
    /// Literal value (YulLiteral node ID).
    Node(NodeId),
}

/// Yul switch case.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YulCase {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Case value ("default" or a YulLiteral).
    pub value: YulCaseValue,
    /// Case body (YulBlock node ID).
    pub body: NodeId,
}

/// Yul switch statement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YulSwitch {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Expression being switched on.
    pub expression: NodeId,
    /// Case node IDs (YulCase).
    pub cases: Vec<NodeId>,
}

/// Yul continue statement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YulContinue {
    #[serde(flatten)]
    pub base: NodeBase,
}

/// Yul break statement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YulBreak {
    #[serde(flatten)]
    pub base: NodeBase,
}

/// Yul leave statement (return from Yul function).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YulLeave {
    #[serde(flatten)]
    pub base: NodeBase,
}

/// Yul for loop.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YulForLoop {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Pre-loop block (YulBlock node ID).
    pub pre: NodeId,
    /// Condition expression node ID.
    pub condition: NodeId,
    /// Post-iteration block (YulBlock node ID).
    pub post: NodeId,
    /// Loop body (YulBlock node ID).
    pub body: NodeId,
}

/// Yul function definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YulFunctionDefinition {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Function name.
    pub name: String,
    /// Parameter node IDs (YulTypedName).
    pub parameters: Vec<NodeId>,
    /// Return variable node IDs (YulTypedName).
    pub return_variables: Vec<NodeId>,
    /// Function body (YulBlock node ID).
    pub body: NodeId,
}
