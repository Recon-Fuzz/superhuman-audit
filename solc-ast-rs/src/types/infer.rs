//! Type inference engine — port of the TS `InferType` class.
//!
//! Provides `type_of()` to infer the `TypeNode` of any AST expression,
//! plus signature/selector computation utilities.

use std::collections::HashSet;

use num_bigint::BigInt;

use crate::ast::constants::*;
use crate::ast::context::ASTContext;
use crate::ast::definitions::resolve_any_ext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::*;

use super::builtins::*;
use super::polymorphic::*;
use super::type_node::*;
use super::utils::*;

// ─── InferType Struct ────────────────────────────────────────────────────────

/// The main type inference engine.
///
/// Mirrors the TS `InferType` class. Holds a reference to the AST context
/// and the compiler version for version-gated inference rules.
pub struct InferType<'ctx> {
    pub version: String,
    pub ctx: &'ctx ASTContext,
}

impl<'ctx> InferType<'ctx> {
    pub fn new(ctx: &'ctx ASTContext, version: &str) -> Self {
        Self {
            version: version.to_string(),
            ctx,
        }
    }

    // ─── Main Dispatch ───────────────────────────────────────────────────

    /// Infer the type of an AST expression node.
    pub fn type_of(&self, node_id: NodeId) -> Option<TypeNode> {
        let node = self.ctx.locate(node_id)?;

        match node {
            ASTNode::Literal(lit) => self.type_of_literal(lit),
            ASTNode::Identifier(ident) => self.type_of_identifier(ident),
            ASTNode::BinaryOperation(op) => self.type_of_binary_operation(op),
            ASTNode::UnaryOperation(op) => self.type_of_unary_operation(op),
            ASTNode::Conditional(c) => self.type_of_conditional(c),
            ASTNode::FunctionCall(fc) => self.type_of_function_call(fc),
            ASTNode::MemberAccess(ma) => self.type_of_member_access(ma),
            ASTNode::IndexAccess(ia) => self.type_of_index_access(ia),
            ASTNode::IndexRangeAccess(ira) => self.type_of_index_range_access(ira),
            ASTNode::TupleExpression(te) => self.type_of_tuple(te),
            ASTNode::Assignment(a) => self.type_of_assignment(a),
            ASTNode::NewExpression(ne) => self.type_of_new_expression(ne),
            ASTNode::ElementaryTypeNameExpression(e) => {
                self.type_of_elementary_type_name_expression(e)
            }
            ASTNode::FunctionCallOptions(fco) => self.type_of(fco.expression),
            ASTNode::VariableDeclaration(vd) => self.variable_declaration_to_type_node(vd),
            _ => None,
        }
    }

    // ─── Literal ─────────────────────────────────────────────────────────

    fn type_of_literal(&self, lit: &Literal) -> Option<TypeNode> {
        match lit.kind {
            LiteralKind::Bool => Some(TypeNode::Bool),
            LiteralKind::Number => {
                // Check typeString for address literals
                if lit.expr.type_string == "address" {
                    return Some(TypeNode::Address(AddressType { payable: false }));
                }
                if lit.expr.type_string == "address payable" {
                    return Some(TypeNode::Address(AddressType { payable: true }));
                }

                // Use computed value (already includes subdenomination)
                if let Some(LiteralValue::Integer(ref v)) = lit.computed_value {
                    return Some(TypeNode::IntLiteral(IntLiteralType {
                        value: Some(v.clone()),
                    }));
                }

                // Check for rational
                if let Some(ref val) = lit.value {
                    if val.contains('.') {
                        return Some(TypeNode::RationalLiteral(RationalLiteralType {
                            numerator: None,
                            denominator: None,
                        }));
                    }
                }

                Some(TypeNode::IntLiteral(IntLiteralType { value: None }))
            }
            LiteralKind::String => {
                Some(TypeNode::StringLiteral(StringLiteralType {
                    value: lit.value.clone(),
                    kind: Some(StringLiteralKind::String),
                }))
            }
            LiteralKind::UnicodeString => {
                Some(TypeNode::StringLiteral(StringLiteralType {
                    value: lit.value.clone(),
                    kind: Some(StringLiteralKind::UnicodeString),
                }))
            }
            LiteralKind::HexString => {
                Some(TypeNode::StringLiteral(StringLiteralType {
                    value: lit.value.clone(),
                    kind: Some(StringLiteralKind::HexString),
                }))
            }
        }
    }

    // ─── Identifier ──────────────────────────────────────────────────────

    fn type_of_identifier(&self, ident: &Identifier) -> Option<TypeNode> {
        // Builtin reference
        if self.ctx.is_builtin_reference(ident.referenced_declaration) {
            return self.type_of_builtin(&ident.name, ident.base.parent);
        }

        // Handle identifiers inside ImportDirective (resolve symbol aliases).
        // Mirrors TS: walk imp.symbolAliases to find the alias whose foreign ID matches
        // this identifier, then resolve the original symbol via the imported SourceUnit.
        if let Some(parent_id) = ident.base.parent {
            if let Some(ASTNode::ImportDirective(imp)) = self.ctx.locate(parent_id) {
                // Try to resolve via symbol aliases first (for named imports like `import { A } from "..."`)
                for alias in &imp.symbol_aliases {
                    // Match: the foreign identifier in this alias must be our node
                    if alias.foreign != ident.base.id {
                        continue;
                    }

                    // Look up the original symbol in the imported source unit's exported symbols.
                    // The foreign name is the original name in the source file.
                    let foreign_name = if let Some(ASTNode::Identifier(foreign_ident)) = self.ctx.locate(alias.foreign) {
                        foreign_ident.name.clone()
                    } else {
                        ident.name.clone()
                    };

                    if let Some(ASTNode::SourceUnit(su)) = self.ctx.locate(imp.source_unit) {
                        for (sym_name, sym_ids) in &su.exported_symbols {
                            if *sym_name == foreign_name {
                                if let Some(&id) = sym_ids.first() {
                                    if let Some(resolved) = self.ctx.locate(id) {
                                        return self.resolve_imported_symbol(resolved);
                                    }
                                }
                            }
                        }
                    }
                }

                // Unit-aliased import (e.g., `import "./Foo.sol" as Foo`)
                // The identifier references the import directive itself
                if !imp.unit_alias.is_empty() {
                    return Some(TypeNode::ImportRef(ImportRefType {
                        source_unit: imp.source_unit,
                        path: Some(imp.file.clone()),
                        alias: Some(imp.unit_alias.clone()),
                    }));
                }
            }
        }

        let def = self.ctx.locate(ident.referenced_declaration)?;

        match def {
            ASTNode::VariableDeclaration(vd) => {
                self.variable_declaration_to_type_node(vd)
            }
            ASTNode::FunctionDefinition(fd) => self.fun_def_to_type(fd, false),
            ASTNode::ContractDefinition(cd) => Some(TypeNode::TypeName(TypeNameType {
                inner: Box::new(TypeNode::UserDefined(UserDefinedType {
                    name: get_fq_def_name(cd.base.id, self.ctx),
                    definition: cd.base.id,
                })),
            })),
            ASTNode::StructDefinition(sd) => Some(TypeNode::TypeName(TypeNameType {
                inner: Box::new(TypeNode::UserDefined(UserDefinedType {
                    name: get_fq_def_name(sd.base.id, self.ctx),
                    definition: sd.base.id,
                })),
            })),
            ASTNode::EnumDefinition(ed) => Some(TypeNode::TypeName(TypeNameType {
                inner: Box::new(TypeNode::UserDefined(UserDefinedType {
                    name: get_fq_def_name(ed.base.id, self.ctx),
                    definition: ed.base.id,
                })),
            })),
            ASTNode::EventDefinition(ed) => self.event_def_to_type(ed),
            ASTNode::ErrorDefinition(ed) => self.err_def_to_type(ed),
            ASTNode::ModifierDefinition(md) => Some(TypeNode::Modifier(ModifierType {
                name: md.name.clone(),
                parameters: self.resolve_param_type_nodes(md.parameters),
                definition: md.base.id,
            })),
            ASTNode::ImportDirective(imp) => Some(TypeNode::ImportRef(ImportRefType {
                source_unit: imp.source_unit,
                path: Some(imp.file.clone()),
                alias: if imp.unit_alias.is_empty() { None } else { Some(imp.unit_alias.clone()) },
            })),
            ASTNode::UserDefinedValueTypeDefinition(udvt) => {
                Some(TypeNode::TypeName(TypeNameType {
                    inner: Box::new(TypeNode::UserDefined(UserDefinedType {
                        name: udvt.name.clone(),
                        definition: udvt.base.id,
                    })),
                }))
            }
            _ => type_from_type_string(&ident.expr.type_string),
        }
    }

    /// Resolve an imported symbol to its TypeNode.
    /// Used by `type_of_identifier` when resolving through import aliases.
    fn resolve_imported_symbol(&self, node: &ASTNode) -> Option<TypeNode> {
        match node {
            ASTNode::ContractDefinition(cd) => Some(TypeNode::TypeName(TypeNameType {
                inner: Box::new(TypeNode::UserDefined(UserDefinedType {
                    name: cd.name.clone(),
                    definition: cd.base.id,
                })),
            })),
            ASTNode::StructDefinition(sd) => Some(TypeNode::TypeName(TypeNameType {
                inner: Box::new(TypeNode::UserDefined(UserDefinedType {
                    name: sd.name.clone(),
                    definition: sd.base.id,
                })),
            })),
            ASTNode::EnumDefinition(ed) => Some(TypeNode::TypeName(TypeNameType {
                inner: Box::new(TypeNode::UserDefined(UserDefinedType {
                    name: ed.name.clone(),
                    definition: ed.base.id,
                })),
            })),
            ASTNode::UserDefinedValueTypeDefinition(udvt) => Some(TypeNode::TypeName(TypeNameType {
                inner: Box::new(TypeNode::UserDefined(UserDefinedType {
                    name: udvt.name.clone(),
                    definition: udvt.base.id,
                })),
            })),
            ASTNode::ImportDirective(imp) => Some(TypeNode::ImportRef(ImportRefType {
                source_unit: imp.source_unit,
                path: Some(imp.file.clone()),
                alias: if imp.unit_alias.is_empty() { None } else { Some(imp.unit_alias.clone()) },
            })),
            ASTNode::FunctionDefinition(fd) => self.fun_def_to_type(fd, false),
            ASTNode::ErrorDefinition(ed) => self.err_def_to_type(ed),
            ASTNode::EventDefinition(ed) => self.event_def_to_type(ed),
            ASTNode::VariableDeclaration(vd) => self.variable_declaration_to_type_node(vd),
            _ => None,
        }
    }

    // ─── Builtin Dispatch ────────────────────────────────────────────────

    fn type_of_builtin(&self, name: &str, parent_id: Option<NodeId>) -> Option<TypeNode> {
        match name {
            "this" => {
                // Find containing contract
                let contract = self.find_enclosing_contract(parent_id?)?;
                if let ASTNode::ContractDefinition(cd) = self.ctx.locate(contract)? {
                    Some(TypeNode::UserDefined(UserDefinedType {
                        name: cd.name.clone(),
                        definition: contract,
                    }))
                } else {
                    None
                }
            }
            "super" => {
                let contract = self.find_enclosing_contract(parent_id?)?;
                Some(TypeNode::Super(SuperType {
                    contract_id: contract,
                }))
            }
            "type" => {
                // type() is special — handled in function call
                Some(TypeNode::BuiltinFunction(BuiltinFunctionType {
                    name: "type".to_string(),
                    parameters: vec![],
                    returns: vec![],
                }))
            }
            "require" => {
                // Context-aware: 1 arg, 2 args with string, or 2 args with error
                let mut arg_ts = vec![TypeNode::Bool];
                if let Some(pid) = parent_id {
                    if let Some(ASTNode::FunctionCall(fc)) = self.ctx.locate(pid) {
                        if fc.arguments.len() == 2 {
                            let second_type_str = self.type_of(fc.arguments[1]);
                            let is_error = matches!(second_type_str, Some(TypeNode::Error(_)));
                            if is_error {
                                arg_ts.push(TypeNode::Error(ErrorType {
                                    name: "Error".to_string(),
                                    parameters: vec![],
                                    definition: -1,
                                }));
                            } else {
                                arg_ts.push(TypeNode::Pointer(PointerType {
                                    to: Box::new(TypeNode::StringType(StringLocationType {
                                        location: DataLocation::Memory,
                                    })),
                                    location: DataLocation::Memory,
                                    kind: PointerKind::Ref,
                                }));
                            }
                        }
                    }
                }
                Some(TypeNode::BuiltinFunction(BuiltinFunctionType {
                    name: "require".to_string(),
                    parameters: arg_ts,
                    returns: vec![],
                }))
            }
            "revert" => {
                // Context-aware: 0 args or 1 string arg
                let mut arg_ts = vec![];
                if let Some(pid) = parent_id {
                    if let Some(ASTNode::FunctionCall(fc)) = self.ctx.locate(pid) {
                        if fc.arguments.len() == 1 {
                            arg_ts.push(TypeNode::Pointer(PointerType {
                                to: Box::new(TypeNode::StringType(StringLocationType {
                                    location: DataLocation::Memory,
                                })),
                                location: DataLocation::Memory,
                                kind: PointerKind::Ref,
                            }));
                        }
                    }
                }
                Some(TypeNode::BuiltinFunction(BuiltinFunctionType {
                    name: "revert".to_string(),
                    parameters: arg_ts,
                    returns: vec![],
                }))
            }
            _ => {
                // Look up in global builtins
                let builtins = global_builtins(&self.version);
                for (bname, btype) in &builtins {
                    if bname == name {
                        return Some(btype.clone());
                    }
                }
                None
            }
        }
    }

