//! Virtual getter methods (v-prefix) — port of the TS v-prefixed getters.
//!
//! In TypeScript, each AST node has a `requiredContext` property and v-getters
//! that resolve raw NodeId references to actual node references without passing
//! context explicitly. In Rust, we achieve the same ergonomics through the
//! `Ref<'a, T>` wrapper type that bundles a node reference with its context:
//!
//! ```rust,ignore
//! // TypeScript:  node.vCallee
//! // Rust:        ctx.ref_function_call(id)?.v_callee()
//! //              — OR equivalently —
//! //              Ref::new(fc, &ctx).v_callee()
//! ```
//!
//! Each concrete node type also has `(self, ctx)` methods for internal use.
//!
//! The naming convention mirrors the TS version exactly:
//! - `v_referenced_declaration()` → TS `vReferencedDeclaration`
//! - `v_scope()` → TS `vScope`
//! - `v_functions()` → TS `vFunctions`
//! etc.

use std::ops::Deref;

use crate::ast::constants::*;
use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::*;

// ═══════════════════════════════════════════════════════════════════════════
// REF WRAPPER — mirrors TS `requiredContext` pattern
// ═══════════════════════════════════════════════════════════════════════════

/// A reference to an AST node bundled with its context.
///
/// This is the Rust equivalent of the TypeScript pattern where each node has
/// a `requiredContext` property. The `Ref` wrapper lets you call v-getters
/// without explicitly passing the context:
///
/// ```rust,ignore
/// let fc = ctx.ref_function_call(id).unwrap();
/// let callee = fc.v_callee();       // no ctx argument needed
/// let name = fc.v_function_name();   // same as TS: node.vFunctionName
/// fc.arguments;                      // Deref gives access to raw fields
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Ref<'a, T> {
    node: &'a T,
    ctx: &'a ASTContext,
}

impl<'a, T> Ref<'a, T> {
    /// Create a new Ref wrapping a node and its context.
    pub fn new(node: &'a T, ctx: &'a ASTContext) -> Self {
        Self { node, ctx }
    }

    /// Get the underlying context.
    pub fn context(&self) -> &'a ASTContext {
        self.ctx
    }
}

impl<'a, T> Deref for Ref<'a, T> {
    type Target = T;
    fn deref(&self) -> &'a T {
        self.node
    }
}

/// Type aliases for common Ref types.
pub type IdentifierRef<'a> = Ref<'a, Identifier>;
pub type MemberAccessRef<'a> = Ref<'a, MemberAccess>;
pub type IdentifierPathRef<'a> = Ref<'a, IdentifierPath>;
pub type UserDefinedTypeNameRef<'a> = Ref<'a, UserDefinedTypeName>;
pub type FunctionCallRef<'a> = Ref<'a, FunctionCall>;
pub type FunctionCallOptionsRef<'a> = Ref<'a, FunctionCallOptions>;
pub type BinaryOperationRef<'a> = Ref<'a, BinaryOperation>;
pub type UnaryOperationRef<'a> = Ref<'a, UnaryOperation>;
pub type AssignmentRef<'a> = Ref<'a, Assignment>;
pub type ConditionalRef<'a> = Ref<'a, Conditional>;
pub type IndexAccessRef<'a> = Ref<'a, IndexAccess>;
pub type IndexRangeAccessRef<'a> = Ref<'a, IndexRangeAccess>;
pub type NewExpressionRef<'a> = Ref<'a, NewExpression>;
pub type TupleExpressionRef<'a> = Ref<'a, TupleExpression>;
pub type ElementaryTypeNameExpressionRef<'a> = Ref<'a, ElementaryTypeNameExpression>;
pub type ContractDefinitionRef<'a> = Ref<'a, ContractDefinition>;
pub type FunctionDefinitionRef<'a> = Ref<'a, FunctionDefinition>;
pub type ModifierDefinitionRef<'a> = Ref<'a, ModifierDefinition>;
pub type VariableDeclarationRef<'a> = Ref<'a, VariableDeclaration>;
pub type StructDefinitionRef<'a> = Ref<'a, StructDefinition>;
pub type EnumDefinitionRef<'a> = Ref<'a, EnumDefinition>;
pub type ErrorDefinitionRef<'a> = Ref<'a, ErrorDefinition>;
pub type EventDefinitionRef<'a> = Ref<'a, EventDefinition>;
pub type UserDefinedValueTypeDefinitionRef<'a> = Ref<'a, UserDefinedValueTypeDefinition>;
pub type SourceUnitRef<'a> = Ref<'a, SourceUnit>;
pub type ImportDirectiveRef<'a> = Ref<'a, ImportDirective>;
pub type PragmaDirectiveRef<'a> = Ref<'a, PragmaDirective>;
pub type InheritanceSpecifierRef<'a> = Ref<'a, InheritanceSpecifier>;
pub type ModifierInvocationRef<'a> = Ref<'a, ModifierInvocation>;
pub type OverrideSpecifierRef<'a> = Ref<'a, OverrideSpecifier>;
pub type ParameterListRef<'a> = Ref<'a, ParameterList>;
pub type BlockRef<'a> = Ref<'a, Block>;
pub type ExpressionStatementRef<'a> = Ref<'a, ExpressionStatement>;
pub type IfStatementRef<'a> = Ref<'a, IfStatement>;
pub type WhileStatementRef<'a> = Ref<'a, WhileStatement>;
pub type DoWhileStatementRef<'a> = Ref<'a, DoWhileStatement>;
pub type ForStatementRef<'a> = Ref<'a, ForStatement>;
pub type ReturnRef<'a> = Ref<'a, Return>;
pub type EmitStatementRef<'a> = Ref<'a, EmitStatement>;
pub type RevertStatementRef<'a> = Ref<'a, RevertStatement>;
pub type TryStatementRef<'a> = Ref<'a, TryStatement>;
pub type TryCatchClauseRef<'a> = Ref<'a, TryCatchClause>;
pub type VariableDeclarationStatementRef<'a> = Ref<'a, VariableDeclarationStatement>;
pub type InlineAssemblyRef<'a> = Ref<'a, InlineAssembly>;
pub type UncheckedBlockRef<'a> = Ref<'a, UncheckedBlock>;
pub type ArrayTypeNameRef<'a> = Ref<'a, ArrayTypeName>;
pub type FunctionTypeNameRef<'a> = Ref<'a, FunctionTypeName>;
pub type MappingRef<'a> = Ref<'a, Mapping>;
pub type YulBlockRef<'a> = Ref<'a, YulBlock>;
pub type YulFunctionCallRef<'a> = Ref<'a, YulFunctionCall>;
pub type YulVariableDeclarationRef<'a> = Ref<'a, YulVariableDeclaration>;
pub type YulAssignmentRef<'a> = Ref<'a, YulAssignment>;
pub type YulExpressionStatementRef<'a> = Ref<'a, YulExpressionStatement>;
pub type YulIfRef<'a> = Ref<'a, YulIf>;
pub type YulSwitchRef<'a> = Ref<'a, YulSwitch>;
pub type YulForLoopRef<'a> = Ref<'a, YulForLoop>;
pub type YulFunctionDefinitionRef<'a> = Ref<'a, YulFunctionDefinition>;

// ─── Identifier ─────────────────────────────────────────────────────────────

impl Identifier {
    /// Resolve `referencedDeclaration` to the actual node.
    /// Returns `None` for builtins (ID = -1) or missing nodes.
    pub fn v_referenced_declaration<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        if ctx.is_builtin_reference(self.referenced_declaration) {
            return None;
        }
        ctx.locate(self.referenced_declaration)
    }

    /// Whether this identifier references a user-defined or builtin entity.
    pub fn v_identifier_type(&self, ctx: &ASTContext) -> ExternalReferenceType {
        if self.v_referenced_declaration(ctx).is_some() {
            ExternalReferenceType::UserDefined
        } else {
            ExternalReferenceType::Builtin
        }
    }
}

// ─── MemberAccess ───────────────────────────────────────────────────────────

impl MemberAccess {
    /// Resolve `referencedDeclaration` to the actual node.
    pub fn v_referenced_declaration<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        if ctx.is_builtin_reference(self.referenced_declaration) {
            return None;
        }
        ctx.locate(self.referenced_declaration)
    }

    /// Resolve the expression being accessed.
    pub fn v_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.expression)
    }
}

// ─── IdentifierPath ─────────────────────────────────────────────────────────

impl IdentifierPath {
    /// Resolve `referencedDeclaration` to the actual node.
    pub fn v_referenced_declaration<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        if ctx.is_builtin_reference(self.referenced_declaration) {
            return None;
        }
        ctx.locate(self.referenced_declaration)
    }
}

// ─── UserDefinedTypeName ────────────────────────────────────────────────────

impl UserDefinedTypeName {
    /// Resolve `referencedDeclaration` to the actual node.
    /// Unlike Identifier, this is non-optional in TS (always expected to resolve).
    pub fn v_referenced_declaration<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.referenced_declaration)
    }
}

// ─── FunctionCall ───────────────────────────────────────────────────────────

