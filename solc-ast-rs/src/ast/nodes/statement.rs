use super::{Documentation, NodeBase};
use crate::ast::node_id::NodeId;
use serde::{Deserialize, Serialize};

/// Block statement (sequence of statements within `{}`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Dangling documentation (NatSpec at end of block, after all statements).
    #[serde(default)]
    pub dangling_documentation: Option<Documentation>,
    /// Child statement node IDs.
    pub statements: Vec<NodeId>,
}

/// Expression statement (an expression used as a statement).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpressionStatement {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// The expression node ID.
    pub expression: NodeId,
}

/// If statement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IfStatement {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Condition expression node ID.
    pub condition: NodeId,
    /// True branch statement node ID.
    pub true_body: NodeId,
    /// False branch statement node ID (else clause).
    pub false_body: Option<NodeId>,
}

/// While loop statement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhileStatement {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Condition expression node ID.
    pub condition: NodeId,
    /// Loop body statement node ID.
    pub body: NodeId,
}

/// Do-while loop statement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoWhileStatement {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Condition expression node ID.
    pub condition: NodeId,
    /// Loop body statement node ID.
    pub body: NodeId,
}

/// For loop statement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForStatement {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Initialization statement node ID (VariableDeclarationStatement or ExpressionStatement).
    pub initialization_expression: Option<NodeId>,
    /// Condition expression node ID.
    pub condition: Option<NodeId>,
    /// Loop increment expression node ID (ExpressionStatement).
    pub loop_expression: Option<NodeId>,
    /// Loop body statement node ID.
    pub body: NodeId,
}

/// Break statement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Break {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
}

/// Continue statement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Continue {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
}

/// Return statement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Return {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Return parameters list node ID (the function's return ParameterList).
    pub function_return_parameters: NodeId,
    /// Returned expression node ID.
    pub expression: Option<NodeId>,
}

/// Throw statement (deprecated, Solidity < 0.5.0).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Throw {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
}

/// Emit statement (e.g., `emit Transfer(from, to, amount);`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmitStatement {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Event call (FunctionCall node ID).
    pub event_call: NodeId,
}

/// Revert statement (e.g., `revert CustomError(arg);`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevertStatement {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Error call (FunctionCall node ID).
    pub error_call: NodeId,
}

/// Try-catch statement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TryStatement {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// External call expression (FunctionCall node ID).
    pub external_call: NodeId,
    /// Catch clauses (TryCatchClause node IDs).
    pub clauses: Vec<NodeId>,
}

/// Try-catch clause (success or error handler).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TryCatchClause {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Error name (empty for success clause, "Error" or "Panic" for standard, custom for others).
    pub error_name: String,
    /// Parameters (ParameterList node ID).
    pub parameters: Option<NodeId>,
    /// Clause body (Block node ID).
    pub block: NodeId,
}

/// Variable declaration statement (e.g., `uint256 x = 1;` or `(uint a, uint b) = foo();`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VariableDeclarationStatement {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Assignment targets (node IDs or None for gaps in tuple destructuring).
    pub assignments: Vec<Option<NodeId>>,
    /// Declaration node IDs (VariableDeclaration, None for gaps).
    pub declarations: Vec<Option<NodeId>>,
    /// Initial value expression node ID.
    pub initial_value: Option<NodeId>,
}

/// Inline assembly block.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InlineAssembly {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// External references from Yul to Solidity variables.
    pub external_references: Vec<serde_json::Value>,
    /// Legacy operations string (Solidity < 0.6.0).
    pub operations: Option<String>,
    /// Yul AST root node ID (YulBlock). First-class, unlike TS version.
    pub yul_body: Option<NodeId>,
    /// Assembly flags.
    pub flags: Option<Vec<String>>,
    /// EVM version hint.
    pub evm_version: Option<String>,
}

/// Placeholder statement (`_;` in modifiers).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaceholderStatement {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
}

/// Unchecked block (e.g., `unchecked { ... }`, Solidity >= 0.8.0).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UncheckedBlock {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Dangling documentation (NatSpec at end of unchecked block, after all statements).
    #[serde(default)]
    pub dangling_documentation: Option<Documentation>,
    /// Child statement node IDs.
    pub statements: Vec<NodeId>,
}
