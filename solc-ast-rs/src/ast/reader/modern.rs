use crate::ast::constants::*;
use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::*;
use crate::ast::reader::*;

use indexmap::IndexMap;
use serde_json::Value;

/// Convert a modern AST node (Solidity >= 0.5.0) and all its descendants.
pub fn convert_modern_node(
    raw: &Value,
    source_key: &str,
    ctx: &mut ASTContext,
) -> Result<NodeId, ReaderError> {
    let node_type = get_str(raw, "nodeType")?;

    // Yul nodes in older Solidity compiler output may lack "id" and "src" fields.
    // Use synthetic IDs and default src for these nodes.
    let is_yul = node_type.starts_with("Yul");
    let id = if is_yul {
        get_node_id_or_synthetic(raw)
    } else {
        get_node_id(raw)?
    };
    let src = if is_yul {
        get_src_or_default(raw)
    } else {
        get_src(raw)?
    };

    let node = match node_type {
        "SourceUnit" => convert_source_unit(raw, id, src, source_key, ctx)?,
        "PragmaDirective" => convert_pragma_directive(raw, id, src)?,
        "ImportDirective" => convert_import_directive(raw, id, src, ctx)?,
        "ContractDefinition" => convert_contract_definition(raw, id, src, ctx)?,
        "FunctionDefinition" => convert_function_definition(raw, id, src, ctx)?,
        "ModifierDefinition" => convert_modifier_definition(raw, id, src, ctx)?,
        "VariableDeclaration" => convert_variable_declaration(raw, id, src, ctx)?,
        "StructDefinition" => convert_struct_definition(raw, id, src, ctx)?,
        "EnumDefinition" => convert_enum_definition(raw, id, src, ctx)?,
        "EnumValue" => convert_enum_value(raw, id, src)?,
        "ErrorDefinition" => convert_error_definition(raw, id, src, ctx)?,
        "EventDefinition" => convert_event_definition(raw, id, src, ctx)?,
        "UserDefinedValueTypeDefinition" => {
            convert_user_defined_value_type_definition(raw, id, src, ctx)?
        }
        "InheritanceSpecifier" => convert_inheritance_specifier(raw, id, src, ctx)?,
        "ModifierInvocation" => convert_modifier_invocation(raw, id, src, ctx)?,
        "OverrideSpecifier" => convert_override_specifier(raw, id, src, ctx)?,
        "ParameterList" => convert_parameter_list(raw, id, src, ctx)?,
        "StructuredDocumentation" => convert_structured_documentation(raw, id, src)?,
        "UsingForDirective" => convert_using_for_directive(raw, id, src, ctx)?,
        "IdentifierPath" => convert_identifier_path(raw, id, src)?,
        "Identifier" => convert_identifier(raw, id, src)?,
        "Literal" => convert_literal(raw, id, src)?,
        "BinaryOperation" => convert_binary_operation(raw, id, src, ctx)?,
        "UnaryOperation" => convert_unary_operation(raw, id, src, ctx)?,
        "Assignment" => convert_assignment(raw, id, src, ctx)?,
        "Conditional" => convert_conditional(raw, id, src, ctx)?,
        "FunctionCall" => convert_function_call(raw, id, src, ctx)?,
        "FunctionCallOptions" => convert_function_call_options(raw, id, src, ctx)?,
        "MemberAccess" => convert_member_access(raw, id, src, ctx)?,
        "IndexAccess" => convert_index_access(raw, id, src, ctx)?,
        "IndexRangeAccess" => convert_index_range_access(raw, id, src, ctx)?,
        "NewExpression" => convert_new_expression(raw, id, src, ctx)?,
        "TupleExpression" => convert_tuple_expression(raw, id, src, ctx)?,
        "ElementaryTypeNameExpression" => {
            convert_elementary_type_name_expression(raw, id, src, ctx)?
        }
        "Block" => convert_block(raw, id, src, ctx)?,
        "ExpressionStatement" => convert_expression_statement(raw, id, src, ctx)?,
        "IfStatement" => convert_if_statement(raw, id, src, ctx)?,
        "WhileStatement" => convert_while_statement(raw, id, src, ctx)?,
        "DoWhileStatement" => convert_do_while_statement(raw, id, src, ctx)?,
        "ForStatement" => convert_for_statement(raw, id, src, ctx)?,
        "Break" => ASTNode::Break(Break {
            base: NodeBase::new(id, src, Some(raw.clone())),
            documentation: None,
        }),
        "Continue" => ASTNode::Continue(Continue {
            base: NodeBase::new(id, src, Some(raw.clone())),
            documentation: None,
        }),
        "Return" => convert_return(raw, id, src, ctx)?,
        "Throw" => ASTNode::Throw(Throw {
            base: NodeBase::new(id, src, Some(raw.clone())),
            documentation: None,
        }),
        "EmitStatement" => convert_emit_statement(raw, id, src, ctx)?,
        "RevertStatement" => convert_revert_statement(raw, id, src, ctx)?,
        "TryStatement" => convert_try_statement(raw, id, src, ctx)?,
        "TryCatchClause" => convert_try_catch_clause(raw, id, src, ctx)?,
        "VariableDeclarationStatement" => {
            convert_variable_declaration_statement(raw, id, src, ctx)?
        }
        "InlineAssembly" => convert_inline_assembly(raw, id, src, ctx)?,
        "PlaceholderStatement" => ASTNode::PlaceholderStatement(PlaceholderStatement {
            base: NodeBase::new(id, src, Some(raw.clone())),
            documentation: None,
        }),
        "UncheckedBlock" => convert_unchecked_block(raw, id, src, ctx)?,
        "ElementaryTypeName" => convert_elementary_type_name(raw, id, src)?,
        "ArrayTypeName" => convert_array_type_name(raw, id, src, ctx)?,
        "FunctionTypeName" => convert_function_type_name(raw, id, src, ctx)?,
        "Mapping" => convert_mapping(raw, id, src, ctx)?,
        "UserDefinedTypeName" => convert_user_defined_type_name(raw, id, src, ctx)?,
        // Yul nodes (first-class)
        "YulBlock" => convert_yul_block(raw, id, src, ctx)?,
        "YulLiteral" => convert_yul_literal(raw, id, src)?,
        "YulIdentifier" => convert_yul_identifier(raw, id, src)?,
        "YulTypedName" => convert_yul_typed_name(raw, id, src)?,
        "YulFunctionCall" => convert_yul_function_call(raw, id, src, ctx)?,
        "YulVariableDeclaration" => convert_yul_variable_declaration(raw, id, src, ctx)?,
        "YulExpressionStatement" => convert_yul_expression_statement(raw, id, src, ctx)?,
        "YulAssignment" => convert_yul_assignment(raw, id, src, ctx)?,
        "YulIf" => convert_yul_if(raw, id, src, ctx)?,
        "YulCase" => convert_yul_case(raw, id, src, ctx)?,
        "YulSwitch" => convert_yul_switch(raw, id, src, ctx)?,
        "YulContinue" => ASTNode::YulContinue(YulContinue {
            base: NodeBase::new(id, src, Some(raw.clone())),
        }),
        "YulBreak" => ASTNode::YulBreak(YulBreak {
            base: NodeBase::new(id, src, Some(raw.clone())),
        }),
        "YulLeave" => ASTNode::YulLeave(YulLeave {
            base: NodeBase::new(id, src, Some(raw.clone())),
        }),
        "YulForLoop" => convert_yul_for_loop(raw, id, src, ctx)?,
        "YulFunctionDefinition" => convert_yul_function_definition(raw, id, src, ctx)?,
        _ => return Err(ReaderError::UnknownNodeType(node_type.to_string())),
    };

    ctx.register_or_replace(node);
    Ok(id)
}