    fn find_enclosing_contract(&self, from: NodeId) -> Option<NodeId> {
        let mut current = Some(from);
        while let Some(id) = current {
            if matches!(self.ctx.locate(id), Some(ASTNode::ContractDefinition(_))) {
                return Some(id);
            }
            current = self.ctx.locate(id).and_then(|n| n.parent_id());
        }
        None
    }

    // ─── Binary Operation ────────────────────────────────────────────────

    fn type_of_binary_operation(&self, op: &BinaryOperation) -> Option<TypeNode> {
        // User-defined operator (Solidity 0.8.19+ operator overloading)
        if let Some(user_fn_id) = op.user_function {
            if let Some(ASTNode::FunctionDefinition(fd)) = self.ctx.locate(user_fn_id) {
                if let Some(TypeNode::Function(ft)) = self.fun_def_to_type(fd, false) {
                    return ft.returns.into_iter().next();
                }
            }
            return type_from_type_string(&op.expr.type_string);
        }

        // Comparison/equality/logical → always bool
        match op.operator.as_str() {
            "<" | ">" | "<=" | ">=" | "==" | "!=" | "&&" | "||" => {
                return Some(TypeNode::Bool)
            }
            _ => {}
        }

        let left_t = self.type_of(op.left_expression);
        let right_t = self.type_of(op.right_expression);

        // Constant folding: both operands are numeric literals (IntLiteral or RationalLiteral)
        let left_is_numeric_lit = matches!(
            &left_t,
            Some(TypeNode::IntLiteral(_)) | Some(TypeNode::RationalLiteral(_))
        );
        let right_is_numeric_lit = matches!(
            &right_t,
            Some(TypeNode::IntLiteral(_)) | Some(TypeNode::RationalLiteral(_))
        );
        if left_is_numeric_lit && right_is_numeric_lit {
            if let Some(result) = super::eval_const::eval_constant_expr(op.base.id, self.ctx) {
                match result {
                    LiteralValue::Integer(v) => {
                        return Some(TypeNode::IntLiteral(IntLiteralType {
                            value: Some(v),
                        }));
                    }
                    LiteralValue::Rational { numerator, denominator } => {
                        return Some(TypeNode::RationalLiteral(RationalLiteralType {
                            numerator: Some(numerator),
                            denominator: Some(denominator),
                        }));
                    }
                    _ => {}
                }
            }
        }

        // Power operator ** (version-specific)
        if op.operator == "**" {
            if version_satisfies(&self.version, ">=0.7.0") {
                return match &left_t {
                    Some(TypeNode::IntLiteral(_)) => {
                        Some(TypeNode::Int(IntType { n_bits: 256, signed: false }))
                    }
                    _ => left_t,
                };
            }
            if matches!(&left_t, Some(TypeNode::IntLiteral(_))) {
                return match &right_t {
                    Some(TypeNode::Int(_)) => right_t,
                    _ => Some(TypeNode::Int(IntType { n_bits: 256, signed: false })),
                };
            }
            return left_t;
        }

        // Arithmetic operators
        if matches!(op.operator.as_str(), "+" | "-" | "*" | "/" | "%") {
            return self.infer_common_type_opt(left_t.as_ref(), right_t.as_ref());
        }

        // Bit shift: take LHS type
        if matches!(op.operator.as_str(), "<<" | ">>") {
            return match &left_t {
                Some(TypeNode::IntLiteral(_)) => {
                    if version_satisfies(&self.version, ">=0.7.0") {
                        Some(TypeNode::Int(IntType { n_bits: 256, signed: false }))
                    } else {
                        right_t
                    }
                }
                _ => left_t,
            };
        }

        // Other bitwise: common type
        if matches!(op.operator.as_str(), "&" | "|" | "^") {
            return self.infer_common_type_opt(left_t.as_ref(), right_t.as_ref());
        }

        type_from_type_string(&op.expr.type_string)
    }

    // ─── Unary Operation ─────────────────────────────────────────────────

    fn type_of_unary_operation(&self, op: &UnaryOperation) -> Option<TypeNode> {
        // User-defined operator (Solidity 0.8.19+ operator overloading)
        if let Some(user_fn_id) = op.user_function {
            if let Some(ASTNode::FunctionDefinition(fd)) = self.ctx.locate(user_fn_id) {
                if let Some(TypeNode::Function(ft)) = self.fun_def_to_type(fd, false) {
                    return ft.returns.into_iter().next();
                }
            }
            return type_from_type_string(&op.expr.type_string);
        }

        match op.operator.as_str() {
            "!" => Some(TypeNode::Bool),
            "delete" => Some(TypeNode::Tuple(TupleType { elements: vec![] })),
            "-" | "+" | "~" => {
                let sub_t = self.type_of(op.sub_expression)?;
                // For numeric literals, try constant folding
                if matches!(sub_t, TypeNode::IntLiteral(_) | TypeNode::RationalLiteral(_)) {
                    if let Some(result) =
                        super::eval_const::eval_constant_expr(op.base.id, self.ctx)
                    {
                        match result {
                            LiteralValue::Integer(v) => {
                                return Some(TypeNode::IntLiteral(IntLiteralType {
                                    value: Some(v),
                                }));
                            }
                            LiteralValue::Rational { numerator, denominator } => {
                                return Some(TypeNode::RationalLiteral(RationalLiteralType {
                                    numerator: Some(numerator),
                                    denominator: Some(denominator),
                                }));
                            }
                            _ => {}
                        }
                    }
                }
                Some(sub_t)
            }
            "++" | "--" => self.type_of(op.sub_expression),
            _ => type_from_type_string(&op.expr.type_string),
        }
    }

    // ─── Conditional ─────────────────────────────────────────────────────

    fn type_of_conditional(&self, c: &Conditional) -> Option<TypeNode> {
        let true_t = self.type_of(c.true_expression);
        let false_t = self.type_of(c.false_expression);
        self.infer_common_type_opt(true_t.as_ref(), false_t.as_ref())
    }

    // ─── Assignment ──────────────────────────────────────────────────────

    fn type_of_assignment(&self, a: &Assignment) -> Option<TypeNode> {
        let lhs_id = strip_singleton_parens(a.left_hand_side, self.ctx);

        if let Some(ASTNode::TupleExpression(lhs_te)) = self.ctx.locate(lhs_id) {
            let rhs_t = self.type_of(a.right_hand_side)?;
            if let TypeNode::Tuple(ref rhs_tup) = rhs_t {
                let comps = &lhs_te.components;
                let mut res_ts: Vec<Option<TypeNode>> = Vec::new();
                for (i, comp) in comps.iter().enumerate() {
                    if let Some(comp_id) = comp {
                        res_ts.push(self.type_of(*comp_id));
                    } else {
                        // Omitted LHS component — use RHS type
                        res_ts.push(rhs_tup.elements.get(i).cloned().flatten());
                    }
                }
                return Some(TypeNode::Tuple(TupleType { elements: res_ts }));
            }
        }

        self.type_of(lhs_id)
    }

    // ─── Tuple Expression ────────────────────────────────────────────────

    fn type_of_tuple(&self, te: &TupleExpression) -> Option<TypeNode> {
        if te.is_inline_array {
            // Compute common element type from all components
            let elem_types: Vec<TypeNode> = te.components.iter()
                .filter_map(|comp| comp.and_then(|id| self.type_of(id)))
                .collect();
            if !elem_types.is_empty() {
                let mut common = elem_types[0].clone();
                for t in &elem_types[1..] {
                    if let Some(c) = self.infer_common_type(&common, t) {
                        common = c;
                    }
                }
                // Concretize IntLiteral
                if let TypeNode::IntLiteral(ref il) = common {
                    if let Some(ref val) = il.value {
                        if let Some(concrete) = smallest_fitting_type_for_value(val) {
                            common = TypeNode::Int(concrete);
                        }
                    }
                }
                let (gen_t, _) = generalize_type(&common);
                let elem_t = specialize_type_with_ctx(gen_t, DataLocation::Memory, self.ctx);
                let size = BigInt::from(elem_types.len());
                return Some(TypeNode::Pointer(PointerType {
                    to: Box::new(TypeNode::Array(ArrayType {
                        element_type: Box::new(elem_t),
                        size: Some(size),
                    })),
                    location: DataLocation::Memory,
                    kind: PointerKind::Ref,
                }));
            }
            return type_from_type_string(&te.expr.type_string);
        }

        // Single-element tuple: unwrap
        if te.components.len() == 1 {
            if let Some(comp_id) = te.components[0] {
                return self.type_of(comp_id);
            }
        }

        // Multi-element tuple
        let elements: Vec<Option<TypeNode>> = te
            .components
            .iter()
            .map(|comp| comp.and_then(|id| self.type_of(id)))
            .collect();
        Some(TypeNode::Tuple(TupleType { elements }))
    }

    // ─── Function Call ───────────────────────────────────────────────────

    fn type_of_function_call(&self, fc: &FunctionCall) -> Option<TypeNode> {
        match fc.kind {
            FunctionCallKind::StructConstructorCall => {
                return self.type_of_struct_constructor(fc);
            }
            FunctionCallKind::TypeConversion => {
                return self.type_of_type_conversion(fc);
            }
            _ => {}
        }

        // Normal function call — resolve callee type
        let callee_t = self.type_of(fc.expression)?;

        // Handle "new" calls
        if let Some(ASTNode::NewExpression(_)) = self.ctx.locate(fc.expression) {
            return self.type_of_new_call(fc);
        }

        // Handle type(X) builtin
        if let TypeNode::BuiltinFunction(ref bf) = callee_t {
            if bf.name == "type" && fc.arguments.len() == 1 {
                return self.type_of_builtin_type(fc);
            }
        }

        let returns = match &callee_t {
            TypeNode::Function(ft) => ft.returns.clone(),
            TypeNode::BuiltinFunction(bf) => {
                // Specialize polymorphic builtins
                let specialized = self.specialize_builtin_type_to_call(fc, bf);
                specialized.returns.clone()
            }
            TypeNode::Event(_) => return Some(TypeNode::Tuple(TupleType { elements: vec![] })),
            TypeNode::Error(_) => return Some(TypeNode::Tuple(TupleType { elements: vec![] })),
            TypeNode::FunctionSet(fs) => {
                // Try overload resolution
                if let Some(matched) = self.match_arguments(&fs.defs, fc) {
                    match matched {
                        TypeNode::Function(ft) => ft.returns,
                        TypeNode::BuiltinFunction(bf) => bf.returns,
                        _ => return type_from_type_string(&fc.expr.type_string),
                    }
                } else {
                    return type_from_type_string(&fc.expr.type_string);
                }
            }
            _ => return type_from_type_string(&fc.expr.type_string),
        };

        // Convert calldata returns to memory for MemberAccess calls (external calls)
        let returns = if let Some(ASTNode::MemberAccess(_)) = self.ctx.locate(fc.expression) {
            returns.into_iter().map(|t| self.calldata_to_memory(t)).collect()
        } else {
            returns
        };

        match returns.len() {
            0 => Some(TypeNode::Tuple(TupleType { elements: vec![] })),
            1 => Some(returns[0].clone()),
            _ => Some(TypeNode::Tuple(TupleType {
                elements: returns.iter().map(|t| Some(t.clone())).collect(),
            })),
        }
    }

    /// Convert calldata pointer types to memory (for external function call returns).
    fn calldata_to_memory(&self, t: TypeNode) -> TypeNode {
        match t {
            TypeNode::Pointer(p) if p.location == DataLocation::CallData => {
                TypeNode::Pointer(PointerType {
                    to: p.to,
                    location: DataLocation::Memory,
                    kind: p.kind,
                })
            }
            _ => t,
        }
    }

    fn type_of_struct_constructor(&self, fc: &FunctionCall) -> Option<TypeNode> {
        let callee_t = self.type_of(fc.expression)?;
        if let TypeNode::TypeName(tn) = &callee_t {
            if let TypeNode::UserDefined(ud) = tn.inner.as_ref() {
                return Some(TypeNode::Pointer(PointerType {
                    to: Box::new(TypeNode::UserDefined(ud.clone())),
                    location: DataLocation::Memory,
                    kind: PointerKind::Ref,
                }));
            }
        }
        type_from_type_string(&fc.expr.type_string)
    }

    fn type_of_type_conversion(&self, fc: &FunctionCall) -> Option<TypeNode> {
        let callee_t = self.type_of(fc.expression)?;
        match &callee_t {
            TypeNode::TypeName(tn) => {
                let inner = tn.inner.as_ref();
                // Address payability edge case
                if let TypeNode::Address(addr_t) = inner {
                    return Some(self.type_of_address_cast(fc, addr_t));
                }
                // Preserve argument's location for reference types
                if !fc.arguments.is_empty() {
                    let arg_t = self.type_of(fc.arguments[0]);
                    let loc = match &arg_t {
                        Some(TypeNode::Pointer(p)) => p.location,
                        _ => DataLocation::Memory,
                    };
                    return Some(specialize_type_with_ctx(inner.clone(), loc, self.ctx));
                }
                Some(inner.clone())
            }
            _ => type_from_type_string(&fc.expr.type_string),
        }
    }

