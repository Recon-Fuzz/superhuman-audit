//! Dispatch table generation for Solidity contracts.
//!
//! Each non-abstract contract gets a `dispatch()` method mapping 4-byte selectors
//! to public/external functions, mirroring the EVM's actual call mechanism.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use solc_ast_rs::ast::context::ASTContext;
use solc_ast_rs::ast::nodes::*;
use solc_ast_rs::ast::node_id::NodeId;
use solc_ast_rs::types::function_selector as compute_selector;
use solc_ast_rs::{FunctionVisibility, FunctionKind, StateVariableVisibility, ContractKind};

use crate::codegen::CodegenCtx;
use crate::inheritance::resolve_functions;
use crate::names;

/// A dispatch entry for a single function or public state variable getter.
pub(crate) struct DispatchEntry {
    /// 4-byte selector
    pub(crate) selector: [u8; 4],
    /// Rust function name to call
    pub(crate) fn_name: proc_macro2::Ident,
    /// Parameter count (for ABI decoding)
    pub(crate) param_count: usize,
    /// Parameter type_strings (for ABI type parsing)
    pub(crate) param_types: Vec<String>,
    /// Parameter VariableDeclaration node IDs (for AST-aware type resolution)
    pub(crate) param_node_ids: Vec<NodeId>,
    /// Whether the function returns a value
    pub(crate) has_return: bool,
    /// Whether this is a state variable getter (no &mut self)
    pub(crate) is_getter: bool,
    /// Signature string for comment
    pub(crate) signature: String,
    /// Original Solidity function name (before snake_case conversion)
    pub(crate) solidity_name: String,
    /// Return parameter type_strings (for proxy return type generation)
    pub(crate) return_types: Vec<String>,
}

