//! Typed proxy generation for transpiled contracts.
//!
//! For each non-abstract, non-interface, non-library contract that gets a dispatch table,
//! generates a `{Name}Api` struct implementing `ContractApi` with typed methods
//! that return `CallBuilder` for fluent call chains.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use solc_ast_rs::ast::node_id::NodeId;
use solc_ast_rs::ContractKind;

use solc_ast_rs::ast::context::ASTContext;

use crate::codegen::CodegenCtx;
use crate::dispatch::{self, DispatchEntry};
use crate::names;

/// Generate a typed proxy struct for a contract.
///
/// Returns `{Name}Api` struct + `ContractApi` impl + method impls, or empty
/// if the contract shouldn't have a proxy (abstract/interface/library).
pub fn codegen_proxy(ctx: &CodegenCtx, contract_id: NodeId) -> TokenStream {
    let contract = match ctx.ast.locate(contract_id) {
        Some(solc_ast_rs::ast::nodes::ASTNode::ContractDefinition(c)) => c,
        _ => return TokenStream::new(),
    };

    // Skip interfaces, libraries, and abstract contracts
    if contract.kind == ContractKind::Interface
        || contract.kind == ContractKind::Library
        || contract.is_abstract
    {
        return TokenStream::new();
    }

    let struct_name = format_ident!("{}", names::to_rust_struct_name(&contract.name));
    let api_name = format_ident!("{}Api", names::to_rust_struct_name(&contract.name));

    // Collect dispatch entries (same as dispatch table generation)
    let mut entries = Vec::new();
    dispatch::collect_function_entries(ctx, contract_id, &mut entries);
    dispatch::collect_getter_entries(ctx, contract_id, &mut entries);

    // Deduplicate by selector (same logic as dispatch table)
    {
        let mut seen: std::collections::HashMap<[u8; 4], usize> = std::collections::HashMap::new();
        let mut deduped: Vec<DispatchEntry> = Vec::new();
        for entry in entries {
            if let Some(&existing_idx) = seen.get(&entry.selector) {
                if entry.is_getter && !deduped[existing_idx].is_getter {
                    deduped[existing_idx] = entry;
                }
            } else {
                seen.insert(entry.selector, deduped.len());
                deduped.push(entry);
            }
        }
        entries = deduped;
    }

    if entries.is_empty() {
        return TokenStream::new();
    }

    // Generate methods and signature constants
    let mut methods = Vec::new();
    let mut sig_constants = Vec::new();
    let mut seen_method_names = std::collections::HashSet::new();

    for entry in &entries {
        // Use snake_case for method name based on Solidity name
        let method_name_str = names::to_rust_fn_name(&entry.solidity_name);

        // Skip duplicates (can happen with overloads)
        if !seen_method_names.insert(method_name_str.clone()) {
            // Append param count for disambiguation
            let disambiguated = format!("{}_{}", method_name_str, entry.param_count);
            if !seen_method_names.insert(disambiguated.clone()) {
                continue;
            }
            let method_name = format_ident!("{}", disambiguated);
            methods.push(generate_proxy_method(&method_name, entry, ctx.ast));
            sig_constants.push(generate_sig_constant(&disambiguated, entry, ctx.ast));
            continue;
        }

        let method_name = format_ident!("{}", method_name_str);
        methods.push(generate_proxy_method(&method_name, entry, ctx.ast));
        sig_constants.push(generate_sig_constant(&method_name_str, entry, ctx.ast));
    }

    quote! {
        pub struct #api_name {
            pub addr: alloy_primitives::Address,
        }

        impl recon_transpile::dsl::ContractApi for #api_name {
            type Handler = #struct_name;

            fn at(addr: alloy_primitives::Address) -> Self {
                Self { addr }
            }

            fn address(&self) -> alloy_primitives::Address {
                self.addr
            }
        }

        impl #api_name {
            #(#sig_constants)*
            #(#methods)*
        }
    }
}

