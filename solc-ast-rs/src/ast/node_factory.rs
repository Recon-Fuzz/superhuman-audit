//! AST Node Factory — programmatic construction of AST nodes.
//!
//! Port of the TypeScript `AstNodeFactory` class. Provides `make_*` methods
//! for every node type, auto-incrementing IDs, and deep-copy with ID remapping.
//!
//! # Example
//! ```ignore
//! use solc_ast_rs::ast::node_factory::ASTNodeFactory;
//! use solc_ast_rs::ast::context::ASTContext;
//!
//! let mut ctx = ASTContext::new();
//! let mut factory = ASTNodeFactory::new(&mut ctx);
//!
//! let params = factory.make_parameter_list(vec![]);
//! let rets = factory.make_parameter_list(vec![]);
//! let func = factory.make_function_definition(
//!     0, FunctionKind::Function, "transfer",
//!     false, FunctionVisibility::Public,
//!     FunctionStateMutability::NonPayable,
//!     false, params, rets, vec![], None, None, None, None,
//! );
//! ```

use std::collections::HashMap;

use indexmap::IndexMap;

use crate::ast::constants::*;
use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::*;

/// Factory for programmatic AST node construction.
///
/// Mirrors the TypeScript `AstNodeFactory`. Each `make_*` method:
/// 1. Allocates the next sequential ID
/// 2. Constructs the node with `src = "0:0:0"`
/// 3. Registers it in the context
/// 4. Returns the assigned `NodeId`
pub struct ASTNodeFactory<'a> {
    ctx: &'a mut ASTContext,
    last_id: NodeId,
}

impl<'a> ASTNodeFactory<'a> {
    /// Create a new factory bound to the given context.
    /// IDs will continue from the context's current highest ID.
    pub fn new(ctx: &'a mut ASTContext) -> Self {
        let last_id = ctx.last_id();
        Self { ctx, last_id }
    }

    /// Create a factory with a specific starting ID.
    pub fn with_start_id(ctx: &'a mut ASTContext, start_id: NodeId) -> Self {
        Self {
            ctx,
            last_id: start_id,
        }
    }

    /// Get a mutable reference to the underlying context.
    pub fn ctx_mut(&mut self) -> &mut ASTContext {
        self.ctx
    }

    /// Get the next auto-incremented ID.
    fn next_id(&mut self) -> NodeId {
        self.last_id += 1;
        self.last_id
    }

    /// Get the current last assigned ID.
    pub fn last_id(&self) -> NodeId {
        self.last_id
    }

    /// Get a reference to the underlying context.
    pub fn context(&self) -> &ASTContext {
        self.ctx
    }

    /// Get a mutable reference to the underlying context.
    pub fn context_mut(&mut self) -> &mut ASTContext {
        self.ctx
    }

    /// Create a `NodeBase` with an auto-incremented ID.
    fn make_base(&mut self) -> NodeBase {
        NodeBase::new(self.next_id(), "0:0:0".to_string(), None)
    }

    /// Create a default `ExpressionBase`.
    fn make_expr_base() -> ExpressionBase {
        ExpressionBase {
            type_string: String::new(),
            type_identifier: None,
        }
    }

    /// Create a default `TypeNameBase`.
    fn make_type_base() -> TypeNameBase {
        TypeNameBase {
            type_string: String::new(),
            type_identifier: None,
        }
    }

    /// Register a node and return its ID.
    fn register(&mut self, node: ASTNode) -> NodeId {
        let id = node.id();
        self.ctx.register_or_replace(node);
        id
    }

    // ═══════════════════════════════════════════════════════════════════════
    // Meta Nodes
    // ═══════════════════════════════════════════════════════════════════════