    /// Handle address(x) cast with version-specific payability logic.
    fn type_of_address_cast(&self, fc: &FunctionCall, callee_t: &AddressType) -> TypeNode {
        if callee_t.payable {
            return TypeNode::Address(callee_t.clone());
        }

        // After 0.8.0 all explicit casts to address are non-payable
        if version_satisfies(&self.version, ">=0.8.0") {
            return TypeNode::Address(callee_t.clone());
        }

        if fc.arguments.len() != 1 {
            return TypeNode::Address(callee_t.clone());
        }

        // Check if argument is an address literal
        if let Some(ASTNode::Literal(lit)) = self.ctx.locate(fc.arguments[0]) {
            if let Some(ref val) = lit.value {
                if val.starts_with("0x") && val.len() == 42 {
                    return TypeNode::Address(AddressType { payable: false });
                }
            }
        }

        let arg_t = self.type_of(fc.arguments[0]);

        match &arg_t {
            Some(TypeNode::Int(_))
            | Some(TypeNode::IntLiteral(_))
            | Some(TypeNode::FixedBytes(_)) => {
                TypeNode::Address(AddressType { payable: true })
            }
            Some(TypeNode::UserDefined(ud)) => {
                if let Some(ASTNode::ContractDefinition(cd)) = self.ctx.locate(ud.definition) {
                    let recv_funs = get_fallback_recv_funs(cd.base.id, self.ctx);
                    for &fn_id in &recv_funs {
                        if let Some(ASTNode::FunctionDefinition(fd)) = self.ctx.locate(fn_id) {
                            if fd.state_mutability == FunctionStateMutability::Payable {
                                return TypeNode::Address(AddressType { payable: true });
                            }
                        }
                    }
                }
                TypeNode::Address(callee_t.clone())
            }
            _ => TypeNode::Address(callee_t.clone()),
        }
    }

    /// Handle `new X(...)` calls.
    fn type_of_new_call(&self, fc: &FunctionCall) -> Option<TypeNode> {
        if let Some(ASTNode::NewExpression(ne)) = self.ctx.locate(fc.expression) {
            let typ = self.type_name_to_type_node(ne.type_name)?;
            // Contracts are stored in storage, other new things in memory
            let loc = if let TypeNode::UserDefined(ref ud) = typ {
                if matches!(self.ctx.locate(ud.definition), Some(ASTNode::ContractDefinition(_))) {
                    DataLocation::Storage
                } else {
                    DataLocation::Memory
                }
            } else {
                DataLocation::Memory
            };
            Some(specialize_type(typ, loc))
        } else {
            type_from_type_string(&fc.expr.type_string)
        }
    }

    /// Handle `type(X)` builtin calls — returns type(int), type(contract), etc.
    ///
    /// The builtins are BuiltinFunctionType with TVar("T") parameter.
    /// We apply substitution to replace T with the concrete type argument.
    fn type_of_builtin_type(&self, fc: &FunctionCall) -> Option<TypeNode> {
        if fc.arguments.is_empty() {
            return None;
        }
        let arg_t = self.type_of(fc.arguments[0])?;
        let inner_t = match &arg_t {
            TypeNode::TypeName(tn) => tn.inner.as_ref(),
            _ => return None,
        };

        let builtin = match inner_t {
            TypeNode::Int(_) => type_int_builtin(&self.version),
            TypeNode::UserDefined(ud) => {
                match self.ctx.locate(ud.definition) {
                    Some(ASTNode::ContractDefinition(cd)) => {
                        if cd.kind == ContractKind::Interface || cd.is_abstract {
                            type_interface_builtin(&self.version)
                        } else {
                            type_contract_builtin(&self.version)
                        }
                    }
                    Some(ASTNode::EnumDefinition(_)) => type_int_builtin(&self.version),
                    _ => return None,
                }
            }
            _ => return None,
        };

        // Apply substitution: replace TVar("T") with the concrete inner type
        let mut sub = TypeSubstitution::new();
        sub.insert("T".to_string(), SubstitutionValue::Single(inner_t.clone()));
        Some(apply_substitution(&builtin, &sub))
    }

    // ─── Match Arguments (Overload Resolution) ──────────────────────────

    /// Resolve overloaded function calls by matching argument types.
    fn match_arguments(
        &self,
        funs: &[TypeNode],
        callsite: &FunctionCall,
    ) -> Option<TypeNode> {
        let arg_ts: Vec<Option<TypeNode>> = callsite
            .arguments
            .iter()
            .map(|&arg_id| self.type_of(arg_id))
            .collect();

        // Build implicit-first-arg list for member access calls
        let implicit_arg_t = if let Some(ASTNode::MemberAccess(ma)) =
            self.ctx.locate(callsite.expression)
        {
            self.type_of(ma.expression)
        } else {
            None
        };

        for fun_t in funs {
            let fun_t = match fun_t {
                TypeNode::BuiltinFunction(bf) => {
                    TypeNode::BuiltinFunction(self.specialize_builtin_type_to_call(callsite, bf))
                }
                other => other.clone(),
            };

            let (params, is_implicit) = match &fun_t {
                TypeNode::Function(ft) => (&ft.parameters, ft.implicit_first_arg),
                TypeNode::BuiltinFunction(bf) => (&bf.parameters, false),
                _ => continue,
            };

            let actual_ts: Vec<&Option<TypeNode>> = if is_implicit {
                // Prepend implicit first arg
                std::iter::once(&implicit_arg_t)
                    .chain(arg_ts.iter())
                    .collect()
            } else {
                arg_ts.iter().collect()
            };

            if params.len() != actual_ts.len() {
                continue;
            }

            let mut args_match = true;
            for (i, param) in params.iter().enumerate() {
                if let Some(ref actual) = actual_ts[i] {
                    if !castable(actual, param, &self.version) {
                        args_match = false;
                        break;
                    }
                } else {
                    args_match = false;
                    break;
                }
            }

            if args_match {
                return Some(fun_t);
            }
        }

        None
    }

    /// Specialize a polymorphic builtin function type to a specific call site.
    fn specialize_builtin_type_to_call(
        &self,
        callsite: &FunctionCall,
        callee_t: &BuiltinFunctionType,
    ) -> BuiltinFunctionType {
        let mut arg_ts: Vec<TypeNode> = callsite
            .arguments
            .iter()
            .filter_map(|&arg_id| self.type_of(arg_id))
            .collect();

        // Special case: push() with implicit array cast
        if callee_t.name == "push"
            && !callee_t.parameters.is_empty()
            && !arg_ts.is_empty()
            && callee_t.parameters[0] != arg_ts[0]
            && castable(&arg_ts[0], &callee_t.parameters[0], &self.version)
        {
            arg_ts[0] = callee_t.parameters[0].clone();
        }

        let mut m = TypeSubstitution::new();
        let _ = build_substitutions(&callee_t.parameters, &arg_ts, &mut m, &self.version);

        let specialized = apply_substitution(&TypeNode::BuiltinFunction(callee_t.clone()), &m);
        if let TypeNode::BuiltinFunction(bf) = specialized {
            bf
        } else {
            callee_t.clone()
        }
    }

    /// Resolve the exact callee type for a function call (handles overloading).
    pub fn type_of_callee(
        &self,
        callsite: &FunctionCall,
    ) -> Option<TypeNode> {
        if callsite.kind != FunctionCallKind::FunctionCall {
            return None;
        }

        let callee_t = self.type_of(callsite.expression)?;

        match &callee_t {
            TypeNode::Function(_) | TypeNode::Event(_) | TypeNode::Error(_) => Some(callee_t),
            TypeNode::BuiltinFunction(bf) => {
                Some(TypeNode::BuiltinFunction(
                    self.specialize_builtin_type_to_call(callsite, bf),
                ))
            }
            TypeNode::FunctionSet(fs) => self.match_arguments(&fs.defs, callsite),
            _ => None,
        }
    }

    // ─── Member Access ───────────────────────────────────────────────────

    fn type_of_member_access(&self, ma: &MemberAccess) -> Option<TypeNode> {
        let base_t = self.type_of(ma.expression)?;

        // Try using-for first
        if let Some(using_t) = self.type_of_member_access_using_for(ma, &base_t) {
            // Merge with normal member access if both exist
            if let Some(normal_t) = self.type_of_member_access_impl(ma, &base_t) {
                // Only merge when normal_t is function-like; otherwise the normal type
                // takes precedence (e.g. struct fields, .length property).
                match &normal_t {
                    TypeNode::Function(_)
                    | TypeNode::BuiltinFunction(_)
                    | TypeNode::FunctionSet(_) => {
                        return Some(merge_fun_types(normal_t, using_t));
                    }
                    _ => return Some(normal_t),
                }
            }
            return Some(using_t);
        }

        // Normal member access
        self.type_of_member_access_impl(ma, &base_t)
            .or_else(|| type_from_type_string(&ma.expr.type_string))
    }