impl FunctionCall {
    /// Resolve the callee expression node.
    pub fn v_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.expression)
    }

    /// Resolve the argument expression nodes.
    pub fn v_arguments<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ASTNode> {
        self.arguments
            .iter()
            .filter_map(|&id| ctx.locate(id))
            .collect()
    }

    /// Get the unwrapped callee, stripping gas/value modifiers and FunctionCallOptions.
    ///
    /// Mirrors TS `vCallee`: unwraps nested `FunctionCall` (for `.gas()` / `.value()`)
    /// and `FunctionCallOptions` (for `{value: x, gas: y}` syntax).
    pub fn v_callee<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        let mut expr_id = self.expression;
        loop {
            match ctx.locate(expr_id)? {
                ASTNode::FunctionCall(fc) => {
                    // Unwrap legacy .gas() and .value() calls
                    let fname = fc.v_function_name(ctx);
                    if fname == "gas" || fname == "value" {
                        if let Some(ASTNode::MemberAccess(ma)) = ctx.locate(fc.expression) {
                            expr_id = ma.expression;
                            continue;
                        }
                    }
                    return ctx.locate(expr_id);
                }
                ASTNode::FunctionCallOptions(fco) => {
                    expr_id = fco.expression;
                    continue;
                }
                _ => return ctx.locate(expr_id),
            }
        }
    }

    /// Extract the function identifier name from the callee.
    ///
    /// Mirrors TS `vIdentifier`: for `foo()` returns "foo", for `new X()` returns "new",
    /// for `uint256(x)` returns "uint256", for `obj.method()` returns the object identifier.
    pub fn v_identifier(&self, ctx: &ASTContext) -> String {
        let callee = match self.v_callee(ctx) {
            Some(c) => c,
            None => return "unknown".to_string(),
        };

        match callee {
            ASTNode::NewExpression(_) => "new".to_string(),
            ASTNode::ElementaryTypeNameExpression(e) => match &e.type_name {
                ElementaryTypeNameOrString::String(s) => s.clone(),
                ElementaryTypeNameOrString::Node(id) => {
                    if let Some(ASTNode::ElementaryTypeName(etn)) = ctx.locate(*id) {
                        if etn.name == "address" {
                            if matches!(etn.state_mutability, AddressPayability::Payable) {
                                return "payable".to_string();
                            }
                            return "address".to_string();
                        }
                        etn.name.clone()
                    } else {
                        "unknown".to_string()
                    }
                }
            },
            ASTNode::MemberAccess(ma) => {
                if let Some(ASTNode::Identifier(ident)) = ctx.locate(ma.expression) {
                    ident.name.clone()
                } else {
                    "unknown".to_string()
                }
            }
            ASTNode::Identifier(ident) => ident.name.clone(),
            _ => "unknown".to_string(),
        }
    }

    /// Extract the member name if the callee is a MemberAccess.
    ///
    /// Mirrors TS `vMemberName`: for `obj.method()` returns `Some("method")`.
    pub fn v_member_name(&self, ctx: &ASTContext) -> Option<String> {
        match self.v_callee(ctx)? {
            ASTNode::MemberAccess(ma) => Some(ma.member_name.clone()),
            _ => None,
        }
    }

    /// Get the function call type (UserDefined or Builtin).
    ///
    /// Mirrors TS `vFunctionCallType`.
    pub fn v_function_call_type(&self, ctx: &ASTContext) -> ExternalReferenceType {
        match self.v_callee(ctx) {
            Some(ASTNode::MemberAccess(ma)) => {
                if ma.v_referenced_declaration(ctx).is_some() {
                    ExternalReferenceType::UserDefined
                } else {
                    ExternalReferenceType::Builtin
                }
            }
            Some(ASTNode::Identifier(ident)) => ident.v_identifier_type(ctx),
            _ => ExternalReferenceType::Builtin,
        }
    }

    /// Resolve the referenced callable declaration.
    ///
    /// Mirrors TS `vReferencedDeclaration`.
    pub fn v_referenced_declaration<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        match self.v_callee(ctx)? {
            ASTNode::MemberAccess(ma) => ma.v_referenced_declaration(ctx),
            ASTNode::Identifier(ident) => ident.v_referenced_declaration(ctx),
            _ => None,
        }
    }

    /// Get the full function name (member name if present, otherwise identifier).
    ///
    /// Mirrors TS `vFunctionName`.
    pub fn v_function_name(&self, ctx: &ASTContext) -> String {
        match self.v_member_name(ctx) {
            Some(name) => name,
            None => self.v_identifier(ctx),
        }
    }
}

// ─── FunctionCallOptions ────────────────────────────────────────────────────

impl FunctionCallOptions {
    /// Resolve the inner expression.
    pub fn v_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.expression)
    }

    /// Resolve the option value expression nodes.
    pub fn v_options<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ASTNode> {
        self.options
            .values()
            .filter_map(|&id| ctx.locate(id))
            .collect()
    }
}

// ─── BinaryOperation ────────────────────────────────────────────────────────

impl BinaryOperation {
    /// Resolve the left operand.
    pub fn v_left_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.left_expression)
    }

    /// Resolve the right operand.
    pub fn v_right_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.right_expression)
    }

    /// Resolve the user-defined operator function (Solidity >= 0.8.19).
    pub fn v_user_function<'a>(&self, ctx: &'a ASTContext) -> Option<&'a FunctionDefinition> {
        let id = self.user_function?;
        match ctx.locate(id)? {
            ASTNode::FunctionDefinition(fd) => Some(fd),
            _ => None,
        }
    }
}

// ─── UnaryOperation ─────────────────────────────────────────────────────────

impl UnaryOperation {
    /// Resolve the operand.
    pub fn v_sub_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.sub_expression)
    }

    /// Resolve the user-defined operator function (Solidity >= 0.8.19).
    pub fn v_user_function<'a>(&self, ctx: &'a ASTContext) -> Option<&'a FunctionDefinition> {
        let id = self.user_function?;
        match ctx.locate(id)? {
            ASTNode::FunctionDefinition(fd) => Some(fd),
            _ => None,
        }
    }
}

// ─── Assignment ─────────────────────────────────────────────────────────────

impl Assignment {
    /// Resolve the left-hand side.
    pub fn v_left_hand_side<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.left_hand_side)
    }

    /// Resolve the right-hand side.
    pub fn v_right_hand_side<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.right_hand_side)
    }
}

// ─── Conditional ────────────────────────────────────────────────────────────

impl Conditional {
    /// Resolve the condition.
    pub fn v_condition<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.condition)
    }

    /// Resolve the true branch.
    pub fn v_true_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.true_expression)
    }

    /// Resolve the false branch.
    pub fn v_false_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.false_expression)
    }
}

// ─── IndexAccess ────────────────────────────────────────────────────────────

impl IndexAccess {
    /// Resolve the base expression.
    pub fn v_base_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.base_expression)
    }

    /// Resolve the index expression.
    pub fn v_index_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        self.index_expression.and_then(|id| ctx.locate(id))
    }
}

// ─── IndexRangeAccess ───────────────────────────────────────────────────────

impl IndexRangeAccess {
    /// Resolve the base expression.
    pub fn v_base_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.base_expression)
    }

    /// Resolve the start expression.
    pub fn v_start_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        self.start_expression.and_then(|id| ctx.locate(id))
    }

    /// Resolve the end expression.
    pub fn v_end_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        self.end_expression.and_then(|id| ctx.locate(id))
    }
}

// ─── NewExpression ──────────────────────────────────────────────────────────

impl NewExpression {
    /// Resolve the type name node.
    pub fn v_type_name<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.type_name)
    }
}

// ─── TupleExpression ────────────────────────────────────────────────────────

impl TupleExpression {
    /// Resolve the non-null component nodes.
    ///
    /// Mirrors TS `vComponents`: returns only present components (skips gaps).
    pub fn v_components<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ASTNode> {
        self.components
            .iter()
            .filter_map(|opt| opt.and_then(|id| ctx.locate(id)))
            .collect()
    }
}

// ─── ElementaryTypeNameExpression ───────────────────────────────────────────

impl ElementaryTypeNameExpression {
    /// Resolve the type name if it's a node reference.
    pub fn v_type_name<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        match &self.type_name {
            ElementaryTypeNameOrString::Node(id) => ctx.locate(*id),
            ElementaryTypeNameOrString::String(_) => None,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// DECLARATIONS
// ═══════════════════════════════════════════════════════════════════════════

// ─── ContractDefinition ─────────────────────────────────────────────────────

impl ContractDefinition {
    /// Resolve scope to the containing SourceUnit.
    pub fn v_scope<'a>(&self, ctx: &'a ASTContext) -> Option<&'a SourceUnit> {
        match ctx.locate(self.scope)? {
            ASTNode::SourceUnit(su) => Some(su),
            _ => None,
        }
    }