/// Generate the dispatch table for a contract.
///
/// Returns a `dispatch()` method as a TokenStream, or empty if the contract
/// is abstract/interface or has no dispatchable functions.
pub fn codegen_dispatch_table(ctx: &CodegenCtx, contract_id: NodeId) -> TokenStream {
    let contract = match ctx.ast.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return TokenStream::new(),
    };

    // Skip interfaces and libraries
    if contract.kind == ContractKind::Interface || contract.kind == ContractKind::Library {
        return TokenStream::new();
    }

    // Skip abstract contracts (they can't be deployed)
    if contract.is_abstract {
        return TokenStream::new();
    }

    let mut entries = Vec::new();

    // Collect function dispatch entries
    collect_function_entries(ctx, contract_id, &mut entries);

    // Collect public state variable getter entries
    collect_getter_entries(ctx, contract_id, &mut entries);

    // Deduplicate by selector: getter entries (is_getter=true) take priority over
    // function stubs (which have no body and return "not implemented").
    // When both a function and a getter share the same selector, the getter is
    // the correct implementation that reads the actual state variable.
    {
        let mut seen: std::collections::HashMap<[u8; 4], usize> = std::collections::HashMap::new();
        let mut deduped: Vec<DispatchEntry> = Vec::new();
        for entry in entries {
            if let Some(&existing_idx) = seen.get(&entry.selector) {
                // Prefer getter over non-getter (getter reads the actual field)
                if entry.is_getter && !deduped[existing_idx].is_getter {
                    deduped[existing_idx] = entry;
                }
                // Otherwise keep the existing entry
            } else {
                seen.insert(entry.selector, deduped.len());
                deduped.push(entry);
            }
        }
        entries = deduped;
    }

    if entries.is_empty() {
        // No public/external functions — emit a dispatch that always reverts
        return quote! {
            pub fn dispatch(&mut self, ctx: &mut ExecCtx, __calldata: &[u8]) -> EngineResult<Vec<u8>> {
                Err(Revert::error("no public functions"))
            }
        };
    }

    // Generate match arms
    let mut arms = Vec::new();
    for entry in &entries {
        let [a, b, c, d] = entry.selector;
        let fn_name = &entry.fn_name;
        let sig = &entry.signature;
        let comment: TokenStream = format!("// {sig}").parse().unwrap_or_default();

        let arm = if entry.param_count == 0 {
            // No params to decode
            if entry.is_getter {
                if entry.has_return {
                    quote! {
                        #comment
                        [#a, #b, #c, #d] => {
                            let __result = self.#fn_name();
                            Ok(abi::abi_encode_return(&__result))
                        }
                    }
                } else {
                    quote! {
                        #comment
                        [#a, #b, #c, #d] => {
                            self.#fn_name();
                            Ok(vec![])
                        }
                    }
                }
            } else if entry.has_return {
                quote! {
                    #comment
                    [#a, #b, #c, #d] => {
                        let __result = self.#fn_name(ctx)?;
                        Ok(abi::abi_encode_return(&__result))
                    }
                }
            } else {
                quote! {
                    #comment
                    [#a, #b, #c, #d] => {
                        self.#fn_name(ctx)?;
                        Ok(vec![])
                    }
                }
            }
        } else {
            // Decode params from calldata
            let param_count = entry.param_count;
            let abi_type_tokens = generate_abi_type_tokens_ast(ctx.ast, &entry.param_node_ids, &entry.param_types);
            let param_bindings: Vec<TokenStream> = (0..param_count)
                .map(|i| {
                    let var = format_ident!("__p{}", i);
                    // Check if this parameter is a struct type — if so, wrap decoded tuples as structs
                    if i < entry.param_node_ids.len() {
                        if let Some(field_names) = resolve_struct_field_names(ctx.ast, entry.param_node_ids[i]) {
                            let field_name_strs: Vec<syn::LitStr> = field_names.iter()
                                .map(|n| syn::LitStr::new(n, proc_macro2::Span::call_site()))
                                .collect();
                            return quote! { let #var = __decoded[#i].clone().wrap_tuples_as_structs(&[#(#field_name_strs),*]); };
                        }
                    }
                    quote! { let #var = __decoded[#i].clone(); }
                })
                .collect();
            let param_vars: Vec<proc_macro2::Ident> = (0..param_count)
                .map(|i| format_ident!("__p{}", i))
                .collect();

            if entry.is_getter {
                // Getters for mappings with key params
                if entry.has_return {
                    quote! {
                        #comment
                        [#a, #b, #c, #d] => {
                            let __types = vec![#(#abi_type_tokens),*];
                            let __decoded = abi::abi_decode(__params, &__types)?;
                            #(#param_bindings)*
                            let __result = self.#fn_name(#(#param_vars),*);
                            Ok(abi::abi_encode_return(&__result))
                        }
                    }
                } else {
                    quote! {
                        #comment
                        [#a, #b, #c, #d] => {
                            let __types = vec![#(#abi_type_tokens),*];
                            let __decoded = abi::abi_decode(__params, &__types)?;
                            #(#param_bindings)*
                            self.#fn_name(#(#param_vars),*);
                            Ok(vec![])
                        }
                    }
                }
            } else if entry.has_return {
                quote! {
                    #comment
                    [#a, #b, #c, #d] => {
                        let __types = vec![#(#abi_type_tokens),*];
                        let __decoded = abi::abi_decode(__params, &__types)?;
                        #(#param_bindings)*
                        let __result = self.#fn_name(ctx, #(#param_vars),*)?;
                        Ok(abi::abi_encode_return(&__result))
                    }
                }
            } else {
                quote! {
                    #comment
                    [#a, #b, #c, #d] => {
                        let __types = vec![#(#abi_type_tokens),*];
                        let __decoded = abi::abi_decode(__params, &__types)?;
                        #(#param_bindings)*
                        self.#fn_name(ctx, #(#param_vars),*)?;
                        Ok(vec![])
                    }
                }
            }
        };
        arms.push(arm);
    }

    // Check if contract has receive/fallback
    let has_receive = has_special_function(ctx.ast, contract_id, FunctionKind::Receive);
    let has_fallback = has_special_function(ctx.ast, contract_id, FunctionKind::Fallback);

    let fallback_arm = if has_fallback {
        quote! { _ => { self.__fallback(ctx)?; Ok(vec![]) } }
    } else {
        quote! { _ => Err(Revert::error("unknown selector")) }
    };

    let empty_calldata_handler = if has_receive {
        quote! {
            if __calldata.is_empty() {
                self.__receive(ctx)?;
                return Ok(vec![]);
            }
        }
    } else if has_fallback {
        quote! {
            if __calldata.is_empty() {
                self.__fallback(ctx)?;
                return Ok(vec![]);
            }
        }
    } else {
        quote! {
            if __calldata.is_empty() {
                return Err(Revert::error("no receive or fallback"));
            }
        }
    };

    let short_calldata_handler = if has_fallback {
        quote! {
            if __calldata.len() < 4 {
                self.__fallback(ctx)?;
                return Ok(vec![]);
            }
        }
    } else {
        quote! {
            if __calldata.len() < 4 {
                return Err(Revert::error("calldata too short"));
            }
        }
    };

    quote! {
        pub fn dispatch(&mut self, ctx: &mut ExecCtx, __calldata: &[u8]) -> EngineResult<Vec<u8>> {
            #empty_calldata_handler
            #short_calldata_handler
            let __selector = [__calldata[0], __calldata[1], __calldata[2], __calldata[3]];
            let __params = &__calldata[4..];
            match __selector {
                #(#arms)*
                #fallback_arm
            }
        }
    }
}

/// Collect dispatch entries from resolved functions (public/external only, most-derived).
pub(crate) fn collect_function_entries(ctx: &CodegenCtx, contract_id: NodeId, entries: &mut Vec<DispatchEntry>) {
    let functions = resolve_functions(ctx.ast, contract_id);

    for func_info in &functions {
        if !func_info.is_most_derived {
            continue;
        }

        let func = match ctx.ast.locate(func_info.node_id) {
            Some(ASTNode::FunctionDefinition(f)) => f,
            _ => continue,
        };

        // Only public/external functions are dispatchable
        if func.visibility != FunctionVisibility::Public
            && func.visibility != FunctionVisibility::External
        {
            continue;
        }

        // Skip constructors, receive, fallback
        if func.is_constructor
            || func.kind == FunctionKind::Receive
            || func.kind == FunctionKind::Fallback
        {
            continue;
        }

        // Collect parameter types
        let (param_count, param_types, param_node_ids) = collect_param_types(ctx.ast, func.parameters);

        // Get selector: use pre-computed if available, otherwise compute from signature
        let (selector, signature) = if let Some(sel) = func.selector {
            let sig = func.signature.clone().unwrap_or_else(|| func.name.clone());
            (sel, sig)
        } else {
            // Compute canonical ABI signature and derive selector
            let abi_types = collect_abi_param_types(ctx.ast, func.parameters);
            let sig = format!("{}({})", func.name, abi_types.join(","));
            let sel = compute_selector(&sig);
            (sel, sig)
        };

        // Check for return value and collect return types
        let (has_return, return_types) = if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(func.return_parameters) {
            let has = !pl.parameters.is_empty();
            let rtypes: Vec<String> = pl.parameters.iter().filter_map(|&pid| {
                if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(pid) {
                    Some(var.type_string.clone())
                } else {
                    None
                }
            }).collect();
            (has, rtypes)
        } else {
            (false, vec![])
        };

        let fn_name = format_ident!("{}", ctx.resolve_fn_name(func_info.node_id, &func.name));

        entries.push(DispatchEntry {
            selector,
            fn_name,
            param_count,
            param_types,
            param_node_ids,
            has_return,
            is_getter: false,
            signature,
            solidity_name: func.name.clone(),
            return_types,
        });
    }
}

/// Collect dispatch entries from public state variable getters.
pub(crate) fn collect_getter_entries(ctx: &CodegenCtx, contract_id: NodeId, entries: &mut Vec<DispatchEntry>) {
    let contract = match ctx.ast.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return,
    };

    // Walk all contracts in linearization for inherited public vars
    for &base_id in &contract.linearized_base_contracts {
        if let Some(ASTNode::ContractDefinition(base)) = ctx.ast.locate(base_id) {
            for &child_id in &base.children {
                if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(child_id) {
                    if !var.state_variable || var.visibility != StateVariableVisibility::Public {
                        continue;
                    }

                    // Parse the function_selector field (hex string like "18160ddd")
                    let selector = match &var.function_selector {
                        Some(sel_hex) => match parse_hex_selector(sel_hex) {
                            Some(s) => s,
                            None => continue,
                        },
                        None => continue,
                    };

                    let resolved_field = ctx.resolve_state_var_field_name(child_id, &var.name);
                    let getter_name = format_ident!("__get_{}", resolved_field);

                    // Determine getter params (mappings need key params)
                    let (param_count, param_types) = getter_param_types(ctx.ast, var.type_name);

                    // Resolve getter return type: walk through mapping/array to leaf value type
                    let getter_return_type = getter_leaf_type_string(ctx.ast, var.type_name)
                        .unwrap_or_else(|| var.type_string.clone());

                    let signature = format!("{}({})", var.name, param_types.join(","));
                    entries.push(DispatchEntry {
                        selector,
                        fn_name: getter_name,
                        param_count,
                        param_types,
                        param_node_ids: vec![],
                        has_return: true,
                        is_getter: true,
                        signature,
                        solidity_name: var.name.clone(),
                        return_types: vec![getter_return_type],
                    });
                }
            }
        }
    }
}

/// Generate public state variable getter methods.
pub fn codegen_getter_methods(ctx: &CodegenCtx, contract_id: NodeId) -> TokenStream {
    let contract = match ctx.ast.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return TokenStream::new(),
    };

    let mut getters = TokenStream::new();

    for &base_id in &contract.linearized_base_contracts {
        if let Some(ASTNode::ContractDefinition(base)) = ctx.ast.locate(base_id) {
            for &child_id in &base.children {
                if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(child_id) {
                    if !var.state_variable || var.visibility != StateVariableVisibility::Public {
                        continue;
                    }
                    // Skip if no function_selector (pre-0.6.8 or non-public)
                    if var.function_selector.is_none() {
                        continue;
                    }

                    // Constants are emitted as module-level const fns, not struct fields.
                    // Generate a getter that delegates to the const fn.
                    if var.constant {
                        let resolved_field = ctx.resolve_state_var_field_name(child_id, &var.name);
                        let getter_name = format_ident!("__get_{}", resolved_field);
                        let const_fn_name = format_ident!("{}", &var.name);
                        getters.extend(quote! {
                            pub fn #getter_name(&self) -> Value {
                                Self::#const_fn_name()
                            }
                        });
                        continue;
                    }

                    let resolved_field = ctx.resolve_state_var_field_name(child_id, &var.name);
                    let getter_name = format_ident!("__get_{}", resolved_field);
                    let field_name = format_ident!("{}", resolved_field);

                    let (access_kinds, _) = getter_access_kinds(ctx.ast, var.type_name);

                    if access_kinds.is_empty() {
                        // Simple getter (plain type)
                        getters.extend(quote! {
                            pub fn #getter_name(&self) -> Value {
                                self.#field_name.clone()
                            }
                        });
                    } else {
                        // Parameterized getter: mapping keys and/or array indices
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
                                GetterAccessKind::MappingKey(_) => {
                                    access_expr = quote! { mapping::value_mapping_get(&#access_expr, &#key) };
                                }
                                GetterAccessKind::ArrayIndex => {
                                    access_expr = quote! { array::value_array_get(&#access_expr, &#key, &mut sol_sym_engine::memory::Memory::default()).unwrap_or(Value::Default) };
                                }
                            }
                        }

                        getters.extend(quote! {
                            pub fn #getter_name(&self, #(#key_params),*) -> Value {
                                #access_expr
                            }
                        });
                    }
                }
            }
        }
    }

    getters
}

/// Check if a contract has a specific special function (receive/fallback).
fn has_special_function(ast: &ASTContext, contract_id: NodeId, kind: FunctionKind) -> bool {
    let contract = match ast.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return false,
    };

    for &base_id in &contract.linearized_base_contracts {
        if let Some(ASTNode::ContractDefinition(base)) = ast.locate(base_id) {
            for &child_id in &base.children {
                if let Some(ASTNode::FunctionDefinition(func)) = ast.locate(child_id) {
                    if func.kind == kind {
                        return true;
                    }
                }
            }
        }
    }

    false
}

/// Resolve struct field names for a parameter's type.
/// Returns Some(field_names) if the parameter has a struct type (possibly inside an array).
fn resolve_struct_field_names(ast: &ASTContext, param_id: NodeId) -> Option<Vec<String>> {
    let var = match ast.locate(param_id) {
        Some(ASTNode::VariableDeclaration(v)) => v,
        _ => return None,
    };

    // Resolve the base type, unwrapping arrays
    let mut type_id = match var.type_name {
        Some(id) => id,
        None => return None,
    };
    loop {
        match ast.locate(type_id) {
            Some(ASTNode::ArrayTypeName(at)) => {
                type_id = at.base_type;
            }
            Some(ASTNode::UserDefinedTypeName(udt)) => {
                let ref_id = udt.referenced_declaration;
                if ref_id > 0 {
                    if let Some(ASTNode::StructDefinition(sd)) = ast.locate(ref_id) {
                        let mut names = Vec::new();
                        for &member_id in &sd.members {
                            if let Some(ASTNode::VariableDeclaration(member)) = ast.locate(member_id) {
                                names.push(member.name.clone());
                            }
                        }
                        if !names.is_empty() {
                            return Some(names);
                        }
                    }
                }
                return None;
            }
            _ => return None,
        }
    }
}

/// Collect parameter count, type_strings, and node IDs from a ParameterList.
fn collect_param_types(ast: &ASTContext, params_id: NodeId) -> (usize, Vec<String>, Vec<NodeId>) {
    let pl = match ast.locate(params_id) {
        Some(ASTNode::ParameterList(pl)) => pl,
        _ => return (0, vec![], vec![]),
    };

    let mut types = Vec::new();
    let mut node_ids = Vec::new();
    for &param_id in &pl.parameters {
        if let Some(ASTNode::VariableDeclaration(var)) = ast.locate(param_id) {
            types.push(var.type_string.clone());
            node_ids.push(param_id);
        }
    }

    (types.len(), types, node_ids)
}

/// Determine getter parameters for a type (mappings need key params).
/// Getter access kind: mapping key lookup vs array index.
#[derive(Clone, Debug)]
enum GetterAccessKind {
    MappingKey(String), // type string of the key (e.g. "address", "uint256")
    ArrayIndex,         // always uint256 index
}

fn getter_param_types(ast: &ASTContext, type_name: Option<NodeId>) -> (usize, Vec<String>) {
    let (kinds, _) = getter_access_kinds(ast, type_name);
    let types: Vec<String> = kinds.iter().map(|k| match k {
        GetterAccessKind::MappingKey(t) => t.clone(),
        GetterAccessKind::ArrayIndex => "uint256".to_string(),
    }).collect();
    (types.len(), types)
}

/// Walk through mapping/array type nesting to find the leaf value type_string for a getter.
/// For `mapping(address => mapping(uint => uint256))`, returns `"uint256"`.
/// For `uint256[]`, returns `"uint256"`.
/// For plain `uint256`, returns `"uint256"`.
fn getter_leaf_type_string(ast: &ASTContext, type_name: Option<NodeId>) -> Option<String> {
    let mut current = type_name?;
    loop {
        match ast.locate(current) {
            Some(ASTNode::Mapping(m)) => {
                current = m.value_type;
            }
            Some(ASTNode::ArrayTypeName(arr)) => {
                current = arr.base_type;
            }
            Some(ASTNode::ElementaryTypeName(etn)) => {
                return Some(etn.type_base.type_string.clone());
            }
            Some(ASTNode::UserDefinedTypeName(udtn)) => {
                return Some(udtn.type_base.type_string.clone());
            }
            _ => return None,
        }
    }
}

/// Walk nested Mapping/ArrayTypeName nodes to collect the access pattern for a public getter.
fn getter_access_kinds(ast: &ASTContext, type_name: Option<NodeId>) -> (Vec<GetterAccessKind>, Option<NodeId>) {
    let tn_id = match type_name {
        Some(id) => id,
        None => return (vec![], None),
    };

    let mut kinds = Vec::new();
    let mut current = Some(tn_id);
    while let Some(id) = current {
        match ast.locate(id) {
            Some(ASTNode::Mapping(m)) => {
                // Get key type string
                let key_type = if let Some(ASTNode::ElementaryTypeName(etn)) = ast.locate(m.key_type) {
                    etn.name.clone()
                } else if let Some(ASTNode::UserDefinedTypeName(udtn)) = ast.locate(m.key_type) {
                    udtn.type_base.type_string.clone()
                } else {
                    "uint256".to_string()
                };
                kinds.push(GetterAccessKind::MappingKey(key_type));
                current = Some(m.value_type);
            }
            Some(ASTNode::ArrayTypeName(arr)) => {
                kinds.push(GetterAccessKind::ArrayIndex);
                current = Some(arr.base_type);
            }
            _ => {
                current = None;
            }
        }
    }

    (kinds, Some(tn_id))
}

/// Resolve a VariableDeclaration's type to its ABI canonical name using the AST.
///
/// This handles structs correctly by expanding them to `(field1_type,field2_type,...)`
/// instead of bare `"tuple"`. Falls back to `type_string_to_abi_canonical()` if
/// AST-based resolution fails.
pub(crate) fn resolve_abi_type_from_var(ast: &ASTContext, var_id: NodeId) -> String {
    if let Some(ASTNode::VariableDeclaration(var)) = ast.locate(var_id) {
        // Try AST-based resolution first
        if let Some(type_node) = solc_ast_rs::types::abi::resolve_type_name_for_abi(
            var.type_name,
            &var.type_string,
            ast,
        ) {
            if let Some(abi_type) = solc_ast_rs::types::abi::to_abi_encoded_type(&type_node, ast) {
                return solc_ast_rs::types::abi::abi_type_to_canonical_name(&abi_type);
            }
        }
        // Fallback to string-based
        type_string_to_abi_canonical(&var.type_string)
    } else {
        String::new()
    }
}

/// Collect ABI-canonical parameter type strings from a ParameterList.
/// Uses AST-aware resolution to properly expand struct types into tuples.
pub(crate) fn collect_abi_param_types(ast: &ASTContext, params_id: NodeId) -> Vec<String> {
    let pl = match ast.locate(params_id) {
        Some(ASTNode::ParameterList(pl)) => pl,
        _ => return vec![],
    };

    pl.parameters
        .iter()
        .map(|&param_id| resolve_abi_type_from_var(ast, param_id))
        .collect()
}

/// Convert a Solidity type_string to its ABI canonical form for selector computation.
pub(crate) fn type_string_to_abi_canonical(type_string: &str) -> String {
    let s = type_string.trim();

    // Strip data location qualifiers
    let s = s
        .replace(" memory", "")
        .replace(" storage ref", "")
        .replace(" storage pointer", "")
        .replace(" storage", "")
        .replace(" calldata", "");
    let s = s.trim();

    // Handle array types first: strip suffix, canonicalize base, re-add suffix
    if s.ends_with("[]") {
        let base = &s[..s.len() - 2];
        return format!("{}[]", type_string_to_abi_canonical(base));
    }
    if s.ends_with(']') {
        if let Some(bracket_pos) = s.rfind('[') {
            let base = &s[..bracket_pos];
            let size = &s[bracket_pos..];
            return format!("{}{}", type_string_to_abi_canonical(base), size);
        }
    }

    // Handle "contract X" -> "address"
    if s.starts_with("contract ") {
        return "address".to_string();
    }

    // Handle "enum X" -> "uint8"
    if s.starts_with("enum ") {
        return "uint8".to_string();
    }

    // Handle "struct X" -> "tuple" (simplified; full resolution would need struct field types)
    if s.starts_with("struct ") {
        return "tuple".to_string();
    }

    s.to_string()
}

/// Parse a hex selector string (e.g., "a9059cbb") into [u8; 4].
fn parse_hex_selector(hex: &str) -> Option<[u8; 4]> {
    let hex = hex.trim_start_matches("0x");
    if hex.len() != 8 {
        return None;
    }
    let bytes: Vec<u8> = (0..4)
        .filter_map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok())
        .collect();
    if bytes.len() == 4 {
        Some([bytes[0], bytes[1], bytes[2], bytes[3]])
    } else {
        None
    }
}

