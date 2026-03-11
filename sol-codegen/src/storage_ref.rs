//! Storage reference tracking for Solidity storage pointer semantics.
//!
//! In Solidity, `Foo storage x = foos[key]` makes `x` a reference/pointer
//! to the storage location `foos[key]`. Writes through `x` modify `foos[key]`.
//!
//! This module tracks these references so the codegen can generate
//! read/write-back patterns for storage pointer variables.
//!
//! Also handles ERC-7201 namespaced storage detection and auto-generation.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use solc_ast_rs::ast::context::ASTContext;
use solc_ast_rs::ast::node_id::NodeId;
use solc_ast_rs::ast::nodes::*;
use solc_ast_rs::ast::constants::DataLocation;

/// Represents a storage reference path — how to reach the original storage location.
///
/// Each variant knows how to generate Rust TokenStreams for reading from and
/// writing to the underlying storage location. This enables transparent
/// storage pointer semantics: reads/writes through a storage ref variable
/// are redirected to the actual storage location at codegen time.
#[derive(Debug, Clone)]
pub enum StoragePath {
    /// Direct state var: `self.field`
    StateVar(String),
    /// Mapping element: `self.mapping[key]`
    MappingEntry {
        mapping_field: String,
        key_expr: TokenStream,
        /// The AST NodeId of the key expression (for deferred codegen).
        key_node_id: Option<NodeId>,
    },
    /// Array element: `self.array[index]`
    ArrayEntry {
        array_field: String,
        index_expr: TokenStream,
        /// The AST NodeId of the index expression (for deferred codegen).
        index_node_id: Option<NodeId>,
    },
    /// Struct field of another storage ref: `parent.field`
    StructField {
        parent: Box<StoragePath>,
        field: String,
    },
    /// ERC-7201 namespace getter: `self.ns_field`
    NamespaceGetter {
        /// The Rust field name on the struct (e.g., `ns_erc20_storage`)
        field_name: String,
        /// The struct type constructor function name (e.g., `ERC20Storage`)
        struct_constructor: String,
    },
    /// Nested mapping element: `self.mapping[key1][key2]`
    /// Used when the base of an IndexAccess is itself a MappingEntry.
    NestedMappingEntry {
        /// The parent MappingEntry (or deeper NestedMappingEntry)
        parent: Box<StoragePath>,
        /// Key expression for the inner access
        key_expr: TokenStream,
        /// The AST NodeId of the key expression (for deferred codegen).
        key_node_id: Option<NodeId>,
    },
    /// Storage parameter: `param` (which is `&mut Value`)
    StorageParam(String),
}

