use super::{Documentation, NodeBase};
use crate::ast::constants::*;
use crate::ast::node_id::NodeId;
use serde::{Deserialize, Serialize};

/// Contract, library, or interface definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractDefinition {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Contract name.
    pub name: String,
    /// Source range for the name.
    pub name_location: Option<String>,
    /// Scope: SourceUnit ID that contains this contract.
    pub scope: NodeId,
    /// Contract kind (contract/library/interface).
    pub kind: ContractKind,
    /// Whether the contract is abstract.
    pub is_abstract: bool,
    /// Whether all functions are implemented.
    pub fully_implemented: bool,
    /// C3-linearized base contract IDs.
    pub linearized_base_contracts: Vec<NodeId>,
    /// Used error definition IDs.
    pub used_errors: Vec<NodeId>,
    /// Used event definition IDs.
    pub used_events: Vec<NodeId>,
    /// Documentation (string or StructuredDocumentation node ID).
    pub documentation: Option<Documentation>,
    /// Dangling documentation (NatSpec at end of contract body, after all members).
    #[serde(default)]
    pub dangling_documentation: Option<Documentation>,
    /// Base slot expression (for storage layout, Solidity 0.8.20+).
    pub base_slot_expression: Option<NodeId>,
    /// Direct child node IDs (state variables, functions, events, etc.).
    pub children: Vec<NodeId>,
}

/// Function definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionDefinition {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Function name (empty for constructors/fallback/receive).
    pub name: String,
    /// Source range for the name.
    pub name_location: Option<String>,
    /// Scope: ContractDefinition or SourceUnit ID.
    pub scope: NodeId,
    /// Function kind.
    pub kind: FunctionKind,
    /// Whether the function is virtual/overridable.
    pub is_virtual: bool,
    /// Visibility level.
    pub visibility: FunctionVisibility,
    /// State mutability.
    pub state_mutability: FunctionStateMutability,
    /// Whether this is a constructor (legacy field).
    pub is_constructor: bool,
    /// Input parameters (ParameterList node ID).
    pub parameters: NodeId,
    /// Return parameters (ParameterList node ID).
    pub return_parameters: NodeId,
    /// Modifier invocation node IDs.
    pub modifiers: Vec<NodeId>,
    /// Override specifier node ID.
    pub override_specifier: Option<NodeId>,
    /// Function body (Block node ID, None if not implemented).
    pub body: Option<NodeId>,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Computed canonical signature (e.g., "transfer(address,uint256)").
    #[serde(skip)]
    pub signature: Option<String>,
    /// Computed 4-byte selector (keccak256 of signature).
    #[serde(skip)]
    pub selector: Option<[u8; 4]>,
}

impl FunctionDefinition {
    /// Whether the function has an implementation.
    pub fn implemented(&self) -> bool {
        self.body.is_some()
    }
}

/// Modifier definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModifierDefinition {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Modifier name.
    pub name: String,
    /// Source range for the name.
    pub name_location: Option<String>,
    /// Whether the modifier is virtual.
    pub is_virtual: bool,
    /// Visibility.
    pub visibility: String,
    /// Parameters (ParameterList node ID).
    pub parameters: NodeId,
    /// Override specifier node ID.
    pub override_specifier: Option<NodeId>,
    /// Modifier body (Block node ID).
    pub body: Option<NodeId>,
    /// Documentation.
    pub documentation: Option<Documentation>,
}

/// Variable declaration (state variables, local variables, parameters).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VariableDeclaration {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Whether the variable is constant.
    pub constant: bool,
    /// Whether the variable is indexed (events).
    pub indexed: bool,
    /// Variable name.
    pub name: String,
    /// Source range for the name.
    pub name_location: Option<String>,
    /// Scope: containing node ID.
    pub scope: NodeId,
    /// Whether this is a state variable.
    pub state_variable: bool,
    /// Storage location.
    pub storage_location: DataLocation,
    /// Visibility.
    pub visibility: StateVariableVisibility,
    /// Mutability.
    pub mutability: Mutability,
    /// Type string (e.g., "uint256").
    pub type_string: String,
    /// Type identifier (e.g., "t_uint256").
    pub type_identifier: Option<String>,
    /// Type name node ID.
    pub type_name: Option<NodeId>,
    /// Override specifier node ID.
    pub override_specifier: Option<NodeId>,
    /// Initial value expression node ID.
    pub value: Option<NodeId>,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Function selector (for public state variables, Solidity 0.6.8+).
    pub function_selector: Option<String>,
}

/// Struct definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructDefinition {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Struct name.
    pub name: String,
    /// Source range for the name.
    pub name_location: Option<String>,
    /// Scope: ContractDefinition or SourceUnit ID.
    pub scope: NodeId,
    /// Visibility.
    pub visibility: String,
    /// Member VariableDeclaration node IDs.
    pub members: Vec<NodeId>,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Dangling documentation (NatSpec at end of struct body, after all members).
    #[serde(default)]
    pub dangling_documentation: Option<Documentation>,
    /// Canonical name (e.g., "ContractName.StructName").
    pub canonical_name: Option<String>,
}

/// Enum definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnumDefinition {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Enum name.
    pub name: String,
    /// Source range for the name.
    pub name_location: Option<String>,
    /// Member EnumValue node IDs.
    pub members: Vec<NodeId>,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Dangling documentation (NatSpec at end of enum body, after all members).
    #[serde(default)]
    pub dangling_documentation: Option<Documentation>,
    /// Canonical name.
    pub canonical_name: Option<String>,
}

/// A single enum value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnumValue {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Value name.
    pub name: String,
    /// Source range for the name.
    pub name_location: Option<String>,
}

/// Error definition (Solidity >= 0.8.4).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorDefinition {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Error name.
    pub name: String,
    /// Source range for the name.
    pub name_location: Option<String>,
    /// Parameters (ParameterList node ID).
    pub parameters: NodeId,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Error selector (4-byte hex).
    pub error_selector: Option<String>,
    /// Computed canonical signature (e.g., "InsufficientBalance(uint256,uint256)").
    #[serde(skip)]
    pub signature: Option<String>,
    /// Computed 4-byte selector (keccak256 of signature).
    #[serde(skip)]
    pub selector: Option<[u8; 4]>,
}

/// Event definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventDefinition {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Whether the event is anonymous.
    pub anonymous: bool,
    /// Event name.
    pub name: String,
    /// Source range for the name.
    pub name_location: Option<String>,
    /// Parameters (ParameterList node ID).
    pub parameters: NodeId,
    /// Documentation.
    pub documentation: Option<Documentation>,
    /// Event selector (32-byte keccak hash).
    pub event_selector: Option<String>,
    /// Computed canonical signature (e.g., "Transfer(address,address,uint256)").
    #[serde(skip)]
    pub signature: Option<String>,
    /// Computed 32-byte topic (keccak256 of signature).
    #[serde(skip)]
    pub topic: Option<[u8; 32]>,
}

/// User-defined value type definition (Solidity >= 0.8.8).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserDefinedValueTypeDefinition {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Type name.
    pub name: String,
    /// Source range for the name.
    pub name_location: Option<String>,
    /// Underlying elementary type (ElementaryTypeName node ID).
    pub underlying_type: NodeId,
    /// Canonical name.
    pub canonical_name: Option<String>,
}