/// Convert children nodes from a JSON array field, registering each in context.
fn convert_children(
    raw: &Value,
    field: &str,
    source_key: &str,
    ctx: &mut ASTContext,
) -> Result<Vec<NodeId>, ReaderError> {
    let mut ids = Vec::new();
    if let Some(arr) = raw.get(field).and_then(|v| v.as_array()) {
        for child in arr {
            let child_id = convert_modern_node(child, source_key, ctx)?;
            ids.push(child_id);
        }
    }
    Ok(ids)
}

/// Convert a single optional child node.
fn convert_opt_child(
    raw: &Value,
    field: &str,
    source_key: &str,
    ctx: &mut ASTContext,
) -> Result<Option<NodeId>, ReaderError> {
    match raw.get(field) {
        Some(child) if !child.is_null() => {
            let child_id = convert_modern_node(child, source_key, ctx)?;
            Ok(Some(child_id))
        }
        _ => Ok(None),
    }
}

/// Convert a required single child node.
fn convert_child(
    raw: &Value,
    field: &str,
    source_key: &str,
    ctx: &mut ASTContext,
) -> Result<NodeId, ReaderError> {
    convert_opt_child(raw, field, source_key, ctx)?.ok_or_else(|| ReaderError::MissingField {
        node_type: get_str(raw, "nodeType").unwrap_or("unknown").to_string(),
        field: field.to_string(),
        id: raw.get("id").and_then(|v| v.as_i64()).unwrap_or(-1),
    })
}

/// Convert documentation field (can be string or StructuredDocumentation node).
fn convert_documentation(
    raw: &Value,
    source_key: &str,
    ctx: &mut ASTContext,
) -> Result<Option<Documentation>, ReaderError> {
    match raw.get("documentation") {
        Some(doc) if doc.is_string() => Ok(Some(Documentation::String(
            doc.as_str().unwrap().to_string(),
        ))),
        Some(doc) if doc.is_object() => {
            let doc_id = convert_modern_node(doc, source_key, ctx)?;
            Ok(Some(Documentation::Node(doc_id)))
        }
        _ => Ok(None),
    }
}

// ─── Individual Node Converters ──────────────────────────────────────────────

fn convert_source_unit(
    raw: &Value,
    id: NodeId,
    src: String,
    source_key: &str,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let children = convert_children(raw, "nodes", source_key, ctx)?;

    let mut exported_symbols = IndexMap::new();
    if let Some(es) = raw.get("exportedSymbols").and_then(|v| v.as_object()) {
        for (name, ids) in es {
            let id_vec: Vec<NodeId> = match ids {
                Value::Array(arr) => arr.iter().filter_map(|v| v.as_i64()).collect(),
                Value::Number(n) => n.as_i64().into_iter().collect(),
                _ => vec![],
            };
            exported_symbols.insert(name.clone(), id_vec);
        }
    }

    Ok(ASTNode::SourceUnit(SourceUnit {
        base: NodeBase::new(id, src, Some(raw.clone())),
        source_entry_key: source_key.to_string(),
        source_list_index: raw
            .get("sourceListIndex")
            .and_then(|v| v.as_i64())
            .unwrap_or(-1) as i32,
        absolute_path: get_opt_str(raw, "absolutePath").unwrap_or_default(),
        exported_symbols,
        license: get_opt_str(raw, "license"),
        children,
    }))
}

fn convert_pragma_directive(raw: &Value, id: NodeId, src: String) -> Result<ASTNode, ReaderError> {
    let literals = raw
        .get("literals")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();

    Ok(ASTNode::PragmaDirective(PragmaDirective {
        base: NodeBase::new(id, src, Some(raw.clone())),
        literals,
    }))
}

fn convert_import_directive(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let mut symbol_aliases = Vec::new();
    if let Some(aliases) = raw.get("symbolAliases").and_then(|v| v.as_array()) {
        for alias in aliases {
            let foreign = if let Some(foreign_obj) = alias.get("foreign") {
                if foreign_obj.is_object() {
                    let foreign_id = convert_modern_node(foreign_obj, "", ctx)?;
                    foreign_id
                } else {
                    foreign_obj.as_i64().unwrap_or(-1)
                }
            } else {
                -1
            };
            let local = alias
                .get("local")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());
            symbol_aliases.push(SymbolAlias { foreign, local });
        }
    }

    Ok(ASTNode::ImportDirective(ImportDirective {
        base: NodeBase::new(id, src, Some(raw.clone())),
        file: get_opt_str(raw, "file").unwrap_or_default(),
        absolute_path: get_opt_str(raw, "absolutePath").unwrap_or_default(),
        unit_alias: get_opt_str(raw, "unitAlias").unwrap_or_default(),
        symbol_aliases,
        scope: get_i64(raw, "scope").unwrap_or(-1),
        source_unit: get_i64(raw, "sourceUnit").unwrap_or(-1),
    }))
}

