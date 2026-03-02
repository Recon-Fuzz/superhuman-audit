mod declaration;
mod expression;
mod meta;
mod statement;
mod type_name;
mod yul;

pub use declaration::*;
pub use expression::*;
pub use meta::*;
pub use statement::*;
pub use type_name::*;
pub use yul::*;

use crate::ast::node_id::NodeId;
use serde::{Deserialize, Serialize};

// ─── Base Node Data ──────────────────────────────────────────────────────────

/// Common data shared by all AST nodes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeBase {
    /// Unique node ID within the AST context.
    pub id: NodeId,
    /// Source mapping: "offset:length:sourceIndex".
    pub src: String,
    /// Original raw JSON from Solc (stored for fidelity).
    #[serde(skip)]
    pub raw: Option<serde_json::Value>,
    /// Parent node ID (set during tree construction).
    #[serde(skip)]
    pub parent: Option<NodeId>,
}

impl NodeBase {
    pub fn new(id: NodeId, src: String, raw: Option<serde_json::Value>) -> Self {
        Self {
            id,
            src,
            raw,
            parent: None,
        }
    }
}

// ─── Documentation ───────────────────────────────────────────────────────────

/// Documentation that can be either a raw string or a StructuredDocumentation node ID.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Documentation {
    String(String),
    Node(NodeId),
}

// ─── Symbol Alias ────────────────────────────────────────────────────────────

/// A symbol alias in an import directive.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolAlias {
    /// The imported symbol (either a raw ID or an Identifier node ID).
    pub foreign: NodeId,
    /// Local alias name (None if not aliased).
    pub local: Option<String>,
}

// ─── Using-for Customized Operator ───────────────────────────────────────────

/// A customized operator binding in a using-for directive (Solidity 0.8.19+).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsingCustomizedOperator {
    /// The IdentifierPath node ID pointing to the function definition.
    pub definition: NodeId,
    /// The operator string (e.g., "+", "-", "*", etc.).
    pub operator: String,
}

// ─── Using-for Function List Entry ───────────────────────────────────────────

/// An entry in the UsingForDirective's function list.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UsingForFunctionEntry {
    /// A plain IdentifierPath node ID.
    Plain(NodeId),
    /// A customized operator binding.
    Operator(UsingCustomizedOperator),
}

// ─── Master AST Node Enum ────────────────────────────────────────────────────

/// The main AST node enum. Every node type in the Solidity AST (and Yul AST)
/// is represented as a variant. This enables pattern matching and type-safe
/// traversal without dynamic dispatch.
/// Discriminant enum for matching node types without strings.
///
/// Use with `get_children_by_kind()`, `get_closest_parent_by_kind()`, etc.
/// Provides autocomplete-friendly node type matching:
/// ```rust,ignore
/// // Instead of: node.get_children_by_type("FunctionDefinition")
/// // Use:        node.get_children_by_kind(NodeKind::FunctionDefinition)
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeKind {
    // Meta
    SourceUnit,
    PragmaDirective,
    ImportDirective,
    InheritanceSpecifier,
    ModifierInvocation,
    OverrideSpecifier,
    ParameterList,
    StructuredDocumentation,
    UsingForDirective,
    IdentifierPath,
    // Declarations
    ContractDefinition,
    FunctionDefinition,
    ModifierDefinition,
    VariableDeclaration,
    StructDefinition,
    EnumDefinition,
    EnumValue,
    ErrorDefinition,
    EventDefinition,
    UserDefinedValueTypeDefinition,
    // Expressions
    Identifier,
    Literal,
    BinaryOperation,
    UnaryOperation,
    Assignment,
    Conditional,
    FunctionCall,
    FunctionCallOptions,
    MemberAccess,
    IndexAccess,
    IndexRangeAccess,
    NewExpression,
    TupleExpression,
    ElementaryTypeNameExpression,
    // Statements
    Block,
    ExpressionStatement,
    IfStatement,
    WhileStatement,
    DoWhileStatement,
    ForStatement,
    Break,
    Continue,
    Return,
    Throw,
    EmitStatement,
    RevertStatement,
    TryStatement,
    TryCatchClause,
    VariableDeclarationStatement,
    InlineAssembly,
    PlaceholderStatement,
    UncheckedBlock,
    // Type Names
    ElementaryTypeName,
    ArrayTypeName,
    FunctionTypeName,
    Mapping,
    UserDefinedTypeName,
    // Yul
    YulBlock,
    YulLiteral,
    YulIdentifier,
    YulTypedName,
    YulFunctionCall,
    YulVariableDeclaration,
    YulExpressionStatement,
    YulAssignment,
    YulIf,
    YulCase,
    YulSwitch,
    YulContinue,
    YulBreak,
    YulLeave,
    YulForLoop,
    YulFunctionDefinition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "nodeType")]
pub enum ASTNode {
    // ── Meta ──────────────────────────────────────────
    SourceUnit(SourceUnit),
    PragmaDirective(PragmaDirective),
    ImportDirective(ImportDirective),
    InheritanceSpecifier(InheritanceSpecifier),
    ModifierInvocation(ModifierInvocation),
    OverrideSpecifier(OverrideSpecifier),
    ParameterList(ParameterList),
    StructuredDocumentation(StructuredDocumentationNode),
    UsingForDirective(UsingForDirective),
    IdentifierPath(IdentifierPath),

    // ── Declarations ─────────────────────────────────
    ContractDefinition(ContractDefinition),
    FunctionDefinition(FunctionDefinition),
    ModifierDefinition(ModifierDefinition),
    VariableDeclaration(VariableDeclaration),
    StructDefinition(StructDefinition),
    EnumDefinition(EnumDefinition),
    EnumValue(EnumValue),
    ErrorDefinition(ErrorDefinition),
    EventDefinition(EventDefinition),
    UserDefinedValueTypeDefinition(UserDefinedValueTypeDefinition),

    // ── Expressions ──────────────────────────────────
    Identifier(Identifier),
    Literal(Literal),
    BinaryOperation(BinaryOperation),
    UnaryOperation(UnaryOperation),
    Assignment(Assignment),
    Conditional(Conditional),
    FunctionCall(FunctionCall),
    FunctionCallOptions(FunctionCallOptions),
    MemberAccess(MemberAccess),
    IndexAccess(IndexAccess),
    IndexRangeAccess(IndexRangeAccess),
    NewExpression(NewExpression),
    TupleExpression(TupleExpression),
    ElementaryTypeNameExpression(ElementaryTypeNameExpression),

    // ── Statements ───────────────────────────────────
    Block(Block),
    ExpressionStatement(ExpressionStatement),
    IfStatement(IfStatement),
    WhileStatement(WhileStatement),
    DoWhileStatement(DoWhileStatement),
    ForStatement(ForStatement),
    Break(Break),
    Continue(Continue),
    Return(Return),
    Throw(Throw),
    EmitStatement(EmitStatement),
    RevertStatement(RevertStatement),
    TryStatement(TryStatement),
    TryCatchClause(TryCatchClause),
    VariableDeclarationStatement(VariableDeclarationStatement),
    InlineAssembly(InlineAssembly),
    PlaceholderStatement(PlaceholderStatement),
    UncheckedBlock(UncheckedBlock),

    // ── Type Names ───────────────────────────────────
    ElementaryTypeName(ElementaryTypeName),
    ArrayTypeName(ArrayTypeName),
    FunctionTypeName(FunctionTypeName),
    Mapping(Mapping),
    UserDefinedTypeName(UserDefinedTypeName),

    // ── Yul (first-class, unlike TS version) ─────────
    YulBlock(YulBlock),
    YulLiteral(YulLiteral),
    YulIdentifier(YulIdentifier),
    YulTypedName(YulTypedName),
    YulFunctionCall(YulFunctionCall),
    YulVariableDeclaration(YulVariableDeclaration),
    YulExpressionStatement(YulExpressionStatement),
    YulAssignment(YulAssignment),
    YulIf(YulIf),
    YulCase(YulCase),
    YulSwitch(YulSwitch),
    YulContinue(YulContinue),
    YulBreak(YulBreak),
    YulLeave(YulLeave),
    YulForLoop(YulForLoop),
    YulFunctionDefinition(YulFunctionDefinition),
}

