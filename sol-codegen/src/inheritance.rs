use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use solc_ast_rs::ast::context::ASTContext;
use solc_ast_rs::ast::nodes::*;
use solc_ast_rs::ast::node_id::NodeId;
use solc_ast_rs::{FunctionKind, FunctionVisibility, ModifierInvocationKind};

use crate::codegen::CodegenCtx;
use crate::names;
use crate::type_mapping;

/// Collected state variables from the inheritance chain (base-first order).
pub struct InheritedStateVars {
    pub fields: Vec<StateVarInfo>,
}

pub struct StateVarInfo {
    pub node_id: NodeId,
    pub name: String,
    pub type_string: String,
    pub from_contract: String,
    /// Whether this variable is immutable (set in constructor only).
    pub is_immutable: bool,
    /// The Rust field name (may be mangled for private base vars).
    pub field_name: String,
    /// The initializer expression NodeId (e.g., `uint256 public x = 42` → NodeId of literal 42).
    pub value: Option<NodeId>,
}

/// Collected function info for override resolution.
pub struct ResolvedFunction {
    pub node_id: NodeId,
    pub name: String,
    pub from_contract: String,
    pub is_most_derived: bool,
    /// True for private functions from base contracts.
    /// These must be emitted (base code calls them) but don't participate in override resolution.
    pub is_private_base: bool,
    /// The base contract ID this function originates from.
    pub from_contract_id: NodeId,
}

/// Walk the C3 linearization chain and collect all state variables in base-first order.
/// This preserves Solidity storage layout: base contract vars come first.
pub fn collect_inherited_state_vars(ast: &ASTContext, contract_id: NodeId) -> InheritedStateVars {
    let contract = match ast.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return InheritedStateVars { fields: vec![] },
    };

    let mut fields = Vec::new();
    let mut seen_ids = std::collections::HashSet::new();

    let derived_id = contract.linearized_base_contracts.first().copied();

    // Walk linearization in reverse (base-first): the last element is the most-base contract
    // linearized_base_contracts is [Derived, Parent, ..., Base] so we reverse
    for &base_id in contract.linearized_base_contracts.iter().rev() {
        if let Some(ASTNode::ContractDefinition(base)) = ast.locate(base_id) {
            let is_base_contract = Some(base_id) != derived_id;
            for &child_id in &base.children {
                if let Some(ASTNode::VariableDeclaration(var)) = ast.locate(child_id) {
                    if var.state_variable && !var.constant && !seen_ids.contains(&child_id) {
                        seen_ids.insert(child_id);
                        let is_private_base = is_base_contract
                            && var.visibility == solc_ast_rs::StateVariableVisibility::Private;
                        let field_name = if is_private_base {
                            // Mangle private state vars from base contracts to avoid collisions
                            format!("__{}__{}", base.name, names::to_rust_field_name(&var.name))
                        } else {
                            names::to_rust_field_name(&var.name)
                        };
                        let is_immutable = var.mutability == solc_ast_rs::Mutability::Immutable;
                        fields.push(StateVarInfo {
                            node_id: child_id,
                            name: var.name.clone(),
                            type_string: var.type_string.clone(),
                            from_contract: base.name.clone(),
                            is_immutable,
                            field_name,
                            value: var.value,
                        });
                    }
                }
            }
        }
    }

    InheritedStateVars { fields }
}

/// Resolve functions through the C3 linearization chain.
/// Most-derived version wins; base versions are emitted with mangled names for super calls.
pub fn resolve_functions(ast: &ASTContext, contract_id: NodeId) -> Vec<ResolvedFunction> {
    let contract = match ast.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return vec![],
    };

    let mut resolved = Vec::new();
    // Track which function signatures have already been claimed by a more-derived contract
    let mut seen_sigs: std::collections::HashMap<String, NodeId> = std::collections::HashMap::new();

    let derived_id = contract.linearized_base_contracts.first().copied();

    // Walk linearization from most-derived to least-derived
    for &base_id in &contract.linearized_base_contracts {
        if let Some(ASTNode::ContractDefinition(base)) = ast.locate(base_id) {
            for &child_id in &base.children {
                if let Some(ASTNode::FunctionDefinition(func)) = ast.locate(child_id) {
                    // Skip base contract constructors — they are handled by __init
                    if func.is_constructor && Some(base_id) != derived_id {
                        continue;
                    }

                    let is_private_base = Some(base_id) != derived_id
                        && func.visibility == FunctionVisibility::Private;

                    if is_private_base {
                        // Private functions from base contracts:
                        // - Must be emitted (their own contract's code calls them)
                        // - Don't participate in override resolution
                        // - Always get mangled names to avoid collisions
                        resolved.push(ResolvedFunction {
                            node_id: child_id,
                            name: func.name.clone(),
                            from_contract: base.name.clone(),
                            is_most_derived: false,
                            is_private_base: true,
                            from_contract_id: base_id,
                        });
                        continue;
                    }

                    let sig = function_signature(ast, &func);

                    if let Some(_existing_id) = seen_sigs.get(&sig) {
                        // This is a base version that was overridden — emit with mangled name
                        resolved.push(ResolvedFunction {
                            node_id: child_id,
                            name: func.name.clone(),
                            from_contract: base.name.clone(),
                            is_most_derived: false,
                            is_private_base: false,
                            from_contract_id: base_id,
                        });
                    } else {
                        // This is the most-derived version
                        seen_sigs.insert(sig, child_id);
                        resolved.push(ResolvedFunction {
                            node_id: child_id,
                            name: func.name.clone(),
                            from_contract: base.name.clone(),
                            is_most_derived: true,
                            is_private_base: false,
                            from_contract_id: base_id,
                        });
                    }
                }
            }
        }
    }

    resolved
}