fn convert_contract_definition(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let documentation = convert_documentation(raw, "", ctx)?;
    let base_contracts = convert_children(raw, "baseContracts", "", ctx)?;
    let mut children = convert_children(raw, "nodes", "", ctx)?;
    // Prepend baseContracts (InheritanceSpecifier nodes) before the regular nodes
    let mut all_children = base_contracts;
    all_children.append(&mut children);
    let children = all_children;

    let kind_str = get_opt_str(raw, "contractKind").unwrap_or_else(|| "contract".to_string());
    let kind = match kind_str.as_str() {
        "library" => ContractKind::Library,
        "interface" => ContractKind::Interface,
        _ => ContractKind::Contract,
    };

    Ok(ASTNode::ContractDefinition(ContractDefinition {
        base: NodeBase::new(id, src, Some(raw.clone())),
        name: get_opt_str(raw, "name").unwrap_or_default(),
        name_location: get_opt_str(raw, "nameLocation"),
        scope: get_i64(raw, "scope").unwrap_or(-1),
        kind,
        is_abstract: get_bool(raw, "abstract"),
        fully_implemented: get_bool(raw, "fullyImplemented"),
        linearized_base_contracts: get_node_id_array(raw, "linearizedBaseContracts"),
        used_errors: get_node_id_array(raw, "usedErrors"),
        used_events: get_node_id_array(raw, "usedEvents"),
        documentation,
        base_slot_expression: convert_opt_child(raw, "baseSlotExpression", "", ctx)?,
        dangling_documentation: None,
        children,
    }))
}

