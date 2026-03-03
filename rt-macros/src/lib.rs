//! Proc macros for `#[rt_contract]` — lets users write attack contracts in pure Rust
//! with auto-generated dispatch tables and typed API proxies.

use heck::ToSnakeCase;
use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::{parse_macro_input, Ident, ImplItem, ItemImpl, ItemStruct, Type};
use tiny_keccak::{Hasher, Keccak};

/// Compute the 4-byte function selector from a signature string.
fn keccak_selector(sig: &str) -> [u8; 4] {
    let mut hasher = Keccak::v256();
    let mut output = [0u8; 32];
    hasher.update(sig.as_bytes());
    hasher.finalize(&mut output);
    [output[0], output[1], output[2], output[3]]
}

/// Extract the inner type T from `EngineResult<T>`. Falls back to `()`.
fn extract_engine_result_inner(ty: &Type) -> Type {
    if let Type::Path(tp) = ty {
        if let Some(seg) = tp.path.segments.last() {
            let name = seg.ident.to_string();
            if name == "EngineResult" || name == "Result" {
                if let syn::PathArguments::AngleBracketed(args) = &seg.arguments {
                    if let Some(syn::GenericArgument::Type(inner)) = args.args.first() {
                        return inner.clone();
                    }
                }
            }
        }
    }
    // Default: treat as ()
    syn::parse_quote!(())
}