    /// Core member access resolution (ports typeOfMemberAccessImpl).
    fn type_of_member_access_impl(
        &self,
        ma: &MemberAccess,
        base_t: &TypeNode,
    ) -> Option<TypeNode> {
        match base_t {
            // UserDefined(Contract) — external member access (walks linearized bases)
            TypeNode::UserDefined(ud) => {
                if let Some(ASTNode::ContractDefinition(cd)) = self.ctx.locate(ud.definition) {
                    let field_t = self.type_of_resolved_in_contract(
                        &ma.member_name, &cd.linearized_base_contracts, true,
                    );

                    if let Some(ft) = field_t {
                        return Some(ft);
                    }
                }
                None
            }

            // Pointer (struct field, array/bytes member)
            TypeNode::Pointer(ptr) => {
                match ptr.to.as_ref() {
                    TypeNode::UserDefined(ud) => {
                        // Struct field access
                        if let Some(ASTNode::StructDefinition(sd)) = self.ctx.locate(ud.definition) {
                            for &member_id in &sd.members {
                                if let Some(ASTNode::VariableDeclaration(vd)) =
                                    self.ctx.locate(member_id)
                                {
                                    if vd.name == ma.member_name {
                                        let member_t =
                                            self.variable_declaration_to_type_node(vd)?;
                                        // Specialize to same location as containing pointer
                                        return Some(specialize_type(
                                            generalize_type(&member_t).0,
                                            ptr.location,
                                        ));
                                    }
                                }
                            }
                        }
                        None
                    }
                    TypeNode::Array(_arr) => {
                        match ma.member_name.as_str() {
                            "length" => {
                                Some(TypeNode::Int(IntType { n_bits: 256, signed: false }))
                            }
                            "push" => {
                                // Check if zero-arg push (returns reference to new element)
                                let is_zero_arg = ma.base.parent.and_then(|pid| {
                                    if let Some(ASTNode::FunctionCall(fc)) = self.ctx.locate(pid) {
                                        Some(fc.arguments.is_empty())
                                    } else {
                                        None
                                    }
                                }).unwrap_or(false);

                                let elem_t = if let TypeNode::Array(a) = ptr.to.as_ref() {
                                    (*a.element_type).clone()
                                } else {
                                    TypeNode::FixedBytes(FixedBytesType { size: 1 })
                                };

                                if is_zero_arg {
                                    Some(TypeNode::BuiltinFunction(BuiltinFunctionType {
                                        name: "push".to_string(),
                                        parameters: vec![],
                                        returns: vec![elem_t],
                                    }))
                                } else {
                                    let rets = vec![];
                                    Some(TypeNode::BuiltinFunction(BuiltinFunctionType {
                                        name: "push".to_string(),
                                        parameters: vec![elem_t],
                                        returns: rets,
                                    }))
                                }
                            }
                            "pop" => Some(TypeNode::BuiltinFunction(BuiltinFunctionType {
                                name: "pop".to_string(),
                                parameters: vec![],
                                returns: vec![],
                            })),
                            _ => None,
                        }
                    }
                    TypeNode::Bytes(_) => {
                        match ma.member_name.as_str() {
                            "length" => {
                                Some(TypeNode::Int(IntType { n_bits: 256, signed: false }))
                            }
                            "push" => Some(TypeNode::BuiltinFunction(BuiltinFunctionType {
                                name: "push".to_string(),
                                parameters: vec![TypeNode::FixedBytes(FixedBytesType { size: 1 })],
                                returns: vec![],
                            })),
                            "pop" => Some(TypeNode::BuiltinFunction(BuiltinFunctionType {
                                name: "pop".to_string(),
                                parameters: vec![],
                                returns: vec![],
                            })),
                            _ => None,
                        }
                    }
                    TypeNode::StringType(_) => {
                        match ma.member_name.as_str() {
                            "length" => {
                                Some(TypeNode::Int(IntType { n_bits: 256, signed: false }))
                            }
                            _ => None,
                        }
                    }
                    _ => None,
                }
            }

            // TypeName (static access on types)
            TypeNode::TypeName(tn) => {
                match tn.inner.as_ref() {
                    TypeNode::UserDefined(ud) => {
                        // Enum member access
                        if let Some(ASTNode::EnumDefinition(ed)) = self.ctx.locate(ud.definition) {
                            for &member_id in &ed.members {
                                if let Some(ASTNode::EnumValue(ev)) = self.ctx.locate(member_id) {
                                    if ev.name == ma.member_name {
                                        return Some(tn.inner.as_ref().clone());
                                    }
                                }
                            }
                        }
                        // Contract static access (walks linearized bases)
                        if let Some(ASTNode::ContractDefinition(cd)) = self.ctx.locate(ud.definition) {
                            if let Some(t) = self.type_of_resolved_in_contract(
                                &ma.member_name,
                                &cd.linearized_base_contracts,
                                false,
                            ) {
                                return Some(t);
                            }
                        }
                        // UDVT .wrap/.unwrap
                        if let Some(ASTNode::UserDefinedValueTypeDefinition(udvt)) =
                            self.ctx.locate(ud.definition)
                        {
                            let inner_t = self.type_name_to_type_node(udvt.underlying_type);
                            if let Some(inner_t) = inner_t {
                                match ma.member_name.as_str() {
                                    "wrap" => {
                                        return Some(TypeNode::BuiltinFunction(
                                            BuiltinFunctionType {
                                                name: "wrap".to_string(),
                                                parameters: vec![inner_t],
                                                returns: vec![tn.inner.as_ref().clone()],
                                            },
                                        ));
                                    }
                                    "unwrap" => {
                                        return Some(TypeNode::BuiltinFunction(
                                            BuiltinFunctionType {
                                                name: "unwrap".to_string(),
                                                parameters: vec![tn.inner.as_ref().clone()],
                                                returns: vec![inner_t],
                                            },
                                        ));
                                    }
                                    _ => {}
                                }
                            }
                        }
                        None
                    }
                    // bytes.concat, string.concat
                    TypeNode::Bytes(_) | TypeNode::StringType(_) => {
                        if ma.member_name == "concat" {
                            // Resolve actual argument types if in a function call
                            let arg_ts = if let Some(parent_id) = ma.base.parent {
                                if let Some(ASTNode::FunctionCall(fc)) = self.ctx.locate(parent_id) {
                                    fc.arguments.iter()
                                        .filter_map(|&arg_id| self.type_of(arg_id))
                                        .collect()
                                } else {
                                    vec![TypeNode::TRest(TRestType { name: "T".to_string() })]
                                }
                            } else {
                                vec![TypeNode::TRest(TRestType { name: "T".to_string() })]
                            };
                            return Some(TypeNode::BuiltinFunction(BuiltinFunctionType {
                                name: "concat".to_string(),
                                parameters: arg_ts,
                                returns: vec![TypeNode::Pointer(PointerType {
                                    to: Box::new(tn.inner.as_ref().clone()),
                                    location: DataLocation::Memory,
                                    kind: PointerKind::Ref,
                                })],
                            }));
                        }
                        None
                    }
                    _ => None,
                }
            }

            // BuiltinStruct (abi, block, msg, tx)
            TypeNode::BuiltinStruct(bs) => {
                // abi.decode is a special case — return types come from the 2nd argument
                if bs.name == "abi" && ma.member_name == "decode" {
                    // Short-circuit: if MemberAccess parent is ExpressionStatement,
                    // return value is discarded (TS line 1473)
                    if let Some(parent_id) = ma.base.parent {
                        if matches!(self.ctx.locate(parent_id), Some(ASTNode::ExpressionStatement(_))) {
                            return Some(TypeNode::BuiltinFunction(BuiltinFunctionType {
                                name: "decode".to_string(),
                                parameters: vec![],
                                returns: vec![],
                            }));
                        }
                    }
                    if let Some(parent_id) = ma.base.parent {
                        if let Some(ASTNode::FunctionCall(fc)) = self.ctx.locate(parent_id) {
                            if fc.arguments.len() == 2 {
                                if let Some(ASTNode::TupleExpression(te)) =
                                    self.ctx.locate(fc.arguments[1])
                                {
                                    let mut ret_ts = Vec::new();
                                    for &comp in &te.components {
                                        if let Some(comp_id) = comp {
                                            if let Some(component_t) = self.type_of(comp_id) {
                                                if let TypeNode::TypeName(ref ctn) = component_t {
                                                    if let TypeNode::Address(ref at) = *ctn.inner {
                                                        if !at.payable {
                                                            ret_ts.push(TypeNode::Address(
                                                                AddressType { payable: true },
                                                            ));
                                                            continue;
                                                        }
                                                    }
                                                    ret_ts.push(specialize_type(
                                                        ctn.inner.as_ref().clone(),
                                                        DataLocation::Memory,
                                                    ));
                                                } else {
                                                    ret_ts.push(component_t);
                                                }
                                            }
                                        }
                                    }
                                    let bytes_mem = TypeNode::Pointer(PointerType {
                                        to: Box::new(TypeNode::Bytes(BytesLocationType {
                                            location: DataLocation::Memory,
                                        })),
                                        location: DataLocation::Memory,
                                        kind: PointerKind::Ref,
                                    });
                                    let second_arg_t = self.type_of(fc.arguments[1]);
                                    let params = vec![
                                        bytes_mem,
                                        second_arg_t.unwrap_or(TypeNode::Tuple(TupleType {
                                            elements: vec![],
                                        })),
                                    ];
                                    return Some(TypeNode::BuiltinFunction(BuiltinFunctionType {
                                        name: "decode".to_string(),
                                        parameters: params,
                                        returns: ret_ts,
                                    }));
                                }
                            }
                        }
                    }
                    // Fallback: simple decode
                    return Some(TypeNode::BuiltinFunction(BuiltinFunctionType {
                        name: "decode".to_string(),
                        parameters: vec![],
                        returns: vec![],
                    }));
                }

                bs.get_field(&ma.member_name).cloned()
            }

            // FunctionType / BuiltinFunctionType — .selector, .address, .gas, .value
            TypeNode::Function(_)
            | TypeNode::BuiltinFunction(_)
            | TypeNode::FunctionSet(_) => {
                match ma.member_name.as_str() {
                    "selector" => Some(TypeNode::FixedBytes(FixedBytesType { size: 4 })),
                    "address" => Some(TypeNode::Address(AddressType { payable: false })),
                    "gas" | "value" => Some(TypeNode::BuiltinFunction(BuiltinFunctionType {
                        name: ma.member_name.clone(),
                        parameters: vec![TypeNode::Int(IntType {
                            n_bits: 256,
                            signed: false,
                        })],
                        returns: vec![base_t.clone()],
                    })),
                    _ => None,
                }
            }

            // EventType / ErrorType — .selector
            TypeNode::Event(_) => {
                if ma.member_name == "selector" {
                    Some(TypeNode::FixedBytes(FixedBytesType { size: 32 }))
                } else {
                    None
                }
            }
            TypeNode::Error(_) => {
                if ma.member_name == "selector" {
                    Some(TypeNode::FixedBytes(FixedBytesType { size: 4 }))
                } else {
                    None
                }
            }

            // FixedBytesType — .length
            TypeNode::FixedBytes(_) => {
                if ma.member_name == "length" {
                    Some(TypeNode::Int(IntType { n_bits: 8, signed: false }))
                } else {
                    None
                }
            }

            // AddressType — address builtins
            TypeNode::Address(addr_t) => {
                let builtins = get_address_builtins(addr_t.payable, &self.version);
                builtins.get_field(&ma.member_name).cloned()
            }

            // ImportRef — resolve on imported source unit
            TypeNode::ImportRef(ir) => {
                if self.ctx.locate(ir.source_unit).is_some() {
                    self.type_of_resolved(&ma.member_name, &[ir.source_unit], false)
                } else {
                    None
                }
            }

            // Super — resolve on base contracts (skip self, first in linearization)
            TypeNode::Super(sup) => {
                if let Some(ASTNode::ContractDefinition(cd)) = self.ctx.locate(sup.contract_id) {
                    let bases: Vec<NodeId> = cd.linearized_base_contracts.iter().skip(1).copied().collect();
                    if let Some(t) = self.type_of_resolved(&ma.member_name, &bases, false) {
                        // Super resolution only returns function-like types
                        if matches!(&t, TypeNode::Function(_) | TypeNode::BuiltinFunction(_) | TypeNode::FunctionSet(_)) {
                            return Some(t);
                        }
                    }
                }
                None
            }

            _ => None,
        }
    }

    /// Handle `using for` directives for member access.
    fn type_of_member_access_using_for(
        &self,
        ma: &MemberAccess,
        base_t: &TypeNode,
    ) -> Option<TypeNode> {
        // TypeNameType doesn't get using-for treatment
        if matches!(base_t, TypeNode::TypeName(_)) {
            return None;
        }

        let contract_id = self.find_enclosing_contract(ma.base.id)?;
        let contract = match self.ctx.locate(contract_id)? {
            ASTNode::ContractDefinition(cd) => cd,
            _ => return None,
        };

        let mut matched_funs: Vec<TypeNode> = Vec::new();
        let (generalized_base, _) = generalize_type(base_t);

        // Walk linearized base contracts for using-for directives
        for &base_id in &contract.linearized_base_contracts {
            let base_cd = match self.ctx.locate(base_id) {
                Some(ASTNode::ContractDefinition(cd)) => cd,
                _ => continue,
            };

            for &child_id in &base_cd.children {
                let ufd = match self.ctx.locate(child_id) {
                    Some(ASTNode::UsingForDirective(ufd)) => ufd,
                    _ => continue,
                };

                // Check if using-for type matches
                let type_matches = if let Some(tn_id) = ufd.type_name {
                    if let Some(using_for_t) = self.type_name_to_type_node(tn_id) {
                        eq(&using_for_t, &generalized_base)
                    } else {
                        false
                    }
                } else {
                    // using X for *; matches all types
                    true
                };

                if !type_matches {
                    continue;
                }

                // Check function list (explicit using-for)
                if let Some(ref func_list) = ufd.function_list {
                    for entry in func_list {
                        let entry_id = match entry {
                            UsingForFunctionEntry::Plain(id) => *id,
                            UsingForFunctionEntry::Operator(op) => op.definition,
                        };
                        if let Some(ASTNode::IdentifierPath(ip)) = self.ctx.locate(entry_id) {
                            // Extract just the function name from "A.B.funcName"
                            let func_name = ip.name.rsplit('.').next().unwrap_or(&ip.name);
                            if func_name == ma.member_name {
                                if let Some(ASTNode::FunctionDefinition(fd)) =
                                    self.ctx.locate(ip.referenced_declaration)
                                {
                                    if let Some(ft) = self.fun_def_to_type(fd, true) {
                                        matched_funs.push(ft);
                                    }
                                }
                            }
                        }
                    }
                }

                // Check library binding (using Library for Type)
                if let Some(lib_name_id) = ufd.library_name {
                    let lib_id = match self.ctx.locate(lib_name_id) {
                        Some(ASTNode::UserDefinedTypeName(udtn)) => udtn.referenced_declaration,
                        Some(ASTNode::IdentifierPath(ip)) => ip.referenced_declaration,
                        _ => continue,
                    };
                    if self.ctx.locate(lib_id).is_some() {
                        if let Some(res) =
                            self.type_of_resolved(&ma.member_name, &[lib_id], false)
                        {
                            matched_funs.push(mark_first_arg_implicit(res));
                        }
                    }
                }
            }
        }

        match matched_funs.len() {
            0 => None,
            1 => Some(matched_funs.into_iter().next().unwrap()),
            _ => {
                let mut result = matched_funs.remove(0);
                for f in matched_funs {
                    result = merge_fun_types(result, f);
                }
                Some(result)
            }
        }
    }