fn convert_function_definition(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let documentation = convert_documentation(raw, "", ctx)?;
    let parameters = convert_child(raw, "parameters", "", ctx)?;
    let return_parameters = convert_child(raw, "returnParameters", "", ctx)?;
    let modifiers = convert_children(raw, "modifiers", "", ctx)?;
    let override_specifier = convert_opt_child(raw, "overrides", "", ctx)?;
    let body = convert_opt_child(raw, "body", "", ctx)?;

    let kind_str = get_opt_str(raw, "kind").unwrap_or_else(|| "function".to_string());
    let kind = match kind_str.as_str() {
        "constructor" => FunctionKind::Constructor,
        "receive" => FunctionKind::Receive,
        "fallback" => FunctionKind::Fallback,
        "freeFunction" => FunctionKind::Free,
        _ => FunctionKind::Function,
    };

    let vis_str = get_opt_str(raw, "visibility").unwrap_or_else(|| "public".to_string());
    let visibility = match vis_str.as_str() {
        "external" => FunctionVisibility::External,
        "internal" => FunctionVisibility::Internal,
        "private" => FunctionVisibility::Private,
        _ => FunctionVisibility::Public,
    };

    let mut_str = get_opt_str(raw, "stateMutability").unwrap_or_else(|| "nonpayable".to_string());
    let state_mutability = match mut_str.as_str() {
        "pure" => FunctionStateMutability::Pure,
        "view" => FunctionStateMutability::View,
        "constant" => FunctionStateMutability::Constant,
        "payable" => FunctionStateMutability::Payable,
        _ => FunctionStateMutability::NonPayable,
    };

    Ok(ASTNode::FunctionDefinition(FunctionDefinition {
        base: NodeBase::new(id, src, Some(raw.clone())),
        name: get_opt_str(raw, "name").unwrap_or_default(),
        name_location: get_opt_str(raw, "nameLocation"),
        scope: get_i64(raw, "scope").unwrap_or(-1),
        kind,
        is_virtual: get_bool(raw, "virtual"),
        visibility,
        state_mutability,
        is_constructor: kind == FunctionKind::Constructor,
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

fn convert_variable_declaration(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let documentation = convert_documentation(raw, "", ctx)?;
    let type_name = convert_opt_child(raw, "typeName", "", ctx)?;
    let override_specifier = convert_opt_child(raw, "overrides", "", ctx)?;
    let value = convert_opt_child(raw, "value", "", ctx)?;
    let (type_string, type_identifier) = get_type_descriptions(raw);

    let loc_str = get_opt_str(raw, "storageLocation").unwrap_or_else(|| "default".to_string());
    let storage_location = match loc_str.as_str() {
        "storage" => DataLocation::Storage,
        "memory" => DataLocation::Memory,
        "calldata" => DataLocation::CallData,
        "transient" => DataLocation::Transient,
        _ => DataLocation::Default,
    };

    let vis_str = get_opt_str(raw, "visibility").unwrap_or_else(|| "internal".to_string());
    let visibility = match vis_str.as_str() {
        "public" => StateVariableVisibility::Public,
        "private" => StateVariableVisibility::Private,
        "default" => StateVariableVisibility::Default,
        _ => StateVariableVisibility::Internal,
    };

    let mut_str = get_opt_str(raw, "mutability").unwrap_or_else(|| "mutable".to_string());
    let mutability = match mut_str.as_str() {
        "immutable" => Mutability::Immutable,
        "constant" => Mutability::Constant,
        _ => Mutability::Mutable,
    };

    Ok(ASTNode::VariableDeclaration(VariableDeclaration {
        base: NodeBase::new(id, src, Some(raw.clone())),
        constant: get_bool(raw, "constant"),
        indexed: get_bool(raw, "indexed"),
        name: get_opt_str(raw, "name").unwrap_or_default(),
        name_location: get_opt_str(raw, "nameLocation"),
        scope: get_i64(raw, "scope").unwrap_or(-1),
        state_variable: get_bool(raw, "stateVariable"),
        storage_location,
        visibility,
        mutability,
        type_string,
        type_identifier,
        type_name,
        override_specifier,
        value,
        documentation,
        function_selector: get_opt_str(raw, "functionSelector"),
    }))
}

fn convert_modifier_definition(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let documentation = convert_documentation(raw, "", ctx)?;
    let parameters = convert_child(raw, "parameters", "", ctx)?;
    let override_specifier = convert_opt_child(raw, "overrides", "", ctx)?;
    let body = convert_opt_child(raw, "body", "", ctx)?;

    Ok(ASTNode::ModifierDefinition(ModifierDefinition {
        base: NodeBase::new(id, src, Some(raw.clone())),
        name: get_opt_str(raw, "name").unwrap_or_default(),
        name_location: get_opt_str(raw, "nameLocation"),
        is_virtual: get_bool(raw, "virtual"),
        visibility: get_opt_str(raw, "visibility").unwrap_or_else(|| "internal".to_string()),
        parameters,
        override_specifier,
        body,
        documentation,
    }))
}

fn convert_struct_definition(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let documentation = convert_documentation(raw, "", ctx)?;
    let members = convert_children(raw, "members", "", ctx)?;

    Ok(ASTNode::StructDefinition(StructDefinition {
        base: NodeBase::new(id, src, Some(raw.clone())),
        name: get_opt_str(raw, "name").unwrap_or_default(),
        name_location: get_opt_str(raw, "nameLocation"),
        scope: get_i64(raw, "scope").unwrap_or(-1),
        visibility: get_opt_str(raw, "visibility").unwrap_or_else(|| "public".to_string()),
        members,
        documentation,
        canonical_name: get_opt_str(raw, "canonicalName"),
        dangling_documentation: None,
    }))
}

fn convert_enum_definition(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let documentation = convert_documentation(raw, "", ctx)?;
    let members = convert_children(raw, "members", "", ctx)?;

    Ok(ASTNode::EnumDefinition(EnumDefinition {
        base: NodeBase::new(id, src, Some(raw.clone())),
        name: get_opt_str(raw, "name").unwrap_or_default(),
        name_location: get_opt_str(raw, "nameLocation"),
        members,
        documentation,
        canonical_name: get_opt_str(raw, "canonicalName"),
        dangling_documentation: None,
    }))
}

fn convert_enum_value(raw: &Value, id: NodeId, src: String) -> Result<ASTNode, ReaderError> {
    Ok(ASTNode::EnumValue(EnumValue {
        base: NodeBase::new(id, src, Some(raw.clone())),
        name: get_opt_str(raw, "name").unwrap_or_default(),
        name_location: get_opt_str(raw, "nameLocation"),
    }))
}

fn convert_error_definition(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let documentation = convert_documentation(raw, "", ctx)?;
    let parameters = convert_child(raw, "parameters", "", ctx)?;

    Ok(ASTNode::ErrorDefinition(ErrorDefinition {
        base: NodeBase::new(id, src, Some(raw.clone())),
        name: get_opt_str(raw, "name").unwrap_or_default(),
        name_location: get_opt_str(raw, "nameLocation"),
        parameters,
        documentation,
        error_selector: get_opt_str(raw, "errorSelector"),
        signature: None,
        selector: None,
    }))
}

fn convert_event_definition(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let documentation = convert_documentation(raw, "", ctx)?;
    let parameters = convert_child(raw, "parameters", "", ctx)?;

    Ok(ASTNode::EventDefinition(EventDefinition {
        base: NodeBase::new(id, src, Some(raw.clone())),
        anonymous: get_bool(raw, "anonymous"),
        name: get_opt_str(raw, "name").unwrap_or_default(),
        name_location: get_opt_str(raw, "nameLocation"),
        parameters,
        documentation,
        event_selector: get_opt_str(raw, "eventSelector"),
        signature: None,
        topic: None,
    }))
}

fn convert_user_defined_value_type_definition(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let underlying_type = convert_child(raw, "underlyingType", "", ctx)?;

    Ok(ASTNode::UserDefinedValueTypeDefinition(
        UserDefinedValueTypeDefinition {
            base: NodeBase::new(id, src, Some(raw.clone())),
            name: get_opt_str(raw, "name").unwrap_or_default(),
            name_location: get_opt_str(raw, "nameLocation"),
            underlying_type,
            canonical_name: get_opt_str(raw, "canonicalName"),
        },
    ))
}

fn convert_inheritance_specifier(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let base_type = convert_child(raw, "baseName", "", ctx)?;
    let arguments = convert_children(raw, "arguments", "", ctx)?;

    Ok(ASTNode::InheritanceSpecifier(InheritanceSpecifier {
        base: NodeBase::new(id, src, Some(raw.clone())),
        base_type,
        arguments,
    }))
}

fn convert_modifier_invocation(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let modifier_name = convert_child(raw, "modifierName", "", ctx)?;
    let arguments = convert_children(raw, "arguments", "", ctx)?;

    let kind = get_opt_str(raw, "kind").and_then(|k| match k.as_str() {
        "modifierInvocation" => Some(ModifierInvocationKind::ModifierInvocation),
        "baseConstructorSpecifier" => Some(ModifierInvocationKind::BaseConstructorSpecifier),
        _ => None,
    });

    Ok(ASTNode::ModifierInvocation(ModifierInvocation {
        base: NodeBase::new(id, src, Some(raw.clone())),
        modifier_name,
        arguments,
        kind,
    }))
}

fn convert_override_specifier(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let overrides = convert_children(raw, "overrides", "", ctx)?;

    Ok(ASTNode::OverrideSpecifier(OverrideSpecifier {
        base: NodeBase::new(id, src, Some(raw.clone())),
        overrides,
    }))
}

fn convert_parameter_list(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let parameters = convert_children(raw, "parameters", "", ctx)?;

    Ok(ASTNode::ParameterList(ParameterList {
        base: NodeBase::new(id, src, Some(raw.clone())),
        parameters,
    }))
}

fn convert_structured_documentation(
    raw: &Value,
    id: NodeId,
    src: String,
) -> Result<ASTNode, ReaderError> {
    Ok(ASTNode::StructuredDocumentation(
        StructuredDocumentationNode {
            base: NodeBase::new(id, src, Some(raw.clone())),
            text: get_opt_str(raw, "text").unwrap_or_default(),
        },
    ))
}

fn convert_using_for_directive(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let library_name = convert_opt_child(raw, "libraryName", "", ctx)?;
    let type_name = convert_opt_child(raw, "typeName", "", ctx)?;

    let function_list = if let Some(fl) = raw.get("functionList").and_then(|v| v.as_array()) {
        let mut entries = Vec::new();
        for entry in fl {
            if let Some(func) = entry.get("function") {
                let func_id = convert_modern_node(func, "", ctx)?;
                entries.push(UsingForFunctionEntry::Plain(func_id));
            } else if let Some(op_entry) = entry.get("operator") {
                if let Some(def) = entry.get("definition") {
                    let def_id = convert_modern_node(def, "", ctx)?;
                    entries.push(UsingForFunctionEntry::Operator(UsingCustomizedOperator {
                        definition: def_id,
                        operator: op_entry.as_str().unwrap_or("").to_string(),
                    }));
                }
            }
        }
        Some(entries)
    } else {
        None
    };

    Ok(ASTNode::UsingForDirective(UsingForDirective {
        base: NodeBase::new(id, src, Some(raw.clone())),
        is_global: get_bool(raw, "global"),
        library_name,
        function_list,
        type_name,
    }))
}

fn convert_identifier_path(
    raw: &Value,
    id: NodeId,
    src: String,
) -> Result<ASTNode, ReaderError> {
    Ok(ASTNode::IdentifierPath(IdentifierPath {
        base: NodeBase::new(id, src, Some(raw.clone())),
        name: get_opt_str(raw, "name").unwrap_or_default(),
        referenced_declaration: get_i64(raw, "referencedDeclaration").unwrap_or(-1),
    }))
}

// ─── Expression Converters ───────────────────────────────────────────────────

fn convert_identifier(raw: &Value, id: NodeId, src: String) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);

    Ok(ASTNode::Identifier(Identifier {
        base: NodeBase::new(id, src, Some(raw.clone())),
        expr: ExpressionBase {
            type_string,
            type_identifier,
        },
        name: get_opt_str(raw, "name").unwrap_or_default(),
        referenced_declaration: get_i64(raw, "referencedDeclaration").unwrap_or(-1),
        overloaded_declarations: get_node_id_array(raw, "overloadedDeclarations"),
    }))
}

fn convert_literal(raw: &Value, id: NodeId, src: String) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);

    let kind_str = get_opt_str(raw, "kind").unwrap_or_else(|| "number".to_string());
    let kind = match kind_str.as_str() {
        "bool" => LiteralKind::Bool,
        "string" => LiteralKind::String,
        "hexString" => LiteralKind::HexString,
        "unicodeString" => LiteralKind::UnicodeString,
        _ => LiteralKind::Number,
    };

    let subdenomination = get_opt_str(raw, "subdenomination").and_then(|s| match s.as_str() {
        "wei" => Some(Subdenomination::Ether(EtherUnit::Wei)),
        "gwei" => Some(Subdenomination::Ether(EtherUnit::GWei)),
        "szabo" => Some(Subdenomination::Ether(EtherUnit::Szabo)),
        "finney" => Some(Subdenomination::Ether(EtherUnit::Finney)),
        "ether" => Some(Subdenomination::Ether(EtherUnit::Ether)),
        "seconds" => Some(Subdenomination::Time(TimeUnit::Seconds)),
        "minutes" => Some(Subdenomination::Time(TimeUnit::Minutes)),
        "hours" => Some(Subdenomination::Time(TimeUnit::Hours)),
        "days" => Some(Subdenomination::Time(TimeUnit::Days)),
        "weeks" => Some(Subdenomination::Time(TimeUnit::Weeks)),
        "years" => Some(Subdenomination::Time(TimeUnit::Years)),
        _ => None,
    });

    let mut lit = Literal {
        base: NodeBase::new(id, src, Some(raw.clone())),
        expr: ExpressionBase {
            type_string,
            type_identifier,
        },
        kind,
        hex_value: get_opt_str(raw, "hexValue").unwrap_or_default(),
        value: get_opt_str(raw, "value"),
        subdenomination,
        computed_value: None,
    };

    // Compute the actual Rust value from the raw literal data
    lit.computed_value = eval_literal(&lit);

    Ok(ASTNode::Literal(lit))
}