/// Build a function signature string for deduplication.
pub fn function_signature(ast: &ASTContext, func: &FunctionDefinition) -> String {
    let name = if func.is_constructor {
        "__constructor".to_string()
    } else if func.name.is_empty() {
        match func.kind {
            FunctionKind::Fallback => "__fallback".to_string(),
            FunctionKind::Receive => "__receive".to_string(),
            _ => "__unnamed".to_string(),
        }
    } else {
        func.name.clone()
    };

    let mut params = Vec::new();
    if let Some(ASTNode::ParameterList(pl)) = ast.locate(func.parameters) {
        for &param_id in &pl.parameters {
            if let Some(ASTNode::VariableDeclaration(var)) = ast.locate(param_id) {
                params.push(var.type_string.clone());
            }
        }
    }

    format!("{}({})", name, params.join(","))
}

/// Generate a contract with full inheritance support.
pub fn codegen_contract_with_inheritance(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let contract = match ctx.ast.locate(node_id) {
        Some(ASTNode::ContractDefinition(c)) => c.clone(),
        _ => return TokenStream::new(),
    };
    let struct_name = format_ident!("{}", names::to_rust_struct_name(&contract.name));

    // Reset per-contract state
    ctx.emitted_names.clear();

    // Detect function overloads and register mangled names
    ctx.detect_overloads(node_id);

    // Collect all inherited state variables (base-first for correct storage layout)
    let inherited_vars = collect_inherited_state_vars(ctx.ast, node_id);

    // Collect all contract names in the linearization chain (for struct scope checking).
    // Structs defined in any base contract are in scope for the derived contract.
    let in_scope_names: Vec<String> = contract.linearized_base_contracts.iter()
        .filter_map(|&base_id| {
            if let Some(ASTNode::ContractDefinition(base)) = ctx.ast.locate(base_id) {
                Some(base.name.clone())
            } else {
                None
            }
        })
        .collect();
    let in_scope_refs: Vec<&str> = in_scope_names.iter().map(|s| s.as_str()).collect();

    let mut fields = Vec::new();
    let mut field_inits = Vec::new();
    ctx.state_var_field_names.clear();
    for var in &inherited_vars.fields {
        let field_name = format_ident!("{}", var.field_name);
        let init_val = if let Some(init_id) = var.value {
            let raw_init = crate::expressions::codegen_expr(ctx, init_id);
            // bytesN type conversion: if declared type is bytesN but init is a uint literal,
            // wrap with conversion (mirrors declarations.rs logic)
            let fb = crate::type_mapping::parse_bytes_fixed(&var.type_string);
            if let Some(size) = fb {
                let s = size as u8;
                quote! {
                    {
                        let __v = #raw_init;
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
                raw_init
            }
        } else if let Some(struct_name) = crate::declarations::extract_struct_type_name(&var.type_string) {
            if crate::declarations::is_struct_in_scope(&var.type_string, &in_scope_refs) {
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
        // Register mangled field names so expressions.rs can resolve them
        ctx.state_var_field_names.insert(var.node_id, var.field_name.clone());
    }

    // Collect constant state variables from all bases and emit as const fns
    let mut constant_fns = Vec::new();
    let mut seen_constant_names = std::collections::HashSet::new();
    for &base_id in &contract.linearized_base_contracts {
        if let Some(ASTNode::ContractDefinition(base)) = ctx.ast.locate(base_id) {
            for &child_id in &base.children {
                if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(child_id) {
                    if var.state_variable && var.constant && seen_constant_names.insert(var.name.clone()) {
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
                            constant_fns.push(quote! {
                                pub fn #const_name() -> Value {
                                    (|| -> EngineResult<Value> { Ok(#final_expr) })().expect("constant evaluation failed")
                                }
                            });
                        }
                    }
                }
            }
        }
    }

    // Add synthetic fields for ERC-7201 namespaces
    for ns in &ctx.namespace_infos {
        let field = format_ident!("{}", ns.field_name);
        let constructor: TokenStream = ns.struct_constructor.parse().unwrap_or_else(|_| {
            let ident = format_ident!("{}", ns.struct_constructor);
            quote! { #ident }
        });
        fields.push(quote! { pub #field: Value });
        field_inits.push(quote! { #field: #constructor::default() });
    }

    // Resolve functions through inheritance chain
    let functions = resolve_functions(ctx.ast, node_id);

    // Build mangled_fn_names map for all non-most-derived functions
    // This lets the codegen resolve calls to base/private functions.
    // Uses nodeId-based naming to disambiguate overloaded private base functions
    // (e.g., console2_log_StdUtils with 1-arg vs 2-arg versions).
    ctx.mangled_fn_names.clear();
    for func_info in &functions {
        if !func_info.is_most_derived {
            let mangled = names::mangled_fn_name_with_id(&func_info.from_contract, &func_info.name, func_info.node_id);
            ctx.mangled_fn_names.insert(func_info.node_id, mangled);
        }
    }

    let mut methods = Vec::new();
    for func_info in &functions {
        if func_info.is_most_derived {
            // Emit as the primary method — set source contract to the base it came from
            ctx.codegen_source_contract_id = Some(func_info.from_contract_id);
            methods.push(crate::declarations::codegen_function(ctx, func_info.node_id));
            ctx.codegen_source_contract_id = None;
        } else {
            // Emit with mangled name for super calls / private base functions
            ctx.codegen_source_contract_id = Some(func_info.from_contract_id);
            methods.push(codegen_mangled_function(ctx, func_info));
            ctx.codegen_source_contract_id = None;
        }
    }

    // If a non-abstract derived contract has no explicit constructor but bases have
    // constructors, synthesize a __constructor that runs the base constructor chain.
    // Abstract contracts are excluded because they may have unresolved constructor params.
    let derived_has_constructor = contract.children.iter().any(|&child_id| {
        matches!(ctx.ast.locate(child_id), Some(ASTNode::FunctionDefinition(f)) if f.is_constructor)
    });
    if !derived_has_constructor && !contract.is_abstract {
        let base_constructors: Vec<_> = contract.linearized_base_contracts.iter()
            .skip(1) // skip self
            .filter_map(|&base_id| {
                if let Some(ASTNode::ContractDefinition(base)) = ctx.ast.locate(base_id) {
                    let base_ctor = base.children.iter().find_map(|&child_id| {
                        if let Some(ASTNode::FunctionDefinition(f)) = ctx.ast.locate(child_id) {
                            if f.is_constructor { Some((base_id, f.clone())) } else { None }
                        } else { None }
                    });
                    base_ctor
                } else {
                    None
                }
            })
            .collect();

        if !base_constructors.is_empty() {
            // Use the same two-pass approach as generate_base_constructor_chain:
            // Pass 1: param bindings (most-derived first)
            // Pass 2: bodies with modifiers (base-first / C3 order)
            //
            // Create a synthetic empty FunctionDefinition so we can call
            // resolve_base_constructor_args_inline (it checks modifier invocations
            // on the derived constructor, then inheritance specifiers on the contract).
            let empty_ctor = solc_ast_rs::ast::nodes::FunctionDefinition {
                base: solc_ast_rs::ast::nodes::NodeBase {
                    id: 0,
                    src: String::new(),
                    raw: None,
                    parent: None,
                },
                is_constructor: true,
                name: String::new(),
                modifiers: vec![],
                parameters: 0,
                return_parameters: 0,
                body: None,
                kind: solc_ast_rs::FunctionKind::Constructor,
                visibility: solc_ast_rs::FunctionVisibility::Public,
                state_mutability: solc_ast_rs::FunctionStateMutability::NonPayable,
                override_specifier: None,
                scope: 0,
                selector: None,
                signature: None,
                is_virtual: false,
                documentation: None,
                name_location: None,
            };

            // Generate base constructor bodies in C3 order (base-first = reversed linearization).
            // Each base gets its own block scope so params with the same name across bases don't collide.
            let mut all_blocks = Vec::new();
            for &base_id in contract.linearized_base_contracts.iter().rev() {
                if base_id == node_id {
                    continue; // skip self
                }
                if let Some((_, ref base_func)) = base_constructors.iter().find(|(id, _)| *id == base_id) {
                    // Resolve param bindings for this base
                    let mut param_bindings = Vec::new();
                    if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(base_func.parameters) {
                        let arg_exprs = resolve_base_constructor_args_inline(ctx, &contract, base_id, &empty_ctor);
                        for (i, &param_id) in pl.parameters.iter().enumerate() {
                            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                                let param_ident = format_ident!("{}", names::to_rust_ident(&var.name));
                                let val_expr = if let Some(expr) = arg_exprs.get(i) {
                                    expr.clone()
                                } else {
                                    quote! { Value::Default }
                                };
                                param_bindings.push(quote! { let mut #param_ident = #val_expr; });
                            }
                        }
                    }

                    ctx.codegen_source_contract_id = Some(base_id);
                    ctx.enter_function(base_func);

                    // Check for non-base-specifier modifiers on this constructor
                    let has_modifiers = base_func.modifiers.iter().any(|&mid| {
                        if let Some(ASTNode::ModifierInvocation(inv)) = ctx.ast.locate(mid) {
                            inv.kind != Some(solc_ast_rs::ModifierInvocationKind::BaseConstructorSpecifier)
                        } else {
                            false
                        }
                    });

                    // Find the node_id of this base constructor for modifier inlining
                    let base_ctor_node_id = if let Some(ASTNode::ContractDefinition(base_contract)) = ctx.ast.locate(base_id) {
                        base_contract.children.iter().find_map(|&child_id| {
                            if let Some(ASTNode::FunctionDefinition(f)) = ctx.ast.locate(child_id) {
                                if f.is_constructor { Some(child_id) } else { None }
                            } else { None }
                        }).unwrap_or(0)
                    } else { 0 };

                    let body = if has_modifiers && base_ctor_node_id != 0 {
                        crate::modifiers::inline_modifiers(ctx, base_ctor_node_id)
                    } else if let Some(body_id) = base_func.body {
                        ctx.codegen_node(body_id)
                    } else {
                        TokenStream::new()
                    };

                    ctx.leave_function();
                    ctx.codegen_source_contract_id = None;

                    // Each base's params + body in its own scope to avoid name collisions
                    all_blocks.push(quote! { { #(#param_bindings)* #body } });
                }
            }

            if !all_blocks.is_empty() {
                methods.push(quote! {
                    pub fn __constructor(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
                        #(#all_blocks)*
                        Ok(())
                    }
                });
            }
        }
    }

    // Collect events and errors from all contracts in linearization (including derived)
    let mut seen_event_ids = std::collections::HashSet::new();
    for &base_id in &contract.linearized_base_contracts {
        if let Some(ASTNode::ContractDefinition(base)) = ctx.ast.locate(base_id) {
            for &child_id in &base.children {
                match ctx.ast.locate(child_id) {
                    Some(ASTNode::EventDefinition(_)) => {
                        if seen_event_ids.insert(child_id) {
                            methods.push(crate::declarations::codegen_event(ctx, child_id));
                        }
                    }
                    Some(ASTNode::ErrorDefinition(_)) => {
                        if seen_event_ids.insert(child_id) {
                            methods.push(crate::declarations::codegen_error(ctx, child_id));
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    // Nested types from all contracts in linearization (structs, enums)
    let mut nested_types = Vec::new();
    let mut emitted_struct_names = std::collections::HashSet::new();
    for &base_id in &contract.linearized_base_contracts {
        if let Some(ASTNode::ContractDefinition(base)) = ctx.ast.locate(base_id) {
            for &child_id in &base.children {
                match ctx.ast.locate(child_id) {
                    Some(ASTNode::StructDefinition(sd)) => {
                        if emitted_struct_names.insert(sd.name.clone()) {
                            nested_types.push(crate::declarations::codegen_struct(ctx, child_id));
                        }
                    }
                    Some(ASTNode::EnumDefinition(ed)) => {
                        if emitted_struct_names.insert(ed.name.clone()) {
                            nested_types.push(crate::declarations::codegen_enum(ctx, child_id));
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    // Dispatch table + getter methods
    let dispatch_table = if ctx.config.emit_dispatch_table {
        let getters = crate::dispatch::codegen_getter_methods(ctx, node_id);
        let dispatch = crate::dispatch::codegen_dispatch_table(ctx, node_id);
        quote! { #getters #dispatch }
    } else {
        TokenStream::new()
    };

    // Generate CallHandler impl for non-abstract contracts with dispatch
    let call_handler_impl = if ctx.config.emit_dispatch_table && !contract.is_abstract {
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
    };

    // Generate Constructable impl for non-abstract contracts with dispatch tables
    let constructable_impl = if ctx.config.emit_dispatch_table && !contract.is_abstract {
        codegen_constructable_inherited(ctx, &contract, &struct_name)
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

            #(#constant_fns)*

            #(#methods)*

            #dispatch_table
        }

        #call_handler_impl

        #constructable_impl

        #proxy_struct
    }
}

/// Generate `Constructable` + `Default` impls for inherited contracts.
fn codegen_constructable_inherited(
    ctx: &CodegenCtx,
    contract: &ContractDefinition,
    struct_name: &proc_macro2::Ident,
) -> TokenStream {
    // Find the most-derived constructor (from the contract itself)
    let mut ctor_param_count = 0usize;
    let mut has_constructor = false;
    for &child_id in &contract.children {
        if let Some(ASTNode::FunctionDefinition(f)) = ctx.ast.locate(child_id) {
            if f.is_constructor {
                has_constructor = true;
                if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(f.parameters) {
                    ctor_param_count = pl.parameters.len();
                }
                break;
            }
        }
    }

    if has_constructor && ctor_param_count > 0 {
        let arg_clones: Vec<_> = (0..ctor_param_count)
            .map(|i| {
                let idx = syn::Index::from(i);
                quote! { args[#idx].clone() }
            })
            .collect();
        quote! {
            impl recon_transpile::dsl::Constructable for #struct_name {
                fn construct(&mut self, ctx: &mut ExecCtx, args: Vec<Value>) -> EngineResult<()> {
                    self.__constructor(ctx, #(#arg_clones),*)
                }
            }

            impl Default for #struct_name {
                fn default() -> Self { Self::new() }
            }
        }
    } else if has_constructor {
        quote! {
            impl recon_transpile::dsl::Constructable for #struct_name {
                fn construct(&mut self, ctx: &mut ExecCtx, _args: Vec<Value>) -> EngineResult<()> {
                    self.__constructor(ctx)
                }
            }

            impl Default for #struct_name {
                fn default() -> Self { Self::new() }
            }
        }
    } else {
        // No explicit constructor in derived contract. Check if any base has
        // a constructor — if so, a synthetic __constructor was generated above.
        let has_base_constructors = contract.linearized_base_contracts.iter()
            .skip(1) // skip self (most-derived)
            .any(|&base_id| {
                if let Some(ASTNode::ContractDefinition(base)) = ctx.ast.locate(base_id) {
                    base.children.iter().any(|&child_id| {
                        matches!(ctx.ast.locate(child_id), Some(ASTNode::FunctionDefinition(f)) if f.is_constructor)
                    })
                } else {
                    false
                }
            });

        if has_base_constructors {
            quote! {
                impl recon_transpile::dsl::Constructable for #struct_name {
                    fn construct(&mut self, ctx: &mut ExecCtx, _args: Vec<Value>) -> EngineResult<()> {
                        self.__constructor(ctx)
                    }
                }

                impl Default for #struct_name {
                    fn default() -> Self { Self::new() }
                }
            }
        } else {
            quote! {
                impl recon_transpile::dsl::Constructable for #struct_name {
                    fn construct(&mut self, _ctx: &mut ExecCtx, _args: Vec<Value>) -> EngineResult<()> {
                        Ok(())
                    }
                }

                impl Default for #struct_name {
                    fn default() -> Self { Self::new() }
                }
            }
        }
    }
}

/// Generate a function with a mangled name (for super calls).
fn codegen_mangled_function(ctx: &mut CodegenCtx, func_info: &ResolvedFunction) -> TokenStream {
    let func = match ctx.ast.locate(func_info.node_id) {
        Some(ASTNode::FunctionDefinition(f)) => f.clone(),
        _ => return TokenStream::new(),
    };

    // Use nodeId-based mangled name for uniqueness (matches mangled_fn_names map)
    let mangled_str = names::mangled_fn_name_with_id(&func_info.from_contract, &func_info.name, func_info.node_id);
    if ctx.emitted_names.contains(&mangled_str) {
        return TokenStream::new(); // Skip exact duplicate
    }
    ctx.emitted_names.insert(mangled_str.clone());
    let mangled_name = format_ident!("{}", mangled_str);

    // Parameters — storage-located params get `&mut Value`, others get `mut Value`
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

    // Check if this function has non-base-constructor modifier invocations
    let has_modifiers = func.modifiers.iter().any(|&mod_inv_id| {
        if let Some(ASTNode::ModifierInvocation(inv)) = ctx.ast.locate(mod_inv_id) {
            inv.kind != Some(solc_ast_rs::ModifierInvocationKind::BaseConstructorSpecifier)
        } else {
            false
        }
    });

    // Enter function scope (populate local var IDs for correct identifier resolution)
    ctx.enter_function(&func);

    // Register storage params and resolve storage refs (same as codegen_function)
    if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(func.parameters) {
        for &param_id in &pl.parameters {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                if var.storage_location == solc_ast_rs::ast::constants::DataLocation::Storage {
                    ctx.storage_param_ids.insert(param_id);
                }
            }
        }
    }
    if let Some(body_id) = func.body {
        crate::declarations::resolve_all_storage_refs(ctx, body_id);
    }

    // Body — skip bodiless functions unless they delegate to a getter
    let body = if let Some(body_id) = func.body {
        if has_modifiers {
            crate::modifiers::inline_modifiers(ctx, func_info.node_id)
        } else {
            ctx.codegen_node(body_id)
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

    // Named returns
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

    // Clean up function-scoped state (storage refs, storage params)
    ctx.leave_function();

    quote! {
        pub fn #mangled_name(&mut self, ctx: &mut ExecCtx, #(#params),*) -> #return_type {
            let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
            #(#ret_var_inits)*
            #body
            #implicit_return
        }
    }
}

/// Generate base constructor bodies to be inlined directly into the derived __constructor.
///
/// This is called from `codegen_function` when emitting a constructor. The result is
/// prepended to the constructor body, so the derived constructor's params are in scope.
///
/// For each base in C3 linearization order (base-first), resolves actual arg values from
/// modifier invocations or inheritance specifiers, binds them, and emits the body.
pub fn generate_base_constructor_chain(ctx: &mut CodegenCtx, func: &FunctionDefinition) -> TokenStream {
    let contract_id = match ctx.current_contract_id {
        Some(id) => id,
        None => return TokenStream::new(),
    };

    let contract = match ctx.ast.locate(contract_id) {
        Some(ASTNode::ContractDefinition(c)) => c.clone(),
        _ => return TokenStream::new(),
    };

    if contract.linearized_base_contracts.len() <= 1 {
        return TokenStream::new();
    }

    // Two-pass approach: first collect param bindings in most-derived-first order
    // (so that derived constructor params like Governor's `name_` are declared before
    // deeper base arg expressions like EIP712's `name = name_.clone()` reference them),
    // then collect bodies in base-first order (C3 linearization).

    // Pass 1: Collect param bindings from most-derived to least-derived.
    // Use forward iteration of linearized_base_contracts (most-derived first).
    // Track seen param names to avoid duplicate `let` bindings (Rust compile error).
    let mut all_bindings = Vec::new();
    let mut seen_params: std::collections::HashSet<String> = std::collections::HashSet::new();
    for &base_id in &contract.linearized_base_contracts {
        if base_id == contract_id {
            continue;
        }
        if let Some(ASTNode::ContractDefinition(base)) = ctx.ast.locate(base_id) {
            let base_ctor = base.children.iter().find_map(|&child_id| {
                if let Some(ASTNode::FunctionDefinition(f)) = ctx.ast.locate(child_id) {
                    if f.is_constructor { Some(f.clone()) } else { None }
                } else { None }
            });
            let base_func = match base_ctor {
                Some(c) => c,
                None => continue,
            };

            let mut param_names: Vec<proc_macro2::Ident> = Vec::new();
            if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(base_func.parameters) {
                for &param_id in &pl.parameters {
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                        param_names.push(format_ident!("{}", names::to_rust_ident(&var.name)));
                    }
                }
            }

            let arg_exprs = resolve_base_constructor_args_inline(ctx, &contract, base_id, func);

            for (i, param_ident) in param_names.iter().enumerate() {
                let param_name = param_ident.to_string();
                // Skip if we already have a binding for this name (most-derived wins)
                if seen_params.contains(&param_name) {
                    continue;
                }
                seen_params.insert(param_name);
                let val_expr = if let Some(expr) = arg_exprs.get(i) {
                    expr.clone()
                } else {
                    quote! { Value::Default }
                };
                all_bindings.push(quote! { let mut #param_ident = #val_expr; });
            }
        }
    }

    // Pass 2: Collect constructor bodies in base-first order (reversed linearization).
    // Include modifier inlining for base constructors with modifiers.
    // Each base's body is wrapped in a block with its OWN param bindings, so same-named
    // params across different bases get their correct values. The outer `all_bindings`
    // remain for the derived constructor's body to reference (first-wins is fine there).
    let mut all_bodies = Vec::new();
    for &base_id in contract.linearized_base_contracts.iter().rev() {
        if base_id == contract_id {
            continue;
        }
        if let Some(ASTNode::ContractDefinition(base)) = ctx.ast.locate(base_id) {
            let base_ctor = base.children.iter().find_map(|&child_id| {
                if let Some(ASTNode::FunctionDefinition(f)) = ctx.ast.locate(child_id) {
                    if f.is_constructor { Some(f.clone()) } else { None }
                } else { None }
            });
            let base_func = match base_ctor {
                Some(c) => c,
                None => continue,
            };

            // Generate scoped param bindings for this base's body.
            // These shadow the outer flat bindings, ensuring each base gets its own values.
            let mut scoped_bindings = Vec::new();
            if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(base_func.parameters) {
                let arg_exprs = resolve_base_constructor_args_inline(ctx, &contract, base_id, func);
                for (i, &param_id) in pl.parameters.iter().enumerate() {
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                        let param_ident = format_ident!("{}", names::to_rust_ident(&var.name));
                        let val_expr = if let Some(expr) = arg_exprs.get(i) {
                            expr.clone()
                        } else {
                            quote! { Value::Default }
                        };
                        scoped_bindings.push(quote! { let mut #param_ident = #val_expr; });
                    }
                }
            }

            ctx.codegen_source_contract_id = Some(base_id);
            ctx.enter_function(&base_func);

            // Check for non-base-specifier modifiers on this constructor
            let has_modifiers = base_func.modifiers.iter().any(|&mid| {
                if let Some(ASTNode::ModifierInvocation(inv)) = ctx.ast.locate(mid) {
                    inv.kind != Some(solc_ast_rs::ModifierInvocationKind::BaseConstructorSpecifier)
                } else {
                    false
                }
            });

            // Find the node_id of this base constructor for modifier inlining
            let base_ctor_node_id = base.children.iter().find_map(|&child_id| {
                if let Some(ASTNode::FunctionDefinition(f)) = ctx.ast.locate(child_id) {
                    if f.is_constructor { Some(child_id) } else { None }
                } else { None }
            }).unwrap_or(0);

            let body = if has_modifiers && base_ctor_node_id != 0 {
                crate::modifiers::inline_modifiers(ctx, base_ctor_node_id)
            } else if let Some(body_id) = base_func.body {
                ctx.codegen_node(body_id)
            } else {
                TokenStream::new()
            };

            ctx.leave_function();
            ctx.codegen_source_contract_id = None;

            // Wrap body with scoped param bindings so same-named params get correct values
            all_bodies.push(quote! { { #(#scoped_bindings)* #body } });
        }
    }

    if all_bindings.is_empty() && all_bodies.is_empty() {
        return TokenStream::new();
    }

    quote! {
        #(#all_bindings)*
        #(#all_bodies)*
    }
}

/// Resolve actual argument expressions for a base constructor.
/// Searches the hierarchy for modifier invocations or inheritance specifier args.
/// Since we're generating code inside the derived constructor, the derived constructor's
/// params are in scope and can be referenced by the arg expressions.
fn resolve_base_constructor_args_inline(
    ctx: &mut CodegenCtx,
    derived_contract: &ContractDefinition,
    target_base_id: NodeId,
    current_constructor: &FunctionDefinition,
) -> Vec<TokenStream> {
    use crate::expressions::codegen_expr;

    // First check the current (most-derived) constructor's modifier invocations
    for &mod_inv_id in &current_constructor.modifiers {
        if let Some(ASTNode::ModifierInvocation(inv)) = ctx.ast.locate(mod_inv_id) {
            if inv.kind != Some(ModifierInvocationKind::BaseConstructorSpecifier) {
                continue;
            }
            let target_id = match ctx.ast.locate(inv.modifier_name) {
                Some(ASTNode::Identifier(ident)) => ident.referenced_declaration,
                Some(ASTNode::IdentifierPath(ip)) => ip.referenced_declaration,
                _ => 0,
            };
            if target_id == target_base_id && !inv.arguments.is_empty() {
                // Args are in the current constructor's scope — just codegen them
                return inv.arguments.iter()
                    .map(|&arg_id| codegen_expr(ctx, arg_id))
                    .collect();
            }
        }
    }

    // Then check inheritance specifiers on the derived contract
    for &child_id in &derived_contract.children {
        if let Some(ASTNode::InheritanceSpecifier(spec)) = ctx.ast.locate(child_id) {
            let spec_target = match ctx.ast.locate(spec.base_type) {
                Some(ASTNode::UserDefinedTypeName(udt)) => udt.referenced_declaration,
                Some(ASTNode::IdentifierPath(ip)) => ip.referenced_declaration,
                _ => 0,
            };
            if spec_target == target_base_id && !spec.arguments.is_empty() {
                return spec.arguments.iter()
                    .map(|&arg_id| codegen_expr(ctx, arg_id))
                    .collect();
            }
        }
    }

    // Walk intermediate contracts in the linearization.
    // When an intermediate constructor passes its own params to a base, we must
    // substitute those params with the actual values the intermediate receives.
    for &lin_id in &derived_contract.linearized_base_contracts {
        let contract_id = derived_contract.linearized_base_contracts.first().copied().unwrap_or(0);
        if lin_id == contract_id {
            continue; // skip derived (already checked above)
        }
        if let Some(ASTNode::ContractDefinition(lin_contract)) = ctx.ast.locate(lin_id) {
            // Build a mapping from intermediate constructor param IDs → actual arg expressions
            // by recursively resolving what the intermediate constructor receives.
            let intermediate_ctor = lin_contract.children.iter().find_map(|&child_id| {
                if let Some(ASTNode::FunctionDefinition(f)) = ctx.ast.locate(child_id) {
                    if f.is_constructor { Some(f.clone()) } else { None }
                } else { None }
            });

            // Check constructor modifier invocations on intermediate contracts
            if let Some(ref inter_func) = intermediate_ctor {
                for &mod_inv_id in &inter_func.modifiers {
                    if let Some(ASTNode::ModifierInvocation(inv)) = ctx.ast.locate(mod_inv_id) {
                        if inv.kind != Some(ModifierInvocationKind::BaseConstructorSpecifier) {
                            continue;
                        }
                        let target_id = match ctx.ast.locate(inv.modifier_name) {
                            Some(ASTNode::Identifier(ident)) => ident.referenced_declaration,
                            Some(ASTNode::IdentifierPath(ip)) => ip.referenced_declaration,
                            _ => 0,
                        };
                        if target_id == target_base_id && !inv.arguments.is_empty() {
                            // Build param substitution map for the intermediate constructor
                            let param_subst = build_intermediate_param_subst(
                                ctx, derived_contract, lin_id, current_constructor, inter_func,
                            );

                            return inv.arguments.iter()
                                .map(|&arg_id| {
                                    // Check if this arg is a simple reference to an intermediate param
                                    if let Some(subst) = try_substitute_param(ctx, arg_id, &param_subst) {
                                        subst
                                    } else {
                                        codegen_expr(ctx, arg_id)
                                    }
                                })
                                .collect();
                        }
                    }
                }
            }

            // Check inheritance specifiers on intermediate contracts
            for &child_id in &lin_contract.children {
                if let Some(ASTNode::InheritanceSpecifier(spec)) = ctx.ast.locate(child_id) {
                    let spec_target = match ctx.ast.locate(spec.base_type) {
                        Some(ASTNode::UserDefinedTypeName(udt)) => udt.referenced_declaration,
                        Some(ASTNode::IdentifierPath(ip)) => ip.referenced_declaration,
                        _ => 0,
                    };
                    if spec_target == target_base_id && !spec.arguments.is_empty() {
                        // Also need param substitution here
                        let param_subst = if let Some(ref inter_func) = intermediate_ctor {
                            build_intermediate_param_subst(
                                ctx, derived_contract, lin_id, current_constructor, inter_func,
                            )
                        } else {
                            std::collections::HashMap::new()
                        };

                        return spec.arguments.iter()
                            .map(|&arg_id| {
                                if let Some(subst) = try_substitute_param(ctx, arg_id, &param_subst) {
                                    subst
                                } else {
                                    codegen_expr(ctx, arg_id)
                                }
                            })
                            .collect();
                    }
                }
            }
        }
    }

    Vec::new()
}

/// Build a substitution map from intermediate constructor parameter IDs to
/// the actual arg expressions that the derived class passes.
fn build_intermediate_param_subst(
    ctx: &mut CodegenCtx,
    derived_contract: &ContractDefinition,
    intermediate_id: NodeId,
    current_constructor: &FunctionDefinition,
    intermediate_ctor: &FunctionDefinition,
) -> std::collections::HashMap<i64, TokenStream> {
    use crate::expressions::codegen_expr;

    // Get the intermediate constructor's parameter IDs
    let mut param_ids: Vec<i64> = Vec::new();
    if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(intermediate_ctor.parameters) {
        for &param_id in &pl.parameters {
            param_ids.push(param_id);
        }
    }

    if param_ids.is_empty() {
        return std::collections::HashMap::new();
    }

    // Find the actual args passed to the intermediate constructor from:
    // 1. The derived constructor's modifier invocations
    let mut actual_args: Vec<TokenStream> = Vec::new();

    for &mod_inv_id in &current_constructor.modifiers {
        if let Some(ASTNode::ModifierInvocation(inv)) = ctx.ast.locate(mod_inv_id) {
            if inv.kind != Some(ModifierInvocationKind::BaseConstructorSpecifier) {
                continue;
            }
            let target_id = match ctx.ast.locate(inv.modifier_name) {
                Some(ASTNode::Identifier(ident)) => ident.referenced_declaration,
                Some(ASTNode::IdentifierPath(ip)) => ip.referenced_declaration,
                _ => 0,
            };
            if target_id == intermediate_id && !inv.arguments.is_empty() {
                actual_args = inv.arguments.iter()
                    .map(|&arg_id| codegen_expr(ctx, arg_id))
                    .collect();
                break;
            }
        }
    }

    // 2. Or from the derived contract's inheritance specifiers
    if actual_args.is_empty() {
        for &child_id in &derived_contract.children {
            if let Some(ASTNode::InheritanceSpecifier(spec)) = ctx.ast.locate(child_id) {
                let spec_target = match ctx.ast.locate(spec.base_type) {
                    Some(ASTNode::UserDefinedTypeName(udt)) => udt.referenced_declaration,
                    Some(ASTNode::IdentifierPath(ip)) => ip.referenced_declaration,
                    _ => 0,
                };
                if spec_target == intermediate_id && !spec.arguments.is_empty() {
                    actual_args = spec.arguments.iter()
                        .map(|&arg_id| codegen_expr(ctx, arg_id))
                        .collect();
                    break;
                }
            }
        }
    }

    // Build the map: param_id → actual_arg_expr
    let mut map = std::collections::HashMap::new();
    for (i, &param_id) in param_ids.iter().enumerate() {
        if let Some(arg_expr) = actual_args.get(i) {
            map.insert(param_id, arg_expr.clone());
        }
    }
    map
}

/// Check if an AST node is a simple Identifier referencing a parameter in the substitution map.
/// If so, return the substituted expression.
fn try_substitute_param(
    ctx: &CodegenCtx,
    node_id: NodeId,
    param_subst: &std::collections::HashMap<i64, TokenStream>,
) -> Option<TokenStream> {
    if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(node_id) {
        if let Some(subst) = param_subst.get(&ident.referenced_declaration) {
            return Some(subst.clone());
        }
    }
    None
}

/// Find the next contract in the C3 linearization after `current_contract_id`
/// that actually defines a function with the given name.
/// Used to resolve `super.foo()` calls — skips intermediate contracts that don't have the method.
pub fn resolve_super_contract(ast: &ASTContext, derived_id: NodeId, current_id: NodeId, method_name: &str) -> Option<NodeId> {
    let contract = match ast.locate(derived_id) {
        Some(ASTNode::ContractDefinition(c)) => c,
        _ => return None,
    };

    let mut found_current = false;
    for &base_id in &contract.linearized_base_contracts {
        if !found_current {
            if base_id == current_id {
                found_current = true;
            }
            continue;
        }
        // After finding current, scan forward for a contract that has method_name
        if contract_has_function(ast, base_id, method_name) {
            return Some(base_id);
        }
    }

    None
}

/// Find the NodeId of a function with the given name in a contract.
/// When multiple overloads exist, returns the first match by name only.
/// Use `find_function_in_contract_with_params` for exact overload resolution.
pub fn find_function_in_contract(ast: &ASTContext, contract_id: NodeId, name: &str) -> Option<NodeId> {
    if let Some(ASTNode::ContractDefinition(c)) = ast.locate(contract_id) {
        for &child_id in &c.children {
            if let Some(ASTNode::FunctionDefinition(f)) = ast.locate(child_id) {
                if f.name == name {
                    return Some(child_id);
                }
            }
        }
    }
    None
}

/// Find the NodeId of a function with the given name AND matching parameter types.
/// `param_type_strings` contains the type_string for each parameter.
/// Falls back to name-only match if no exact overload is found.
pub fn find_function_in_contract_with_params(
    ast: &ASTContext,
    contract_id: NodeId,
    name: &str,
    param_type_strings: &[String],
) -> Option<NodeId> {
    if let Some(ASTNode::ContractDefinition(c)) = ast.locate(contract_id) {
        let mut name_match = None;
        for &child_id in &c.children {
            if let Some(ASTNode::FunctionDefinition(f)) = ast.locate(child_id) {
                if f.name != name {
                    continue;
                }
                // Check parameter types
                if let Some(ASTNode::ParameterList(pl)) = ast.locate(f.parameters) {
                    let candidate_types: Vec<String> = pl.parameters.iter().filter_map(|&pid| {
                        if let Some(ASTNode::VariableDeclaration(v)) = ast.locate(pid) {
                            Some(v.type_string.clone())
                        } else {
                            None
                        }
                    }).collect();
                    if candidate_types.len() == param_type_strings.len()
                        && candidate_types.iter().zip(param_type_strings).all(|(a, b)| a == b)
                    {
                        return Some(child_id); // Exact match
                    }
                }
                if name_match.is_none() {
                    name_match = Some(child_id); // Fallback: first name match
                }
            }
        }
        return name_match;
    }
    None
}

/// Check if a contract defines a function with the given name.
fn contract_has_function(ast: &ASTContext, contract_id: NodeId, name: &str) -> bool {
    if let Some(ASTNode::ContractDefinition(c)) = ast.locate(contract_id) {
        c.children.iter().any(|&child_id| {
            matches!(ast.locate(child_id), Some(ASTNode::FunctionDefinition(f)) if f.name == name)
        })
    } else {
        false
    }
}

/// Check if a contract ID is in the linearization chain of the given derived contract.
pub fn is_in_linearization(ast: &ASTContext, derived_id: NodeId, target_id: NodeId) -> bool {
    if let Some(ASTNode::ContractDefinition(c)) = ast.locate(derived_id) {
        c.linearized_base_contracts.contains(&target_id)
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_inheritance_compiles() {
        // Real tests require an ASTContext with multiple contracts
    }
}