    /// Resolve linearizedBaseContracts IDs to ContractDefinition nodes.
    pub fn v_linearized_base_contracts<'a>(
        &self,
        ctx: &'a ASTContext,
    ) -> Vec<&'a ContractDefinition> {
        self.linearized_base_contracts
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::ContractDefinition(cd) => Some(cd),
                _ => None,
            })
            .collect()
    }

    /// Resolve usedErrors IDs to ErrorDefinition nodes.
    pub fn v_used_errors<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ErrorDefinition> {
        self.used_errors
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::ErrorDefinition(ed) => Some(ed),
                _ => None,
            })
            .collect()
    }

    /// Resolve usedEvents IDs to EventDefinition nodes.
    pub fn v_used_events<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a EventDefinition> {
        self.used_events
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::EventDefinition(ed) => Some(ed),
                _ => None,
            })
            .collect()
    }

    /// Get inheritance specifiers from children.
    pub fn v_inheritance_specifiers<'a>(
        &self,
        ctx: &'a ASTContext,
    ) -> Vec<&'a InheritanceSpecifier> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::InheritanceSpecifier(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get state variables from children.
    pub fn v_state_variables<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a VariableDeclaration> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::VariableDeclaration(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get modifiers from children.
    pub fn v_modifiers<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ModifierDefinition> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::ModifierDefinition(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get events from children.
    pub fn v_events<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a EventDefinition> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::EventDefinition(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get errors from children.
    pub fn v_errors<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ErrorDefinition> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::ErrorDefinition(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get functions from children.
    pub fn v_functions<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a FunctionDefinition> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::FunctionDefinition(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get using-for directives from children.
    pub fn v_using_for_directives<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a UsingForDirective> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::UsingForDirective(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get structs from children.
    pub fn v_structs<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a StructDefinition> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::StructDefinition(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get enums from children.
    pub fn v_enums<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a EnumDefinition> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::EnumDefinition(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get user-defined value type definitions from children.
    pub fn v_user_defined_value_types<'a>(
        &self,
        ctx: &'a ASTContext,
    ) -> Vec<&'a UserDefinedValueTypeDefinition> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::UserDefinedValueTypeDefinition(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get the constructor, if present.
    pub fn v_constructor<'a>(&self, ctx: &'a ASTContext) -> Option<&'a FunctionDefinition> {
        self.v_functions(ctx)
            .into_iter()
            .find(|f| matches!(f.kind, FunctionKind::Constructor))
    }

    /// Check if this contract inherits from `other`.
    pub fn is_subclass_of(&self, other_id: NodeId, _ctx: &ASTContext) -> bool {
        self.linearized_base_contracts.contains(&other_id)
    }
}

// ─── FunctionDefinition ─────────────────────────────────────────────────────

impl FunctionDefinition {
    /// Resolve scope to the containing ContractDefinition or SourceUnit.
    pub fn v_scope<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.scope)
    }

    /// Resolve the parameters ParameterList.
    pub fn v_parameters<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ParameterList> {
        match ctx.locate(self.parameters)? {
            ASTNode::ParameterList(pl) => Some(pl),
            _ => None,
        }
    }

    /// Resolve the return parameters ParameterList.
    pub fn v_return_parameters<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ParameterList> {
        match ctx.locate(self.return_parameters)? {
            ASTNode::ParameterList(pl) => Some(pl),
            _ => None,
        }
    }

    /// Resolve modifier invocations.
    pub fn v_modifiers<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ModifierInvocation> {
        self.modifiers
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::ModifierInvocation(mi) => Some(mi),
                _ => None,
            })
            .collect()
    }

    /// Resolve override specifier.
    pub fn v_override_specifier<'a>(&self, ctx: &'a ASTContext) -> Option<&'a OverrideSpecifier> {
        let id = self.override_specifier?;
        match ctx.locate(id)? {
            ASTNode::OverrideSpecifier(os) => Some(os),
            _ => None,
        }
    }

    /// Resolve function body (Block).
    pub fn v_body<'a>(&self, ctx: &'a ASTContext) -> Option<&'a Block> {
        let id = self.body?;
        match ctx.locate(id)? {
            ASTNode::Block(b) => Some(b),
            _ => None,
        }
    }
}

// ─── ModifierDefinition ─────────────────────────────────────────────────────

impl ModifierDefinition {
    /// Resolve scope (containing ContractDefinition).
    pub fn v_scope<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.base.id)
            .and_then(|n| n.parent_id())
            .and_then(|pid| ctx.locate(pid))
    }

    /// Resolve the parameters ParameterList.
    pub fn v_parameters<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ParameterList> {
        match ctx.locate(self.parameters)? {
            ASTNode::ParameterList(pl) => Some(pl),
            _ => None,
        }
    }

    /// Resolve override specifier.
    pub fn v_override_specifier<'a>(&self, ctx: &'a ASTContext) -> Option<&'a OverrideSpecifier> {
        let id = self.override_specifier?;
        match ctx.locate(id)? {
            ASTNode::OverrideSpecifier(os) => Some(os),
            _ => None,
        }
    }

    /// Resolve body (Block).
    pub fn v_body<'a>(&self, ctx: &'a ASTContext) -> Option<&'a Block> {
        let id = self.body?;
        match ctx.locate(id)? {
            ASTNode::Block(b) => Some(b),
            _ => None,
        }
    }
}

// ─── VariableDeclaration ────────────────────────────────────────────────────

impl VariableDeclaration {
    /// Resolve scope (containing node: Contract, Function, Block, etc.).
    pub fn v_scope<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.scope)
    }

    /// Resolve the type name node.
    pub fn v_type_name<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        self.type_name.and_then(|id| ctx.locate(id))
    }

    /// Resolve the initial value expression.
    pub fn v_value<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        self.value.and_then(|id| ctx.locate(id))
    }

    /// Resolve override specifier.
    pub fn v_override_specifier<'a>(&self, ctx: &'a ASTContext) -> Option<&'a OverrideSpecifier> {
        let id = self.override_specifier?;
        match ctx.locate(id)? {
            ASTNode::OverrideSpecifier(os) => Some(os),
            _ => None,
        }
    }
}

// ─── StructDefinition ───────────────────────────────────────────────────────

impl StructDefinition {
    /// Resolve scope.
    pub fn v_scope<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.scope)
    }

    /// Get member VariableDeclaration nodes.
    pub fn v_members<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a VariableDeclaration> {
        self.members
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::VariableDeclaration(vd) => Some(vd),
                _ => None,
            })
            .collect()
    }

    /// Get canonical name (fully-qualified: "ContractName.StructName").
    pub fn v_canonical_name(&self, ctx: &ASTContext) -> String {
        if let Some(ref cn) = self.canonical_name {
            return cn.clone();
        }
        // Compute from scope
        if let Some(ASTNode::ContractDefinition(cd)) = self.v_scope(ctx) {
            format!("{}.{}", cd.name, self.name)
        } else {
            self.name.clone()
        }
    }
}

// ─── EnumDefinition ─────────────────────────────────────────────────────────

impl EnumDefinition {
    /// Get member EnumValue nodes.
    pub fn v_members<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a EnumValue> {
        self.members
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::EnumValue(ev) => Some(ev),
                _ => None,
            })
            .collect()
    }

    /// Get canonical name (fully-qualified: "ContractName.EnumName").
    pub fn v_canonical_name(&self, ctx: &ASTContext) -> String {
        if let Some(ref cn) = self.canonical_name {
            return cn.clone();
        }
        // Compute from parent
        if let Some(parent_id) = ctx.locate(self.base.id).and_then(|n| n.parent_id()) {
            if let Some(ASTNode::ContractDefinition(cd)) = ctx.locate(parent_id) {
                return format!("{}.{}", cd.name, self.name);
            }
        }
        self.name.clone()
    }

    /// Get the uint type string representation for this enum.
    ///
    /// Mirrors TS `toUintTypeString()`.
    pub fn to_uint_type_string(&self) -> String {
        let member_count = self.members.len();
        if member_count <= 256 {
            "uint8".to_string()
        } else {
            // Find smallest uint type that fits
            let bits_needed = (member_count as f64 - 1.0).log2().ceil() as u16;
            let n_bits = ((bits_needed + 7) / 8 * 8).max(8).min(256);
            format!("uint{}", n_bits)
        }
    }
}

// ─── ErrorDefinition ────────────────────────────────────────────────────────

impl ErrorDefinition {
    /// Resolve scope (ContractDefinition or SourceUnit) via parent.
    pub fn v_scope<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.base.id)
            .and_then(|n| n.parent_id())
            .and_then(|pid| ctx.locate(pid))
    }

    /// Resolve the parameters ParameterList.
    pub fn v_parameters<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ParameterList> {
        match ctx.locate(self.parameters)? {
            ASTNode::ParameterList(pl) => Some(pl),
            _ => None,
        }
    }
}

// ─── EventDefinition ────────────────────────────────────────────────────────

impl EventDefinition {
    /// Resolve scope (ContractDefinition) via parent.
    pub fn v_scope<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.base.id)
            .and_then(|n| n.parent_id())
            .and_then(|pid| ctx.locate(pid))
    }

    /// Resolve the parameters ParameterList.
    pub fn v_parameters<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ParameterList> {
        match ctx.locate(self.parameters)? {
            ASTNode::ParameterList(pl) => Some(pl),
            _ => None,
        }
    }
}

// ─── UserDefinedValueTypeDefinition ─────────────────────────────────────────

