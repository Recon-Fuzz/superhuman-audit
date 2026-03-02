use super::{NodeBase, SymbolAlias, UsingForFunctionEntry};
use crate::ast::node_id::NodeId;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

/// Top-level compilation unit representing a single Solidity source file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceUnit {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Original key in the "sources" map of the compiler output.
    pub source_entry_key: String,
    /// Index in the source list.
    pub source_list_index: i32,
    /// Absolute file path.
    pub absolute_path: String,
    /// Exported symbol names mapped to their node IDs.
    pub exported_symbols: IndexMap<String, Vec<NodeId>>,
    /// SPDX license identifier.
    pub license: Option<String>,
    /// Direct child node IDs (PragmaDirective, ImportDirective, ContractDefinition, etc.).
    pub children: Vec<NodeId>,
}

/// Pragma directive (e.g., `pragma solidity ^0.8.0;`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PragmaDirective {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Pragma literals, e.g. ["solidity", "^", "0.8.0"].
    pub literals: Vec<String>,
}

impl PragmaDirective {
    /// The pragma identifier (first literal), e.g. "solidity".
    pub fn identifier(&self) -> &str {
        self.literals.first().map(|s| s.as_str()).unwrap_or("")
    }

    /// The pragma value (remaining literals joined), e.g. "^0.8.0".
    pub fn value(&self) -> String {
        self.literals[1..].join("")
    }
}

/// Import directive (e.g., `import "./Foo.sol";`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportDirective {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Import file path as written in source.
    pub file: String,
    /// Resolved absolute path.
    pub absolute_path: String,
    /// Unit alias (e.g., in `import "./Foo.sol" as Bar;`, this is "Bar").
    pub unit_alias: String,
    /// Imported symbol aliases.
    pub symbol_aliases: Vec<SymbolAlias>,
    /// Scope: the SourceUnit ID that contains this import.
    pub scope: NodeId,
    /// The imported SourceUnit ID.
    pub source_unit: NodeId,
}

/// Inheritance specifier (e.g., `is ERC20(arg1, arg2)`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InheritanceSpecifier {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Base type: UserDefinedTypeName or IdentifierPath node ID.
    pub base_type: NodeId,
    /// Constructor arguments.
    pub arguments: Vec<NodeId>,
}

/// Modifier invocation (e.g., `onlyOwner` or `initializer(arg)`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModifierInvocation {
    #[serde(flatten)]
    pub base: NodeBase,
    /// The modifier name (Identifier or IdentifierPath node ID).
    pub modifier_name: NodeId,
    /// Invocation arguments.
    pub arguments: Vec<NodeId>,
    /// Kind of invocation (modifier or base constructor specifier).
    pub kind: Option<super::super::constants::ModifierInvocationKind>,
}

/// Override specifier (e.g., `override(A, B)`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverrideSpecifier {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Override target node IDs (UserDefinedTypeName or IdentifierPath).
    pub overrides: Vec<NodeId>,
}

/// Parameter list (wraps a sequence of VariableDeclaration nodes).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParameterList {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Parameter VariableDeclaration node IDs.
    pub parameters: Vec<NodeId>,
}

/// Structured documentation (NatSpec comments, Solidity >= 0.6.3).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuredDocumentationNode {
    #[serde(flatten)]
    pub base: NodeBase,
    /// The documentation text content.
    pub text: String,
}

/// Using-for directive (e.g., `using SafeMath for uint256;`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsingForDirective {
    #[serde(flatten)]
    pub base: NodeBase,
    /// Whether this is a global using-for.
    pub is_global: bool,
    /// Library name (UserDefinedTypeName or IdentifierPath node ID).
    pub library_name: Option<NodeId>,
    /// Function list (Solidity 0.8.19+).
    pub function_list: Option<Vec<UsingForFunctionEntry>>,
    /// Type name the library/functions apply to (None = wildcard *).
    pub type_name: Option<NodeId>,
}

/// Identifier path (e.g., `A.B.C`, Solidity >= 0.8.0).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentifierPath {
    #[serde(flatten)]
    pub base: NodeBase,
    /// The full dotted name (e.g., "A.B.C").
    pub name: String,
    /// The referenced declaration node ID.
    pub referenced_declaration: NodeId,
}