fn convert_binary_operation(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);
    let left = convert_child(raw, "leftExpression", "", ctx)?;
    let right = convert_child(raw, "rightExpression", "", ctx)?;

    Ok(ASTNode::BinaryOperation(BinaryOperation {
        base: NodeBase::new(id, src, Some(raw.clone())),
        expr: ExpressionBase {
            type_string,
            type_identifier,
        },
        operator: get_opt_str(raw, "operator").unwrap_or_default(),
        left_expression: left,
        right_expression: right,
        user_function: get_opt_i64(raw, "function"),
    }))
}

fn convert_unary_operation(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);
    let sub = convert_child(raw, "subExpression", "", ctx)?;

    Ok(ASTNode::UnaryOperation(UnaryOperation {
        base: NodeBase::new(id, src, Some(raw.clone())),
        expr: ExpressionBase {
            type_string,
            type_identifier,
        },
        prefix: get_bool(raw, "prefix"),
        operator: get_opt_str(raw, "operator").unwrap_or_default(),
        sub_expression: sub,
        user_function: get_opt_i64(raw, "function"),
    }))
}

fn convert_assignment(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);
    let lhs = convert_child(raw, "leftHandSide", "", ctx)?;
    let rhs = convert_child(raw, "rightHandSide", "", ctx)?;

    Ok(ASTNode::Assignment(Assignment {
        base: NodeBase::new(id, src, Some(raw.clone())),
        expr: ExpressionBase {
            type_string,
            type_identifier,
        },
        operator: get_opt_str(raw, "operator").unwrap_or_else(|| "=".to_string()),
        left_hand_side: lhs,
        right_hand_side: rhs,
    }))
}

fn convert_conditional(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);
    let cond = convert_child(raw, "condition", "", ctx)?;
    let true_expr = convert_child(raw, "trueExpression", "", ctx)?;
    let false_expr = convert_child(raw, "falseExpression", "", ctx)?;

    Ok(ASTNode::Conditional(Conditional {
        base: NodeBase::new(id, src, Some(raw.clone())),
        expr: ExpressionBase {
            type_string,
            type_identifier,
        },
        condition: cond,
        true_expression: true_expr,
        false_expression: false_expr,
    }))
}

fn convert_function_call(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);
    let expression = convert_child(raw, "expression", "", ctx)?;
    let arguments = convert_children(raw, "arguments", "", ctx)?;

    let kind_str = get_opt_str(raw, "kind").unwrap_or_else(|| "functionCall".to_string());
    let kind = match kind_str.as_str() {
        "typeConversion" => FunctionCallKind::TypeConversion,
        "structConstructorCall" => FunctionCallKind::StructConstructorCall,
        _ => FunctionCallKind::FunctionCall,
    };

    let names = raw
        .get("names")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();

    Ok(ASTNode::FunctionCall(FunctionCall {
        base: NodeBase::new(id, src, Some(raw.clone())),
        expr: ExpressionBase {
            type_string,
            type_identifier,
        },
        kind,
        expression,
        arguments,
        names,
    }))
}

