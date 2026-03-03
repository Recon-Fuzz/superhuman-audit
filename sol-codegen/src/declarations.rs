use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use solc_ast_rs::ContractKind;
use solc_ast_rs::FunctionKind;
use solc_ast_rs::FunctionStateMutability;
use solc_ast_rs::ModifierInvocationKind;
use solc_ast_rs::ast::nodes::*;
use solc_ast_rs::ast::node_id::NodeId;

use crate::codegen::CodegenCtx;
use crate::names;
use crate::type_mapping;

/// Generate Rust struct + impl for a ContractDefinition.
pub fn codegen_contract(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let contract = match ctx.ast.locate(node_id) {
        Some(ASTNode::ContractDefinition(c)) => c.clone(),
        _ => return TokenStream::new(),
    };

    // Libraries generate a module with free functions
    if contract.kind == ContractKind::Library {
        return codegen_library(ctx, node_id, &contract);
    }

    // Interfaces generate struct + impl with stub functions
    if contract.kind == ContractKind::Interface {
        return codegen_interface(ctx, node_id, &contract);
    }

    // If contract has base contracts (inheritance), delegate to inheritance-aware codegen
    if contract.linearized_base_contracts.len() > 1 {
        // Enter contract scope with inherited state vars
        ctx.enter_contract_with_inheritance(node_id);
        let result = crate::inheritance::codegen_contract_with_inheritance(ctx, node_id);
        ctx.leave_contract();
        return result;
    }

    // Enter contract scope — populates state_var_ids and using_for_map
    ctx.enter_contract(&contract);

    let struct_name = format_ident!("{}", names::to_rust_struct_name(&contract.name));

    // Collect state variables (skip constants — they become module-level consts)
    let mut fields = Vec::new();
    let mut field_inits = Vec::new();
    let mut constants = Vec::new();
    for &child_id in &contract.children {
        if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(child_id) {
            if var.state_variable {
                if var.constant {
                    // Constant — emit as module-level const fn (no ctx available)
                    if let Some(init_id) = var.value {
                        let const_name = format_ident!("{}", var.name.to_uppercase());
                        ctx.in_constant = true;
                        let init_expr = crate::expressions::codegen_expr(ctx, init_id);
                        ctx.in_constant = false;
                        // Use EngineResult return + unwrap_or to handle casts like address(0xdead)
                        // that may use ? operator internally
                        constants.push(quote! {
                            pub fn #const_name() -> Value {
                                (|| -> EngineResult<Value> { Ok(#init_expr) })().expect("constant evaluation failed")
                            }
                        });
                    }
                } else {
                    let field_name = format_ident!("{}", names::to_rust_field_name(&var.name));
                    let init_val = if let Some(init_id) = var.value {
                        crate::expressions::codegen_expr(ctx, init_id)
                    } else {
                        let type_info = type_mapping::sol_type_to_rust(&var.type_string);
                        type_info.default_value_tokens()
                    };
                    fields.push(quote! { pub #field_name: Value });
                    field_inits.push(quote! { #field_name: #init_val });
                }
            }
        }
    }

    // Add synthetic fields for ERC-7201 namespaces
    for ns in &ctx.namespace_infos {
        let field = format_ident!("{}", ns.field_name);
        // Constructor may be a path like "TokenLib::TokenStorage" or just "CounterStorage"
        let constructor: TokenStream = ns.struct_constructor.parse().unwrap_or_else(|_| {
            let ident = format_ident!("{}", ns.struct_constructor);
            quote! { #ident }
        });
        fields.push(quote! { pub #field: Value });
        field_inits.push(quote! { #field: #constructor() });
    }

    // Collect function implementations
    let mut methods = Vec::new();
    for &child_id in &contract.children {
        match ctx.ast.locate(child_id) {
            Some(ASTNode::FunctionDefinition(_)) => {
                methods.push(codegen_function(ctx, child_id));
            }
            Some(ASTNode::EventDefinition(_)) => {
                methods.push(codegen_event(ctx, child_id));
            }
            Some(ASTNode::ErrorDefinition(_)) => {
                methods.push(codegen_error(ctx, child_id));
            }
            _ => {}
        }
    }

    // Generate struct enums (nested)
    let mut nested_types = Vec::new();
    for &child_id in &contract.children {
        match ctx.ast.locate(child_id) {
            Some(ASTNode::StructDefinition(_)) => {
                nested_types.push(codegen_struct(ctx, child_id));
            }
            Some(ASTNode::EnumDefinition(_)) => {
                nested_types.push(codegen_enum(ctx, child_id));
            }
            _ => {}
        }
    }

    // Dispatch table + getter methods
    let dispatch_table = if ctx.config.emit_dispatch_table {
        let getters = crate::dispatch::codegen_getter_methods(ctx, node_id);
        let dispatch = crate::dispatch::codegen_dispatch_table(ctx, node_id);
        quote! { #getters #dispatch }
    } else {
        proc_macro2::TokenStream::new()
    };

    // Leave contract scope
    ctx.leave_contract();

    // Generate CallHandler impl if dispatch table is enabled (non-abstract contracts)
    let call_handler_impl = if ctx.config.emit_dispatch_table && contract.kind != ContractKind::Interface && contract.kind != ContractKind::Library {
        let is_abstract = contract.is_abstract;
        if !is_abstract {
            quote! {
                impl calls::CallHandler for #struct_name {
                    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }

                    fn handle_call(
                        &mut self,
                        ctx: &mut ExecCtx,
                        kind: calls::CallKind,
                        _value: U256,
                        calldata: &[u8],
                    ) -> EngineResult<calls::CallResult> {
                        match self.dispatch(ctx, calldata) {
                            Ok(return_data) => Ok(calls::CallResult { success: true, return_data }),
                            Err(e) => Err(e),
                        }
                    }

                    fn clone_handler(&self) -> Option<Box<dyn calls::CallHandler>> {
                        Some(Box::new(self.clone()))
                    }

                    fn serialize_storage(&self) -> Option<serde_json::Value> {
                        serde_json::to_value(self).ok()
                    }

                    fn apply_storage_from(&mut self, storage: &serde_json::Value) -> bool {
                        if let serde_json::Value::Object(source) = storage {
                            if let Ok(serde_json::Value::Object(mut my_obj)) = serde_json::to_value(&*self) {
                                for (k, v) in source {
                                    if my_obj.contains_key(k) {
                                        my_obj.insert(k.clone(), v.clone());
                                    }
                                }
                                if let Ok(new_self) = serde_json::from_value(serde_json::Value::Object(my_obj)) {
                                    *self = new_self;
                                    return true;
                                }
                            }
                        }
                        false
                    }
                }
            }
        } else {
            TokenStream::new()
        }
    } else {
        TokenStream::new()
    };

    // Generate typed proxy struct
    let proxy_struct = if ctx.config.emit_dispatch_table && !contract.is_abstract {
        crate::proxy::codegen_proxy(ctx, node_id)
    } else {
        TokenStream::new()
    };

    quote! {
        #(#nested_types)*

        #[derive(Clone, serde::Serialize, serde::Deserialize)]
        pub struct #struct_name {
            #(#fields,)*
        }

        impl #struct_name {
            pub fn new() -> Self {
                Self {
                    #(#field_inits,)*
                }
            }

            #(#constants)*

            #(#methods)*

            #dispatch_table
        }

        #call_handler_impl

        #proxy_struct
    }
}

/// Generate a Rust struct + impl for an Interface.
/// All functions get stub bodies since interfaces have no implementations.
fn codegen_interface(ctx: &mut CodegenCtx, _node_id: NodeId, contract: &ContractDefinition) -> TokenStream {
    ctx.enter_contract(contract);

    let struct_name = format_ident!("{}", names::to_rust_struct_name(&contract.name));

    // Interfaces have no state variables, just functions
    // Detect overloads: functions with the same name get a param count suffix
    let mut fn_name_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for &child_id in &contract.children {
        if let Some(ASTNode::FunctionDefinition(f)) = ctx.ast.locate(child_id) {
            if !f.name.is_empty() {
                *fn_name_counts.entry(f.name.clone()).or_insert(0) += 1;
            }
        }
    }
    let overloaded_names: std::collections::HashSet<String> = fn_name_counts
        .into_iter()
        .filter(|(_, count)| *count > 1)
        .map(|(name, _)| name)
        .collect();
    // Register overloaded names so codegen_function can disambiguate
    for &child_id in &contract.children {
        if let Some(ASTNode::FunctionDefinition(f)) = ctx.ast.locate(child_id) {
            if overloaded_names.contains(&f.name) {
                let param_count = if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(f.parameters) {
                    pl.parameters.len()
                } else { 0 };
                let suffixed = format!("{}_{}", names::to_rust_fn_name(&f.name), param_count);
                ctx.overloaded_fn_names.insert(child_id, suffixed);
            }
        }
    }

    let mut methods = Vec::new();
    for &child_id in &contract.children {
        match ctx.ast.locate(child_id) {
            Some(ASTNode::FunctionDefinition(_)) => {
                methods.push(codegen_function(ctx, child_id));
            }
            Some(ASTNode::EventDefinition(_)) => {
                methods.push(codegen_event(ctx, child_id));
            }
            Some(ASTNode::ErrorDefinition(_)) => {
                methods.push(codegen_error(ctx, child_id));
            }
            _ => {}
        }
    }

    let mut nested_types = Vec::new();
    for &child_id in &contract.children {
        match ctx.ast.locate(child_id) {
            Some(ASTNode::StructDefinition(_)) => {
                nested_types.push(codegen_struct(ctx, child_id));
            }
            Some(ASTNode::EnumDefinition(_)) => {
                nested_types.push(codegen_enum(ctx, child_id));
            }
            _ => {}
        }
    }

    ctx.leave_contract();

    quote! {
        #(#nested_types)*

        #[derive(Clone, serde::Serialize, serde::Deserialize)]
        pub struct #struct_name {}

        impl #struct_name {
            pub fn new() -> Self { Self {} }
            #(#methods)*
        }
    }
}

/// Generate a Rust module for a Library contract.
/// Library functions become free functions in a module.
fn codegen_library(ctx: &mut CodegenCtx, _node_id: NodeId, contract: &ContractDefinition) -> TokenStream {
    ctx.enter_contract(contract);

    // Detect overloaded function names within the library
    ctx.detect_overloads(contract.base.id);

    let mod_name = format_ident!("{}", names::to_rust_struct_name(&contract.name));

    let mut functions = Vec::new();
    let mut constants = Vec::new();

    for &child_id in &contract.children {
        match ctx.ast.locate(child_id) {
            Some(ASTNode::FunctionDefinition(_)) => {
                functions.push(codegen_library_function(ctx, child_id));
            }
            Some(ASTNode::VariableDeclaration(var)) => {
                if var.constant {
                    if let Some(init_id) = var.value {
                        let const_name = format_ident!("{}", var.name.to_uppercase());
                        ctx.in_constant = true;
                        let init_expr = crate::expressions::codegen_expr(ctx, init_id);
                        ctx.in_constant = false;
                        constants.push(quote! {
                            pub fn #const_name() -> Value {
                                (|| -> EngineResult<Value> { Ok(#init_expr) })().expect("constant evaluation failed")
                            }
                        });
                    }
                }
            }
            Some(ASTNode::EventDefinition(_)) => {
                functions.push(codegen_event(ctx, child_id));
            }
            Some(ASTNode::ErrorDefinition(_)) => {
                functions.push(codegen_error(ctx, child_id));
            }
            _ => {}
        }
    }

    // Nested types
    let mut nested_types = Vec::new();
    for &child_id in &contract.children {
        match ctx.ast.locate(child_id) {
            Some(ASTNode::StructDefinition(_)) => {
                nested_types.push(codegen_struct(ctx, child_id));
            }
            Some(ASTNode::EnumDefinition(_)) => {
                nested_types.push(codegen_enum(ctx, child_id));
            }
            _ => {}
        }
    }

    ctx.leave_contract();

    quote! {
        pub mod #mod_name {
            use super::*;

            #(#nested_types)*
            #(#constants)*
            #(#functions)*
        }
    }
}

/// Generate a free function for a file-level (free) function.
/// Identical to library functions — takes `ctx` as first param, no `self`.
pub fn codegen_free_function(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    codegen_library_function(ctx, node_id)
}

/// Generate a free function for a library function.
/// Library functions take `ctx` and optionally a self_val parameter.
fn codegen_library_function(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let func = match ctx.ast.locate(node_id) {
        Some(ASTNode::FunctionDefinition(f)) => f.clone(),
        _ => return TokenStream::new(),
    };

    ctx.enter_function(&func);

    let fn_name = format_ident!("{}", ctx.resolve_fn_name(node_id, &func.name));

    // Parameters — storage-located params get `&mut Value` for pass-by-reference semantics
    let mut params = Vec::new();
    if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(func.parameters) {
        for &param_id in &pl.parameters {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                let param_name = if var.name.is_empty() {
                    format_ident!("_param_{}", param_id as u64)
                } else {
                    format_ident!("{}", names::to_rust_ident(&var.name))
                };
                if var.storage_location == solc_ast_rs::ast::constants::DataLocation::Storage {
                    params.push(quote! { #param_name: &mut Value });
                    ctx.storage_param_ids.insert(param_id);
                } else {
                    params.push(quote! { mut #param_name: Value });
                }
            }
        }
    }

    // Return type
    let has_returns = if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(func.return_parameters) {
        !pl.parameters.is_empty()
    } else {
        false
    };

    let return_type = if has_returns {
        quote! { EngineResult<Value> }
    } else {
        quote! { EngineResult<()> }
    };

    // Body
    let body = if let Some(body_id) = func.body {
        ctx.codegen_node(body_id)
    } else {
        let fn_display = &func.name;
        quote! { return Err(Revert::error(format!("not implemented: {}", #fn_display))); }
    };

    // Named return variables
    let mut ret_var_inits = Vec::new();
    let mut ret_var_names = Vec::new();
    if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(func.return_parameters) {
        for &param_id in &pl.parameters {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                if !var.name.is_empty() {
                    let var_name = format_ident!("{}", names::to_rust_ident(&var.name));
                    let type_info = type_mapping::sol_type_to_rust(&var.type_string);
                    let default_val = type_info.default_value_tokens();
                    ret_var_inits.push(quote! { let mut #var_name = #default_val; });
                    ret_var_names.push(var_name);
                }
            }
        }
    }

    let implicit_return = if !ret_var_names.is_empty() {
        if ret_var_names.len() == 1 {
            let name = &ret_var_names[0];
            quote! { Ok(#name) }
        } else {
            quote! { Ok(Value::Tuple(vec![#(#ret_var_names),*])) }
        }
    } else if !has_returns {
        quote! { Ok(()) }
    } else {
        TokenStream::new()
    };

    // Check if function body contains any InlineAssembly nodes
    let mem_init = if func.body.map_or(false, |b| func_has_assembly(ctx, b)) {
        quote! { let mut __mem = sol_sym_engine::memory::Memory::new(); }
    } else {
        TokenStream::new()
    };

    ctx.leave_function();

    quote! {
        pub fn #fn_name(ctx: &mut ExecCtx, #(#params),*) -> #return_type {
            #mem_init
            #(#ret_var_inits)*
            #body
            #implicit_return
        }
    }
}

/// Generate a Rust function for a FunctionDefinition.
pub fn codegen_function(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let func = match ctx.ast.locate(node_id) {
        Some(ASTNode::FunctionDefinition(f)) => f.clone(),
        _ => return TokenStream::new(),
    };

    // Enter function scope
    ctx.enter_function(&func);

    // Function name (may be mangled for overloads)
    let fn_name = if func.is_constructor {
        format_ident!("__constructor")
    } else if func.name.is_empty() {
        match func.kind {
            FunctionKind::Fallback => format_ident!("__fallback"),
            FunctionKind::Receive => format_ident!("__receive"),
            _ => format_ident!("_unnamed_fn"),
        }
    } else {
        format_ident!("{}", ctx.resolve_fn_name(node_id, &func.name))
    };

    // Parameters — storage-located params get `&mut Value` for pass-by-reference semantics
    let mut params = Vec::new();
    if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(func.parameters) {
        for &param_id in &pl.parameters {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                let param_name = if var.name.is_empty() {
                    format_ident!("_param_{}", param_id as u64)
                } else {
                    format_ident!("{}", names::to_rust_ident(&var.name))
                };
                if var.storage_location == solc_ast_rs::ast::constants::DataLocation::Storage {
                    params.push(quote! { #param_name: &mut Value });
                    ctx.storage_param_ids.insert(param_id);
                } else {
                    params.push(quote! { mut #param_name: Value });
                }
            }
        }
    }

    // Return type
    let has_returns = if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(func.return_parameters) {
        !pl.parameters.is_empty()
    } else {
        false
    };

    let return_type = if has_returns {
        quote! { EngineResult<Value> }
    } else {
        quote! { EngineResult<()> }
    };

    // Body — check for modifiers
    let has_modifiers = func.modifiers.iter().any(|&mod_inv_id| {
        if let Some(ASTNode::ModifierInvocation(inv)) = ctx.ast.locate(mod_inv_id) {
            inv.kind != Some(ModifierInvocationKind::BaseConstructorSpecifier)
        } else {
            false
        }
    });

    // Check if this is a namespace getter — rewrite body to return the stored field
    let is_ns_getter = ctx.namespace_getter_ids.contains_key(&node_id);

    // Detect ALL storage-ref variables in the function body.
    // For each `T storage x = expr`, resolve where `expr` points to and register
    // in storage_refs so reads/writes through `x` go directly to the storage location.
    if !is_ns_getter {
        if let Some(body_id) = func.body {
            resolve_all_storage_refs(ctx, body_id);
        }
    }

    // For constructors, inline base constructor bodies before the derived body
    let base_init_code = if func.is_constructor {
        crate::inheritance::generate_base_constructor_chain(ctx, &func)
    } else {
        TokenStream::new()
    };

    let body = if is_ns_getter {
        let field_name = ctx.namespace_getter_ids.get(&node_id).cloned().unwrap_or_default();
        let field = format_ident!("{}", field_name);
        quote! { return Ok(self.#field.clone()); }
    } else if let Some(_body_id) = func.body {
        if has_modifiers {
            crate::modifiers::inline_modifiers(ctx, node_id)
        } else {
            ctx.codegen_node(_body_id)
        }
    } else if let Some(contract_id) = ctx.current_contract_id {
        // No body — check if there's a public state variable getter matching this function
        if let Some(delegation) = crate::dispatch::generate_getter_delegation(
            ctx.ast,
            contract_id,
            &func.name,
            func.parameters,
        ) {
            delegation
        } else {
            let fn_display = &func.name;
            quote! { return Err(Revert::error(format!("not implemented: {}", #fn_display))); }
        }
    } else {
        // Abstract/interface function — generate a stub
        let fn_display = &func.name;
        quote! { return Err(Revert::error(format!("not implemented: {}", #fn_display))); }
    };

    // Named return variables (initialize at top of function)
    let mut ret_var_inits = Vec::new();
    let mut ret_var_names = Vec::new();
    if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(func.return_parameters) {
        for &param_id in &pl.parameters {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                if !var.name.is_empty() {
                    let var_name = format_ident!("{}", names::to_rust_ident(&var.name));
                    let type_info = type_mapping::sol_type_to_rust(&var.type_string);
                    let default_val = type_info.default_value_tokens();
                    ret_var_inits.push(quote! { let mut #var_name = #default_val; });
                    ret_var_names.push(var_name);
                }
            }
        }
    }

    // If named returns exist, add implicit return at end
    let implicit_return = if !ret_var_names.is_empty() {
        if ret_var_names.len() == 1 {
            let name = &ret_var_names[0];
            quote! { Ok(#name) }
        } else {
            quote! { Ok(Value::Tuple(vec![#(#ret_var_names),*])) }
        }
    } else if !has_returns {
        quote! { Ok(()) }
    } else if has_modifiers {
        // Functions with modifiers that have post-placeholder cleanup may fall through
        // without an explicit return (the return is captured via break/__mod_result).
        // Provide a default return value for this case.
        quote! { Ok(Default::default()) }
    } else {
        TokenStream::new()
    };

    // Check if function body contains any InlineAssembly nodes
    let mem_init = if func.body.map_or(false, |b| func_has_assembly(ctx, b)) {
        quote! { let mut __mem = sol_sym_engine::memory::Memory::new(); }
    } else {
        TokenStream::new()
    };

    // Non-payable guard: reject msg.value > 0 for non-payable functions
    let payable_guard = if func.state_mutability != FunctionStateMutability::Payable
        && !func.is_constructor
        && func.kind != FunctionKind::Fallback
        && func.kind != FunctionKind::Receive
        && func.body.is_some()
    {
        quote! {
            if ctx.msg_value().to_u256() > U256::ZERO {
                return Err(Revert::error("non-payable function received ether"));
            }
        }
    } else {
        TokenStream::new()
    };

    // Leave function scope (clears local_scope_ids, storage_refs)
    ctx.leave_function();

    quote! {
        pub fn #fn_name(&mut self, ctx: &mut ExecCtx, #(#params),*) -> #return_type {
            #payable_guard
            #base_init_code
            #(#ret_var_inits)*
            #mem_init
            #body
            #implicit_return
        }
    }
}

/// Scan function body for ALL `T storage x = expr` declarations and register
/// their StoragePaths in `ctx.storage_refs`. This handles:
/// - Namespace getter calls: `T storage x = _getStorage()`
/// - State var refs: `T storage x = myStateVar`
/// - Mapping entries: `T storage x = myMapping[key]`
/// - Array entries: `T storage x = myArray[i]`
/// - Nested refs: `T storage x = otherStorageRef.field`
///
/// Memory copies (`T memory x = ...`) are NOT registered.
fn resolve_all_storage_refs(ctx: &mut CodegenCtx, body_id: NodeId) {
    // First pass: collect all storage ref candidates (decl_id, init_id) pairs
    let all_children = ctx.ast.get_children(body_id, true);
    let mut candidates: Vec<(NodeId, NodeId)> = Vec::new();
    for child in &all_children {
        if let ASTNode::VariableDeclarationStatement(vds) = child {
            if let Some(init_id) = vds.initial_value {
                for decl_opt in &vds.declarations {
                    let decl_id = match decl_opt {
                        Some(id) if *id > 0 => *id,
                        _ => continue,
                    };
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(decl_id) {
                        if var.storage_location != solc_ast_rs::ast::constants::DataLocation::Storage {
                            continue;
                        }
                        candidates.push((decl_id, init_id));
                    }
                }
            }
        }
    }

    // Second pass: resolve each candidate, generating key expressions where needed
    for (decl_id, init_id) in candidates {
        if let Some(mut path) = crate::storage_ref::resolve_storage_path(
            ctx.ast,
            init_id,
            &ctx.namespace_getter_ids,
            &ctx.state_var_ids,
            &ctx.state_var_field_names,
            &ctx.storage_refs,
        ) {
            // Resolve deferred key/index expressions using codegen
            crate::storage_ref::resolve_deferred_exprs(&mut path, ctx);
            ctx.storage_refs.insert(decl_id, path);
        }
    }
}

/// Check if a node tree contains any InlineAssembly nodes.
fn func_has_assembly(ctx: &CodegenCtx, node_id: NodeId) -> bool {
    let node = match ctx.ast.locate(node_id) {
        Some(n) => n.clone(),
        None => return false,
    };

    match &node {
        ASTNode::InlineAssembly(_) => true,
        ASTNode::Block(b) => b.statements.iter().any(|&s| func_has_assembly(ctx, s)),
        ASTNode::UncheckedBlock(b) => b.statements.iter().any(|&s| func_has_assembly(ctx, s)),
        ASTNode::IfStatement(s) => {
            func_has_assembly(ctx, s.true_body)
                || s.false_body.map_or(false, |fb| func_has_assembly(ctx, fb))
        }
        ASTNode::WhileStatement(s) => func_has_assembly(ctx, s.body),
        ASTNode::DoWhileStatement(s) => func_has_assembly(ctx, s.body),
        ASTNode::ForStatement(s) => func_has_assembly(ctx, s.body),
        ASTNode::TryStatement(s) => s.clauses.iter().any(|&c| {
            if let Some(ASTNode::TryCatchClause(clause)) = ctx.ast.locate(c) {
                func_has_assembly(ctx, clause.block)
            } else {
                false
            }
        }),
        _ => false,
    }
}

/// Generate a Rust module with constants for an EnumDefinition.
pub fn codegen_enum(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let enum_def = match ctx.ast.locate(node_id) {
        Some(ASTNode::EnumDefinition(e)) => e.clone(),
        _ => return TokenStream::new(),
    };

    let mod_name = format_ident!("{}", names::to_rust_ident(&enum_def.name));
    let mut constants = Vec::new();

    for (i, &member_id) in enum_def.members.iter().enumerate() {
        if let Some(ASTNode::EnumValue(ev)) = ctx.ast.locate(member_id) {
            let const_name = format_ident!("{}", ev.name);
            let idx = i as u8;
            constants.push(quote! { pub const #const_name: u8 = #idx; });
        }
    }

    let count = enum_def.members.len() as u8;

    quote! {
        pub mod #mod_name {
            #(#constants)*
            pub const COUNT: u8 = #count;
        }
    }
}

/// Generate a comment for a StructDefinition (structs use Value::Struct at runtime).
pub fn codegen_struct(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let struct_def = match ctx.ast.locate(node_id) {
        Some(ASTNode::StructDefinition(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    let struct_name = format_ident!("{}", names::to_rust_struct_name(&struct_def.name));

    // Generate a constructor function that creates a Value::Struct with the right fields
    let mut field_inits = Vec::new();
    for &member_id in &struct_def.members {
        if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(member_id) {
            let field_name = &var.name;
            let type_info = type_mapping::sol_type_to_rust(&var.type_string);
            let default_val = type_info.default_value_tokens();
            field_inits.push(quote! {
                map.insert(#field_name.to_string(), #default_val);
            });
        }
    }

    quote! {
        pub fn #struct_name() -> Value {
            let mut map = IndexMap::new();
            #(#field_inits)*
            Value::Struct(map)
        }
    }
}

/// Generate event helper (emits an event with the right topics/data).
pub fn codegen_event(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let event = match ctx.ast.locate(node_id) {
        Some(ASTNode::EventDefinition(e)) => e.clone(),
        _ => return TokenStream::new(),
    };

    let fn_name = format_ident!("emit_{}", names::to_rust_fn_name(&event.name));

    // Collect parameters
    let mut params = Vec::new();
    let mut indexed_args = Vec::new();
    let mut data_args = Vec::new();

    if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(event.parameters) {
        for &param_id in &pl.parameters {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                let param_name = format_ident!("{}", names::to_rust_ident(&var.name));
                params.push(quote! { #param_name: &Value });

                let name_str = &var.name;
                if var.indexed {
                    indexed_args.push(quote! { (#name_str, #param_name.clone()) });
                } else {
                    data_args.push(quote! { (#name_str, #param_name.clone()) });
                }
            }
        }
    }

    let event_name = &event.name;
    let signature = if event.anonymous {
        String::new()
    } else {
        event.signature.clone().unwrap_or_default()
    };

    if ctx.in_library {
        quote! {
            pub fn #fn_name(ctx: &mut ExecCtx, #(#params),*) {
                events::emit_event(
                    ctx,
                    #event_name,
                    #signature,
                    &[#(#indexed_args),*],
                    &[#(#data_args),*],
                );
            }
        }
    } else {
        quote! {
            pub fn #fn_name(&self, ctx: &mut ExecCtx, #(#params),*) {
                events::emit_event(
                    ctx,
                    #event_name,
                    #signature,
                    &[#(#indexed_args),*],
                    &[#(#data_args),*],
                );
            }
        }
    }
}

/// Generate error selector constant.
pub fn codegen_error(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let error = match ctx.ast.locate(node_id) {
        Some(ASTNode::ErrorDefinition(e)) => e.clone(),
        _ => return TokenStream::new(),
    };

    let const_name = format_ident!("ERROR_{}", error.name.to_uppercase());

    // Compute signature from error name + parameter types
    let signature = if let Some(sig) = &error.signature {
        sig.clone()
    } else {
        // Build from AST: ErrorName(type1,type2,...)
        let mut param_types = Vec::new();
        if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(error.parameters) {
            for &param_id in &pl.parameters {
                if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                    // Use type_string from the AST (always present)
                    let type_str = var.type_string.clone();
                    // Normalize: "address payable" → "address", "contract X" → "address"
                    let normalized = normalize_type_for_selector(&type_str);
                    param_types.push(normalized);
                }
            }
        }
        format!("{}({})", error.name, param_types.join(","))
    };

    quote! {
        pub fn #const_name() -> [u8; 4] { abi::function_selector(#signature) }
    }
}

/// Normalize a Solidity type string for use in function/error selector computation.
fn normalize_type_for_selector(type_str: &str) -> String {
    let s = type_str.trim();
    // "contract X" → "address"
    if s.starts_with("contract ") {
        return "address".to_string();
    }
    // "enum X" → "uint8"
    if s.starts_with("enum ") {
        return "uint8".to_string();
    }
    // "struct X" → "tuple" (simplified, but usually not in error selectors)
    if s.starts_with("struct ") {
        return "uint256".to_string();
    }
    // "address payable" → "address"
    if s == "address payable" {
        return "address".to_string();
    }
    // "uint" → "uint256", "int" → "int256"
    if s == "uint" {
        return "uint256".to_string();
    }
    if s == "int" {
        return "int256".to_string();
    }
    s.to_string()
}

/// Generate a public function for a UserDefinedValueTypeDefinition.
///
/// UDVT is a zero-cost wrapper at runtime. We generate a constructor function
/// so the type name can be imported and used: `pub fn Id(v: Value) -> Value { v }`
pub fn codegen_udvt(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let udvt = match ctx.ast.locate(node_id) {
        Some(ASTNode::UserDefinedValueTypeDefinition(u)) => u.clone(),
        _ => return TokenStream::new(),
    };

    let name = format_ident!("{}", udvt.name);

    // UDVT wraps/unwraps to the underlying type. Generate identity constructor.
    quote! {
        pub fn #name(v: Value) -> Value { v }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_codegen_compiles() {
        // Placeholder — real tests require an ASTContext
    }
}