impl ASTNode {
    /// Get the base data common to all nodes.
    pub fn base(&self) -> &NodeBase {
        match self {
            // Meta
            ASTNode::SourceUnit(n) => &n.base,
            ASTNode::PragmaDirective(n) => &n.base,
            ASTNode::ImportDirective(n) => &n.base,
            ASTNode::InheritanceSpecifier(n) => &n.base,
            ASTNode::ModifierInvocation(n) => &n.base,
            ASTNode::OverrideSpecifier(n) => &n.base,
            ASTNode::ParameterList(n) => &n.base,
            ASTNode::StructuredDocumentation(n) => &n.base,
            ASTNode::UsingForDirective(n) => &n.base,
            ASTNode::IdentifierPath(n) => &n.base,
            // Declarations
            ASTNode::ContractDefinition(n) => &n.base,
            ASTNode::FunctionDefinition(n) => &n.base,
            ASTNode::ModifierDefinition(n) => &n.base,
            ASTNode::VariableDeclaration(n) => &n.base,
            ASTNode::StructDefinition(n) => &n.base,
            ASTNode::EnumDefinition(n) => &n.base,
            ASTNode::EnumValue(n) => &n.base,
            ASTNode::ErrorDefinition(n) => &n.base,
            ASTNode::EventDefinition(n) => &n.base,
            ASTNode::UserDefinedValueTypeDefinition(n) => &n.base,
            // Expressions
            ASTNode::Identifier(n) => &n.base,
            ASTNode::Literal(n) => &n.base,
            ASTNode::BinaryOperation(n) => &n.base,
            ASTNode::UnaryOperation(n) => &n.base,
            ASTNode::Assignment(n) => &n.base,
            ASTNode::Conditional(n) => &n.base,
            ASTNode::FunctionCall(n) => &n.base,
            ASTNode::FunctionCallOptions(n) => &n.base,
            ASTNode::MemberAccess(n) => &n.base,
            ASTNode::IndexAccess(n) => &n.base,
            ASTNode::IndexRangeAccess(n) => &n.base,
            ASTNode::NewExpression(n) => &n.base,
            ASTNode::TupleExpression(n) => &n.base,
            ASTNode::ElementaryTypeNameExpression(n) => &n.base,
            // Statements
            ASTNode::Block(n) => &n.base,
            ASTNode::ExpressionStatement(n) => &n.base,
            ASTNode::IfStatement(n) => &n.base,
            ASTNode::WhileStatement(n) => &n.base,
            ASTNode::DoWhileStatement(n) => &n.base,
            ASTNode::ForStatement(n) => &n.base,
            ASTNode::Break(n) => &n.base,
            ASTNode::Continue(n) => &n.base,
            ASTNode::Return(n) => &n.base,
            ASTNode::Throw(n) => &n.base,
            ASTNode::EmitStatement(n) => &n.base,
            ASTNode::RevertStatement(n) => &n.base,
            ASTNode::TryStatement(n) => &n.base,
            ASTNode::TryCatchClause(n) => &n.base,
            ASTNode::VariableDeclarationStatement(n) => &n.base,
            ASTNode::InlineAssembly(n) => &n.base,
            ASTNode::PlaceholderStatement(n) => &n.base,
            ASTNode::UncheckedBlock(n) => &n.base,
            // Type Names
            ASTNode::ElementaryTypeName(n) => &n.base,
            ASTNode::ArrayTypeName(n) => &n.base,
            ASTNode::FunctionTypeName(n) => &n.base,
            ASTNode::Mapping(n) => &n.base,
            ASTNode::UserDefinedTypeName(n) => &n.base,
            // Yul
            ASTNode::YulBlock(n) => &n.base,
            ASTNode::YulLiteral(n) => &n.base,
            ASTNode::YulIdentifier(n) => &n.base,
            ASTNode::YulTypedName(n) => &n.base,
            ASTNode::YulFunctionCall(n) => &n.base,
            ASTNode::YulVariableDeclaration(n) => &n.base,
            ASTNode::YulExpressionStatement(n) => &n.base,
            ASTNode::YulAssignment(n) => &n.base,
            ASTNode::YulIf(n) => &n.base,
            ASTNode::YulCase(n) => &n.base,
            ASTNode::YulSwitch(n) => &n.base,
            ASTNode::YulContinue(n) => &n.base,
            ASTNode::YulBreak(n) => &n.base,
            ASTNode::YulLeave(n) => &n.base,
            ASTNode::YulForLoop(n) => &n.base,
            ASTNode::YulFunctionDefinition(n) => &n.base,
        }
    }

    /// Get a mutable reference to the base data.
    pub fn base_mut(&mut self) -> &mut NodeBase {
        match self {
            ASTNode::SourceUnit(n) => &mut n.base,
            ASTNode::PragmaDirective(n) => &mut n.base,
            ASTNode::ImportDirective(n) => &mut n.base,
            ASTNode::InheritanceSpecifier(n) => &mut n.base,
            ASTNode::ModifierInvocation(n) => &mut n.base,
            ASTNode::OverrideSpecifier(n) => &mut n.base,
            ASTNode::ParameterList(n) => &mut n.base,
            ASTNode::StructuredDocumentation(n) => &mut n.base,
            ASTNode::UsingForDirective(n) => &mut n.base,
            ASTNode::IdentifierPath(n) => &mut n.base,
            ASTNode::ContractDefinition(n) => &mut n.base,
            ASTNode::FunctionDefinition(n) => &mut n.base,
            ASTNode::ModifierDefinition(n) => &mut n.base,
            ASTNode::VariableDeclaration(n) => &mut n.base,
            ASTNode::StructDefinition(n) => &mut n.base,
            ASTNode::EnumDefinition(n) => &mut n.base,
            ASTNode::EnumValue(n) => &mut n.base,
            ASTNode::ErrorDefinition(n) => &mut n.base,
            ASTNode::EventDefinition(n) => &mut n.base,
            ASTNode::UserDefinedValueTypeDefinition(n) => &mut n.base,
            ASTNode::Identifier(n) => &mut n.base,
            ASTNode::Literal(n) => &mut n.base,
            ASTNode::BinaryOperation(n) => &mut n.base,
            ASTNode::UnaryOperation(n) => &mut n.base,
            ASTNode::Assignment(n) => &mut n.base,
            ASTNode::Conditional(n) => &mut n.base,
            ASTNode::FunctionCall(n) => &mut n.base,
            ASTNode::FunctionCallOptions(n) => &mut n.base,
            ASTNode::MemberAccess(n) => &mut n.base,
            ASTNode::IndexAccess(n) => &mut n.base,
            ASTNode::IndexRangeAccess(n) => &mut n.base,
            ASTNode::NewExpression(n) => &mut n.base,
            ASTNode::TupleExpression(n) => &mut n.base,
            ASTNode::ElementaryTypeNameExpression(n) => &mut n.base,
            ASTNode::Block(n) => &mut n.base,
            ASTNode::ExpressionStatement(n) => &mut n.base,
            ASTNode::IfStatement(n) => &mut n.base,
            ASTNode::WhileStatement(n) => &mut n.base,
            ASTNode::DoWhileStatement(n) => &mut n.base,
            ASTNode::ForStatement(n) => &mut n.base,
            ASTNode::Break(n) => &mut n.base,
            ASTNode::Continue(n) => &mut n.base,
            ASTNode::Return(n) => &mut n.base,
            ASTNode::Throw(n) => &mut n.base,
            ASTNode::EmitStatement(n) => &mut n.base,
            ASTNode::RevertStatement(n) => &mut n.base,
            ASTNode::TryStatement(n) => &mut n.base,
            ASTNode::TryCatchClause(n) => &mut n.base,
            ASTNode::VariableDeclarationStatement(n) => &mut n.base,
            ASTNode::InlineAssembly(n) => &mut n.base,
            ASTNode::PlaceholderStatement(n) => &mut n.base,
            ASTNode::UncheckedBlock(n) => &mut n.base,
            ASTNode::ElementaryTypeName(n) => &mut n.base,
            ASTNode::ArrayTypeName(n) => &mut n.base,
            ASTNode::FunctionTypeName(n) => &mut n.base,
            ASTNode::Mapping(n) => &mut n.base,
            ASTNode::UserDefinedTypeName(n) => &mut n.base,
            ASTNode::YulBlock(n) => &mut n.base,
            ASTNode::YulLiteral(n) => &mut n.base,
            ASTNode::YulIdentifier(n) => &mut n.base,
            ASTNode::YulTypedName(n) => &mut n.base,
            ASTNode::YulFunctionCall(n) => &mut n.base,
            ASTNode::YulVariableDeclaration(n) => &mut n.base,
            ASTNode::YulExpressionStatement(n) => &mut n.base,
            ASTNode::YulAssignment(n) => &mut n.base,
            ASTNode::YulIf(n) => &mut n.base,
            ASTNode::YulCase(n) => &mut n.base,
            ASTNode::YulSwitch(n) => &mut n.base,
            ASTNode::YulContinue(n) => &mut n.base,
            ASTNode::YulBreak(n) => &mut n.base,
            ASTNode::YulLeave(n) => &mut n.base,
            ASTNode::YulForLoop(n) => &mut n.base,
            ASTNode::YulFunctionDefinition(n) => &mut n.base,
        }
    }