fn convert_function_call_options(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);
    let expression = convert_child(raw, "expression", "", ctx)?;

    let mut options = IndexMap::new();
    let names: Vec<String> = raw
        .get("names")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    let option_nodes = convert_children(raw, "options", "", ctx)?;
    for (name, opt_id) in names.into_iter().zip(option_nodes) {
        options.insert(name, opt_id);
    }

    Ok(ASTNode::FunctionCallOptions(FunctionCallOptions {
        base: NodeBase::new(id, src, Some(raw.clone())),
        expr: ExpressionBase {
            type_string,
            type_identifier,
        },
        expression,
        options,
    }))
}

fn convert_member_access(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);
    let expression = convert_child(raw, "expression", "", ctx)?;

    Ok(ASTNode::MemberAccess(MemberAccess {
        base: NodeBase::new(id, src, Some(raw.clone())),
        expr: ExpressionBase {
            type_string,
            type_identifier,
        },
        member_name: get_opt_str(raw, "memberName").unwrap_or_default(),
        expression,
        referenced_declaration: get_i64(raw, "referencedDeclaration").unwrap_or(-1),
    }))
}

fn convert_index_access(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);
    let base_expression = convert_child(raw, "baseExpression", "", ctx)?;
    let index_expression = convert_opt_child(raw, "indexExpression", "", ctx)?;

    Ok(ASTNode::IndexAccess(IndexAccess {
        base: NodeBase::new(id, src, Some(raw.clone())),
        expr: ExpressionBase {
            type_string,
            type_identifier,
        },
        base_expression,
        index_expression,
    }))
}

fn convert_index_range_access(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);
    let base_expression = convert_child(raw, "baseExpression", "", ctx)?;
    let start_expression = convert_opt_child(raw, "startExpression", "", ctx)?;
    let end_expression = convert_opt_child(raw, "endExpression", "", ctx)?;

    Ok(ASTNode::IndexRangeAccess(IndexRangeAccess {
        base: NodeBase::new(id, src, Some(raw.clone())),
        expr: ExpressionBase {
            type_string,
            type_identifier,
        },
        base_expression,
        start_expression,
        end_expression,
    }))
}

fn convert_new_expression(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);
    let type_name = convert_child(raw, "typeName", "", ctx)?;

    Ok(ASTNode::NewExpression(NewExpression {
        base: NodeBase::new(id, src, Some(raw.clone())),
        expr: ExpressionBase {
            type_string,
            type_identifier,
        },
        type_name,
    }))
}

fn convert_tuple_expression(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);

    let components = if let Some(arr) = raw.get("components").and_then(|v| v.as_array()) {
        let mut result = Vec::new();
        for comp in arr {
            if comp.is_null() {
                result.push(None);
            } else {
                let comp_id = convert_modern_node(comp, "", ctx)?;
                result.push(Some(comp_id));
            }
        }
        result
    } else {
        vec![]
    };

    Ok(ASTNode::TupleExpression(TupleExpression {
        base: NodeBase::new(id, src, Some(raw.clone())),
        expr: ExpressionBase {
            type_string,
            type_identifier,
        },
        is_inline_array: get_bool(raw, "isInlineArray"),
        components,
    }))
}

fn convert_elementary_type_name_expression(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);

    let type_name_val = raw.get("typeName");
    let type_name = match type_name_val {
        Some(v) if v.is_string() => {
            ElementaryTypeNameOrString::String(v.as_str().unwrap().to_string())
        }
        Some(v) if v.is_object() => {
            let tn_id = convert_modern_node(v, "", ctx)?;
            ElementaryTypeNameOrString::Node(tn_id)
        }
        _ => ElementaryTypeNameOrString::String(String::new()),
    };

    Ok(ASTNode::ElementaryTypeNameExpression(
        ElementaryTypeNameExpression {
            base: NodeBase::new(id, src, Some(raw.clone())),
            expr: ExpressionBase {
                type_string,
                type_identifier,
            },
            type_name,
        },
    ))
}

// ─── Statement Converters ────────────────────────────────────────────────────

fn convert_block(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let statements = convert_children(raw, "statements", "", ctx)?;

    Ok(ASTNode::Block(Block {
        base: NodeBase::new(id, src, Some(raw.clone())),
        documentation: None,
        dangling_documentation: None,
        statements,
    }))
}

fn convert_expression_statement(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let expression = convert_child(raw, "expression", "", ctx)?;

    Ok(ASTNode::ExpressionStatement(ExpressionStatement {
        base: NodeBase::new(id, src, Some(raw.clone())),
        documentation: None,
        expression,
    }))
}

fn convert_if_statement(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let condition = convert_child(raw, "condition", "", ctx)?;
    let true_body = convert_child(raw, "trueBody", "", ctx)?;
    let false_body = convert_opt_child(raw, "falseBody", "", ctx)?;

    Ok(ASTNode::IfStatement(IfStatement {
        base: NodeBase::new(id, src, Some(raw.clone())),
        documentation: None,
        condition,
        true_body,
        false_body,
    }))
}

fn convert_while_statement(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let condition = convert_child(raw, "condition", "", ctx)?;
    let body = convert_child(raw, "body", "", ctx)?;

    Ok(ASTNode::WhileStatement(WhileStatement {
        base: NodeBase::new(id, src, Some(raw.clone())),
        documentation: None,
        condition,
        body,
    }))
}

fn convert_do_while_statement(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let condition = convert_child(raw, "condition", "", ctx)?;
    let body = convert_child(raw, "body", "", ctx)?;

    Ok(ASTNode::DoWhileStatement(DoWhileStatement {
        base: NodeBase::new(id, src, Some(raw.clone())),
        documentation: None,
        condition,
        body,
    }))
}