    /// Create a SourceUnit node.
    pub fn make_source_unit(
        &mut self,
        source_entry_key: &str,
        source_list_index: i32,
        absolute_path: &str,
        children: Vec<NodeId>,
        exported_symbols: Option<IndexMap<String, Vec<NodeId>>>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::SourceUnit(SourceUnit {
            base,
            source_entry_key: source_entry_key.to_string(),
            source_list_index,
            absolute_path: absolute_path.to_string(),
            exported_symbols: exported_symbols.unwrap_or_default(),
            license: None,
            children,
        }))
    }

    /// Create a PragmaDirective node.
    pub fn make_pragma_directive(&mut self, literals: Vec<String>) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::PragmaDirective(PragmaDirective { base, literals }))
    }

    /// Create an ImportDirective node.
    pub fn make_import_directive(
        &mut self,
        file: &str,
        absolute_path: &str,
        unit_alias: &str,
        source_unit: NodeId,
        symbol_aliases: Vec<SymbolAlias>,
        scope: NodeId,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::ImportDirective(ImportDirective {
            base,
            file: file.to_string(),
            absolute_path: absolute_path.to_string(),
            unit_alias: unit_alias.to_string(),
            symbol_aliases,
            scope,
            source_unit,
        }))
    }

    /// Create an InheritanceSpecifier node.
    pub fn make_inheritance_specifier(
        &mut self,
        base_type: NodeId,
        arguments: Vec<NodeId>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::InheritanceSpecifier(InheritanceSpecifier {
            base,
            base_type,
            arguments,
        }))
    }

    /// Create a ModifierInvocation node.
    pub fn make_modifier_invocation(
        &mut self,
        modifier_name: NodeId,
        arguments: Vec<NodeId>,
        kind: Option<ModifierInvocationKind>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::ModifierInvocation(ModifierInvocation {
            base,
            modifier_name,
            arguments,
            kind,
        }))
    }

    /// Create an OverrideSpecifier node.
    pub fn make_override_specifier(&mut self, overrides: Vec<NodeId>) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::OverrideSpecifier(OverrideSpecifier {
            base,
            overrides,
        }))
    }

    /// Create a ParameterList node.
    pub fn make_parameter_list(&mut self, parameters: Vec<NodeId>) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::ParameterList(ParameterList { base, parameters }))
    }

    /// Create a StructuredDocumentation node.
    pub fn make_structured_documentation(&mut self, text: &str) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::StructuredDocumentation(
            StructuredDocumentationNode {
                base,
                text: text.to_string(),
            },
        ))
    }

    /// Create a UsingForDirective node.
    pub fn make_using_for_directive(
        &mut self,
        library_name: Option<NodeId>,
        type_name: Option<NodeId>,
        is_global: bool,
        function_list: Option<Vec<UsingForFunctionEntry>>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::UsingForDirective(UsingForDirective {
            base,
            is_global,
            library_name,
            function_list,
            type_name,
        }))
    }

    /// Create an IdentifierPath node.
    pub fn make_identifier_path(
        &mut self,
        name: &str,
        referenced_declaration: NodeId,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::IdentifierPath(IdentifierPath {
            base,
            name: name.to_string(),
            referenced_declaration,
        }))
    }

    // ═══════════════════════════════════════════════════════════════════════
    // Declaration Nodes
    // ═══════════════════════════════════════════════════════════════════════

    /// Create a ContractDefinition node.
    pub fn make_contract_definition(
        &mut self,
        name: &str,
        scope: NodeId,
        kind: ContractKind,
        is_abstract: bool,
        fully_implemented: bool,
        linearized_base_contracts: Vec<NodeId>,
        used_errors: Vec<NodeId>,
        used_events: Vec<NodeId>,
        documentation: Option<Documentation>,
        children: Vec<NodeId>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::ContractDefinition(ContractDefinition {
            base,
            name: name.to_string(),
            name_location: None,
            scope,
            kind,
            is_abstract,
            fully_implemented,
            linearized_base_contracts,
            used_errors,
            used_events,
            documentation,
            base_slot_expression: None,
            dangling_documentation: None,
            children,
        }))
    }

    /// Create a FunctionDefinition node.
    pub fn make_function_definition(
        &mut self,
        scope: NodeId,
        kind: FunctionKind,
        name: &str,
        is_virtual: bool,
        visibility: FunctionVisibility,
        state_mutability: FunctionStateMutability,
        is_constructor: bool,
        parameters: NodeId,
        return_parameters: NodeId,
        modifiers: Vec<NodeId>,
        override_specifier: Option<NodeId>,
        body: Option<NodeId>,
        documentation: Option<Documentation>,
        name_location: Option<String>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::FunctionDefinition(FunctionDefinition {
            base,
            name: name.to_string(),
            name_location,
            scope,
            kind,
            is_virtual,
            visibility,
            state_mutability,
            is_constructor,
            parameters,
            return_parameters,
            modifiers,
            override_specifier,
            body,
            documentation,
            signature: None,
            selector: None,
        }))
    }

    /// Create a ModifierDefinition node.
    pub fn make_modifier_definition(
        &mut self,
        name: &str,
        is_virtual: bool,
        visibility: &str,
        parameters: NodeId,
        override_specifier: Option<NodeId>,
        body: Option<NodeId>,
        documentation: Option<Documentation>,
        name_location: Option<String>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::ModifierDefinition(ModifierDefinition {
            base,
            name: name.to_string(),
            name_location,
            is_virtual,
            visibility: visibility.to_string(),
            parameters,
            override_specifier,
            body,
            documentation,
        }))
    }

    /// Create a VariableDeclaration node.
    #[allow(clippy::too_many_arguments)]
    pub fn make_variable_declaration(
        &mut self,
        name: &str,
        scope: NodeId,
        state_variable: bool,
        constant: bool,
        mutability: Mutability,
        type_name: Option<NodeId>,
        storage_location: DataLocation,
        indexed: bool,
        visibility: StateVariableVisibility,
        override_specifier: Option<NodeId>,
        documentation: Option<Documentation>,
        name_location: Option<String>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::VariableDeclaration(VariableDeclaration {
            base,
            constant,
            indexed,
            name: name.to_string(),
            name_location,
            scope,
            state_variable,
            storage_location,
            visibility,
            mutability,
            type_string: String::new(),
            type_identifier: None,
            type_name,
            override_specifier,
            value: None,
            documentation,
            function_selector: None,
        }))
    }

    /// Create a StructDefinition node.
    pub fn make_struct_definition(
        &mut self,
        name: &str,
        scope: NodeId,
        visibility: &str,
        members: Vec<NodeId>,
        documentation: Option<Documentation>,
        name_location: Option<String>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::StructDefinition(StructDefinition {
            base,
            name: name.to_string(),
            name_location,
            scope,
            visibility: visibility.to_string(),
            members,
            documentation,
            canonical_name: None,
            dangling_documentation: None,
        }))
    }

    /// Create an EnumDefinition node.
    pub fn make_enum_definition(
        &mut self,
        name: &str,
        members: Vec<NodeId>,
        documentation: Option<Documentation>,
        name_location: Option<String>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::EnumDefinition(EnumDefinition {
            base,
            name: name.to_string(),
            name_location,
            members,
            documentation,
            canonical_name: None,
            dangling_documentation: None,
        }))
    }

    /// Create an EnumValue node.
    pub fn make_enum_value(&mut self, name: &str, name_location: Option<String>) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::EnumValue(EnumValue {
            base,
            name: name.to_string(),
            name_location,
        }))
    }

    /// Create an ErrorDefinition node.
    pub fn make_error_definition(
        &mut self,
        name: &str,
        parameters: NodeId,
        documentation: Option<Documentation>,
        name_location: Option<String>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::ErrorDefinition(ErrorDefinition {
            base,
            name: name.to_string(),
            name_location,
            parameters,
            documentation,
            error_selector: None,
            signature: None,
            selector: None,
        }))
    }

    /// Create an EventDefinition node.
    pub fn make_event_definition(
        &mut self,
        anonymous: bool,
        name: &str,
        parameters: NodeId,
        documentation: Option<Documentation>,
        name_location: Option<String>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::EventDefinition(EventDefinition {
            base,
            anonymous,
            name: name.to_string(),
            name_location,
            parameters,
            documentation,
            event_selector: None,
            signature: None,
            topic: None,
        }))
    }

    /// Create a UserDefinedValueTypeDefinition node.
    pub fn make_user_defined_value_type_definition(
        &mut self,
        name: &str,
        underlying_type: NodeId,
        name_location: Option<String>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::UserDefinedValueTypeDefinition(
            UserDefinedValueTypeDefinition {
                base,
                name: name.to_string(),
                name_location,
                underlying_type,
                canonical_name: None,
            },
        ))
    }

    // ═══════════════════════════════════════════════════════════════════════
    // Expression Nodes
    // ═══════════════════════════════════════════════════════════════════════

    /// Create an Identifier node.
    pub fn make_identifier(
        &mut self,
        name: &str,
        referenced_declaration: NodeId,
        type_string: &str,
        type_identifier: Option<String>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::Identifier(Identifier {
            base,
            expr: ExpressionBase {
                type_string: type_string.to_string(),
                type_identifier,
            },
            name: name.to_string(),
            referenced_declaration,
            overloaded_declarations: vec![],
        }))
    }

    /// Create an Identifier for a specific declaration, inferring type info.
    pub fn make_identifier_for(&mut self, target_id: NodeId) -> Option<NodeId> {
        let (name, type_string) = {
            let node = self.ctx.locate(target_id)?;
            match node {
                ASTNode::VariableDeclaration(vd) => {
                    (vd.name.clone(), vd.type_string.clone())
                }
                ASTNode::ContractDefinition(cd) => {
                    let ts = format!("type(contract {})", cd.name);
                    (cd.name.clone(), ts)
                }
                ASTNode::EnumDefinition(ed) => {
                    let cname = ed.canonical_name.as_deref().unwrap_or(&ed.name);
                    let ts = format!("type(enum {})", cname);
                    (ed.name.clone(), ts)
                }
                ASTNode::StructDefinition(sd) => {
                    let cname = sd.canonical_name.as_deref().unwrap_or(&sd.name);
                    let ts = format!("type(struct {} storage pointer)", cname);
                    (sd.name.clone(), ts)
                }
                ASTNode::UserDefinedValueTypeDefinition(udvt) => {
                    let cname = udvt.canonical_name.as_deref().unwrap_or(&udvt.name);
                    let ts = format!("type({})", cname);
                    (udvt.name.clone(), ts)
                }
                ASTNode::FunctionDefinition(fd) => {
                    let params_id = fd.parameters;
                    let returns_id = fd.return_parameters;
                    let visibility = fd.visibility;
                    let state_mutability = fd.state_mutability;
                    let name = fd.name.clone();
                    // Build type string by inspecting parameter lists
                    let param_types = Self::collect_param_type_strings(self.ctx, params_id);
                    let return_types = Self::collect_param_type_strings(self.ctx, returns_id);
                    let mut ts = format!("function ({})", param_types.join(","));
                    if state_mutability != FunctionStateMutability::NonPayable {
                        let mut_str = match state_mutability {
                            FunctionStateMutability::Pure => "pure",
                            FunctionStateMutability::View => "view",
                            FunctionStateMutability::Payable => "payable",
                            _ => "",
                        };
                        if !mut_str.is_empty() {
                            ts.push(' ');
                            ts.push_str(mut_str);
                        }
                    }
                    let vis_str = match visibility {
                        FunctionVisibility::Internal => "internal",
                        FunctionVisibility::External => "external",
                        FunctionVisibility::Public => "public",
                        FunctionVisibility::Private => "private",
                        _ => "",
                    };
                    if !vis_str.is_empty() {
                        ts.push(' ');
                        ts.push_str(vis_str);
                    }
                    if !return_types.is_empty() {
                        ts.push_str(&format!(" returns ({})", return_types.join(",")));
                    }
                    (name, ts)
                }
                ASTNode::EventDefinition(ev) => {
                    let params_id = ev.parameters;
                    let name = ev.name.clone();
                    let param_types = Self::collect_param_type_strings(self.ctx, params_id);
                    let ts = format!("function ({})", param_types.join(","));
                    (name, ts)
                }
                ASTNode::ErrorDefinition(er) => {
                    let params_id = er.parameters;
                    let name = er.name.clone();
                    let param_types = Self::collect_param_type_strings(self.ctx, params_id);
                    let ts = format!("function ({})", param_types.join(","));
                    (name, ts)
                }
                ASTNode::ImportDirective(imp) => {
                    if imp.unit_alias.is_empty() {
                        return None;
                    }
                    (imp.unit_alias.clone(), "<missing>".to_string())
                }
                _ => return None,
            }
        };
        Some(self.make_identifier(&name, target_id, &type_string, None))
    }

    /// Collect type_string values from each VariableDeclaration in a ParameterList.
    fn collect_param_type_strings(ctx: &ASTContext, param_list_id: NodeId) -> Vec<String> {
        if let Some(ASTNode::ParameterList(pl)) = ctx.locate(param_list_id) {
            pl.parameters.iter().filter_map(|&param_id| {
                if let Some(ASTNode::VariableDeclaration(vd)) = ctx.locate(param_id) {
                    if vd.type_string.is_empty() {
                        None
                    } else {
                        Some(vd.type_string.clone())
                    }
                } else {
                    None
                }
            }).collect()
        } else {
            vec![]
        }
    }

    /// Create a Literal node.
    pub fn make_literal(
        &mut self,
        kind: LiteralKind,
        value: Option<&str>,
        hex_value: &str,
        subdenomination: Option<Subdenomination>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::Literal(Literal {
            base,
            expr: Self::make_expr_base(),
            kind,
            hex_value: hex_value.to_string(),
            value: value.map(|s| s.to_string()),
            subdenomination,
            computed_value: None,
        }))
    }

    /// Create a BinaryOperation node.
    pub fn make_binary_operation(
        &mut self,
        operator: &str,
        left_expression: NodeId,
        right_expression: NodeId,
        user_function: Option<NodeId>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::BinaryOperation(BinaryOperation {
            base,
            expr: Self::make_expr_base(),
            operator: operator.to_string(),
            left_expression,
            right_expression,
            user_function,
        }))
    }

    /// Create a UnaryOperation node.
    pub fn make_unary_operation(
        &mut self,
        operator: &str,
        prefix: bool,
        sub_expression: NodeId,
        user_function: Option<NodeId>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::UnaryOperation(UnaryOperation {
            base,
            expr: Self::make_expr_base(),
            prefix,
            operator: operator.to_string(),
            sub_expression,
            user_function,
        }))
    }

    /// Create an Assignment node.
    pub fn make_assignment(
        &mut self,
        operator: &str,
        left_hand_side: NodeId,
        right_hand_side: NodeId,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::Assignment(Assignment {
            base,
            expr: Self::make_expr_base(),
            operator: operator.to_string(),
            left_hand_side,
            right_hand_side,
        }))
    }

    /// Create a Conditional node.
    pub fn make_conditional(
        &mut self,
        condition: NodeId,
        true_expression: NodeId,
        false_expression: NodeId,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::Conditional(Conditional {
            base,
            expr: Self::make_expr_base(),
            condition,
            true_expression,
            false_expression,
        }))
    }

    /// Create a FunctionCall node.
    pub fn make_function_call(
        &mut self,
        expression: NodeId,
        arguments: Vec<NodeId>,
        kind: FunctionCallKind,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::FunctionCall(FunctionCall {
            base,
            expr: Self::make_expr_base(),
            kind,
            expression,
            arguments,
            names: vec![],
        }))
    }

    /// Create a FunctionCallOptions node.
    pub fn make_function_call_options(
        &mut self,
        expression: NodeId,
        options: IndexMap<String, NodeId>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::FunctionCallOptions(FunctionCallOptions {
            base,
            expr: Self::make_expr_base(),
            expression,
            options,
        }))
    }

    /// Create a MemberAccess node.
    pub fn make_member_access(
        &mut self,
        expression: NodeId,
        member_name: &str,
        referenced_declaration: NodeId,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::MemberAccess(MemberAccess {
            base,
            expr: Self::make_expr_base(),
            member_name: member_name.to_string(),
            expression,
            referenced_declaration,
        }))
    }

    /// Create an IndexAccess node.
    pub fn make_index_access(
        &mut self,
        base_expression: NodeId,
        index_expression: Option<NodeId>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::IndexAccess(IndexAccess {
            base,
            expr: Self::make_expr_base(),
            base_expression,
            index_expression,
        }))
    }

    /// Create an IndexRangeAccess node.
    pub fn make_index_range_access(
        &mut self,
        base_expression: NodeId,
        start_expression: Option<NodeId>,
        end_expression: Option<NodeId>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::IndexRangeAccess(IndexRangeAccess {
            base,
            expr: Self::make_expr_base(),
            base_expression,
            start_expression,
            end_expression,
        }))
    }

    /// Create a NewExpression node.
    pub fn make_new_expression(&mut self, type_name: NodeId) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::NewExpression(NewExpression {
            base,
            expr: Self::make_expr_base(),
            type_name,
        }))
    }

    /// Create a TupleExpression node.
    pub fn make_tuple_expression(
        &mut self,
        is_inline_array: bool,
        components: Vec<Option<NodeId>>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::TupleExpression(TupleExpression {
            base,
            expr: Self::make_expr_base(),
            is_inline_array,
            components,
        }))
    }

    /// Create an ElementaryTypeNameExpression node.
    pub fn make_elementary_type_name_expression(
        &mut self,
        type_name: ElementaryTypeNameOrString,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::ElementaryTypeNameExpression(
            ElementaryTypeNameExpression {
                base,
                expr: Self::make_expr_base(),
                type_name,
            },
        ))
    }

    // ═══════════════════════════════════════════════════════════════════════
    // Statement Nodes
    // ═══════════════════════════════════════════════════════════════════════

    /// Create a Block node.
    pub fn make_block(&mut self, statements: Vec<NodeId>) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::Block(Block {
            base,
            documentation: None,
            dangling_documentation: None,
            statements,
        }))
    }

    /// Create an ExpressionStatement node.
    pub fn make_expression_statement(&mut self, expression: NodeId) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::ExpressionStatement(ExpressionStatement {
            base,
            documentation: None,
            expression,
        }))
    }

    /// Create an IfStatement node.
    pub fn make_if_statement(
        &mut self,
        condition: NodeId,
        true_body: NodeId,
        false_body: Option<NodeId>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::IfStatement(IfStatement {
            base,
            documentation: None,
            condition,
            true_body,
            false_body,
        }))
    }

    /// Create a WhileStatement node.
    pub fn make_while_statement(&mut self, condition: NodeId, body: NodeId) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::WhileStatement(WhileStatement {
            base,
            documentation: None,
            condition,
            body,
        }))
    }

    /// Create a DoWhileStatement node.
    pub fn make_do_while_statement(&mut self, condition: NodeId, body: NodeId) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::DoWhileStatement(DoWhileStatement {
            base,
            documentation: None,
            condition,
            body,
        }))
    }

    /// Create a ForStatement node.
    pub fn make_for_statement(
        &mut self,
        initialization_expression: Option<NodeId>,
        condition: Option<NodeId>,
        loop_expression: Option<NodeId>,
        body: NodeId,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::ForStatement(ForStatement {
            base,
            documentation: None,
            initialization_expression,
            condition,
            loop_expression,
            body,
        }))
    }

    /// Create a Break node.
    pub fn make_break(&mut self) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::Break(Break {
            base,
            documentation: None,
        }))
    }

    /// Create a Continue node.
    pub fn make_continue(&mut self) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::Continue(Continue {
            base,
            documentation: None,
        }))
    }

    /// Create a Return node.
    pub fn make_return(
        &mut self,
        function_return_parameters: NodeId,
        expression: Option<NodeId>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::Return(Return {
            base,
            documentation: None,
            function_return_parameters,
            expression,
        }))
    }

    /// Create an EmitStatement node.
    pub fn make_emit_statement(&mut self, event_call: NodeId) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::EmitStatement(EmitStatement {
            base,
            documentation: None,
            event_call,
        }))
    }

    /// Create a RevertStatement node.
    pub fn make_revert_statement(&mut self, error_call: NodeId) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::RevertStatement(RevertStatement {
            base,
            documentation: None,
            error_call,
        }))
    }

    /// Create a TryStatement node.
    pub fn make_try_statement(
        &mut self,
        external_call: NodeId,
        clauses: Vec<NodeId>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::TryStatement(TryStatement {
            base,
            documentation: None,
            external_call,
            clauses,
        }))
    }

    /// Create a TryCatchClause node.
    pub fn make_try_catch_clause(
        &mut self,
        error_name: &str,
        parameters: Option<NodeId>,
        block: NodeId,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::TryCatchClause(TryCatchClause {
            base,
            documentation: None,
            error_name: error_name.to_string(),
            parameters,
            block,
        }))
    }

    /// Create a VariableDeclarationStatement node.
    pub fn make_variable_declaration_statement(
        &mut self,
        declarations: Vec<Option<NodeId>>,
        initial_value: Option<NodeId>,
    ) -> NodeId {
        let base = self.make_base();
        let assignments = declarations.clone();
        self.register(ASTNode::VariableDeclarationStatement(
            VariableDeclarationStatement {
                base,
                documentation: None,
                assignments,
                declarations,
                initial_value,
            },
        ))
    }

    /// Create an InlineAssembly node.
    pub fn make_inline_assembly(
        &mut self,
        yul_body: Option<NodeId>,
        evm_version: Option<String>,
        flags: Option<Vec<String>>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::InlineAssembly(InlineAssembly {
            base,
            documentation: None,
            external_references: vec![],
            operations: None,
            yul_body,
            flags,
            evm_version,
        }))
    }

    /// Create a PlaceholderStatement node.
    pub fn make_placeholder_statement(&mut self) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::PlaceholderStatement(PlaceholderStatement {
            base,
            documentation: None,
        }))
    }

    /// Create an UncheckedBlock node.
    pub fn make_unchecked_block(&mut self, statements: Vec<NodeId>) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::UncheckedBlock(UncheckedBlock {
            base,
            documentation: None,
            dangling_documentation: None,
            statements,
        }))
    }

    // ═══════════════════════════════════════════════════════════════════════
    // Type Name Nodes
    // ═══════════════════════════════════════════════════════════════════════

    /// Create an ElementaryTypeName node.
    pub fn make_elementary_type_name(
        &mut self,
        name: &str,
        type_string: &str,
        state_mutability: AddressPayability,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::ElementaryTypeName(ElementaryTypeName {
            base,
            type_base: TypeNameBase {
                type_string: type_string.to_string(),
                type_identifier: None,
            },
            name: name.to_string(),
            state_mutability,
        }))
    }

    /// Create an ArrayTypeName node.
    pub fn make_array_type_name(
        &mut self,
        base_type: NodeId,
        length: Option<NodeId>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::ArrayTypeName(ArrayTypeName {
            base,
            type_base: Self::make_type_base(),
            base_type,
            length,
        }))
    }

    /// Create a FunctionTypeName node.
    pub fn make_function_type_name(
        &mut self,
        parameter_types: NodeId,
        return_parameter_types: NodeId,
        visibility: FunctionVisibility,
        state_mutability: FunctionStateMutability,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::FunctionTypeName(FunctionTypeName {
            base,
            type_base: Self::make_type_base(),
            visibility,
            state_mutability,
            parameter_types,
            return_parameter_types,
        }))
    }

    /// Create a Mapping node.
    pub fn make_mapping(&mut self, key_type: NodeId, value_type: NodeId) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::Mapping(Mapping {
            base,
            type_base: Self::make_type_base(),
            key_type,
            value_type,
        }))
    }

    /// Create a UserDefinedTypeName node.
    pub fn make_user_defined_type_name(
        &mut self,
        referenced_declaration: NodeId,
        path: Option<NodeId>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::UserDefinedTypeName(UserDefinedTypeName {
            base,
            type_base: Self::make_type_base(),
            name: None,
            referenced_declaration,
            path,
        }))
    }

    // ═══════════════════════════════════════════════════════════════════════
    // Yul Nodes
    // ═══════════════════════════════════════════════════════════════════════

    /// Create a YulBlock node.
    pub fn make_yul_block(&mut self, statements: Vec<NodeId>) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::YulBlock(YulBlock { base, statements }))
    }

    /// Create a YulLiteral node.
    pub fn make_yul_literal(
        &mut self,
        kind: &str,
        value: Option<&str>,
        hex_value: Option<&str>,
        yul_type: Option<&str>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::YulLiteral(YulLiteral {
            base,
            kind: kind.to_string(),
            value: value.map(|s| s.to_string()),
            hex_value: hex_value.map(|s| s.to_string()),
            yul_type: yul_type.map(|s| s.to_string()),
        }))
    }

    /// Create a YulIdentifier node.
    pub fn make_yul_identifier(&mut self, name: &str) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::YulIdentifier(YulIdentifier {
            base,
            name: name.to_string(),
        }))
    }

    /// Create a YulTypedName node.
    pub fn make_yul_typed_name(&mut self, name: &str, yul_type: Option<&str>) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::YulTypedName(YulTypedName {
            base,
            name: name.to_string(),
            yul_type: yul_type.map(|s| s.to_string()),
        }))
    }

    /// Create a YulFunctionCall node.
    pub fn make_yul_function_call(
        &mut self,
        function_name: NodeId,
        arguments: Vec<NodeId>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::YulFunctionCall(YulFunctionCall {
            base,
            function_name,
            arguments,
        }))
    }

    /// Create a YulVariableDeclaration node.
    pub fn make_yul_variable_declaration(
        &mut self,
        variables: Vec<NodeId>,
        value: Option<NodeId>,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::YulVariableDeclaration(YulVariableDeclaration {
            base,
            variables,
            value,
        }))
    }

    /// Create a YulExpressionStatement node.
    pub fn make_yul_expression_statement(&mut self, expression: NodeId) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::YulExpressionStatement(YulExpressionStatement {
            base,
            expression,
        }))
    }

    /// Create a YulAssignment node.
    pub fn make_yul_assignment(
        &mut self,
        variable_names: Vec<NodeId>,
        value: NodeId,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::YulAssignment(YulAssignment {
            base,
            variable_names,
            value,
        }))
    }

    /// Create a YulIf node.
    pub fn make_yul_if(&mut self, condition: NodeId, body: NodeId) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::YulIf(YulIf {
            base,
            condition,
            body,
        }))
    }

    /// Create a YulCase node.
    pub fn make_yul_case(&mut self, value: YulCaseValue, body: NodeId) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::YulCase(YulCase { base, value, body }))
    }

    /// Create a YulSwitch node.
    pub fn make_yul_switch(&mut self, expression: NodeId, cases: Vec<NodeId>) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::YulSwitch(YulSwitch {
            base,
            expression,
            cases,
        }))
    }

    /// Create a YulContinue node.
    pub fn make_yul_continue(&mut self) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::YulContinue(YulContinue { base }))
    }

    /// Create a YulBreak node.
    pub fn make_yul_break(&mut self) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::YulBreak(YulBreak { base }))
    }

    /// Create a YulLeave node.
    pub fn make_yul_leave(&mut self) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::YulLeave(YulLeave { base }))
    }

    /// Create a YulForLoop node.
    pub fn make_yul_for_loop(
        &mut self,
        pre: NodeId,
        condition: NodeId,
        post: NodeId,
        body: NodeId,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::YulForLoop(YulForLoop {
            base,
            pre,
            condition,
            post,
            body,
        }))
    }

    /// Create a YulFunctionDefinition node.
    pub fn make_yul_function_definition(
        &mut self,
        name: &str,
        parameters: Vec<NodeId>,
        return_variables: Vec<NodeId>,
        body: NodeId,
    ) -> NodeId {
        let base = self.make_base();
        self.register(ASTNode::YulFunctionDefinition(YulFunctionDefinition {
            base,
            name: name.to_string(),
            parameters,
            return_variables,
            body,
        }))
    }

    // ═══════════════════════════════════════════════════════════════════════
    // Deep Copy with ID Remapping
    // ═══════════════════════════════════════════════════════════════════════

    /// Deep-copy a subtree rooted at `root_id`, assigning new IDs to all nodes.
    ///
    /// Returns the new root ID and a mapping from old IDs to new IDs.
    /// All internal cross-references (children, referenced_declaration, scope, etc.)
    /// are remapped to the new IDs.
    pub fn copy(&mut self, root_id: NodeId) -> Option<(NodeId, HashMap<NodeId, NodeId>)> {
        // Phase 1: Collect all node IDs in the subtree
        let all_ids = self.ctx.get_children_ids(root_id, true);
        if all_ids.is_empty() {
            return None;
        }

        // Phase 2: Assign new IDs
        let mut id_map: HashMap<NodeId, NodeId> = HashMap::new();
        for old_id in &all_ids {
            id_map.insert(*old_id, self.next_id());
        }

        // Phase 3: Clone each node and remap IDs
        for old_id in &all_ids {
            let new_id = id_map[old_id];
            if let Some(node) = self.ctx.locate(*old_id) {
                let mut cloned = node.clone();
                // Update the base ID
                cloned.base_mut().id = new_id;
                cloned.base_mut().src = "0:0:0".to_string();
                cloned.base_mut().raw = None;
                cloned.base_mut().parent = None;

                // Remap internal references
                remap_node_ids(&mut cloned, &id_map);

                self.ctx.register_or_replace(cloned);
            }
        }

        let new_root = id_map[&root_id];
        Some((new_root, id_map))
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// ID Remapping Helpers
// ═══════════════════════════════════════════════════════════════════════════

/// Remap a single NodeId using the provided mapping.
fn remap_id(id: &mut NodeId, map: &HashMap<NodeId, NodeId>) {
    if let Some(&new_id) = map.get(id) {
        *id = new_id;
    }
}

/// Remap an optional NodeId.
fn remap_opt(id: &mut Option<NodeId>, map: &HashMap<NodeId, NodeId>) {
    if let Some(inner) = id {
        remap_id(inner, map);
    }
}

/// Remap a Vec of NodeIds.
fn remap_vec(ids: &mut Vec<NodeId>, map: &HashMap<NodeId, NodeId>) {
    for id in ids.iter_mut() {
        remap_id(id, map);
    }
}

/// Remap a Vec of Option<NodeId>.
fn remap_opt_vec(ids: &mut Vec<Option<NodeId>>, map: &HashMap<NodeId, NodeId>) {
    for slot in ids.iter_mut() {
        remap_opt(slot, map);
    }
}

/// Remap all NodeId references within an ASTNode.
fn remap_node_ids(node: &mut ASTNode, map: &HashMap<NodeId, NodeId>) {
    match node {
        // Meta
        ASTNode::SourceUnit(n) => {
            remap_vec(&mut n.children, map);
            for ids in n.exported_symbols.values_mut() {
                remap_vec(ids, map);
            }
        }
        ASTNode::PragmaDirective(_) => {}
        ASTNode::ImportDirective(n) => {
            remap_id(&mut n.scope, map);
            remap_id(&mut n.source_unit, map);
            for alias in &mut n.symbol_aliases {
                remap_id(&mut alias.foreign, map);
            }
        }
        ASTNode::InheritanceSpecifier(n) => {
            remap_id(&mut n.base_type, map);
            remap_vec(&mut n.arguments, map);
        }
        ASTNode::ModifierInvocation(n) => {
            remap_id(&mut n.modifier_name, map);
            remap_vec(&mut n.arguments, map);
        }
        ASTNode::OverrideSpecifier(n) => {
            remap_vec(&mut n.overrides, map);
        }
        ASTNode::ParameterList(n) => {
            remap_vec(&mut n.parameters, map);
        }
        ASTNode::StructuredDocumentation(_) => {}
        ASTNode::UsingForDirective(n) => {
            remap_opt(&mut n.library_name, map);
            remap_opt(&mut n.type_name, map);
            if let Some(ref mut fns) = n.function_list {
                for entry in fns.iter_mut() {
                    match entry {
                        UsingForFunctionEntry::Plain(id) => remap_id(id, map),
                        UsingForFunctionEntry::Operator(op) => remap_id(&mut op.definition, map),
                    }
                }
            }
        }
        ASTNode::IdentifierPath(n) => {
            remap_id(&mut n.referenced_declaration, map);
        }

        // Declarations
        ASTNode::ContractDefinition(n) => {
            remap_id(&mut n.scope, map);
            remap_vec(&mut n.linearized_base_contracts, map);
            remap_vec(&mut n.used_errors, map);
            remap_vec(&mut n.used_events, map);
            remap_opt(&mut n.base_slot_expression, map);
            remap_vec(&mut n.children, map);
            remap_doc(&mut n.documentation, map);
        }
        ASTNode::FunctionDefinition(n) => {
            remap_id(&mut n.scope, map);
            remap_id(&mut n.parameters, map);
            remap_id(&mut n.return_parameters, map);
            remap_vec(&mut n.modifiers, map);
            remap_opt(&mut n.override_specifier, map);
            remap_opt(&mut n.body, map);
            remap_doc(&mut n.documentation, map);
        }
        ASTNode::ModifierDefinition(n) => {
            remap_id(&mut n.parameters, map);
            remap_opt(&mut n.override_specifier, map);
            remap_opt(&mut n.body, map);
            remap_doc(&mut n.documentation, map);
        }
        ASTNode::VariableDeclaration(n) => {
            remap_id(&mut n.scope, map);
            remap_opt(&mut n.type_name, map);
            remap_opt(&mut n.override_specifier, map);
            remap_opt(&mut n.value, map);
            remap_doc(&mut n.documentation, map);
        }
        ASTNode::StructDefinition(n) => {
            remap_id(&mut n.scope, map);
            remap_vec(&mut n.members, map);
            remap_doc(&mut n.documentation, map);
        }
        ASTNode::EnumDefinition(n) => {
            remap_vec(&mut n.members, map);
            remap_doc(&mut n.documentation, map);
        }
        ASTNode::EnumValue(_) => {}
        ASTNode::ErrorDefinition(n) => {
            remap_id(&mut n.parameters, map);
            remap_doc(&mut n.documentation, map);
        }
        ASTNode::EventDefinition(n) => {
            remap_id(&mut n.parameters, map);
            remap_doc(&mut n.documentation, map);
        }
        ASTNode::UserDefinedValueTypeDefinition(n) => {
            remap_id(&mut n.underlying_type, map);
        }

        // Expressions
        ASTNode::Identifier(n) => {
            remap_id(&mut n.referenced_declaration, map);
            remap_vec(&mut n.overloaded_declarations, map);
        }
        ASTNode::Literal(_) => {}
        ASTNode::BinaryOperation(n) => {
            remap_id(&mut n.left_expression, map);
            remap_id(&mut n.right_expression, map);
            remap_opt(&mut n.user_function, map);
        }
        ASTNode::UnaryOperation(n) => {
            remap_id(&mut n.sub_expression, map);
            remap_opt(&mut n.user_function, map);
        }
        ASTNode::Assignment(n) => {
            remap_id(&mut n.left_hand_side, map);
            remap_id(&mut n.right_hand_side, map);
        }
        ASTNode::Conditional(n) => {
            remap_id(&mut n.condition, map);
            remap_id(&mut n.true_expression, map);
            remap_id(&mut n.false_expression, map);
        }
        ASTNode::FunctionCall(n) => {
            remap_id(&mut n.expression, map);
            remap_vec(&mut n.arguments, map);
        }
        ASTNode::FunctionCallOptions(n) => {
            remap_id(&mut n.expression, map);
            for id in n.options.values_mut() {
                remap_id(id, map);
            }
        }
        ASTNode::MemberAccess(n) => {
            remap_id(&mut n.expression, map);
            remap_id(&mut n.referenced_declaration, map);
        }
        ASTNode::IndexAccess(n) => {
            remap_id(&mut n.base_expression, map);
            remap_opt(&mut n.index_expression, map);
        }
        ASTNode::IndexRangeAccess(n) => {
            remap_id(&mut n.base_expression, map);
            remap_opt(&mut n.start_expression, map);
            remap_opt(&mut n.end_expression, map);
        }
        ASTNode::NewExpression(n) => {
            remap_id(&mut n.type_name, map);
        }
        ASTNode::TupleExpression(n) => {
            remap_opt_vec(&mut n.components, map);
        }
        ASTNode::ElementaryTypeNameExpression(n) => {
            if let ElementaryTypeNameOrString::Node(id) = &mut n.type_name {
                remap_id(id, map);
            }
        }

        // Statements
        ASTNode::Block(n) => {
            remap_vec(&mut n.statements, map);
        }
        ASTNode::ExpressionStatement(n) => {
            remap_id(&mut n.expression, map);
        }
        ASTNode::IfStatement(n) => {
            remap_id(&mut n.condition, map);
            remap_id(&mut n.true_body, map);
            remap_opt(&mut n.false_body, map);
        }
        ASTNode::WhileStatement(n) => {
            remap_id(&mut n.condition, map);
            remap_id(&mut n.body, map);
        }
        ASTNode::DoWhileStatement(n) => {
            remap_id(&mut n.condition, map);
            remap_id(&mut n.body, map);
        }
        ASTNode::ForStatement(n) => {
            remap_opt(&mut n.initialization_expression, map);
            remap_opt(&mut n.condition, map);
            remap_opt(&mut n.loop_expression, map);
            remap_id(&mut n.body, map);
        }
        ASTNode::Break(_) => {}
        ASTNode::Continue(_) => {}
        ASTNode::Return(n) => {
            remap_id(&mut n.function_return_parameters, map);
            remap_opt(&mut n.expression, map);
        }
        ASTNode::Throw(_) => {}
        ASTNode::EmitStatement(n) => {
            remap_id(&mut n.event_call, map);
        }
        ASTNode::RevertStatement(n) => {
            remap_id(&mut n.error_call, map);
        }
        ASTNode::TryStatement(n) => {
            remap_id(&mut n.external_call, map);
            remap_vec(&mut n.clauses, map);
        }
        ASTNode::TryCatchClause(n) => {
            remap_opt(&mut n.parameters, map);
            remap_id(&mut n.block, map);
        }
        ASTNode::VariableDeclarationStatement(n) => {
            remap_opt_vec(&mut n.assignments, map);
            remap_opt_vec(&mut n.declarations, map);
            remap_opt(&mut n.initial_value, map);
        }
        ASTNode::InlineAssembly(n) => {
            remap_opt(&mut n.yul_body, map);
        }
        ASTNode::PlaceholderStatement(_) => {}
        ASTNode::UncheckedBlock(n) => {
            remap_vec(&mut n.statements, map);
        }

        // Type Names
        ASTNode::ElementaryTypeName(_) => {}
        ASTNode::ArrayTypeName(n) => {
            remap_id(&mut n.base_type, map);
            remap_opt(&mut n.length, map);
        }
        ASTNode::FunctionTypeName(n) => {
            remap_id(&mut n.parameter_types, map);
            remap_id(&mut n.return_parameter_types, map);
        }
        ASTNode::Mapping(n) => {
            remap_id(&mut n.key_type, map);
            remap_id(&mut n.value_type, map);
        }
        ASTNode::UserDefinedTypeName(n) => {
            remap_id(&mut n.referenced_declaration, map);
            remap_opt(&mut n.path, map);
        }

        // Yul
        ASTNode::YulBlock(n) => {
            remap_vec(&mut n.statements, map);
        }
        ASTNode::YulLiteral(_) => {}
        ASTNode::YulIdentifier(_) => {}
        ASTNode::YulTypedName(_) => {}
        ASTNode::YulFunctionCall(n) => {
            remap_id(&mut n.function_name, map);
            remap_vec(&mut n.arguments, map);
        }
        ASTNode::YulVariableDeclaration(n) => {
            remap_vec(&mut n.variables, map);
            remap_opt(&mut n.value, map);
        }
        ASTNode::YulExpressionStatement(n) => {
            remap_id(&mut n.expression, map);
        }
        ASTNode::YulAssignment(n) => {
            remap_vec(&mut n.variable_names, map);
            remap_id(&mut n.value, map);
        }
        ASTNode::YulIf(n) => {
            remap_id(&mut n.condition, map);
            remap_id(&mut n.body, map);
        }
        ASTNode::YulCase(n) => {
            if let YulCaseValue::Node(id) = &mut n.value {
                remap_id(id, map);
            }
            remap_id(&mut n.body, map);
        }
        ASTNode::YulSwitch(n) => {
            remap_id(&mut n.expression, map);
            remap_vec(&mut n.cases, map);
        }
        ASTNode::YulContinue(_) => {}
        ASTNode::YulBreak(_) => {}
        ASTNode::YulLeave(_) => {}
        ASTNode::YulForLoop(n) => {
            remap_id(&mut n.pre, map);
            remap_id(&mut n.condition, map);
            remap_id(&mut n.post, map);
            remap_id(&mut n.body, map);
        }
        ASTNode::YulFunctionDefinition(n) => {
            remap_vec(&mut n.parameters, map);
            remap_vec(&mut n.return_variables, map);
            remap_id(&mut n.body, map);
        }
    }
}

/// Remap a Documentation field.
fn remap_doc(doc: &mut Option<Documentation>, map: &HashMap<NodeId, NodeId>) {
    if let Some(Documentation::Node(id)) = doc {
        remap_id(id, map);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_auto_incrementing_ids() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);

        let p1 = factory.make_parameter_list(vec![]);
        let p2 = factory.make_parameter_list(vec![]);
        let p3 = factory.make_parameter_list(vec![]);

        assert_eq!(p1, 1);
        assert_eq!(p2, 2);
        assert_eq!(p3, 3);
        assert_eq!(factory.last_id(), 3);
    }

    #[test]
    fn test_nodes_registered_in_context() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);

        let id = factory.make_pragma_directive(vec!["solidity".to_string(), "^0.8.0".to_string()]);
        drop(factory);

        assert!(ctx.contains(id));
        let node = ctx.locate(id).unwrap();
        assert_eq!(node.node_type(), "PragmaDirective");
    }

    #[test]
    fn test_make_function_definition() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);

        let params = factory.make_parameter_list(vec![]);
        let rets = factory.make_parameter_list(vec![]);
        let body = factory.make_block(vec![]);
        let func = factory.make_function_definition(
            0,
            FunctionKind::Function,
            "transfer",
            false,
            FunctionVisibility::Public,
            FunctionStateMutability::NonPayable,
            false,
            params,
            rets,
            vec![],
            None,
            Some(body),
            None,
            None,
        );

        drop(factory);

        let node = ctx.locate(func).unwrap();
        if let ASTNode::FunctionDefinition(fd) = node {
            assert_eq!(fd.name, "transfer");
            assert_eq!(fd.parameters, params);
            assert_eq!(fd.return_parameters, rets);
            assert_eq!(fd.body, Some(body));
        } else {
            panic!("Expected FunctionDefinition");
        }
    }

    #[test]
    fn test_make_contract_with_children() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);

        let params = factory.make_parameter_list(vec![]);
        let rets = factory.make_parameter_list(vec![]);
        let func = factory.make_function_definition(
            0,
            FunctionKind::Function,
            "foo",
            false,
            FunctionVisibility::Public,
            FunctionStateMutability::NonPayable,
            false,
            params,
            rets,
            vec![],
            None,
            None,
            None,
            None,
        );
        let contract = factory.make_contract_definition(
            "MyContract",
            0,
            ContractKind::Contract,
            false,
            true,
            vec![],
            vec![],
            vec![],
            None,
            vec![func],
        );

        drop(factory);

        let node = ctx.locate(contract).unwrap();
        assert_eq!(node.children_ids(), vec![func]);
    }

    #[test]
    fn test_make_identifier_for() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);

        let var = factory.make_variable_declaration(
            "myVar",
            0,
            true,
            false,
            Mutability::Mutable,
            None,
            DataLocation::Default,
            false,
            StateVariableVisibility::Public,
            None,
            None,
            None,
        );

        let ident_id = factory.make_identifier_for(var).unwrap();

        drop(factory);

        let node = ctx.locate(ident_id).unwrap();
        if let ASTNode::Identifier(ident) = node {
            assert_eq!(ident.name, "myVar");
            assert_eq!(ident.referenced_declaration, var);
        } else {
            panic!("Expected Identifier");
        }
    }

    #[test]
    fn test_copy_subtree() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);

        // Build: block { return 42; }
        let lit = factory.make_literal(LiteralKind::Number, Some("42"), "", None);
        let ret = factory.make_return(0, Some(lit));
        let block = factory.make_block(vec![ret]);

        // Copy the block subtree
        let (new_block, id_map) = factory.copy(block).unwrap();

        assert_ne!(new_block, block);
        assert_eq!(id_map.len(), 3); // block + return + literal

        drop(factory);

        // Verify the copy has correct internal references
        let new_block_node = ctx.locate(new_block).unwrap();
        let new_stmts = new_block_node.children_ids();
        assert_eq!(new_stmts.len(), 1);

        let new_ret_id = new_stmts[0];
        assert_ne!(new_ret_id, ret);
        assert_eq!(new_ret_id, id_map[&ret]);
    }

    #[test]
    fn test_yul_nodes() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);

        let lit = factory.make_yul_literal("number", Some("42"), None, None);
        let ident = factory.make_yul_identifier("x");
        let typed = factory.make_yul_typed_name("y", Some("u256"));
        let call_name = factory.make_yul_identifier("add");
        let call = factory.make_yul_function_call(call_name, vec![lit, ident]);
        let var_decl = factory.make_yul_variable_declaration(vec![typed], Some(call));
        let expr_stmt = factory.make_yul_expression_statement(call);
        let assignment_name = factory.make_yul_identifier("x");
        let assignment_val = factory.make_yul_literal("number", Some("1"), None, None);
        let assignment = factory.make_yul_assignment(vec![assignment_name], assignment_val);
        let block = factory.make_yul_block(vec![var_decl, expr_stmt, assignment]);

        let brk = factory.make_yul_break();
        let cont = factory.make_yul_continue();
        let leave = factory.make_yul_leave();

        let cond = factory.make_yul_identifier("flag");
        let if_body = factory.make_yul_block(vec![brk]);
        let yul_if = factory.make_yul_if(cond, if_body);

        let case_lit = factory.make_yul_literal("number", Some("0"), None, None);
        let case_body = factory.make_yul_block(vec![cont]);
        let case1 = factory.make_yul_case(YulCaseValue::Node(case_lit), case_body);
        let default_body = factory.make_yul_block(vec![leave]);
        let case_default = factory.make_yul_case(YulCaseValue::Default, default_body);
        let switch_expr = factory.make_yul_identifier("val");
        let switch = factory.make_yul_switch(switch_expr, vec![case1, case_default]);

        let pre = factory.make_yul_block(vec![]);
        let loop_cond = factory.make_yul_identifier("i");
        let post = factory.make_yul_block(vec![]);
        let loop_body = factory.make_yul_block(vec![]);
        let for_loop = factory.make_yul_for_loop(pre, loop_cond, post, loop_body);

        let fn_body = factory.make_yul_block(vec![]);
        let fn_param = factory.make_yul_typed_name("a", None);
        let fn_ret = factory.make_yul_typed_name("r", None);
        let yul_fn = factory.make_yul_function_definition("helper", vec![fn_param], vec![fn_ret], fn_body);

        drop(factory);

        // Verify all nodes exist
        assert!(ctx.contains(block));
        assert!(ctx.contains(yul_if));
        assert!(ctx.contains(switch));
        assert!(ctx.contains(for_loop));
        assert!(ctx.contains(yul_fn));

        // Verify YulFunctionDefinition
        if let Some(ASTNode::YulFunctionDefinition(fd)) = ctx.locate(yul_fn) {
            assert_eq!(fd.name, "helper");
            assert_eq!(fd.parameters.len(), 1);
            assert_eq!(fd.return_variables.len(), 1);
        } else {
            panic!("Expected YulFunctionDefinition");
        }
    }

    #[test]
    fn test_continues_from_existing_context() {
        let mut ctx = ASTContext::new();

        // Pre-populate the context with a node at ID 100
        let node = ASTNode::PragmaDirective(PragmaDirective {
            base: NodeBase::new(100, "0:0:0".to_string(), None),
            literals: vec![],
        });
        ctx.register_or_replace(node);

        let mut factory = ASTNodeFactory::new(&mut ctx);
        let id = factory.make_pragma_directive(vec!["solidity".to_string()]);

        // Should start after 100
        assert_eq!(id, 101);
    }
}