    /// Get the node ID.
    pub fn id(&self) -> NodeId {
        self.base().id
    }

    /// Get the source mapping string.
    pub fn src(&self) -> &str {
        &self.base().src
    }

    /// Get the parent node ID.
    pub fn parent_id(&self) -> Option<NodeId> {
        self.base().parent
    }

    /// Get the node type name (matches Solc's nodeType field).
    pub fn node_type(&self) -> &'static str {
        match self {
            ASTNode::SourceUnit(_) => "SourceUnit",
            ASTNode::PragmaDirective(_) => "PragmaDirective",
            ASTNode::ImportDirective(_) => "ImportDirective",
            ASTNode::InheritanceSpecifier(_) => "InheritanceSpecifier",
            ASTNode::ModifierInvocation(_) => "ModifierInvocation",
            ASTNode::OverrideSpecifier(_) => "OverrideSpecifier",
            ASTNode::ParameterList(_) => "ParameterList",
            ASTNode::StructuredDocumentation(_) => "StructuredDocumentation",
            ASTNode::UsingForDirective(_) => "UsingForDirective",
            ASTNode::IdentifierPath(_) => "IdentifierPath",
            ASTNode::ContractDefinition(_) => "ContractDefinition",
            ASTNode::FunctionDefinition(_) => "FunctionDefinition",
            ASTNode::ModifierDefinition(_) => "ModifierDefinition",
            ASTNode::VariableDeclaration(_) => "VariableDeclaration",
            ASTNode::StructDefinition(_) => "StructDefinition",
            ASTNode::EnumDefinition(_) => "EnumDefinition",
            ASTNode::EnumValue(_) => "EnumValue",
            ASTNode::ErrorDefinition(_) => "ErrorDefinition",
            ASTNode::EventDefinition(_) => "EventDefinition",
            ASTNode::UserDefinedValueTypeDefinition(_) => "UserDefinedValueTypeDefinition",
            ASTNode::Identifier(_) => "Identifier",
            ASTNode::Literal(_) => "Literal",
            ASTNode::BinaryOperation(_) => "BinaryOperation",
            ASTNode::UnaryOperation(_) => "UnaryOperation",
            ASTNode::Assignment(_) => "Assignment",
            ASTNode::Conditional(_) => "Conditional",
            ASTNode::FunctionCall(_) => "FunctionCall",
            ASTNode::FunctionCallOptions(_) => "FunctionCallOptions",
            ASTNode::MemberAccess(_) => "MemberAccess",
            ASTNode::IndexAccess(_) => "IndexAccess",
            ASTNode::IndexRangeAccess(_) => "IndexRangeAccess",
            ASTNode::NewExpression(_) => "NewExpression",
            ASTNode::TupleExpression(_) => "TupleExpression",
            ASTNode::ElementaryTypeNameExpression(_) => "ElementaryTypeNameExpression",
            ASTNode::Block(_) => "Block",
            ASTNode::ExpressionStatement(_) => "ExpressionStatement",
            ASTNode::IfStatement(_) => "IfStatement",
            ASTNode::WhileStatement(_) => "WhileStatement",
            ASTNode::DoWhileStatement(_) => "DoWhileStatement",
            ASTNode::ForStatement(_) => "ForStatement",
            ASTNode::Break(_) => "Break",
            ASTNode::Continue(_) => "Continue",
            ASTNode::Return(_) => "Return",
            ASTNode::Throw(_) => "Throw",
            ASTNode::EmitStatement(_) => "EmitStatement",
            ASTNode::RevertStatement(_) => "RevertStatement",
            ASTNode::TryStatement(_) => "TryStatement",
            ASTNode::TryCatchClause(_) => "TryCatchClause",
            ASTNode::VariableDeclarationStatement(_) => "VariableDeclarationStatement",
            ASTNode::InlineAssembly(_) => "InlineAssembly",
            ASTNode::PlaceholderStatement(_) => "PlaceholderStatement",
            ASTNode::UncheckedBlock(_) => "UncheckedBlock",
            ASTNode::ElementaryTypeName(_) => "ElementaryTypeName",
            ASTNode::ArrayTypeName(_) => "ArrayTypeName",
            ASTNode::FunctionTypeName(_) => "FunctionTypeName",
            ASTNode::Mapping(_) => "Mapping",
            ASTNode::UserDefinedTypeName(_) => "UserDefinedTypeName",
            ASTNode::YulBlock(_) => "YulBlock",
            ASTNode::YulLiteral(_) => "YulLiteral",
            ASTNode::YulIdentifier(_) => "YulIdentifier",
            ASTNode::YulTypedName(_) => "YulTypedName",
            ASTNode::YulFunctionCall(_) => "YulFunctionCall",
            ASTNode::YulVariableDeclaration(_) => "YulVariableDeclaration",
            ASTNode::YulExpressionStatement(_) => "YulExpressionStatement",
            ASTNode::YulAssignment(_) => "YulAssignment",
            ASTNode::YulIf(_) => "YulIf",
            ASTNode::YulCase(_) => "YulCase",
            ASTNode::YulSwitch(_) => "YulSwitch",
            ASTNode::YulContinue(_) => "YulContinue",
            ASTNode::YulBreak(_) => "YulBreak",
            ASTNode::YulLeave(_) => "YulLeave",
            ASTNode::YulForLoop(_) => "YulForLoop",
            ASTNode::YulFunctionDefinition(_) => "YulFunctionDefinition",
        }
    }

    /// Get the typeIdentifier string from this node, if it has one.
    /// Only Expression, VariableDeclaration, and TypeName nodes have type identifiers.
    pub fn type_identifier_str(&self) -> Option<&str> {
        match self {
            // Expressions
            ASTNode::Identifier(n) => n.expr.type_identifier.as_deref(),
            ASTNode::Literal(n) => n.expr.type_identifier.as_deref(),
            ASTNode::BinaryOperation(n) => n.expr.type_identifier.as_deref(),
            ASTNode::UnaryOperation(n) => n.expr.type_identifier.as_deref(),
            ASTNode::Assignment(n) => n.expr.type_identifier.as_deref(),
            ASTNode::Conditional(n) => n.expr.type_identifier.as_deref(),
            ASTNode::FunctionCall(n) => n.expr.type_identifier.as_deref(),
            ASTNode::FunctionCallOptions(n) => n.expr.type_identifier.as_deref(),
            ASTNode::MemberAccess(n) => n.expr.type_identifier.as_deref(),
            ASTNode::IndexAccess(n) => n.expr.type_identifier.as_deref(),
            ASTNode::IndexRangeAccess(n) => n.expr.type_identifier.as_deref(),
            ASTNode::NewExpression(n) => n.expr.type_identifier.as_deref(),
            ASTNode::TupleExpression(n) => n.expr.type_identifier.as_deref(),
            ASTNode::ElementaryTypeNameExpression(n) => n.expr.type_identifier.as_deref(),
            // VariableDeclaration
            ASTNode::VariableDeclaration(n) => n.type_identifier.as_deref(),
            // Type Names
            ASTNode::ElementaryTypeName(n) => n.type_base.type_identifier.as_deref(),
            ASTNode::ArrayTypeName(n) => n.type_base.type_identifier.as_deref(),
            ASTNode::FunctionTypeName(n) => n.type_base.type_identifier.as_deref(),
            ASTNode::Mapping(n) => n.type_base.type_identifier.as_deref(),
            ASTNode::UserDefinedTypeName(n) => n.type_base.type_identifier.as_deref(),
            // All other node types don't have type identifiers
            _ => None,
        }
    }

    /// Get the node kind discriminant (enum-based, autocomplete-friendly).
    ///
    /// Use instead of string-based `node_type()` for type-safe matching:
    /// ```rust,ignore
    /// if node.kind() == NodeKind::FunctionDefinition { ... }
    /// ```
    pub fn kind(&self) -> NodeKind {
        match self {
            ASTNode::SourceUnit(_) => NodeKind::SourceUnit,
            ASTNode::PragmaDirective(_) => NodeKind::PragmaDirective,
            ASTNode::ImportDirective(_) => NodeKind::ImportDirective,
            ASTNode::InheritanceSpecifier(_) => NodeKind::InheritanceSpecifier,
            ASTNode::ModifierInvocation(_) => NodeKind::ModifierInvocation,
            ASTNode::OverrideSpecifier(_) => NodeKind::OverrideSpecifier,
            ASTNode::ParameterList(_) => NodeKind::ParameterList,
            ASTNode::StructuredDocumentation(_) => NodeKind::StructuredDocumentation,
            ASTNode::UsingForDirective(_) => NodeKind::UsingForDirective,
            ASTNode::IdentifierPath(_) => NodeKind::IdentifierPath,
            ASTNode::ContractDefinition(_) => NodeKind::ContractDefinition,
            ASTNode::FunctionDefinition(_) => NodeKind::FunctionDefinition,
            ASTNode::ModifierDefinition(_) => NodeKind::ModifierDefinition,
            ASTNode::VariableDeclaration(_) => NodeKind::VariableDeclaration,
            ASTNode::StructDefinition(_) => NodeKind::StructDefinition,
            ASTNode::EnumDefinition(_) => NodeKind::EnumDefinition,
            ASTNode::EnumValue(_) => NodeKind::EnumValue,
            ASTNode::ErrorDefinition(_) => NodeKind::ErrorDefinition,
            ASTNode::EventDefinition(_) => NodeKind::EventDefinition,
            ASTNode::UserDefinedValueTypeDefinition(_) => NodeKind::UserDefinedValueTypeDefinition,
            ASTNode::Identifier(_) => NodeKind::Identifier,
            ASTNode::Literal(_) => NodeKind::Literal,
            ASTNode::BinaryOperation(_) => NodeKind::BinaryOperation,
            ASTNode::UnaryOperation(_) => NodeKind::UnaryOperation,
            ASTNode::Assignment(_) => NodeKind::Assignment,
            ASTNode::Conditional(_) => NodeKind::Conditional,
            ASTNode::FunctionCall(_) => NodeKind::FunctionCall,
            ASTNode::FunctionCallOptions(_) => NodeKind::FunctionCallOptions,
            ASTNode::MemberAccess(_) => NodeKind::MemberAccess,
            ASTNode::IndexAccess(_) => NodeKind::IndexAccess,
            ASTNode::IndexRangeAccess(_) => NodeKind::IndexRangeAccess,
            ASTNode::NewExpression(_) => NodeKind::NewExpression,
            ASTNode::TupleExpression(_) => NodeKind::TupleExpression,
            ASTNode::ElementaryTypeNameExpression(_) => NodeKind::ElementaryTypeNameExpression,
            ASTNode::Block(_) => NodeKind::Block,
            ASTNode::ExpressionStatement(_) => NodeKind::ExpressionStatement,
            ASTNode::IfStatement(_) => NodeKind::IfStatement,
            ASTNode::WhileStatement(_) => NodeKind::WhileStatement,
            ASTNode::DoWhileStatement(_) => NodeKind::DoWhileStatement,
            ASTNode::ForStatement(_) => NodeKind::ForStatement,
            ASTNode::Break(_) => NodeKind::Break,
            ASTNode::Continue(_) => NodeKind::Continue,
            ASTNode::Return(_) => NodeKind::Return,
            ASTNode::Throw(_) => NodeKind::Throw,
            ASTNode::EmitStatement(_) => NodeKind::EmitStatement,
            ASTNode::RevertStatement(_) => NodeKind::RevertStatement,
            ASTNode::TryStatement(_) => NodeKind::TryStatement,
            ASTNode::TryCatchClause(_) => NodeKind::TryCatchClause,
            ASTNode::VariableDeclarationStatement(_) => NodeKind::VariableDeclarationStatement,
            ASTNode::InlineAssembly(_) => NodeKind::InlineAssembly,
            ASTNode::PlaceholderStatement(_) => NodeKind::PlaceholderStatement,
            ASTNode::UncheckedBlock(_) => NodeKind::UncheckedBlock,
            ASTNode::ElementaryTypeName(_) => NodeKind::ElementaryTypeName,
            ASTNode::ArrayTypeName(_) => NodeKind::ArrayTypeName,
            ASTNode::FunctionTypeName(_) => NodeKind::FunctionTypeName,
            ASTNode::Mapping(_) => NodeKind::Mapping,
            ASTNode::UserDefinedTypeName(_) => NodeKind::UserDefinedTypeName,
            ASTNode::YulBlock(_) => NodeKind::YulBlock,
            ASTNode::YulLiteral(_) => NodeKind::YulLiteral,
            ASTNode::YulIdentifier(_) => NodeKind::YulIdentifier,
            ASTNode::YulTypedName(_) => NodeKind::YulTypedName,
            ASTNode::YulFunctionCall(_) => NodeKind::YulFunctionCall,
            ASTNode::YulVariableDeclaration(_) => NodeKind::YulVariableDeclaration,
            ASTNode::YulExpressionStatement(_) => NodeKind::YulExpressionStatement,
            ASTNode::YulAssignment(_) => NodeKind::YulAssignment,
            ASTNode::YulIf(_) => NodeKind::YulIf,
            ASTNode::YulCase(_) => NodeKind::YulCase,
            ASTNode::YulSwitch(_) => NodeKind::YulSwitch,
            ASTNode::YulContinue(_) => NodeKind::YulContinue,
            ASTNode::YulBreak(_) => NodeKind::YulBreak,
            ASTNode::YulLeave(_) => NodeKind::YulLeave,
            ASTNode::YulForLoop(_) => NodeKind::YulForLoop,
            ASTNode::YulFunctionDefinition(_) => NodeKind::YulFunctionDefinition,
        }
    }

    /// Check if this node matches a given kind.
    pub fn is_kind(&self, kind: NodeKind) -> bool {
        self.kind() == kind
    }

    /// Get the source location parsed from the `src` field.
    ///
    /// Mirrors TS `ASTNode.sourceInfo` getter.
    pub fn source_info(&self) -> Option<crate::misc::SourceLocation> {
        crate::misc::SourceLocation::parse(self.src())
    }

    /// Extract the source fragment for this node from the given source bytes.
    ///
    /// Mirrors TS `ASTNode.extractSourceFragment(source)`.
    pub fn extract_source_fragment<'a>(&self, source: &'a [u8]) -> Option<&'a [u8]> {
        let loc = self.source_info()?;
        let start = loc.offset;
        let end = start + loc.length;
        if end <= source.len() {
            Some(&source[start..end])
        } else {
            None
        }
    }

    /// Get all field values as key-value pairs.
    ///
    /// Mirrors TS `ASTNode.getFieldValues()`. Returns a JSON representation
    /// of the node's fields (since Rust can't introspect struct fields at runtime,
    /// we serialize to serde_json::Value).
    pub fn get_field_values(&self) -> serde_json::Value {
        // Use serde serialization to get all fields
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }

    /// Check if this node is of a specific type.
    ///
    /// Convenience for pattern matching against `node.node_type() == type_str`.
    pub fn is_type(&self, type_str: &str) -> bool {
        self.node_type() == type_str
    }

    /// Check if this node is an expression node.
    pub fn is_expression(&self) -> bool {
        matches!(
            self,
            ASTNode::Identifier(_)
                | ASTNode::Literal(_)
                | ASTNode::BinaryOperation(_)
                | ASTNode::UnaryOperation(_)
                | ASTNode::Assignment(_)
                | ASTNode::Conditional(_)
                | ASTNode::FunctionCall(_)
                | ASTNode::FunctionCallOptions(_)
                | ASTNode::MemberAccess(_)
                | ASTNode::IndexAccess(_)
                | ASTNode::IndexRangeAccess(_)
                | ASTNode::NewExpression(_)
                | ASTNode::TupleExpression(_)
                | ASTNode::ElementaryTypeNameExpression(_)
        )
    }

    /// Check if this node is a statement node.
    pub fn is_statement(&self) -> bool {
        matches!(
            self,
            ASTNode::Block(_)
                | ASTNode::ExpressionStatement(_)
                | ASTNode::IfStatement(_)
                | ASTNode::WhileStatement(_)
                | ASTNode::DoWhileStatement(_)
                | ASTNode::ForStatement(_)
                | ASTNode::Break(_)
                | ASTNode::Continue(_)
                | ASTNode::Return(_)
                | ASTNode::Throw(_)
                | ASTNode::EmitStatement(_)
                | ASTNode::RevertStatement(_)
                | ASTNode::TryStatement(_)
                | ASTNode::TryCatchClause(_)
                | ASTNode::VariableDeclarationStatement(_)
                | ASTNode::InlineAssembly(_)
                | ASTNode::PlaceholderStatement(_)
                | ASTNode::UncheckedBlock(_)
        )
    }

    /// Check if this node is a declaration node.
    pub fn is_declaration(&self) -> bool {
        matches!(
            self,
            ASTNode::ContractDefinition(_)
                | ASTNode::FunctionDefinition(_)
                | ASTNode::ModifierDefinition(_)
                | ASTNode::VariableDeclaration(_)
                | ASTNode::StructDefinition(_)
                | ASTNode::EnumDefinition(_)
                | ASTNode::EnumValue(_)
                | ASTNode::ErrorDefinition(_)
                | ASTNode::EventDefinition(_)
                | ASTNode::UserDefinedValueTypeDefinition(_)
        )
    }

    /// Check if this node is a type name node.
    pub fn is_type_name(&self) -> bool {
        matches!(
            self,
            ASTNode::ElementaryTypeName(_)
                | ASTNode::ArrayTypeName(_)
                | ASTNode::FunctionTypeName(_)
                | ASTNode::Mapping(_)
                | ASTNode::UserDefinedTypeName(_)
        )
    }

    /// Check if this node is a Yul node.
    pub fn is_yul(&self) -> bool {
        matches!(
            self,
            ASTNode::YulBlock(_)
                | ASTNode::YulLiteral(_)
                | ASTNode::YulIdentifier(_)
                | ASTNode::YulTypedName(_)
                | ASTNode::YulFunctionCall(_)
                | ASTNode::YulVariableDeclaration(_)
                | ASTNode::YulExpressionStatement(_)
                | ASTNode::YulAssignment(_)
                | ASTNode::YulIf(_)
                | ASTNode::YulCase(_)
                | ASTNode::YulSwitch(_)
                | ASTNode::YulContinue(_)
                | ASTNode::YulBreak(_)
                | ASTNode::YulLeave(_)
                | ASTNode::YulForLoop(_)
                | ASTNode::YulFunctionDefinition(_)
        )
    }

    /// Get the name of this node, if it has one.
    pub fn name(&self) -> Option<&str> {
        match self {
            ASTNode::SourceUnit(n) => Some(&n.absolute_path),
            ASTNode::ContractDefinition(n) => Some(&n.name),
            ASTNode::FunctionDefinition(n) => Some(&n.name),
            ASTNode::ModifierDefinition(n) => Some(&n.name),
            ASTNode::VariableDeclaration(n) => Some(&n.name),
            ASTNode::StructDefinition(n) => Some(&n.name),
            ASTNode::EnumDefinition(n) => Some(&n.name),
            ASTNode::EnumValue(n) => Some(&n.name),
            ASTNode::ErrorDefinition(n) => Some(&n.name),
            ASTNode::EventDefinition(n) => Some(&n.name),
            ASTNode::UserDefinedValueTypeDefinition(n) => Some(&n.name),
            ASTNode::Identifier(n) => Some(&n.name),
            ASTNode::IdentifierPath(n) => Some(&n.name),
            ASTNode::MemberAccess(n) => Some(&n.member_name),
            ASTNode::YulIdentifier(n) => Some(&n.name),
            ASTNode::YulTypedName(n) => Some(&n.name),
            ASTNode::YulFunctionDefinition(n) => Some(&n.name),
            _ => None,
        }
    }

    /// Collect all direct children node IDs of this node.
    pub fn children_ids(&self) -> Vec<NodeId> {
        match self {
            // Meta
            ASTNode::SourceUnit(n) => n.children.clone(),
            ASTNode::PragmaDirective(_) => vec![],
            ASTNode::ImportDirective(n) => n.symbol_aliases.iter().map(|a| a.foreign).collect(),
            ASTNode::InheritanceSpecifier(n) => {
                let mut ids = vec![n.base_type];
                ids.extend_from_slice(&n.arguments);
                ids
            }
            ASTNode::ModifierInvocation(n) => {
                let mut ids = vec![n.modifier_name];
                ids.extend_from_slice(&n.arguments);
                ids
            }
            ASTNode::OverrideSpecifier(n) => n.overrides.clone(),
            ASTNode::ParameterList(n) => n.parameters.clone(),
            ASTNode::StructuredDocumentation(_) => vec![],
            ASTNode::UsingForDirective(n) => {
                let mut ids = Vec::new();
                if let Some(lib) = n.library_name {
                    ids.push(lib);
                }
                if let Some(ref fns) = n.function_list {
                    for entry in fns {
                        match entry {
                            UsingForFunctionEntry::Plain(id) => ids.push(*id),
                            UsingForFunctionEntry::Operator(op) => ids.push(op.definition),
                        }
                    }
                }
                if let Some(tn) = n.type_name {
                    ids.push(tn);
                }
                ids
            }
            ASTNode::IdentifierPath(_) => vec![],

            // Declarations
            ASTNode::ContractDefinition(n) => {
                let mut ids = Vec::new();
                if let Some(Documentation::Node(doc_id)) = &n.documentation {
                    ids.push(*doc_id);
                }
                ids.extend_from_slice(&n.children);
                ids
            }
            ASTNode::FunctionDefinition(n) => {
                let mut ids = Vec::new();
                if let Some(Documentation::Node(doc_id)) = &n.documentation {
                    ids.push(*doc_id);
                }
                ids.push(n.parameters);
                if let Some(ov) = n.override_specifier {
                    ids.push(ov);
                }
                ids.extend_from_slice(&n.modifiers);
                ids.push(n.return_parameters);
                if let Some(body) = n.body {
                    ids.push(body);
                }
                ids
            }
            ASTNode::ModifierDefinition(n) => {
                let mut ids = Vec::new();
                if let Some(Documentation::Node(doc_id)) = &n.documentation {
                    ids.push(*doc_id);
                }
                ids.push(n.parameters);
                if let Some(ov) = n.override_specifier {
                    ids.push(ov);
                }
                if let Some(body) = n.body {
                    ids.push(body);
                }
                ids
            }
            ASTNode::VariableDeclaration(n) => {
                let mut ids = Vec::new();
                if let Some(Documentation::Node(doc_id)) = &n.documentation {
                    ids.push(*doc_id);
                }
                if let Some(tn) = n.type_name {
                    ids.push(tn);
                }
                if let Some(ov) = n.override_specifier {
                    ids.push(ov);
                }
                if let Some(val) = n.value {
                    ids.push(val);
                }
                ids
            }
            ASTNode::StructDefinition(n) => {
                let mut ids = Vec::new();
                if let Some(Documentation::Node(doc_id)) = &n.documentation {
                    ids.push(*doc_id);
                }
                ids.extend_from_slice(&n.members);
                ids
            }
            ASTNode::EnumDefinition(n) => {
                let mut ids = Vec::new();
                if let Some(Documentation::Node(doc_id)) = &n.documentation {
                    ids.push(*doc_id);
                }
                ids.extend_from_slice(&n.members);
                ids
            }
            ASTNode::EnumValue(_) => vec![],
            ASTNode::ErrorDefinition(n) => {
                let mut ids = Vec::new();
                if let Some(Documentation::Node(doc_id)) = &n.documentation {
                    ids.push(*doc_id);
                }
                ids.push(n.parameters);
                ids
            }
            ASTNode::EventDefinition(n) => {
                let mut ids = Vec::new();
                if let Some(Documentation::Node(doc_id)) = &n.documentation {
                    ids.push(*doc_id);
                }
                ids.push(n.parameters);
                ids
            }
            ASTNode::UserDefinedValueTypeDefinition(n) => vec![n.underlying_type],

            // Expressions
            ASTNode::Identifier(_) => vec![],
            ASTNode::Literal(_) => vec![],
            ASTNode::BinaryOperation(n) => vec![n.left_expression, n.right_expression],
            ASTNode::UnaryOperation(n) => vec![n.sub_expression],
            ASTNode::Assignment(n) => vec![n.left_hand_side, n.right_hand_side],
            ASTNode::Conditional(n) => {
                vec![n.condition, n.true_expression, n.false_expression]
            }
            ASTNode::FunctionCall(n) => {
                let mut ids = vec![n.expression];
                ids.extend_from_slice(&n.arguments);
                ids
            }
            ASTNode::FunctionCallOptions(n) => {
                let mut ids = vec![n.expression];
                ids.extend(n.options.values().copied());
                ids
            }
            ASTNode::MemberAccess(n) => vec![n.expression],
            ASTNode::IndexAccess(n) => {
                let mut ids = vec![n.base_expression];
                if let Some(idx) = n.index_expression {
                    ids.push(idx);
                }
                ids
            }
            ASTNode::IndexRangeAccess(n) => {
                let mut ids = vec![n.base_expression];
                if let Some(s) = n.start_expression {
                    ids.push(s);
                }
                if let Some(e) = n.end_expression {
                    ids.push(e);
                }
                ids
            }
            ASTNode::NewExpression(n) => vec![n.type_name],
            ASTNode::TupleExpression(n) => n.components.iter().filter_map(|c| *c).collect(),
            ASTNode::ElementaryTypeNameExpression(n) => {
                if let ElementaryTypeNameOrString::Node(id) = &n.type_name {
                    vec![*id]
                } else {
                    vec![]
                }
            }

            // Statements
            ASTNode::Block(n) => n.statements.clone(),
            ASTNode::ExpressionStatement(n) => vec![n.expression],
            ASTNode::IfStatement(n) => {
                let mut ids = vec![n.condition, n.true_body];
                if let Some(fb) = n.false_body {
                    ids.push(fb);
                }
                ids
            }
            ASTNode::WhileStatement(n) => vec![n.condition, n.body],
            ASTNode::DoWhileStatement(n) => vec![n.condition, n.body],
            ASTNode::ForStatement(n) => {
                let mut ids = Vec::new();
                if let Some(init) = n.initialization_expression {
                    ids.push(init);
                }
                if let Some(cond) = n.condition {
                    ids.push(cond);
                }
                if let Some(loop_expr) = n.loop_expression {
                    ids.push(loop_expr);
                }
                ids.push(n.body);
                ids
            }
            ASTNode::Break(_) => vec![],
            ASTNode::Continue(_) => vec![],
            ASTNode::Return(n) => {
                let mut ids = Vec::new();
                if let Some(expr) = n.expression {
                    ids.push(expr);
                }
                ids
            }
            ASTNode::Throw(_) => vec![],
            ASTNode::EmitStatement(n) => vec![n.event_call],
            ASTNode::RevertStatement(n) => vec![n.error_call],
            ASTNode::TryStatement(n) => {
                let mut ids = vec![n.external_call];
                ids.extend_from_slice(&n.clauses);
                ids
            }
            ASTNode::TryCatchClause(n) => {
                let mut ids = Vec::new();
                if let Some(params) = n.parameters {
                    ids.push(params);
                }
                ids.push(n.block);
                ids
            }
            ASTNode::VariableDeclarationStatement(n) => {
                let mut ids: Vec<NodeId> = n.declarations.iter().filter_map(|d| *d).collect();
                if let Some(val) = n.initial_value {
                    ids.push(val);
                }
                ids
            }
            ASTNode::InlineAssembly(n) => {
                if let Some(yul) = n.yul_body {
                    vec![yul]
                } else {
                    vec![]
                }
            }
            ASTNode::PlaceholderStatement(_) => vec![],
            ASTNode::UncheckedBlock(n) => n.statements.clone(),

            // Type Names
            ASTNode::ElementaryTypeName(_) => vec![],
            ASTNode::ArrayTypeName(n) => {
                let mut ids = vec![n.base_type];
                if let Some(len) = n.length {
                    ids.push(len);
                }
                ids
            }
            ASTNode::FunctionTypeName(n) => {
                vec![n.parameter_types, n.return_parameter_types]
            }
            ASTNode::Mapping(n) => vec![n.key_type, n.value_type],
            ASTNode::UserDefinedTypeName(n) => {
                if let Some(path) = n.path {
                    vec![path]
                } else {
                    vec![]
                }
            }

            // Yul (first-class children tracking)
            ASTNode::YulBlock(n) => n.statements.clone(),
            ASTNode::YulLiteral(_) => vec![],
            ASTNode::YulIdentifier(_) => vec![],
            ASTNode::YulTypedName(_) => vec![],
            ASTNode::YulFunctionCall(n) => {
                let mut ids = vec![n.function_name];
                ids.extend_from_slice(&n.arguments);
                ids
            }
            ASTNode::YulVariableDeclaration(n) => {
                let mut ids = n.variables.clone();
                if let Some(val) = n.value {
                    ids.push(val);
                }
                ids
            }
            ASTNode::YulExpressionStatement(n) => vec![n.expression],
            ASTNode::YulAssignment(n) => {
                let mut ids = n.variable_names.clone();
                ids.push(n.value);
                ids
            }
            ASTNode::YulIf(n) => vec![n.condition, n.body],
            ASTNode::YulCase(n) => {
                let mut ids = Vec::new();
                if let YulCaseValue::Node(v) = &n.value {
                    ids.push(*v);
                }
                ids.push(n.body);
                ids
            }
            ASTNode::YulSwitch(n) => {
                let mut ids = vec![n.expression];
                ids.extend_from_slice(&n.cases);
                ids
            }
            ASTNode::YulContinue(_) => vec![],
            ASTNode::YulBreak(_) => vec![],
            ASTNode::YulLeave(_) => vec![],
            ASTNode::YulForLoop(n) => vec![n.pre, n.condition, n.post, n.body],
            ASTNode::YulFunctionDefinition(n) => {
                let mut ids = Vec::new();
                ids.extend_from_slice(&n.parameters);
                ids.extend_from_slice(&n.return_variables);
                ids.push(n.body);
                ids
            }
        }
    }

    /// Get mutable access to the primary ordered children list, if the node has one.
    ///
    /// Returns `Some(&mut Vec<NodeId>)` for container nodes (SourceUnit, Block,
    /// ContractDefinition, UncheckedBlock, ParameterList, OverrideSpecifier, YulBlock).
    /// Returns `None` for all other node types.
    pub fn children_ids_mut(&mut self) -> Option<&mut Vec<NodeId>> {
        match self {
            ASTNode::SourceUnit(n) => Some(&mut n.children),
            ASTNode::ContractDefinition(n) => Some(&mut n.children),
            ASTNode::Block(n) => Some(&mut n.statements),
            ASTNode::UncheckedBlock(n) => Some(&mut n.statements),
            ASTNode::ParameterList(n) => Some(&mut n.parameters),
            ASTNode::OverrideSpecifier(n) => Some(&mut n.overrides),
            ASTNode::YulBlock(n) => Some(&mut n.statements),
            _ => None,
        }
    }

    /// Remove a child ID from ALL child fields of this node.
    ///
    /// Searches every field that can hold child IDs (Vec<NodeId>, Option<NodeId>,
    /// Vec<Option<NodeId>>) and removes/clears the first match found.
    /// Returns `true` if the child was found and removed.
    pub fn remove_child_id(&mut self, child_id: NodeId) -> bool {
        // Helper: remove from Vec<NodeId>
        fn remove_from_vec(vec: &mut Vec<NodeId>, id: NodeId) -> bool {
            if let Some(pos) = vec.iter().position(|v| *v == id) {
                vec.remove(pos);
                true
            } else {
                false
            }
        }
        // Helper: clear an Option<NodeId>
        fn clear_opt(opt: &mut Option<NodeId>, id: NodeId) -> bool {
            if *opt == Some(id) {
                *opt = None;
                true
            } else {
                false
            }
        }
        // Helper: clear in Vec<Option<NodeId>>
        fn clear_in_opt_vec(vec: &mut [Option<NodeId>], id: NodeId) -> bool {
            if let Some(pos) = vec.iter().position(|v| *v == Some(id)) {
                vec[pos] = None;
                true
            } else {
                false
            }
        }

        match self {
            // Container nodes — remove from primary children list
            ASTNode::SourceUnit(n) => remove_from_vec(&mut n.children, child_id),
            ASTNode::ContractDefinition(n) => remove_from_vec(&mut n.children, child_id),
            ASTNode::Block(n) => remove_from_vec(&mut n.statements, child_id),
            ASTNode::UncheckedBlock(n) => remove_from_vec(&mut n.statements, child_id),
            ASTNode::ParameterList(n) => remove_from_vec(&mut n.parameters, child_id),
            ASTNode::OverrideSpecifier(n) => remove_from_vec(&mut n.overrides, child_id),
            ASTNode::YulBlock(n) => remove_from_vec(&mut n.statements, child_id),

            // Expressions
            ASTNode::FunctionCall(n) => remove_from_vec(&mut n.arguments, child_id),
            ASTNode::TupleExpression(n) => clear_in_opt_vec(&mut n.components, child_id),
            ASTNode::IndexAccess(n) => clear_opt(&mut n.index_expression, child_id),
            ASTNode::IndexRangeAccess(n) => {
                clear_opt(&mut n.start_expression, child_id)
                    || clear_opt(&mut n.end_expression, child_id)
            }

            // Statements
            ASTNode::IfStatement(n) => clear_opt(&mut n.false_body, child_id),
            ASTNode::ForStatement(n) => {
                clear_opt(&mut n.initialization_expression, child_id)
                    || clear_opt(&mut n.condition, child_id)
                    || clear_opt(&mut n.loop_expression, child_id)
            }
            ASTNode::Return(n) => clear_opt(&mut n.expression, child_id),
            ASTNode::TryStatement(n) => remove_from_vec(&mut n.clauses, child_id),
            ASTNode::TryCatchClause(n) => clear_opt(&mut n.parameters, child_id),
            ASTNode::VariableDeclarationStatement(n) => {
                clear_in_opt_vec(&mut n.declarations, child_id)
                    || clear_opt(&mut n.initial_value, child_id)
            }
            ASTNode::InlineAssembly(n) => clear_opt(&mut n.yul_body, child_id),

            // Declarations
            ASTNode::FunctionDefinition(n) => {
                clear_opt(&mut n.override_specifier, child_id)
                    || remove_from_vec(&mut n.modifiers, child_id)
                    || clear_opt(&mut n.body, child_id)
            }
            ASTNode::ModifierDefinition(n) => {
                clear_opt(&mut n.override_specifier, child_id)
                    || clear_opt(&mut n.body, child_id)
            }
            ASTNode::VariableDeclaration(n) => {
                clear_opt(&mut n.type_name, child_id)
                    || clear_opt(&mut n.override_specifier, child_id)
                    || clear_opt(&mut n.value, child_id)
            }
            ASTNode::StructDefinition(n) => remove_from_vec(&mut n.members, child_id),
            ASTNode::EnumDefinition(n) => remove_from_vec(&mut n.members, child_id),

            // Meta
            ASTNode::InheritanceSpecifier(n) => remove_from_vec(&mut n.arguments, child_id),
            ASTNode::ModifierInvocation(n) => remove_from_vec(&mut n.arguments, child_id),

            // Type names
            ASTNode::ArrayTypeName(n) => clear_opt(&mut n.length, child_id),
            ASTNode::UserDefinedTypeName(n) => clear_opt(&mut n.path, child_id),

            // Yul
            ASTNode::YulFunctionCall(n) => remove_from_vec(&mut n.arguments, child_id),
            ASTNode::YulVariableDeclaration(n) => {
                remove_from_vec(&mut n.variables, child_id)
                    || clear_opt(&mut n.value, child_id)
            }
            ASTNode::YulSwitch(n) => remove_from_vec(&mut n.cases, child_id),
            ASTNode::YulFunctionDefinition(n) => {
                remove_from_vec(&mut n.parameters, child_id)
                    || remove_from_vec(&mut n.return_variables, child_id)
            }

            // All other node types (leaf nodes, required single-child nodes)
            _ => false,
        }
    }

    /// Replace an old child ID with a new one in ALL child fields of this node.
    ///
    /// Searches every field that can hold child IDs and replaces the first match.
    /// Returns `true` if a replacement was made.
    pub fn replace_child_id(&mut self, old_id: NodeId, new_id: NodeId) -> bool {
        // Helper: replace in Option<NodeId>
        fn replace_opt(opt: &mut Option<NodeId>, old: NodeId, new: NodeId) -> bool {
            if *opt == Some(old) {
                *opt = Some(new);
                true
            } else {
                false
            }
        }
        // Helper: replace in Vec<NodeId>
        fn replace_vec(vec: &mut [NodeId], old: NodeId, new: NodeId) -> bool {
            if let Some(pos) = vec.iter().position(|id| *id == old) {
                vec[pos] = new;
                true
            } else {
                false
            }
        }
        // Helper: replace in Vec<Option<NodeId>>
        fn replace_opt_vec(vec: &mut [Option<NodeId>], old: NodeId, new: NodeId) -> bool {
            if let Some(pos) = vec.iter().position(|id| *id == Some(old)) {
                vec[pos] = Some(new);
                true
            } else {
                false
            }
        }

        match self {
            // Container nodes
            ASTNode::SourceUnit(n) => replace_vec(&mut n.children, old_id, new_id),
            ASTNode::ContractDefinition(n) => replace_vec(&mut n.children, old_id, new_id),
            ASTNode::Block(n) => replace_vec(&mut n.statements, old_id, new_id),
            ASTNode::UncheckedBlock(n) => replace_vec(&mut n.statements, old_id, new_id),
            ASTNode::ParameterList(n) => replace_vec(&mut n.parameters, old_id, new_id),
            ASTNode::OverrideSpecifier(n) => replace_vec(&mut n.overrides, old_id, new_id),
            ASTNode::YulBlock(n) => replace_vec(&mut n.statements, old_id, new_id),

            // Expressions
            ASTNode::BinaryOperation(n) => {
                if n.left_expression == old_id {
                    n.left_expression = new_id;
                    true
                } else if n.right_expression == old_id {
                    n.right_expression = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::UnaryOperation(n) => {
                if n.sub_expression == old_id {
                    n.sub_expression = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::Assignment(n) => {
                if n.left_hand_side == old_id {
                    n.left_hand_side = new_id;
                    true
                } else if n.right_hand_side == old_id {
                    n.right_hand_side = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::Conditional(n) => {
                if n.condition == old_id {
                    n.condition = new_id;
                    return true;
                }
                if n.true_expression == old_id {
                    n.true_expression = new_id;
                    return true;
                }
                if n.false_expression == old_id {
                    n.false_expression = new_id;
                    return true;
                }
                false
            }
            ASTNode::FunctionCall(n) => {
                if n.expression == old_id {
                    n.expression = new_id;
                    return true;
                }
                replace_vec(&mut n.arguments, old_id, new_id)
            }
            ASTNode::FunctionCallOptions(n) => {
                if n.expression == old_id {
                    n.expression = new_id;
                    return true;
                }
                for val in n.options.values_mut() {
                    if *val == old_id {
                        *val = new_id;
                        return true;
                    }
                }
                false
            }
            ASTNode::MemberAccess(n) => {
                if n.expression == old_id {
                    n.expression = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::IndexAccess(n) => {
                if n.base_expression == old_id {
                    n.base_expression = new_id;
                    return true;
                }
                replace_opt(&mut n.index_expression, old_id, new_id)
            }
            ASTNode::IndexRangeAccess(n) => {
                if n.base_expression == old_id {
                    n.base_expression = new_id;
                    return true;
                }
                replace_opt(&mut n.start_expression, old_id, new_id)
                    || replace_opt(&mut n.end_expression, old_id, new_id)
            }
            ASTNode::NewExpression(n) => {
                if n.type_name == old_id {
                    n.type_name = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::TupleExpression(n) => replace_opt_vec(&mut n.components, old_id, new_id),
            ASTNode::ElementaryTypeNameExpression(n) => {
                if let ElementaryTypeNameOrString::Node(id) = &mut n.type_name {
                    if *id == old_id {
                        *id = new_id;
                        return true;
                    }
                }
                false
            }

            // Statements
            ASTNode::ExpressionStatement(n) => {
                if n.expression == old_id {
                    n.expression = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::IfStatement(n) => {
                if n.condition == old_id {
                    n.condition = new_id;
                    return true;
                }
                if n.true_body == old_id {
                    n.true_body = new_id;
                    return true;
                }
                replace_opt(&mut n.false_body, old_id, new_id)
            }
            ASTNode::WhileStatement(n) => {
                if n.condition == old_id {
                    n.condition = new_id;
                    return true;
                }
                if n.body == old_id {
                    n.body = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::DoWhileStatement(n) => {
                if n.condition == old_id {
                    n.condition = new_id;
                    return true;
                }
                if n.body == old_id {
                    n.body = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::ForStatement(n) => {
                if replace_opt(&mut n.initialization_expression, old_id, new_id) {
                    return true;
                }
                if replace_opt(&mut n.condition, old_id, new_id) {
                    return true;
                }
                if replace_opt(&mut n.loop_expression, old_id, new_id) {
                    return true;
                }
                if n.body == old_id {
                    n.body = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::Return(n) => replace_opt(&mut n.expression, old_id, new_id),
            ASTNode::EmitStatement(n) => {
                if n.event_call == old_id {
                    n.event_call = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::RevertStatement(n) => {
                if n.error_call == old_id {
                    n.error_call = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::TryStatement(n) => {
                if n.external_call == old_id {
                    n.external_call = new_id;
                    return true;
                }
                replace_vec(&mut n.clauses, old_id, new_id)
            }
            ASTNode::TryCatchClause(n) => {
                if replace_opt(&mut n.parameters, old_id, new_id) {
                    return true;
                }
                if n.block == old_id {
                    n.block = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::VariableDeclarationStatement(n) => {
                if replace_opt_vec(&mut n.declarations, old_id, new_id) {
                    return true;
                }
                replace_opt(&mut n.initial_value, old_id, new_id)
            }
            ASTNode::InlineAssembly(n) => replace_opt(&mut n.yul_body, old_id, new_id),

            // Declarations
            ASTNode::FunctionDefinition(n) => {
                if n.parameters == old_id {
                    n.parameters = new_id;
                    return true;
                }
                if n.return_parameters == old_id {
                    n.return_parameters = new_id;
                    return true;
                }
                if replace_opt(&mut n.override_specifier, old_id, new_id) {
                    return true;
                }
                if replace_vec(&mut n.modifiers, old_id, new_id) {
                    return true;
                }
                replace_opt(&mut n.body, old_id, new_id)
            }
            ASTNode::ModifierDefinition(n) => {
                if n.parameters == old_id {
                    n.parameters = new_id;
                    return true;
                }
                if replace_opt(&mut n.override_specifier, old_id, new_id) {
                    return true;
                }
                replace_opt(&mut n.body, old_id, new_id)
            }
            ASTNode::VariableDeclaration(n) => {
                if replace_opt(&mut n.type_name, old_id, new_id) {
                    return true;
                }
                if replace_opt(&mut n.override_specifier, old_id, new_id) {
                    return true;
                }
                replace_opt(&mut n.value, old_id, new_id)
            }
            ASTNode::StructDefinition(n) => replace_vec(&mut n.members, old_id, new_id),
            ASTNode::EnumDefinition(n) => replace_vec(&mut n.members, old_id, new_id),
            ASTNode::ErrorDefinition(n) => {
                if n.parameters == old_id {
                    n.parameters = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::EventDefinition(n) => {
                if n.parameters == old_id {
                    n.parameters = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::UserDefinedValueTypeDefinition(n) => {
                if n.underlying_type == old_id {
                    n.underlying_type = new_id;
                    true
                } else {
                    false
                }
            }

            // Meta
            ASTNode::InheritanceSpecifier(n) => {
                if n.base_type == old_id {
                    n.base_type = new_id;
                    return true;
                }
                replace_vec(&mut n.arguments, old_id, new_id)
            }
            ASTNode::ModifierInvocation(n) => {
                if n.modifier_name == old_id {
                    n.modifier_name = new_id;
                    return true;
                }
                replace_vec(&mut n.arguments, old_id, new_id)
            }
            ASTNode::UsingForDirective(n) => {
                if replace_opt(&mut n.library_name, old_id, new_id) {
                    return true;
                }
                replace_opt(&mut n.type_name, old_id, new_id)
            }

            // Type names
            ASTNode::ArrayTypeName(n) => {
                if n.base_type == old_id {
                    n.base_type = new_id;
                    return true;
                }
                replace_opt(&mut n.length, old_id, new_id)
            }
            ASTNode::FunctionTypeName(n) => {
                if n.parameter_types == old_id {
                    n.parameter_types = new_id;
                    return true;
                }
                if n.return_parameter_types == old_id {
                    n.return_parameter_types = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::Mapping(n) => {
                if n.key_type == old_id {
                    n.key_type = new_id;
                    return true;
                }
                if n.value_type == old_id {
                    n.value_type = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::UserDefinedTypeName(n) => replace_opt(&mut n.path, old_id, new_id),

            // Yul
            ASTNode::YulFunctionCall(n) => {
                if n.function_name == old_id {
                    n.function_name = new_id;
                    return true;
                }
                replace_vec(&mut n.arguments, old_id, new_id)
            }
            ASTNode::YulVariableDeclaration(n) => {
                if replace_vec(&mut n.variables, old_id, new_id) {
                    return true;
                }
                replace_opt(&mut n.value, old_id, new_id)
            }
            ASTNode::YulExpressionStatement(n) => {
                if n.expression == old_id {
                    n.expression = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::YulAssignment(n) => {
                if replace_vec(&mut n.variable_names, old_id, new_id) {
                    return true;
                }
                if n.value == old_id {
                    n.value = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::YulIf(n) => {
                if n.condition == old_id {
                    n.condition = new_id;
                    return true;
                }
                if n.body == old_id {
                    n.body = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::YulCase(n) => {
                if n.body == old_id {
                    n.body = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::YulSwitch(n) => {
                if n.expression == old_id {
                    n.expression = new_id;
                    return true;
                }
                replace_vec(&mut n.cases, old_id, new_id)
            }
            ASTNode::YulForLoop(n) => {
                if n.pre == old_id {
                    n.pre = new_id;
                    return true;
                }
                if n.condition == old_id {
                    n.condition = new_id;
                    return true;
                }
                if n.post == old_id {
                    n.post = new_id;
                    return true;
                }
                if n.body == old_id {
                    n.body = new_id;
                    true
                } else {
                    false
                }
            }
            ASTNode::YulFunctionDefinition(n) => {
                if replace_vec(&mut n.parameters, old_id, new_id) {
                    return true;
                }
                if replace_vec(&mut n.return_variables, old_id, new_id) {
                    return true;
                }
                if n.body == old_id {
                    n.body = new_id;
                    true
                } else {
                    false
                }
            }

            // Leaf nodes
            _ => false,
        }
    }
}