/// Map a single Solidity return type_string to a Rust type for `TypedCallBuilder<T>`.
///
/// Handles all Solidity types including dynamic arrays, fixed arrays, structs, etc.
fn return_type_token_single(type_string: &str) -> Option<TokenStream> {
    let s = type_string.trim();

    // Strip data location qualifiers
    let s = s
        .replace(" memory", "")
        .replace(" storage ref", "")
        .replace(" storage pointer", "")
        .replace(" storage", "")
        .replace(" calldata", "");
    let s = s.trim();

    // Address types (including contract X)
    if s == "address" || s == "address payable" || s.starts_with("contract ") {
        return Some(quote! { alloy_primitives::Address });
    }

    // Bool
    if s == "bool" {
        return Some(quote! { bool });
    }

    // String
    if s == "string" {
        return Some(quote! { String });
    }

    // Dynamic bytes
    if s == "bytes" {
        return Some(quote! { Vec<u8> });
    }

    // Fixed bytes: bytes1..bytes32 → U256
    if let Some(rest) = s.strip_prefix("bytes") {
        if let Ok(n) = rest.parse::<u8>() {
            if (1..=32).contains(&n) {
                return Some(quote! { U256 });
            }
        }
    }

    // Signed int
    if let Some(rest) = s.strip_prefix("int") {
        if rest.is_empty() || rest.parse::<u16>().is_ok() {
            return Some(quote! { I256 });
        }
    }

    // Unsigned int
    if let Some(rest) = s.strip_prefix("uint") {
        if rest.is_empty() || rest.parse::<u16>().is_ok() {
            return Some(quote! { U256 });
        }
    }

    // Enum → U256
    if s.starts_with("enum ") {
        return Some(quote! { U256 });
    }

    // Function type → bytes24, represented as U256 (like bytesN)
    if s == "function" {
        return Some(quote! { U256 });
    }

    // Fixed-size arrays T[N] → Vec<ElementType> (decoded via abi_type_override with FixedArray)
    if s.ends_with(']') && !s.ends_with("[]") {
        if let Some(bracket_pos) = s.rfind('[') {
            let inner = &s[..bracket_pos];
            let size_str = &s[bracket_pos + 1..s.len() - 1];
            if size_str.parse::<usize>().is_ok() {
                // Map inner type to Vec<InnerType>
                if let Some(inner_type) = return_type_token_single(inner) {
                    return Some(quote! { Vec<#inner_type> });
                }
            }
        }
    }

    // Dynamic arrays T[] — recurse into inner type
    if s.ends_with("[]") {
        let inner = &s[..s.len() - 2];
        // struct[] and nested arrays (T[][], T[N][]) → Value (decoded via abi_type_override)
        if inner.starts_with("struct ")
            || inner.ends_with("[]")
            || (inner.ends_with(']') && !inner.ends_with("[]"))
        {
            return Some(quote! { Value });
        }
        // For primitive inner types, try to resolve recursively and wrap in Vec
        if let Some(inner_type) = return_type_token_single(inner) {
            return Some(quote! { Vec<#inner_type> });
        }
        return None;
    }

    // Struct types → use the generated Returns newtype for ABI decoding
    if s.starts_with("struct ") {
        let struct_name = s.strip_prefix("struct ").unwrap();
        // Handle qualified names like "ContractName.StructName"
        // Use only the short struct name — the struct module is always a sibling
        // in the same file, so ContractName:: prefix is not a valid Rust path.
        let parts: Vec<&str> = struct_name.split('.').collect();
        let short_name = parts.last().unwrap_or(&struct_name);
        let mod_name = format_ident!("{}", names::to_rust_struct_name(short_name));
        return Some(quote! { #mod_name::Returns });
    }

    // Other complex types → can't decode without field schema
    None
}

/// Generate ABI type tokens for a single return type string.
/// Used by `return_abi_override_tokens` to build the override vector.
fn return_abi_type_tokens_single(type_string: &str) -> Option<TokenStream> {
    let s = type_string.trim();

    // Strip data location qualifiers
    let s = s
        .replace(" memory", "")
        .replace(" storage ref", "")
        .replace(" storage pointer", "")
        .replace(" storage", "")
        .replace(" calldata", "");
    let s = s.trim();

    // Address types
    if s == "address" || s == "address payable" || s.starts_with("contract ") {
        return Some(quote! { sol_sym_engine::abi::AbiType::Address });
    }

    // Bool
    if s == "bool" {
        return Some(quote! { sol_sym_engine::abi::AbiType::Bool });
    }

    // String
    if s == "string" {
        return Some(quote! { sol_sym_engine::abi::AbiType::String });
    }

    // Dynamic bytes
    if s == "bytes" {
        return Some(quote! { sol_sym_engine::abi::AbiType::Bytes });
    }

    // Fixed bytes
    if let Some(rest) = s.strip_prefix("bytes") {
        if let Ok(n) = rest.parse::<u8>() {
            if (1..=32).contains(&n) {
                return Some(quote! { sol_sym_engine::abi::AbiType::FixedBytes(#n) });
            }
        }
    }

    // Signed int
    if let Some(rest) = s.strip_prefix("int") {
        if rest.is_empty() || rest.parse::<u16>().is_ok() {
            let bits: u16 = if rest.is_empty() { 256 } else { rest.parse().unwrap_or(256) };
            return Some(quote! { sol_sym_engine::abi::AbiType::Int(#bits) });
        }
    }

    // Unsigned int
    if let Some(rest) = s.strip_prefix("uint") {
        if rest.is_empty() || rest.parse::<u16>().is_ok() {
            let bits: u16 = if rest.is_empty() { 256 } else { rest.parse().unwrap_or(256) };
            return Some(quote! { sol_sym_engine::abi::AbiType::Uint(#bits) });
        }
    }

    // Enum → uint8
    if s.starts_with("enum ") {
        return Some(quote! { sol_sym_engine::abi::AbiType::Uint(8u16) });
    }

    // Function type → bytes24
    if s == "function" {
        return Some(quote! { sol_sym_engine::abi::AbiType::Function });
    }

    // Fixed-size arrays T[N]
    if s.ends_with(']') && !s.ends_with("[]") {
        if let Some(bracket_pos) = s.rfind('[') {
            let inner = &s[..bracket_pos];
            let size_str = &s[bracket_pos + 1..s.len() - 1];
            if let Ok(size) = size_str.parse::<usize>() {
                if let Some(inner_abi) = return_abi_type_tokens_single(inner) {
                    return Some(quote! {
                        sol_sym_engine::abi::AbiType::FixedArray(Box::new(#inner_abi), #size)
                    });
                }
            }
        }
    }

    // Dynamic arrays
    if s.ends_with("[]") {
        let inner = &s[..s.len() - 2];
        if let Some(inner_abi) = return_abi_type_tokens_single(inner) {
            return Some(quote! {
                sol_sym_engine::abi::AbiType::Array(Box::new(#inner_abi))
            });
        }
        return None;
    }

    // Struct → Tuple of field types (handled via Returns::abi_types(), no override needed)
    if s.starts_with("struct ") {
        return None; // Struct Returns type handles its own ABI types
    }

    None
}

/// Check if the return types need an ABI type override (i.e., the default T::abi_types()
/// wouldn't match the Solidity ABI encoding).
fn needs_abi_override(entry: &DispatchEntry) -> bool {
    for ts in &entry.return_types {
        if type_needs_abi_override(ts) {
            return true;
        }
    }
    false
}

/// Check if a single type string needs an ABI type override.
fn type_needs_abi_override(type_string: &str) -> bool {
    let s = type_string.trim()
        .replace(" memory", "")
        .replace(" storage ref", "")
        .replace(" storage pointer", "")
        .replace(" storage", "")
        .replace(" calldata", "");
    let s = s.trim();

    // Fixed arrays always need override (Vec doesn't know the size)
    if s.ends_with(']') && !s.ends_with("[]") {
        return true;
    }

    // Dynamic arrays: check if inner type needs override or is a nested array/struct
    if s.ends_with("[]") {
        let inner = &s[..s.len() - 2];
        // struct[] needs override (Value doesn't know the tuple schema)
        if inner.starts_with("struct ") {
            return true;
        }
        // Nested arrays (T[][]) need override since no direct AbiReturn for Vec<Vec<T>>
        if inner.ends_with("[]") || (inner.ends_with(']') && !inner.ends_with("[]")) {
            return true;
        }
    }

    false
}

/// Build the ABI type override tokens for entries that need it.
fn return_abi_override_tokens(entry: &DispatchEntry) -> Option<TokenStream> {
    if !needs_abi_override(entry) {
        return None;
    }

    let abi_tokens: Vec<Option<TokenStream>> = entry.return_types.iter()
        .map(|ts| return_abi_type_tokens_single(ts))
        .collect();

    // All must be resolvable for the override to work
    if abi_tokens.iter().any(|t| t.is_none()) {
        return None;
    }

    let types: Vec<TokenStream> = abi_tokens.into_iter().map(|t| t.unwrap()).collect();
    Some(quote! { vec![#(#types),*] })
}

/// Build the return type TokenStream for a dispatch entry.
/// - 0 returns → `()`
/// - 1 return → the single mapped type
/// - N returns → tuple if all elements have AbiReturn impls, else `Vec<u8>`
///
/// AbiReturn uses proper `abi_decode` which handles dynamic types (string, bytes)
/// inside tuples correctly via offset-based encoding.
fn return_type_tokens(entry: &DispatchEntry) -> TokenStream {
    if entry.return_types.is_empty() {
        return quote! { () };
    }
    if entry.return_types.len() == 1 {
        return return_type_token_single(&entry.return_types[0])
            .unwrap_or_else(|| quote! { Vec<u8> });
    }
    // Multiple returns: build a tuple if all elements are decodable via AbiReturn.
    // AbiReturn handles dynamic types (string, bytes) properly inside tuples.
    let elements: Vec<Option<TokenStream>> = entry.return_types.iter()
        .map(|t| return_type_token_single(t))
        .collect();
    if elements.iter().all(|e| e.is_some()) {
        let types: Vec<TokenStream> = elements.into_iter().map(|e| e.unwrap()).collect();
        quote! { (#(#types),*) }
    } else {
        // At least one element can't be decoded → raw bytes
        quote! { Vec<u8> }
    }
}

/// Generate a `pub const SIG_<NAME>: &str` constant for a dispatch entry.
fn generate_sig_constant(method_name_str: &str, entry: &DispatchEntry, ast: &ASTContext) -> TokenStream {
    let abi_param_types: Vec<String> = if !entry.param_node_ids.is_empty() {
        entry
            .param_node_ids
            .iter()
            .map(|&var_id| dispatch::resolve_abi_type_from_var(ast, var_id))
            .collect()
    } else {
        entry
            .param_types
            .iter()
            .map(|ts| dispatch::type_string_to_abi_canonical(ts))
            .collect()
    };
    let signature = format!(
        "{}({})",
        entry.solidity_name,
        abi_param_types.join(",")
    );
    let const_name = format_ident!("SIG_{}", method_name_str.to_uppercase());
    quote! {
        pub const #const_name: &'static str = #signature;
    }
}

/// Generate a single proxy method for a dispatch entry.
fn generate_proxy_method(method_name: &proc_macro2::Ident, entry: &DispatchEntry, ast: &ASTContext) -> TokenStream {
    // Build ABI signature using AST-aware resolution when param_node_ids are available,
    // falling back to string-based for getter entries without node IDs.
    let abi_param_types: Vec<String> = if !entry.param_node_ids.is_empty() {
        entry
            .param_node_ids
            .iter()
            .map(|&var_id| dispatch::resolve_abi_type_from_var(ast, var_id))
            .collect()
    } else {
        entry
            .param_types
            .iter()
            .map(|ts| dispatch::type_string_to_abi_canonical(ts))
            .collect()
    };
    let signature = format!(
        "{}({})",
        entry.solidity_name,
        abi_param_types.join(",")
    );

    let ret_type = return_type_tokens(entry);
    let abi_override = return_abi_override_tokens(entry);

    // Choose constructor: with_abi_types when override is needed, new otherwise
    let builder_constructor = if let Some(ref override_tokens) = abi_override {
        quote! {
            recon_transpile::dsl::TypedCallBuilder::with_abi_types(
                __cb,
                #override_tokens,
            )
        }
    } else {
        quote! {
            recon_transpile::dsl::TypedCallBuilder::new(__cb)
        }
    };

    if entry.param_count == 0 {
        quote! {
            pub fn #method_name(&self) -> recon_transpile::dsl::TypedCallBuilder<#ret_type> {
                let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, #signature);
                #builder_constructor
            }
        }
    } else {
        // Generate typed parameters
        let mut params = Vec::new();
        let mut arg_conversions = Vec::new();

        for (i, ts) in entry.param_types.iter().enumerate() {
            let param_name = format_ident!("p{}", i);
            let (param_type, conversion) = proxy_param_type_and_conversion(ts, &param_name);
            params.push(quote! { #param_name: #param_type });
            arg_conversions.push(conversion);
        }

        quote! {
            pub fn #method_name(&self, #(#params),*) -> recon_transpile::dsl::TypedCallBuilder<#ret_type> {
                let __cb = recon_transpile::dsl::CallBuilder::new(self.addr, #signature)
                    .args(vec![#(#arg_conversions),*]);
                #builder_constructor
            }
        }
    }
}

/// Map a Solidity type_string to (Rust proxy param type, conversion to Value).
fn proxy_param_type_and_conversion(
    type_string: &str,
    param_name: &proc_macro2::Ident,
) -> (TokenStream, TokenStream) {
    let canonical = dispatch::type_string_to_abi_canonical(type_string);
    let s = canonical.as_str();

    // Arrays, tuples, structs — accept Value (must check before elementary types)
    if s.ends_with("[]") || s.ends_with(']') || s.starts_with('(') || type_string.starts_with("struct ") {
        return (
            quote! { Value },
            quote! { #param_name },
        );
    }

    // Address types
    if s == "address" || s == "address payable" || type_string.starts_with("contract ") {
        return (
            quote! { alloy_primitives::Address },
            quote! { #param_name.into_value() },
        );
    }

    // Bool
    if s == "bool" {
        return (
            quote! { bool },
            quote! { #param_name.into_value() },
        );
    }

    // String
    if s == "string" {
        return (
            quote! { String },
            quote! { #param_name.into_value() },
        );
    }

    // Dynamic bytes
    if s == "bytes" {
        return (
            quote! { Vec<u8> },
            quote! { #param_name.into_value() },
        );
    }

    // Fixed bytes: bytes1..bytes32
    if let Some(rest) = s.strip_prefix("bytes") {
        if let Ok(n) = rest.parse::<u8>() {
            if (1..=32).contains(&n) {
                let n_usize = n as usize;
                return (
                    quote! { [u8; #n_usize] },
                    quote! { sol_sym_engine::value::Value::fixed_bytes(#n, &#param_name) },
                );
            }
        }
    }

    // Signed int types
    if let Some(rest) = s.strip_prefix("int") {
        if !rest.starts_with('e') {
            // not "interface"
            let _bits: u16 = if rest.is_empty() { 256 } else { rest.parse().unwrap_or(256) };
            return (
                quote! { I256 },
                quote! { #param_name.into_value() },
            );
        }
    }

    // Unsigned int types
    if let Some(rest) = s.strip_prefix("uint") {
        let _bits: u16 = if rest.is_empty() { 256 } else { rest.parse().unwrap_or(256) };
        return (
            quote! { U256 },
            quote! { #param_name.into_value() },
        );
    }

    // Fallback: arrays, structs, tuples — accept Value
    (
        quote! { Value },
        quote! { #param_name },
    )
}
