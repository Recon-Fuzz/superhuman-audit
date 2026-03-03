//! Typed proxy generation for transpiled contracts.
//!
//! For each non-abstract, non-interface, non-library contract that gets a dispatch table,
//! generates a `{Name}Api` struct implementing `ContractApi` with typed methods
//! that return `CallBuilder` for fluent call chains.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use solc_ast_rs::ast::node_id::NodeId;
use solc_ast_rs::ContractKind;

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

    // Generate methods
    let mut methods = Vec::new();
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
            methods.push(generate_proxy_method(&method_name, entry));
            continue;
        }

        let method_name = format_ident!("{}", method_name_str);
        methods.push(generate_proxy_method(&method_name, entry));
    }

    quote! {
        pub struct #api_name {
            pub addr: Address,
        }

        impl recon_transpile::dsl::ContractApi for #api_name {
            type Handler = #struct_name;

            fn at(addr: Address) -> Self {
                Self { addr }
            }

            fn address(&self) -> Address {
                self.addr
            }
        }

        impl #api_name {
            #(#methods)*
        }
    }
}

/// Generate a single proxy method for a dispatch entry.
fn generate_proxy_method(method_name: &proc_macro2::Ident, entry: &DispatchEntry) -> TokenStream {
    // Build ABI signature using original Solidity name + canonical param types
    let abi_param_types: Vec<String> = entry
        .param_types
        .iter()
        .map(|ts| dispatch::type_string_to_abi_canonical(ts))
        .collect();
    let signature = format!(
        "{}({})",
        entry.solidity_name,
        abi_param_types.join(",")
    );

    if entry.param_count == 0 {
        quote! {
            pub fn #method_name(&self) -> recon_transpile::dsl::CallBuilder {
                recon_transpile::dsl::CallBuilder::new(self.addr, #signature)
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
            pub fn #method_name(&self, #(#params),*) -> recon_transpile::dsl::CallBuilder {
                recon_transpile::dsl::CallBuilder::new(self.addr, #signature)
                    .args(vec![#(#arg_conversions),*])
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

    // Address types
    if s == "address" || s == "address payable" || type_string.starts_with("contract ") {
        return (
            quote! { Address },
            quote! { sol_sym_engine::value::IntoValue::into_value(#param_name) },
        );
    }

    // Bool
    if s == "bool" {
        return (
            quote! { bool },
            quote! { sol_sym_engine::value::IntoValue::into_value(#param_name) },
        );
    }

    // String
    if s == "string" {
        return (
            quote! { String },
            quote! { sol_sym_engine::value::IntoValue::into_value(#param_name) },
        );
    }

    // Dynamic bytes
    if s == "bytes" {
        return (
            quote! { Vec<u8> },
            quote! { sol_sym_engine::value::IntoValue::into_value(#param_name) },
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
                quote! { sol_sym_engine::value::IntoValue::into_value(#param_name) },
            );
        }
    }

    // Unsigned int types
    if let Some(rest) = s.strip_prefix("uint") {
        let _bits: u16 = if rest.is_empty() { 256 } else { rest.parse().unwrap_or(256) };
        return (
            quote! { U256 },
            quote! { sol_sym_engine::value::IntoValue::into_value(#param_name) },
        );
    }

    // Fallback: arrays, structs, tuples — accept Value
    (
        quote! { Value },
        quote! { #param_name },
    )
}