impl UserDefinedValueTypeDefinition {
    /// Resolve the underlying type node.
    pub fn v_underlying_type<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.underlying_type)
    }

    /// Get canonical name.
    pub fn v_canonical_name(&self, ctx: &ASTContext) -> String {
        if let Some(ref cn) = self.canonical_name {
            return cn.clone();
        }
        if let Some(parent_id) = ctx.locate(self.base.id).and_then(|n| n.parent_id()) {
            if let Some(ASTNode::ContractDefinition(cd)) = ctx.locate(parent_id) {
                return format!("{}.{}", cd.name, self.name);
            }
        }
        self.name.clone()
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// META NODES
// ═══════════════════════════════════════════════════════════════════════════

// ─── SourceUnit ─────────────────────────────────────────────────────────────

impl SourceUnit {
    /// Get pragma directives from children.
    pub fn v_pragma_directives<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a PragmaDirective> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::PragmaDirective(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get import directives from children.
    pub fn v_import_directives<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ImportDirective> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::ImportDirective(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get contract definitions from children.
    pub fn v_contracts<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ContractDefinition> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::ContractDefinition(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get file-level enums from children.
    pub fn v_enums<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a EnumDefinition> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::EnumDefinition(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get file-level errors from children.
    pub fn v_errors<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ErrorDefinition> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::ErrorDefinition(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get file-level structs from children.
    pub fn v_structs<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a StructDefinition> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::StructDefinition(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get file-level (free) functions from children.
    pub fn v_functions<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a FunctionDefinition> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::FunctionDefinition(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get file-level events from children.
    pub fn v_events<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a EventDefinition> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::EventDefinition(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get file-level variable declarations from children.
    pub fn v_variables<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a VariableDeclaration> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::VariableDeclaration(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get file-level user-defined value type definitions from children.
    pub fn v_user_defined_value_types<'a>(
        &self,
        ctx: &'a ASTContext,
    ) -> Vec<&'a UserDefinedValueTypeDefinition> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::UserDefinedValueTypeDefinition(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Get using-for directives from children.
    pub fn v_using_for_directives<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a UsingForDirective> {
        self.children
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::UsingForDirective(n) => Some(n),
                _ => None,
            })
            .collect()
    }

    /// Resolve exported symbols from the ID map to actual nodes.
    pub fn v_exported_symbols<'a>(
        &self,
        ctx: &'a ASTContext,
    ) -> Vec<(String, Vec<&'a ASTNode>)> {
        self.exported_symbols
            .iter()
            .map(|(name, ids)| {
                let nodes: Vec<&ASTNode> = ids.iter().filter_map(|&id| ctx.locate(id)).collect();
                (name.clone(), nodes)
            })
            .collect()
    }

    /// Get the ABI encoder version from pragma directives.
    pub fn abi_encoder_version(&self, ctx: &ASTContext) -> Option<String> {
        for pragma in self.v_pragma_directives(ctx) {
            if pragma.literals.first().map(|s| s.as_str()) == Some("abicoder") {
                return pragma.literals.get(1).cloned();
            }
            if pragma.literals.first().map(|s| s.as_str()) == Some("experimental") {
                if let Some(val) = pragma.literals.get(1) {
                    if val == "ABIEncoderV2" {
                        return Some("v2".to_string());
                    }
                }
            }
        }
        None
    }
}

// ─── ImportDirective ────────────────────────────────────────────────────────

impl ImportDirective {
    /// Resolve scope (containing SourceUnit).
    pub fn v_scope<'a>(&self, ctx: &'a ASTContext) -> Option<&'a SourceUnit> {
        match ctx.locate(self.scope)? {
            ASTNode::SourceUnit(su) => Some(su),
            _ => None,
        }
    }

    /// Resolve the referenced source unit.
    pub fn v_source_unit<'a>(&self, ctx: &'a ASTContext) -> Option<&'a SourceUnit> {
        match ctx.locate(self.source_unit)? {
            ASTNode::SourceUnit(su) => Some(su),
            _ => None,
        }
    }
}

// ─── PragmaDirective ────────────────────────────────────────────────────────

impl PragmaDirective {
    /// Get the pragma identifier (first literal, e.g., "solidity", "abicoder").
    pub fn v_identifier(&self) -> &str {
        self.literals.first().map(|s| s.as_str()).unwrap_or("")
    }

    /// Get the pragma value (remaining literals joined, e.g., "^0.8.0").
    pub fn v_value(&self) -> String {
        if self.literals.len() > 1 {
            self.literals[1..].join("")
        } else {
            String::new()
        }
    }
}

// ─── InheritanceSpecifier ───────────────────────────────────────────────────

impl InheritanceSpecifier {
    /// Resolve the base type node.
    pub fn v_base_type<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.base_type)
    }

    /// Resolve the argument expression nodes.
    pub fn v_arguments<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ASTNode> {
        self.arguments
            .iter()
            .filter_map(|&id| ctx.locate(id))
            .collect()
    }
}

// ─── ModifierInvocation ─────────────────────────────────────────────────────

impl ModifierInvocation {
    /// Resolve the modifier name node.
    pub fn v_modifier_name<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.modifier_name)
    }

    /// Resolve the referenced modifier or base contract.
    pub fn v_modifier<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        // The modifier_name is an IdentifierPath or Identifier that references
        // either a ModifierDefinition or a ContractDefinition (base constructor).
        match ctx.locate(self.modifier_name)? {
            ASTNode::IdentifierPath(ip) => ctx.locate(ip.referenced_declaration),
            ASTNode::Identifier(ident) => ctx.locate(ident.referenced_declaration),
            _ => None,
        }
    }

    /// Resolve the argument expression nodes.
    pub fn v_arguments<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ASTNode> {
        self.arguments
            .iter()
            .filter_map(|&id| ctx.locate(id))
            .collect()
    }
}

// ─── OverrideSpecifier ──────────────────────────────────────────────────────

impl OverrideSpecifier {
    /// Resolve override target nodes.
    pub fn v_overrides<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ASTNode> {
        self.overrides
            .iter()
            .filter_map(|&id| ctx.locate(id))
            .collect()
    }
}

// ─── ParameterList ──────────────────────────────────────────────────────────

impl ParameterList {
    /// Resolve parameter VariableDeclaration nodes.
    pub fn v_parameters<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a VariableDeclaration> {
        self.parameters
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::VariableDeclaration(vd) => Some(vd),
                _ => None,
            })
            .collect()
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// STATEMENTS
// ═══════════════════════════════════════════════════════════════════════════

// ─── Block ──────────────────────────────────────────────────────────────────

impl Block {
    /// Resolve statement nodes.
    pub fn v_statements<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ASTNode> {
        self.statements
            .iter()
            .filter_map(|&id| ctx.locate(id))
            .collect()
    }
}

// ─── ExpressionStatement ────────────────────────────────────────────────────

impl ExpressionStatement {
    /// Resolve the expression.
    pub fn v_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.expression)
    }
}

// ─── IfStatement ────────────────────────────────────────────────────────────

impl IfStatement {
    /// Resolve the condition.
    pub fn v_condition<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.condition)
    }

    /// Resolve the true body.
    pub fn v_true_body<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.true_body)
    }

    /// Resolve the false body.
    pub fn v_false_body<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        self.false_body.and_then(|id| ctx.locate(id))
    }
}

// ─── WhileStatement ─────────────────────────────────────────────────────────

impl WhileStatement {
    /// Resolve the condition.
    pub fn v_condition<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.condition)
    }

    /// Resolve the body.
    pub fn v_body<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.body)
    }
}

// ─── DoWhileStatement ───────────────────────────────────────────────────────

impl DoWhileStatement {
    /// Resolve the condition.
    pub fn v_condition<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.condition)
    }

    /// Resolve the body.
    pub fn v_body<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.body)
    }
}

// ─── ForStatement ───────────────────────────────────────────────────────────

impl ForStatement {
    /// Resolve the initialization expression.
    pub fn v_initialization_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        self.initialization_expression
            .and_then(|id| ctx.locate(id))
    }

    /// Resolve the condition.
    pub fn v_condition<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        self.condition.and_then(|id| ctx.locate(id))
    }

    /// Resolve the loop expression.
    pub fn v_loop_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        self.loop_expression.and_then(|id| ctx.locate(id))
    }

    /// Resolve the body.
    pub fn v_body<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.body)
    }
}

// ─── Return ─────────────────────────────────────────────────────────────────

impl Return {
    /// Resolve the return expression.
    pub fn v_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        self.expression.and_then(|id| ctx.locate(id))
    }

    /// Resolve the function's return parameter list.
    pub fn v_function_return_parameters<'a>(
        &self,
        ctx: &'a ASTContext,
    ) -> Option<&'a ParameterList> {
        if self.function_return_parameters == 0 {
            return None;
        }
        match ctx.locate(self.function_return_parameters)? {
            ASTNode::ParameterList(pl) => Some(pl),
            _ => None,
        }
    }
}

// ─── EmitStatement ──────────────────────────────────────────────────────────

impl EmitStatement {
    /// Resolve the event call (FunctionCall node).
    pub fn v_event_call<'a>(&self, ctx: &'a ASTContext) -> Option<&'a FunctionCall> {
        match ctx.locate(self.event_call)? {
            ASTNode::FunctionCall(fc) => Some(fc),
            _ => None,
        }
    }
}

// ─── RevertStatement ────────────────────────────────────────────────────────

impl RevertStatement {
    /// Resolve the error call (FunctionCall node).
    pub fn v_error_call<'a>(&self, ctx: &'a ASTContext) -> Option<&'a FunctionCall> {
        match ctx.locate(self.error_call)? {
            ASTNode::FunctionCall(fc) => Some(fc),
            _ => None,
        }
    }
}

// ─── TryStatement ───────────────────────────────────────────────────────────

impl TryStatement {
    /// Resolve the external call.
    pub fn v_external_call<'a>(&self, ctx: &'a ASTContext) -> Option<&'a FunctionCall> {
        match ctx.locate(self.external_call)? {
            ASTNode::FunctionCall(fc) => Some(fc),
            _ => None,
        }
    }

    /// Resolve the try/catch clauses.
    pub fn v_clauses<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a TryCatchClause> {
        self.clauses
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::TryCatchClause(tc) => Some(tc),
                _ => None,
            })
            .collect()
    }
}

// ─── TryCatchClause ─────────────────────────────────────────────────────────

impl TryCatchClause {
    /// Resolve the parameters.
    pub fn v_parameters<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ParameterList> {
        let id = self.parameters?;
        match ctx.locate(id)? {
            ASTNode::ParameterList(pl) => Some(pl),
            _ => None,
        }
    }

    /// Resolve the block.
    pub fn v_block<'a>(&self, ctx: &'a ASTContext) -> Option<&'a Block> {
        match ctx.locate(self.block)? {
            ASTNode::Block(b) => Some(b),
            _ => None,
        }
    }
}

// ─── VariableDeclarationStatement ───────────────────────────────────────────

impl VariableDeclarationStatement {
    /// Resolve the declaration nodes (gaps are None).
    pub fn v_declarations<'a>(
        &self,
        ctx: &'a ASTContext,
    ) -> Vec<Option<&'a VariableDeclaration>> {
        self.declarations
            .iter()
            .map(|opt| {
                opt.and_then(|id| match ctx.locate(id)? {
                    ASTNode::VariableDeclaration(vd) => Some(vd),
                    _ => None,
                })
            })
            .collect()
    }

    /// Resolve the initial value expression.
    pub fn v_initial_value<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        self.initial_value.and_then(|id| ctx.locate(id))
    }
}

// ─── InlineAssembly ─────────────────────────────────────────────────────────

impl InlineAssembly {
    /// Resolve the Yul body (YulBlock).
    pub fn v_yul_body<'a>(&self, ctx: &'a ASTContext) -> Option<&'a YulBlock> {
        let id = self.yul_body?;
        match ctx.locate(id)? {
            ASTNode::YulBlock(yb) => Some(yb),
            _ => None,
        }
    }
}