/// Map a Rust type to its ABI type string for selector computation.
fn rust_type_to_abi(ty: &Type) -> Option<String> {
    let s = quote!(#ty).to_string().replace(' ', "");
    match s.as_str() {
        "Address" => Some("address".into()),
        "U256" => Some("uint256".into()),
        "I256" => Some("int256".into()),
        "bool" => Some("bool".into()),
        "String" => Some("string".into()),
        "Vec<u8>" => Some("bytes".into()),
        "[u8;4]" => Some("bytes4".into()),
        "[u8;20]" => Some("bytes20".into()),
        "[u8;32]" => Some("bytes32".into()),
        "u64" => Some("uint256".into()),
        "u128" => Some("uint256".into()),
        _ => None,
    }
}

/// Attribute macro for struct definitions.
/// Adds `#[derive(Clone, serde::Serialize, serde::Deserialize)]` if not present.
#[proc_macro_attribute]
pub fn rt_contract(attr: TokenStream, item: TokenStream) -> TokenStream {
    let _ = attr; // no args used on struct

    // Try parsing as impl block first
    if let Ok(impl_block) = syn::parse::<ItemImpl>(item.clone()) {
        return expand_impl(impl_block).into();
    }

    // Otherwise parse as struct
    let input = parse_macro_input!(item as ItemStruct);
    expand_struct(input).into()
}

/// Expand struct: just add derives.
fn expand_struct(input: ItemStruct) -> TokenStream2 {
    let vis = &input.vis;
    let name = &input.ident;
    let generics = &input.generics;
    let fields = &input.fields;
    let attrs: Vec<_> = input.attrs.iter().collect();

    quote! {
        #(#attrs)*
        #[derive(Clone, serde::Serialize, serde::Deserialize)]
        #vis struct #name #generics #fields
    }
}

/// Information about a method for dispatch generation.
struct MethodInfo {
    name: String,
    fn_ident: Ident,
    abi_signature: String,
    selector: [u8; 4],
    /// Parameters excluding &mut self and ctx: &mut ExecCtx
    user_params: Vec<(Ident, Type)>,
    /// ABI type strings for parameter decoding (parsed from sig override or auto-mapped)
    abi_param_strs: Vec<String>,
    /// Whether this method has a return type (not -> () or -> EngineResult<()>)
    has_return: bool,
    /// The inner type T from EngineResult<T> (used for TypedCallBuilder<T>)
    return_inner_type: TokenStream2,
    /// Special: "receive", "fallback", or "normal"
    kind: MethodKind,
}

#[derive(PartialEq)]
enum MethodKind {
    Normal,
    Receive,
    Fallback,
    Constructor,
}

fn expand_impl(impl_block: ItemImpl) -> TokenStream2 {
    let self_ty = &impl_block.self_ty;
    let struct_name = match self_ty.as_ref() {
        Type::Path(tp) => tp.path.segments.last().map(|s| s.ident.clone()),
        _ => None,
    };
    let struct_name = match struct_name {
        Some(n) => n,
        None => {
            return syn::Error::new_spanned(self_ty, "rt_contract: expected a named type")
                .to_compile_error()
        }
    };

    let api_name = format_ident!("{}Api", struct_name);

    // Collect method info
    let mut method_infos = Vec::new();
    for item in &impl_block.items {
        if let ImplItem::Fn(method) = item {
            let fn_name = method.sig.ident.to_string();

            // Skip `new` (constructor in Rust sense)
            if fn_name == "new" {
                continue;
            }

            // Check for #[sig("...")] override
            let sig_override = method.attrs.iter().find_map(|attr| {
                if attr.path().is_ident("sig") {
                    attr.parse_args::<syn::LitStr>().ok().map(|s| s.value())
                } else {
                    None
                }
            });

            // Determine special kinds
            let kind = if fn_name == "__constructor" {
                MethodKind::Constructor
            } else if fn_name == "on_receive" {
                MethodKind::Receive
            } else if fn_name == "on_fallback" {
                MethodKind::Fallback
            } else if sig_override.is_some() {
                // Explicitly marked for dispatch
                MethodKind::Normal
            } else {
                // No #[sig] and not a special method — skip (internal helper)
                continue;
            };

            // Collect user params (skip &mut self, skip ctx: &mut ExecCtx)
            let mut user_params = Vec::new();
            for input in method.sig.inputs.iter() {
                match input {
                    syn::FnArg::Receiver(_) => continue,
                    syn::FnArg::Typed(pat_ty) => {
                        // Skip ctx: &mut ExecCtx
                        let ty_str = quote!(#pat_ty.ty).to_string();
                        if ty_str.contains("ExecCtx") {
                            continue;
                        }
                        // Check if this is ctx by pattern name
                        if let syn::Pat::Ident(pi) = pat_ty.pat.as_ref() {
                            if pi.ident == "ctx" {
                                continue;
                            }
                        }
                        if let syn::Pat::Ident(pi) = pat_ty.pat.as_ref() {
                            user_params
                                .push((pi.ident.clone(), pat_ty.ty.as_ref().clone()));
                        }
                    }
                }
            }

            // Build ABI signature and collect ABI param type strings
            let (abi_sig, abi_param_strs) = if let Some(ref override_sig) = sig_override {
                // Parse param types from the override signature: "name(type1,type2,...)"
                // Handles nested tuples like (bool,address,uint256[])
                let param_str = override_sig
                    .find('(').and_then(|start| override_sig.rfind(')').map(|end| &override_sig[start+1..end]))
                    .unwrap_or("");
                let param_types = split_abi_params(param_str);
                (override_sig.clone(), param_types)
            } else {
                let abi_params: Vec<String> = user_params
                    .iter()
                    .filter_map(|(_, ty)| rust_type_to_abi(ty))
                    .collect();
                let sig = format!("{}({})", fn_name, abi_params.join(","));
                (sig, abi_params)
            };

            let selector = keccak_selector(&abi_sig);

            // Extract inner type T from EngineResult<T>
            let (has_return, return_inner_type) = match &method.sig.output {
                syn::ReturnType::Default => (false, quote!(())),
                syn::ReturnType::Type(_, ty) => {
                    let inner = extract_engine_result_inner(ty);
                    let ty_str = quote!(#inner).to_string().replace(' ', "");
                    if ty_str == "()" {
                        (false, quote!(()))
                    } else {
                        (true, quote!(#inner))
                    }
                }
            };

            method_infos.push(MethodInfo {
                name: fn_name.clone(),
                fn_ident: method.sig.ident.clone(),
                abi_param_strs,
                abi_signature: abi_sig,
                selector,
                user_params,
                has_return,
                return_inner_type,
                kind,
            });
        }
    }

    // Generate dispatch match arms
    let mut match_arms = Vec::new();
    let mut receive_arm = None;
    let mut fallback_arm = None;

    for info in &method_infos {
        let fn_ident = &info.fn_ident;
        let [a, b, c, d] = info.selector;

        match info.kind {
            MethodKind::Receive => {
                if info.user_params.is_empty() {
                    receive_arm = Some(quote! {
                        if __calldata.is_empty() {
                            self.#fn_ident(ctx)?;
                            return Ok(vec![]);
                        }
                    });
                }
            }
            MethodKind::Fallback => {
                fallback_arm = Some(quote! {
                    self.#fn_ident(ctx)?;
                    Ok(vec![])
                });
            }
            MethodKind::Constructor => {}
            MethodKind::Normal => {
                let ret_inner = &info.return_inner_type;
                let ret_type_str = quote!(#ret_inner).to_string().replace(' ', "");
                let is_value_return = ret_type_str == "Value";
                // For Value returns, encode directly; for concrete types, convert via IntoValue first
                let encode_result = if is_value_return {
                    quote! { Ok(sol_sym_engine::abi::abi_encode_return(&__result)) }
                } else {
                    quote! {
                        let __val = sol_sym_engine::value::IntoValue::into_value(__result);
                        Ok(sol_sym_engine::abi::abi_encode_return(&__val))
                    }
                };

                if info.user_params.is_empty() {
                    if info.has_return {
                        match_arms.push(quote! {
                            [#a, #b, #c, #d] => {
                                let __result = self.#fn_ident(ctx)?;
                                #encode_result
                            }
                        });
                    } else {
                        match_arms.push(quote! {
                            [#a, #b, #c, #d] => {
                                self.#fn_ident(ctx)?;
                                Ok(vec![])
                            }
                        });
                    }
                } else {
                    let param_count = info.user_params.len();
                    let abi_types: Vec<TokenStream2> = info
                        .abi_param_strs
                        .iter()
                        .map(|abi| abi_type_constructor(abi))
                        .collect();
                    let decode_bindings: Vec<TokenStream2> = (0..param_count)
                        .map(|i| {
                            let var = format_ident!("__p{}", i);
                            let (_, ty) = &info.user_params[i];
                            let conversion = value_to_rust_type(ty, &var);
                            quote! {
                                let #var = __decoded[#i].clone();
                                let #var = #conversion;
                            }
                        })
                        .collect();
                    let param_vars: Vec<Ident> =
                        (0..param_count).map(|i| format_ident!("__p{}", i)).collect();

                    if info.has_return {
                        match_arms.push(quote! {
                            [#a, #b, #c, #d] => {
                                let __types = vec![#(#abi_types),*];
                                let __decoded = sol_sym_engine::abi::abi_decode(__params, &__types)?;
                                #(#decode_bindings)*
                                let __result = self.#fn_ident(ctx, #(#param_vars),*)?;
                                #encode_result
                            }
                        });
                    } else {
                        match_arms.push(quote! {
                            [#a, #b, #c, #d] => {
                                let __types = vec![#(#abi_types),*];
                                let __decoded = sol_sym_engine::abi::abi_decode(__params, &__types)?;
                                #(#decode_bindings)*
                                self.#fn_ident(ctx, #(#param_vars),*)?;
                                Ok(vec![])
                            }
                        });
                    }
                }
            }
        }
    }

    let empty_handler = if let Some(recv) = &receive_arm {
        recv.clone()
    } else {
        quote! {
            if __calldata.is_empty() {
                return Ok(vec![]);
            }
        }
    };

    let default_arm = if let Some(fb) = &fallback_arm {
        fb.clone()
    } else {
        quote! { Err(sol_sym_engine::errors::Revert::error("unknown selector")) }
    };

    // Generate proxy methods (same pattern as sol-codegen proxy)
    let mut proxy_methods = Vec::new();
    for info in &method_infos {
        if info.kind != MethodKind::Normal {
            continue;
        }
        let method_name = format_ident!("{}", info.name.to_snake_case());
        let sig_str = &info.abi_signature;

        let ret_type = &info.return_inner_type;
        let ret_type_str = quote!(#ret_type).to_string().replace(' ', "");
        // Use TypedCallBuilder<T> for concrete types, CallBuilder for Value (caller picks decode type)
        let is_value_return = ret_type_str == "Value";

        if info.user_params.is_empty() {
            if is_value_return {
                proxy_methods.push(quote! {
                    pub fn #method_name(&self) -> recon_transpile::dsl::CallBuilder {
                        recon_transpile::dsl::CallBuilder::new(self.addr, #sig_str)
                    }
                });
            } else {
                proxy_methods.push(quote! {
                    pub fn #method_name(&self) -> recon_transpile::dsl::TypedCallBuilder<#ret_type> {
                        recon_transpile::dsl::TypedCallBuilder::new(
                            recon_transpile::dsl::CallBuilder::new(self.addr, #sig_str)
                        )
                    }
                });
            }
        } else {
            let mut params = Vec::new();
            let mut arg_conversions = Vec::new();
            for (name, ty) in &info.user_params {
                params.push(quote! { #name: #ty });
                arg_conversions.push(quote! {
                    sol_sym_engine::value::IntoValue::into_value(#name)
                });
            }
            if is_value_return {
                proxy_methods.push(quote! {
                    pub fn #method_name(&self, #(#params),*) -> recon_transpile::dsl::CallBuilder {
                        recon_transpile::dsl::CallBuilder::new(self.addr, #sig_str)
                            .args(vec![#(#arg_conversions),*])
                    }
                });
            } else {
                proxy_methods.push(quote! {
                    pub fn #method_name(&self, #(#params),*) -> recon_transpile::dsl::TypedCallBuilder<#ret_type> {
                        recon_transpile::dsl::TypedCallBuilder::new(
                            recon_transpile::dsl::CallBuilder::new(self.addr, #sig_str)
                                .args(vec![#(#arg_conversions),*])
                        )
                    }
                });
            }
        }
    }

    // Generate Constructable impl if __constructor exists
    let constructor_info = method_infos.iter().find(|m| m.kind == MethodKind::Constructor);
    let constructable_impl = if let Some(ctor) = constructor_info {
        let param_count = ctor.user_params.len();
        let arg_clones: Vec<TokenStream2> = (0..param_count)
            .map(|i| quote! { args[#i].clone() })
            .collect();
        quote! {
            impl recon_transpile::dsl::Constructable for #struct_name {
                fn construct(&mut self, ctx: &mut sol_sym_engine::context::ExecCtx, args: Vec<sol_sym_engine::value::Value>) -> sol_sym_engine::errors::EngineResult<()> {
                    self.__constructor(ctx, #(#arg_clones),*)
                }
            }
        }
    } else {
        quote! {
            impl recon_transpile::dsl::Constructable for #struct_name {
                fn construct(&mut self, _ctx: &mut sol_sym_engine::context::ExecCtx, _args: Vec<sol_sym_engine::value::Value>) -> sol_sym_engine::errors::EngineResult<()> {
                    Ok(())
                }
            }
        }
    };

    // Strip #[sig("...")] attributes from methods before emitting the impl block
    let mut cleaned_impl = impl_block.clone();
    for item in &mut cleaned_impl.items {
        if let ImplItem::Fn(method) = item {
            method.attrs.retain(|attr| !attr.path().is_ident("sig"));
        }
    }

    // Emit: original impl (cleaned) + dispatch method + CallHandler impl + Api proxy
    quote! {
        #cleaned_impl

        impl #struct_name {
            pub fn __dispatch(&mut self, ctx: &mut sol_sym_engine::context::ExecCtx, __calldata: &[u8]) -> sol_sym_engine::errors::EngineResult<Vec<u8>> {
                #empty_handler
                if __calldata.len() < 4 {
                    return Err(sol_sym_engine::errors::Revert::error("calldata too short"));
                }
                let __selector = [__calldata[0], __calldata[1], __calldata[2], __calldata[3]];
                let __params = &__calldata[4..];
                match __selector {
                    #(#match_arms)*
                    _ => { #default_arm }
                }
            }
        }

        impl sol_sym_engine::calls::CallHandler for #struct_name {
            fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }

            fn handle_call(
                &mut self,
                ctx: &mut sol_sym_engine::context::ExecCtx,
                _kind: sol_sym_engine::calls::CallKind,
                _value: alloy_primitives::U256,
                calldata: &[u8],
            ) -> sol_sym_engine::errors::EngineResult<sol_sym_engine::calls::CallResult> {
                match self.__dispatch(ctx, calldata) {
                    Ok(return_data) => Ok(sol_sym_engine::calls::CallResult { success: true, return_data }),
                    Err(e) => Err(e),
                }
            }

            fn clone_handler(&self) -> Option<Box<dyn sol_sym_engine::calls::CallHandler>> {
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
            #(#proxy_methods)*
        }

        #constructable_impl
    }
}

/// Split top-level ABI params respecting nested parens.
/// e.g. "address,(bool,address,uint256[])" → ["address", "(bool,address,uint256[])"]
fn split_abi_params(s: &str) -> Vec<String> {
    if s.is_empty() {
        return vec![];
    }
    let mut result = Vec::new();
    let mut depth = 0usize;
    let mut start = 0;
    for (i, ch) in s.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                result.push(s[start..i].trim().to_string());
                start = i + 1;
            }
            _ => {}
        }
    }
    result.push(s[start..].trim().to_string());
    result
}

/// Generate ABI type constructor tokens from an ABI type string.
/// Handles tuples `(T1,T2,...)`, dynamic arrays `T[]`, fixed arrays `T[N]`, and elementary types.
fn abi_type_constructor(abi_type: &str) -> TokenStream2 {
    let s = abi_type.trim();

    // Tuple: (T1,T2,...)
    if s.starts_with('(') && s.ends_with(')') {
        let inner = &s[1..s.len() - 1];
        let parts = split_abi_params(inner);
        let elements: Vec<TokenStream2> = parts.iter().map(|p| abi_type_constructor(p)).collect();
        return quote! { sol_sym_engine::abi::AbiType::Tuple(vec![#(#elements),*]) };
    }

    // Dynamic array: T[]
    if s.ends_with("[]") {
        let inner = &s[..s.len() - 2];
        let inner_ty = abi_type_constructor(inner);
        return quote! { sol_sym_engine::abi::AbiType::Array(Box::new(#inner_ty)) };
    }

    // Fixed array: T[N]
    if s.ends_with(']') {
        if let Some(bracket_start) = s.rfind('[') {
            let inner = &s[..bracket_start];
            let size_str = &s[bracket_start + 1..s.len() - 1];
            if let Ok(size) = size_str.parse::<usize>() {
                let inner_ty = abi_type_constructor(inner);
                return quote! { sol_sym_engine::abi::AbiType::FixedArray(Box::new(#inner_ty), #size) };
            }
        }
    }

    // Elementary types
    match s {
        "address" => quote! { sol_sym_engine::abi::AbiType::Address },
        "bool" => quote! { sol_sym_engine::abi::AbiType::Bool },
        "string" => quote! { sol_sym_engine::abi::AbiType::String },
        "bytes" => quote! { sol_sym_engine::abi::AbiType::Bytes },
        _ if s.starts_with("bytes") => {
            if let Ok(n) = s[5..].parse::<u8>() {
                quote! { sol_sym_engine::abi::AbiType::FixedBytes(#n) }
            } else {
                quote! { sol_sym_engine::abi::AbiType::Uint(256) }
            }
        }
        _ if s.starts_with("uint") => {
            let bits: u16 = s[4..].parse().unwrap_or(256);
            quote! { sol_sym_engine::abi::AbiType::Uint(#bits) }
        }
        _ if s.starts_with("int") => {
            let bits: u16 = s[3..].parse().unwrap_or(256);
            quote! { sol_sym_engine::abi::AbiType::Int(#bits) }
        }
        _ => quote! { sol_sym_engine::abi::AbiType::Uint(256) },
    }
}

/// Convert a decoded Value to the expected Rust type.
fn value_to_rust_type(ty: &Type, var: &Ident) -> TokenStream2 {
    let ty_str = quote!(#ty).to_string().replace(' ', "");
    match ty_str.as_str() {
        "Address" => quote! { #var.to_address() },
        "U256" => quote! { #var.to_u256() },
        "I256" => quote! { #var.to_i256() },
        "bool" => quote! { #var.is_true() },
        "String" => quote! { #var.to_string_val() },
        "Vec<u8>" => quote! { #var.to_bytes() },
        "u64" => quote! { #var.to_u256().to::<u64>() },
        "u128" => quote! { #var.to_u256().to::<u128>() },
        _ => quote! { #var }, // Value passthrough
    }
}