fn convert_for_statement(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let init = convert_opt_child(raw, "initializationExpression", "", ctx)?;
    let condition = convert_opt_child(raw, "condition", "", ctx)?;
    let loop_expr = convert_opt_child(raw, "loopExpression", "", ctx)?;
    let body = convert_child(raw, "body", "", ctx)?;

    Ok(ASTNode::ForStatement(ForStatement {
        base: NodeBase::new(id, src, Some(raw.clone())),
        documentation: None,
        initialization_expression: init,
        condition,
        loop_expression: loop_expr,
        body,
    }))
}

fn convert_return(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let expression = convert_opt_child(raw, "expression", "", ctx)?;

    Ok(ASTNode::Return(Return {
        base: NodeBase::new(id, src, Some(raw.clone())),
        documentation: None,
        function_return_parameters: get_i64(raw, "functionReturnParameters").unwrap_or(-1),
        expression,
    }))
}

fn convert_emit_statement(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let event_call = convert_child(raw, "eventCall", "", ctx)?;

    Ok(ASTNode::EmitStatement(EmitStatement {
        base: NodeBase::new(id, src, Some(raw.clone())),
        documentation: None,
        event_call,
    }))
}

fn convert_revert_statement(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let error_call = convert_child(raw, "errorCall", "", ctx)?;

    Ok(ASTNode::RevertStatement(RevertStatement {
        base: NodeBase::new(id, src, Some(raw.clone())),
        documentation: None,
        error_call,
    }))
}

fn convert_try_statement(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let external_call = convert_child(raw, "externalCall", "", ctx)?;
    let clauses = convert_children(raw, "clauses", "", ctx)?;

    Ok(ASTNode::TryStatement(TryStatement {
        base: NodeBase::new(id, src, Some(raw.clone())),
        documentation: None,
        external_call,
        clauses,
    }))
}

fn convert_try_catch_clause(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let parameters = convert_opt_child(raw, "parameters", "", ctx)?;
    let block = convert_child(raw, "block", "", ctx)?;

    Ok(ASTNode::TryCatchClause(TryCatchClause {
        base: NodeBase::new(id, src, Some(raw.clone())),
        documentation: None,
        error_name: get_opt_str(raw, "errorName").unwrap_or_default(),
        parameters,
        block,
    }))
}

fn convert_variable_declaration_statement(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let declarations = if let Some(arr) = raw.get("declarations").and_then(|v| v.as_array()) {
        let mut result = Vec::new();
        for decl in arr {
            if decl.is_null() {
                result.push(None);
            } else {
                let decl_id = convert_modern_node(decl, "", ctx)?;
                result.push(Some(decl_id));
            }
        }
        result
    } else {
        vec![]
    };

    let initial_value = convert_opt_child(raw, "initialValue", "", ctx)?;

    let assignments = raw
        .get("assignments")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().map(|v| v.as_i64()).collect())
        .unwrap_or_default();

    Ok(ASTNode::VariableDeclarationStatement(
        VariableDeclarationStatement {
            base: NodeBase::new(id, src, Some(raw.clone())),
            documentation: None,
            assignments,
            declarations,
            initial_value,
        },
    ))
}

fn convert_inline_assembly(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    // Convert Yul body as first-class nodes (improvement over TS version)
    let yul_body = if let Some(ast) = raw.get("AST") {
        if !ast.is_null() {
            Some(convert_modern_node(ast, "", ctx)?)
        } else {
            None
        }
    } else {
        None
    };

    let flags = raw
        .get("flags")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect()
        });

    Ok(ASTNode::InlineAssembly(InlineAssembly {
        base: NodeBase::new(id, src, Some(raw.clone())),
        documentation: None,
        external_references: raw
            .get("externalReferences")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default(),
        operations: get_opt_str(raw, "operations"),
        yul_body,
        flags,
        evm_version: get_opt_str(raw, "evmVersion"),
    }))
}

fn convert_unchecked_block(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let statements = convert_children(raw, "statements", "", ctx)?;

    Ok(ASTNode::UncheckedBlock(UncheckedBlock {
        base: NodeBase::new(id, src, Some(raw.clone())),
        documentation: None,
        dangling_documentation: None,
        statements,
    }))
}

// ─── Type Name Converters ────────────────────────────────────────────────────

fn convert_elementary_type_name(
    raw: &Value,
    id: NodeId,
    src: String,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);

    let sm = get_opt_str(raw, "stateMutability").unwrap_or_else(|| "nonpayable".to_string());
    let state_mutability = if sm == "payable" {
        AddressPayability::Payable
    } else {
        AddressPayability::NonPayable
    };

    Ok(ASTNode::ElementaryTypeName(ElementaryTypeName {
        base: NodeBase::new(id, src, Some(raw.clone())),
        type_base: TypeNameBase {
            type_string,
            type_identifier,
        },
        name: get_opt_str(raw, "name").unwrap_or_default(),
        state_mutability,
    }))
}

fn convert_array_type_name(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);
    let base_type = convert_child(raw, "baseType", "", ctx)?;
    let length = convert_opt_child(raw, "length", "", ctx)?;

    Ok(ASTNode::ArrayTypeName(ArrayTypeName {
        base: NodeBase::new(id, src, Some(raw.clone())),
        type_base: TypeNameBase {
            type_string,
            type_identifier,
        },
        base_type,
        length,
    }))
}

fn convert_function_type_name(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);
    let parameter_types = convert_child(raw, "parameterTypes", "", ctx)?;
    let return_parameter_types = convert_child(raw, "returnParameterTypes", "", ctx)?;

    let vis_str = get_opt_str(raw, "visibility").unwrap_or_else(|| "internal".to_string());
    let visibility = match vis_str.as_str() {
        "external" => FunctionVisibility::External,
        "public" => FunctionVisibility::Public,
        "private" => FunctionVisibility::Private,
        _ => FunctionVisibility::Internal,
    };

    let mut_str = get_opt_str(raw, "stateMutability").unwrap_or_else(|| "nonpayable".to_string());
    let state_mutability = match mut_str.as_str() {
        "pure" => FunctionStateMutability::Pure,
        "view" => FunctionStateMutability::View,
        "payable" => FunctionStateMutability::Payable,
        _ => FunctionStateMutability::NonPayable,
    };

    Ok(ASTNode::FunctionTypeName(FunctionTypeName {
        base: NodeBase::new(id, src, Some(raw.clone())),
        type_base: TypeNameBase {
            type_string,
            type_identifier,
        },
        visibility,
        state_mutability,
        parameter_types,
        return_parameter_types,
    }))
}

