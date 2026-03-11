use heck::ToSnakeCase;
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

/// Extract the struct name from a Solidity type_string like
/// `"struct ContractName.StructName"` or `"struct StructName"`.
/// Returns `None` for non-struct types.
/// Extract the struct name from a Solidity type_string like
/// `"struct ContractName.StructName"` or `"struct StructName"`.
/// Returns `Some((struct_name, qualifier))` where qualifier is the contract prefix if present.
/// Returns `None` for non-struct types.
pub fn extract_struct_type_name(type_string: &str) -> Option<String> {
    let s = type_string.trim();
    if !s.starts_with("struct ") {
        return None;
    }
    let rest = &s["struct ".len()..];
    // Array-of-struct types (e.g., "struct X.Trio[]") are arrays, not plain structs.
    // They should use the normal array default, not StructName::default().
    if rest.contains('[') {
        return None;
    }
    // May be "ContractName.StructName" or just "StructName"
    let name = if let Some(dot_pos) = rest.rfind('.') {
        &rest[dot_pos + 1..]
    } else {
        rest
    };
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

/// Check if a struct type_string refers to a struct that is in scope for the current contract.
/// A struct is in scope if:
/// 1. It's qualified with a name in `in_scope_names`: "struct SomeName.StructName"
/// 2. It's a file-level struct (no qualifier): "struct StructName"
/// Structs qualified with a name NOT in `in_scope_names` are NOT in scope.
pub fn is_struct_in_scope(type_string: &str, in_scope_names: &[&str]) -> bool {
    let s = type_string.trim();
    if !s.starts_with("struct ") {
        return false;
    }
    let rest = &s["struct ".len()..];
    if let Some(dot_pos) = rest.rfind('.') {
        // Qualified: "ContractName.StructName"
        let qualifier = &rest[..dot_pos];
        in_scope_names.iter().any(|n| *n == qualifier)
    } else {
        // Unqualified file-level struct: always in scope
        true
    }
}

/// Check if a Solidity type_string represents a memory struct type.
/// Only structs need `&mut` pass-by-reference in library functions because
/// struct field mutations must be visible to the caller.
/// Arrays/bytes/string use Yul-level pointer operations and work correctly by value.
fn is_memory_reference_type(type_string: &str) -> bool {
    type_string.trim().starts_with("struct ")
}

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
                        let const_name = format_ident!("{}", &var.name);
                        ctx.in_constant = true;
                        let init_expr = crate::expressions::codegen_expr(ctx, init_id);
                        ctx.in_constant = false;
                        // If the declared type is bytesN but the literal resolves to uint,
                        // wrap with a conversion to Value::FixedBytes
                        let fb = crate::type_mapping::parse_bytes_fixed(&var.type_string);
                        let final_expr = if let Some(size) = fb {
                            let s = size as u8;
                            quote! {
                                {
                                    let __v = #init_expr;
                                    match &__v {
                                        Value::FixedBytes { .. } => __v,
                                        _ => {
                                            let __b = __v.to_u256().to_be_bytes::<32>();
                                            Value::fixed_bytes(#s, &__b[..#size as usize])
                                        }
                                    }
                                }
                            }
                        } else {
                            init_expr
                        };
                        // Use EngineResult return + unwrap_or to handle casts like address(0xdead)
                        // that may use ? operator internally
                        constants.push(quote! {
                            pub fn #const_name() -> Value {
                                (|| -> EngineResult<Value> { Ok(#final_expr) })().expect("constant evaluation failed")
                            }
                        });
                    }
                } else {
                    let field_name = format_ident!("{}", names::to_rust_field_name(&var.name));
                    let init_val = if let Some(init_id) = var.value {
                        crate::expressions::codegen_expr(ctx, init_id)
                    } else if let Some(struct_name) = extract_struct_type_name(&var.type_string) {
                        if is_struct_in_scope(&var.type_string, &ctx.current_contract_name.as_deref().into_iter().collect::<Vec<_>>()) {
                            // Struct state vars must use the generated StructName::default()
                            // to get a properly shaped Value::Struct with all fields initialized.
                            let mod_ident = format_ident!("{}", names::to_rust_struct_name(&struct_name));
                            quote! { #mod_ident::default() }
                        } else {
                            // Struct from another contract — module not in scope, use Value::Default
                            let type_info = type_mapping::sol_type_to_rust(&var.type_string);
                            type_info.default_value_tokens()
                        }
                    } else {
                        let type_info = type_mapping::sol_type_to_rust(&var.type_string);
                        type_info.default_value_tokens()
                    };
                    fields.push(quote! { pub #field_name: Value });
                    // Wrap in closure to handle ? operator from type conversions (e.g. address(0xdead))
                    if var.value.is_some() {
                        field_inits.push(quote! { #field_name: (|| -> EngineResult<Value> { Ok(#init_val) })().expect("field init failed") });
                    } else {
                        field_inits.push(quote! { #field_name: #init_val });
                    }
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
        field_inits.push(quote! { #field: #constructor::default() });
    }

    // Detect overloads using type-aware disambiguation
    ctx.detect_overloads_in_children(&contract.children);

    // In compact mode for non-abstract deployable contracts, use #[rt_contract] to
    // auto-generate dispatch, CallHandler, Constructable, and Default.
    let use_rt_contract = ctx.config.emit_dispatch_table
        && contract.kind != ContractKind::Interface
        && contract.kind != ContractKind::Library
        && !contract.is_abstract;

    // Build dispatch annotation map: fn_rust_name → (abi_signature, param_node_ids)
    // This is used to annotate methods with #[sig("...")] and #[param_structs(...)] when using rt_contract.
    let dispatch_info: std::collections::HashMap<String, (String, Vec<solc_ast_rs::NodeId>)> = if use_rt_contract {
        let mut entries = Vec::new();
        crate::dispatch::collect_function_entries(ctx, node_id, &mut entries);
        entries.iter().map(|e| (e.fn_name.to_string(), (e.signature.clone(), e.param_node_ids.clone()))).collect()
    } else {
        std::collections::HashMap::new()
    };

    // Collect function implementations
    let mut methods = Vec::new();
    for &child_id in &contract.children {
        match ctx.ast.locate(child_id) {
            Some(ASTNode::FunctionDefinition(func)) => {
                let method_code = codegen_function(ctx, child_id);

                if use_rt_contract {
                    // Annotate dispatched methods with #[sig("...")] and #[param_structs(...)]
                    let rust_fn_name = ctx.resolve_fn_name(child_id, &func.name);
                    if let Some((sig, param_node_ids)) = dispatch_info.get(&rust_fn_name) {
                        let struct_attr = generate_param_structs_attr(ctx.ast, param_node_ids);
                        methods.push(quote! { #[sig(#sig)] #struct_attr #method_code });
                    } else if func.kind == FunctionKind::Receive {
                        methods.push(method_code);
                    } else if func.kind == FunctionKind::Fallback {
                        methods.push(method_code);
                    } else {
                        methods.push(method_code);
                    }
                } else {
                    methods.push(method_code);
                }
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

    let dispatch_table = if use_rt_contract {
        let mut getter_entries = Vec::new();
        crate::dispatch::collect_getter_entries(ctx, node_id, &mut getter_entries);
        codegen_annotated_getter_methods(ctx, node_id, &getter_entries)
    } else {
        // Abstract/interface/library contracts still need plain getter methods
        // for public state variables (called as self.__get_field() in transpiled code)
        codegen_plain_getter_methods(ctx, node_id)
    };
    let call_handler_impl = TokenStream::new();
    let constructable_impl = TokenStream::new();

    // Leave contract scope
    ctx.leave_contract();

    // Generate typed proxy struct (always generated from codegen, even with rt_contract)
    let proxy_struct = if ctx.config.emit_dispatch_table && !contract.is_abstract {
        crate::proxy::codegen_proxy(ctx, node_id)
    } else {
        TokenStream::new()
    };

    if use_rt_contract {
        quote! {
            #(#nested_types)*

            #[derive(Clone, serde::Serialize, serde::Deserialize)]
            pub struct #struct_name {
                #(#fields,)*
            }

            #[rt_contract(skip_api)]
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

            #proxy_struct
        }
    } else {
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

            #constructable_impl

            #proxy_struct
        }
    }
}

/// Public wrapper for inheritance module to call annotated getter generation.
pub(crate) fn codegen_annotated_getter_methods_pub(
    ctx: &CodegenCtx,
    contract_id: NodeId,
    getter_entries: &[crate::dispatch::DispatchEntry],
) -> TokenStream {
    codegen_annotated_getter_methods(ctx, contract_id, getter_entries)
}

/// Generate getter methods with `#[getter]` + `#[sig("...")]` annotations for rt_contract.
fn codegen_annotated_getter_methods(
    ctx: &CodegenCtx,
    contract_id: NodeId,
    getter_entries: &[crate::dispatch::DispatchEntry],
) -> TokenStream {
    let contract = match ctx.ast.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return TokenStream::new(),
    };

    let mut result = TokenStream::new();

    // Walk all contracts in linearization for inherited public vars (same as codegen_getter_methods)
    for &base_id in &contract.linearized_base_contracts {
        if let Some(ASTNode::ContractDefinition(base)) = ctx.ast.locate(base_id) {
            for &child_id in &base.children {
                if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(child_id) {
                    if !var.state_variable || var.visibility != solc_ast_rs::StateVariableVisibility::Public {
                        continue;
                    }
                    if var.function_selector.is_none() {
                        continue;
                    }

                    let resolved_field = ctx.resolve_state_var_field_name(child_id, &var.name);
                    let getter_name_str = format!("__get_{}", resolved_field);

                    // Find matching dispatch entry to get the ABI signature
                    let sig = getter_entries.iter()
                        .find(|e| e.fn_name.to_string() == getter_name_str)
                        .map(|e| &e.signature);

                    // Generate the getter method body (reuse dispatch's codegen_getter_methods logic)
                    let getter_method = codegen_single_getter_method(ctx, child_id, &var, &resolved_field);

                    if let Some(sig) = sig {
                        result.extend(quote! {
                            #[getter]
                            #[sig(#sig)]
                            #getter_method
                        });
                    } else {
                        // No dispatch entry (shouldn't happen, but be safe)
                        result.extend(getter_method);
                    }
                }
            }
        }
    }

    result
}

/// Generate a single getter method body for a public state variable.
fn codegen_single_getter_method(
    ctx: &CodegenCtx,
    _var_id: NodeId,
    var: &solc_ast_rs::ast::nodes::VariableDeclaration,
    resolved_field: &str,
) -> TokenStream {
    let getter_name = format_ident!("__get_{}", resolved_field);
    let field_name = format_ident!("{}", resolved_field);

    // Constants delegate to the const fn
    if var.constant {
        let const_fn_name = format_ident!("{}", &var.name);
        return quote! {
            pub fn #getter_name(&self) -> Value {
                Self::#const_fn_name()
            }
        };
    }

    // Check for parameterized getters (mappings/arrays)
    let (access_kinds, _) = crate::dispatch::getter_access_kinds_pub(ctx.ast, var.type_name);

    if access_kinds.is_empty() {
        // Simple getter
        quote! {
            pub fn #getter_name(&self) -> Value {
                self.#field_name.clone()
            }
        }
    } else {
        // Parameterized getter
        let key_params: Vec<TokenStream> = (0..access_kinds.len())
            .map(|i| {
                let name = format_ident!("__key{}", i);
                quote! { #name: Value }
            })
            .collect();

        let mut access_expr = quote! { self.#field_name.clone() };
        for (i, kind) in access_kinds.iter().enumerate() {
            let key = format_ident!("__key{}", i);
            match kind {
                crate::dispatch::GetterAccessKindPub::MappingKey(_) => {
                    access_expr = quote! { mapping::value_mapping_get(&#access_expr, &#key) };
                }
                crate::dispatch::GetterAccessKindPub::ArrayIndex => {
                    access_expr = quote! { array::value_array_get(&#access_expr, &#key, &mut sol_sym_engine::memory::Memory::default()).unwrap_or(Value::Default) };
                }
            }
        }

        quote! {
            pub fn #getter_name(&self, #(#key_params),*) -> Value {
                #access_expr
            }
        }
    }
}

/// Generate plain (unannotated) getter methods for public state variables.
/// Used for abstract contracts, interfaces, and libraries where rt_contract is not used.
fn codegen_plain_getter_methods(ctx: &CodegenCtx, contract_id: NodeId) -> TokenStream {
    let contract = match ctx.ast.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return TokenStream::new(),
    };

    let mut result = TokenStream::new();
    for &base_id in &contract.linearized_base_contracts {
        if let Some(ASTNode::ContractDefinition(base)) = ctx.ast.locate(base_id) {
            for &child_id in &base.children {
                if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(child_id) {
                    if !var.state_variable || var.visibility != solc_ast_rs::StateVariableVisibility::Public {
                        continue;
                    }
                    if var.function_selector.is_none() {
                        continue;
                    }
                    let resolved_field = ctx.resolve_state_var_field_name(child_id, &var.name);
                    result.extend(codegen_single_getter_method(ctx, child_id, &var, &resolved_field));
                }
            }
        }
    }
    result
}

/// Public wrapper for inheritance module to call plain getter generation.
pub(crate) fn codegen_plain_getter_methods_pub(ctx: &CodegenCtx, contract_id: NodeId) -> TokenStream {
    codegen_plain_getter_methods(ctx, contract_id)
}

/// Generate a Rust struct + impl for an Interface.
/// All functions get stub bodies since interfaces have no implementations.
fn codegen_interface(ctx: &mut CodegenCtx, _node_id: NodeId, contract: &ContractDefinition) -> TokenStream {
    ctx.enter_contract(contract);

    let struct_name = format_ident!("{}", names::to_rust_struct_name(&contract.name));

    // Interfaces have no state variables, just functions
    // Detect overloads using the shared type-aware disambiguation
    ctx.detect_overloads_in_children(&contract.children);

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
                        let const_name = format_ident!("{}", &var.name);
                        ctx.in_constant = true;
                        let init_expr = crate::expressions::codegen_expr(ctx, init_id);
                        ctx.in_constant = false;
                        let final_expr = if let Some(size) = crate::type_mapping::parse_bytes_fixed(&var.type_string) {
                            let s = size as u8;
                            quote! {
                                {
                                    let __v = #init_expr;
                                    match &__v {
                                        Value::FixedBytes { .. } => __v,
                                        _ => {
                                            let __b = __v.to_u256().to_be_bytes::<32>();
                                            Value::fixed_bytes(#s, &__b[..#size as usize])
                                        }
                                    }
                                }
                            }
                        } else {
                            init_expr
                        };
                        constants.push(quote! {
                            #[allow(non_snake_case)]
                            pub fn #const_name() -> Value {
                                (|| -> EngineResult<Value> { Ok(#final_expr) })().expect("constant evaluation failed")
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
    let mut nested_type_names = Vec::new();
    for &child_id in &contract.children {
        match ctx.ast.locate(child_id) {
            Some(ASTNode::StructDefinition(sd)) => {
                nested_types.push(codegen_struct(ctx, child_id));
                nested_type_names.push(format_ident!("{}", names::to_rust_struct_name(&sd.name)));
            }
            Some(ASTNode::EnumDefinition(ed)) => {
                nested_types.push(codegen_enum(ctx, child_id));
                nested_type_names.push(format_ident!("{}", names::to_rust_struct_name(&ed.name)));
            }
            _ => {}
        }
    }

    ctx.leave_contract();

    // Re-export nested struct/enum modules at file level so they're accessible
    // by short name from any file that does `use this_module::*`.
    let reexports: Vec<_> = nested_type_names.iter().map(|name| {
        quote! { pub use #mod_name::#name; }
    }).collect();

    quote! {
        pub mod #mod_name {
            use super::*;

            #(#nested_types)*
            #(#constants)*
            #(#functions)*
        }
        #(#reexports)*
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

    // Parameters — storage-located params get `&mut Value` for pass-by-reference semantics.
    // In library functions, memory struct/array params also get `&mut Value` because
    // Solidity passes them by reference (mutations visible to caller).
    let mut params = Vec::new();
    if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(func.parameters) {
        for &param_id in &pl.parameters {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                let param_name = if var.name.is_empty() {
                    format_ident!("_param_{}", param_id as u64)
                } else {
                    format_ident!("{}", names::to_rust_ident(&var.name))
                };
                let is_mut_ref = var.storage_location == solc_ast_rs::ast::constants::DataLocation::Storage
                    || (ctx.in_library
                        && var.storage_location == solc_ast_rs::ast::constants::DataLocation::Memory
                        && is_memory_reference_type(&var.type_string));
                if is_mut_ref {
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

    // Detect memory array parameters that need to be serialized into ctx.mem
    // at function entry, matching Solidity's pointer-based memory semantics.
    let mut mem_array_param_names: Vec<(String, String)> = Vec::new();
    if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(func.parameters) {
        for &param_id in &pl.parameters {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                let ts = &var.type_string;
                let is_memory = ts.contains("memory")
                    || matches!(var.storage_location, solc_ast_rs::ast::constants::DataLocation::Memory);
                let is_array = ts.contains("[]") && !ts.starts_with("mapping(");
                let is_storage = var.state_variable || ts.contains("storage")
                    || matches!(var.storage_location, solc_ast_rs::ast::constants::DataLocation::Storage);
                if is_memory && is_array && !is_storage {
                    let param_name = if var.name.is_empty() {
                        format!("_param_{}", param_id as u64)
                    } else {
                        names::to_rust_ident(&var.name)
                    };
                    // Extract element type from type_string (e.g., "uint256[] memory" -> "uint256")
                    let elem_type = ts.split('[').next().unwrap_or("uint256").trim().to_string();
                    mem_array_param_names.push((param_name, elem_type));
                }
            }
        }
    }

    // Register in ctx for return-time deserialization
    for (name, elem_type) in &mem_array_param_names {
        ctx.fn_mem_array_params.push((name.clone(), elem_type.clone()));
    }

    // Generate prologue: serialize memory array params into ctx.mem
    let mem_array_prologue: Vec<TokenStream> = mem_array_param_names.iter().map(|(name, _elem_type)| {
        let var_ident = format_ident!("{}", name);
        quote! {
            // Serialize memory array param into ctx.mem for pointer-based semantics.
            // In Solidity, memory arrays are pointers — functions that modify memory
            // through these pointers affect the same underlying data.
            // For arrays of dynamic types (bytes/string), each element is allocated
            // separately in memory and the array stores pointers to them.
            #var_ident = if let Value::Array(ref __arr_elems) = #var_ident {
                let __ptr = {
                    let __fp = yul_ops::mload(&mut ctx.mem, U256::from(0x40u64));
                    if __fp.is_zero() { U256::from(0x80u64) } else { __fp }
                };
                let __arr_len = __arr_elems.len();
                yul_ops::mstore(&mut ctx.mem, __ptr, U256::from(__arr_len));
                // Reserve header space first: ptr + 32 + n*32
                let __header_end = __ptr + U256::from(32u64) + U256::from(__arr_len as u64) * U256::from(32u64);
                yul_ops::mstore(&mut ctx.mem, U256::from(0x40u64), __header_end);
                for (__i, __elem) in __arr_elems.iter().enumerate() {
                    let __slot = __ptr + U256::from(32u64) + U256::from(__i as u64) * U256::from(32u64);
                    let __elem_val = match __elem {
                        // Dynamic bytes: allocate in memory, store pointer
                        Value::Bytes(b) => {
                            let __fp = yul_ops::mload(&mut ctx.mem, U256::from(0x40u64));
                            yul_ops::mstore(&mut ctx.mem, __fp, U256::from(b.len()));
                            ctx.mem.write_bytes((__fp + U256::from(32u64)).to::<u64>() as usize, b);
                            let __new_fp = __fp + U256::from(32u64) + U256::from((b.len() + 31) / 32 * 32);
                            yul_ops::mstore(&mut ctx.mem, U256::from(0x40u64), __new_fp);
                            __fp
                        }
                        // Dynamic string: allocate in memory, store pointer
                        Value::String(s) => {
                            let b = s.as_bytes();
                            let __fp = yul_ops::mload(&mut ctx.mem, U256::from(0x40u64));
                            yul_ops::mstore(&mut ctx.mem, __fp, U256::from(b.len()));
                            ctx.mem.write_bytes((__fp + U256::from(32u64)).to::<u64>() as usize, b);
                            let __new_fp = __fp + U256::from(32u64) + U256::from((b.len() + 31) / 32 * 32);
                            yul_ops::mstore(&mut ctx.mem, U256::from(0x40u64), __new_fp);
                            __fp
                        }
                        // Value types: store directly
                        _ => __elem.to_u256(),
                    };
                    yul_ops::mstore(&mut ctx.mem, __slot, __elem_val);
                }
                Value::uint(256u16, __ptr)
            } else {
                // Already a pointer (e.g., passed from another function that already serialized)
                #var_ident
            };
        }
    }).collect();

    // Body
    let body = if let Some(body_id) = func.body {
        crate::statements::codegen_block_stmts(ctx, body_id)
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

    // For the implicit return, apply bytes/string decode for any named return
    // variables that were marshaled to memory during assembly blocks.
    // This handles the case where a function uses inline assembly to construct
    // a `bytes memory` / `string memory` return value without an explicit return.
    let implicit_return = if !ret_var_names.is_empty() {
        // Generate decode wrappers for marshaled bytes/string return vars
        let decoded_names: Vec<proc_macro2::TokenStream> = ret_var_names.iter().map(|name| {
            let name_str = name.to_string();
            if let Some((_, is_string)) = ctx.fn_marshaled_bytes_vars.iter().find(|(n, _)| *n == name_str) {
                let is_string = *is_string;
                if is_string {
                    quote! {{
                        let __ptr = #name.to_u256();
                        let __len = yul_ops::mload(&mut ctx.mem, __ptr).to::<u64>() as usize;
                        let __data = ctx.mem.read_bytes((__ptr + U256::from(32u64)).to::<u64>() as usize, __len);
                        Value::String(String::from_utf8_lossy(&__data).to_string())
                    }}
                } else {
                    quote! {{
                        let __ptr = #name.to_u256();
                        let __len = yul_ops::mload(&mut ctx.mem, __ptr).to::<u64>() as usize;
                        let __data = ctx.mem.read_bytes((__ptr + U256::from(32u64)).to::<u64>() as usize, __len);
                        Value::Bytes(__data)
                    }}
                }
            } else {
                quote! { #name }
            }
        }).collect();

        if decoded_names.len() == 1 {
            let expr = &decoded_names[0];
            quote! { Ok(#expr) }
        } else {
            quote! { Ok(Value::Tuple(vec![#(#decoded_names),*])) }
        }
    } else if !has_returns {
        quote! { Ok(()) }
    } else {
        // Fallback for functions with returns but no named return variables.
        // All branches should explicitly return, but some (like revert/bubble_revert)
        // always propagate errors via `?` making the code after them unreachable.
        // This satisfies the Rust type checker for those cases.
        quote! { Ok(Value::Default) }
    };

    ctx.leave_function();

    quote! {
        pub fn #fn_name(ctx: &mut ExecCtx, #(#params),*) -> #return_type {
            let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
            #(#mem_array_prologue)*
            #(#ret_var_inits)*
            #body
            #implicit_return
        }
    }
}

/// Generate `#[param_structs(0 = "field1,field2", ...)]` attribute for struct-typed parameters.
/// Returns empty TokenStream if no struct params exist.
pub(crate) fn generate_param_structs_attr(ast: &solc_ast_rs::ASTContext, param_node_ids: &[solc_ast_rs::NodeId]) -> TokenStream {
    let mut entries = Vec::new();
    for (i, &pid) in param_node_ids.iter().enumerate() {
        if let Some(field_names) = crate::dispatch::resolve_struct_field_names(ast, pid) {
            let idx = proc_macro2::Literal::usize_unsuffixed(i);
            let fields_str = field_names.join(",");
            entries.push(quote! { #idx = #fields_str });
        }
    }
    if entries.is_empty() {
        TokenStream::new()
    } else {
        quote! { #[param_structs(#(#entries),*)] }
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

    // Parameters — storage-located params get `&mut Value` for pass-by-reference semantics.
    // In library functions, memory struct/array params also get `&mut Value` because
    // Solidity passes them by reference (mutations visible to caller).
    let mut params = Vec::new();
    if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(func.parameters) {
        for &param_id in &pl.parameters {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                let param_name = if var.name.is_empty() {
                    format_ident!("_param_{}", param_id as u64)
                } else {
                    format_ident!("{}", names::to_rust_ident(&var.name))
                };
                let is_mut_ref = var.storage_location == solc_ast_rs::ast::constants::DataLocation::Storage
                    || (ctx.in_library
                        && var.storage_location == solc_ast_rs::ast::constants::DataLocation::Memory
                        && is_memory_reference_type(&var.type_string));
                if is_mut_ref {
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
            crate::statements::codegen_block_stmts(ctx, _body_id)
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

    // If named returns exist, add implicit return at end.
    // Apply bytes/string decode for any named return variables that were marshaled
    // to memory during assembly blocks (same logic as codegen_free_function).
    let implicit_return = if !ret_var_names.is_empty() {
        let decoded_names: Vec<proc_macro2::TokenStream> = ret_var_names.iter().map(|name| {
            let name_str = name.to_string();
            if let Some((_, is_string)) = ctx.fn_marshaled_bytes_vars.iter().find(|(n, _)| *n == name_str) {
                let is_string = *is_string;
                if is_string {
                    quote! {{
                        let __ptr = #name.to_u256();
                        let __len = yul_ops::mload(&mut ctx.mem, __ptr).to::<u64>() as usize;
                        let __data = ctx.mem.read_bytes((__ptr + U256::from(32u64)).to::<u64>() as usize, __len);
                        Value::String(String::from_utf8_lossy(&__data).to_string())
                    }}
                } else {
                    quote! {{
                        let __ptr = #name.to_u256();
                        let __len = yul_ops::mload(&mut ctx.mem, __ptr).to::<u64>() as usize;
                        let __data = ctx.mem.read_bytes((__ptr + U256::from(32u64)).to::<u64>() as usize, __len);
                        Value::Bytes(__data)
                    }}
                }
            } else {
                quote! { #name }
            }
        }).collect();

        if decoded_names.len() == 1 {
            let expr = &decoded_names[0];
            quote! { Ok(#expr) }
        } else {
            quote! { Ok(Value::Tuple(vec![#(#decoded_names),*])) }
        }
    } else if !has_returns {
        quote! { Ok(()) }
    } else if has_modifiers {
        // Functions with modifiers that have post-placeholder cleanup may fall through
        // without an explicit return (the return is captured via break/__mod_result).
        // Provide a default return value for this case.
        quote! { Ok(Default::default()) }
    } else {
        // Fallback for functions with returns but no named return variables.
        // All branches should explicitly return, but some (like revert/bubble_revert)
        // always propagate errors via `?` making the code after them unreachable.
        // This satisfies the Rust type checker for those cases.
        quote! { Ok(Value::Default) }
    };

    // Non-payable guard: reject msg.value > 0 for non-payable functions
    let is_non_payable = func.state_mutability != FunctionStateMutability::Payable
        && !func.is_constructor
        && func.kind != FunctionKind::Fallback
        && func.kind != FunctionKind::Receive
        && func.body.is_some();

    // Leave function scope (clears local_scope_ids, storage_refs)
    ctx.leave_function();

    let guard = if is_non_payable {
        let base = ctx.alloc_edge_ids(2);
        let edge_pass = base;
        let edge_revert = base + 1;
        quote! {
            if ctx.msg_value().to_u256() > U256::ZERO {
                ctx.coverage_hit(#edge_revert);
                return Err(Revert::error("non-payable function received ether"));
            }
            ctx.coverage_hit(#edge_pass);
            let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        }
    } else {
        quote! { fn_guard!(ctx, payable, checked); }
    };

    quote! {
        pub fn #fn_name(&mut self, ctx: &mut ExecCtx, #(#params),*) -> #return_type {
            #guard
            #base_init_code
            #(#ret_var_inits)*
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
pub fn resolve_all_storage_refs(ctx: &mut CodegenCtx, body_id: NodeId) {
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
pub fn func_has_assembly(ctx: &CodegenCtx, node_id: NodeId) -> bool {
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

/// Generate a module for a StructDefinition with `default()` and typed `new()` constructors.
/// Resolve a field's ABI type tokens, handling nested struct types via AST lookup.
///
/// For primitive/array/bytes types, delegates to `type_mapping`. For `struct X`,
/// looks up the struct definition and generates `AbiType::Tuple(field_types)`.
fn resolve_field_abi_type_tokens(ctx: &CodegenCtx, type_string: &str) -> TokenStream {
    let s = type_string.trim()
        .replace(" memory", "")
        .replace(" storage ref", "")
        .replace(" storage pointer", "")
        .replace(" storage", "")
        .replace(" calldata", "");
    let s = s.trim();

    // Check for struct types (including arrays of structs)
    if s.starts_with("struct ") {
        let struct_name = s.strip_prefix("struct ").unwrap();
        if let Some(field_types) = resolve_struct_abi_types(ctx, struct_name) {
            return quote! { sol_sym_engine::abi::AbiType::Tuple(vec![#(#field_types),*]) };
        }
    }

    // Dynamic array of structs: "struct X[]"
    if s.ends_with("[]") {
        let inner = &s[..s.len() - 2];
        if inner.starts_with("struct ") {
            let inner_tokens = resolve_field_abi_type_tokens(ctx, inner);
            return quote! { sol_sym_engine::abi::AbiType::Array(Box::new(#inner_tokens)) };
        }
    }

    // Fixed array of structs: "struct X[N]"
    if s.ends_with(']') && !s.ends_with("[]") {
        if let Some(bracket_pos) = s.rfind('[') {
            let inner = &s[..bracket_pos];
            let size_str = &s[bracket_pos + 1..s.len() - 1];
            if inner.starts_with("struct ") {
                if let Ok(size) = size_str.parse::<usize>() {
                    let inner_tokens = resolve_field_abi_type_tokens(ctx, inner);
                    return quote! { sol_sym_engine::abi::AbiType::FixedArray(Box::new(#inner_tokens), #size) };
                }
            }
        }
    }

    // Non-struct types: delegate to type_mapping
    type_mapping::sol_type_to_rust(s).abi_type_tokens()
}

/// Look up a struct definition by name and return ABI type tokens for all its fields.
/// Returns `None` if the struct can't be found.
fn resolve_struct_abi_types(ctx: &CodegenCtx, struct_name: &str) -> Option<Vec<TokenStream>> {
    // Extract short name (after last '.')
    let short_name = struct_name.rsplit('.').next().unwrap_or(struct_name);

    // Search AST for StructDefinition with matching name
    for (_, node) in ctx.ast.iter() {
        if let ASTNode::StructDefinition(s) = node {
            if s.name == short_name {
                let mut field_types = Vec::new();
                for &member_id in &s.members {
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(member_id) {
                        field_types.push(resolve_field_abi_type_tokens(ctx, &var.type_string));
                    }
                }
                return Some(field_types);
            }
        }
    }
    None
}

pub fn codegen_struct(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let struct_def = match ctx.ast.locate(node_id) {
        Some(ASTNode::StructDefinition(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    let mod_name = format_ident!("{}", names::to_rust_struct_name(&struct_def.name));

    // Collect field info: (solidity_name, snake_param_name, default_value, abi_type)
    let mut fields: Vec<(String, proc_macro2::Ident, TokenStream, TokenStream)> = Vec::new();
    for &member_id in &struct_def.members {
        if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(member_id) {
            let sol_name = var.name.clone();
            let param_name = format_ident!("{}", names::to_rust_ident(&sol_name.to_snake_case()));
            let type_info = type_mapping::sol_type_to_rust(&var.type_string);
            let default_val = type_info.default_value_tokens();
            let abi_type = resolve_field_abi_type_tokens(ctx, &var.type_string);
            fields.push((sol_name, param_name, default_val, abi_type));
        }
    }

    let mut inner = TokenStream::new();
    for (i, (sol_name, param_name, default_val, abi_type)) in fields.iter().enumerate() {
        if i > 0 {
            inner.extend(quote! { ; });
        }
        inner.extend(quote! { #sol_name : #param_name => #default_val => #abi_type });
    }

    quote! {
        sol_struct!(#mod_name { #inner });
    }
}

/// Generate event helper (emits an event with the right topics/data).
/// Resolve the emit function name for an event, using nodeId suffix.
/// Given an EventDefinition node ID, returns a name like `emit_transfer_12345`.
pub fn resolve_event_emit_name(ast: &solc_ast_rs::ast::context::ASTContext, event_id: NodeId) -> Option<String> {
    if let Some(ASTNode::EventDefinition(event)) = ast.locate(event_id) {
        Some(format!("emit_{}_{}", names::to_rust_fn_name(&event.name), event_id))
    } else {
        None
    }
}

pub fn codegen_event(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let event = match ctx.ast.locate(node_id) {
        Some(ASTNode::EventDefinition(e)) => e.clone(),
        _ => return TokenStream::new(),
    };

    // Build event fn name with nodeId suffix for disambiguation
    let emit_name = format!("emit_{}_{}", names::to_rust_fn_name(&event.name), node_id);
    let fn_name = format_ident!("{}", emit_name);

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
            pub fn #fn_name(ctx: &mut ExecCtx, #(#params),*) -> EngineResult<()> {
                events::emit_event(
                    ctx,
                    #event_name,
                    #signature,
                    &[#(#indexed_args),*],
                    &[#(#data_args),*],
                )
            }
        }
    } else {
        quote! {
            pub fn #fn_name(&self, ctx: &mut ExecCtx, #(#params),*) -> EngineResult<()> {
                events::emit_event(
                    ctx,
                    #event_name,
                    #signature,
                    &[#(#indexed_args),*],
                    &[#(#data_args),*],
                )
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
                    // Use solidity_abi_type_with_ast which properly handles struct→tuple expansion,
                    // contract→address, enum→uint8, etc.
                    let normalized = crate::expressions::solidity_abi_type_with_ast(&var.type_string, ctx.ast);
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