/// Generate AbiType constructor tokens using AST-aware resolution.
/// This properly resolves struct types to tuple types via the AST.
fn generate_abi_type_tokens_ast(ast: &ASTContext, param_node_ids: &[NodeId], type_strings: &[String]) -> Vec<TokenStream> {
    type_strings.iter().enumerate().map(|(i, ts)| {
        // Try AST-aware resolution first (properly expands structs to tuples)
        if i < param_node_ids.len() {
            let canonical = resolve_abi_type_from_var(ast, param_node_ids[i]);
            let fallback = type_string_to_abi_canonical(ts);
            if !canonical.is_empty() && canonical != fallback {
                // AST resolution produced a different (better) result — use it
                return type_string_to_abi_type_tokens(&canonical);
            }
        }
        type_string_to_abi_type_tokens(ts)
    }).collect()
}

/// Convert a Solidity type_string to AbiType constructor tokens.
fn type_string_to_abi_type_tokens(type_string: &str) -> TokenStream {
    let s = type_string.trim();

    // Strip storage/memory/calldata qualifiers
    let s = s
        .trim_end_matches(" memory")
        .trim_end_matches(" storage")
        .trim_end_matches(" calldata");

    // Handle array types FIRST (before stripping contract/enum/struct prefix)
    // Dynamic array: T[]
    if s.ends_with("[]") {
        let inner = &s[..s.len() - 2];
        let inner_tokens = type_string_to_abi_type_tokens(inner);
        return quote! { abi::AbiType::Array(Box::new(#inner_tokens)) };
    }
    // Fixed array: T[N]
    if s.ends_with(']') {
        if let Some(bracket_pos) = s.rfind('[') {
            let inner = &s[..bracket_pos];
            let size_str = &s[bracket_pos + 1..s.len() - 1];
            if let Ok(size) = size_str.parse::<usize>() {
                let inner_tokens = type_string_to_abi_type_tokens(inner);
                return quote! { abi::AbiType::FixedArray(Box::new(#inner_tokens), #size) };
            }
        }
    }

    // Handle tuple types: (type1,type2,...)
    if s.starts_with('(') && s.ends_with(')') {
        let inner = &s[1..s.len() - 1];
        // Split on commas, respecting nested parens
        let mut components = Vec::new();
        let mut depth = 0;
        let mut start = 0;
        for (i, ch) in inner.char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => depth -= 1,
                ',' if depth == 0 => {
                    components.push(inner[start..i].trim());
                    start = i + 1;
                }
                _ => {}
            }
        }
        components.push(inner[start..].trim());
        let component_tokens: Vec<TokenStream> = components
            .iter()
            .map(|c| type_string_to_abi_type_tokens(c))
            .collect();
        return quote! { abi::AbiType::Tuple(vec![#(#component_tokens),*]) };
    }

    // Now strip contract/struct/enum prefix
    let s = s
        .trim_start_matches("contract ")
        .trim_start_matches("struct ")
        .trim_start_matches("enum ");

    // Address
    if s == "address" || s == "address payable" {
        return quote! { abi::AbiType::Address };
    }

    // Bool
    if s == "bool" {
        return quote! { abi::AbiType::Bool };
    }

    // String
    if s == "string" {
        return quote! { abi::AbiType::String };
    }

    // Dynamic bytes
    if s == "bytes" {
        return quote! { abi::AbiType::Bytes };
    }

    // Fixed bytes: bytes1..bytes32
    if let Some(rest) = s.strip_prefix("bytes") {
        if let Ok(n) = rest.parse::<u8>() {
            if (1..=32).contains(&n) {
                return quote! { abi::AbiType::FixedBytes(#n) };
            }
        }
    }

    // uint types
    if let Some(rest) = s.strip_prefix("uint") {
        let bits: u16 = if rest.is_empty() { 256 } else { rest.parse().unwrap_or(256) };
        return quote! { abi::AbiType::Uint(#bits) };
    }

    // int types
    if let Some(rest) = s.strip_prefix("int") {
        let bits: u16 = if rest.is_empty() { 256 } else { rest.parse().unwrap_or(256) };
        return quote! { abi::AbiType::Int(#bits) };
    }

    // Fallback: contract/struct/enum names that didn't match above → Address for contracts
    if type_string.contains("contract ") {
        return quote! { abi::AbiType::Address };
    }
    if type_string.contains("enum ") {
        return quote! { abi::AbiType::Uint(8u16) };
    }

    // Fallback: treat as uint256 (covers user-defined types, etc.)
    quote! { abi::AbiType::Uint(256) }
}

/// Check if a bodiless function (from an interface or abstract contract) matches a public
/// state variable getter in the current contract's linearization. If so, return a TokenStream
/// that delegates to the getter method instead of generating a "not implemented" stub.
///
/// In Solidity, `mapping(address => uint) public foo` auto-generates `function foo(address) external view returns (uint)`.
/// When an interface declares the same function signature, the state variable satisfies it.
/// Our codegen generates `__get_foo(key)` methods for these getters, so we delegate to them.
pub fn generate_getter_delegation(
    ast: &ASTContext,
    contract_id: NodeId,
    func_name: &str,
    func_params_id: NodeId,
) -> Option<TokenStream> {
    let contract = match ast.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return None,
    };

    // Walk all contracts in linearization looking for a matching public state variable
    for &base_id in &contract.linearized_base_contracts {
        if let Some(ASTNode::ContractDefinition(base)) = ast.locate(base_id) {
            for &child_id in &base.children {
                if let Some(ASTNode::VariableDeclaration(var)) = ast.locate(child_id) {
                    if !var.state_variable
                        || var.visibility != StateVariableVisibility::Public
                        || var.name != func_name
                    {
                        continue;
                    }

                    // Found a matching public state variable! Generate delegation to __get_xxx
                    let field_name = names::to_rust_field_name(&var.name);
                    let getter_name = format_ident!("__get_{}", field_name);

                    // Collect the function parameter names to forward to the getter
                    let mut param_names = Vec::new();
                    if let Some(ASTNode::ParameterList(pl)) = ast.locate(func_params_id) {
                        for (i, &param_id) in pl.parameters.iter().enumerate() {
                            if let Some(ASTNode::VariableDeclaration(pvar)) = ast.locate(param_id) {
                                let name = if pvar.name.is_empty() {
                                    format_ident!("_param_{}", param_id as u64)
                                } else {
                                    format_ident!("{}", names::to_rust_ident(&pvar.name))
                                };
                                param_names.push(name);
                            } else {
                                param_names.push(format_ident!("_param_{}", i));
                            }
                        }
                    }

                    if param_names.is_empty() {
                        return Some(quote! {
                            return Ok(self.#getter_name());
                        });
                    } else {
                        return Some(quote! {
                            return Ok(self.#getter_name(#(#param_names),*));
                        });
                    }
                }
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_hex_selector() {
        assert_eq!(parse_hex_selector("a9059cbb"), Some([0xa9, 0x05, 0x9c, 0xbb]));
        assert_eq!(parse_hex_selector("0xa9059cbb"), Some([0xa9, 0x05, 0x9c, 0xbb]));
        assert_eq!(parse_hex_selector(""), None);
        assert_eq!(parse_hex_selector("a905"), None);
    }

    #[test]
    fn test_type_string_to_abi_type_tokens() {
        // Ensure these don't panic
        let _ = type_string_to_abi_type_tokens("uint256");
        let _ = type_string_to_abi_type_tokens("address");
        let _ = type_string_to_abi_type_tokens("bool");
        let _ = type_string_to_abi_type_tokens("bytes32");
        let _ = type_string_to_abi_type_tokens("uint256[]");
        let _ = type_string_to_abi_type_tokens("address[10]");
        let _ = type_string_to_abi_type_tokens("string");
    }
}