fn convert_mapping(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);
    let key_type = convert_child(raw, "keyType", "", ctx)?;
    let value_type = convert_child(raw, "valueType", "", ctx)?;

    Ok(ASTNode::Mapping(Mapping {
        base: NodeBase::new(id, src, Some(raw.clone())),
        type_base: TypeNameBase {
            type_string,
            type_identifier,
        },
        key_type,
        value_type,
    }))
}

fn convert_user_defined_type_name(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let (type_string, type_identifier) = get_type_descriptions(raw);
    let path = convert_opt_child(raw, "pathNode", "", ctx)?;

    Ok(ASTNode::UserDefinedTypeName(UserDefinedTypeName {
        base: NodeBase::new(id, src, Some(raw.clone())),
        type_base: TypeNameBase {
            type_string,
            type_identifier,
        },
        name: get_opt_str(raw, "name"),
        referenced_declaration: get_i64(raw, "referencedDeclaration").unwrap_or(-1),
        path,
    }))
}

// ─── Yul Node Converters (first-class) ──────────────────────────────────────

fn convert_yul_block(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let statements = convert_children(raw, "statements", "", ctx)?;

    Ok(ASTNode::YulBlock(YulBlock {
        base: NodeBase::new(id, src, Some(raw.clone())),
        statements,
    }))
}

fn convert_yul_literal(raw: &Value, id: NodeId, src: String) -> Result<ASTNode, ReaderError> {
    Ok(ASTNode::YulLiteral(YulLiteral {
        base: NodeBase::new(id, src, Some(raw.clone())),
        kind: get_opt_str(raw, "kind").unwrap_or_else(|| "number".to_string()),
        value: get_opt_str(raw, "value"),
        hex_value: get_opt_str(raw, "hexValue"),
        yul_type: get_opt_str(raw, "type"),
    }))
}

fn convert_yul_identifier(raw: &Value, id: NodeId, src: String) -> Result<ASTNode, ReaderError> {
    Ok(ASTNode::YulIdentifier(YulIdentifier {
        base: NodeBase::new(id, src, Some(raw.clone())),
        name: get_opt_str(raw, "name").unwrap_or_default(),
    }))
}

fn convert_yul_typed_name(raw: &Value, id: NodeId, src: String) -> Result<ASTNode, ReaderError> {
    Ok(ASTNode::YulTypedName(YulTypedName {
        base: NodeBase::new(id, src, Some(raw.clone())),
        name: get_opt_str(raw, "name").unwrap_or_default(),
        yul_type: get_opt_str(raw, "type"),
    }))
}

fn convert_yul_function_call(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let function_name = convert_child(raw, "functionName", "", ctx)?;
    let arguments = convert_children(raw, "arguments", "", ctx)?;

    Ok(ASTNode::YulFunctionCall(YulFunctionCall {
        base: NodeBase::new(id, src, Some(raw.clone())),
        function_name,
        arguments,
    }))
}

fn convert_yul_variable_declaration(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let variables = convert_children(raw, "variables", "", ctx)?;
    let value = convert_opt_child(raw, "value", "", ctx)?;

    Ok(ASTNode::YulVariableDeclaration(YulVariableDeclaration {
        base: NodeBase::new(id, src, Some(raw.clone())),
        variables,
        value,
    }))
}

fn convert_yul_expression_statement(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let expression = convert_child(raw, "expression", "", ctx)?;

    Ok(ASTNode::YulExpressionStatement(YulExpressionStatement {
        base: NodeBase::new(id, src, Some(raw.clone())),
        expression,
    }))
}

fn convert_yul_assignment(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let variable_names = convert_children(raw, "variableNames", "", ctx)?;
    let value = convert_child(raw, "value", "", ctx)?;

    Ok(ASTNode::YulAssignment(YulAssignment {
        base: NodeBase::new(id, src, Some(raw.clone())),
        variable_names,
        value,
    }))
}

fn convert_yul_if(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let condition = convert_child(raw, "condition", "", ctx)?;
    let body = convert_child(raw, "body", "", ctx)?;

    Ok(ASTNode::YulIf(YulIf {
        base: NodeBase::new(id, src, Some(raw.clone())),
        condition,
        body,
    }))
}

fn convert_yul_case(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let value = match raw.get("value") {
        Some(v) if v.is_string() && v.as_str() == Some("default") => YulCaseValue::Default,
        Some(v) if v.is_object() => {
            let val_id = convert_modern_node(v, "", ctx)?;
            YulCaseValue::Node(val_id)
        }
        _ => YulCaseValue::Default,
    };
    let body = convert_child(raw, "body", "", ctx)?;

    Ok(ASTNode::YulCase(YulCase {
        base: NodeBase::new(id, src, Some(raw.clone())),
        value,
        body,
    }))
}

fn convert_yul_switch(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let expression = convert_child(raw, "expression", "", ctx)?;
    let cases = convert_children(raw, "cases", "", ctx)?;

    Ok(ASTNode::YulSwitch(YulSwitch {
        base: NodeBase::new(id, src, Some(raw.clone())),
        expression,
        cases,
    }))
}

fn convert_yul_for_loop(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let pre = convert_child(raw, "pre", "", ctx)?;
    let condition = convert_child(raw, "condition", "", ctx)?;
    let post = convert_child(raw, "post", "", ctx)?;
    let body = convert_child(raw, "body", "", ctx)?;

    Ok(ASTNode::YulForLoop(YulForLoop {
        base: NodeBase::new(id, src, Some(raw.clone())),
        pre,
        condition,
        post,
        body,
    }))
}

fn convert_yul_function_definition(
    raw: &Value,
    id: NodeId,
    src: String,
    ctx: &mut ASTContext,
) -> Result<ASTNode, ReaderError> {
    let parameters = convert_children(raw, "parameters", "", ctx)?;
    let return_variables = convert_children(raw, "returnVariables", "", ctx)?;
    let body = convert_child(raw, "body", "", ctx)?;

    Ok(ASTNode::YulFunctionDefinition(YulFunctionDefinition {
        base: NodeBase::new(id, src, Some(raw.clone())),
        name: get_opt_str(raw, "name").unwrap_or_default(),
        parameters,
        return_variables,
        body,
    }))
}