// ─── UncheckedBlock ─────────────────────────────────────────────────────────

impl UncheckedBlock {
    /// Resolve statement nodes.
    pub fn v_statements<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ASTNode> {
        self.statements
            .iter()
            .filter_map(|&id| ctx.locate(id))
            .collect()
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// TYPE NAMES
// ═══════════════════════════════════════════════════════════════════════════

impl ArrayTypeName {
    /// Resolve the base type.
    pub fn v_base_type<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.base_type)
    }

    /// Resolve the length expression.
    pub fn v_length<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        self.length.and_then(|id| ctx.locate(id))
    }
}

impl FunctionTypeName {
    /// Resolve parameter types.
    pub fn v_parameter_types<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ParameterList> {
        match ctx.locate(self.parameter_types)? {
            ASTNode::ParameterList(pl) => Some(pl),
            _ => None,
        }
    }

    /// Resolve return parameter types.
    pub fn v_return_parameter_types<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ParameterList> {
        match ctx.locate(self.return_parameter_types)? {
            ASTNode::ParameterList(pl) => Some(pl),
            _ => None,
        }
    }
}

impl Mapping {
    /// Resolve key type.
    pub fn v_key_type<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.key_type)
    }

    /// Resolve value type.
    pub fn v_value_type<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.value_type)
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// YUL NODES
// ═══════════════════════════════════════════════════════════════════════════

impl YulBlock {
    /// Resolve statement nodes.
    pub fn v_statements<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ASTNode> {
        self.statements
            .iter()
            .filter_map(|&id| ctx.locate(id))
            .collect()
    }
}

impl YulFunctionCall {
    /// Resolve the function name node.
    pub fn v_function_name<'a>(&self, ctx: &'a ASTContext) -> Option<&'a YulIdentifier> {
        match ctx.locate(self.function_name)? {
            ASTNode::YulIdentifier(yi) => Some(yi),
            _ => None,
        }
    }

    /// Resolve argument nodes.
    pub fn v_arguments<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a ASTNode> {
        self.arguments
            .iter()
            .filter_map(|&id| ctx.locate(id))
            .collect()
    }
}

impl YulVariableDeclaration {
    /// Resolve variable nodes.
    pub fn v_variables<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a YulTypedName> {
        self.variables
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::YulTypedName(yt) => Some(yt),
                _ => None,
            })
            .collect()
    }

    /// Resolve value expression.
    pub fn v_value<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        self.value.and_then(|id| ctx.locate(id))
    }
}

impl YulAssignment {
    /// Resolve variable name nodes.
    pub fn v_variable_names<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a YulIdentifier> {
        self.variable_names
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::YulIdentifier(yi) => Some(yi),
                _ => None,
            })
            .collect()
    }

    /// Resolve the value expression.
    pub fn v_value<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.value)
    }
}

impl YulExpressionStatement {
    /// Resolve the expression.
    pub fn v_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.expression)
    }
}

impl YulIf {
    /// Resolve the condition.
    pub fn v_condition<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.condition)
    }

    /// Resolve the body.
    pub fn v_body<'a>(&self, ctx: &'a ASTContext) -> Option<&'a YulBlock> {
        match ctx.locate(self.body)? {
            ASTNode::YulBlock(yb) => Some(yb),
            _ => None,
        }
    }
}

impl YulSwitch {
    /// Resolve the expression.
    pub fn v_expression<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.expression)
    }

    /// Resolve the case nodes.
    pub fn v_cases<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a YulCase> {
        self.cases
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::YulCase(yc) => Some(yc),
                _ => None,
            })
            .collect()
    }
}

impl YulForLoop {
    /// Resolve pre block.
    pub fn v_pre<'a>(&self, ctx: &'a ASTContext) -> Option<&'a YulBlock> {
        match ctx.locate(self.pre)? {
            ASTNode::YulBlock(yb) => Some(yb),
            _ => None,
        }
    }

    /// Resolve condition.
    pub fn v_condition<'a>(&self, ctx: &'a ASTContext) -> Option<&'a ASTNode> {
        ctx.locate(self.condition)
    }

    /// Resolve post block.
    pub fn v_post<'a>(&self, ctx: &'a ASTContext) -> Option<&'a YulBlock> {
        match ctx.locate(self.post)? {
            ASTNode::YulBlock(yb) => Some(yb),
            _ => None,
        }
    }

    /// Resolve body block.
    pub fn v_body<'a>(&self, ctx: &'a ASTContext) -> Option<&'a YulBlock> {
        match ctx.locate(self.body)? {
            ASTNode::YulBlock(yb) => Some(yb),
            _ => None,
        }
    }
}

impl YulFunctionDefinition {
    /// Resolve parameter nodes.
    pub fn v_parameters<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a YulTypedName> {
        self.parameters
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::YulTypedName(yt) => Some(yt),
                _ => None,
            })
            .collect()
    }

    /// Resolve return variable nodes.
    pub fn v_return_variables<'a>(&self, ctx: &'a ASTContext) -> Vec<&'a YulTypedName> {
        self.return_variables
            .iter()
            .filter_map(|&id| match ctx.locate(id)? {
                ASTNode::YulTypedName(yt) => Some(yt),
                _ => None,
            })
            .collect()
    }

    /// Resolve the body.
    pub fn v_body<'a>(&self, ctx: &'a ASTContext) -> Option<&'a YulBlock> {
        match ctx.locate(self.body)? {
            ASTNode::YulBlock(yb) => Some(yb),
            _ => None,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// REF WRAPPER IMPLEMENTATIONS — context-free v-getter API
// ═══════════════════════════════════════════════════════════════════════════
//
// These delegate to the `impl Type { fn v_*(self, ctx) }` methods above,
// providing the TS-like experience of `node.vCallee()` without passing ctx.

impl<'a> Ref<'a, Identifier> {
    pub fn v_referenced_declaration(&self) -> Option<&'a ASTNode> {
        self.node.v_referenced_declaration(self.ctx)
    }
    pub fn v_identifier_type(&self) -> ExternalReferenceType {
        self.node.v_identifier_type(self.ctx)
    }
}

impl<'a> Ref<'a, MemberAccess> {
    pub fn v_referenced_declaration(&self) -> Option<&'a ASTNode> {
        self.node.v_referenced_declaration(self.ctx)
    }
    pub fn v_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_expression(self.ctx)
    }
}

impl<'a> Ref<'a, IdentifierPath> {
    pub fn v_referenced_declaration(&self) -> Option<&'a ASTNode> {
        self.node.v_referenced_declaration(self.ctx)
    }
}

impl<'a> Ref<'a, UserDefinedTypeName> {
    pub fn v_referenced_declaration(&self) -> Option<&'a ASTNode> {
        self.node.v_referenced_declaration(self.ctx)
    }
}

impl<'a> Ref<'a, FunctionCall> {
    pub fn v_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_expression(self.ctx)
    }
    pub fn v_arguments(&self) -> Vec<&'a ASTNode> {
        self.node.v_arguments(self.ctx)
    }
    pub fn v_callee(&self) -> Option<&'a ASTNode> {
        self.node.v_callee(self.ctx)
    }
    pub fn v_identifier(&self) -> String {
        self.node.v_identifier(self.ctx)
    }
    pub fn v_member_name(&self) -> Option<String> {
        self.node.v_member_name(self.ctx)
    }
    pub fn v_function_call_type(&self) -> ExternalReferenceType {
        self.node.v_function_call_type(self.ctx)
    }
    pub fn v_referenced_declaration(&self) -> Option<&'a ASTNode> {
        self.node.v_referenced_declaration(self.ctx)
    }
    pub fn v_function_name(&self) -> String {
        self.node.v_function_name(self.ctx)
    }
}

impl<'a> Ref<'a, FunctionCallOptions> {
    pub fn v_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_expression(self.ctx)
    }
    pub fn v_options(&self) -> Vec<&'a ASTNode> {
        self.node.v_options(self.ctx)
    }
}

impl<'a> Ref<'a, BinaryOperation> {
    pub fn v_left_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_left_expression(self.ctx)
    }
    pub fn v_right_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_right_expression(self.ctx)
    }
    pub fn v_user_function(&self) -> Option<&'a FunctionDefinition> {
        self.node.v_user_function(self.ctx)
    }
}

impl<'a> Ref<'a, UnaryOperation> {
    pub fn v_sub_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_sub_expression(self.ctx)
    }
    pub fn v_user_function(&self) -> Option<&'a FunctionDefinition> {
        self.node.v_user_function(self.ctx)
    }
}

impl<'a> Ref<'a, Assignment> {
    pub fn v_left_hand_side(&self) -> Option<&'a ASTNode> {
        self.node.v_left_hand_side(self.ctx)
    }
    pub fn v_right_hand_side(&self) -> Option<&'a ASTNode> {
        self.node.v_right_hand_side(self.ctx)
    }
}

impl<'a> Ref<'a, Conditional> {
    pub fn v_condition(&self) -> Option<&'a ASTNode> {
        self.node.v_condition(self.ctx)
    }
    pub fn v_true_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_true_expression(self.ctx)
    }
    pub fn v_false_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_false_expression(self.ctx)
    }
}

impl<'a> Ref<'a, IndexAccess> {
    pub fn v_base_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_base_expression(self.ctx)
    }
    pub fn v_index_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_index_expression(self.ctx)
    }
}

impl<'a> Ref<'a, IndexRangeAccess> {
    pub fn v_base_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_base_expression(self.ctx)
    }
    pub fn v_start_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_start_expression(self.ctx)
    }
    pub fn v_end_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_end_expression(self.ctx)
    }
}

impl<'a> Ref<'a, NewExpression> {
    pub fn v_type_name(&self) -> Option<&'a ASTNode> {
        self.node.v_type_name(self.ctx)
    }
}