    /// Resolve a member name against a list of scope node IDs using `resolve_any`.
    ///
    /// Mirrors the TS `typeOfResolved(name, ctxs, externalOnly)` which calls
    /// `resolveAny(name, ctx, this, true)` for each scope, then categorizes the
    /// results into functions, getters, type defs, events, and errors.
    fn type_of_resolved(
        &self,
        name: &str,
        scope_nodes: &[NodeId],
        external_only: bool,
    ) -> Option<TypeNode> {
        // Collect all resolved definitions across all scope nodes
        let mut defs: HashSet<NodeId> = HashSet::new();
        for &scope_id in scope_nodes {
            let resolved = resolve_any_ext(self.ctx, name, scope_id, &self.version, true, false);
            defs.extend(resolved);
        }

        if defs.is_empty() {
            return None;
        }

        // Categorize the resolved definitions
        let mut funs: Vec<NodeId> = Vec::new();
        let mut getters: Vec<NodeId> = Vec::new();
        let mut type_defs: Vec<NodeId> = Vec::new();
        let mut event_defs: Vec<NodeId> = Vec::new();
        let mut error_defs: Vec<NodeId> = Vec::new();

        for &def_id in &defs {
            match self.ctx.locate(def_id) {
                Some(ASTNode::FunctionDefinition(fd)) => {
                    if !external_only || is_visibility_externally_callable(fd.visibility) {
                        funs.push(def_id);
                    }
                }
                Some(ASTNode::VariableDeclaration(vd)) => {
                    if !external_only || vd.visibility == StateVariableVisibility::Public {
                        getters.push(def_id);
                    }
                }
                Some(ASTNode::StructDefinition(_))
                | Some(ASTNode::EnumDefinition(_))
                | Some(ASTNode::ContractDefinition(_))
                | Some(ASTNode::UserDefinedValueTypeDefinition(_)) => {
                    if !external_only {
                        type_defs.push(def_id);
                    }
                }
                Some(ASTNode::EventDefinition(_)) => {
                    if !external_only {
                        event_defs.push(def_id);
                    }
                }
                Some(ASTNode::ErrorDefinition(_)) => {
                    if !external_only {
                        error_defs.push(def_id);
                    }
                }
                _ => {}
            }
        }

        // For external calls: mixture of functions and getters → FunctionSetType
        if !funs.is_empty() && external_only && !getters.is_empty() {
            let mut fun_types: Vec<TypeNode> = Vec::new();
            for &fid in &funs {
                if let Some(ASTNode::FunctionDefinition(fd)) = self.ctx.locate(fid) {
                    if let Some(ft) = self.fun_def_to_type(fd, false) {
                        fun_types.push(ft);
                    }
                }
            }
            for &gid in &getters {
                if let Some(ASTNode::VariableDeclaration(vd)) = self.ctx.locate(gid) {
                    if let Some(gt) = self.getter_fun_type(vd) {
                        fun_types.push(gt);
                    }
                }
            }
            return match fun_types.len() {
                0 => None,
                1 => Some(fun_types.into_iter().next().unwrap()),
                _ => {
                    let mut result = fun_types.remove(0);
                    for f in fun_types {
                        result = merge_fun_types(result, f);
                    }
                    Some(result)
                }
            };
        }

        // Functions only
        if !funs.is_empty() {
            let mut fun_types: Vec<TypeNode> = Vec::new();
            for &fid in &funs {
                if let Some(ASTNode::FunctionDefinition(fd)) = self.ctx.locate(fid) {
                    if let Some(ft) = self.fun_def_to_type(fd, false) {
                        fun_types.push(ft);
                    }
                }
            }
            return match fun_types.len() {
                0 => None,
                1 => Some(fun_types.into_iter().next().unwrap()),
                _ => {
                    let mut result = fun_types.remove(0);
                    for f in fun_types {
                        result = merge_fun_types(result, f);
                    }
                    Some(result)
                }
            };
        }

        // Getters (variable declarations)
        if !getters.is_empty() {
            let gid = getters[0];
            if let Some(ASTNode::VariableDeclaration(vd)) = self.ctx.locate(gid) {
                return if external_only {
                    self.getter_fun_type(vd)
                } else {
                    self.variable_declaration_to_type_node(vd)
                };
            }
        }

        // Error definitions
        if !error_defs.is_empty() {
            if let Some(ASTNode::ErrorDefinition(ed)) = self.ctx.locate(error_defs[0]) {
                return self.err_def_to_type(ed);
            }
        }

        // Event definitions
        if !event_defs.is_empty() {
            if event_defs.len() == 1 {
                if let Some(ASTNode::EventDefinition(ed)) = self.ctx.locate(event_defs[0]) {
                    return self.event_def_to_type(ed);
                }
            } else {
                let mut event_types: Vec<TypeNode> = Vec::new();
                for &eid in &event_defs {
                    if let Some(ASTNode::EventDefinition(ed)) = self.ctx.locate(eid) {
                        if let Some(et) = self.event_def_to_type(ed) {
                            event_types.push(et);
                        }
                    }
                }
                if !event_types.is_empty() {
                    let mut result = event_types.remove(0);
                    for e in event_types {
                        result = merge_fun_types(result, e);
                    }
                    return Some(result);
                }
            }
        }

        // Type definitions (struct, enum, contract, UDVT)
        if !type_defs.is_empty() {
            let def_id = type_defs[0];
            match self.ctx.locate(def_id) {
                Some(ASTNode::StructDefinition(sd)) => {
                    return Some(TypeNode::TypeName(TypeNameType {
                        inner: Box::new(TypeNode::UserDefined(UserDefinedType {
                            name: get_fq_def_name(sd.base.id, self.ctx),
                            definition: sd.base.id,
                        })),
                    }));
                }
                Some(ASTNode::EnumDefinition(ed)) => {
                    return Some(TypeNode::TypeName(TypeNameType {
                        inner: Box::new(TypeNode::UserDefined(UserDefinedType {
                            name: get_fq_def_name(ed.base.id, self.ctx),
                            definition: ed.base.id,
                        })),
                    }));
                }
                Some(ASTNode::ContractDefinition(cd)) => {
                    return Some(TypeNode::TypeName(TypeNameType {
                        inner: Box::new(TypeNode::UserDefined(UserDefinedType {
                            name: get_fq_def_name(cd.base.id, self.ctx),
                            definition: def_id,
                        })),
                    }));
                }
                Some(ASTNode::UserDefinedValueTypeDefinition(udvt)) => {
                    return Some(TypeNode::TypeName(TypeNameType {
                        inner: Box::new(TypeNode::UserDefined(UserDefinedType {
                            name: get_fq_def_name(udvt.base.id, self.ctx),
                            definition: udvt.base.id,
                        })),
                    }));
                }
                _ => {}
            }
        }

        None
    }

    /// Resolve a member name across linearized base contracts.
    fn type_of_resolved_in_contract(
        &self,
        name: &str,
        linearized_bases: &[NodeId],
        external_only: bool,
    ) -> Option<TypeNode> {
        self.type_of_resolved(name, linearized_bases, external_only)
    }

    // ─── Index Access ────────────────────────────────────────────────────

    fn type_of_index_access(&self, ia: &IndexAccess) -> Option<TypeNode> {
        let base_t = self.type_of(ia.base_expression)?;

        match &base_t {
            TypeNode::Pointer(ptr) => {
                match ptr.to.as_ref() {
                    TypeNode::Array(arr) => Some((*arr.element_type).clone()),
                    TypeNode::Mapping(m) => Some((*m.value_type).clone()),
                    TypeNode::Bytes(_) => {
                        Some(TypeNode::FixedBytes(FixedBytesType { size: 1 }))
                    }
                    _ => type_from_type_string(&ia.expr.type_string),
                }
            }
            TypeNode::FixedBytes(_) => {
                Some(TypeNode::FixedBytes(FixedBytesType { size: 1 }))
            }
            TypeNode::TypeName(tn) => {
                // Array type construction: type(T)[size]
                let size = ia.index_expression.and_then(|idx| {
                    if let Some(ASTNode::Literal(lit)) = self.ctx.locate(idx) {
                        lit.value.as_ref().and_then(|v| v.parse::<BigInt>().ok())
                    } else {
                        None
                    }
                });
                Some(TypeNode::TypeName(TypeNameType {
                    inner: Box::new(TypeNode::Array(ArrayType {
                        element_type: Box::new(*tn.inner.clone()),
                        size,
                    })),
                }))
            }
            _ => type_from_type_string(&ia.expr.type_string),
        }
    }

    // ─── Index Range Access ──────────────────────────────────────────────

    fn type_of_index_range_access(&self, ira: &IndexRangeAccess) -> Option<TypeNode> {
        // Get the type of the base expression
        let base_t = self.type_of(ira.base_expression);
        if let Some(ref bt) = base_t {
            // Validate it's a PointerType to bytes/string/array at calldata location
            if let TypeNode::Pointer(ptr) = bt {
                match ptr.to.as_ref() {
                    TypeNode::Bytes(_) | TypeNode::StringType(_) | TypeNode::Array(_)
                        if ptr.location == DataLocation::CallData =>
                    {
                        // Return the same type as the base expression (a slice of the same type)
                        return base_t;
                    }
                    _ => {}
                }
            }
        }
        // Fallback to type_string parsing
        type_from_type_string(&ira.expr.type_string)
    }

    // ─── New Expression ──────────────────────────────────────────────────

    fn type_of_new_expression(&self, ne: &NewExpression) -> Option<TypeNode> {
        let typ = self.type_name_to_type_node(ne.type_name)?;
        let loc = if let TypeNode::UserDefined(ref ud) = typ {
            if matches!(self.ctx.locate(ud.definition), Some(ASTNode::ContractDefinition(_))) {
                DataLocation::Storage
            } else {
                DataLocation::Memory
            }
        } else {
            DataLocation::Memory
        };

        let res_t = specialize_type(typ.clone(), loc);

        // If it's a contract with an explicit constructor, return the constructor's FunctionType
        // with the result type appended to returns
        if let TypeNode::UserDefined(ref ud) = typ {
            if let Some(ASTNode::ContractDefinition(cd)) = self.ctx.locate(ud.definition) {
                if let Some(constructor_id) = cd.children.iter().find(|&&child_id| {
                    matches!(
                        self.ctx.locate(child_id),
                        Some(ASTNode::FunctionDefinition(fd)) if fd.kind == FunctionKind::Constructor
                    )
                }) {
                    if let Some(ASTNode::FunctionDefinition(constructor)) = self.ctx.locate(*constructor_id) {
                        if let Some(mut constr_type) = self.fun_def_to_type(constructor, false) {
                            if let TypeNode::Function(ref mut ft) = constr_type {
                                ft.returns.push(res_t);
                            }
                            return Some(constr_type);
                        }
                    }
                }
            }
        }

        // For arrays, the argument is uint256 (size); for everything else, no args
        let arg_ts = if matches!(typ, TypeNode::Array(_)) {
            vec![TypeNode::Int(IntType { n_bits: 256, signed: false })]
        } else {
            vec![]
        };

        Some(TypeNode::BuiltinFunction(BuiltinFunctionType {
            name: "new".to_string(),
            parameters: arg_ts,
            returns: vec![res_t],
        }))
    }

    // ─── ElementaryTypeNameExpression ────────────────────────────────────

    fn type_of_elementary_type_name_expression(
        &self,
        e: &ElementaryTypeNameExpression,
    ) -> Option<TypeNode> {
        let type_str = match &e.type_name {
            ElementaryTypeNameOrString::String(s) => s.clone(),
            ElementaryTypeNameOrString::Node(id) => {
                if let Some(ASTNode::ElementaryTypeName(etn)) = self.ctx.locate(*id) {
                    if etn.name == "address" && matches!(etn.state_mutability, AddressPayability::Payable) {
                        "payable".to_string()
                    } else {
                        etn.name.clone()
                    }
                } else {
                    return None;
                }
            }
        };
        let inner = elementary_type_name_string_to_type_node(&type_str)?;
        Some(TypeNode::TypeName(TypeNameType {
            inner: Box::new(inner),
        }))
    }

    // ─── Definition-to-Type Converters ───────────────────────────────────

    /// Convert a FunctionDefinition to a FunctionType.
    pub fn fun_def_to_type(
        &self,
        fd: &FunctionDefinition,
        implicit_first_arg: bool,
    ) -> Option<TypeNode> {
        let params = self.resolve_param_type_nodes(fd.parameters);
        let returns = self.resolve_param_type_nodes(fd.return_parameters);

        let name = if is_visibility_externally_callable(fd.visibility) {
            Some(fd.name.clone())
        } else {
            None
        };

        Some(TypeNode::Function(FunctionType {
            name,
            parameters: params,
            returns,
            visibility: fd.visibility,
            state_mutability: fd.state_mutability,
            implicit_first_arg,
        }))
    }

    /// Convert an EventDefinition to an EventType.
    pub fn event_def_to_type(&self, ed: &EventDefinition) -> Option<TypeNode> {
        let params = self.resolve_param_type_nodes(ed.parameters);
        Some(TypeNode::Event(EventType {
            name: ed.name.clone(),
            parameters: params,
            definition: ed.base.id,
        }))
    }

    /// Convert an ErrorDefinition to an ErrorType.
    pub fn err_def_to_type(&self, ed: &ErrorDefinition) -> Option<TypeNode> {
        let params = self.resolve_param_type_nodes(ed.parameters);
        Some(TypeNode::Error(ErrorType {
            name: ed.name.clone(),
            parameters: params,
            definition: ed.base.id,
        }))
    }

    /// Get the getter function type for a public state variable.
    pub fn getter_fun_type(&self, vd: &VariableDeclaration) -> Option<TypeNode> {
        let (args, ret) = self.getter_args_and_return(vd)?;
        // If return is a tuple, spread its elements as individual returns (matches TS behavior)
        let returns = match ret {
            TypeNode::Tuple(tup) => tup
                .elements
                .into_iter()
                .filter_map(|e| e)
                .collect(),
            other => vec![other],
        };
        Some(TypeNode::Function(FunctionType {
            name: Some(vd.name.clone()),
            parameters: args,
            returns,
            visibility: FunctionVisibility::External,
            state_mutability: FunctionStateMutability::View,
            implicit_first_arg: false,
        }))
    }