impl StoragePath {
    /// Generate tokens to READ from the storage location.
    /// Returns a TokenStream like `self.field.clone()` or `mapping::value_mapping_get(&self.map, &key)`.
    pub fn read_tokens(&self) -> TokenStream {
        match self {
            StoragePath::StateVar(field) => {
                let f = format_ident!("{}", field);
                quote! { self.#f.clone() }
            }
            StoragePath::NamespaceGetter { field_name, .. } => {
                let f = format_ident!("{}", field_name);
                quote! { self.#f.clone() }
            }
            StoragePath::MappingEntry { mapping_field, key_expr, .. } => {
                let f = format_ident!("{}", mapping_field);
                quote! { mapping::value_mapping_get(&self.#f, &#key_expr) }
            }
            StoragePath::ArrayEntry { array_field, index_expr, .. } => {
                let f = format_ident!("{}", array_field);
                quote! { array::value_array_get(&self.#f, &#index_expr, &mut sol_sym_engine::memory::Memory::default())? }
            }
            StoragePath::StructField { parent, field } => {
                let parent_read = parent.read_tokens();
                quote! { (#parent_read).get_field(#field) }
            }
            StoragePath::NestedMappingEntry { parent, key_expr, .. } => {
                let parent_read = parent.read_tokens();
                quote! { mapping::value_mapping_get(&#parent_read, &#key_expr) }
            }
            StoragePath::StorageParam(name) => {
                let ident = format_ident!("{}", name);
                quote! { #ident.clone() }
            }
        }
    }

    /// Generate tokens to WRITE a value to the storage location.
    /// Returns a TokenStream like `self.field = __val` or `mapping::value_mapping_set(...)`.
    pub fn write_tokens(&self, value: TokenStream) -> TokenStream {
        match self {
            StoragePath::StateVar(field) => {
                let f = format_ident!("{}", field);
                quote! { self.#f = #value }
            }
            StoragePath::NamespaceGetter { field_name, .. } => {
                let f = format_ident!("{}", field_name);
                quote! { self.#f = #value }
            }
            StoragePath::MappingEntry { mapping_field, key_expr, .. } => {
                let f = format_ident!("{}", mapping_field);
                quote! { mapping::value_mapping_set(&mut self.#f, &#key_expr, #value) }
            }
            StoragePath::ArrayEntry { array_field, index_expr, .. } => {
                let f = format_ident!("{}", array_field);
                quote! { array::value_array_set(&mut self.#f, &#index_expr, #value, &mut sol_sym_engine::memory::Memory::default())? }
            }
            StoragePath::StructField { parent, field } => {
                // Read parent, set field, write parent back
                let parent_read = parent.read_tokens();
                let parent_write_var = quote! { __parent_storage };
                let parent_write_back = parent.write_tokens(parent_write_var.clone());
                quote! {
                    {
                        let mut __parent_storage = #parent_read;
                        __parent_storage.set_field(#field, #value);
                        #parent_write_back;
                    }
                }
            }
            StoragePath::NestedMappingEntry { parent, key_expr, .. } => {
                // Read parent mapping, set inner key, write parent back
                let parent_read = parent.read_tokens();
                let parent_write = parent.write_tokens(quote! { __parent_map });
                quote! {
                    {
                        let mut __parent_map = #parent_read;
                        mapping::value_mapping_set(&mut __parent_map, &#key_expr, #value);
                        #parent_write;
                    }
                }
            }
            StoragePath::StorageParam(name) => {
                let ident = format_ident!("{}", name);
                quote! { *#ident = #value }
            }
        }
    }

    /// Generate tokens for a mutable reference to the storage location.
    /// Used for operations like `mapping::value_mapping_set(&mut ...)`.
    pub fn mut_ref_tokens(&self) -> TokenStream {
        match self {
            StoragePath::StateVar(field) => {
                let f = format_ident!("{}", field);
                quote! { &mut self.#f }
            }
            StoragePath::NamespaceGetter { field_name, .. } => {
                let f = format_ident!("{}", field_name);
                quote! { &mut self.#f }
            }
            StoragePath::StorageParam(name) => {
                let ident = format_ident!("{}", name);
                quote! { #ident }
            }
            _ => {
                // For complex paths, fall back to reading the value
                let read = self.read_tokens();
                quote! { &mut #read }
            }
        }
    }

    /// Generate tokens to set a field on this storage path.
    /// e.g., `self.ns_field.set_field("x", val)`
    pub fn set_field_tokens(&self, field_name: &str, value: TokenStream) -> TokenStream {
        match self {
            StoragePath::StateVar(f) | StoragePath::NamespaceGetter { field_name: f, .. } => {
                let ident = format_ident!("{}", f);
                quote! { self.#ident.set_field(#field_name, #value) }
            }
            StoragePath::StructField { parent, field } => {
                // Read parent struct, set nested field, write back
                let parent_read = parent.read_tokens();
                let parent_write_var = quote! { __parent_storage };
                let parent_write_back = parent.write_tokens(parent_write_var.clone());
                quote! {
                    {
                        let mut __parent_storage = #parent_read;
                        let mut __inner = __parent_storage.get_field(#field);
                        __inner.set_field(#field_name, #value);
                        __parent_storage.set_field(#field, __inner);
                        #parent_write_back;
                    }
                }
            }
            StoragePath::StorageParam(name) => {
                let ident = format_ident!("{}", name);
                quote! { #ident.set_field(#field_name, #value) }
            }
            _ => {
                // For mapping/array entries: read, modify, write back
                let read = self.read_tokens();
                let write_back = |v: TokenStream| self.write_tokens(v);
                let wb = write_back(quote! { __storage_val });
                quote! {
                    {
                        let mut __storage_val = #read;
                        __storage_val.set_field(#field_name, #value);
                        #wb;
                    }
                }
            }
        }
    }
}

/// Resolve deferred key/index expressions in a StoragePath.
///
/// When `resolve_storage_path` creates a `MappingEntry` or `ArrayEntry`,
/// it stores a placeholder `__storage_key`/`__storage_idx` and the AST NodeId
/// of the actual key expression. This function replaces the placeholder with
/// the real codegen output, which requires a `CodegenCtx`.
pub fn resolve_deferred_exprs(path: &mut StoragePath, ctx: &mut crate::codegen::CodegenCtx) {
    match path {
        StoragePath::MappingEntry { key_expr, key_node_id, .. } => {
            if let Some(node_id) = key_node_id.take() {
                *key_expr = crate::expressions::codegen_expr(ctx, node_id);
            }
        }
        StoragePath::ArrayEntry { index_expr, index_node_id, .. } => {
            if let Some(node_id) = index_node_id.take() {
                *index_expr = crate::expressions::codegen_expr(ctx, node_id);
            }
        }
        StoragePath::NestedMappingEntry { parent, key_expr, key_node_id, .. } => {
            // Resolve parent first (recursively)
            resolve_deferred_exprs(parent.as_mut(), ctx);
            // Then resolve our own key expression
            if let Some(node_id) = key_node_id.take() {
                *key_expr = crate::expressions::codegen_expr(ctx, node_id);
            }
        }
        StoragePath::StructField { parent, .. } => {
            resolve_deferred_exprs(parent.as_mut(), ctx);
        }
        _ => {}
    }
}

/// Resolve the StoragePath for an initializer expression.
///
/// Given `T storage x = expr`, determine what `expr` refers to:
/// - `_getNamespaceStorage()` → NamespaceGetter
/// - `stateVar` → StateVar
/// - `mapping[key]` → MappingEntry
/// - `array[index]` → ArrayEntry
/// - `storageRef.field` → StructField
pub fn resolve_storage_path(
    ast: &ASTContext,
    expr_id: NodeId,
    namespace_getter_ids: &std::collections::HashMap<NodeId, String>,
    state_var_ids: &std::collections::HashSet<i64>,
    state_var_field_names: &std::collections::HashMap<NodeId, String>,
    existing_refs: &std::collections::HashMap<NodeId, StoragePath>,
) -> Option<StoragePath> {
    let node = ast.locate(expr_id)?;
    match node {
        // Function call — check if it's a namespace getter
        ASTNode::FunctionCall(fc) => {
            if let Some(ASTNode::Identifier(ident)) = ast.locate(fc.expression) {
                let ref_id = ident.referenced_declaration;
                if let Some(field_name) = namespace_getter_ids.get(&ref_id) {
                    return Some(StoragePath::NamespaceGetter {
                        field_name: field_name.clone(),
                        struct_constructor: String::new(),
                    });
                }
            }
            None
        }
        // Identifier — check if it's a state variable or another storage ref
        ASTNode::Identifier(ident) => {
            let ref_id = ident.referenced_declaration;
            // Check if it's another storage ref variable
            if let Some(existing_path) = existing_refs.get(&ref_id) {
                return Some(existing_path.clone());
            }
            // Check if it's a state variable
            if state_var_ids.contains(&ref_id) {
                let field_name = state_var_field_names.get(&ref_id)
                    .cloned()
                    .unwrap_or_else(|| crate::names::to_rust_field_name(&ident.name));
                return Some(StoragePath::StateVar(field_name));
            }
            None
        }
        // IndexAccess — mapping[key] or array[index]
        // Handles recursion: mapping[a][b] has base_expression = mapping[a], which is itself IndexAccess.
        ASTNode::IndexAccess(ia) => {
            let base_type = match ast.locate(ia.base_expression) {
                Some(ASTNode::Identifier(id)) => id.expr.type_string.clone(),
                Some(ASTNode::MemberAccess(ma)) => ma.expr.type_string.clone(),
                Some(ASTNode::IndexAccess(inner_ia)) => {
                    // Nested indexing: get the type of the inner IndexAccess result
                    inner_ia.expr.type_string.clone()
                }
                _ => String::new(),
            };

            // Recursively resolve the base expression to a StoragePath.
            // For `m[a][b]`, this resolves `m[a]` first, then wraps it.
            let base_path = resolve_storage_path(
                ast,
                ia.base_expression,
                namespace_getter_ids,
                state_var_ids,
                state_var_field_names,
                existing_refs,
            );

            let key_id = ia.index_expression?;

            // If the base resolved to a known StoragePath, we can build a nested path.
            // The base might be a StateVar (simple), MappingEntry (nested mapping), etc.
            if let Some(parent_path) = base_path {
                // For nested indexing (e.g., `m[a][b]` where `m[a]` is a MappingEntry),
                // we need to read from the parent path and then index into the result.
                // This is handled by the codegen treating the full expression normally.
                // We only create StoragePath for the outermost indexing when the base
                // is a simple state var.
                match &parent_path {
                    StoragePath::StateVar(field) => {
                        if base_type.starts_with("mapping(") {
                            return Some(StoragePath::MappingEntry {
                                mapping_field: field.clone(),
                                key_expr: quote! { __storage_key },
                                key_node_id: Some(key_id),
                            });
                        } else {
                            return Some(StoragePath::ArrayEntry {
                                array_field: field.clone(),
                                index_expr: quote! { __storage_idx },
                                index_node_id: Some(key_id),
                            });
                        }
                    }
                    StoragePath::NamespaceGetter { field_name, .. } => {
                        if base_type.starts_with("mapping(") {
                            return Some(StoragePath::MappingEntry {
                                mapping_field: field_name.clone(),
                                key_expr: quote! { __storage_key },
                                key_node_id: Some(key_id),
                            });
                        } else {
                            return Some(StoragePath::ArrayEntry {
                                array_field: field_name.clone(),
                                index_expr: quote! { __storage_idx },
                                index_node_id: Some(key_id),
                            });
                        }
                    }
                    // For MappingEntry/ArrayEntry bases (nested indexing), compose
                    // using NestedMappingEntry to support multi-key get/set write-backs.
                    StoragePath::MappingEntry { .. } | StoragePath::NestedMappingEntry { .. } => {
                        if base_type.starts_with("mapping(") {
                            return Some(StoragePath::NestedMappingEntry {
                                parent: Box::new(parent_path),
                                key_expr: quote! { __storage_key },
                                key_node_id: Some(key_id),
                            });
                        }
                        // Non-mapping nested access (array of mapping, etc.) — not supported yet
                        return None;
                    }
                    _ => return None,
                }
            }

            // Fallback: try direct identifier resolution for the base
            let base_field = match ast.locate(ia.base_expression) {
                Some(ASTNode::Identifier(id)) => {
                    let ref_id = id.referenced_declaration;
                    if state_var_ids.contains(&ref_id) {
                        state_var_field_names.get(&ref_id)
                            .cloned()
                            .unwrap_or_else(|| crate::names::to_rust_field_name(&id.name))
                    } else if let Some(parent_path) = existing_refs.get(&ref_id) {
                        match parent_path {
                            StoragePath::StateVar(f) | StoragePath::NamespaceGetter { field_name: f, .. } => f.clone(),
                            _ => return None,
                        }
                    } else {
                        return None;
                    }
                }
                Some(ASTNode::MemberAccess(ma)) => {
                    // e.g., storageRef.field[key]
                    if let Some(ASTNode::Identifier(parent_ident)) = ast.locate(ma.expression) {
                        if let Some(parent_path) = existing_refs.get(&parent_ident.referenced_declaration) {
                            match parent_path {
                                StoragePath::StateVar(f) | StoragePath::NamespaceGetter { field_name: f, .. } => {
                                    // This is storageRef.field — but the field is a mapping/array
                                    // We can't trivially compose this into a flat StoragePath.
                                    let _ = (f, &ma.member_name);
                                    return None;
                                }
                                _ => return None,
                            }
                        }
                    }
                    return None;
                }
                _ => return None,
            };

            if base_type.starts_with("mapping(") {
                Some(StoragePath::MappingEntry {
                    mapping_field: base_field,
                    key_expr: quote! { __storage_key },
                    key_node_id: Some(key_id),
                })
            } else {
                Some(StoragePath::ArrayEntry {
                    array_field: base_field,
                    index_expr: quote! { __storage_idx },
                    index_node_id: Some(key_id),
                })
            }
        }
        // MemberAccess — storageRef.field
        ASTNode::MemberAccess(ma) => {
            if let Some(ASTNode::Identifier(parent_ident)) = ast.locate(ma.expression) {
                let ref_id = parent_ident.referenced_declaration;
                if let Some(parent_path) = existing_refs.get(&ref_id) {
                    return Some(StoragePath::StructField {
                        parent: Box::new(parent_path.clone()),
                        field: ma.member_name.clone(),
                    });
                }
                if state_var_ids.contains(&ref_id) {
                    let field_name = state_var_field_names.get(&ref_id)
                        .cloned()
                        .unwrap_or_else(|| crate::names::to_rust_field_name(&parent_ident.name));
                    return Some(StoragePath::StructField {
                        parent: Box::new(StoragePath::StateVar(field_name)),
                        field: ma.member_name.clone(),
                    });
                }
            }
            None
        }
        _ => None,
    }
}

/// Info about a detected ERC-7201 namespace in a contract.
#[derive(Debug, Clone)]
pub struct NamespaceInfo {
    /// The function node ID of the getter (e.g., `_getERC20Storage`)
    pub getter_func_id: NodeId,
    /// The getter function name
    pub getter_name: String,
    /// The Rust field name (e.g., `ns_erc20_storage`)
    pub field_name: String,
    /// The struct type name (e.g., `ERC20Storage`)
    pub struct_type_name: String,
    /// The struct constructor function name in generated Rust
    pub struct_constructor: String,
}

/// Detect if a function is an ERC-7201 namespace getter.
///
/// Pattern: returns `T storage $` and contains inline assembly with `$.slot := CONSTANT`.
/// Returns (struct_type_name, getter_rust_field_name) if detected.
pub fn is_namespace_getter(ast: &ASTContext, func_id: NodeId) -> Option<(String, String)> {
    let func = match ast.locate(func_id) {
        Some(ASTNode::FunctionDefinition(f)) => f,
        _ => return None,
    };

    // Check return parameters for `T storage` return
    let return_params = match ast.locate(func.return_parameters) {
        Some(ASTNode::ParameterList(pl)) => pl,
        _ => return None,
    };

    if return_params.parameters.is_empty() {
        return None;
    }

    let ret_var = match ast.locate(return_params.parameters[0]) {
        Some(ASTNode::VariableDeclaration(v)) => v,
        _ => return None,
    };

    // Must be storage-located return
    if ret_var.storage_location != DataLocation::Storage {
        return None;
    }

    // Must have a body with inline assembly
    let body_id = func.body?;
    let has_assembly = ast.get_children(body_id, false).iter().any(|child| {
        matches!(child, ASTNode::InlineAssembly(_))
    });

    if !has_assembly {
        return None;
    }

    // Extract struct type name from the return type_string
    // Pattern: "struct ContractName.StructName" or "struct StructName"
    let struct_name = extract_struct_name(&ret_var.type_string)?;
    let field_name = format!("ns_{}", crate::names::to_rust_field_name(&func.name));

    Some((struct_name, field_name))
}

/// Detect all ERC-7201 namespaces in a contract.
pub fn detect_namespace_structs(ast: &ASTContext, contract_id: NodeId) -> Vec<NamespaceInfo> {
    let mut result = Vec::new();

    // Get the contract name for constructor resolution
    let contract_name = match ast.locate(contract_id) {
        Some(ASTNode::ContractDefinition(cd)) => cd.name.clone(),
        _ => String::new(),
    };

    let children = ast.get_children(contract_id, false);
    for child in &children {
        if let ASTNode::FunctionDefinition(func) = child {
            let func_id = func.base.id;
            if let Some((struct_type_name, field_name)) = is_namespace_getter(ast, func_id) {
                // Get the return type string for fully-qualified constructor path
                let ret_type_str = get_getter_return_type_string(ast, func_id)
                    .unwrap_or_default();
                let struct_constructor = extract_struct_constructor(&ret_type_str, &contract_name)
                    .unwrap_or_else(|| struct_type_name.clone());
                result.push(NamespaceInfo {
                    getter_func_id: func_id,
                    getter_name: func.name.clone(),
                    field_name,
                    struct_type_name,
                    struct_constructor,
                });
            }
        }
    }

    result
}

/// Get the return type string for a namespace getter function.
fn get_getter_return_type_string(ast: &ASTContext, func_id: NodeId) -> Option<String> {
    let func = match ast.locate(func_id) {
        Some(ASTNode::FunctionDefinition(f)) => f,
        _ => return None,
    };
    let return_params = match ast.locate(func.return_parameters) {
        Some(ASTNode::ParameterList(pl)) => pl,
        _ => return None,
    };
    let ret_var = match ast.locate(*return_params.parameters.first()?) {
        Some(ASTNode::VariableDeclaration(v)) => v,
        _ => return None,
    };
    Some(ret_var.type_string.clone())
}

/// Extract struct name from a type string like "struct ContractName.StructName".
/// Returns just the simple struct name (e.g., "TokenStorage").
fn extract_struct_name(type_str: &str) -> Option<String> {
    let s = type_str.strip_prefix("struct ")?;
    // May be "ContractName.StructName" or just "StructName"
    if let Some(dot_pos) = s.rfind('.') {
        Some(s[dot_pos + 1..].trim().to_string())
    } else {
        Some(s.trim().to_string())
    }
}

/// Extract the fully-qualified constructor path from a type string.
/// e.g., "struct TokenLib.TokenStorage" → "TokenLib::TokenStorage"
/// e.g., "struct StorageRefTest.CounterStorage" → "CounterStorage" (same contract, no prefix)
fn extract_struct_constructor(type_str: &str, current_contract_name: &str) -> Option<String> {
    let s = type_str.strip_prefix("struct ")?;
    if let Some(dot_pos) = s.rfind('.') {
        let parent = s[..dot_pos].trim();
        let name = s[dot_pos + 1..].trim();
        if parent == current_contract_name {
            Some(name.to_string())
        } else {
            Some(format!("{}::{}", crate::names::to_rust_struct_name(parent), name))
        }
    } else {
        Some(s.trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_struct_name() {
        assert_eq!(extract_struct_name("struct ERC20Storage"), Some("ERC20Storage".to_string()));
        assert_eq!(extract_struct_name("struct SimpleERC7201.ERC20Storage"), Some("ERC20Storage".to_string()));
        assert_eq!(extract_struct_name("uint256"), None);
    }
}