impl<'a> Ref<'a, TupleExpression> {
    pub fn v_components(&self) -> Vec<&'a ASTNode> {
        self.node.v_components(self.ctx)
    }
}

impl<'a> Ref<'a, ElementaryTypeNameExpression> {
    pub fn v_type_name(&self) -> Option<&'a ASTNode> {
        self.node.v_type_name(self.ctx)
    }
}

// ─── Declarations ──────────────────────────────────────────────────────────

impl<'a> Ref<'a, ContractDefinition> {
    pub fn v_scope(&self) -> Option<&'a SourceUnit> {
        self.node.v_scope(self.ctx)
    }
    pub fn v_linearized_base_contracts(&self) -> Vec<&'a ContractDefinition> {
        self.node.v_linearized_base_contracts(self.ctx)
    }
    pub fn v_used_errors(&self) -> Vec<&'a ErrorDefinition> {
        self.node.v_used_errors(self.ctx)
    }
    pub fn v_used_events(&self) -> Vec<&'a EventDefinition> {
        self.node.v_used_events(self.ctx)
    }
    pub fn v_inheritance_specifiers(&self) -> Vec<&'a InheritanceSpecifier> {
        self.node.v_inheritance_specifiers(self.ctx)
    }
    pub fn v_state_variables(&self) -> Vec<&'a VariableDeclaration> {
        self.node.v_state_variables(self.ctx)
    }
    pub fn v_modifiers(&self) -> Vec<&'a ModifierDefinition> {
        self.node.v_modifiers(self.ctx)
    }
    pub fn v_events(&self) -> Vec<&'a EventDefinition> {
        self.node.v_events(self.ctx)
    }
    pub fn v_errors(&self) -> Vec<&'a ErrorDefinition> {
        self.node.v_errors(self.ctx)
    }
    pub fn v_functions(&self) -> Vec<&'a FunctionDefinition> {
        self.node.v_functions(self.ctx)
    }
    pub fn v_using_for_directives(&self) -> Vec<&'a UsingForDirective> {
        self.node.v_using_for_directives(self.ctx)
    }
    pub fn v_structs(&self) -> Vec<&'a StructDefinition> {
        self.node.v_structs(self.ctx)
    }
    pub fn v_enums(&self) -> Vec<&'a EnumDefinition> {
        self.node.v_enums(self.ctx)
    }
    pub fn v_user_defined_value_types(&self) -> Vec<&'a UserDefinedValueTypeDefinition> {
        self.node.v_user_defined_value_types(self.ctx)
    }
    pub fn v_constructor(&self) -> Option<&'a FunctionDefinition> {
        self.node.v_constructor(self.ctx)
    }
    pub fn is_subclass_of(&self, other_id: NodeId) -> bool {
        self.node.is_subclass_of(other_id, self.ctx)
    }
}

impl<'a> Ref<'a, FunctionDefinition> {
    pub fn v_scope(&self) -> Option<&'a ASTNode> {
        self.node.v_scope(self.ctx)
    }
    pub fn v_parameters(&self) -> Option<&'a ParameterList> {
        self.node.v_parameters(self.ctx)
    }
    pub fn v_return_parameters(&self) -> Option<&'a ParameterList> {
        self.node.v_return_parameters(self.ctx)
    }
    pub fn v_modifiers(&self) -> Vec<&'a ModifierInvocation> {
        self.node.v_modifiers(self.ctx)
    }
    pub fn v_override_specifier(&self) -> Option<&'a OverrideSpecifier> {
        self.node.v_override_specifier(self.ctx)
    }
    pub fn v_body(&self) -> Option<&'a Block> {
        self.node.v_body(self.ctx)
    }
}

impl<'a> Ref<'a, ModifierDefinition> {
    pub fn v_scope(&self) -> Option<&'a ASTNode> {
        self.node.v_scope(self.ctx)
    }
    pub fn v_parameters(&self) -> Option<&'a ParameterList> {
        self.node.v_parameters(self.ctx)
    }
    pub fn v_override_specifier(&self) -> Option<&'a OverrideSpecifier> {
        self.node.v_override_specifier(self.ctx)
    }
    pub fn v_body(&self) -> Option<&'a Block> {
        self.node.v_body(self.ctx)
    }
}

impl<'a> Ref<'a, VariableDeclaration> {
    pub fn v_scope(&self) -> Option<&'a ASTNode> {
        self.node.v_scope(self.ctx)
    }
    pub fn v_type_name(&self) -> Option<&'a ASTNode> {
        self.node.v_type_name(self.ctx)
    }
    pub fn v_value(&self) -> Option<&'a ASTNode> {
        self.node.v_value(self.ctx)
    }
    pub fn v_override_specifier(&self) -> Option<&'a OverrideSpecifier> {
        self.node.v_override_specifier(self.ctx)
    }
}

impl<'a> Ref<'a, StructDefinition> {
    pub fn v_scope(&self) -> Option<&'a ASTNode> {
        self.node.v_scope(self.ctx)
    }
    pub fn v_members(&self) -> Vec<&'a VariableDeclaration> {
        self.node.v_members(self.ctx)
    }
    pub fn v_canonical_name(&self) -> String {
        self.node.v_canonical_name(self.ctx)
    }
}

impl<'a> Ref<'a, EnumDefinition> {
    pub fn v_members(&self) -> Vec<&'a EnumValue> {
        self.node.v_members(self.ctx)
    }
    pub fn v_canonical_name(&self) -> String {
        self.node.v_canonical_name(self.ctx)
    }
}

impl<'a> Ref<'a, ErrorDefinition> {
    pub fn v_scope(&self) -> Option<&'a ASTNode> {
        self.node.v_scope(self.ctx)
    }
    pub fn v_parameters(&self) -> Option<&'a ParameterList> {
        self.node.v_parameters(self.ctx)
    }
}

impl<'a> Ref<'a, EventDefinition> {
    pub fn v_scope(&self) -> Option<&'a ASTNode> {
        self.node.v_scope(self.ctx)
    }
    pub fn v_parameters(&self) -> Option<&'a ParameterList> {
        self.node.v_parameters(self.ctx)
    }
}

impl<'a> Ref<'a, UserDefinedValueTypeDefinition> {
    pub fn v_underlying_type(&self) -> Option<&'a ASTNode> {
        self.node.v_underlying_type(self.ctx)
    }
    pub fn v_canonical_name(&self) -> String {
        self.node.v_canonical_name(self.ctx)
    }
}

// ─── Meta ──────────────────────────────────────────────────────────────────

impl<'a> Ref<'a, SourceUnit> {
    pub fn v_pragma_directives(&self) -> Vec<&'a PragmaDirective> {
        self.node.v_pragma_directives(self.ctx)
    }
    pub fn v_import_directives(&self) -> Vec<&'a ImportDirective> {
        self.node.v_import_directives(self.ctx)
    }
    pub fn v_contracts(&self) -> Vec<&'a ContractDefinition> {
        self.node.v_contracts(self.ctx)
    }
    pub fn v_enums(&self) -> Vec<&'a EnumDefinition> {
        self.node.v_enums(self.ctx)
    }
    pub fn v_errors(&self) -> Vec<&'a ErrorDefinition> {
        self.node.v_errors(self.ctx)
    }
    pub fn v_structs(&self) -> Vec<&'a StructDefinition> {
        self.node.v_structs(self.ctx)
    }
    pub fn v_functions(&self) -> Vec<&'a FunctionDefinition> {
        self.node.v_functions(self.ctx)
    }
    pub fn v_events(&self) -> Vec<&'a EventDefinition> {
        self.node.v_events(self.ctx)
    }
    pub fn v_variables(&self) -> Vec<&'a VariableDeclaration> {
        self.node.v_variables(self.ctx)
    }
    pub fn v_user_defined_value_types(&self) -> Vec<&'a UserDefinedValueTypeDefinition> {
        self.node.v_user_defined_value_types(self.ctx)
    }
    pub fn v_using_for_directives(&self) -> Vec<&'a UsingForDirective> {
        self.node.v_using_for_directives(self.ctx)
    }
    pub fn v_exported_symbols(&self) -> Vec<(String, Vec<&'a ASTNode>)> {
        self.node.v_exported_symbols(self.ctx)
    }
    pub fn abi_encoder_version(&self) -> Option<String> {
        self.node.abi_encoder_version(self.ctx)
    }
}

impl<'a> Ref<'a, ImportDirective> {
    pub fn v_scope(&self) -> Option<&'a SourceUnit> {
        self.node.v_scope(self.ctx)
    }
    pub fn v_source_unit(&self) -> Option<&'a SourceUnit> {
        self.node.v_source_unit(self.ctx)
    }
}

impl<'a> Ref<'a, InheritanceSpecifier> {
    pub fn v_base_type(&self) -> Option<&'a ASTNode> {
        self.node.v_base_type(self.ctx)
    }
    pub fn v_arguments(&self) -> Vec<&'a ASTNode> {
        self.node.v_arguments(self.ctx)
    }
}

impl<'a> Ref<'a, ModifierInvocation> {
    pub fn v_modifier_name(&self) -> Option<&'a ASTNode> {
        self.node.v_modifier_name(self.ctx)
    }
    pub fn v_modifier(&self) -> Option<&'a ASTNode> {
        self.node.v_modifier(self.ctx)
    }
    pub fn v_arguments(&self) -> Vec<&'a ASTNode> {
        self.node.v_arguments(self.ctx)
    }
}

impl<'a> Ref<'a, OverrideSpecifier> {
    pub fn v_overrides(&self) -> Vec<&'a ASTNode> {
        self.node.v_overrides(self.ctx)
    }
}

impl<'a> Ref<'a, ParameterList> {
    pub fn v_parameters(&self) -> Vec<&'a VariableDeclaration> {
        self.node.v_parameters(self.ctx)
    }
}

// ─── Statements ────────────────────────────────────────────────────────────