    /// Get the argument types and return type for a public state variable getter.
    ///
    /// This mirrors the TS `getterArgsAndReturn()` method. It walks AST type name
    /// nodes (ArrayTypeName, Mapping) to build getter args, then expands struct
    /// return types into their individual non-mapping/non-array members.
    fn getter_args_and_return(&self, vd: &VariableDeclaration) -> Option<(Vec<TypeNode>, TypeNode)> {
        let mut args = Vec::new();
        let mut current_type_name_id = vd.type_name?;

        let encoder_version = self.get_unit_level_abi_encoder_version(vd.base.id);

        // Walk the AST type name nodes to peel off mapping/array layers
        loop {
            match self.ctx.locate(current_type_name_id) {
                Some(ASTNode::ArrayTypeName(atn)) => {
                    args.push(TypeNode::Int(IntType { n_bits: 256, signed: false }));
                    current_type_name_id = atn.base_type;
                }
                Some(ASTNode::Mapping(m)) => {
                    let key_t = self.type_name_to_specialized_type_node(m.key_type, DataLocation::Memory)?;
                    args.push(key_t);
                    current_type_name_id = m.value_type;
                }
                _ => break,
            }
        }

        let mut ret_type = self.type_name_to_specialized_type_node(current_type_name_id, DataLocation::Memory)?;

        // Expand struct return types: check if retType is Pointer -> UserDefined -> StructDefinition
        let struct_def_id = match &ret_type {
            TypeNode::Pointer(p) => {
                if let TypeNode::UserDefined(ud) = p.to.as_ref() {
                    if matches!(self.ctx.locate(ud.definition), Some(ASTNode::StructDefinition(_))) {
                        Some(ud.definition)
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            _ => None,
        };

        if let Some(def_id) = struct_def_id {
            if let Some(ASTNode::StructDefinition(sd)) = self.ctx.locate(def_id) {
                let mut elements = Vec::new();
                for &member_id in &sd.members {
                    if let Some(ASTNode::VariableDeclaration(member_vd)) = self.ctx.locate(member_id) {
                        let raw_member_type_id = match member_vd.type_name {
                            Some(id) => id,
                            None => continue,
                        };

                        // Skip Mapping and ArrayTypeName members
                        match self.ctx.locate(raw_member_type_id) {
                            Some(ASTNode::Mapping(_)) | Some(ASTNode::ArrayTypeName(_)) => continue,
                            _ => {}
                        }

                        let member_t = self.type_name_to_specialized_type_node(
                            raw_member_type_id,
                            DataLocation::Memory,
                        )?;

                        // If the raw member type is a UserDefinedTypeName referencing a struct,
                        // assert V1 compatibility when using V1 encoder
                        if let Some(ASTNode::UserDefinedTypeName(udtn)) = self.ctx.locate(raw_member_type_id) {
                            if matches!(
                                self.ctx.locate(udtn.referenced_declaration),
                                Some(ASTNode::StructDefinition(_))
                            ) {
                                // V1 encoder cannot handle nested structs
                                if encoder_version == super::ABIEncoderVersion::V1 {
                                    debug_assert!(
                                        super::is_supported_by_encoder_v1(&member_t),
                                        "Type is not supported by ABI encoder V1"
                                    );
                                }
                            }
                        }

                        elements.push(member_t);
                    }
                }
                ret_type = TypeNode::Tuple(TupleType {
                    elements: elements.into_iter().map(Some).collect(),
                });
            }
        }

        Some((args, ret_type))
    }

    /// Convert a VariableDeclaration to a TypeNode.
    pub fn variable_declaration_to_type_node(
        &self,
        vd: &VariableDeclaration,
    ) -> Option<TypeNode> {
        // Try type_name first if available
        if let Some(type_name_id) = vd.type_name {
            if let Some(t) = self.type_name_to_type_node(type_name_id) {
                // Reference types need location specialization (context-aware)
                if is_reference_type_with_ctx(&t, self.ctx) {
                    let loc = self.infer_variable_decl_location(vd);
                    return Some(specialize_type_with_ctx(t, loc, self.ctx));
                }
                return Some(t);
            }
        }

        // Fallback to type_string
        type_from_type_string(&vd.type_string)
    }

    /// Convert a TypeName AST node to a TypeNode with location specialization.
    pub fn type_name_to_specialized_type_node(
        &self,
        type_name_id: NodeId,
        loc: DataLocation,
    ) -> Option<TypeNode> {
        let t = self.type_name_to_type_node(type_name_id)?;
        Some(specialize_type(t, loc))
    }

    /// Convert a TypeName AST node to a TypeNode.
    fn type_name_to_type_node(&self, type_name_id: NodeId) -> Option<TypeNode> {
        let node = self.ctx.locate(type_name_id)?;
        match node {
            ASTNode::ElementaryTypeName(etn) => {
                let mut t = elementary_type_name_string_to_type_node(&etn.name)?;
                // If the ElementaryTypeName has payable state mutability, ensure the
                // AddressType reflects that (e.g. `address payable`).
                if etn.state_mutability == AddressPayability::Payable {
                    if let TypeNode::Address(ref mut addr) = t {
                        addr.payable = true;
                    }
                }
                Some(t)
            }
            ASTNode::ArrayTypeName(atn) => {
                let elem_t = self.type_name_to_type_node(atn.base_type)?;
                let size = atn.length.and_then(|len_id| {
                    super::eval_const::eval_constant_expr(len_id, self.ctx)
                        .and_then(|v| match v {
                            LiteralValue::Integer(n) => Some(n),
                            _ => None,
                        })
                });
                Some(TypeNode::Array(ArrayType {
                    element_type: Box::new(elem_t),
                    size,
                }))
            }
            ASTNode::UserDefinedTypeName(udtn) => {
                let def_id = udtn.referenced_declaration;
                let name = match self.ctx.locate(def_id) {
                    Some(ASTNode::ContractDefinition(cd)) => cd.name.clone(),
                    Some(ASTNode::StructDefinition(sd)) => sd.name.clone(),
                    Some(ASTNode::EnumDefinition(ed)) => ed.name.clone(),
                    Some(ASTNode::UserDefinedValueTypeDefinition(udvt)) => udvt.name.clone(),
                    _ => udtn.name.clone().unwrap_or_default(),
                };
                Some(TypeNode::UserDefined(UserDefinedType {
                    name,
                    definition: def_id,
                }))
            }
            ASTNode::FunctionTypeName(ftn) => {
                let params = self.resolve_param_type_nodes(ftn.parameter_types);
                let returns = self.resolve_param_type_nodes(ftn.return_parameter_types);
                Some(TypeNode::Function(FunctionType {
                    name: None,
                    parameters: params,
                    returns,
                    visibility: ftn.visibility,
                    state_mutability: ftn.state_mutability,
                    implicit_first_arg: false,
                }))
            }
            ASTNode::Mapping(m) => {
                let key_t = self.type_name_to_type_node(m.key_type)?;
                let val_t = self.type_name_to_type_node(m.value_type)?;
                Some(TypeNode::Mapping(MappingType {
                    key_type: Box::new(key_t),
                    value_type: Box::new(val_t),
                }))
            }
            _ => None,
        }
    }

    /// Infer the data location for a variable declaration.
    fn infer_variable_decl_location(&self, vd: &VariableDeclaration) -> DataLocation {
        // State variables
        if vd.state_variable {
            if vd.constant {
                return DataLocation::Memory;
            }
            if vd.storage_location != DataLocation::Default {
                return vd.storage_location;
            }
            return DataLocation::Storage;
        }

        // Explicit location
        if vd.storage_location != DataLocation::Default {
            return vd.storage_location;
        }

        // Check parent context
        if let Some(parent_id) = vd.base.parent {
            // StructDefinition member → Default
            if matches!(self.ctx.locate(parent_id), Some(ASTNode::StructDefinition(_))) {
                return DataLocation::Default;
            }

            // SourceUnit global → Default
            if matches!(self.ctx.locate(parent_id), Some(ASTNode::SourceUnit(_))) {
                return DataLocation::Default;
            }

            // Parameters: check if external function
            if let Some(ASTNode::ParameterList(_)) = self.ctx.locate(parent_id) {
                if let Some(grandparent_id) =
                    self.ctx.locate(parent_id).and_then(|n| n.parent_id())
                {
                    if let Some(ASTNode::FunctionDefinition(fd)) =
                        self.ctx.locate(grandparent_id)
                    {
                        if fd.visibility == FunctionVisibility::External
                            && fd.parameters == parent_id
                        {
                            return DataLocation::CallData;
                        }
                    }
                }
                return DataLocation::Memory;
            }


        }

        DataLocation::Storage
    }

    /// Resolve parameter types from a ParameterList node.
    fn resolve_param_type_nodes(&self, param_list_id: NodeId) -> Vec<TypeNode> {
        let pl = match self.ctx.locate(param_list_id) {
            Some(ASTNode::ParameterList(pl)) => pl,
            _ => return vec![],
        };

        pl.parameters
            .iter()
            .filter_map(|&param_id| {
                if let Some(ASTNode::VariableDeclaration(vd)) = self.ctx.locate(param_id) {
                    self.variable_declaration_to_type_node(vd)
                } else {
                    None
                }
            })
            .collect()
    }

    // ─── External Call Detection ─────────────────────────────────────────

    /// Determine if an expression is in an external call context.
    pub fn is_external_call_context(&self, expr_id: NodeId) -> bool {
        let node = match self.ctx.locate(expr_id) {
            Some(n) => n,
            None => return false,
        };

        match node {
            ASTNode::Identifier(_) | ASTNode::MemberAccess(_)
            | ASTNode::FunctionCallOptions(_) | ASTNode::FunctionCall(_) => {
                let expr_t = self.type_of(expr_id);
                if let Some(TypeNode::UserDefined(ud)) = &expr_t {
                    if matches!(self.ctx.locate(ud.definition), Some(ASTNode::ContractDefinition(_))) {
                        return true;
                    }
                }
                if let Some(TypeNode::TypeName(tn)) = &expr_t {
                    if let TypeNode::UserDefined(ud) = tn.inner.as_ref() {
                        if let Some(ASTNode::ContractDefinition(cd)) = self.ctx.locate(ud.definition) {
                            if cd.kind == ContractKind::Library {
                                return true;
                            }
                        }
                    }
                }
            }
            _ => {}
        }

        // Recurse into sub-expression
        match node {
            ASTNode::MemberAccess(ma) => self.is_external_call_context(ma.expression),
            ASTNode::FunctionCallOptions(fco) => self.is_external_call_context(fco.expression),
            ASTNode::FunctionCall(fc) => self.is_external_call_context(fc.expression),
            ASTNode::Conditional(c) => {
                self.is_external_call_context(c.true_expression)
                    || self.is_external_call_context(c.false_expression)
            }
            ASTNode::TupleExpression(te) if te.components.len() == 1 => {
                te.components[0].map_or(false, |c| self.is_external_call_context(c))
            }
            _ => false,
        }
    }

    /// Determine if a function call is external.
    pub fn is_function_call_external(&self, call: &FunctionCall) -> bool {
        if call.kind != FunctionCallKind::FunctionCall {
            return false;
        }

        // Check if it's a builtin call function
        if self.ctx.is_builtin_reference(
            match self.ctx.locate(call.expression) {
                Some(ASTNode::Identifier(ident)) => ident.referenced_declaration,
                Some(ASTNode::MemberAccess(ma)) => ma.referenced_declaration,
                _ => -1,
            },
        ) {
            // Check if the function name is a CALL_BUILTIN
            let fn_name = match self.ctx.locate(call.expression) {
                Some(ASTNode::MemberAccess(ma)) => Some(ma.member_name.as_str()),
                _ => None,
            };
            if let Some(name) = fn_name {
                if CALL_BUILTINS.contains(&name) {
                    return true;
                }
            }
        }

        let mut expr_t = self.type_of(call.expression);

        // Resolve FunctionSet
        if let Some(TypeNode::FunctionSet(_)) = &expr_t {
            let callee_t = self.type_of_callee(call);
            if !matches!(callee_t, Some(TypeNode::Function(_))) {
                return false;
            }
            expr_t = callee_t;
        }

        if let Some(TypeNode::Function(ft)) = &expr_t {
            if ft.implicit_first_arg {
                // Using-for calls are not external
                return false;
            }
            if ft.visibility == FunctionVisibility::External {
                return true;
            }
            if ft.visibility == FunctionVisibility::Public {
                return self.is_external_call_context(call.expression);
            }
        }

        false
    }

    // ─── ABI Utilities ───────────────────────────────────────────────────

    /// Check if a type has dynamic ABI encoding.
    pub fn is_abi_type_encoding_dynamic(&self, typ: &TypeNode) -> bool {
        match typ {
            TypeNode::Pointer(_)
            | TypeNode::Array(_)
            | TypeNode::StringType(_)
            | TypeNode::Bytes(_) => true,
            TypeNode::Tuple(tup) => {
                tup.elements.iter().any(|e| {
                    e.as_ref().map_or(false, |t| self.is_abi_type_encoding_dynamic(t))
                })
            }
            _ => false,
        }
    }

    /// Check if a type is ABI-encodable with the given encoder version.
    pub fn is_abi_encodable(&self, typ: &TypeNode, encoder: super::ABIEncoderVersion) -> bool {
        match typ {
            TypeNode::Address(_)
            | TypeNode::Bool
            | TypeNode::Bytes(_)
            | TypeNode::FixedBytes(_)
            | TypeNode::Int(_)
            | TypeNode::IntLiteral(_)
            | TypeNode::StringLiteral(_)
            | TypeNode::StringType(_) => true,

            TypeNode::Function(ft) => {
                ft.visibility == FunctionVisibility::External
                    || ft.visibility == FunctionVisibility::Public
            }

            TypeNode::Pointer(ptr) => self.is_abi_encodable(&ptr.to, encoder),

            TypeNode::Array(arr) => self.is_abi_encodable(&arr.element_type, encoder),

            TypeNode::UserDefined(ud) => {
                match self.ctx.locate(ud.definition) {
                    Some(ASTNode::ContractDefinition(_))
                    | Some(ASTNode::EnumDefinition(_))
                    | Some(ASTNode::UserDefinedValueTypeDefinition(_)) => true,
                    Some(ASTNode::StructDefinition(sd)) => {
                        sd.members.iter().all(|&member_id| {
                            if let Some(ASTNode::VariableDeclaration(vd)) =
                                self.ctx.locate(member_id)
                            {
                                if let Some(ft) = self.variable_declaration_to_type_node(vd) {
                                    return self.is_abi_encodable(&ft, encoder);
                                }
                            }
                            false
                        })
                    }
                    _ => false,
                }
            }

            _ => false,
        }
    }

    /// Convert an internal type to its ABI-encoded representation.
    pub fn to_abi_encoded_type(
        &self,
        typ: &TypeNode,
        encoder: super::ABIEncoderVersion,
        normalize_pointers: bool,
    ) -> TypeNode {
        match typ {
            TypeNode::Array(arr) => {
                let el_t = self.to_abi_encoded_type(&arr.element_type, encoder, normalize_pointers);
                if let Some(ref size) = arr.size {
                    // Fixed-size array → tuple
                    let n: usize = size.try_into().unwrap_or(0);
                    TypeNode::Tuple(TupleType {
                        elements: vec![Some(el_t); n],
                    })
                } else {
                    TypeNode::Array(ArrayType {
                        element_type: Box::new(el_t),
                        size: None,
                    })
                }
            }
            TypeNode::Pointer(ptr) => {
                let to_t = self.to_abi_encoded_type(&ptr.to, encoder, normalize_pointers);
                if matches!(to_t, TypeNode::Tuple(_)) {
                    to_t
                } else {
                    TypeNode::Pointer(PointerType {
                        to: Box::new(to_t),
                        location: if normalize_pointers {
                            DataLocation::Memory
                        } else {
                            ptr.location
                        },
                        kind: ptr.kind,
                    })
                }
            }
            TypeNode::UserDefined(ud) => {
                match self.ctx.locate(ud.definition) {
                    Some(ASTNode::UserDefinedValueTypeDefinition(udvt)) => {
                        self.type_name_to_type_node(udvt.underlying_type)
                            .unwrap_or_else(|| typ.clone())
                    }
                    Some(ASTNode::ContractDefinition(_)) => {
                        TypeNode::Address(AddressType { payable: false })
                    }
                    Some(ASTNode::EnumDefinition(ed)) => {
                        TypeNode::Int(enum_to_int_type(ed.members.len()))
                    }
                    Some(ASTNode::StructDefinition(sd)) => {
                        let field_ts: Vec<Option<TypeNode>> = sd
                            .members
                            .iter()
                            .filter_map(|&member_id| {
                                if let Some(ASTNode::VariableDeclaration(vd)) =
                                    self.ctx.locate(member_id)
                                {
                                    let ft = self.variable_declaration_to_type_node(vd)?;
                                    Some(Some(self.to_abi_encoded_type(
                                        &ft,
                                        encoder,
                                        normalize_pointers,
                                    )))
                                } else {
                                    None
                                }
                            })
                            .collect();
                        TypeNode::Tuple(TupleType { elements: field_ts })
                    }
                    _ => typ.clone(),
                }
            }
            _ => typ.clone(),
        }
    }

    /// Get the ABI encoder version for the source unit containing a node.
    pub fn get_unit_level_abi_encoder_version(&self, node_id: NodeId) -> super::ABIEncoderVersion {
        // Walk up to find the SourceUnit
        let mut current = Some(node_id);
        while let Some(id) = current {
            if matches!(self.ctx.locate(id), Some(ASTNode::SourceUnit(_))) {
                return super::get_abi_encoder_version_for_unit(id, self.ctx, &self.version);
            }
            current = self.ctx.locate(id).and_then(|n| n.parent_id());
        }
        super::get_abi_encoder_version(&self.version)
    }

    // ─── Common Type Inference ───────────────────────────────────────────

    /// Infer the common type from two optional types.
    fn infer_common_type_opt(
        &self,
        a: Option<&TypeNode>,
        b: Option<&TypeNode>,
    ) -> Option<TypeNode> {
        match (a, b) {
            (Some(a), Some(b)) => self.infer_common_type(a, b),
            (Some(a), None) => Some(a.clone()),
            (None, Some(b)) => Some(b.clone()),
            (None, None) => None,
        }
    }

    /// Infer the common type for two types (for ternary, binary ops, etc.).
    pub fn infer_common_type(&self, a: &TypeNode, b: &TypeNode) -> Option<TypeNode> {
        // String literal + String literal → string memory (Pointer-wrapped)
        if matches!(a, TypeNode::StringLiteral(_)) && matches!(b, TypeNode::StringLiteral(_)) {
            return Some(TypeNode::Pointer(PointerType {
                to: Box::new(TypeNode::StringType(StringLocationType {
                    location: DataLocation::Memory,
                })),
                location: DataLocation::Memory,
                kind: PointerKind::Ref,
            }));
        }

        // Equal types
        if a == b {
            return Some(a.clone());
        }

        // Numeric types
        if let Some(result) = self.infer_common_int_type(a, b) {
            return Some(result);
        }

        // Pointer types: same inner, different location → Memory
        if let (TypeNode::Pointer(pa), TypeNode::Pointer(pb)) = (a, b) {
            if pa.to == pb.to && pa.location != pb.location {
                return Some(TypeNode::Pointer(PointerType {
                    to: pa.to.clone(),
                    location: DataLocation::Memory,
                    kind: PointerKind::Ref,
                }));
            }
        }

        // StringLiteral + Pointer(String) → string memory
        let (is_string_lit, is_string_ptr) = match (a, b) {
            (TypeNode::StringLiteral(_), TypeNode::Pointer(p))
                if matches!(p.to.as_ref(), TypeNode::StringType(_)) => (true, true),
            (TypeNode::Pointer(p), TypeNode::StringLiteral(_))
                if matches!(p.to.as_ref(), TypeNode::StringType(_)) => (true, true),
            _ => (false, false),
        };
        if is_string_lit && is_string_ptr {
            return Some(TypeNode::Pointer(PointerType {
                to: Box::new(TypeNode::StringType(StringLocationType {
                    location: DataLocation::Memory,
                })),
                location: DataLocation::Memory,
                kind: PointerKind::Ref,
            }));
        }

        // Tuple merge: same length, recursively merge elements
        if let (TypeNode::Tuple(ta), TypeNode::Tuple(tb)) = (a, b) {
            if ta.elements.len() == tb.elements.len() {
                let mut common_els: Vec<Option<TypeNode>> = Vec::new();
                for i in 0..ta.elements.len() {
                    let a_el = ta.elements[i].as_ref();
                    let b_el = tb.elements[i].as_ref();
                    match (a_el, b_el) {
                        (Some(at), Some(bt)) => {
                            let mut common = self.infer_common_type(at, bt)?;
                            // If result is still IntLiteral, concretize
                            if let TypeNode::IntLiteral(ref il) = common {
                                if let Some(ref val) = il.value {
                                    if let Some(concrete) = smallest_fitting_type_for_value(val) {
                                        common = TypeNode::Int(concrete);
                                    }
                                }
                            }
                            common_els.push(Some(common));
                        }
                        (Some(t), None) => common_els.push(Some(t.clone())),
                        (None, Some(t)) => common_els.push(Some(t.clone())),
                        (None, None) => common_els.push(None),
                    }
                }
                return Some(TypeNode::Tuple(TupleType { elements: common_els }));
            }
        }

        // Function type merge
        if let (TypeNode::Function(fa), TypeNode::Function(fb)) = (a, b) {
            if fa.parameters == fb.parameters && fa.returns == fb.returns
                && fa.state_mutability == fb.state_mutability
            {
                if let Some(vis) = infer_common_visibility(fa.visibility, fb.visibility) {
                    return Some(TypeNode::Function(FunctionType {
                        name: fa.name.clone(),
                        parameters: fa.parameters.clone(),
                        returns: fa.returns.clone(),
                        visibility: vis,
                        state_mutability: fa.state_mutability,
                        implicit_first_arg: fa.implicit_first_arg,
                    }));
                }
            }
        }

        // FunctionType + FunctionSet merge
        if matches!(a, TypeNode::Function(_) | TypeNode::FunctionSet(_))
            && matches!(b, TypeNode::Function(_) | TypeNode::FunctionSet(_))
        {
            return Some(merge_fun_types(a.clone(), b.clone()));
        }

        // Castable fallback
        if castable(a, b, &self.version) {
            return Some(b.clone());
        }
        if castable(b, a, &self.version) {
            return Some(a.clone());
        }

        // No common type found
        None
    }

    /// Infer common numeric type (IntType/IntLiteral).
    fn infer_common_int_type(&self, a: &TypeNode, b: &TypeNode) -> Option<TypeNode> {
        match (a, b) {
            // Both int literals: smallest fitting type
            (TypeNode::IntLiteral(la), TypeNode::IntLiteral(lb)) => {
                match (&la.value, &lb.value) {
                    (Some(va), Some(vb)) => {
                        smallest_fitting_type(va, vb).map(|t| TypeNode::Int(t))
                    }
                    _ => Some(TypeNode::Int(IntType { n_bits: 256, signed: false })),
                }
            }

            // Literal + Concrete: check if literal fits
            (TypeNode::IntLiteral(lit), TypeNode::Int(concrete))
            | (TypeNode::Int(concrete), TypeNode::IntLiteral(lit)) => {
                if let Some(ref val) = lit.value {
                    if concrete.fits(val) {
                        return Some(TypeNode::Int(concrete.clone()));
                    }
                    // Widen
                    let min = std::cmp::min(val.clone(), concrete.min());
                    let max = std::cmp::max(val.clone(), concrete.max());
                    smallest_fitting_type(&min, &max).map(|t| TypeNode::Int(t))
                } else {
                    Some(TypeNode::Int(concrete.clone()))
                }
            }

            // Both concrete int types
            (TypeNode::Int(ia), TypeNode::Int(ib)) => {
                if ia.signed == ib.signed {
                    // Same sign: take wider
                    Some(TypeNode::Int(IntType {
                        n_bits: std::cmp::max(ia.n_bits, ib.n_bits),
                        signed: ia.signed,
                    }))
                } else {
                    // Different sign: unsigned → signed if wider
                    let (unsigned, signed) = if ia.signed { (ib, ia) } else { (ia, ib) };
                    // Prior to 0.8.1: allow implicit uintN → intM if M > N
                    if version_satisfies(&self.version, "<0.8.1") && signed.n_bits > unsigned.n_bits {
                        Some(TypeNode::Int(IntType {
                            n_bits: signed.n_bits,
                            signed: true,
                        }))
                    } else {
                        // >= 0.8.1: mixed-sign implicit conversion is always an error.
                        // Returning None here is equivalent to the TS version throwing SolTypeError.
                        // Both result in type inference failure, which propagates up and causes
                        // the caller to either return None (unable to infer type) or fall back to
                        // type_string parsing. This matches the TS behavior where the exception
                        // is not caught by inferCommonType, but propagates to higher-level callers.
                        eprintln!(
                            "DEBUG: Mixed-sign integer type inference failed (v{}): {} and {}",
                            self.version,
                            if ia.signed { format!("int{}", ia.n_bits) } else { format!("uint{}", ia.n_bits) },
                            if ib.signed { format!("int{}", ib.n_bits) } else { format!("uint{}", ib.n_bits) }
                        );
                        None
                    }
                }
            }

            _ => None,
        }
    }

    // ─── Signature Utilities ────────────────────────────────────────────

    pub fn signature(&self, node_id: NodeId) -> Option<String> {
        signature_v(node_id, self.ctx, &self.version)
    }

    pub fn signature_hash(&self, node_id: NodeId) -> Option<String> {
        signature_hash_v(node_id, self.ctx, &self.version)
    }

    pub fn interface_id(&self, contract_id: NodeId) -> Option<String> {
        interface_id(contract_id, self.ctx)
    }
}

// ─── Standalone Functions (kept for backward compatibility) ──────────────────

/// Infer the type of an AST node (convenience wrapper).
pub fn type_of(node_id: NodeId, ctx: &ASTContext, version: &str) -> Option<TypeNode> {
    InferType::new(ctx, version).type_of(node_id)
}

/// Parse an elementary type name string to a TypeNode.
pub fn elementary_type_name_string_to_type_node(name: &str) -> Option<TypeNode> {
    let name = name.trim();

    if name == "bool" {
        return Some(TypeNode::Bool);
    }
    if name == "address" {
        return Some(TypeNode::Address(AddressType { payable: false }));
    }
    if name == "address payable" {
        return Some(TypeNode::Address(AddressType { payable: true }));
    }
    if name == "payable" {
        return Some(TypeNode::Address(AddressType { payable: true }));
    }
    if name == "string" {
        return Some(TypeNode::StringType(StringLocationType {
            location: DataLocation::Default,
        }));
    }
    if name == "bytes" {
        return Some(TypeNode::Bytes(BytesLocationType {
            location: DataLocation::Default,
        }));
    }
    if name == "byte" {
        return Some(TypeNode::FixedBytes(FixedBytesType { size: 1 }));
    }

    // uint/int with optional bits
    if let Some(int_type) = parse_int_type(name) {
        return Some(TypeNode::Int(int_type));
    }

    // bytesN
    if let Some(stripped) = name.strip_prefix("bytes") {
        if let Ok(size) = stripped.parse::<u8>() {
            if (1..=32).contains(&size) {
                return Some(TypeNode::FixedBytes(FixedBytesType { size }));
            }
        }
    }

    // fixedMxN / ufixedMxN
    if let Some(fp) = parse_fixed_point_type(name) {
        return Some(TypeNode::FixedPoint(fp));
    }

    None
}

/// Parse a Solidity type string into a TypeNode (best-effort).
pub fn type_from_type_string(s: &str) -> Option<TypeNode> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }

    // Try elementary type first
    if let Some(t) = elementary_type_name_string_to_type_node(s) {
        return Some(t);
    }

    // int_const
    if let Some(rest) = s.strip_prefix("int_const ") {
        let val = rest.parse::<BigInt>().ok();
        return Some(TypeNode::IntLiteral(IntLiteralType { value: val }));
    }

    // rational_const
    if s.starts_with("rational_const ") {
        return Some(TypeNode::RationalLiteral(RationalLiteralType {
            numerator: None,
            denominator: None,
        }));
    }

    // literal_string
    if let Some(rest) = s.strip_prefix("literal_string ") {
        let val = rest.trim_matches('"').to_string();
        return Some(TypeNode::StringLiteral(StringLiteralType {
            value: Some(val),
            kind: None,
        }));
    }

    // tuple(...)
    if let Some(inner) = s.strip_prefix("tuple(").and_then(|s| s.strip_suffix(')')) {
        if inner.is_empty() {
            return Some(TypeNode::Tuple(TupleType { elements: vec![] }));
        }
        let parts = split_type_params(inner);
        let elements: Vec<Option<TypeNode>> = parts
            .iter()
            .map(|p| {
                let p = p.trim();
                if p.is_empty() {
                    None
                } else {
                    type_from_type_string(p)
                }
            })
            .collect();
        return Some(TypeNode::Tuple(TupleType { elements }));
    }

    // mapping(K => V)
    if let Some(inner) = s.strip_prefix("mapping(").and_then(|s| s.strip_suffix(')')) {
        if let Some((key_str, val_str)) = inner.split_once(" => ") {
            let key = type_from_type_string(key_str)?;
            let val = type_from_type_string(val_str)?;
            return Some(TypeNode::Mapping(MappingType {
                key_type: Box::new(key),
                value_type: Box::new(val),
            }));
        }
    }

    // T[] or T[N] — arrays
    if s.ends_with(']') {
        if let Some(bracket_start) = s.rfind('[') {
            let base_str = &s[..bracket_start];
            let size_str = &s[bracket_start + 1..s.len() - 1];
            let base = type_from_type_string(base_str)?;
            let size = if size_str.is_empty() {
                None
            } else {
                Some(size_str.parse::<BigInt>().ok()?)
            };
            return Some(TypeNode::Array(ArrayType {
                element_type: Box::new(base),
                size,
            }));
        }
    }

    // contract X → UserDefined
    if let Some(name) = s.strip_prefix("contract ") {
        return Some(TypeNode::UserDefined(UserDefinedType {
            name: name.to_string(),
            definition: -1,
        }));
    }

    // struct X → UserDefined
    if let Some(name) = s.strip_prefix("struct ") {
        return Some(TypeNode::UserDefined(UserDefinedType {
            name: name.to_string(),
            definition: -1,
        }));
    }

    // enum X → UserDefined
    if let Some(name) = s.strip_prefix("enum ") {
        return Some(TypeNode::UserDefined(UserDefinedType {
            name: name.to_string(),
            definition: -1,
        }));
    }

    // type(X)
    if let Some(inner_str) = s.strip_prefix("type(").and_then(|s| s.strip_suffix(')')) {
        let inner = type_from_type_string(inner_str)?;
        return Some(TypeNode::TypeName(TypeNameType {
            inner: Box::new(inner),
        }));
    }

    // function(...) — function types
    if s.starts_with("function(") || s.starts_with("function (") {
        return None; // Complex parsing; fall through
    }

    None
}

/// Split type params respecting nested parens.
fn split_type_params(s: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut current = String::new();
    let mut depth = 0;

    for ch in s.chars() {
        match ch {
            '(' => {
                depth += 1;
                current.push(ch);
            }
            ')' => {
                depth -= 1;
                current.push(ch);
            }
            ',' if depth == 0 => {
                result.push(current.clone());
                current.clear();
            }
            _ => {
                current.push(ch);
            }
        }
    }
    if !current.is_empty() {
        result.push(current);
    }
    result
}

/// Parse an integer type string like "uint256" or "int8".
fn parse_int_type(s: &str) -> Option<IntType> {
    if let Some(bits_str) = s.strip_prefix("uint") {
        if bits_str.is_empty() {
            return Some(IntType { n_bits: 256, signed: false });
        }
        let bits: u16 = bits_str.parse().ok()?;
        if bits >= 8 && bits <= 256 && bits % 8 == 0 {
            return Some(IntType { n_bits: bits, signed: false });
        }
    }
    if let Some(bits_str) = s.strip_prefix("int") {
        if bits_str.is_empty() {
            return Some(IntType { n_bits: 256, signed: true });
        }
        let bits: u16 = bits_str.parse().ok()?;
        if bits >= 8 && bits <= 256 && bits % 8 == 0 {
            return Some(IntType { n_bits: bits, signed: true });
        }
    }
    None
}

/// Parse a fixed-point type string.
fn parse_fixed_point_type(s: &str) -> Option<FixedPointType> {
    let (signed, rest) = if let Some(rest) = s.strip_prefix("ufixed") {
        (false, rest)
    } else if let Some(rest) = s.strip_prefix("fixed") {
        (true, rest)
    } else {
        return None;
    };

    if rest.is_empty() {
        return Some(FixedPointType { m: 128, n: 18, signed });
    }

    let parts: Vec<&str> = rest.split('x').collect();
    if parts.len() != 2 {
        return None;
    }
    let m: u16 = parts[0].parse().ok()?;
    let n: u16 = parts[1].parse().ok()?;
    Some(FixedPointType { m, n, signed })
}

/// Compute the canonical function signature for a definition node.
///
/// Supports FunctionDefinition, EventDefinition, ErrorDefinition,
/// ModifierDefinition, VariableDeclaration (getter), and TryCatchClause.
///
/// Uses a default version of "0.8.0" for type inference. Use `signature_v`
/// to specify a compiler version explicitly.
pub fn signature(node_id: NodeId, ctx: &ASTContext) -> Option<String> {
    signature_v(node_id, ctx, "0.8.0")
}

/// Version-aware canonical function signature computation.
pub fn signature_v(node_id: NodeId, ctx: &ASTContext, version: &str) -> Option<String> {
    let node = ctx.locate(node_id)?;
    match node {
        ASTNode::FunctionDefinition(fd) => {
            if fd.name.is_empty()
                || matches!(
                    fd.kind,
                    FunctionKind::Constructor | FunctionKind::Receive | FunctionKind::Fallback
                )
            {
                return None;
            }
            // Check if function is in a library — if so, use library canonical names
            let in_library = matches!(
                ctx.locate(fd.scope),
                Some(ASTNode::ContractDefinition(cd)) if cd.kind == ContractKind::Library
            );
            let params = if in_library {
                resolve_param_types_library(fd.parameters, ctx, version)
            } else {
                resolve_param_types(fd.parameters, ctx, version)
            };
            Some(format!("{}({})", fd.name, params.join(",")))
        }
        ASTNode::EventDefinition(ed) => {
            let params = resolve_param_types(ed.parameters, ctx, version);
            Some(format!("{}({})", ed.name, params.join(",")))
        }
        ASTNode::ErrorDefinition(ed) => {
            let params = resolve_param_types(ed.parameters, ctx, version);
            Some(format!("{}({})", ed.name, params.join(",")))
        }
        ASTNode::ModifierDefinition(md) => {
            let params = resolve_param_types(md.parameters, ctx, version);
            Some(format!("{}({})", md.name, params.join(",")))
        }
        ASTNode::VariableDeclaration(vd) => {
            // Getter signature: peel mapping keys
            let var_type_str = &vd.type_string;
            let mut args = Vec::new();
            let mut current = var_type_str.as_str();
            // Simple mapping peeling from type_string
            while let Some(inner) = current.strip_prefix("mapping(") {
                if let Some(arrow_pos) = inner.find(" => ") {
                    let key_str = &inner[..arrow_pos];
                    args.push(type_string_to_abi_type(key_str));
                    current = &inner[arrow_pos + 4..];
                    if current.ends_with(')') {
                        current = &current[..current.len() - 1];
                    }
                } else {
                    break;
                }
            }
            Some(format!("{}({})", vd.name, args.join(",")))
        }
        ASTNode::TryCatchClause(tcc) => {
            if tcc.error_name.is_empty() {
                return None;
            }
            let params = if let Some(params_id) = tcc.parameters {
                resolve_param_types(params_id, ctx, version)
            } else {
                vec![]
            };
            Some(format!("{}({})", tcc.error_name, params.join(",")))
        }
        _ => None,
    }
}

/// Compute the hex-encoded function selector (4 bytes) or event topic (32 bytes).
///
/// Uses a default version of "0.8.0". Use `signature_hash_v` for explicit version.
pub fn signature_hash(node_id: NodeId, ctx: &ASTContext) -> Option<String> {
    signature_hash_v(node_id, ctx, "0.8.0")
}

/// Version-aware hex-encoded function selector / event topic computation.
pub fn signature_hash_v(node_id: NodeId, ctx: &ASTContext, version: &str) -> Option<String> {
    let node = ctx.locate(node_id)?;

    // TryCatchClause or FunctionDefinition might have empty signatures
    if matches!(node, ASTNode::FunctionDefinition(_) | ASTNode::TryCatchClause(_)) {
        let sig = signature_v(node_id, ctx, version)?;
        if sig.is_empty() {
            return None;
        }
        let sel = super::function_selector(&sig);
        return Some(hex::encode(sel));
    }

    // EventDefinition uses full 32-byte keccak hash
    if matches!(node, ASTNode::EventDefinition(_)) {
        let sig = signature_v(node_id, ctx, version)?;
        let topic = super::event_topic(&sig);
        return Some(hex::encode(topic));
    }

    // All others: 4-byte function selector
    let sig = signature_v(node_id, ctx, version)?;
    let sel = super::function_selector(&sig);
    Some(hex::encode(sel))
}

/// Compute the ERC-165 interface ID for a contract.
///
/// Only returns a value for interfaces and abstract contracts.
/// Includes both function selectors AND public state variable getter selectors.
pub fn interface_id(contract_id: NodeId, ctx: &ASTContext) -> Option<String> {
    let contract = match ctx.locate(contract_id)? {
        ASTNode::ContractDefinition(cd) => cd,
        _ => return None,
    };

    // Only interfaces and abstract contracts
    if contract.kind != ContractKind::Interface
        && !(contract.kind == ContractKind::Contract && contract.is_abstract)
    {
        return None;
    }

    let mut selectors: Vec<[u8; 4]> = Vec::new();

    for &child_id in &contract.children {
        match ctx.locate(child_id) {
            Some(ASTNode::FunctionDefinition(_)) => {
                if let Some(sig) = signature(child_id, ctx) {
                    let sel = super::function_selector(&sig);
                    selectors.push(sel);
                }
            }
            Some(ASTNode::VariableDeclaration(vd))
                if vd.visibility == StateVariableVisibility::Public =>
            {
                if let Some(sig) = signature(child_id, ctx) {
                    let sel = super::function_selector(&sig);
                    selectors.push(sel);
                }
            }
            _ => {}
        }
    }

    if selectors.is_empty() {
        return None;
    }

    let mut result = [0u8; 4];
    for sel in &selectors {
        for i in 0..4 {
            result[i] ^= sel[i];
        }
    }

    Some(format!("{:08x}", u32::from_be_bytes(result)))
}

/// Resolve the parameter types of a ParameterList into canonical ABI type strings.
///
/// Uses `InferType` to resolve each parameter's type via `variable_declaration_to_type_node`,
/// then normalizes via `to_abi_encoded_type` + `abi_type_to_canonical_name` for correct
/// handling of structs (expanded to tuples), enums (uint8), UDVTs (underlying type),
/// and contracts (address).
///
/// Falls back to `type_string_to_abi_type` string manipulation if type inference fails.
fn resolve_param_types(param_list_id: NodeId, ctx: &ASTContext, version: &str) -> Vec<String> {
    let param_list = match ctx.locate(param_list_id) {
        Some(ASTNode::ParameterList(pl)) => pl,
        _ => return vec![],
    };

    let infer = InferType::new(ctx, version);

    param_list
        .parameters
        .iter()
        .filter_map(|&param_id| {
            if let Some(ASTNode::VariableDeclaration(vd)) = ctx.locate(param_id) {
                // Try InferType-based resolution first
                if let Some(type_node) = infer.variable_declaration_to_type_node(vd) {
                    if let Some(canonical) = super::abi_type_to_canonical_name_with_ctx(&type_node, ctx) {
                        return Some(canonical);
                    }
                }
                // Fallback to string-based approach
                Some(type_string_to_abi_type(&vd.type_string))
            } else {
                None
            }
        })
        .collect()
}

/// Like `resolve_param_types`, but uses library canonical names (preserves struct FQ names).
fn resolve_param_types_library(param_list_id: NodeId, ctx: &ASTContext, version: &str) -> Vec<String> {
    let param_list = match ctx.locate(param_list_id) {
        Some(ASTNode::ParameterList(pl)) => pl,
        _ => return vec![],
    };

    let infer = InferType::new(ctx, version);

    param_list
        .parameters
        .iter()
        .filter_map(|&param_id| {
            if let Some(ASTNode::VariableDeclaration(vd)) = ctx.locate(param_id) {
                // Try InferType-based resolution first
                if let Some(type_node) = infer.variable_declaration_to_type_node(vd) {
                    return Some(super::abi_type_to_library_canonical_name(&type_node, ctx));
                }
                // Fallback to string-based approach
                Some(type_string_to_abi_type(&vd.type_string))
            } else {
                None
            }
        })
        .collect()
}

/// Convert a Solidity type_string to its ABI canonical form (fallback).
///
/// This is a best-effort string manipulation approach used when type inference fails.
/// It handles simple cases like `contract Foo` -> `address`, `enum Bar` -> `uint8`.
/// For structs, it can only produce "tuple" without expanding members.
fn type_string_to_abi_type(type_string: &str) -> String {
    let s = type_string.trim();

    // Strip data location qualifiers
    let s = s
        .replace(" memory", "")
        .replace(" storage ref", "")
        .replace(" storage pointer", "")
        .replace(" storage", "")
        .replace(" calldata", "");
    let s = s.trim();

    if s.starts_with("contract ") {
        return "address".to_string();
    }
    if s.starts_with("enum ") {
        return "uint8".to_string();
    }
    if s.starts_with("struct ") {
        return "tuple".to_string();
    }

    s.to_string()
}

/// Encode a selector as hex (without 0x prefix).
mod hex {
    pub fn encode(bytes: impl AsRef<[u8]>) -> String {
        bytes
            .as_ref()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect()
    }
}
