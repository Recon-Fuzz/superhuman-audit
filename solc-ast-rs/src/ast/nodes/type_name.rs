use super::NodeBase;
use crate::ast::constants::*;
use crate::ast::node_id::NodeId;
use serde::{Deserialize, Serialize};

/// Common data for type name nodes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeNameBase {
    /// Type string, e.g. "uint256".
    pub type_string: String,
    /// Type identifier, e.g. "t_uint256". May be None for legacy ASTs.
    pub type_identifier: Option<String>,
}

/// Elementary type name (e.g., `uint256`, `address`, `bool`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementaryTypeName {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub type_base: TypeNameBase,
    /// Type name string (e.g., "uint256", "address", "bool").
    pub name: String,
    /// State mutability (only meaningful for `address` type: payable/nonpayable).
    pub state_mutability: AddressPayability,
}

/// Array type name (e.g., `uint256[]`, `bytes32[10]`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArrayTypeName {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub type_base: TypeNameBase,
    /// Base element type (TypeName node ID).
    pub base_type: NodeId,
    /// Array length expression node ID (None for dynamic arrays).
    pub length: Option<NodeId>,
}

/// Function type name (e.g., `function(uint) external returns(bool)`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionTypeName {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub type_base: TypeNameBase,
    /// Function visibility.
    pub visibility: FunctionVisibility,
    /// State mutability.
    pub state_mutability: FunctionStateMutability,
    /// Parameter types (ParameterList node ID).
    pub parameter_types: NodeId,
    /// Return parameter types (ParameterList node ID).
    pub return_parameter_types: NodeId,
}

/// Mapping type name (e.g., `mapping(address => uint256)`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mapping {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub type_base: TypeNameBase,
    /// Key type (TypeName node ID).
    pub key_type: NodeId,
    /// Value type (TypeName node ID).
    pub value_type: NodeId,
}

/// User-defined type name (e.g., `MyStruct`, `IERC20`, `ContractName.StructName`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserDefinedTypeName {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub type_base: TypeNameBase,
    /// Type name (may be None for newer Solidity using IdentifierPath).
    pub name: Option<String>,
    /// Referenced declaration node ID.
    pub referenced_declaration: NodeId,
    /// Identifier path node ID (Solidity >= 0.8.0).
    pub path: Option<NodeId>,
}