impl<'a> Ref<'a, Block> {
    pub fn v_statements(&self) -> Vec<&'a ASTNode> {
        self.node.v_statements(self.ctx)
    }
}

impl<'a> Ref<'a, ExpressionStatement> {
    pub fn v_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_expression(self.ctx)
    }
}

impl<'a> Ref<'a, IfStatement> {
    pub fn v_condition(&self) -> Option<&'a ASTNode> {
        self.node.v_condition(self.ctx)
    }
    pub fn v_true_body(&self) -> Option<&'a ASTNode> {
        self.node.v_true_body(self.ctx)
    }
    pub fn v_false_body(&self) -> Option<&'a ASTNode> {
        self.node.v_false_body(self.ctx)
    }
}

impl<'a> Ref<'a, WhileStatement> {
    pub fn v_condition(&self) -> Option<&'a ASTNode> {
        self.node.v_condition(self.ctx)
    }
    pub fn v_body(&self) -> Option<&'a ASTNode> {
        self.node.v_body(self.ctx)
    }
}

impl<'a> Ref<'a, DoWhileStatement> {
    pub fn v_condition(&self) -> Option<&'a ASTNode> {
        self.node.v_condition(self.ctx)
    }
    pub fn v_body(&self) -> Option<&'a ASTNode> {
        self.node.v_body(self.ctx)
    }
}

impl<'a> Ref<'a, ForStatement> {
    pub fn v_initialization_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_initialization_expression(self.ctx)
    }
    pub fn v_condition(&self) -> Option<&'a ASTNode> {
        self.node.v_condition(self.ctx)
    }
    pub fn v_loop_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_loop_expression(self.ctx)
    }
    pub fn v_body(&self) -> Option<&'a ASTNode> {
        self.node.v_body(self.ctx)
    }
}

impl<'a> Ref<'a, Return> {
    pub fn v_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_expression(self.ctx)
    }
    pub fn v_function_return_parameters(&self) -> Option<&'a ParameterList> {
        self.node.v_function_return_parameters(self.ctx)
    }
}

impl<'a> Ref<'a, EmitStatement> {
    pub fn v_event_call(&self) -> Option<&'a FunctionCall> {
        self.node.v_event_call(self.ctx)
    }
}

impl<'a> Ref<'a, RevertStatement> {
    pub fn v_error_call(&self) -> Option<&'a FunctionCall> {
        self.node.v_error_call(self.ctx)
    }
}

impl<'a> Ref<'a, TryStatement> {
    pub fn v_external_call(&self) -> Option<&'a FunctionCall> {
        self.node.v_external_call(self.ctx)
    }
    pub fn v_clauses(&self) -> Vec<&'a TryCatchClause> {
        self.node.v_clauses(self.ctx)
    }
}

impl<'a> Ref<'a, TryCatchClause> {
    pub fn v_parameters(&self) -> Option<&'a ParameterList> {
        self.node.v_parameters(self.ctx)
    }
    pub fn v_block(&self) -> Option<&'a Block> {
        self.node.v_block(self.ctx)
    }
}

impl<'a> Ref<'a, VariableDeclarationStatement> {
    pub fn v_declarations(&self) -> Vec<Option<&'a VariableDeclaration>> {
        self.node.v_declarations(self.ctx)
    }
    pub fn v_initial_value(&self) -> Option<&'a ASTNode> {
        self.node.v_initial_value(self.ctx)
    }
}

impl<'a> Ref<'a, InlineAssembly> {
    pub fn v_yul_body(&self) -> Option<&'a YulBlock> {
        self.node.v_yul_body(self.ctx)
    }
}

impl<'a> Ref<'a, UncheckedBlock> {
    pub fn v_statements(&self) -> Vec<&'a ASTNode> {
        self.node.v_statements(self.ctx)
    }
}

// ─── Type Names ────────────────────────────────────────────────────────────

impl<'a> Ref<'a, ArrayTypeName> {
    pub fn v_base_type(&self) -> Option<&'a ASTNode> {
        self.node.v_base_type(self.ctx)
    }
    pub fn v_length(&self) -> Option<&'a ASTNode> {
        self.node.v_length(self.ctx)
    }
}

impl<'a> Ref<'a, FunctionTypeName> {
    pub fn v_parameter_types(&self) -> Option<&'a ParameterList> {
        self.node.v_parameter_types(self.ctx)
    }
    pub fn v_return_parameter_types(&self) -> Option<&'a ParameterList> {
        self.node.v_return_parameter_types(self.ctx)
    }
}

impl<'a> Ref<'a, Mapping> {
    pub fn v_key_type(&self) -> Option<&'a ASTNode> {
        self.node.v_key_type(self.ctx)
    }
    pub fn v_value_type(&self) -> Option<&'a ASTNode> {
        self.node.v_value_type(self.ctx)
    }
}

// ─── Yul ───────────────────────────────────────────────────────────────────

impl<'a> Ref<'a, YulBlock> {
    pub fn v_statements(&self) -> Vec<&'a ASTNode> {
        self.node.v_statements(self.ctx)
    }
}

impl<'a> Ref<'a, YulFunctionCall> {
    pub fn v_function_name(&self) -> Option<&'a YulIdentifier> {
        self.node.v_function_name(self.ctx)
    }
    pub fn v_arguments(&self) -> Vec<&'a ASTNode> {
        self.node.v_arguments(self.ctx)
    }
}

impl<'a> Ref<'a, YulVariableDeclaration> {
    pub fn v_variables(&self) -> Vec<&'a YulTypedName> {
        self.node.v_variables(self.ctx)
    }
    pub fn v_value(&self) -> Option<&'a ASTNode> {
        self.node.v_value(self.ctx)
    }
}

impl<'a> Ref<'a, YulAssignment> {
    pub fn v_variable_names(&self) -> Vec<&'a YulIdentifier> {
        self.node.v_variable_names(self.ctx)
    }
    pub fn v_value(&self) -> Option<&'a ASTNode> {
        self.node.v_value(self.ctx)
    }
}

impl<'a> Ref<'a, YulExpressionStatement> {
    pub fn v_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_expression(self.ctx)
    }
}

impl<'a> Ref<'a, YulIf> {
    pub fn v_condition(&self) -> Option<&'a ASTNode> {
        self.node.v_condition(self.ctx)
    }
    pub fn v_body(&self) -> Option<&'a YulBlock> {
        self.node.v_body(self.ctx)
    }
}

impl<'a> Ref<'a, YulSwitch> {
    pub fn v_expression(&self) -> Option<&'a ASTNode> {
        self.node.v_expression(self.ctx)
    }
    pub fn v_cases(&self) -> Vec<&'a YulCase> {
        self.node.v_cases(self.ctx)
    }
}

impl<'a> Ref<'a, YulForLoop> {
    pub fn v_pre(&self) -> Option<&'a YulBlock> {
        self.node.v_pre(self.ctx)
    }
    pub fn v_condition(&self) -> Option<&'a ASTNode> {
        self.node.v_condition(self.ctx)
    }
    pub fn v_post(&self) -> Option<&'a YulBlock> {
        self.node.v_post(self.ctx)
    }
    pub fn v_body(&self) -> Option<&'a YulBlock> {
        self.node.v_body(self.ctx)
    }
}

impl<'a> Ref<'a, YulFunctionDefinition> {
    pub fn v_parameters(&self) -> Vec<&'a YulTypedName> {
        self.node.v_parameters(self.ctx)
    }
    pub fn v_return_variables(&self) -> Vec<&'a YulTypedName> {
        self.node.v_return_variables(self.ctx)
    }
    pub fn v_body(&self) -> Option<&'a YulBlock> {
        self.node.v_body(self.ctx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::context::ASTContext;

    fn make_base(id: NodeId) -> NodeBase {
        NodeBase::new(id, "0:0:0".to_string(), None)
    }

    fn make_expr_base() -> ExpressionBase {
        ExpressionBase {
            type_string: "uint256".to_string(),
            type_identifier: None,
        }
    }

    /// Port of TS identifier.spec.ts — test v_referenced_declaration
    #[test]
    fn test_identifier_v_referenced_declaration() {
        let mut ctx = ASTContext::new();

        let my_var = VariableDeclaration {
            base: make_base(2),
            constant: true,
            indexed: false,
            name: "myVar".to_string(),
            name_location: None,
            scope: 0,
            state_variable: false,
            storage_location: DataLocation::Default,
            visibility: StateVariableVisibility::Default,
            mutability: Mutability::Constant,
            type_string: "uint256".to_string(),
            type_identifier: Some("t_uint256".to_string()),
            type_name: Some(1),
            override_specifier: None,
            value: None,
            documentation: None,
            function_selector: None,
        };

        let identifier = Identifier {
            base: make_base(5),
            expr: make_expr_base(),
            name: "myVar".to_string(),
            referenced_declaration: 2,
            overloaded_declarations: vec![],
        };

        ctx.register_or_replace(ASTNode::VariableDeclaration(my_var));
        ctx.register_or_replace(ASTNode::Identifier(identifier));

        // Test with direct (self, ctx) API
        if let Some(ASTNode::Identifier(ident)) = ctx.locate(5) {
            let resolved = ident.v_referenced_declaration(&ctx);
            assert!(resolved.is_some());
            assert_eq!(resolved.unwrap().id(), 2);
        } else {
            panic!("Expected Identifier at ID 5");
        }

        // Test with Ref wrapper API (TS-like)
        let ident_ref = ctx.ref_identifier(5).unwrap();
        let resolved = ident_ref.v_referenced_declaration();
        assert!(resolved.is_some());
        assert_eq!(resolved.unwrap().id(), 2);
        // Also verify Deref gives access to raw fields
        assert_eq!(ident_ref.name, "myVar");
        assert_eq!(ident_ref.referenced_declaration, 2);
    }

    /// Test that builtins (ID = -1) return None
    #[test]
    fn test_identifier_builtin_reference() {
        let mut ctx = ASTContext::new();

        let identifier = Identifier {
            base: make_base(1),
            expr: make_expr_base(),
            name: "require".to_string(),
            referenced_declaration: -1, // builtin
            overloaded_declarations: vec![],
        };

        ctx.register_or_replace(ASTNode::Identifier(identifier));

        let ident_ref = ctx.ref_identifier(1).unwrap();
        assert!(ident_ref.v_referenced_declaration().is_none());
        assert_eq!(ident_ref.v_identifier_type(), ExternalReferenceType::Builtin);
    }

    fn make_source_unit(id: NodeId, children: Vec<NodeId>) -> SourceUnit {
        SourceUnit {
            base: make_base(id),
            source_entry_key: "entry.sol".to_string(),
            source_list_index: 0,
            absolute_path: "entry.sol".to_string(),
            exported_symbols: Default::default(),
            license: None,
            children,
        }
    }

    fn make_function_def(id: NodeId, name: &str, scope: NodeId, params: NodeId, rets: NodeId, body: Option<NodeId>) -> FunctionDefinition {
        FunctionDefinition {
            base: make_base(id),
            name: name.to_string(),
            name_location: None,
            scope,
            kind: FunctionKind::Function,
            is_virtual: false,
            visibility: FunctionVisibility::Public,
            state_mutability: FunctionStateMutability::NonPayable,
            is_constructor: false,
            parameters: params,
            return_parameters: rets,
            modifiers: vec![],
            override_specifier: None,
            body,
            documentation: None,
            signature: None,
            selector: None,
        }
    }

    fn make_contract_def(id: NodeId, name: &str, scope: NodeId, children: Vec<NodeId>) -> ContractDefinition {
        ContractDefinition {
            base: make_base(id),
            name: name.to_string(),
            name_location: None,
            scope,
            kind: ContractKind::Contract,
            is_abstract: false,
            fully_implemented: true,
            linearized_base_contracts: vec![id],
            used_errors: vec![],
            used_events: vec![],
            documentation: None,
            base_slot_expression: None,
            dangling_documentation: None,
            children,
        }
    }

    /// Port of TS function_definition.spec.ts — test v_scope and v_parameters
    #[test]
    fn test_function_definition_v_scope() {
        let mut ctx = ASTContext::new();

        let unit = make_source_unit(1, vec![6]);

        let args = ParameterList {
            base: make_base(4),
            parameters: vec![],
        };
        let rets = ParameterList {
            base: make_base(5),
            parameters: vec![],
        };
        let body = Block {
            base: make_base(3),
            documentation: None,
            dangling_documentation: None,
            statements: vec![],
        };

        let mut func = make_function_def(6, "myFunc", 1, 4, 5, Some(3));
        func.kind = FunctionKind::Free;
        func.visibility = FunctionVisibility::Internal;
        func.state_mutability = FunctionStateMutability::Pure;

        ctx.register_or_replace(ASTNode::SourceUnit(unit));
        ctx.register_or_replace(ASTNode::Block(body));
        ctx.register_or_replace(ASTNode::ParameterList(args));
        ctx.register_or_replace(ASTNode::ParameterList(rets));
        ctx.register_or_replace(ASTNode::FunctionDefinition(func));

        // Test via Ref
        let fd_ref = ctx.ref_function_definition(6).unwrap();
        let scope = fd_ref.v_scope();
        assert!(scope.is_some());
        assert_eq!(scope.unwrap().id(), 1);

        // Test v_parameters
        let params = fd_ref.v_parameters();
        assert!(params.is_some());
        assert!(params.unwrap().parameters.is_empty());

        // Test v_body
        let body = fd_ref.v_body();
        assert!(body.is_some());
    }

    /// Test ContractDefinition v-getters
    #[test]
    fn test_contract_definition_v_functions() {
        let mut ctx = ASTContext::new();

        let args = ParameterList {
            base: make_base(10),
            parameters: vec![],
        };
        let rets = ParameterList {
            base: make_base(11),
            parameters: vec![],
        };
        let func = make_function_def(3, "myFunc", 1, 10, 11, None);
        let contract = make_contract_def(1, "MyContract", 0, vec![3]);

        ctx.register_or_replace(ASTNode::ContractDefinition(contract));
        ctx.register_or_replace(ASTNode::FunctionDefinition(func));
        ctx.register_or_replace(ASTNode::ParameterList(args));
        ctx.register_or_replace(ASTNode::ParameterList(rets));

        let cd_ref = ctx.ref_contract_definition(1).unwrap();

        // v_functions
        let funcs = cd_ref.v_functions();
        assert_eq!(funcs.len(), 1);
        assert_eq!(funcs[0].name, "myFunc");

        // v_state_variables (empty)
        let vars = cd_ref.v_state_variables();
        assert!(vars.is_empty());

        // v_constructor (no constructor)
        assert!(cd_ref.v_constructor().is_none());

        // is_subclass_of
        assert!(cd_ref.is_subclass_of(1)); // self
    }

    /// Test FunctionCall v-getters (v_callee, v_function_name, etc.)
    #[test]
    fn test_function_call_v_callee() {
        let mut ctx = ASTContext::new();

        // Create: foo(42) where foo is an Identifier
        let ident = Identifier {
            base: make_base(1),
            expr: ExpressionBase {
                type_string: "function (uint256)".to_string(),
                type_identifier: None,
            },
            name: "foo".to_string(),
            referenced_declaration: -1,
            overloaded_declarations: vec![],
        };

        let lit = Literal {
            base: make_base(2),
            expr: make_expr_base(),
            kind: LiteralKind::Number,
            hex_value: String::new(),
            value: Some("42".to_string()),
            subdenomination: None,
            computed_value: None,
        };

        let fc = FunctionCall {
            base: make_base(3),
            expr: make_expr_base(),
            kind: FunctionCallKind::FunctionCall,
            expression: 1,
            arguments: vec![2],
            names: vec![],
        };

        ctx.register_or_replace(ASTNode::Identifier(ident));
        ctx.register_or_replace(ASTNode::Literal(lit));
        ctx.register_or_replace(ASTNode::FunctionCall(fc));

        let fc_ref = ctx.ref_function_call(3).unwrap();

        // v_callee should unwrap to the Identifier
        let callee = fc_ref.v_callee();
        assert!(callee.is_some());
        assert_eq!(callee.unwrap().id(), 1);

        // v_function_name
        assert_eq!(fc_ref.v_function_name(), "foo");

        // v_identifier
        assert_eq!(fc_ref.v_identifier(), "foo");

        // v_arguments
        let args = fc_ref.v_arguments();
        assert_eq!(args.len(), 1);
        assert_eq!(args[0].id(), 2);

        // v_function_call_type (builtin since referenced_declaration is -1)
        assert_eq!(fc_ref.v_function_call_type(), ExternalReferenceType::Builtin);
    }

    /// Test SourceUnit v-getters
    #[test]
    fn test_source_unit_v_contracts() {
        let mut ctx = ASTContext::new();

        let mut contract = make_contract_def(2, "MyContract", 1, vec![]);
        contract.linearized_base_contracts = vec![2];

        let pragma = PragmaDirective {
            base: make_base(3),
            literals: vec!["solidity".to_string(), "^0.8.0".to_string()],
        };

        let mut unit = make_source_unit(1, vec![3, 2]);
        unit.absolute_path = "test.sol".to_string();

        ctx.register_or_replace(ASTNode::SourceUnit(unit));
        ctx.register_or_replace(ASTNode::ContractDefinition(contract));
        ctx.register_or_replace(ASTNode::PragmaDirective(pragma));

        let su_ref = ctx.ref_source_unit(1).unwrap();

        // v_contracts
        let contracts = su_ref.v_contracts();
        assert_eq!(contracts.len(), 1);
        assert_eq!(contracts[0].name, "MyContract");

        // v_pragma_directives
        let pragmas = su_ref.v_pragma_directives();
        assert_eq!(pragmas.len(), 1);
        assert_eq!(pragmas[0].literals[0], "solidity");

        // v_functions (empty)
        assert!(su_ref.v_functions().is_empty());
    }

    /// Test VariableDeclaration v-getters
    #[test]
    fn test_variable_declaration_v_scope() {
        let mut ctx = ASTContext::new();

        let mut unit = make_source_unit(1, vec![2]);
        unit.absolute_path = "entry.sol".to_string();

        let var = VariableDeclaration {
            base: make_base(2),
            constant: false,
            indexed: false,
            name: "myVar".to_string(),
            name_location: None,
            scope: 1,
            state_variable: false,
            storage_location: DataLocation::Default,
            visibility: StateVariableVisibility::Default,
            mutability: Mutability::Mutable,
            type_string: "uint256".to_string(),
            type_identifier: Some("t_uint256".to_string()),
            type_name: None,
            override_specifier: None,
            value: None,
            documentation: None,
            function_selector: None,
        };

        ctx.register_or_replace(ASTNode::SourceUnit(unit));
        ctx.register_or_replace(ASTNode::VariableDeclaration(var));

        let vd_ref = ctx.ref_variable_declaration(2).unwrap();
        let scope = vd_ref.v_scope();
        assert!(scope.is_some());
        assert_eq!(scope.unwrap().id(), 1);
    }

    /// Test the Ref::context() accessor
    #[test]
    fn test_ref_context_access() {
        let mut ctx = ASTContext::new();
        let pragma = PragmaDirective {
            base: make_base(1),
            literals: vec!["solidity".to_string()],
        };
        ctx.register_or_replace(ASTNode::PragmaDirective(pragma));

        let pd_ref = ctx.ref_pragma_directive(1).unwrap();
        // Can access the context from the Ref
        assert!(pd_ref.context().contains(1));
        assert!(!pd_ref.context().contains(999));
    }
}
