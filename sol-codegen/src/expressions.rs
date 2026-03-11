use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use solc_ast_rs::LiteralKind;
use solc_ast_rs::FunctionCallKind;
use solc_ast_rs::ast::constants::{Subdenomination, EtherUnit, TimeUnit};
use solc_ast_rs::ast::nodes::*;
use solc_ast_rs::ast::node_id::NodeId;

use crate::codegen::CodegenCtx;
use crate::names;
use crate::type_mapping;

/// Pre-evaluate function call arguments into temporaries.
/// This avoids double-borrow issues when args contain nested calls that also take `&mut ctx`.
fn pre_eval_args(_ctx: &mut CodegenCtx, args: &[TokenStream]) -> (Vec<TokenStream>, Vec<proc_macro2::Ident>) {
    let mut stmts = Vec::new();
    let mut names = Vec::new();
    for (i, arg) in args.iter().enumerate() {
        let temp = format_ident!("__arg_{}", i);
        stmts.push(quote! { let #temp = #arg; });
        names.push(temp);
    }
    (stmts, names)
}

/// Pre-evaluate args with storage-param awareness.
/// For args at indices in `storage_param_indices`:
/// - Generates `let mut __arg_i = <expr>;` (mutable temp)
/// - Uses `&mut __arg_i` as the call argument
/// - Returns write-back tokens to execute after the call
///
/// `arg_node_ids` are the original argument expression NodeIds from the FunctionCall.
fn pre_eval_args_with_storage(
    ctx: &mut CodegenCtx,
    args: &[TokenStream],
    arg_node_ids: &[NodeId],
    storage_param_indices: &std::collections::HashSet<usize>,
) -> (Vec<TokenStream>, Vec<TokenStream>, Vec<TokenStream>) {
    let mut pre_stmts = Vec::new();
    let mut call_args = Vec::new();
    let mut write_backs = Vec::new();

    for (i, arg) in args.iter().enumerate() {
        let temp = format_ident!("__arg_{}", i);

        if storage_param_indices.contains(&i) {
            // Storage param — need mutable temp + &mut + write-back
            let arg_node_id = arg_node_ids.get(i).copied().unwrap_or(-1);
            let is_forwarding_storage_param = is_storage_param_ref(ctx, arg_node_id);

            if is_forwarding_storage_param {
                // Forwarding: arg is already `&mut Value` (a storage param from our function).
                // Pass it directly — no clone, no write-back needed.
                let arg_ident = get_arg_ident(ctx, arg_node_id);
                call_args.push(arg_ident);
                continue;
            }

            // Clone into mutable temp
            pre_stmts.push(quote! { let mut #temp = #arg; });
            call_args.push(quote! { &mut #temp });

            // Generate write-back: write temp back to original storage location
            if let Some(wb) = generate_writeback(ctx, arg_node_id, quote! { #temp }) {
                write_backs.push(wb);
            }
        } else {
            // Regular arg — same as pre_eval_args
            pre_stmts.push(quote! { let #temp = #arg; });
            call_args.push(quote! { #temp });
        }
    }

    (pre_stmts, call_args, write_backs)
}

/// Check if a Solidity type_string represents a memory struct type.
/// Only structs need `&mut` pass-by-reference in library functions because
/// struct field mutations must be visible to the caller.
/// Arrays/bytes/string use Yul-level pointer operations and work correctly by value.
fn is_memory_reference_type_str(type_string: &str) -> bool {
    type_string.trim().starts_with("struct ")
}

/// Check if an argument expression is a storage param being forwarded.
fn is_storage_param_ref(ctx: &CodegenCtx, node_id: NodeId) -> bool {
    if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(node_id) {
        ctx.is_storage_param(ident.referenced_declaration)
    } else {
        false
    }
}

/// Get the TokenStream for forwarding a storage param directly.
fn get_arg_ident(ctx: &CodegenCtx, node_id: NodeId) -> TokenStream {
    if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(node_id) {
        let name = format_ident!("{}", names::to_rust_ident(&ident.name));
        quote! { #name }
    } else {
        quote! { &mut Value::Default }
    }
}

/// Generate write-back tokens for a storage-param argument after the call returns.
/// Returns None if the arg doesn't need write-back (e.g., it's a pure expression).
/// Get the type_string of an expression node.
fn expr_type_string(ctx: &CodegenCtx, node_id: NodeId) -> Option<String> {
    match ctx.ast.locate(node_id)? {
        ASTNode::Identifier(n) => Some(n.expr.type_string.clone()),
        ASTNode::IndexAccess(n) => Some(n.expr.type_string.clone()),
        ASTNode::MemberAccess(n) => Some(n.expr.type_string.clone()),
        ASTNode::FunctionCall(n) => Some(n.expr.type_string.clone()),
        ASTNode::Literal(n) => Some(n.expr.type_string.clone()),
        _ => None,
    }
}

fn generate_writeback(ctx: &mut CodegenCtx, arg_node_id: NodeId, temp: TokenStream) -> Option<TokenStream> {
    let node = ctx.ast.locate(arg_node_id)?;
    match node {
        ASTNode::Identifier(ident) => {
            let ref_id = ident.referenced_declaration;
            // Check if it's a storage ref (aliased) — write back through StoragePath
            if let Some(path) = ctx.get_storage_ref(ref_id) {
                // In view/pure functions, suppress storage write-backs (EVM staticcall semantics)
                if ctx.in_view_or_pure { return None; }
                return Some(path.write_tokens(temp));
            }
            // Check if it's a state var — write back to self.field
            if ctx.is_state_var(ref_id) {
                // In view/pure functions, suppress storage write-backs (EVM staticcall semantics)
                if ctx.in_view_or_pure { return None; }
                let field_name = format_ident!("{}", ctx.resolve_state_var_field_name(ref_id, &ident.name));
                return Some(quote! { self.#field_name = #temp });
            }
            // Regular local var — write back directly (safe in view/pure, it's local)
            let var_name = format_ident!("{}", names::to_rust_ident(&ident.name));
            Some(quote! { #var_name = #temp })
        }
        ASTNode::MemberAccess(ma) => {
            // Field access on a struct — write back via set_field on the base expression.
            // e.g., set._inner → set.set_field("_inner", __arg_0)
            let field_str = &ma.member_name;
            if let Some(ASTNode::Identifier(base_ident)) = ctx.ast.locate(ma.expression) {
                let ref_id = base_ident.referenced_declaration;
                if ctx.is_storage_param(ref_id) {
                    // In view/pure functions, suppress storage write-backs (EVM staticcall semantics)
                    if ctx.in_view_or_pure { return None; }
                    let var_name = format_ident!("{}", names::to_rust_ident(&base_ident.name));
                    return Some(quote! { #var_name.set_field(#field_str, #temp) });
                }
                if ctx.is_state_var(ref_id) {
                    // In view/pure functions, suppress storage write-backs (EVM staticcall semantics)
                    if ctx.in_view_or_pure { return None; }
                    let state_field = format_ident!("{}", ctx.resolve_state_var_field_name(ref_id, &base_ident.name));
                    return Some(quote! { self.#state_field.set_field(#field_str, #temp) });
                }
                // Local variable
                let var_name = format_ident!("{}", names::to_rust_ident(&base_ident.name));
                return Some(quote! { #var_name.set_field(#field_str, #temp) });
            }
            // Nested base (e.g., map[key].field or struct.inner.field) — recursive write-back
            let base_read = codegen_expr(ctx, ma.expression);
            let inner_wb = generate_writeback(ctx, ma.expression, quote! { __wb_base });
            if let Some(inner) = inner_wb {
                return Some(quote! { {
                    let mut __wb_base = #base_read;
                    __wb_base.set_field(#field_str, #temp);
                    #inner;
                } });
            }
            None
        }
        ASTNode::IndexAccess(ia) => {
            // Index access on a mapping/array — write back via set operation on the base.
            // Handles nested cases like map[k1][k2] with read-modify-write chains.
            //
            // In view/pure functions, suppress storage write-backs if the base resolves
            // to a state variable (EVM staticcall semantics).
            if ctx.in_view_or_pure && index_access_base_is_state_var(ctx, ia.base_expression) {
                return None;
            }
            let index_id = ia.index_expression?;
            let key_expr = codegen_expr(ctx, index_id);
            let base_id = ia.base_expression;

            // Determine if base is a mapping (vs array) from the base expression's type_string
            let is_mapping = expr_type_string(ctx, base_id)
                .map(|ts| ts.starts_with("mapping"))
                .unwrap_or(false);

            // Check if the base itself needs a recursive write-back (nested mapping/struct)
            let base_needs_writeback = matches!(
                ctx.ast.locate(base_id),
                Some(ASTNode::IndexAccess(_)) | Some(ASTNode::MemberAccess(_))
            ) && !matches!(
                ctx.ast.locate(base_id),
                Some(ASTNode::MemberAccess(ma)) if {
                    // Simple field on identifier — codegen_base_assign_tokens handles this
                    matches!(ctx.ast.locate(ma.expression), Some(ASTNode::Identifier(_)))
                }
            );

            if base_needs_writeback {
                // Nested case: e.g., map[k1][k2] or struct.field[key]
                // Read base → modify → write back to base
                let base_read = codegen_expr(ctx, base_id);
                let inner_wb = generate_writeback(ctx, base_id, quote! { __wb_inner });
                if let Some(inner) = inner_wb {
                    if is_mapping {
                        Some(quote! { {
                            let mut __wb_inner = #base_read;
                            mapping::value_mapping_set(&mut __wb_inner, &#key_expr, #temp);
                            #inner;
                        } })
                    } else {
                        Some(quote! { {
                            let mut __wb_inner = #base_read;
                            array::value_array_set(&mut __wb_inner, &#key_expr, #temp, &mut ctx.mem)?;
                            #inner;
                        } })
                    }
                } else {
                    None
                }
            } else {
                // Simple case: base is an Identifier or simple MemberAccess
                let base_assign = codegen_base_assign_tokens(ctx, base_id);
                if is_mapping {
                    Some(quote! { mapping::value_mapping_set(#base_assign, &#key_expr, #temp) })
                } else {
                    Some(quote! { array::value_array_set(#base_assign, &#key_expr, #temp, &mut ctx.mem)? })
                }
            }
        }
        _ => None, // Complex expressions — no write-back target
    }
}

/// Walk through IndexAccess/MemberAccess chains to check if the root resolves to a state variable.
fn index_access_base_is_state_var(ctx: &CodegenCtx, base_id: NodeId) -> bool {
    match ctx.ast.locate(base_id) {
        Some(ASTNode::Identifier(ident)) => ctx.is_state_var(ident.referenced_declaration),
        Some(ASTNode::MemberAccess(ma)) => {
            if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(ma.expression) {
                ctx.is_state_var(ident.referenced_declaration)
            } else {
                index_access_base_is_state_var(ctx, ma.expression)
            }
        }
        Some(ASTNode::IndexAccess(ia)) => index_access_base_is_state_var(ctx, ia.base_expression),
        _ => false,
    }
}

/// Generate push/pop code for storage slot tracking around library calls with storage params.
/// Returns (push_stmts, pop_stmts) to wrap around the call.
fn generate_storage_slot_tracking(
    ctx: &mut CodegenCtx,
    callee_func_id: NodeId,
    arg_node_ids: &[NodeId],
    storage_param_indices: &std::collections::HashSet<usize>,
) -> (Vec<TokenStream>, Vec<TokenStream>) {
    let mut pushes = Vec::new();
    let mut pops = Vec::new();

    // Get callee param names
    let callee_params = if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(callee_func_id) {
        if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(fd.parameters) {
            pl.parameters.clone()
        } else { vec![] }
    } else { vec![] };

    for &i in storage_param_indices {
        let param_id = match callee_params.get(i) {
            Some(&id) => id,
            None => continue,
        };
        let param_name = if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
            names::to_rust_ident(&var.name)
        } else { continue };

        let arg_node_id = arg_node_ids.get(i).copied().unwrap_or(-1);
        if let Some(slot_expr) = compute_arg_slot_expr(ctx, arg_node_id) {
            let param_name_str = param_name.clone();
            pushes.push(quote! {
                ctx.storage_ref_slots.push((#param_name_str, #slot_expr));
            });
            pops.push(quote! {
                ctx.storage_ref_slots.pop();
            });
        }
    }

    (pushes, pops)
}

/// Generate push/pop code for storage slot tracking for "using for" calls
/// where the first param is the object (not in arg_node_ids).
fn generate_storage_slot_tracking_using_for(
    ctx: &mut CodegenCtx,
    callee_func_id: NodeId,
    obj_node_id: NodeId,
    arg_node_ids: &[NodeId],
) -> (Vec<TokenStream>, Vec<TokenStream>) {
    let mut pushes = Vec::new();
    let mut pops = Vec::new();

    // Get callee param names — first param is the "self" (object)
    let callee_params = if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(callee_func_id) {
        if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(fd.parameters) {
            pl.parameters.clone()
        } else { vec![] }
    } else { vec![] };

    // First param — the object
    if let Some(&first_param_id) = callee_params.first() {
        if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(first_param_id) {
            if var.storage_location == solc_ast_rs::ast::constants::DataLocation::Storage {
                let param_name = names::to_rust_ident(&var.name);
                if let Some(slot_expr) = compute_arg_slot_expr(ctx, obj_node_id) {
                    let param_name_str = param_name.clone();
                    pushes.push(quote! {
                        ctx.storage_ref_slots.push((#param_name_str, #slot_expr));
                    });
                    pops.push(quote! {
                        ctx.storage_ref_slots.pop();
                    });
                }
            }
        }
    }

    // Remaining params (indices 1+) that are storage
    for (j, &param_id) in callee_params.iter().enumerate().skip(1) {
        if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
            if var.storage_location == solc_ast_rs::ast::constants::DataLocation::Storage {
                let param_name = names::to_rust_ident(&var.name);
                // arg_node_ids maps to callee params at index j-1 (since obj is param 0)
                let arg_node_id = arg_node_ids.get(j - 1).copied().unwrap_or(-1);
                if let Some(slot_expr) = compute_arg_slot_expr(ctx, arg_node_id) {
                    let param_name_str = param_name.clone();
                    pushes.push(quote! {
                        ctx.storage_ref_slots.push((#param_name_str, #slot_expr));
                    });
                    pops.push(quote! {
                        ctx.storage_ref_slots.pop();
                    });
                }
            }
        }
    }

    (pushes, pops)
}

/// Compute a TokenStream expression that evaluates to the storage slot (U256)
/// for a given argument expression node.
fn compute_arg_slot_expr(ctx: &mut CodegenCtx, arg_node_id: NodeId) -> Option<TokenStream> {
    let node = ctx.ast.locate(arg_node_id)?;
    match node {
        ASTNode::Identifier(ident) => {
            let ref_id = ident.referenced_declaration;
            // Case 1: State variable — slot from storage_layout (compile-time constant)
            if ctx.is_state_var(ref_id) {
                if let Some(ref layout) = ctx.storage_layout {
                    if let Some(slot_info) = layout.iter().find(|s| s.var_id == ref_id) {
                        let slot = slot_info.slot;
                        return Some(quote! { U256::from(#slot) });
                    }
                }
            }
            // Case 2: Storage param — runtime lookup from ctx.storage_ref_slots
            if ctx.is_storage_param(ref_id) {
                let param_name_str = names::to_rust_ident(&ident.name);
                return Some(quote! { ctx.resolve_storage_ref_or_zero(#param_name_str) });
            }
            None
        }
        ASTNode::MemberAccess(ma) => {
            // Case 3: Field access on a storage param or state var
            // e.g., self_._data → slot_of_self_ + field_offset_of_data
            let base_slot = compute_arg_slot_expr(ctx, ma.expression)?;
            let (slot_off, _, _) = compute_struct_field_offset_from_expr(ctx, ma)?;
            Some(quote! { #base_slot + U256::from(#slot_off) })
        }
        ASTNode::IndexAccess(ia) => {
            // Case 4: Mapping access — e.g., _delegateCheckpoints[account]
            // Derived slot = keccak256(key_padded ++ base_slot_padded)
            let base_slot = compute_arg_slot_expr(ctx, ia.base_expression)?;
            if let Some(index_id) = ia.index_expression {
                let key_expr = codegen_expr(ctx, index_id);
                Some(quote! { {
                    let __map_key = (#key_expr).to_u256();
                    let __map_base = #base_slot;
                    let mut __map_input = [0u8; 64];
                    __map_input[..32].copy_from_slice(&__map_key.to_be_bytes::<32>());
                    __map_input[32..].copy_from_slice(&__map_base.to_be_bytes::<32>());
                    let __map_hash = alloy_primitives::keccak256(&__map_input);
                    let __derived = U256::from_be_slice(__map_hash.as_slice());
                    if let Some(ref mut __kl) = ctx.keccak_log {
                        __kl.record(&__map_input, __derived);
                    }
                    __derived
                } })
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Compute the storage slot offset of a struct field accessed via MemberAccess.
/// Returns the slot offset of the field within its parent struct.
/// Returns (slot_offset, byte_offset, size_bytes) for a struct field accessed on a storage pointer.
fn compute_struct_field_offset_from_expr(ctx: &CodegenCtx, ma: &MemberAccess) -> Option<(u64, u64, u64)> {
    // Get the type of the base expression to find the struct definition
    // The base expression's type_string tells us the struct type
    let base_node = ctx.ast.locate(ma.expression)?;
    let base_type_string = match base_node {
        ASTNode::Identifier(ident) => {
            // Look up the variable declaration to get its type
            let ref_id = ident.referenced_declaration;
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(ref_id) {
                // Find struct def from the var decl
                if let Some(struct_def_id) = crate::storage_layout::resolve_struct_def_id(ctx.ast, ref_id) {
                    let (slot_offset, byte_offset) = crate::storage_layout::compute_struct_field_slot_offset(
                        ctx.ast, struct_def_id, &ma.member_name,
                    )?;
                    let size = compute_field_size_from_struct(ctx, struct_def_id, &ma.member_name);
                    return Some((slot_offset, byte_offset, size));
                }
                var.type_string.clone()
            } else {
                return None;
            }
        }
        _ => return None,
    };

    // Fallback: try to find struct def by type_string
    let struct_name = base_type_string
        .strip_prefix("struct ")
        .unwrap_or(&base_type_string)
        .split_whitespace()
        .next()
        .unwrap_or(&base_type_string);

    for (id, node) in ctx.ast.iter() {
        if let ASTNode::StructDefinition(sd) = node {
            let fq_name = format!("{}.{}", ctx.ast.locate(sd.scope)
                .map(|n| match n {
                    ASTNode::ContractDefinition(c) => c.name.as_str(),
                    _ => "",
                })
                .unwrap_or(""), sd.name);
            if fq_name == struct_name || sd.name == struct_name {
                let (slot_offset, byte_offset) = crate::storage_layout::compute_struct_field_slot_offset(
                    ctx.ast, *id, &ma.member_name,
                )?;
                let size = compute_field_size_from_struct(ctx, *id, &ma.member_name);
                return Some((slot_offset, byte_offset, size));
            }
        }
    }

    None
}

/// Get the storage size in bytes for a struct field by name.
fn compute_field_size_from_struct(ctx: &CodegenCtx, struct_def_id: NodeId, field_name: &str) -> u64 {
    if let Some(ASTNode::StructDefinition(sd)) = ctx.ast.locate(struct_def_id) {
        for &member_id in &sd.members {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(member_id) {
                if var.name == field_name {
                    return crate::storage_layout::storage_size_bytes(&var.type_string);
                }
            }
        }
    }
    32
}

/// Compute the storage slot offset for a struct field on a storage pointer variable.
/// Given a variable declaration ID (which has a struct type) and a field name,
/// resolves the struct definition and returns the field's slot offset.
/// Returns (slot_offset, byte_offset, size_bytes) for a struct field on a storage pointer variable.
fn compute_storage_pointer_field_offset(ctx: &CodegenCtx, var_decl_id: NodeId, field_name: &str) -> Option<(u64, u64, u64)> {
    // Try to resolve the struct definition from the variable declaration
    if let Some(struct_def_id) = crate::storage_layout::resolve_struct_def_id(ctx.ast, var_decl_id) {
        let (slot_offset, byte_offset) = crate::storage_layout::compute_struct_field_slot_offset(
            ctx.ast, struct_def_id, field_name,
        )?;
        let size = compute_field_size_from_struct(ctx, struct_def_id, field_name);
        return Some((slot_offset, byte_offset, size));
    }

    // Fallback: try by type_string
    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(var_decl_id) {
        let type_str = var.type_string
            .strip_prefix("struct ")
            .unwrap_or(&var.type_string)
            .split_whitespace()
            .next()
            .unwrap_or(&var.type_string);

        for (id, node) in ctx.ast.iter() {
            if let ASTNode::StructDefinition(sd) = node {
                let fq_name = format!("{}.{}", ctx.ast.locate(sd.scope)
                    .map(|n| match n {
                        ASTNode::ContractDefinition(c) => c.name.as_str(),
                        _ => "",
                    })
                    .unwrap_or(""), sd.name);
                if fq_name == type_str || sd.name == type_str {
                    let (slot_offset, byte_offset) = crate::storage_layout::compute_struct_field_slot_offset(
                        ctx.ast, *id, field_name,
                    )?;
                    let size = compute_field_size_from_struct(ctx, *id, field_name);
                    return Some((slot_offset, byte_offset, size));
                }
            }
        }
    }

    None
}

/// Compute the storage slot offset for a struct field on a storage pointer function call's return type.
/// Given a function call node ID (returning a storage pointer) and a field name,
/// resolves the return struct type and returns the field's slot offset.
/// Returns (slot_offset, byte_offset, size_bytes) for a struct field accessed via a storage pointer function call.
fn compute_storage_pointer_return_field_offset(ctx: &CodegenCtx, fc_node_id: NodeId, field_name: &str) -> Option<(u64, u64, u64)> {
    let fc = match ctx.ast.locate(fc_node_id) {
        Some(ASTNode::FunctionCall(fc)) => fc,
        _ => return None,
    };

    // The type_string of the function call expression contains the return type
    // e.g., "function (...) pure returns (struct Checkpoints.Checkpoint256 storage pointer)"
    let type_str = &fc.expr.type_string;

    // Extract the struct name from the return type
    // Look for "struct X" in the type string
    let struct_name = if let Some(pos) = type_str.find("struct ") {
        let rest = &type_str[pos + 7..]; // skip "struct "
        // Take until next non-identifier char (space, comma, paren, etc.)
        rest.split(|c: char| c == ' ' || c == ',' || c == ')').next()?
    } else {
        return None;
    };

    // Search for the struct definition by name
    for (id, node) in ctx.ast.iter() {
        if let ASTNode::StructDefinition(sd) = node {
            let fq_name = format!("{}.{}", ctx.ast.locate(sd.scope)
                .map(|n| match n {
                    ASTNode::ContractDefinition(c) => c.name.as_str(),
                    _ => "",
                })
                .unwrap_or(""), sd.name);
            if fq_name == struct_name || sd.name == struct_name {
                let (slot_offset, byte_offset) = crate::storage_layout::compute_struct_field_slot_offset(
                    ctx.ast, *id, field_name,
                )?;
                let size = compute_field_size_from_struct(ctx, *id, field_name);
                return Some((slot_offset, byte_offset, size));
            }
        }
    }

    None
}

/// Check if calling a function with storage params requires materialize/reconcile.
/// Returns true if any storage param arg is a state variable (contract→library boundary).
fn needs_materialize_reconcile(
    ctx: &CodegenCtx,
    callee_func_id: NodeId,
    arg_node_ids: &[NodeId],
    storage_param_indices: &std::collections::HashSet<usize>,
) -> bool {
    // Only materialize/reconcile if the callee (transitively) uses inline assembly.
    // Otherwise we'd corrupt the in-memory Value representation by serializing to
    // flat slot storage and back for no reason.
    if !callee_uses_assembly(ctx, callee_func_id) {
        return false;
    }
    for &i in storage_param_indices {
        let arg_node_id = match arg_node_ids.get(i) {
            Some(&id) => id,
            None => continue,
        };
        if is_state_var_expr(ctx, arg_node_id) {
            return true;
        }
    }
    false
}

/// Check if a callee function (or any function it calls) contains inline assembly.
fn callee_uses_assembly(ctx: &CodegenCtx, func_id: NodeId) -> bool {
    callee_uses_assembly_recursive(ctx, func_id, &mut std::collections::HashSet::new())
}

fn callee_uses_assembly_recursive(
    ctx: &CodegenCtx,
    func_id: NodeId,
    visited: &mut std::collections::HashSet<NodeId>,
) -> bool {
    if !visited.insert(func_id) {
        return false; // already visited, avoid infinite loops
    }
    let fd = match ctx.ast.locate(func_id) {
        Some(ASTNode::FunctionDefinition(fd)) => fd.clone(),
        _ => return false,
    };
    // Check direct assembly in this function's body
    if let Some(body_id) = fd.body {
        if crate::declarations::func_has_assembly(ctx, body_id) {
            return true;
        }
        // Check transitive calls: walk the body looking for FunctionCall nodes
        // that reference other internal/library functions
        if body_calls_assembly(ctx, body_id, visited) {
            return true;
        }
    }
    false
}

/// Walk a node tree looking for FunctionCall nodes whose callees use assembly.
fn body_calls_assembly(
    ctx: &CodegenCtx,
    node_id: NodeId,
    visited: &mut std::collections::HashSet<NodeId>,
) -> bool {
    let node = match ctx.ast.locate(node_id) {
        Some(n) => n.clone(),
        None => return false,
    };
    // Check all children
    for child_id in node.children_ids() {
        if let Some(ASTNode::FunctionCall(call)) = ctx.ast.locate(child_id) {
            // Resolve the callee
            let callee_id = resolve_callee_func_id(ctx, call.expression);
            if callee_id > 0 && callee_uses_assembly_recursive(ctx, callee_id, visited) {
                return true;
            }
        }
        if body_calls_assembly(ctx, child_id, visited) {
            return true;
        }
    }
    false
}

/// Resolve a FunctionCall expression to its FunctionDefinition NodeId.
fn resolve_callee_func_id(ctx: &CodegenCtx, expr_id: NodeId) -> NodeId {
    match ctx.ast.locate(expr_id) {
        Some(ASTNode::Identifier(ident)) => {
            if let Some(ASTNode::FunctionDefinition(_)) = ctx.ast.locate(ident.referenced_declaration) {
                return ident.referenced_declaration;
            }
        }
        Some(ASTNode::MemberAccess(ma)) => {
            if let Some(ASTNode::FunctionDefinition(_)) = ctx.ast.locate(ma.referenced_declaration) {
                return ma.referenced_declaration;
            }
        }
        _ => {}
    }
    0
}

/// Check if a single expression node is a state var (for using-for first-param check).
fn is_state_var_expr(ctx: &CodegenCtx, node_id: NodeId) -> bool {
    match ctx.ast.locate(node_id) {
        Some(ASTNode::Identifier(ident)) => ctx.is_state_var(ident.referenced_declaration),
        // mapping[key] or array[index] — check if the base expression is a state var
        Some(ASTNode::IndexAccess(ia)) => is_state_var_expr(ctx, ia.base_expression),
        // obj.field — check if the base expression is a state var
        Some(ASTNode::MemberAccess(ma)) => is_state_var_expr(ctx, ma.expression),
        _ => false,
    }
}

/// Try to generate a TokenStream expression for the storage slot of a storage-backed array.
/// Returns None if the array is not storage-backed or the slot cannot be determined.
fn storage_slot_expr_for_array(ctx: &CodegenCtx, node_id: NodeId) -> Option<proc_macro2::TokenStream> {
    match ctx.ast.locate(node_id) {
        Some(ASTNode::Identifier(ident)) => {
            let ref_id = ident.referenced_declaration;
            if ctx.is_state_var(ref_id) {
                // State variable — slot is known at compile time
                let slot = ctx.get_state_var_slot(ref_id)?;
                let slot_lit = proc_macro2::Literal::u64_unsuffixed(slot);
                Some(quote! { U256::from(#slot_lit) })
            } else if ctx.is_storage_param(ref_id) {
                // Storage param — slot is in ctx.storage_ref_slots at runtime
                let name = names::to_rust_ident(&ident.name);
                let name_str = name.as_str().to_owned();
                Some(quote! { ctx.resolve_storage_ref_or_zero(#name_str) })
            } else {
                None
            }
        }
        Some(ASTNode::MemberAccess(ma)) => {
            // field access on a storage-backed object — base_slot + field_offset
            let base_slot = storage_slot_expr_for_array(ctx, ma.expression)?;
            // Compute field offset within the struct (simple: look up the struct layout)
            // For now, use the member's referenced_declaration to find the offset
            let field_offset = compute_field_offset(ctx, ma.referenced_declaration);
            let offset_lit = proc_macro2::Literal::u64_unsuffixed(field_offset);
            Some(quote! { #base_slot + U256::from(#offset_lit) })
        }
        _ => None,
    }
}

/// Compute the storage slot offset of a struct field from its declaration ID.
/// Uses proper Solidity storage packing rules (not just field index).
fn compute_field_offset(ctx: &CodegenCtx, field_ref_id: i64) -> u64 {
    // Look up the VariableDeclaration for the field
    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(field_ref_id) {
        // Find the containing struct to determine field ordering
        if let Some(ASTNode::StructDefinition(_)) = ctx.ast.locate(var.scope) {
            // Use the proper packing-aware layout computation
            if let Some((slot_offset, _byte_offset)) = crate::storage_layout::compute_struct_field_slot_offset(
                ctx.ast,
                var.scope,
                &var.name,
            ) {
                return slot_offset;
            }
        }
    }
    0
}

/// Generate code to reconstruct a using-for object from flat storage when it's Default.
/// This is needed when the object comes from a mapping access (e.g., `_delegateCheckpoints[account]`)
/// and the data was written via assembly sload/sstore, not high-level Value.
fn generate_storage_reconstruction(ctx: &mut CodegenCtx, expr_id: NodeId) -> TokenStream {
    // Only for IndexAccess (mapping) on a state var
    let ia = match ctx.ast.locate(expr_id) {
        Some(ASTNode::IndexAccess(ia)) => ia.clone(),
        _ => return quote! {},
    };
    if !is_state_var_expr(ctx, ia.base_expression) {
        return quote! {};
    }

    // Find the mapping's VarSlotInfo from storage_layout
    let layout = match &ctx.storage_layout {
        Some(l) => l,
        None => return quote! {},
    };

    // Get the state var id
    let var_id = match ctx.ast.locate(ia.base_expression) {
        Some(ASTNode::Identifier(ident)) => ident.referenced_declaration,
        _ => return quote! {},
    };
    let slot_info = match layout.iter().find(|s| s.var_id == var_id) {
        Some(info) => info,
        None => return quote! {},
    };

    // Must be a mapping
    if !slot_info.type_string.starts_with("mapping(") {
        return quote! {};
    }

    // Extract value type from mapping type_string
    let val_type = if let Some(idx) = slot_info.type_string.find(" => ") {
        let rest = &slot_info.type_string[idx + 4..];
        rest.strip_suffix(')').unwrap_or(rest).to_string()
    } else {
        return quote! {};
    };

    let val_type_str = val_type.as_str();
    let base_slot_val = slot_info.slot;

    // Get key expression
    let key_id = match ia.index_expression {
        Some(id) => id,
        None => return quote! {},
    };
    let key_expr = codegen_expr(ctx, key_id);

    // Generate struct_fields for the value type (if it's a struct)
    let struct_fields_tokens = if val_type.starts_with("struct ") {
        generate_struct_fields_for_mapping_value_type(ctx, &val_type)
    } else {
        quote! { vec![] }
    };

    quote! {
        // Reconstruct __using_for_obj from flat storage if it's Default
        if matches!(__using_for_obj, Value::Default) {
            let __recon_key = (#key_expr).to_u256();
            let __recon_base = U256::from(#base_slot_val);
            let mut __recon_input = [0u8; 64];
            __recon_input[..32].copy_from_slice(&__recon_key.to_be_bytes::<32>());
            __recon_input[32..].copy_from_slice(&__recon_base.to_be_bytes::<32>());
            let __recon_hash = alloy_primitives::keccak256(&__recon_input);
            let __recon_slot = U256::from_be_slice(__recon_hash.as_slice());
            if let Some(ref mut __kl) = ctx.keccak_log {
                __kl.record(&__recon_input, __recon_slot);
            }
            let __recon_storage = std::rc::Rc::make_mut(&mut ctx.storage).entry(ctx.this).or_default();
            let mut __recon_kl = sol_sym_engine::storage_oracle::KeccakLog::new();
            __using_for_obj = sol_sym_engine::storage_oracle::read_value_from_storage(
                #val_type_str,
                __recon_slot,
                __recon_storage,
                &mut __recon_kl,
                &#struct_fields_tokens,
            );
            // Merge reconstruction keccak entries into main log
            if let Some(ref mut __kl) = ctx.keccak_log {
                for __e in __recon_kl.entries {
                    __kl.entries.push(__e);
                }
            }
        }
    }
}

/// Recursively generate VarSlotInfo tokens for a struct definition, including nested structs.
fn generate_recursive_struct_fields(ast: &solc_ast_rs::ast::context::ASTContext, struct_def_id: NodeId) -> Vec<TokenStream> {
    let fields_layout = crate::storage_layout::compute_struct_fields_layout(ast, struct_def_id);
    let struct_def = match ast.locate(struct_def_id) {
        Some(ASTNode::StructDefinition(sd)) => sd,
        _ => return vec![],
    };
    fields_layout.iter().map(|(name, ts, s, o, sz)| {
        let inner_sf = if ts.starts_with("struct ") {
            // Find the member's VariableDeclaration to resolve its inner struct def
            let inner_id = struct_def.members.iter().find_map(|&mid| {
                if let Some(ASTNode::VariableDeclaration(v)) = ast.locate(mid) {
                    if v.name == *name {
                        crate::storage_layout::resolve_struct_def_id(ast, mid)
                    } else {
                        None
                    }
                } else {
                    None
                }
            });
            if let Some(inner_struct_id) = inner_id {
                let inner_items = generate_recursive_struct_fields(ast, inner_struct_id);
                quote! { vec![#(#inner_items),*] }
            } else {
                quote! { vec![] }
            }
        } else {
            quote! { vec![] }
        };
        quote! {
            sol_sym_engine::storage_oracle::VarSlotInfo {
                var_name: #name,
                type_string: #ts.into(),
                base_slot: U256::from(#s),
                offset: #o,
                size_bytes: #sz,
                struct_fields: #inner_sf,
            }
        }
    }).collect()
}

/// Generate struct_fields tokens for a mapping value type (e.g., "struct Checkpoints.Trace208").
/// Looks up the struct definition and computes its storage layout.
fn generate_struct_fields_for_mapping_value_type(ctx: &mut CodegenCtx, type_string: &str) -> TokenStream {
    if !type_string.starts_with("struct ") {
        return quote! { vec![] };
    }

    // Find the struct definition by looking at state vars with this type_string
    // in the storage_layout and resolving their struct fields.
    // Also check inline struct type_strings from compute_struct_fields_layout.
    if let Some(ref layout) = ctx.storage_layout {
        for slot in layout.iter() {
            if slot.type_string == type_string {
                if let Some(struct_def_id) = crate::storage_layout::resolve_struct_def_id(ctx.ast, slot.var_id) {
                    let sf_items = generate_recursive_struct_fields(ctx.ast, struct_def_id);
                    return quote! { vec![#(#sf_items),*] };
                }
            }
        }
    }

    // Fallback: scan all AST struct definitions for one that matches the type name
    // The struct name is after "struct " — e.g., "struct Checkpoints.Trace208" → "Trace208"
    let struct_short_name = type_string.strip_prefix("struct ").unwrap_or(type_string);
    let struct_name = struct_short_name.rsplit('.').next().unwrap_or(struct_short_name);

    // Search for struct definition by name
    for (&id, node) in ctx.ast.iter() {
        if let ASTNode::StructDefinition(sd) = node {
            if sd.name == struct_name {
                let sf_items = generate_recursive_struct_fields(ctx.ast, id);
                return quote! { vec![#(#sf_items),*] };
            }
        }
    }

    quote! { vec![] }
}

/// Generate materialize prologue and reconcile epilogue tokens.
/// These serialize state var Values into ctx.storage flat slot map before the call,
/// and deserialize back after the call.
fn generate_materialize_reconcile_wrap(ctx: &CodegenCtx) -> (TokenStream, TokenStream) {
    let layout = match &ctx.storage_layout {
        Some(l) => l,
        None => return (quote! {}, quote! {}),
    };

    // Build VarSlotInfo list and field references
    let mut var_infos = Vec::new();
    let mut field_refs = Vec::new();
    let mut field_refs_mut = Vec::new();

    for slot in layout.iter() {
        let var_name_str = &slot.var_name;
        let type_str = &slot.type_string;
        let slot_val = slot.slot;
        let offset_val = slot.offset;
        let size_val = slot.size_bytes;

        // Generate struct_fields for struct-typed state vars
        let struct_fields_tokens = if type_str.starts_with("struct ") {
            if let Some(struct_def_id) = crate::storage_layout::resolve_struct_def_id(ctx.ast, slot.var_id) {
                let sf_items = generate_recursive_struct_fields(ctx.ast, struct_def_id);
                quote! { vec![#(#sf_items),*] }
            } else {
                quote! { vec![] }
            }
        } else {
            quote! { vec![] }
        };

        var_infos.push(quote! {
            sol_sym_engine::storage_oracle::VarSlotInfo {
                var_name: #var_name_str,
                type_string: #type_str.into(),
                base_slot: U256::from(#slot_val),
                offset: #offset_val,
                size_bytes: #size_val,
                struct_fields: #struct_fields_tokens,
            }
        });

        let field_name_resolved = if let Some(resolved) = ctx.state_var_field_names.get(&slot.var_id) {
            resolved.clone()
        } else {
            names::to_rust_field_name(&slot.var_name)
        };
        let field_ident = format_ident!("{}", field_name_resolved);

        field_refs.push(quote! { (#var_name_str, &self.#field_ident) });
        field_refs_mut.push(quote! { (#var_name_str, &mut self.#field_ident) });
    }

    let prologue = quote! {
        let __materialize_snapshot = {
            let __layout = sol_sym_engine::storage_oracle::ContractStorageLayout {
                vars: vec![#(#var_infos),*],
            };
            let mut __keccak_log = sol_sym_engine::storage_oracle::KeccakLog::new();
            let __fields: Vec<(&str, &Value)> = vec![#(#field_refs),*];
            let __snap = sol_sym_engine::storage_oracle::materialize(
                &__layout,
                &__fields,
                std::rc::Rc::make_mut(&mut ctx.storage).entry(ctx.this).or_default(),
                &mut __keccak_log,
            );
            ctx.keccak_log = Some(__keccak_log);
            __snap
        };
    };

    let epilogue = quote! {
        {
            let __layout = sol_sym_engine::storage_oracle::ContractStorageLayout {
                vars: vec![#(#var_infos),*],
            };
            let __keccak_log = ctx.keccak_log.take().unwrap_or_else(
                || sol_sym_engine::storage_oracle::KeccakLog::new()
            );
            {
                let __storage = std::rc::Rc::make_mut(&mut ctx.storage).entry(ctx.this).or_default();
                let mut __fields_mut: Vec<(&str, &mut Value)> = vec![#(#field_refs_mut),*];
                sol_sym_engine::storage_oracle::reconcile(
                    &__layout,
                    __storage,
                    &__keccak_log,
                    &mut __fields_mut,
                    Some(&__materialize_snapshot),
                );
            }
        }
    };

    (prologue, epilogue)
}

/// Generate expression code without cloning for simple identifiers.
/// For Identifier nodes, returns bare variable access (e.g., `self.field` instead of `self.field.clone()`).
/// For all other expression types, delegates to `codegen_expr` (they produce owned values anyway).
/// Use this when the result will be used via a method that takes `&self` (like `get_field`, `to_u256`).
pub fn codegen_expr_borrow(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let node = match ctx.ast.locate(node_id) {
        Some(n) => n.clone(),
        None => return quote! { Value::Default },
    };
    match &node {
        ASTNode::Identifier(ident) => codegen_identifier_borrow(ctx, ident),
        // For MemberAccess, the result of get_field is already owned — no need for borrow variant
        _ => codegen_expr(ctx, node_id),
    }
}

/// Generate Rust expression code for any expression node.
pub fn codegen_expr(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let node = match ctx.ast.locate(node_id) {
        Some(n) => n.clone(),
        None => return quote! { Value::Default },
    };

    match &node {
        ASTNode::Literal(lit) => codegen_literal(ctx, lit),
        ASTNode::Identifier(ident) => codegen_identifier(ctx, ident),
        ASTNode::BinaryOperation(op) => codegen_binary_op(ctx, op),
        ASTNode::UnaryOperation(op) => codegen_unary_op(ctx, op, node_id),
        ASTNode::Assignment(asgn) => codegen_assignment(ctx, asgn),
        ASTNode::Conditional(cond) => codegen_conditional(ctx, cond),
        ASTNode::FunctionCall(call) => codegen_function_call(ctx, call),
        ASTNode::FunctionCallOptions(opts) => codegen_function_call_options(ctx, opts),
        ASTNode::MemberAccess(ma) => codegen_member_access(ctx, ma),
        ASTNode::IndexAccess(ia) => codegen_index_access(ctx, ia),
        ASTNode::IndexRangeAccess(ira) => codegen_index_range_access(ctx, ira),
        ASTNode::TupleExpression(te) => codegen_tuple(ctx, te),
        ASTNode::NewExpression(ne) => codegen_new_expression(ctx, ne),
        ASTNode::ElementaryTypeNameExpression(etne) => codegen_elementary_type_expr(ctx, etne),
        _ => quote! { Value::Default },
    }
}

/// Normalize a Solidity number literal string to a plain decimal string.
/// Handles: scientific notation (1e18, 2e6), underscores (1_000_000), and combinations.
fn normalize_number_literal(s: &str) -> String {
    // Strip underscores first (Solidity allows 1_000_000)
    let s = s.replace('_', "");

    // Handle scientific notation (e.g., "1e18", "5e6", "25e17")
    if let Some(pos) = s.find(|c: char| c == 'e' || c == 'E') {
        let (base, exp_str) = s.split_at(pos);
        let exp_str = &exp_str[1..]; // skip the 'e'
        if let Ok(exp) = exp_str.parse::<u32>() {
            // Handle base with decimal point (e.g., "1.5e18", "3.14e2", "1.5e1")
            if let Some(dot_pos) = base.find('.') {
                let int_part = &base[..dot_pos];
                let frac_part = &base[dot_pos + 1..];
                let frac_len = frac_part.len() as u32;
                if exp >= frac_len {
                    // Shift decimal right past all frac digits: "1.5e18" → "15" + "0"*(18-1)
                    let mut result = format!("{}{}", int_part, frac_part);
                    for _ in 0..(exp - frac_len) {
                        result.push('0');
                    }
                    return result;
                } else {
                    // Exponent smaller than frac digits: "3.14e2" → "314", "1.5e1" → "15"
                    // Move decimal point right by `exp` positions within frac_part
                    let exp_usize = exp as usize;
                    let result = format!("{}{}.{}", int_part, &frac_part[..exp_usize], &frac_part[exp_usize..]);
                    // If result still has decimal point with trailing zeros only, it's an integer
                    // But Solidity number literals in constant expressions are always integers,
                    // so the remaining fractional part must be zero (compiler enforces this).
                    // Strip the decimal if the fractional remainder is all zeros.
                    if let Some(dot) = result.find('.') {
                        let frac_remainder = &result[dot + 1..];
                        if frac_remainder.chars().all(|c| c == '0') {
                            return result[..dot].to_string();
                        }
                    }
                    return result;
                }
            } else {
                // Simple: "1e18" → "1" + "0"*18
                let mut result = base.to_string();
                for _ in 0..exp {
                    result.push('0');
                }
                return result;
            }
        }
    }

    s
}

fn codegen_literal(_ctx: &mut CodegenCtx, lit: &Literal) -> TokenStream {
    let type_info = type_mapping::sol_type_to_rust(&lit.expr.type_string);

    match lit.kind {
        LiteralKind::Number => {
            let val_str = lit.value.as_deref().unwrap_or("0");

            // Apply subdenomination multiplier (e.g., 365 days → 31536000)
            let val_str = apply_subdenomination_str(val_str, lit.subdenomination);

            codegen_number_literal(&type_info, &val_str)
        }
        LiteralKind::Bool => {
            let val = lit.value.as_deref() == Some("true");
            quote! { Value::Bool(#val) }
        }
        LiteralKind::String | LiteralKind::UnicodeString => {
            let val = lit.value.as_deref().unwrap_or("");
            quote! { Value::String(#val.to_string()) }
        }
        LiteralKind::HexString => {
            // hex_value is already the decoded hex digits (e.g. "deadbeef")
            // Convert hex chars to bytes at codegen time
            let hex = lit.hex_value.as_str();
            let bytes: Vec<u8> = (0..hex.len())
                .step_by(2)
                .filter_map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
                .collect();
            let byte_literals: Vec<proc_macro2::TokenStream> = bytes.iter().map(|b| {
                quote! { #b }
            }).collect();
            quote! { Value::Bytes(vec![#(#byte_literals),*]) }
        }
    }
}

/// Helper to parse a hex string to bytes at codegen time.
fn hex_to_bytes(hex: &str, byte_count: usize) -> Vec<u8> {
    let padded = format!("{:0>width$}", hex, width = byte_count * 2);
    (0..byte_count * 2)
        .step_by(2)
        .filter_map(|i| u8::from_str_radix(&padded[i..i + 2], 16).ok())
        .collect()
}

/// Generate codegen tokens for a byte slice literal.
fn byte_array_tokens(bytes: &[u8]) -> Vec<proc_macro2::TokenStream> {
    bytes.iter().map(|b| { let b = *b; quote! { #b } }).collect()
}

/// Generate code for a number literal, dispatching on the resolved TypeKind.
fn codegen_number_literal(type_info: &type_mapping::TypeInfo, val_str: &str) -> TokenStream {
    let is_hex = val_str.starts_with("0x") || val_str.starts_with("0X");
    let hex_digits = if is_hex {
        val_str.trim_start_matches("0x").trim_start_matches("0X")
    } else {
        ""
    };

    match &type_info.kind {
        type_mapping::TypeKind::Address => {
            if is_hex {
                let bytes = hex_to_bytes(hex_digits, 20);
                let lits = byte_array_tokens(&bytes);
                quote! { Value::Address(alloy_primitives::Address::new([#(#lits),*])) }
            } else {
                // Decimal address literal (rare but valid)
                let val = normalize_number_literal(val_str);
                let val_ref = val.as_str();
                quote! {
                    Value::Address(alloy_primitives::Address::from_word(
                        alloy_primitives::B256::from(U256::from_str_radix(#val_ref, 10).unwrap_or(U256::ZERO))
                    ))
                }
            }
        }
        type_mapping::TypeKind::FixedBytes(size) => {
            let s = *size as usize;
            if is_hex {
                let bytes = hex_to_bytes(hex_digits, s);
                let lits = byte_array_tokens(&bytes);
                quote! { Value::fixed_bytes(#s as u8, &[#(#lits),*]) }
            } else {
                let val = normalize_number_literal(val_str);
                let val_ref = val.as_str();
                let s_u8 = *size;
                quote! {
                    {
                        let __n = U256::from_str_radix(#val_ref, 10).unwrap_or(U256::ZERO);
                        let __b = __n.to_be_bytes::<32>();
                        Value::fixed_bytes(#s_u8, &__b[..#s])
                    }
                }
            }
        }
        type_mapping::TypeKind::Int => {
            let bits = type_info.bits;
            if is_hex {
                let hex = hex_digits;
                quote! { Value::int(#bits, I256::from_raw(U256::from_str_radix(#hex, 16).unwrap())) }
            } else {
                let val = normalize_number_literal(val_str);
                let val_ref = val.as_str();
                quote! { Value::parse_int(#bits, #val_ref) }
            }
        }
        _ => {
            // Uint, Bool (numeric 0/1), or any other type — default to uint
            let bits = type_info.bits;
            if is_hex {
                let hex = hex_digits;
                quote! { Value::uint(#bits, U256::from_str_radix(#hex, 16).unwrap()) }
            } else {
                let val = normalize_number_literal(val_str);
                let val_ref = val.as_str();
                quote! { Value::parse_uint(#bits, #val_ref) }
            }
        }
    }
}

/// Apply subdenomination multiplier to a literal value string.
/// e.g., "365" with Days → "31536000"
fn apply_subdenomination_str(val: &str, sub: Option<Subdenomination>) -> String {
    let multiplier: u64 = match sub {
        None => return val.to_string(),
        Some(Subdenomination::Ether(EtherUnit::Wei)) => 1,
        Some(Subdenomination::Ether(EtherUnit::GWei)) => 1_000_000_000,
        Some(Subdenomination::Ether(EtherUnit::Szabo)) => 1_000_000_000_000,
        Some(Subdenomination::Ether(EtherUnit::Finney)) => 1_000_000_000_000_000,
        Some(Subdenomination::Ether(EtherUnit::Ether)) => 1_000_000_000_000_000_000,
        Some(Subdenomination::Time(TimeUnit::Seconds)) => 1,
        Some(Subdenomination::Time(TimeUnit::Minutes)) => 60,
        Some(Subdenomination::Time(TimeUnit::Hours)) => 3600,
        Some(Subdenomination::Time(TimeUnit::Days)) => 86400,
        Some(Subdenomination::Time(TimeUnit::Weeks)) => 604800,
        Some(Subdenomination::Time(TimeUnit::Years)) => 31536000,
    };
    if multiplier == 1 {
        return val.to_string();
    }
    // Normalize first (handle 1e18, underscores, etc.), then multiply
    let normalized = normalize_number_literal(val);
    if let Ok(n) = normalized.parse::<u128>() {
        (n * multiplier as u128).to_string()
    } else {
        normalized
    }
}

/// Generate `args[0].clone(), args[1].clone(), ...` for function pointer closures.
/// Counts the actual parameters of the referenced function definition.
fn gen_fn_ptr_args(ctx: &CodegenCtx, fd: &FunctionDefinition) -> Vec<TokenStream> {
    let param_count = if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(fd.parameters) {
        pl.parameters.len()
    } else {
        0
    };
    (0..param_count)
        .map(|i| {
            let idx = syn::Index::from(i);
            quote! { args[#idx].clone() }
        })
        .collect()
}

/// Generate a scope-aware identifier access.
fn codegen_identifier(ctx: &mut CodegenCtx, ident: &Identifier) -> TokenStream {
    let name = &ident.name;

    // Special builtins
    match name.as_str() {
        "msg" | "block" | "tx" | "abi" | "type" => {
            let ident_name = format_ident!("{}", names::to_rust_ident(name));
            return quote! { #ident_name };
        }
        "this" => {
            return quote! { Value::Address(ctx.this) };
        }
        "super" => {
            // super is only used as a member access base (super.foo()),
            // handled in codegen_method_on_member. Return a placeholder.
            return quote! { Value::Default };
        }
        _ => {}
    }

    let ref_id = ident.referenced_declaration;

    if ref_id == -1 {
        // Builtin reference
        let ident_name = format_ident!("{}", names::to_rust_ident(name));
        return quote! { #ident_name };
    }

    // Check if it resolves to an EnumValue
    if let Some(ASTNode::EnumValue(ev)) = ctx.ast.locate(ref_id) {
        // Find the parent EnumDefinition to get the module name
        let ev_name = &ev.name;
        // Walk up: the parent of an EnumValue is an EnumDefinition
        if let Some(parent_id) = ctx.ast.locate(ref_id).and_then(|n| n.parent_id()) {
            if let Some(ASTNode::EnumDefinition(ed)) = ctx.ast.locate(parent_id) {
                let mod_name = format_ident!("{}", names::to_rust_ident(&ed.name));
                let const_name = format_ident!("{}", ev_name);
                // Check if the enum is inside a library (wrapping module) in a different contract
                if let Some(contract_parent) = ctx.ast.locate(parent_id).and_then(|n| n.parent_id()) {
                    if let Some(ASTNode::ContractDefinition(cd)) = ctx.ast.locate(contract_parent) {
                        if ctx.current_contract_id != Some(contract_parent)
                            && cd.kind == solc_ast_rs::ContractKind::Library
                        {
                            let contract_mod = format_ident!("{}", names::to_rust_ident(&cd.name));
                            return quote! { Value::Enum(#contract_mod::#mod_name::#const_name) };
                        }
                    }
                }
                return quote! { Value::Enum(#mod_name::#const_name) };
            }
        }
        // Fallback
        let const_name = format_ident!("{}", ev_name);
        return quote! { Value::Enum(#const_name) };
    }

    // Check if it resolves to an EnumDefinition (used in type contexts)
    if let Some(ASTNode::EnumDefinition(ed)) = ctx.ast.locate(ref_id) {
        let mod_name = format_ident!("{}", names::to_rust_ident(&ed.name));
        return quote! { #mod_name };
    }

    // Check if it resolves to a ContractDefinition (for external calls / library references)
    if let Some(ASTNode::ContractDefinition(_cd)) = ctx.ast.locate(ref_id) {
        // If the type_string indicates this should be used as a type-level reference
        // (e.g., `address(LibraryName)` or `type(ContractName).creationCode`),
        // return a deterministic address value derived from the contract's node ID.
        if ident.expr.type_string.starts_with("type(library ") || ident.expr.type_string.starts_with("type(contract ") {
            // Use nodeId to generate a deterministic address
            let addr_hex = format!("{:0>40x}", ref_id as u64);
            return quote! { Value::address(alloy_primitives::address!(#addr_hex)) };
        }
        let ident_name = format_ident!("{}", names::to_rust_ident(name));
        return quote! { #ident_name };
    }

    // Check if it resolves to a FunctionDefinition (function reference, e.g., library internal call)
    if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(ref_id) {
        // Check if this is a function pointer used as a value (e.g., passed as argument).
        // If the type_string starts with "function ", wrap it in Value::function().
        if ident.expr.type_string.starts_with("function ") {
            if fd.scope > 0 {
                if let Some(ASTNode::ContractDefinition(parent_cd)) = ctx.ast.locate(fd.scope) {
                    let is_same_contract = ctx.current_contract_id == Some(parent_cd.base.id);
                    if !is_same_contract && parent_cd.kind == solc_ast_rs::ContractKind::Library {
                        let lib_mod = format_ident!("{}", names::to_rust_struct_name(&parent_cd.name));
                        let fn_ident = format_ident!("{}", ctx.resolve_fn_name(ref_id, &fd.name));
                        let fn_args = gen_fn_ptr_args(ctx, &fd);
                        return quote! { Value::function(|ctx, args| #lib_mod::#fn_ident(ctx, #(#fn_args),*)) };
                    }
                }
            }
            // Same contract or base
            let fn_ident = format_ident!("{}", ctx.resolve_fn_name(ref_id, &fd.name));
            let fn_args = gen_fn_ptr_args(ctx, &fd);
            if ctx.in_library {
                // In a library, functions are static — no self to capture.
                return quote! { Value::function(|ctx, args| #fn_ident(ctx, #(#fn_args),*)) };
            }
            // Non-library: clone self into closure.
            return quote! { Value::function({
                let __self_mutex = std::sync::Arc::new(std::sync::Mutex::new(self.clone()));
                move |ctx, args| {
                    let mut __s = __self_mutex.lock().unwrap();
                    __s.#fn_ident(ctx, #(#fn_args),*)
                }
            }) };
        }
        let fn_name = format_ident!("{}", names::to_rust_fn_name(&fd.name));
        // Check if this function lives in a different library
        if fd.scope > 0 {
            if let Some(ASTNode::ContractDefinition(parent_cd)) = ctx.ast.locate(fd.scope) {
                let is_same_contract = ctx.current_contract_id == Some(parent_cd.base.id);
                if !is_same_contract && parent_cd.kind == solc_ast_rs::ContractKind::Library {
                    let lib_mod = format_ident!("{}", names::to_rust_struct_name(&parent_cd.name));
                    return quote! { #lib_mod::#fn_name };
                }
            }
        }
        // Same library/contract — just return the function name (will be called in codegen_function_call)
        return quote! { #fn_name };
    }

    // Check if it resolves to a constant VariableDeclaration (library constant, contract constant, or file-level constant)
    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(ref_id) {
        if var.constant {
            let const_name = format_ident!("{}", &var.name);

            if var.state_variable {
                // State-variable constant (inside a contract/library)
                if var.scope > 0 {
                    if let Some(ASTNode::ContractDefinition(parent_cd)) = ctx.ast.locate(var.scope) {
                        let is_same_contract = ctx.current_contract_id == Some(parent_cd.base.id);
                        if !is_same_contract {
                            let mod_name = format_ident!("{}", names::to_rust_struct_name(&parent_cd.name));
                            return quote! { #mod_name::#const_name() };
                        }
                    }
                }
                // Same contract constant — call the constant function
                if ctx.in_library {
                    return quote! { #const_name() };
                } else {
                    return quote! { Self::#const_name() };
                }
            } else {
                // File-level constant (scope is a SourceUnit, not a contract)
                // Generate as a direct function call
                return quote! { #const_name() };
            }
        }
    }

    // Check if this is a storage ref (any kind) — redirect to storage location
    if let Some(storage_path) = ctx.get_storage_ref(ref_id) {
        return storage_path.read_tokens();
    }

    // Check if this identifier has been renamed (modifier parameter disambiguation)
    if let Some(renamed) = ctx.modifier_var_renames.get(&ref_id) {
        let renamed_ident = format_ident!("{}", renamed);
        return quote! { #renamed_ident.clone() };
    }

    // Scope-aware variable access
    let rust_name = format_ident!("{}", names::to_rust_ident(name));

    if ctx.is_state_var(ref_id) {
        // State variable — access via self (use mangled name if applicable)
        let field_name = format_ident!("{}", ctx.resolve_state_var_field_name(ref_id, name));
        if ctx.in_library {
            quote! { #field_name.clone() }
        } else {
            quote! { self.#field_name.clone() }
        }
    } else {
        // Local variable or parameter
        quote! { #rust_name.clone() }
    }
}

/// Like codegen_identifier but without `.clone()` — for use when the result is borrowed.
fn codegen_identifier_borrow(ctx: &mut CodegenCtx, ident: &Identifier) -> TokenStream {
    let name = &ident.name;
    let ref_id = ident.referenced_declaration;

    // For constants, functions, storage refs — delegate to full codegen (they don't emit .clone())
    if ref_id > 0 {
        if let Some(ASTNode::FunctionDefinition(_)) = ctx.ast.locate(ref_id) {
            return codegen_identifier(ctx, ident);
        }
        if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(ref_id) {
            if var.constant {
                return codegen_identifier(ctx, ident);
            }
        }
    }

    if let Some(storage_path) = ctx.get_storage_ref(ref_id) {
        return storage_path.read_tokens(); // storage refs are already special
    }

    if let Some(renamed) = ctx.modifier_var_renames.get(&ref_id) {
        let renamed_ident = format_ident!("{}", renamed);
        return quote! { #renamed_ident }; // no .clone()
    }

    let rust_name = format_ident!("{}", names::to_rust_ident(name));

    if ctx.is_state_var(ref_id) {
        let field_name = format_ident!("{}", ctx.resolve_state_var_field_name(ref_id, name));
        if ctx.in_library {
            quote! { #field_name } // no .clone()
        } else {
            quote! { self.#field_name } // no .clone()
        }
    } else {
        quote! { #rust_name } // no .clone()
    }
}

/// Generate an assignment to an LHS expression node.
/// Returns a TokenStream that performs the full assignment and evaluates to the new value.
pub fn codegen_assign_to(ctx: &mut CodegenCtx, lhs_id: NodeId, rhs: TokenStream) -> TokenStream {
    codegen_assign_to_inner(ctx, lhs_id, rhs, false)
}

/// Statement variant: generates assignment without returning the assigned value.
/// Avoids unnecessary .clone() calls for performance.
pub fn codegen_assign_to_stmt(ctx: &mut CodegenCtx, lhs_id: NodeId, rhs: TokenStream) -> TokenStream {
    codegen_assign_to_inner(ctx, lhs_id, rhs, true)
}

fn codegen_assign_to_inner(ctx: &mut CodegenCtx, lhs_id: NodeId, rhs: TokenStream, stmt: bool) -> TokenStream {
    let node = match ctx.ast.locate(lhs_id) {
        Some(n) => n.clone(),
        None => return quote! { { #rhs } },
    };

    match &node {
        ASTNode::Identifier(ident) => {
            let ref_id = ident.referenced_declaration;

            // Storage ref — write through to storage location
            if let Some(storage_path) = ctx.get_storage_ref(ref_id) {
                let write = storage_path.write_tokens(rhs);
                if stmt {
                    return quote! { #write };
                }
                let read = storage_path.read_tokens();
                return quote! { { #write; #read } };
            }

            let rust_name = format_ident!("{}", names::to_rust_ident(&ident.name));

            if ctx.is_state_var(ref_id) {
                let field_name = format_ident!("{}", ctx.resolve_state_var_field_name(ref_id, &ident.name));
                if stmt {
                    quote! { self.#field_name = #rhs }
                } else {
                    quote! { { self.#field_name = #rhs; self.#field_name.clone() } }
                }
            } else if ctx.is_storage_param(ref_id) {
                if stmt {
                    quote! { *#rust_name = #rhs }
                } else {
                    quote! { { *#rust_name = #rhs; #rust_name.clone() } }
                }
            } else if ctx.is_storage_pointer_var(ref_id) {
                // Storage pointer var: assign locally then write back to original storage location
                let writeback = if let Some(&init_expr_id) = ctx.storage_pointer_init_exprs.get(&ref_id) {
                    generate_writeback(ctx, init_expr_id, quote! { #rust_name.clone() })
                        .map(|wb| quote! { #wb; })
                        .unwrap_or_else(TokenStream::new)
                } else {
                    TokenStream::new()
                };
                if stmt {
                    quote! { { #rust_name = #rhs; #writeback } }
                } else {
                    quote! { { #rust_name = #rhs; #writeback #rust_name.clone() } }
                }
            } else {
                if stmt {
                    quote! { #rust_name = #rhs }
                } else {
                    quote! { { #rust_name = #rhs; #rust_name.clone() } }
                }
            }
        }

        ASTNode::MemberAccess(ma) => {
            // LHS is `obj.field` — struct field mutation
            let member = &ma.member_name;
            codegen_member_assign(ctx, ma.expression, member, rhs, stmt)
        }

        ASTNode::IndexAccess(ia) => {
            // LHS is `base[index]` — mapping or array set
            codegen_index_assign(ctx, ia, rhs, stmt)
        }

        ASTNode::TupleExpression(te) => {
            // Tuple destructuring on the LHS: (a, b) = rhs
            let temp = ctx.fresh_temp("tup");
            let mut assigns = Vec::new();
            for (i, comp) in te.components.iter().enumerate() {
                if let Some(comp_id) = comp {
                    let comp_rhs = quote! { #temp.tuple_get(#i) };
                    assigns.push(codegen_assign_to_stmt(ctx, *comp_id, comp_rhs));
                }
            }
            quote! {
                {
                    let #temp = #rhs;
                    #(#assigns;)*
                    Value::Default
                }
            }
        }

        _ => {
            // Fallback — just do a simple assignment to the expression
            let lhs = codegen_expr(ctx, lhs_id);
            quote! { { let _ = #lhs; #rhs } }
        }
    }
}

/// Generate an assignment to a struct field through member access.
/// `obj_id` is the expression for the object, `field` is the field name.
fn codegen_member_assign(ctx: &mut CodegenCtx, obj_id: NodeId, field: &str, rhs: TokenStream, stmt: bool) -> TokenStream {
    let obj_node = ctx.ast.locate(obj_id).cloned();
    // In statement context, we don't need to return the assigned value
    let val_return = if stmt { quote! {} } else { quote! { __val } };

    match obj_node.as_ref() {
        Some(ASTNode::Identifier(ident)) => {
            let ref_id = ident.referenced_declaration;

            // Storage ref — set field on the storage location directly
            if let Some(storage_path) = ctx.get_storage_ref(ref_id) {
                let member = field;
                let set_field = storage_path.set_field_tokens(member, quote! { __val.clone() });
                return quote! {
                    {
                        let __val = #rhs;
                        #set_field;
                        #val_return
                    }
                };
            }

            // Storage pointer variable: field write
            // Runtime dispatch: if the pointer holds a Value::Struct (from mapping),
            // use set_field; if it holds a Value::Uint (slot from assembly), use sstore.
            if ctx.is_storage_pointer_var(ref_id) {
                // Generate write-back to the original storage location for the Struct arm.
                // When a storage pointer var was initialized from e.g. mapping[k1][k2],
                // after modifying fields we must write the value back through the original expression.
                let struct_writeback = if let Some(&init_expr_id) = ctx.storage_pointer_init_exprs.get(&ref_id) {
                    let var_name_wb = format_ident!("{}", names::to_rust_ident(&ident.name));
                    generate_writeback(ctx, init_expr_id, quote! { #var_name_wb.clone() })
                        .map(|wb| quote! { #wb; })
                        .unwrap_or_else(TokenStream::new)
                } else {
                    TokenStream::new()
                };

                if let Some((slot_off, byte_off, size)) = compute_storage_pointer_field_offset(ctx, ref_id, field) {
                    let var_name = format_ident!("{}", names::to_rust_ident(&ident.name));
                    let field_offset_u64 = slot_off;
                    let member = field;
                    if byte_off == 0 && size == 32 {
                        return quote! {
                            {
                                let __val = #rhs;
                                match &#var_name {
                                    Value::Struct(_) | Value::Default => {
                                        #var_name.set_field(#member, __val.clone());
                                        #struct_writeback
                                    }
                                    _ => {
                                        let __slot = #var_name.to_u256() + U256::from(#field_offset_u64);
                                        ctx.sstore(__slot, __val.to_u256())?;
                                    }
                                }
                                #val_return
                            }
                        };
                    } else {
                        // Packed field: read-modify-write for slot mode, set_field for struct mode
                        let bit_offset = byte_off * 8;
                        let bit_size = size * 8;
                        return quote! {
                            {
                                let __val = #rhs;
                                match &#var_name {
                                    Value::Struct(_) | Value::Default => {
                                        #var_name.set_field(#member, __val.clone());
                                        #struct_writeback
                                    }
                                    _ => {
                                        let __slot = #var_name.to_u256() + U256::from(#field_offset_u64);
                                        let __existing = ctx.sload(__slot);
                                        let __mask = if #bit_size >= 256u64 { U256::MAX } else { (U256::from(1u64) << #bit_size as usize) - U256::from(1u64) };
                                        let __cleared = __existing & !((__mask) << #bit_offset as usize);
                                        let __new = __cleared | ((__val.to_u256() & __mask) << #bit_offset as usize);
                                        ctx.sstore(__slot, __new)?;
                                    }
                                }
                                #val_return
                            }
                        };
                    }
                }
                // No slot info but is a storage pointer — use set_field + write-back
                let var_name = format_ident!("{}", names::to_rust_ident(&ident.name));
                let member = field;
                return quote! {
                    {
                        let __val = #rhs;
                        #var_name.set_field(#member, __val.clone());
                        #struct_writeback
                        #val_return
                    }
                };
            }

            if ctx.is_state_var(ref_id) {
                let field_name = format_ident!("{}", ctx.resolve_state_var_field_name(ref_id, &ident.name));
                let member = field;
                quote! {
                    {
                        let __val = #rhs;
                        self.#field_name.set_field(#member, __val.clone());
                        #val_return
                    }
                }
            } else {
                let var_name = format_ident!("{}", names::to_rust_ident(&ident.name));
                let member = field;
                quote! {
                    {
                        let __val = #rhs;
                        #var_name.set_field(#member, __val.clone());
                        #val_return
                    }
                }
            }
        }
        Some(ASTNode::IndexAccess(ia)) => {
            let ia = ia.clone();
            let index = ia.index_expression.map(|idx| codegen_expr(ctx, idx))
                .unwrap_or_else(|| quote! { Value::Default });
            let base_type = get_expr_type_string(ctx, ia.base_expression);
            let member = field;

            if base_type.starts_with("mapping(") {
                let base_read = codegen_expr(ctx, ia.base_expression);
                let base_assign = codegen_base_assign_tokens(ctx, ia.base_expression);
                quote! {
                    {
                        let __val = #rhs;
                        let mut __elem = mapping::value_mapping_get(&#base_read, &#index);
                        __elem.set_field(#member, __val.clone());
                        mapping::value_mapping_set(#base_assign, &#index, __elem);
                        #val_return
                    }
                }
            } else {
                let base_read = codegen_expr(ctx, ia.base_expression);
                let base_assign = codegen_base_assign_tokens(ctx, ia.base_expression);
                quote! {
                    {
                        let __val = #rhs;
                        let __idx = #index;
                        let mut __elem = array::value_array_get(&#base_read, &__idx, &mut ctx.mem)?;
                        __elem.set_field(#member, __val.clone());
                        array::value_array_set(#base_assign, &__idx, __elem, &mut ctx.mem)?;
                        #val_return
                    }
                }
            }
        }
        Some(ASTNode::MemberAccess(inner_ma)) => {
            let inner_field = &inner_ma.member_name;
            let inner_obj_id = inner_ma.expression;

            let outer_read = codegen_expr(ctx, obj_id);
            let member = field;
            let inner_field_str = inner_field.as_str();

            let temp = ctx.fresh_temp("nested");
            // Write-back is always in stmt context (its value is unused)
            let write_back = codegen_member_assign(ctx, inner_obj_id, inner_field_str,
                quote! { #temp }, true);

            quote! {
                {
                    let __val = #rhs;
                    let mut #temp = #outer_read;
                    #temp.set_field(#member, __val.clone());
                    #write_back;
                    #val_return
                }
            }
        }
        Some(ASTNode::FunctionCall(_)) => {
            // Pure function returning storage pointer: field write → ctx.sstore(slot + offset)
            if is_pure_storage_pointer_call(ctx, obj_id) {
                let slot_expr = codegen_expr(ctx, obj_id);
                let (slot_off, byte_off, size) = compute_storage_pointer_return_field_offset(ctx, obj_id, field)
                    .unwrap_or((0, 0, 32));
                let field_offset_u64 = slot_off;

                // Generate write-back to storage ref arguments of the pure function call.
                // The returned storage pointer aliases the storage ref argument's slot,
                // so writing through the pointer must also update the &mut Value parameter.
                // Only for full-slot writes at offset 0 (field aliases the entire storage variable).
                let is_full_base_slot_write = slot_off == 0 && byte_off == 0 && size == 32;
                let storage_ref_writeback = if is_full_base_slot_write {
                    generate_storage_pointer_arg_writeback(ctx, obj_id)
                } else {
                    quote! {}
                };

                if byte_off == 0 && size == 32 {
                    return quote! {
                        {
                            let __val = #rhs;
                            let __slot = #slot_expr.to_u256() + U256::from(#field_offset_u64);
                            ctx.sstore(__slot, __val.to_u256())?;
                            #storage_ref_writeback
                            #val_return
                        }
                    };
                } else {
                    let bit_offset = byte_off * 8;
                    let bit_size = size * 8;
                    return quote! {
                        {
                            let __val = #rhs;
                            let __slot = #slot_expr.to_u256() + U256::from(#field_offset_u64);
                            let __existing = ctx.sload(__slot);
                            let __mask = if #bit_size >= 256u64 { U256::MAX } else { (U256::from(1u64) << #bit_size as usize) - U256::from(1u64) };
                            let __cleared = __existing & !((__mask) << #bit_offset as usize);
                            let __new = __cleared | ((__val.to_u256() & __mask) << #bit_offset as usize);
                            ctx.sstore(__slot, __new)?;
                            #val_return
                        }
                    };
                }
            }
            // Fallback: just evaluate rhs (assignment lost — shouldn't happen for well-typed code)
            quote! {
                {
                    let __val = #rhs;
                    __val
                }
            }
        }
        _ => {
            // Fallback: just evaluate rhs
            quote! {
                {
                    let __val = #rhs;
                    __val
                }
            }
        }
    }
}

/// Generate an assignment to an indexed expression (mapping or array).
/// For nested index accesses (e.g., `approvals[a][b] = v`), generates a read-modify-write chain.
fn codegen_index_assign(ctx: &mut CodegenCtx, ia: &IndexAccess, rhs: TokenStream, stmt: bool) -> TokenStream {
    // Collect the chain of nested IndexAccess nodes from outermost to innermost.
    // For `root[k1][k2][k3] = v`, we get: [(k3, type3), (k2, type2), (k1, type1)] reversed to
    // path = [(root, k1, type1), (_, k2, type2), (_, k3, type3)]
    let mut keys: Vec<(TokenStream, bool)> = Vec::new(); // (key_tokens, is_mapping)
    let mut current_ia = ia.clone();
    #[allow(unused_assignments)]
    let mut root_id = ia.base_expression;

    loop {
        let key = current_ia.index_expression.map(|idx| codegen_expr(ctx, idx))
            .unwrap_or_else(|| quote! { Value::Default });
        let base_type = get_expr_type_string(ctx, current_ia.base_expression);
        let is_mapping = base_type.starts_with("mapping(");
        keys.push((key, is_mapping));

        let base_id = current_ia.base_expression;
        // Check if base is also an IndexAccess (nested)
        if let Some(ASTNode::IndexAccess(inner_ia)) = ctx.ast.locate(base_id) {
            current_ia = inner_ia.clone();
        } else {
            root_id = base_id;
            break;
        }
    }

    // keys is ordered outermost-first: [k3, k2, k1] for root[k1][k2][k3]
    // Reverse to get root→leaf order: [k1, k2, k3]
    keys.reverse();

    // Check if root is a MemberAccess on a storage ref (e.g., `$.balances`).
    // If so, we need read-modify-writeback: read the field from the storage path,
    // mutate the field (mapping/array set), write it back.
    let storage_field_info = detect_storage_member_root(ctx, root_id);

    // Check if root is a direct storage ref identifier (e.g., `storageRef[key] = val`
    // where `storageRef` aliases `stateVar[parentKey]`).
    // This handles: `mapping(...) storage local = stateVar[key]; local[idx] = val;`
    let storage_ref_root: Option<crate::storage_ref::StoragePath> = if storage_field_info.is_none() {
        if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(root_id) {
            ctx.get_storage_ref(ident.referenced_declaration).cloned()
        } else {
            None
        }
    } else {
        None
    };

    if keys.len() == 1 {
        let (ref key, is_mapping) = keys[0];

        if let Some((ref storage_path, ref field_name)) = storage_field_info {
            // Root is `storageRef.field` — need read-modify-writeback
            let read_field = {
                let read_base = storage_path.read_tokens();
                quote! { (#read_base).get_field(#field_name) }
            };
            let write_back = storage_path.set_field_tokens(field_name, quote! { __field_val });
            let mutate = if is_mapping {
                quote! { mapping::value_mapping_set(&mut __field_val, &#key, __val.clone()); }
            } else {
                quote! { array::value_array_set(&mut __field_val, &#key, __val.clone(), &mut ctx.mem)?; }
            };
            let val_return = if stmt { quote! {} } else { quote! { __val } };
            return quote! {
                {
                    let __val = #rhs;
                    let mut __field_val = #read_field;
                    #mutate
                    #write_back;
                    #val_return
                }
            };
        }

        // Check if root is MemberAccess on an IndexAccess (e.g., `mapping[k].field[k2] = val`)
        // Need read-modify-write: read mapping entry, get field, mutate sub-mapping, set field back, write entry back
        if let Some(ASTNode::MemberAccess(ma)) = ctx.ast.locate(root_id) {
            if let Some(ASTNode::IndexAccess(inner_ia)) = ctx.ast.locate(ma.expression) {
                let inner_base_type = get_expr_type_string(ctx, inner_ia.base_expression);
                if inner_base_type.starts_with("mapping(") {
                    let inner_key = inner_ia.index_expression.map(|idx| codegen_expr(ctx, idx))
                        .unwrap_or_else(|| quote! { Value::Default });
                    let inner_base = codegen_expr(ctx, inner_ia.base_expression);
                    let inner_base_assign = codegen_base_assign_tokens(ctx, inner_ia.base_expression);
                    let member = &ma.member_name;
                    let val_return = if stmt { quote! {} } else { quote! { __val } };
                    let mutate = if is_mapping {
                        quote! { mapping::value_mapping_set(&mut __sub_field, &#key, __val.clone()); }
                    } else {
                        quote! { array::value_array_set(&mut __sub_field, &#key, __val.clone(), &mut ctx.mem)?; }
                    };
                    return quote! {
                        {
                            let __val = #rhs;
                            let mut __elem = mapping::value_mapping_get(&#inner_base, &#inner_key);
                            let mut __sub_field = __elem.get_field(#member);
                            #mutate
                            __elem.set_field(#member, __sub_field);
                            mapping::value_mapping_set(#inner_base_assign, &#inner_key, __elem);
                            #val_return
                        }
                    };
                }
            }
        }

        // Storage ref root — read-modify-writeback through StoragePath
        // e.g., `mapping(...) storage local = stateVar[k]; local[idx] = val;`
        // reads from the aliased location, modifies, writes back.
        if let Some(ref storage_path) = storage_ref_root {
            let read = storage_path.read_tokens();
            let write_back = storage_path.write_tokens(quote! { __storage_local });
            let mutate = if is_mapping {
                quote! { mapping::value_mapping_set(&mut __storage_local, &#key, __val.clone()); }
            } else {
                quote! { array::value_array_set(&mut __storage_local, &#key, __val.clone(), &mut ctx.mem)?; }
            };
            let val_return = if stmt { quote! {} } else { quote! { __val } };
            return quote! {
                {
                    let __val = #rhs;
                    let mut __storage_local = #read;
                    #mutate
                    #write_back;
                    #val_return
                }
            };
        }

        // Standard case — direct set
        let base_tokens = codegen_base_assign_tokens(ctx, root_id);
        let val_return = if stmt { quote! {} } else { quote! { __val } };
        if is_mapping {
            quote! {
                {
                    let __val = #rhs;
                    mapping::value_mapping_set(#base_tokens, &#key, __val.clone());
                    #val_return
                }
            }
        } else {
            quote! {
                {
                    let __val = #rhs;
                    array::value_array_set(#base_tokens, &#key, __val.clone(), &mut ctx.mem)?;
                    #val_return
                }
            }
        }
    } else {
        // Nested case — read-modify-write chain
        // For `root[k1][k2] = v`:
        //   let __k0 = k1; let __k1 = k2;
        //   let mut __t0 = mapping_get(&root, &__k0);       // read level 0
        //   let __val = v;
        //   mapping_set(&mut __t0, &__k1, __val.clone());   // write to level 1
        //   mapping_set(&mut root, &__k0, __t0);            // write back level 0
        let n = keys.len();
        let mut stmts = Vec::new();

        // Bind all keys to temps to avoid double-evaluation
        let key_temps: Vec<proc_macro2::Ident> = (0..n).map(|i| ctx.fresh_temp(&format!("k{i}"))).collect();
        for (i, (ref key, _)) in keys.iter().enumerate() {
            let kt = &key_temps[i];
            stmts.push(quote! { let #kt = #key; });
        }

        // Read chain: read from root through all intermediate levels (except last)
        let temps: Vec<proc_macro2::Ident> = (0..n-1).map(|i| ctx.fresh_temp(&format!("t{i}"))).collect();

        // First read: from root (or from __root_field if root is a storage member)
        let kt0 = &key_temps[0];
        let t0 = &temps[0];
        if let Some((ref storage_path, ref field_name)) = storage_field_info {
            // Read the field from storage into a mutable temp for the write-back chain
            let read_base = storage_path.read_tokens();
            stmts.push(quote! { let mut __root_field = (#read_base).get_field(#field_name); });
            if keys[0].1 {
                stmts.push(quote! { let mut #t0 = mapping::value_mapping_get(&__root_field, &#kt0); });
            } else {
                stmts.push(quote! { let mut #t0 = array::value_array_get(&__root_field, &#kt0, &mut ctx.mem)?; });
            }
        } else if let Some(ref storage_path) = storage_ref_root {
            // Root is a storage ref (e.g., `storageRefLocal[k1][k2] = v`)
            let read = storage_path.read_tokens();
            stmts.push(quote! { let mut __storage_local = #read; });
            if keys[0].1 {
                stmts.push(quote! { let mut #t0 = mapping::value_mapping_get(&__storage_local, &#kt0); });
            } else {
                stmts.push(quote! { let mut #t0 = array::value_array_get(&__storage_local, &#kt0, &mut ctx.mem)?; });
            }
        } else {
            let root_read = codegen_expr(ctx, root_id);
            if keys[0].1 {
                stmts.push(quote! { let mut #t0 = mapping::value_mapping_get(&#root_read, &#kt0); });
            } else {
                stmts.push(quote! { let mut #t0 = array::value_array_get(&#root_read, &#kt0, &mut ctx.mem)?; });
            }
        }

        // Intermediate reads
        for i in 1..n-1 {
            let prev = &temps[i-1];
            let cur = &temps[i];
            let kt = &key_temps[i];
            if keys[i].1 {
                stmts.push(quote! { let mut #cur = mapping::value_mapping_get(&#prev, &#kt); });
            } else {
                stmts.push(quote! { let mut #cur = array::value_array_get(&#prev, &#kt, &mut ctx.mem)?; });
            }
        }

        // The actual value assignment
        stmts.push(quote! { let __val = #rhs; });

        // Write to the deepest level
        let last_key = &key_temps[n-1];
        let deepest_temp = &temps[n-2];
        if keys[n-1].1 {
            stmts.push(quote! { mapping::value_mapping_set(&mut #deepest_temp, &#last_key, __val.clone()); });
        } else {
            stmts.push(quote! { array::value_array_set(&mut #deepest_temp, &#last_key, __val.clone(), &mut ctx.mem)?; });
        }

        // Write-back chain (from deepest-1 back to root)
        for i in (1..n-1).rev() {
            let parent = &temps[i-1];
            let child = &temps[i];
            let kt = &key_temps[i];
            if keys[i].1 {
                stmts.push(quote! { mapping::value_mapping_set(&mut #parent, &#kt, #child); });
            } else {
                stmts.push(quote! { array::value_array_set(&mut #parent, &#kt, #child, &mut ctx.mem)?; });
            }
        }

        // Final write-back to root
        let first_temp = &temps[0];
        let first_key = &key_temps[0];

        if let Some((ref storage_path, ref field_name)) = storage_field_info {
            // Root is storageRef.field — read-modify-writeback
            if keys[0].1 {
                stmts.push(quote! { mapping::value_mapping_set(&mut __root_field, &#first_key, #first_temp); });
            } else {
                stmts.push(quote! { array::value_array_set(&mut __root_field, &#first_key, #first_temp, &mut ctx.mem)?; });
            }
            let write_back = storage_path.set_field_tokens(field_name, quote! { __root_field });
            stmts.push(quote! { #write_back; });
        } else if let Some(ref storage_path) = storage_ref_root {
            // Root is a storage ref — write back to __storage_local, then to storage path
            if keys[0].1 {
                stmts.push(quote! { mapping::value_mapping_set(&mut __storage_local, &#first_key, #first_temp); });
            } else {
                stmts.push(quote! { array::value_array_set(&mut __storage_local, &#first_key, #first_temp, &mut ctx.mem)?; });
            }
            let write_back = storage_path.write_tokens(quote! { __storage_local });
            stmts.push(quote! { #write_back; });
        } else {
            let root_assign = codegen_base_assign_tokens(ctx, root_id);
            if keys[0].1 {
                stmts.push(quote! { mapping::value_mapping_set(#root_assign, &#first_key, #first_temp); });
            } else {
                stmts.push(quote! { array::value_array_set(#root_assign, &#first_key, #first_temp, &mut ctx.mem)?; });
            }
        }

        let val_return = if stmt { quote! {} } else { quote! { __val } };
        quote! {
            {
                #(#stmts)*
                #val_return
            }
        }
    }
}

/// Generate a mutable reference to a base expression for assignment.
/// For state vars: `&mut self.field`, for locals: `&mut field`.
fn codegen_base_assign_tokens(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let node = match ctx.ast.locate(node_id) {
        Some(n) => n.clone(),
        None => return quote! { Value::Default },
    };

    match &node {
        ASTNode::Identifier(ident) => {
            let ref_id = ident.referenced_declaration;

            // Storage ref — mutable ref to storage location
            if let Some(storage_path) = ctx.get_storage_ref(ref_id) {
                return storage_path.mut_ref_tokens();
            }

            if ctx.is_state_var(ref_id) {
                let field_name = format_ident!("{}", ctx.resolve_state_var_field_name(ref_id, &ident.name));
                quote! { &mut self.#field_name }
            } else if ctx.is_storage_param(ref_id) {
                // Storage param is already `&mut Value` — pass directly
                let var_name = format_ident!("{}", names::to_rust_ident(&ident.name));
                quote! { #var_name }
            } else {
                let var_name = format_ident!("{}", names::to_rust_ident(&ident.name));
                quote! { &mut #var_name }
            }
        }
        ASTNode::MemberAccess(ma) => {
            // Check if this is a field access on a storage parameter (e.g., set._values)
            // If so, use get_field_mut to get a mutable reference directly.
            if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(ma.expression) {
                let ref_id = ident.referenced_declaration;
                if ctx.is_storage_param(ref_id) {
                    let var_name = format_ident!("{}", names::to_rust_ident(&ident.name));
                    let field_str = &ma.member_name;
                    return quote! { { let __fref = #var_name.get_field_mut(#field_str); __fref } };
                }
            }
            // Nested access — for now just get the expression as mutable ref
            let read = codegen_expr(ctx, node_id);
            quote! { &mut #read }
        }
        ASTNode::IndexAccess(_) => {
            let read = codegen_expr(ctx, node_id);
            quote! { &mut #read }
        }
        _ => {
            let read = codegen_expr(ctx, node_id);
            quote! { &mut #read }
        }
    }
}

/// Check if a type_string looks like a contract/interface type (external call target).
fn is_contract_type_string(type_str: &str) -> bool {
    // Contract type_strings look like "contract IERC20" or "contract ERC20"
    type_str.starts_with("contract ")
}

/// Get the type_string of an expression node.
/// Detect if an index-assign root is a MemberAccess on a storage ref or storage param.
/// E.g., `$.balances` where `$` is a namespace storage alias.
/// Returns (StoragePath, field_name) so we can do read-modify-writeback.
/// Detect if the root of an index assign is a MemberAccess on a storage ref or storage param.
/// Returns (StoragePath, field_name) if so.
fn detect_storage_member_root(ctx: &CodegenCtx, root_id: NodeId) -> Option<(crate::storage_ref::StoragePath, String)> {
    let node = ctx.ast.locate(root_id)?;
    if let ASTNode::MemberAccess(ma) = node {
        if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(ma.expression) {
            let ref_id = ident.referenced_declaration;
            // Check storage ref alias (namespace getters, state vars)
            if let Some(path) = ctx.get_storage_ref(ref_id) {
                return Some((path.clone(), ma.member_name.clone()));
            }
            // Check storage param (&mut Value) — create a synthetic StoragePath
            if ctx.is_storage_param(ref_id) {
                let param_name = names::to_rust_ident(&ident.name);
                let path = crate::storage_ref::StoragePath::StorageParam(param_name);
                return Some((path, ma.member_name.clone()));
            }
            // Check direct state variable — struct member access on a state var
            // e.g., `stateVar.field[idx] = val` needs read-modify-writeback
            if ctx.is_state_var(ref_id) {
                let field_name = ctx.resolve_state_var_field_name(ref_id, &ident.name);
                let path = crate::storage_ref::StoragePath::StateVar(field_name);
                return Some((path, ma.member_name.clone()));
            }
            // Check local variables — struct member access on a local var
            // e.g., `localStruct.field[idx] = val` also needs read-modify-writeback
            if ctx.is_local_var(ref_id) {
                let var_name = names::to_rust_ident(&ident.name);
                let path = crate::storage_ref::StoragePath::StorageParam(var_name);
                return Some((path, ma.member_name.clone()));
            }
        }
    }
    None
}

fn get_expr_type_string(ctx: &CodegenCtx, node_id: NodeId) -> String {
    match ctx.ast.locate(node_id) {
        Some(ASTNode::Identifier(ident)) => ident.expr.type_string.clone(),
        Some(ASTNode::MemberAccess(ma)) => ma.expr.type_string.clone(),
        Some(ASTNode::IndexAccess(ia)) => ia.expr.type_string.clone(),
        Some(ASTNode::FunctionCall(fc)) => fc.expr.type_string.clone(),
        Some(ASTNode::BinaryOperation(bo)) => bo.expr.type_string.clone(),
        Some(ASTNode::UnaryOperation(uo)) => uo.expr.type_string.clone(),
        Some(ASTNode::Literal(lit)) => lit.expr.type_string.clone(),
        Some(ASTNode::TupleExpression(te)) => te.expr.type_string.clone(),
        Some(ASTNode::Conditional(c)) => c.expr.type_string.clone(),
        Some(ASTNode::Assignment(a)) => a.expr.type_string.clone(),
        Some(ASTNode::ElementaryTypeNameExpression(e)) => e.expr.type_string.clone(),
        _ => String::new(),
    }
}

/// Check if a FunctionCall is a `pure` function returning a `storage pointer` type.
/// In Solidity, a pure function that returns a storage pointer is computing an arbitrary
/// storage slot reference (e.g. via assembly `r.slot := slot`). Since `pure` functions
/// cannot read storage, the returned value is a raw slot number in our model.
/// Field access on the result should use sload/sstore rather than get_field/set_field.
///
/// The caller should codegen the FunctionCall expression itself to get the computed slot
/// (the function may contain arbitrary slot computation like `slot + offset`).
fn is_pure_storage_pointer_call(ctx: &CodegenCtx, fc_node_id: NodeId) -> bool {
    use solc_ast_rs::ast::constants::FunctionStateMutability;

    let fc = match ctx.ast.locate(fc_node_id) {
        Some(ASTNode::FunctionCall(fc)) => fc,
        _ => return false,
    };

    // Check return type is a storage pointer
    if !fc.expr.type_string.contains("storage pointer") {
        return false;
    }

    // Resolve the called function's definition to check purity
    let func_ref_id = match ctx.ast.locate(fc.expression) {
        Some(ASTNode::MemberAccess(ma)) => ma.referenced_declaration,
        Some(ASTNode::Identifier(id)) => id.referenced_declaration,
        _ => return false,
    };

    if func_ref_id <= 0 {
        return false;
    }

    match ctx.ast.locate(func_ref_id) {
        Some(ASTNode::FunctionDefinition(fd)) => {
            fd.state_mutability == FunctionStateMutability::Pure
        }
        _ => false,
    }
}

/// Generate write-back code for storage ref arguments of a pure storage pointer function call.
///
/// When `StorageSlot.getXxxSlot(store).value = rhs` is transpiled, the sstore writes to EVM
/// storage but doesn't update the `&mut Value` parameter `store`. This function generates
/// a write-back to keep the Rust-level variable in sync.
///
/// Only called for full-slot writes at base offset (slot_off==0, byte_off==0, size==32),
/// where the written field aliases the entire storage ref argument.
///
/// Handles all argument types:
/// - Storage ref aliases → uses StoragePath.write_tokens (handles state vars, mappings, etc.)
/// - State variables → `self.field = __val.clone()`
/// - Local variables/parameters → `*ident = __val.clone()`
fn generate_storage_pointer_arg_writeback(ctx: &mut CodegenCtx, fc_node_id: NodeId) -> TokenStream {
    let fc = match ctx.ast.locate(fc_node_id).cloned() {
        Some(ASTNode::FunctionCall(fc)) => fc,
        _ => return quote! {},
    };

    let mut writebacks = Vec::new();

    for arg_id in &fc.arguments {
        let arg_type = get_expr_type_string(ctx, *arg_id);
        // Storage ref arguments have types like "string storage ref", "uint256 storage ref",
        // "struct X storage ref", etc.
        if !arg_type.contains("storage ref") && !arg_type.contains("storage pointer") {
            continue;
        }

        let arg_node = ctx.ast.locate(*arg_id).cloned();
        match arg_node.as_ref() {
            Some(ASTNode::Identifier(id)) => {
                let ref_id = id.referenced_declaration;
                let name = id.name.clone();

                if let Some(storage_path) = ctx.get_storage_ref(ref_id) {
                    // Storage ref alias — use StoragePath.write_tokens which handles
                    // StateVar (self.x), MappingEntry, ArrayEntry, StorageParam (*x), etc.
                    let wb = storage_path.write_tokens(quote! { __val.clone() });
                    writebacks.push(quote! { #wb; });
                } else if ctx.is_state_var(ref_id) {
                    // Direct state variable
                    let field_name = format_ident!("{}", ctx.resolve_state_var_field_name(ref_id, &name));
                    if ctx.in_library {
                        writebacks.push(quote! { *#field_name = __val.clone(); });
                    } else {
                        writebacks.push(quote! { self.#field_name = __val.clone(); });
                    }
                } else {
                    // Local variable or &mut Value parameter
                    let ident = format_ident!("{}", crate::names::to_rust_ident(&name));
                    writebacks.push(quote! { *#ident = __val.clone(); });
                }
            }
            _ => {
                // Non-identifier arguments (MemberAccess, IndexAccess, etc.) are uncommon
                // in StorageSlot patterns. Skip for safety — sstore still updates EVM storage.
            }
        }
    }

    quote! { #(#writebacks)* }
}

fn codegen_binary_op(ctx: &mut CodegenCtx, op: &BinaryOperation) -> TokenStream {
    let left = codegen_expr(ctx, op.left_expression);
    let right = codegen_expr(ctx, op.right_expression);
    let type_info = type_mapping::sol_type_to_rust(&op.expr.type_string);
    let bits = type_info.bits;
    let signed = type_info.signed;

    // For comparison operators, the result type is always bool (signed=false),
    // but we need the operand's signedness to choose signed vs unsigned comparison.
    let cmp_signed = match op.operator.as_str() {
        "<" | ">" | "<=" | ">=" => {
            let left_type = get_expr_type_string(ctx, op.left_expression);
            if !left_type.is_empty() {
                type_mapping::sol_type_to_rust(&left_type).signed
            } else {
                signed
            }
        }
        _ => signed,
    };

    // In constant context (no ctx available), use wrapping arithmetic
    if ctx.in_constant {
        // Use signed constructor if the expression type is signed
        let use_signed = signed;
        return match op.operator.as_str() {
            "+" if use_signed => quote! { Value::int(#bits, I256::from_raw((#left).to_u256().wrapping_add((#right).to_u256()))) },
            "-" if use_signed => quote! { Value::int(#bits, I256::from_raw((#left).to_u256().wrapping_sub((#right).to_u256()))) },
            "*" if use_signed => quote! { Value::int(#bits, I256::from_raw((#left).to_u256().wrapping_mul((#right).to_u256()))) },
            "/" if use_signed => quote! { Value::int(#bits, { let __a = (#left).to_i256(); let __b = (#right).to_i256(); if __b.is_zero() { I256::ZERO } else { __a.wrapping_div(__b) } }) },
            "%" if use_signed => quote! { Value::int(#bits, { let __a = (#left).to_i256(); let __b = (#right).to_i256(); if __b.is_zero() { I256::ZERO } else { __a.wrapping_rem(__b) } }) },
            "**" if use_signed => quote! { Value::int(#bits, I256::from_raw((#left).to_u256().wrapping_pow((#right).to_u256()))) },
            "+" => quote! { Value::uint(#bits, (#left).to_u256().wrapping_add((#right).to_u256())) },
            "-" => quote! { Value::uint(#bits, (#left).to_u256().wrapping_sub((#right).to_u256())) },
            "*" => quote! { Value::uint(#bits, (#left).to_u256().wrapping_mul((#right).to_u256())) },
            "/" => quote! { Value::uint(#bits, { let __a = (#left).to_u256(); let __b = (#right).to_u256(); if __b.is_zero() { U256::ZERO } else { __a / __b } }) },
            "%" => quote! { Value::uint(#bits, { let __a = (#left).to_u256(); let __b = (#right).to_u256(); if __b.is_zero() { U256::ZERO } else { __a % __b } }) },
            "**" => quote! { Value::uint(#bits, (#left).to_u256().wrapping_pow((#right).to_u256())) },
            "==" => quote! { comparison::eq(&#left, &#right) },
            "!=" => quote! { comparison::ne(&#left, &#right) },
            "<" => quote! { comparison::lt(&#left, &#right, #cmp_signed) },
            ">" => quote! { comparison::gt(&#left, &#right, #cmp_signed) },
            "<=" => quote! { comparison::le(&#left, &#right, #cmp_signed) },
            ">=" => quote! { comparison::ge(&#left, &#right, #cmp_signed) },
            "&&" => quote! { Value::Bool((#left).is_true() && (#right).is_true()) },
            "||" => quote! { Value::Bool((#left).is_true() || (#right).is_true()) },
            "&" => quote! { bitwise::and(&#left, &#right, #bits) },
            "|" => quote! { bitwise::or(&#left, &#right, #bits) },
            "^" => quote! { bitwise::xor(&#left, &#right, #bits) },
            "<<" => quote! { bitwise::shl(&#left, &#right, #bits) },
            ">>" => if signed {
                quote! { bitwise::sar(&#left, &#right, #bits) }
            } else {
                quote! { bitwise::shr(&#left, &#right, #bits) }
            },
            _ => quote! { Value::Default },
        };
    }

    // Allocate coverage edges for checked arithmetic (6 ops × 2 edges = 12)
    let arith_base = ctx.alloc_edge_ids(12);

    match op.operator.as_str() {
        // Pre-eval both sides into temporaries to avoid double-borrow of ctx
        // when operands contain function calls (e.g., using-for library calls).
        // Each arithmetic op gets 2 coverage edges: ok and overflow.
        "+" => { let ok = arith_base; let ov = arith_base + 1;
            quote! { { let __l = #left; let __r = #right; match arithmetic::add(ctx, &__l, &__r, #bits, #signed) { Ok(v) => { ctx.coverage_hit(#ok); v } Err(e) => { ctx.coverage_hit(#ov); return Err(e); } } } } },
        "-" => { let ok = arith_base + 2; let ov = arith_base + 3;
            quote! { { let __l = #left; let __r = #right; match arithmetic::sub(ctx, &__l, &__r, #bits, #signed) { Ok(v) => { ctx.coverage_hit(#ok); v } Err(e) => { ctx.coverage_hit(#ov); return Err(e); } } } } },
        "*" => { let ok = arith_base + 4; let ov = arith_base + 5;
            quote! { { let __l = #left; let __r = #right; match arithmetic::mul(ctx, &__l, &__r, #bits, #signed) { Ok(v) => { ctx.coverage_hit(#ok); v } Err(e) => { ctx.coverage_hit(#ov); return Err(e); } } } } },
        "/" => { let ok = arith_base + 6; let ov = arith_base + 7;
            quote! { { let __l = #left; let __r = #right; match arithmetic::div(ctx, &__l, &__r, #bits, #signed) { Ok(v) => { ctx.coverage_hit(#ok); v } Err(e) => { ctx.coverage_hit(#ov); return Err(e); } } } } },
        "%" => { let ok = arith_base + 8; let ov = arith_base + 9;
            quote! { { let __l = #left; let __r = #right; match arithmetic::modulo(ctx, &__l, &__r, #bits, #signed) { Ok(v) => { ctx.coverage_hit(#ok); v } Err(e) => { ctx.coverage_hit(#ov); return Err(e); } } } } },
        "**" => { let ok = arith_base + 10; let ov = arith_base + 11;
            quote! { { let __l = #left; let __r = #right; match arithmetic::exp(ctx, &__l, &__r, #bits, #signed) { Ok(v) => { ctx.coverage_hit(#ok); v } Err(e) => { ctx.coverage_hit(#ov); return Err(e); } } } } },
        "==" => quote! { comparison::eq(&#left, &#right) },
        "!=" => quote! { comparison::ne(&#left, &#right) },
        "<" => quote! { comparison::lt(&#left, &#right, #cmp_signed) },
        ">" => quote! { comparison::gt(&#left, &#right, #cmp_signed) },
        "<=" => quote! { comparison::le(&#left, &#right, #cmp_signed) },
        ">=" => quote! { comparison::ge(&#left, &#right, #cmp_signed) },
        "&&" => { let base = ctx.alloc_edge_ids(2); let sc_t = base; let sc_f = base + 1;
            quote! { { let __a = (#left).is_true(); if __a { ctx.coverage_hit(#sc_t); Value::Bool((#right).is_true()) } else { ctx.coverage_hit(#sc_f); Value::Bool(false) } } } },
        "||" => { let base = ctx.alloc_edge_ids(2); let sc_t = base; let sc_f = base + 1;
            quote! { { let __a = (#left).is_true(); if __a { ctx.coverage_hit(#sc_t); Value::Bool(true) } else { ctx.coverage_hit(#sc_f); Value::Bool((#right).is_true()) } } } },
        "&" => quote! { bitwise::and(&#left, &#right, #bits) },
        "|" => quote! { bitwise::or(&#left, &#right, #bits) },
        "^" => quote! { bitwise::xor(&#left, &#right, #bits) },
        "<<" => quote! { bitwise::shl(&#left, &#right, #bits) },
        ">>" => {
            if signed {
                quote! { bitwise::sar(&#left, &#right, #bits) }
            } else {
                quote! { bitwise::shr(&#left, &#right, #bits) }
            }
        }
        _ => {
            let op_str = &op.operator;
            quote! { panic!("unknown operator: {}", #op_str) }
        }
    }
}

fn codegen_unary_op(ctx: &mut CodegenCtx, op: &UnaryOperation, _node_id: NodeId) -> TokenStream {
    let type_info = type_mapping::sol_type_to_rust(&op.expr.type_string);
    let bits = type_info.bits;
    let signed = type_info.signed;

    match op.operator.as_str() {
        "!" => {
            let sub = codegen_expr(ctx, op.sub_expression);
            quote! { Value::Bool(!(#sub).is_true()) }
        }
        "~" => {
            let sub = codegen_expr(ctx, op.sub_expression);
            quote! { bitwise::not(&#sub, #bits) }
        }
        "-" => {
            let sub = codegen_expr(ctx, op.sub_expression);
            if ctx.in_constant {
                // In constant context: no ctx available, do direct two's complement negation
                quote! { { let __neg_val = #sub; Value::int(#bits, I256::from_raw(U256::ZERO.wrapping_sub(__neg_val.to_u256()))) } }
            } else {
                let base = ctx.alloc_edge_ids(2);
                let ok = base; let ov = base + 1;
                quote! { { let __neg_val = #sub; match arithmetic::neg(ctx, &__neg_val, #bits) { Ok(v) => { ctx.coverage_hit(#ok); v } Err(e) => { ctx.coverage_hit(#ov); return Err(e); } } } }
            }
        }
        "++" => {
            let sub_read = codegen_expr(ctx, op.sub_expression);
            let base = ctx.alloc_edge_ids(2);
            let ok = base; let ov = base + 1;
            if op.prefix {
                // ++x: compute new value, assign, return new
                let new_val = quote! { match arithmetic::increment(ctx, &#sub_read, #bits, #signed) { Ok(v) => { ctx.coverage_hit(#ok); v } Err(e) => { ctx.coverage_hit(#ov); return Err(e); } } };
                let assign = codegen_assign_to_stmt(ctx, op.sub_expression, quote! { __new_val.clone() });
                quote! {
                    {
                        let __new_val = #new_val;
                        #assign;
                        __new_val
                    }
                }
            } else {
                // x++: save old, compute new, assign new, return old
                let new_val = quote! { match arithmetic::increment(ctx, &__old_val, #bits, #signed) { Ok(v) => { ctx.coverage_hit(#ok); v } Err(e) => { ctx.coverage_hit(#ov); return Err(e); } } };
                let assign = codegen_assign_to_stmt(ctx, op.sub_expression, quote! { __new_val });
                quote! {
                    {
                        let __old_val = #sub_read;
                        let __new_val = #new_val;
                        #assign;
                        __old_val
                    }
                }
            }
        }
        "--" => {
            let sub_read = codegen_expr(ctx, op.sub_expression);
            let base = ctx.alloc_edge_ids(2);
            let ok = base; let ov = base + 1;
            if op.prefix {
                let new_val = quote! { match arithmetic::decrement(ctx, &#sub_read, #bits, #signed) { Ok(v) => { ctx.coverage_hit(#ok); v } Err(e) => { ctx.coverage_hit(#ov); return Err(e); } } };
                let assign = codegen_assign_to_stmt(ctx, op.sub_expression, quote! { __new_val.clone() });
                quote! {
                    {
                        let __new_val = #new_val;
                        #assign;
                        __new_val
                    }
                }
            } else {
                let new_val = quote! { match arithmetic::decrement(ctx, &__old_val, #bits, #signed) { Ok(v) => { ctx.coverage_hit(#ok); v } Err(e) => { ctx.coverage_hit(#ov); return Err(e); } } };
                let assign = codegen_assign_to_stmt(ctx, op.sub_expression, quote! { __new_val });
                quote! {
                    {
                        let __old_val = #sub_read;
                        let __new_val = #new_val;
                        #assign;
                        __old_val
                    }
                }
            }
        }
        "delete" => {
            // Use the sub-expression's type for the default value, not the delete op's type
            // (delete expr type is "tuple()" but we need the target variable's type)
            let sub_type_str = if let Some(node) = ctx.ast.locate(op.sub_expression) {
                match node {
                    ASTNode::Identifier(id) => id.expr.type_string.clone(),
                    ASTNode::MemberAccess(ma) => ma.expr.type_string.clone(),
                    ASTNode::IndexAccess(ia) => ia.expr.type_string.clone(),
                    _ => op.expr.type_string.clone(),
                }
            } else {
                op.expr.type_string.clone()
            };
            let sub_type_info = type_mapping::sol_type_to_rust(&sub_type_str);
            let default = sub_type_info.default_value_tokens();
            let assign = codegen_assign_to_stmt(ctx, op.sub_expression, default);
            quote! { { #assign; Value::Default } }
        }
        _ => quote! { Value::Default },
    }
}

fn codegen_assignment(ctx: &mut CodegenCtx, asgn: &Assignment) -> TokenStream {
    codegen_assignment_inner(ctx, asgn, false)
}

/// Statement variant of assignment codegen — avoids unnecessary .clone() on the result.
pub fn codegen_assignment_as_stmt(ctx: &mut CodegenCtx, asgn: &Assignment) -> TokenStream {
    codegen_assignment_inner(ctx, asgn, true)
}

fn codegen_assignment_inner(ctx: &mut CodegenCtx, asgn: &Assignment, stmt: bool) -> TokenStream {
    let rhs = codegen_expr(ctx, asgn.right_hand_side);
    let type_info = type_mapping::sol_type_to_rust(&asgn.expr.type_string);
    let bits = type_info.bits;
    let signed = type_info.signed;

    // Allocate coverage edges for compound assignment arithmetic (5 ops × 2 edges = 10)
    let compound_arith_base = ctx.alloc_edge_ids(10);

    let final_rhs = match asgn.operator.as_str() {
        "=" => rhs,
        "+=" => {
            let lhs_read = codegen_expr(ctx, asgn.left_hand_side);
            let ok = compound_arith_base; let ov = compound_arith_base + 1;
            quote! { { let __lhs = #lhs_read; let __rhs = #rhs; match arithmetic::add(ctx, &__lhs, &__rhs, #bits, #signed) { Ok(v) => { ctx.coverage_hit(#ok); v } Err(e) => { ctx.coverage_hit(#ov); return Err(e); } } } }
        }
        "-=" => {
            let lhs_read = codegen_expr(ctx, asgn.left_hand_side);
            let ok = compound_arith_base + 2; let ov = compound_arith_base + 3;
            quote! { { let __lhs = #lhs_read; let __rhs = #rhs; match arithmetic::sub(ctx, &__lhs, &__rhs, #bits, #signed) { Ok(v) => { ctx.coverage_hit(#ok); v } Err(e) => { ctx.coverage_hit(#ov); return Err(e); } } } }
        }
        "*=" => {
            let lhs_read = codegen_expr(ctx, asgn.left_hand_side);
            let ok = compound_arith_base + 4; let ov = compound_arith_base + 5;
            quote! { { let __lhs = #lhs_read; let __rhs = #rhs; match arithmetic::mul(ctx, &__lhs, &__rhs, #bits, #signed) { Ok(v) => { ctx.coverage_hit(#ok); v } Err(e) => { ctx.coverage_hit(#ov); return Err(e); } } } }
        }
        "/=" => {
            let lhs_read = codegen_expr(ctx, asgn.left_hand_side);
            let ok = compound_arith_base + 6; let ov = compound_arith_base + 7;
            quote! { { let __lhs = #lhs_read; let __rhs = #rhs; match arithmetic::div(ctx, &__lhs, &__rhs, #bits, #signed) { Ok(v) => { ctx.coverage_hit(#ok); v } Err(e) => { ctx.coverage_hit(#ov); return Err(e); } } } }
        }
        "%=" => {
            let lhs_read = codegen_expr(ctx, asgn.left_hand_side);
            let ok = compound_arith_base + 8; let ov = compound_arith_base + 9;
            quote! { { let __lhs = #lhs_read; let __rhs = #rhs; match arithmetic::modulo(ctx, &__lhs, &__rhs, #bits, #signed) { Ok(v) => { ctx.coverage_hit(#ok); v } Err(e) => { ctx.coverage_hit(#ov); return Err(e); } } } }
        }
        "&=" => {
            let lhs_read = codegen_expr(ctx, asgn.left_hand_side);
            quote! { bitwise::and(&#lhs_read, &#rhs, #bits) }
        }
        "|=" => {
            let lhs_read = codegen_expr(ctx, asgn.left_hand_side);
            quote! { bitwise::or(&#lhs_read, &#rhs, #bits) }
        }
        "^=" => {
            let lhs_read = codegen_expr(ctx, asgn.left_hand_side);
            quote! { bitwise::xor(&#lhs_read, &#rhs, #bits) }
        }
        "<<=" => {
            let lhs_read = codegen_expr(ctx, asgn.left_hand_side);
            quote! { bitwise::shl(&#lhs_read, &#rhs, #bits) }
        }
        ">>=" => {
            let lhs_read = codegen_expr(ctx, asgn.left_hand_side);
            if signed {
                quote! { bitwise::sar(&#lhs_read, &#rhs, #bits) }
            } else {
                quote! { bitwise::shr(&#lhs_read, &#rhs, #bits) }
            }
        }
        _ => return quote! { Value::Default },
    };

    codegen_assign_to_inner(ctx, asgn.left_hand_side, final_rhs, stmt)
}

fn codegen_conditional(ctx: &mut CodegenCtx, cond: &Conditional) -> TokenStream {
    let condition = codegen_expr(ctx, cond.condition);
    let true_expr = codegen_expr(ctx, cond.true_expression);
    let false_expr = codegen_expr(ctx, cond.false_expression);
    let base = ctx.alloc_edge_ids(2);
    let edge_true = base;
    let edge_false = base + 1;
    quote! {
        if (#condition).is_true() { ctx.coverage_hit(#edge_true); #true_expr } else { ctx.coverage_hit(#edge_false); #false_expr }
    }
}

fn codegen_function_call(ctx: &mut CodegenCtx, call: &FunctionCall) -> TokenStream {
    // When a FunctionCall uses named arguments, solc stores arguments in SOURCE order,
    // not function parameter order. Reorder to match positional parameter order.
    let call = &reorder_named_call_args(ctx, call);
    let args: Vec<TokenStream> = call.arguments.iter().map(|&a| codegen_expr(ctx, a)).collect();

    // Type conversion calls (uint256(x), address(y), etc.)
    if call.kind == FunctionCallKind::TypeConversion {
        return codegen_type_conversion(ctx, call, &args);
    }

    // Handle `new T[](size)` / `new bytes(size)` / `new Contract(args)` / `new Contract{value:X}(args)`
    // Detect NewExpression directly or wrapped in FunctionCallOptions
    let new_expr_node = match ctx.ast.locate(call.expression) {
        Some(ASTNode::NewExpression(ne)) => Some((ne.clone(), None)),
        Some(ASTNode::FunctionCallOptions(opts)) => {
            if let Some(ASTNode::NewExpression(ne)) = ctx.ast.locate(opts.expression) {
                Some((ne.clone(), Some(opts.clone())))
            } else {
                None
            }
        }
        _ => None,
    };
    if let Some((ne, call_opts)) = new_expr_node {
        let is_contract_creation = matches!(ctx.ast.locate(ne.type_name), Some(ASTNode::UserDefinedTypeName(_)));
        if is_contract_creation {
            // new Contract(args) — full CREATE deployment with constructor execution
            let (contract_name, contract_id) = if let Some(ASTNode::UserDefinedTypeName(udt)) = ctx.ast.locate(ne.type_name) {
                let mut name = udt.name.clone().unwrap_or_default();
                if name.is_empty() {
                    // solc >= 0.8: name is in IdentifierPath (pathNode)
                    if let Some(path_id) = udt.path {
                        if let Some(ASTNode::IdentifierPath(ip)) = ctx.ast.locate(path_id) {
                            name = ip.name.clone();
                        }
                    }
                    // Fallback: resolve from referenced declaration
                    if name.is_empty() && udt.referenced_declaration > 0 {
                        if let Some(ASTNode::ContractDefinition(cd)) = ctx.ast.locate(udt.referenced_declaration) {
                            name = cd.name.clone();
                        }
                    }
                }
                (name, udt.referenced_declaration)
            } else {
                (String::new(), 0)
            };

            let struct_ident = format_ident!("{}", names::to_rust_struct_name(&contract_name));

            // Check if the target contract has a constructor
            let has_constructor = if contract_id > 0 {
                if let Some(ASTNode::ContractDefinition(cd)) = ctx.ast.locate(contract_id) {
                    let found = cd.children.iter().any(|&child_id| {
                        matches!(ctx.ast.locate(child_id), Some(ASTNode::FunctionDefinition(f)) if f.is_constructor)
                    });
                    if !found && !args.is_empty() {
                        eprintln!("[codegen] WARNING: new {}() has {} args but no constructor found (contract_id={})", contract_name, args.len(), contract_id);
                        // Check linearized_base_contracts for inherited constructor
                        let found_in_bases = cd.linearized_base_contracts.iter().any(|&base_id| {
                            if let Some(ASTNode::ContractDefinition(base_cd)) = ctx.ast.locate(base_id) {
                                base_cd.children.iter().any(|&child_id| {
                                    matches!(ctx.ast.locate(child_id), Some(ASTNode::FunctionDefinition(f)) if f.is_constructor)
                                })
                            } else {
                                false
                            }
                        });
                        found_in_bases
                    } else {
                        found
                    }
                } else {
                    eprintln!("[codegen] WARNING: contract_id {} not found in AST for new {}()", contract_id, contract_name);
                    // If we have args, assume there IS a constructor
                    !args.is_empty()
                }
            } else {
                // If contract_id is 0 but we have args, assume constructor exists
                !args.is_empty()
            };

            // Extract value and salt from FunctionCallOptions if present
            let mut value_tokens = quote! { U256::ZERO };
            let mut salt_tokens: Option<proc_macro2::TokenStream> = None;
            if let Some(opts) = &call_opts {
                for (name, &opt_id) in &opts.options {
                    let val = codegen_expr(ctx, opt_id);
                    match name.as_str() {
                        "value" => value_tokens = quote! { (#val).to_u256() },
                        "salt" => salt_tokens = Some(quote! { (#val).to_u256() }),
                        _ => {} // gas, etc. — silently ignored
                    }
                }
            }

            // Address computation
            let name_lit = &contract_name;
            let addr_computation = if let Some(salt) = salt_tokens {
                quote! {
                    let __salt = #salt;
                    let __code = #name_lit.as_bytes().to_vec();
                    let __code_hash = keccak256(&__code);
                    let mut __buf = Vec::with_capacity(85);
                    __buf.push(0xff);
                    __buf.extend_from_slice(__sender.as_slice());
                    __buf.extend_from_slice(&__salt.to_be_bytes::<32>());
                    __buf.extend_from_slice(__code_hash.as_slice());
                    let __hash = keccak256(&__buf);
                    let __new_addr = alloy_primitives::Address::from_slice(&__hash[12..]);
                }
            } else {
                quote! {
                    let __nonce = ctx.get_and_increment_nonce(__sender);
                    let __new_addr = yul_ops::create_address(__sender, __nonce);
                }
            };

            // Constructor call — __constructor internally inlines base constructor chain
            // Pre-evaluate args BEFORE ctx.this is changed to the new contract address.
            // In Solidity, `address(this)` in constructor args refers to the calling contract,
            // not the newly created one. So args must be evaluated in the caller's context.
            let (pre_stmts, arg_names) = if has_constructor {
                pre_eval_args(ctx, &args)
            } else {
                (vec![], vec![])
            };

            let constructor_call = if has_constructor {
                quote! { __instance.__constructor(ctx, #(#arg_names),*)?; }
            } else {
                TokenStream::new()
            };

            // Register in call registry if available
            let registry_registration = quote! {
                if let Some(ref __reg) = ctx.call_registry {
                    __reg.borrow_mut().register(__new_addr, Box::new(__instance));
                }
            };

            return quote! {
                {
                    let __sender = ctx.this;
                    let __value = #value_tokens;
                    #addr_computation
                    if !__value.is_zero() {
                        ctx.transfer_balance(__sender, __new_addr, __value)?;
                    }
                    // Deploy marker code so extcodesize > 0
                    ctx.deploy_code(__new_addr, #name_lit.as_bytes().to_vec());
                    // Instantiate and run constructor
                    let mut __instance = #struct_ident::new();
                    let __saved_this = ctx.this;
                    let __saved_sender = ctx.msg.sender;
                    // Evaluate constructor args in caller's context (address(this) = caller)
                    #(#pre_stmts)*
                    // Now switch to new contract's context for constructor execution
                    ctx.this = __new_addr;
                    ctx.msg.sender = __sender;
                    #constructor_call
                    ctx.this = __saved_this;
                    ctx.msg.sender = __saved_sender;
                    // Register in call registry for cross-contract dispatch
                    #registry_registration
                    Value::Address(__new_addr)
                }
            };
        }
        // new bytes(size) or new string(size) or new T[](size) — create zero-initialized
        if !args.is_empty() {
            let size_arg = &args[0];
            // Check the type_name of the NewExpression to determine the type
            // Determine if this is `new bytes(N)` / `new string(N)` (bare byte array)
            // vs `new T[](N)` (dynamic element array) by inspecting the typeName AST node.
            // ElementaryTypeName with name "bytes"/"string" → Value::Bytes
            // ArrayTypeName → Value::Array
            let is_bare_bytes = match ctx.ast.locate(ne.type_name) {
                Some(ASTNode::ElementaryTypeName(etn)) => {
                    etn.name == "bytes" || etn.name == "string"
                }
                _ => false,
            };
            if is_bare_bytes {
                // bytes/string are dynamic byte arrays — zero-initialized
                return quote! { Value::Bytes(vec![0u8; (#size_arg).to_u256().as_limbs()[0] as usize]) };
            } else {
                // Dynamic array: new T[](size) — create array with default values
                return quote! { Value::Array(vec![Value::Default; (#size_arg).to_u256().as_limbs()[0] as usize]) };
            }
        }
        return quote! { Value::Default };
    }

    // Check for special builtin calls
    if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(call.expression) {
        match ident.name.as_str() {
            "require" => {
                if args.is_empty() {
                    return quote! { /* require with no args */ };
                }
                let cond = &args[0];
                let base = ctx.alloc_edge_ids(2);
                let edge_pass = base;
                let edge_revert = base + 1;
                if args.len() > 1 {
                    // Check if the second argument is a custom error (FunctionCall referencing ErrorDefinition)
                    let second_arg_id = call.arguments[1];
                    if let Some(custom_error_tokens) = codegen_require_custom_error(ctx, second_arg_id) {
                        return quote! {
                            if !(#cond).is_true() {
                                ctx.coverage_hit(#edge_revert);
                                return Err(#custom_error_tokens);
                            }
                            ctx.coverage_hit(#edge_pass);
                        };
                    }
                    let m = &args[1];
                    let msg = quote! { #m.to_string_val() };
                    return quote! {
                        if !(#cond).is_true() {
                            ctx.coverage_hit(#edge_revert);
                            return Err(Revert::error(#msg));
                        }
                        ctx.coverage_hit(#edge_pass);
                    };
                } else {
                    return quote! {
                        if !(#cond).is_true() {
                            ctx.coverage_hit(#edge_revert);
                            return Err(Revert::error("require failed"));
                        }
                        ctx.coverage_hit(#edge_pass);
                    };
                }
            }
            "assert" => {
                if args.is_empty() {
                    return quote! { /* assert with no args */ };
                }
                let cond = &args[0];
                let base = ctx.alloc_edge_ids(2);
                let edge_pass = base;
                let edge_revert = base + 1;
                return quote! {
                    if !(#cond).is_true() {
                        ctx.coverage_hit(#edge_revert);
                        return Err(Revert::panic(0x01));
                    }
                    ctx.coverage_hit(#edge_pass);
                };
            }
            "revert" => {
                if args.is_empty() {
                    return quote! { return Err(Revert::error("")); };
                } else {
                    let msg = &args[0];
                    return quote! { return Err(Revert::error(#msg.to_string_val())); };
                }
            }
            "keccak256" => {
                if args.is_empty() {
                    return quote! { Value::FixedBytes { size: 32, val: [0u8; 32] } };
                }
                let arg = &args[0];
                return quote! {
                    Value::FixedBytes {
                        size: 32,
                        val: alloy_primitives::keccak256(&#arg.to_bytes()).0
                    }
                };
            }
            "sha256" => {
                let arg = &args[0];
                return quote! {
                    Value::FixedBytes {
                        size: 32,
                        val: sol_sym_engine::precompiles::sha256_hash(&(#arg).to_bytes())
                    }
                };
            }
            "ripemd160" => {
                let arg = &args[0];
                return quote! {
                    {
                        let __hash = sol_sym_engine::precompiles::ripemd160_hash(&(#arg).to_bytes());
                        let mut __val = [0u8; 32];
                        __val[..20].copy_from_slice(&__hash);
                        Value::FixedBytes { size: 20, val: __val }
                    }
                };
            }
            "ecrecover" => {
                if args.len() >= 4 {
                    let hash_arg = &args[0];
                    let v_arg = &args[1];
                    let r_arg = &args[2];
                    let s_arg = &args[3];
                    return quote! {
                        {
                            let __hash = (#hash_arg).to_fixed_bytes_32();
                            let __v = (#v_arg).to_u256();
                            let __r = (#r_arg).to_fixed_bytes_32();
                            let __s = (#s_arg).to_fixed_bytes_32();
                            let __v_byte = if __v == U256::from(27u64) { 27u8 }
                                          else if __v == U256::from(28u64) { 28u8 }
                                          else { 0u8 };
                            match sol_sym_engine::precompiles::ecrecover(&__hash, __v_byte, &__r, &__s) {
                                Some(addr) => Value::Address(addr),
                                None => Value::Address(alloy_primitives::Address::ZERO),
                            }
                        }
                    };
                }
                return quote! { Value::Address(alloy_primitives::Address::ZERO) };
            }
            "addmod" => {
                if args.len() >= 3 {
                    let a = &args[0];
                    let b = &args[1];
                    let n = &args[2];
                    let base = ctx.alloc_edge_ids(2);
                    let edge_pass = base;
                    let edge_divzero = base + 1;
                    return quote! {
                        {
                            let __n = (#n).to_u256();
                            if __n.is_zero() {
                                ctx.coverage_hit(#edge_divzero);
                                return Err(Revert::panic(0x12));
                            }
                            ctx.coverage_hit(#edge_pass);
                            Value::uint(256, (#a).to_u256().add_mod((#b).to_u256(), __n))
                        }
                    };
                }
                return quote! { Value::Default };
            }
            "mulmod" => {
                if args.len() >= 3 {
                    let a = &args[0];
                    let b = &args[1];
                    let n = &args[2];
                    let base = ctx.alloc_edge_ids(2);
                    let edge_pass = base;
                    let edge_divzero = base + 1;
                    return quote! {
                        {
                            let __n = (#n).to_u256();
                            if __n.is_zero() {
                                ctx.coverage_hit(#edge_divzero);
                                return Err(Revert::panic(0x12));
                            }
                            ctx.coverage_hit(#edge_pass);
                            Value::uint(256, (#a).to_u256().mul_mod((#b).to_u256(), __n))
                        }
                    };
                }
                return quote! { Value::Default };
            }
            "selfdestruct" => {
                if !args.is_empty() {
                    let addr = &args[0];
                    return quote! {
                        {
                            let __addr = (#addr).to_address();
                            ctx.self_destruct(ctx.this, __addr)?;
                            Value::Default
                        }
                    };
                }
                return quote! { Value::Default };
            }
            "blockhash" => {
                if !args.is_empty() {
                    let n = &args[0];
                    return quote! {
                        {
                            let __hash = yul_ops::blockhash(ctx, (#n).to_u256());
                            Value::FixedBytes { size: 32, val: __hash.to_be_bytes::<32>() }
                        }
                    };
                }
                return quote! { Value::FixedBytes { size: 32, val: [0u8; 32] } };
            }
            "blobhash" => {
                return quote! { Value::FixedBytes { size: 32, val: [0u8; 32] } };
            }
            "gasleft" => {
                return quote! { Value::uint(256, U256::from(u64::MAX)) };
            }
            _ => {}
        }
    }

    // Check for struct constructor calls BEFORE member access calls.
    // e.g., IMulticall3.Call({target: token, callData: data}) is a struct constructor
    // with a MemberAccess expression, not an external call.
    if call.kind == FunctionCallKind::StructConstructorCall {
        return codegen_struct_constructor(ctx, call, &args);
    }

    // Check for member access calls (e.g., arr.push, map.get, etc.)
    if let Some(ASTNode::MemberAccess(ma)) = ctx.ast.locate(call.expression) {
        return codegen_member_call(ctx, ma, &args, call);
    }

    // Check for FunctionCallOptions wrapping a MemberAccess (e.g., addr.call{value: X}(data))
    if let Some(ASTNode::FunctionCallOptions(opts)) = ctx.ast.locate(call.expression) {
        if let Some(ASTNode::MemberAccess(ma)) = ctx.ast.locate(opts.expression) {
            // Extract value option and set it on ctx for the typed external call to consume
            let mut value_set = None;
            for (name, &opt_id) in &opts.options {
                if name == "value" {
                    value_set = Some(codegen_expr(ctx, opt_id));
                }
            }
            if let Some(val) = value_set {
                // Set pending_call_value so the typed external call picks it up
                ctx.pending_call_value = Some(quote! { (#val).to_u256() });
            }
            // Generate the member call — it will consume pending_call_value if it's a typed call
            let inner = codegen_member_call(ctx, ma, &args, call);
            // If pending_call_value was NOT consumed (e.g., raw .call{value:}), wrap with save/restore
            if let Some(pending) = ctx.pending_call_value.take() {
                return quote! {
                    {
                        let __saved_value = ctx.msg.value;
                        ctx.msg.value = #pending;
                        let __result = #inner;
                        ctx.msg.value = __saved_value;
                        __result
                    }
                };
            } else {
                return inner;
            }
        }
    }

    // Handle function pointer call pattern: f(g)(args)
    // In Solidity, `cast(fn_ref)(args)` calls a cast function that returns a function pointer,
    // then calls the result with args. Since view/pure distinction doesn't exist in our engine,
    // we simplify: call the function reference argument directly with the outer args.
    if let Some(ASTNode::FunctionCall(inner_call)) = ctx.ast.locate(call.expression) {
        // The inner call returns a function type — extract the function reference argument
        if inner_call.expr.type_string.starts_with("function (") {
            // The inner call's first argument is typically the function reference
            if let Some(&fn_ref_id) = inner_call.arguments.first() {
                if let Some(ASTNode::Identifier(fn_ref_ident)) = ctx.ast.locate(fn_ref_id) {
                    // Resolve the referenced function and call it directly
                    let ref_id = fn_ref_ident.referenced_declaration;
                    let fn_name = if let Some(mangled) = ctx.overloaded_fn_names.get(&ref_id) {
                        format_ident!("{}", mangled)
                    } else if let Some(mangled) = ctx.mangled_fn_names.get(&ref_id) {
                        format_ident!("{}", mangled)
                    } else {
                        format_ident!("{}", names::to_rust_fn_name(&fn_ref_ident.name))
                    };
                    let (pre_stmts, arg_names) = pre_eval_args(ctx, &args);
                    if ctx.in_library {
                        return quote! { { #(#pre_stmts)* #fn_name(ctx, #(#arg_names),*)? } };
                    } else {
                        return quote! { { #(#pre_stmts)* self.#fn_name(ctx, #(#arg_names),*)? } };
                    }
                }
            }
        }
    }

    // Check if calling an event (emit via FunctionCall)
    if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(call.expression) {
        if ident.referenced_declaration > 0 {
            if let Some(ASTNode::EventDefinition(_)) = ctx.ast.locate(ident.referenced_declaration) {
                // This is an event call — generate emit with selector suffix
                let emit_name = crate::declarations::resolve_event_emit_name(ctx.ast, ident.referenced_declaration)
                    .unwrap_or_else(|| format!("emit_{}", names::to_rust_fn_name(&ident.name)));
                let fn_name = format_ident!("{}", emit_name);
                // Pre-evaluate args to avoid borrow checker issues
                // (e.g., self.emit_foo(ctx, &{ self.owner(ctx)? }, ...) fails)
                let (pre_stmts, arg_names) = pre_eval_args(ctx, &args);
                let arg_refs: Vec<TokenStream> = arg_names.iter().map(|a| quote! { &#a }).collect();
                if ctx.in_library {
                    return quote! { { #(#pre_stmts)* #fn_name(ctx, #(#arg_refs),*) } };
                } else {
                    return quote! { { #(#pre_stmts)* self.#fn_name(ctx, #(#arg_refs),*) } };
                }
            }
        }
    }

    // Check if callee is a local variable of function type (function pointer call).
    // e.g., `function() returns (uint256) fn = ...; chainId = fn();`
    // These should NOT use `self.` prefix since they're local variables.
    if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(call.expression) {
        if ident.referenced_declaration > 0 {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(ident.referenced_declaration) {
                if var.type_string.starts_with("function ") && !var.state_variable {
                    // Function pointer in local variable — call via Value::call_fn()
                    let var_ident = format_ident!("{}", names::to_rust_ident(&var.name));
                    let (pre_stmts, arg_names) = pre_eval_args(ctx, &args);
                    return quote! { { #(#pre_stmts)* #var_ident.call_fn(ctx, vec![#(#arg_names),*])? } };
                }
            }
        }
    }

    // Check if callee resolves to a function in a different library/contract
    if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(call.expression) {
        if ident.referenced_declaration > 0 {
            // Check if the function belongs to the current contract or a different one
            if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(ident.referenced_declaration) {
                // Find the parent contract of this function via scope
                let fd_scope = fd.scope;
                if fd_scope > 0 {
                    if let Some(ASTNode::ContractDefinition(parent_cd)) = ctx.ast.locate(fd_scope) {
                        let is_same_contract = ctx.current_contract_id == Some(parent_cd.base.id);
                        let parent_is_library = parent_cd.kind == solc_ast_rs::ContractKind::Library;

                        if !is_same_contract && parent_is_library {
                            // Cross-library function call: LibName::func_name(ctx, args)
                            let lib_mod = format_ident!("{}", names::to_rust_struct_name(&parent_cd.name));
                            let fn_name = format_ident!("{}", names::to_rust_fn_name(&ident.name));
                            let lib_func_id = ident.referenced_declaration;
                            let storage_indices = ctx.get_callee_storage_param_indices(lib_func_id);
                            if !storage_indices.is_empty() {
                                let (pre_stmts, call_args, write_backs) = pre_eval_args_with_storage(
                                    ctx, &args, &call.arguments, &storage_indices,
                                );
                                let (slot_pushes, slot_pops) = generate_storage_slot_tracking(
                                    ctx, lib_func_id, &call.arguments, &storage_indices,
                                );
                                let do_materialize = !ctx.in_library && needs_materialize_reconcile(ctx, lib_func_id, &call.arguments, &storage_indices);
                                let (mat_prologue, mat_epilogue) = if do_materialize {
                                    generate_materialize_reconcile_wrap(ctx)
                                } else { (quote! {}, quote! {}) };

                                return quote! { {
                                    #(#pre_stmts)*
                                    #mat_prologue
                                    #(#slot_pushes)*
                                    let __call_result = #lib_mod::#fn_name(ctx, #(#call_args),*)?;
                                    #(#slot_pops)*
                                    #(#write_backs;)*
                                    #mat_epilogue
                                    __call_result
                                } };
                            }
                            let (pre_stmts, arg_names) = pre_eval_args(ctx, &args);
                            return quote! { { #(#pre_stmts)* #lib_mod::#fn_name(ctx, #(#arg_names),*)? } };
                        }
                    }
                }
            }
        }
    }

    // Resolve the callee function ID (for storage param detection)
    let callee_func_id = if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(call.expression) {
        if ident.referenced_declaration > 0 {
            Some(ident.referenced_declaration)
        } else {
            None
        }
    } else {
        None
    };

    // Check if callee has storage-located parameters
    let storage_indices = callee_func_id
        .map(|fid| ctx.get_callee_storage_param_indices(fid))
        .unwrap_or_default();

    // Check for mangled function name resolution.
    // Only use mangled names for PRIVATE base functions — these don't participate in
    // virtual dispatch. For non-private overridden functions, use the overloaded name
    // so virtual dispatch to the most-derived version works correctly.
    // (e.g., ERC20._transfer calls _update → should dispatch to NISC._update, not __ERC20___update)
    let resolved_callee = callee_func_id.and_then(|fid| {
        if let Some(mangled) = ctx.mangled_fn_names.get(&fid) {
            // Only use mangled name for private base functions
            if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(fid) {
                if fd.visibility == solc_ast_rs::FunctionVisibility::Private {
                    let mangled_ident = format_ident!("{}", mangled);
                    return Some(quote! { #mangled_ident });
                }
            }
            // Non-private overridden function → fall through to overloaded_fn_names
        }
        // Check overloaded function names (includes base→derived mappings)
        ctx.overloaded_fn_names.get(&fid).map(|mangled| {
            let mangled_ident = format_ident!("{}", mangled);
            quote! { #mangled_ident }
        })
    });

    if !storage_indices.is_empty() {
        // Callee has storage params — use clone-call-writeback pattern
        let (pre_stmts, call_args, write_backs) = pre_eval_args_with_storage(
            ctx, &args, &call.arguments, &storage_indices,
        );
        let callee = resolved_callee.unwrap_or_else(|| codegen_expr(ctx, call.expression));

        // Generate slot tracking push/pop for storage params
        let (slot_pushes, slot_pops) = if let Some(fid) = callee_func_id {
            generate_storage_slot_tracking(ctx, fid, &call.arguments, &storage_indices)
        } else { (vec![], vec![]) };

        // If passing state vars as storage params (contract→library boundary),
        // wrap with materialize/reconcile
        let do_materialize = !ctx.in_library && callee_func_id.map_or(false, |fid|
            needs_materialize_reconcile(ctx, fid, &call.arguments, &storage_indices)
        );
        let (mat_prologue, mat_epilogue) = if do_materialize {
            generate_materialize_reconcile_wrap(ctx)
        } else { (quote! {}, quote! {}) };

        if ctx.in_library {
            quote! { {
                #(#pre_stmts)*
                #(#slot_pushes)*
                let __call_result = #callee(ctx, #(#call_args),*)?;
                #(#slot_pops)*
                #(#write_backs;)*
                __call_result
            } }
        } else {
            quote! { {
                #(#pre_stmts)*
                #mat_prologue
                #(#slot_pushes)*
                let __call_result = self.#callee(ctx, #(#call_args),*)?;
                #(#slot_pops)*
                #(#write_backs;)*
                #mat_epilogue
                __call_result
            } }
        }
    } else {
        // No storage params — standard pre-eval path
        let (pre_stmts, arg_names) = pre_eval_args(ctx, &args);
        let callee = resolved_callee.unwrap_or_else(|| codegen_expr(ctx, call.expression));

        if ctx.in_library {
            quote! { { #(#pre_stmts)* #callee(ctx, #(#arg_names),*)? } }
        } else {
            quote! { { #(#pre_stmts)* self.#callee(ctx, #(#arg_names),*)? } }
        }
    }
}

/// Generate code for type conversion calls: uint256(x), address(y), int128(z), etc.
fn codegen_type_conversion(ctx: &mut CodegenCtx, call: &FunctionCall, args: &[TokenStream]) -> TokenStream {
    if args.is_empty() {
        return quote! { Value::Default };
    }

    let arg = &args[0];

    // Determine the target type from the expression
    if let Some(ASTNode::ElementaryTypeNameExpression(etne)) = ctx.ast.locate(call.expression) {
        let type_str = match &etne.type_name {
            ElementaryTypeNameOrString::String(s) => s.clone(),
            ElementaryTypeNameOrString::Node(_) => {
                call.expr.type_string.clone()
            }
        };

        let target_type = type_mapping::sol_type_to_rust(&type_str);
        let bits = target_type.bits;

        return match target_type.kind {
            type_mapping::TypeKind::Uint => {
                quote! { cast::cast_uint(&(#arg), #bits)? }
            }
            type_mapping::TypeKind::Int => {
                quote! { cast::cast_int(&(#arg), #bits)? }
            }
            type_mapping::TypeKind::Bool => {
                quote! { cast::cast_bool(&(#arg))? }
            }
            type_mapping::TypeKind::Address => {
                // address(0) → Value::ADDRESS_ZERO (solc normalizes 0x0 to "0")
                if call.arguments.len() == 1 {
                    if let Some(ASTNode::Literal(lit)) = ctx.ast.locate(call.arguments[0]) {
                        if lit.value.as_deref() == Some("0") {
                            return quote! { Value::ADDRESS_ZERO };
                        }
                    }
                }
                quote! { cast::uint_to_address(&(#arg))? }
            }
            type_mapping::TypeKind::FixedBytes(size) => {
                quote! { cast::cast_fixed_bytes(&(#arg), #size)? }
            }
            type_mapping::TypeKind::DynamicBytes => {
                quote! { Value::Bytes((#arg).to_bytes()) }
            }
            type_mapping::TypeKind::String => {
                quote! { Value::String((#arg).to_string_val()) }
            }
            _ => quote! { #arg },
        };
    }

    // UserDefinedTypeName conversion (UDVT wrap, or contract-to-address)
    if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(call.expression) {
        let ref_id = ident.referenced_declaration;
        if ref_id > 0 {
            if let Some(ASTNode::UserDefinedValueTypeDefinition(_)) = ctx.ast.locate(ref_id) {
                return quote! { #arg };
            }
            if let Some(ASTNode::ContractDefinition(_)) = ctx.ast.locate(ref_id) {
                return quote! { #arg };
            }
        }
    }

    // Fallback
    quote! { #arg }
}

/// Generate code for struct constructor calls: S({field1: val1, field2: val2}).
fn codegen_struct_constructor(ctx: &mut CodegenCtx, call: &FunctionCall, args: &[TokenStream]) -> TokenStream {
    if !call.names.is_empty() {
        let field_inits: Vec<TokenStream> = call.names.iter().zip(args.iter()).map(|(name, val)| {
            quote! { __map.insert(#name, #val); }
        }).collect();

        quote! {
            {
                let mut __map = IndexMap::new();
                #(#field_inits)*
                Value::Struct(__map)
            }
        }
    } else {
        let field_names = resolve_struct_fields(ctx, call.expression);
        let field_inits: Vec<TokenStream> = field_names.iter().zip(args.iter()).map(|(name, val)| {
            quote! { __map.insert(#name, #val); }
        }).collect();

        quote! {
            {
                let mut __map = IndexMap::new();
                #(#field_inits)*
                Value::Struct(__map)
            }
        }
    }
}

/// Resolve struct field names from a struct constructor expression.
fn resolve_struct_fields(ctx: &CodegenCtx, expr_id: NodeId) -> Vec<String> {
    let ref_id = match ctx.ast.locate(expr_id) {
        Some(ASTNode::Identifier(ident)) => ident.referenced_declaration,
        Some(ASTNode::IdentifierPath(path)) => path.referenced_declaration,
        _ => return vec![],
    };

    if ref_id <= 0 {
        return vec![];
    }

    if let Some(ASTNode::StructDefinition(sd)) = ctx.ast.locate(ref_id) {
        let mut names = Vec::new();
        for &member_id in &sd.members {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(member_id) {
                names.push(var.name.clone());
            }
        }
        return names;
    }

    vec![]
}

fn codegen_member_call(ctx: &mut CodegenCtx, ma: &MemberAccess, args: &[TokenStream], _call: &FunctionCall) -> TokenStream {
    // Check if base is a library contract — cross-library function call
    if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(ma.expression) {
        let ref_id = ident.referenced_declaration;
        if ref_id > 0 {
            if let Some(ASTNode::ContractDefinition(cd)) = ctx.ast.locate(ref_id) {
                if cd.kind == solc_ast_rs::ContractKind::Library {
                    let lib_mod = format_ident!("{}", names::to_rust_struct_name(&cd.name));
                    // Resolve overloaded name for library functions
                    let fn_name_str = if ma.referenced_declaration > 0 {
                        if let Some(ASTNode::FunctionDefinition(target_fd)) = ctx.ast.locate(ma.referenced_declaration) {
                            resolve_cross_contract_fn_name(ctx, ma.referenced_declaration, target_fd, &ma.member_name)
                        } else {
                            names::to_rust_fn_name(&ma.member_name)
                        }
                    } else {
                        names::to_rust_fn_name(&ma.member_name)
                    };
                    let fn_name = format_ident!("{}", fn_name_str);
                    // Check if callee has storage-located parameters
                    let lib_func_id = ma.referenced_declaration;
                    let storage_indices = if lib_func_id > 0 {
                        ctx.get_callee_storage_param_indices(lib_func_id)
                    } else {
                        std::collections::HashSet::new()
                    };
                    if !storage_indices.is_empty() {
                        let (pre_stmts, call_args, write_backs) = pre_eval_args_with_storage(
                            ctx, args, &_call.arguments, &storage_indices,
                        );
                        let (slot_pushes, slot_pops) = if lib_func_id > 0 {
                            generate_storage_slot_tracking(ctx, lib_func_id, &_call.arguments, &storage_indices)
                        } else { (vec![], vec![]) };
                        let do_materialize = !ctx.in_library && lib_func_id > 0 && needs_materialize_reconcile(ctx, lib_func_id, &_call.arguments, &storage_indices);
                        let (mat_prologue, mat_epilogue) = if do_materialize {
                            generate_materialize_reconcile_wrap(ctx)
                        } else { (quote! {}, quote! {}) };

                        return quote! { {
                            #(#pre_stmts)*
                            #mat_prologue
                            #(#slot_pushes)*
                            let __call_result = #lib_mod::#fn_name(ctx, #(#call_args),*)?;
                            #(#slot_pops)*
                            #(#write_backs;)*
                            #mat_epilogue
                            __call_result
                        } };
                    }
                    let (pre_stmts, arg_names) = pre_eval_args(ctx, args);
                    return quote! { { #(#pre_stmts)* #lib_mod::#fn_name(ctx, #(#arg_names),*)? } };
                }
            }
        }
    }

    let obj = codegen_expr(ctx, ma.expression);

    // Check if this is a call on an identifier we know about
    let caller_name = if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(ma.expression) {
        Some(ident.name.clone())
    } else {
        None
    };

    // Get the type string of the object for using-for resolution
    let caller_type = get_expr_type_string(ctx, ma.expression);

    // Check if the member access has a resolved referenced_declaration pointing to
    // a library function. If so, skip built-in member handling and fall through to
    // using-for resolution. This handles cases like `buffer.push(value)` where `push`
    // is a library function (CircularBuffer.push), not the built-in array push.
    let is_library_call = ma.referenced_declaration > 0 && {
        if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(ma.referenced_declaration) {
            // Check if the function lives in a library
            if let Some(ASTNode::ContractDefinition(cd)) = ctx.ast.locate(fd.scope) {
                cd.kind == solc_ast_rs::ContractKind::Library
            } else { false }
        } else { false }
    };

    match ma.member_name.as_str() {
        // Array operations — only for actual array types, not library function calls
        "push" if !is_library_call => {
            if args.is_empty() {
                let base = codegen_base_assign_tokens(ctx, ma.expression);
                let sync = if let Some(slot_expr) = storage_slot_expr_for_array(ctx, ma.expression) {
                    let base_read = codegen_expr(ctx, ma.expression);
                    quote! { array::sync_push_to_storage(ctx, &#base_read, #slot_expr)?; }
                } else { quote! {} };
                return quote! {
                    {
                        let __push_result = array::value_array_push_default(#base);
                        #sync
                        __push_result
                    }
                };
            } else {
                let arg = &args[0];
                let base = codegen_base_assign_tokens(ctx, ma.expression);
                let sync = if let Some(slot_expr) = storage_slot_expr_for_array(ctx, ma.expression) {
                    let base_read = codegen_expr(ctx, ma.expression);
                    quote! { array::sync_push_to_storage(ctx, &#base_read, #slot_expr)?; }
                } else { quote! {} };
                return quote! {
                    {
                        let _ = array::value_array_push(#base, #arg);
                        #sync
                        Value::Default
                    }
                };
            }
        }
        "pop" if !is_library_call => {
            let base = codegen_base_assign_tokens(ctx, ma.expression);
            let sync = if let Some(slot_expr) = storage_slot_expr_for_array(ctx, ma.expression) {
                let base_read = codegen_expr(ctx, ma.expression);
                quote! { array::sync_pop_to_storage(ctx, &#base_read, #slot_expr)?; }
            } else { quote! {} };
            return quote! {
                {
                    let __pop_result = array::value_array_pop(#base)?;
                    #sync
                    __pop_result
                }
            };
        }

        // Address operations — only for non-contract types (address.transfer / address.send).
        // When caller is a contract type (e.g., token.transfer(to, amount)), fall through
        // to the external call path which dispatches via ABI encoding.
        "transfer" if !is_contract_type_string(&caller_type) => {
            if args.is_empty() {
                return quote! { Value::Default };
            }
            let amount = &args[0];
            return quote! { { calls::transfer(ctx, (#obj).to_address(), (#amount).to_u256())?; Value::Default } };
        }
        "send" if !is_contract_type_string(&caller_type) => {
            if args.is_empty() {
                return quote! { Value::Default };
            }
            let amount = &args[0];
            return quote! { calls::send(ctx, (#obj).to_address(), (#amount).to_u256())? };
        }
        "call" | "delegatecall" | "staticcall" => {
            let calldata = if args.is_empty() {
                quote! { Vec::<u8>::new() }
            } else {
                let arg = &args[0];
                quote! { (#arg).to_bytes() }
            };
            let kind = match ma.member_name.as_str() {
                "call" => quote! { calls::CallKind::Call },
                "delegatecall" => quote! { calls::CallKind::DelegateCall },
                "staticcall" => quote! { calls::CallKind::StaticCall },
                _ => unreachable!(),
            };
            // For .call{value: X}(), the value is set on ctx.msg.value by FunctionCallOptions wrapper.
            // For .delegatecall and .staticcall, value is always 0.
            let value_expr = match ma.member_name.as_str() {
                "call" => quote! { ctx.msg.value },
                _ => quote! { U256::ZERO },
            };
            // Route through external_call — the runtime call registry handles self-calls
            let base = ctx.alloc_edge_ids(2);
            let edge_ok = base;
            let edge_err = base + 1;
            return quote! {
                {
                    let __target = (#obj).to_address();
                    let __calldata = #calldata;
                    let __result = match calls::external_call(ctx, #kind, __target, #value_expr, __calldata) {
                        Ok(r) => { ctx.coverage_hit(#edge_ok); r }
                        Err(e) => { ctx.coverage_hit(#edge_err); return Err(e); }
                    };
                    Value::Tuple(vec![
                        Value::Bool(__result.success),
                        Value::Bytes(__result.return_data),
                    ])
                }
            };
        }

        // ABI operations (abi.encode, abi.decode, etc.)
        "encode" if caller_name.as_deref() == Some("abi") => {
            return quote! { Value::Bytes(abi::abi_encode(&[#(#args),*])) };
        }
        "encodePacked" if caller_name.as_deref() == Some("abi") => {
            return quote! { Value::Bytes(abi::abi_encode_packed(&[#(#args),*])) };
        }
        "encodeWithSelector" if caller_name.as_deref() == Some("abi") => {
            if !args.is_empty() {
                let sel = &args[0];
                let rest = &args[1..];
                return quote! {
                    {
                        let __sel_bytes = (#sel).to_fixed_bytes_raw();
                        Value::Bytes(abi::abi_encode_with_selector(
                            [__sel_bytes[0], __sel_bytes[1], __sel_bytes[2], __sel_bytes[3]],
                            &[#(#rest),*],
                        ))
                    }
                };
            } else {
                return quote! { Value::Bytes(vec![]) };
            }
        }
        "encodeWithSignature" if caller_name.as_deref() == Some("abi") => {
            if !args.is_empty() {
                let sig = &args[0];
                let rest = &args[1..];
                return quote! {
                    {
                        let __sel = abi::function_selector(&#sig.to_string_val());
                        Value::Bytes(abi::abi_encode_with_selector(__sel, &[#(#rest),*]))
                    }
                };
            } else {
                return quote! { Value::Bytes(vec![]) };
            }
        }
        "encodeCall" if caller_name.as_deref() == Some("abi") => {
            if args.len() >= 2 {
                let call_args = &args[1];
                // Try to resolve the function reference from the AST to get its selector
                let selector_expr = if _call.arguments.len() >= 1 {
                    resolve_encode_call_selector(ctx, _call.arguments[0])
                } else {
                    None
                };
                let sel_tokens = if let Some(sel) = selector_expr {
                    sel
                } else {
                    // Fallback: evaluate the first arg as a bytes4 value at runtime
                    let func_ref = &args[0];
                    quote! {
                        {
                            let __sel_bytes = (#func_ref).to_fixed_bytes_raw();
                            [__sel_bytes[0], __sel_bytes[1], __sel_bytes[2], __sel_bytes[3]]
                        }
                    }
                };
                return quote! {
                    {
                        let __sel = #sel_tokens;
                        let __args = #call_args;
                        let __spread = match &__args {
                            Value::Tuple(v) => v.clone(),
                            other => vec![other.clone()],
                        };
                        Value::Bytes(abi::abi_encode_with_selector(__sel, &__spread))
                    }
                };
            } else {
                return quote! { Value::Bytes(vec![]) };
            }
        }
        "decode" if caller_name.as_deref() == Some("abi") => {
            return codegen_abi_decode(ctx, &args, _call);
        }

        // String/bytes operations
        "concat" => {
            if caller_name.as_deref() == Some("string") {
                return quote! {
                    {
                        let mut __result = Vec::new();
                        #(
                            __result.extend_from_slice(&(#args).to_bytes());
                        )*
                        Value::String(String::from_utf8_lossy(&__result).into_owned())
                    }
                };
            } else {
                return quote! {
                    {
                        let mut __result = Vec::new();
                        #(
                            __result.extend_from_slice(&(#args).to_bytes());
                        )*
                        Value::Bytes(__result)
                    }
                };
            }
        }

        // Type-level members: type(X).min, type(X).max, etc.
        // Only intercept min/max when there are no call arguments (type member access).
        // With arguments, e.g. x.min(y), it's a using-for library call — fall through.
        "min" | "max" if args.is_empty() => {
            return codegen_type_member(ctx, ma);
        }
        "interfaceId" | "name" | "creationCode" | "runtimeCode" => {
            return codegen_type_member(ctx, ma);
        }

        // UDVT wrap/unwrap
        "wrap" => {
            if args.is_empty() {
                return quote! { Value::Default };
            } else {
                let arg = &args[0];
                return quote! { #arg };
            }
        }
        "unwrap" => {
            if args.is_empty() {
                return quote! { Value::Default };
            } else {
                let arg = &args[0];
                return quote! { #arg };
            }
        }

        _ => {}
    }

    // Check for using-for resolution
    // Pass arg count (obj + call args) to match the correct overload
    let using_for_arg_count = 1 + args.len(); // obj (self) + explicit args
    if let Some(entry) = ctx.resolve_using_for_with_args(&caller_type, &ma.member_name, Some(using_for_arg_count)).cloned() {
        let lib_mod = format_ident!("{}", names::to_rust_struct_name(&entry.library_name));
        // Prefer ma.referenced_declaration for overload resolution — but ONLY if it lives
        // in the same library as the using-for entry. The AST may reference an interface/base
        // contract's version of the function (different nodeId) instead of the library's copy.
        let resolved_fn_id = if ma.referenced_declaration > 0 {
            if let Some(ASTNode::FunctionDefinition(ref_fd)) = ctx.ast.locate(ma.referenced_declaration) {
                // Check if this function is in the same library as the using-for entry
                if let Some(ASTNode::ContractDefinition(cd)) = ctx.ast.locate(ref_fd.scope) {
                    if cd.name == entry.library_name {
                        ma.referenced_declaration
                    } else {
                        entry.function_id
                    }
                } else {
                    entry.function_id
                }
            } else {
                entry.function_id
            }
        } else {
            entry.function_id
        };
        let func_name_str = if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(resolved_fn_id) {
            resolve_cross_contract_fn_name(ctx, resolved_fn_id, fd, &entry.function_name)
        } else {
            names::to_rust_fn_name(&entry.function_name)
        };
        let func_name = format_ident!("{}", func_name_str);

        // Check if the library function's first param is a storage reference
        // or a memory reference type (struct/array). Both need `&mut` pass-by-reference.
        let first_param_is_storage = if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(resolved_fn_id) {
            if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(fd.parameters) {
                if let Some(&first_param_id) = pl.parameters.first() {
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(first_param_id) {
                        var.storage_location == solc_ast_rs::ast::constants::DataLocation::Storage
                            || (var.storage_location == solc_ast_rs::ast::constants::DataLocation::Memory
                                && is_memory_reference_type_str(&var.type_string))
                    } else { false }
                } else { false }
            } else { false }
        } else { false };

        // Compute storage/memory-ref param indices for remaining args (params after the first/receiver).
        // In using-for calls, the first param is the receiver object; the rest map to _call.arguments.
        let remaining_storage_indices: std::collections::HashSet<usize> = if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(resolved_fn_id) {
            if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(fd.parameters) {
                pl.parameters.iter().enumerate().skip(1).filter_map(|(i, &param_id)| {
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                        if var.storage_location == solc_ast_rs::ast::constants::DataLocation::Storage
                            || (var.storage_location == solc_ast_rs::ast::constants::DataLocation::Memory
                                && is_memory_reference_type_str(&var.type_string))
                        {
                            return Some(i - 1); // index into _call.arguments (0-based)
                        }
                    }
                    None
                }).collect()
            } else { std::collections::HashSet::new() }
        } else { std::collections::HashSet::new() };

        if first_param_is_storage {
            // Generate slot tracking for using-for storage param calls
            let (slot_pushes, slot_pops) = generate_storage_slot_tracking_using_for(
                ctx, resolved_fn_id, ma.expression, &_call.arguments,
            );
            let do_materialize = !ctx.in_library && is_state_var_expr(ctx, ma.expression) && callee_uses_assembly(ctx, resolved_fn_id);
            let (mat_prologue, mat_epilogue) = if do_materialize {
                generate_materialize_reconcile_wrap(ctx)
            } else { (quote! {}, quote! {}) };

            // Pre-eval remaining args with storage awareness
            let (pre_stmts, arg_names, write_backs): (Vec<TokenStream>, Vec<TokenStream>, Vec<TokenStream>) = if !remaining_storage_indices.is_empty() {
                pre_eval_args_with_storage(ctx, &args, &_call.arguments, &remaining_storage_indices)
            } else {
                let (ps, an) = pre_eval_args(ctx, &args);
                (ps, an.into_iter().map(|a| quote! { #a }).collect(), vec![])
            };

            // Pass object as &mut reference (storage parameter).
            // Check if the expression is a simple state var (self.field) or something more complex.
            let is_simple_field = matches!(
                ctx.ast.locate(ma.expression),
                Some(ASTNode::Identifier(ident)) if ctx.is_state_var(ident.referenced_declaration) || ctx.is_storage_param(ident.referenced_declaration)
            );
            if is_simple_field {
                let obj_ref = codegen_base_assign_tokens(ctx, ma.expression);
                return quote! { {
                    #(#pre_stmts)*
                    #mat_prologue
                    #(#slot_pushes)*
                    let __uf_result = #lib_mod::#func_name(ctx, #obj_ref, #(#arg_names),*)?;
                    #(#slot_pops)*
                    #(#write_backs;)*
                    #mat_epilogue
                    __uf_result
                } };
            } else {
                // Complex expression (chained calls, etc.) — pre-eval into a temp var
                // After the call, write back the modified object to its original location
                let writeback = generate_writeback(ctx, ma.expression, quote! { __using_for_obj });
                // When materializing and object is from mapping access, reconstruct from flat storage
                let recon = if do_materialize {
                    generate_storage_reconstruction(ctx, ma.expression)
                } else { quote! {} };
                if let Some(wb) = writeback {
                    return quote! { {
                        let mut __using_for_obj = #obj;
                        #(#pre_stmts)*
                        #mat_prologue
                        #recon
                        #(#slot_pushes)*
                        let __uf_result = #lib_mod::#func_name(ctx, &mut __using_for_obj, #(#arg_names),*)?;
                        #(#slot_pops)*
                        #wb;
                        #(#write_backs;)*
                        #mat_epilogue
                        __uf_result
                    } };
                } else {
                    return quote! { {
                        let mut __using_for_obj = #obj;
                        #(#pre_stmts)*
                        #mat_prologue
                        #recon
                        #(#slot_pushes)*
                        let __uf_result = #lib_mod::#func_name(ctx, &mut __using_for_obj, #(#arg_names),*)?;
                        #(#slot_pops)*
                        #(#write_backs;)*
                        #mat_epilogue
                        __uf_result
                    } };
                }
            }
        } else {
            // Library function: first arg is the object by value, rest are the call args
            let all_args: Vec<TokenStream> = std::iter::once(obj.clone()).chain(args.iter().cloned()).collect();
            // Build full storage indices (shift remaining by +1 to account for the obj being arg 0)
            let all_storage_indices: std::collections::HashSet<usize> = remaining_storage_indices.iter().map(|i| i + 1).collect();
            if !all_storage_indices.is_empty() {
                let all_arg_ids: Vec<NodeId> = std::iter::once(ma.expression).chain(_call.arguments.iter().copied()).collect();
                let (pre_stmts, call_args, write_backs) = pre_eval_args_with_storage(ctx, &all_args, &all_arg_ids, &all_storage_indices);
                return quote! { {
                    #(#pre_stmts)*
                    let __uf_result = #lib_mod::#func_name(ctx, #(#call_args),*)?;
                    #(#write_backs;)*
                    __uf_result
                } };
            }
            let (pre_stmts, arg_names) = pre_eval_args(ctx, &all_args);
            return quote! { { #(#pre_stmts)* #lib_mod::#func_name(ctx, #(#arg_names),*)? } };
        }
    }

    // Check for this.foo() — external self-call through dispatch
    if caller_name.as_deref() == Some("this") {
        let selector_expr = if ma.referenced_declaration > 0 {
            if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(ma.referenced_declaration) {
                selector_tokens_for_fd(ctx, &fd)
            } else {
                let sig = format!("{}()", &ma.member_name);
                quote! { abi::function_selector(#sig) }
            }
        } else {
            let sig = format!("{}()", &ma.member_name);
            quote! { abi::function_selector(#sig) }
        };
        // Decode result: build_return_decode_tokens expects `__result` with `.return_data`
        // so we construct a compatible binding from dispatch's Vec<u8> return.
        let decode_tokens = build_return_decode_tokens(ctx, ma.referenced_declaration);
        return quote! {
            {
                let __calldata = abi::abi_encode_with_selector(
                    #selector_expr,
                    &[#(#args),*],
                );
                let __raw = self.dispatch(ctx, &__calldata)?;
                let __result = calls::CallResult { success: true, return_data: __raw };
                #decode_tokens
            }
        };
    }

    // Check for super.foo() calls
    if caller_name.as_deref() == Some("super") {
        if let Some(derived_id) = ctx.current_contract_id {
            // Use codegen_source_contract_id to know which base we're generating code for.
            // super resolves to the next contract after the SOURCE contract in the
            // most-derived contract's C3 linearization.
            let current_id = ctx.codegen_source_contract_id.unwrap_or(derived_id);
            if let Some(super_id) = crate::inheritance::resolve_super_contract(ctx.ast, derived_id, current_id, &ma.member_name) {
                // Find the actual function node in the super contract.
                // Use parameter type matching for overload disambiguation.
                let param_types: Vec<String> = if ma.referenced_declaration > 0 {
                    if let Some(ASTNode::FunctionDefinition(ref_fd)) = ctx.ast.locate(ma.referenced_declaration) {
                        if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(ref_fd.parameters) {
                            pl.parameters.iter().filter_map(|&pid| {
                                if let Some(ASTNode::VariableDeclaration(v)) = ctx.ast.locate(pid) {
                                    Some(v.type_string.clone())
                                } else {
                                    None
                                }
                            }).collect()
                        } else { vec![] }
                    } else { vec![] }
                } else { vec![] };
                let super_fn_id = if param_types.is_empty() {
                    crate::inheritance::find_function_in_contract(ctx.ast, super_id, &ma.member_name)
                } else {
                    crate::inheritance::find_function_in_contract_with_params(ctx.ast, super_id, &ma.member_name, &param_types)
                };
                // Check if this function is the most-derived version in the derived contract
                let resolved = crate::inheritance::resolve_functions(ctx.ast, derived_id);
                let is_most_derived = super_fn_id.map_or(false, |fid| {
                    resolved.iter().any(|r| r.node_id == fid && r.is_most_derived)
                });
                if is_most_derived {
                    // Call the most-derived version — use overloaded_fn_names if available
                    let method_name = super_fn_id
                        .and_then(|fid| ctx.overloaded_fn_names.get(&fid).cloned())
                        .unwrap_or_else(|| names::to_rust_fn_name(&ma.member_name));
                    let method = format_ident!("{}", method_name);
                    return quote! { self.#method(ctx, #(#args),*)? };
                } else {
                    // Find the mangled name by looking up which contract the resolved function
                    // actually gets mangled under (uses nodeId for disambiguation)
                    let mangled_name = super_fn_id.and_then(|fid| {
                        resolved.iter().find(|r| r.node_id == fid).map(|r| {
                            names::mangled_fn_name_with_id(&r.from_contract, &r.name, r.node_id)
                        })
                    });
                    if let Some(mn) = mangled_name {
                        let mangled = format_ident!("{}", mn);
                        return quote! { self.#mangled(ctx, #(#args),*)? };
                    }
                    // Fall through to default mangling with super_fn_id
                    if let Some(fid) = super_fn_id {
                        if let Some(ASTNode::ContractDefinition(super_c)) = ctx.ast.locate(super_id) {
                            let mangled = format_ident!("{}", names::mangled_fn_name_with_id(&super_c.name, &ma.member_name, fid));
                            return quote! { self.#mangled(ctx, #(#args),*)? };
                        }
                    }
                }
            }
            // Fallback: just use mangled name with first base
            let mangled = format_ident!("__super_{}", names::to_rust_fn_name(&ma.member_name));
            return quote! { self.#mangled(ctx, #(#args),*)? };
        }
    }

    // Default: treat as internal method call on self
    // Check if this function is overloaded and needs a mangled name
    let method_name = if ma.referenced_declaration > 0 {
        ctx.resolve_fn_name(ma.referenced_declaration, &ma.member_name)
    } else {
        names::to_rust_fn_name(&ma.member_name)
    };
    let method = format_ident!("{}", method_name);

    // Check if this is a call on a contract reference (external call)
    // Two detection methods: (1) identifier resolves to ContractDefinition, (2) type_string is a contract type
    let mut is_external = false;
    let mut is_explicit_base_call = false;
    let mut base_contract_name: Option<String> = None;

    if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(ma.expression) {
        if ident.referenced_declaration > 0 {
            if let Some(ASTNode::ContractDefinition(cd)) = ctx.ast.locate(ident.referenced_declaration) {
                // Check if this contract is a base of the current contract (explicit base call: A.foo())
                if let Some(derived_id) = ctx.current_contract_id {
                    if crate::inheritance::is_in_linearization(ctx.ast, derived_id, ident.referenced_declaration)
                        && ident.referenced_declaration != derived_id
                    {
                        is_explicit_base_call = true;
                        base_contract_name = Some(cd.name.clone());
                    } else {
                        is_external = true;
                    }
                } else {
                    is_external = true;
                }
            } else {
                is_external = is_contract_type_string(&caller_type);
            }
        } else {
            is_external = is_contract_type_string(&caller_type);
        }
    } else {
        // For non-identifier bases (e.g., function return values), check type_string
        is_external = is_contract_type_string(&caller_type);
    };

    // Explicit base call: A.foo(args) → self.__A_foo_nodeId(ctx, args)
    if is_explicit_base_call {
        // Use mangled_fn_names if the referenced function ID is known
        if ma.referenced_declaration > 0 {
            if let Some(mangled) = ctx.mangled_fn_names.get(&ma.referenced_declaration) {
                let mangled_ident = format_ident!("{}", mangled);
                return quote! { self.#mangled_ident(ctx, #(#args),*)? };
            }
        }
        if let Some(base_name) = base_contract_name {
            let mangled = format_ident!("{}", names::mangled_fn_name_with_id(&base_name, &ma.member_name, ma.referenced_declaration));
            return quote! { self.#mangled(ctx, #(#args),*)? };
        }
    }

    if is_external {
        // Use pre-computed selector when available (handles struct tuple types)
        let selector_expr = if ma.referenced_declaration > 0 {
            if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(ma.referenced_declaration) {
                selector_tokens_for_fd(ctx, &fd)
            } else {
                let sig = build_signature_from_call_args(ctx, &ma.member_name, _call);
                quote! { abi::function_selector(#sig) }
            }
        } else {
            let sig = build_signature_from_call_args(ctx, &ma.member_name, _call);
            quote! { abi::function_selector(#sig) }
        };

        // Build return data decode based on the function's return parameters
        let decode_tokens = build_return_decode_tokens(ctx, ma.referenced_declaration);

        // Consume pending_call_value if set by FunctionCallOptions wrapper
        let call_value_expr = if let Some(val) = ctx.pending_call_value.take() {
            val
        } else {
            quote! { U256::ZERO }
        };

        let base = ctx.alloc_edge_ids(2);
        let edge_ok = base;
        let edge_err = base + 1;
        return quote! {
            {
                // Pre-evaluate target and args to avoid double mutable borrow of ctx
                let __target = (#obj).to_address();
                let __calldata = abi::abi_encode_with_selector(
                    #selector_expr,
                    &[#(#args),*],
                );
                let __result = match calls::external_call(
                    ctx,
                    calls::CallKind::Call,
                    __target,
                    #call_value_expr,
                    __calldata,
                ) {
                    Ok(r) => { ctx.coverage_hit(#edge_ok); r }
                    Err(e) => { ctx.coverage_hit(#edge_err); return Err(e); }
                };
                if !__result.success {
                    return Err(Revert::raw(__result.return_data));
                }
                #decode_tokens
            }
        };
    }

    if ctx.in_library {
        quote! { #method(ctx, #(#args),*)? }
    } else {
        quote! { self.#method(ctx, #(#args),*)? }
    }
}

/// Generate ABI decode with type awareness.
/// Extracts type strings from the second argument (a TupleExpression of type name expressions)
/// and generates code that calls abi::parse_abi_type + abi::abi_decode at runtime.
/// For struct types, wraps the decoded tuple in Value::Struct with field names.
fn codegen_abi_decode(ctx: &mut CodegenCtx, args: &[TokenStream], call: &FunctionCall) -> TokenStream {
    if args.is_empty() {
        return quote! { Value::Default };
    }
    let data = &args[0];

    // Try to extract type info from the AST's second argument
    let type_infos = if call.arguments.len() >= 2 {
        extract_decode_type_info(ctx, call.arguments[1])
    } else {
        vec![]
    };

    if !type_infos.is_empty() {
        // Generate code with proper type-aware decoding
        let type_parse_tokens: Vec<TokenStream> = type_infos.iter().map(|info| {
            let ts = &info.abi_type;
            quote! { abi::parse_abi_type(#ts).unwrap_or(abi::AbiType::Uint(256)) }
        }).collect();

        // Check if any decoded types are structs that need field-name wrapping
        let has_struct_wrapping = type_infos.iter().any(|info| info.struct_fields.is_some());

        if has_struct_wrapping && type_infos.len() == 1 {
            // Single struct decode: wrap in Value::Struct with field names
            if let Some(ref field_names) = type_infos[0].struct_fields {
                let wrap_code: Vec<TokenStream> = field_names.iter().enumerate().map(|(i, name)| {
                    quote! { __map.insert(#name, __tup.tuple_get(#i)); }
                }).collect();
                return quote! {
                    {
                        let __types: Vec<abi::AbiType> = vec![#(#type_parse_tokens),*];
                        let __values = abi::abi_decode(&(#data).to_bytes(), &__types)?;
                        let __decoded = if __values.len() == 1 {
                            __values.into_iter().next().unwrap()
                        } else if __values.is_empty() {
                            Value::Default
                        } else {
                            Value::Tuple(__values)
                        };
                        // Wrap decoded tuple into Value::Struct with field names
                        let __tup = __decoded;
                        let mut __map = IndexMap::new();
                        #(#wrap_code)*
                        Value::Struct(__map)
                    }
                };
            }
        }

        // Default: no struct wrapping needed (or multi-value decode with mixed types)
        quote! {
            {
                let __types: Vec<abi::AbiType> = vec![#(#type_parse_tokens),*];
                let __values = abi::abi_decode(&(#data).to_bytes(), &__types)?;
                if __values.len() == 1 {
                    __values.into_iter().next().unwrap()
                } else if __values.is_empty() {
                    Value::Default
                } else {
                    Value::Tuple(__values)
                }
            }
        }
    } else {
        // Fallback: decode as raw uint256 words
        quote! {
            {
                let __data = (#data).to_bytes();
                let __num_words = __data.len() / 32;
                let mut __values = Vec::with_capacity(__num_words);
                for __i in 0..__num_words {
                    let __offset = __i * 32;
                    let __word = &__data[__offset..__offset + 32];
                    __values.push(Value::uint(256, U256::from_be_slice(__word)));
                }
                if __values.len() == 1 {
                    __values.into_iter().next().unwrap()
                } else {
                    Value::Tuple(__values)
                }
            }
        }
    }
}

/// Info about a decoded type: the ABI type string plus optional struct field names.
struct DecodeTypeInfo {
    abi_type: String,
    /// If this type is a struct, the field names in order.
    struct_fields: Option<Vec<String>>,
}

/// Extract Solidity type info from an abi.decode type tuple argument.
/// The second arg to abi.decode is typically a TupleExpression containing
/// ElementaryTypeNameExpressions or other type name nodes.
/// Returns both ABI type strings and struct field names (when applicable).
fn extract_decode_type_info(ctx: &CodegenCtx, node_id: NodeId) -> Vec<DecodeTypeInfo> {
    let mut types = Vec::new();

    match ctx.ast.locate(node_id) {
        Some(ASTNode::TupleExpression(te)) => {
            for component in &te.components {
                if let Some(comp_id) = component {
                    if let Some(info) = extract_single_type_info(ctx, *comp_id) {
                        types.push(info);
                    }
                }
            }
        }
        // Single type (not wrapped in tuple)
        _ => {
            if let Some(info) = extract_single_type_info(ctx, node_id) {
                types.push(info);
            }
        }
    }

    types
}

/// Extract a single Solidity type string from a type name expression node.
/// For struct types, resolves to a tuple of the struct's field types (e.g. "(uint16,uint32,uint32,uint32)").
fn extract_single_type_info(ctx: &CodegenCtx, node_id: NodeId) -> Option<DecodeTypeInfo> {
    let raw_ts = match ctx.ast.locate(node_id) {
        Some(ASTNode::ElementaryTypeNameExpression(etne)) => {
            let ts = &etne.expr.type_string;
            if ts.starts_with("type(") && ts.ends_with(')') {
                ts[5..ts.len()-1].to_string()
            } else {
                ts.clone()
            }
        }
        Some(ASTNode::Identifier(ident)) => {
            let ts = &ident.expr.type_string;
            if ts.starts_with("type(") && ts.ends_with(')') {
                ts[5..ts.len()-1].to_string()
            } else {
                ts.clone()
            }
        }
        _ => return None,
    };

    // If this is a struct type, resolve to ABI tuple AND capture field names
    if raw_ts.contains("struct ") {
        if let Some((field_names, field_types)) = resolve_struct_type_fields(ctx, &raw_ts) {
            let abi_type = format!("({})", field_types.join(","));
            return Some(DecodeTypeInfo {
                abi_type,
                struct_fields: Some(field_names),
            });
        }
    }

    Some(DecodeTypeInfo {
        abi_type: raw_ts,
        struct_fields: None,
    })
}

/// Resolve a struct type_string like "struct Foo.Bar storage pointer" to an ABI tuple
/// like "(uint16,uint32,uint32,uint32)" by looking up the struct definition.
fn resolve_struct_to_abi_tuple(ctx: &CodegenCtx, type_str: &str) -> Option<String> {
    let (_, types) = resolve_struct_type_fields(ctx, type_str)?;
    Some(format!("({})", types.join(",")))
}

/// Resolve a struct type_string to its field names and ABI types.
/// Returns (field_names, field_abi_types) or None if not found.
fn resolve_struct_type_fields(ctx: &CodegenCtx, type_str: &str) -> Option<(Vec<String>, Vec<String>)> {
    // Extract struct name: "struct ContractName.StructName storage pointer" → "ContractName.StructName"
    let struct_part = type_str
        .strip_prefix("struct ")?;
    let struct_name = struct_part
        .split_whitespace()
        .next()
        .unwrap_or(struct_part);

    // Find struct definition in AST
    for (_id, node) in ctx.ast.iter() {
        if let ASTNode::StructDefinition(sd) = node {
            let fq_name = format!("{}.{}",
                ctx.ast.locate(sd.scope)
                    .map(|n| match n {
                        ASTNode::ContractDefinition(c) => c.name.as_str(),
                        _ => "",
                    })
                    .unwrap_or(""),
                sd.name
            );
            if fq_name == struct_name || sd.name == struct_name {
                let mut field_names = Vec::new();
                let mut field_types = Vec::new();
                for &member_id in &sd.members {
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(member_id) {
                        field_names.push(var.name.clone());
                        let field_ts = &var.type_string;
                        let clean = field_ts
                            .replace(" storage ref", "")
                            .replace(" storage pointer", "")
                            .replace(" memory", "")
                            .replace(" calldata", "");
                        if clean.contains("struct ") {
                            if let Some(tuple) = resolve_struct_to_abi_tuple(ctx, &clean) {
                                field_types.push(tuple);
                            } else {
                                field_types.push("uint256".to_string());
                            }
                        } else {
                            field_types.push(clean.trim().to_string());
                        }
                    }
                }
                if !field_names.is_empty() {
                    return Some((field_names, field_types));
                }
            }
        }
    }
    None
}

/// Check if a node is a FunctionCall to a custom error, and if so, generate
/// the Revert::Custom encoding tokens. Used for `require(cond, CustomError(...))`.
fn codegen_require_custom_error(ctx: &mut CodegenCtx, node_id: NodeId) -> Option<TokenStream> {
    let call = match ctx.ast.locate(node_id) {
        Some(ASTNode::FunctionCall(fc)) => fc.clone(),
        _ => return None,
    };

    // Check if the expression references an ErrorDefinition
    let ref_id = match ctx.ast.locate(call.expression) {
        Some(ASTNode::Identifier(ident)) => ident.referenced_declaration,
        Some(ASTNode::IdentifierPath(ip)) => ip.referenced_declaration,
        Some(ASTNode::MemberAccess(ma)) => ma.referenced_declaration,
        _ => return None,
    };

    if ref_id <= 0 {
        return None;
    }

    let error_sig = match ctx.build_error_signature(ref_id) {
        Some(sig) => sig,
        None => return None,
    };

    let error_args: Vec<TokenStream> = call.arguments.iter().map(|&a| codegen_expr(ctx, a)).collect();

    Some(quote! {
        abi::encode_custom_error(#error_sig, &[#(#error_args),*])
    })
}

fn codegen_function_call_options(ctx: &mut CodegenCtx, opts: &FunctionCallOptions) -> TokenStream {
    let inner = codegen_expr(ctx, opts.expression);

    let mut has_value = false;
    let mut value_expr = quote! { U256::ZERO };

    for (name, &opt_id) in &opts.options {
        if name == "value" {
            let val = codegen_expr(ctx, opt_id);
            value_expr = quote! { (#val).to_u256() };
            has_value = true;
        }
    }

    if has_value {
        quote! {
            {
                let __saved_value = ctx.msg.value;
                ctx.msg.value = #value_expr;
                let __result = #inner;
                ctx.msg.value = __saved_value;
                __result
            }
        }
    } else {
        inner
    }
}

/// Resolve a function name for a cross-contract or library function call.
/// Uses `{name}_{nodeId}` naming to match function definitions.
fn resolve_cross_contract_fn_name(ctx: &CodegenCtx, fn_node_id: NodeId, _fd: &FunctionDefinition, _base_name: &str) -> String {
    // First check current contract's overload map
    if let Some(name) = ctx.overloaded_fn_names.get(&fn_node_id) {
        return name.clone();
    }
    // Look up the function's declaring contract and compute overload names from there.
    // The referenced fn_node_id might differ from the declaring contract's copy (e.g.,
    // interface vs library), so find the actual contract that contains the codegen'd function.
    if let Some(ASTNode::ContractDefinition(cd)) = ctx.ast.locate(_fd.scope) {
        let overloads = crate::codegen::resolve_overload_names(ctx.ast, &cd.children);
        if let Some(name) = overloads.get(&fn_node_id) {
            return name.clone();
        }
    }
    // Compute nodeId-based name directly, matching resolve_overload_names()
    format!("{}_{}", crate::names::to_rust_fn_name(&_fd.name), fn_node_id)
}

fn codegen_member_access(ctx: &mut CodegenCtx, ma: &MemberAccess) -> TokenStream {
    // Check if referenced_declaration is an EnumValue (e.g., .Floor, .Ceil)
    // before evaluating the base expression, to generate Value::Enum(path::Member)
    if ma.referenced_declaration > 0 {
        if let Some(ASTNode::EnumValue(ev)) = ctx.ast.locate(ma.referenced_declaration) {
            let member = format_ident!("{}", &ev.name);
            // Find the parent EnumDefinition and its parent ContractDefinition
            // to build a full module path like ContractName::EnumName::Value
            if let Some(parent_id) = ctx.ast.locate(ma.referenced_declaration).and_then(|n| n.parent_id()) {
                if let Some(ASTNode::EnumDefinition(ed)) = ctx.ast.locate(parent_id) {
                    let enum_mod = format_ident!("{}", names::to_rust_ident(&ed.name));
                    // Check if the enum is inside a library (wrapping module) in a different contract
                    if let Some(contract_parent) = ctx.ast.locate(parent_id).and_then(|n| n.parent_id()) {
                        if let Some(ASTNode::ContractDefinition(cd)) = ctx.ast.locate(contract_parent) {
                            if ctx.current_contract_id != Some(contract_parent)
                                && cd.kind == solc_ast_rs::ContractKind::Library
                            {
                                let contract_mod = format_ident!("{}", names::to_rust_ident(&cd.name));
                                return quote! { Value::Enum(#contract_mod::#enum_mod::#member) };
                            }
                        }
                    }
                    return quote! { Value::Enum(#enum_mod::#member) };
                }
            }
            // Fallback: evaluate base expression as module path
            let base = codegen_expr(ctx, ma.expression);
            return quote! { Value::Enum(#base::#member) };
        }
    }

    let obj = codegen_expr_borrow(ctx, ma.expression);

    // Check if the base is a library/contract/interface identifier — cross-library access or function selector
    if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(ma.expression) {
        let ref_id = ident.referenced_declaration;
        if ref_id > 0 {
            if let Some(ASTNode::ContractDefinition(cd)) = ctx.ast.locate(ref_id) {
                if cd.kind == solc_ast_rs::ContractKind::Library {
                    let lib_mod = format_ident!("{}", names::to_rust_struct_name(&cd.name));
                    // Check if member is a constant variable
                    if ma.referenced_declaration > 0 {
                        if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(ma.referenced_declaration) {
                            if var.constant {
                                let const_name = format_ident!("{}", &var.name);
                                return quote! { #lib_mod::#const_name() };
                            }
                        }
                        // Check if member is a function (used as a value/reference)
                        if let Some(ASTNode::FunctionDefinition(target_fd)) = ctx.ast.locate(ma.referenced_declaration) {
                            let fn_name_str = resolve_cross_contract_fn_name(ctx, ma.referenced_declaration, &target_fd, &ma.member_name);
                            let fn_name = format_ident!("{}", fn_name_str);
                            // If the type_string is a function type, wrap as Value::function()
                            if ma.expr.type_string.starts_with("function ") {
                                let fn_args = gen_fn_ptr_args(ctx, &target_fd);
                                return quote! { Value::function(|ctx, args| #lib_mod::#fn_name(ctx, #(#fn_args),*)) };
                            }
                            return quote! { #lib_mod::#fn_name };
                        }
                        // Check if member is an error definition
                        if let Some(ASTNode::ErrorDefinition(err)) = ctx.ast.locate(ma.referenced_declaration) {
                            let const_name = format_ident!("ERROR_{}", err.name.to_uppercase());
                            return quote! { #lib_mod::#const_name };
                        }
                        // Check if member is an enum definition (e.g., Math.Rounding)
                        // Return the module path so .Floor access works as Math::Rounding::Floor
                        if let Some(ASTNode::EnumDefinition(_)) = ctx.ast.locate(ma.referenced_declaration) {
                            let enum_mod = format_ident!("{}", names::to_rust_ident(&ma.member_name));
                            return quote! { #lib_mod::#enum_mod };
                        }
                    }
                    // Generic fallback: treat as module-level access
                    let member = format_ident!("{}", names::to_rust_fn_name(&ma.member_name));
                    return quote! { #lib_mod::#member };
                }

                // Interface/contract function selector reference (e.g., IERC20.transfer)
                // When accessing a function member on a type reference, generate the function selector
                if ma.referenced_declaration > 0 {
                    if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(ma.referenced_declaration) {
                        // Use pre-computed selector from the AST if available
                        if let Some(sel) = &fd.selector {
                            let b0 = sel[0];
                            let b1 = sel[1];
                            let b2 = sel[2];
                            let b3 = sel[3];
                            return quote! {
                                Value::FixedBytes {
                                    size: 4,
                                    val: {
                                        let mut v = [0u8; 32];
                                        v[0] = #b0; v[1] = #b1; v[2] = #b2; v[3] = #b3;
                                        v
                                    }
                                }
                            };
                        }
                        // Fallback: compute from function signature
                        let sig = build_function_signature(ctx, &fd);
                        return quote! {
                            Value::FixedBytes {
                                size: 4,
                                val: {
                                    let sel = abi::function_selector(#sig);
                                    let mut v = [0u8; 32];
                                    v[..4].copy_from_slice(&sel);
                                    v
                                }
                            }
                        };
                    }
                }
            }
        }
    }

    // Check for known member patterns
    if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(ma.expression) {
        match ident.name.as_str() {
            "msg" => match ma.member_name.as_str() {
                "sender" => return quote! { ctx.msg_sender() },
                "value" => return quote! { ctx.msg_value() },
                "data" => return quote! { Value::Bytes(ctx.msg.data.clone()) },
                "sig" => return quote! { Value::FixedBytes { size: 4, val: { let mut v = [0u8;32]; v[..4].copy_from_slice(&ctx.msg.sig); v } } },
                _ => {}
            },
            "block" => match ma.member_name.as_str() {
                "timestamp" => return quote! { ctx.block_timestamp() },
                "number" => return quote! { ctx.block_number() },
                "chainid" => return quote! { ctx.block_chainid() },
                "coinbase" => return quote! { Value::Address(ctx.block.coinbase) },
                "basefee" => return quote! { Value::Uint { bits: 256, val: ctx.block.basefee } },
                "gaslimit" => return quote! { Value::Uint { bits: 256, val: ctx.block.gaslimit } },
                "prevrandao" | "difficulty" => return quote! { Value::Uint { bits: 256, val: ctx.block.prevrandao } },
                "blobbasefee" => return quote! { Value::Uint { bits: 256, val: ctx.block.blobbasefee } },
                _ => {}
            },
            "tx" => match ma.member_name.as_str() {
                "origin" => return quote! { ctx.tx_origin() },
                "gasprice" => return quote! { Value::Uint { bits: 256, val: ctx.tx.gasprice } },
                _ => {}
            },
            _ => {}
        }

        // Check if the identifier resolves to an EnumDefinition — enum member access
        let ref_id = ident.referenced_declaration;
        if ref_id > 0 {
            if let Some(ASTNode::EnumDefinition(ed)) = ctx.ast.locate(ref_id) {
                let mod_name = format_ident!("{}", names::to_rust_ident(&ed.name));
                let member = format_ident!("{}", &ma.member_name);
                // Check if the enum is inside a library (wrapping module) in a different contract
                if let Some(contract_parent) = ctx.ast.locate(ref_id).and_then(|n| n.parent_id()) {
                    if let Some(ASTNode::ContractDefinition(cd)) = ctx.ast.locate(contract_parent) {
                        if ctx.current_contract_id != Some(contract_parent)
                            && cd.kind == solc_ast_rs::ContractKind::Library
                        {
                            let contract_mod = format_ident!("{}", names::to_rust_ident(&cd.name));
                            return quote! { Value::Enum(#contract_mod::#mod_name::#member) };
                        }
                    }
                }
                return quote! { Value::Enum(#mod_name::#member) };
            }
        }
    }

    // type(T).min / type(T).max / type(T).interfaceId / type(T).name — detect type() expression
    if matches!(ma.member_name.as_str(), "min" | "max" | "interfaceId" | "name" | "creationCode" | "runtimeCode") {
        let type_str = &ma.expr.type_string;
        // Check if the base expression is a type() call — for type(X).interfaceId the
        // MemberAccess type_string is "bytes4", but the base FunctionCall is type(contract X)
        let is_type_call = match ctx.ast.locate(ma.expression) {
            Some(ASTNode::FunctionCall(fc)) => {
                // Check if the callee is the builtin "type" function
                fc.expr.type_string.contains("type(") ||
                matches!(ctx.ast.locate(fc.expression), Some(ASTNode::Identifier(id)) if id.name == "type")
            }
            _ => false,
        };
        if type_str.contains("uint") || type_str.contains("int") || type_str.contains("type(") || is_type_call {
            return codegen_type_member(ctx, ma);
        }
    }

    // Check if the base expression is a plain struct type (not an array of structs).
    // Struct fields like .balance, .code, .codehash must not be confused with
    // Solidity's address built-in members.
    let base_type_is_plain_struct = expr_type_string(ctx, ma.expression)
        .map(|ts| {
            let trimmed = ts.trim();
            // Must start with "struct " AND not be an array (no "[]")
            // AND not contain " mapping(" — plain struct only
            trimmed.starts_with("struct ")
                && !trimmed.contains("[]")
                && !trimmed.contains(" mapping(")
        })
        .unwrap_or(false);

    // .length on arrays/bytes
    match ma.member_name.as_str() {
        "length" if !base_type_is_plain_struct => {
            return quote! {
                match &#obj {
                    Value::Array(a) => Value::uint(256, U256::from(a.len())),
                    Value::Bytes(b) => Value::uint(256, U256::from(b.len())),
                    Value::String(s) => Value::uint(256, U256::from(s.len())),
                    // Memory-backed array: value is a pointer (uint) to [length][elem0]...
                    // Read length from ctx.mem at the pointer address.
                    Value::Uint { val, .. } if !val.is_zero() => {
                        Value::uint(256, yul_ops::mload(&mut ctx.mem, *val))
                    }
                    _ => Value::uint(256, U256::ZERO),
                }
            };
        }
        "balance" if !base_type_is_plain_struct => {
            return quote! { Value::uint(256, ctx.balance_of(&(#obj).to_address())) };
        }
        "code" if !base_type_is_plain_struct => {
            return quote! { Value::Bytes(ctx.code_bytes((#obj).to_address()).to_vec()) };
        }
        "codehash" if !base_type_is_plain_struct => {
            return quote! {
                {
                    let __code = ctx.code_bytes((#obj).to_address());
                    if __code.is_empty() {
                        // Empty account: return zero hash (no code deployed)
                        Value::FixedBytes { size: 32, val: [0u8; 32] }
                    } else {
                        Value::FixedBytes { size: 32, val: alloy_primitives::keccak256(__code).0 }
                    }
                }
            };
        }
        "selector" if !base_type_is_plain_struct => {
            // Try to resolve the function's selector from the base expression
            let ref_decl = match ctx.ast.locate(ma.expression) {
                Some(ASTNode::MemberAccess(inner_ma)) => inner_ma.referenced_declaration,
                Some(ASTNode::Identifier(id)) => id.referenced_declaration,
                _ => 0,
            };
            if ref_decl > 0 {
                if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(ref_decl) {
                    let sel = selector_tokens_for_fd(ctx, &fd);
                    return quote! {
                        {
                            let __sel = #sel;
                            let mut __val = [0u8; 32];
                            __val[0] = __sel[0];
                            __val[1] = __sel[1];
                            __val[2] = __sel[2];
                            __val[3] = __sel[3];
                            Value::FixedBytes { size: 4, val: __val }
                        }
                    };
                }
            }
            return quote! { Value::FixedBytes { size: 4, val: [0u8; 32] } };
        }
        _ => {}
    }

    // Pure function returning storage pointer: field read → ctx.sload(slot + field_offset)
    if let Some(ASTNode::FunctionCall(_fc)) = ctx.ast.locate(ma.expression) {
        if is_pure_storage_pointer_call(ctx, ma.expression) {
            let slot_expr = codegen_expr(ctx, ma.expression);
            // Compute field offset from the function's return struct type
            let (slot_off, byte_off, size) = compute_storage_pointer_return_field_offset(ctx, ma.expression, &ma.member_name)
                .unwrap_or((0, 0, 32));
            let field_offset_u64 = slot_off;
            let field_bits = (size * 8) as u16;
            if byte_off == 0 && size == 32 {
                return quote! {
                    {
                        let __slot = #slot_expr.to_u256() + U256::from(#field_offset_u64);
                        Value::uint(256u16, ctx.sload(__slot))
                    }
                };
            } else {
                let bit_offset = byte_off * 8;
                let bit_size = size * 8;
                return quote! {
                    {
                        let __slot = #slot_expr.to_u256() + U256::from(#field_offset_u64);
                        let __packed = ctx.sload(__slot);
                        let __mask = if #bit_size >= 256u64 { U256::MAX } else { (U256::from(1u64) << #bit_size as usize) - U256::from(1u64) };
                        let __val = (__packed >> #bit_offset as usize) & __mask;
                        Value::uint(#field_bits, __val)
                    }
                };
            }
        }
    }

    // Storage pointer variable: field read
    // Two cases at runtime:
    //   1. Assembly-derived pointers (e.g. `_unsafeAccess`) hold a slot number (Value::Uint)
    //      → read via ctx.sload(slot + field_offset) with packed field extraction
    //   2. Mapping/array-derived references (e.g. `_roles[id].members[acct]`) hold a Value::Struct
    //      → read via get_field(member_name)
    // We generate a runtime dispatch to handle both cases generically.
    if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(ma.expression) {
        if ctx.is_storage_pointer_var(ident.referenced_declaration) {
            if let Some((slot_off, byte_off, size)) = compute_struct_field_offset_from_expr(ctx, ma) {
                let var_name = format_ident!("{}", crate::names::to_rust_ident(&ident.name));
                let field_name = &ma.member_name;
                let field_offset_u64 = slot_off;
                let field_bits = (size * 8) as u16;
                if byte_off == 0 && size == 32 {
                    return quote! {
                        {
                            match &#var_name {
                                Value::Struct(_) => (#var_name).get_field(#field_name),
                                Value::Default => Value::uint(#field_bits, U256::ZERO),
                                _ => {
                                    let __slot = #var_name.to_u256() + U256::from(#field_offset_u64);
                                    Value::uint(256u16, ctx.sload(__slot))
                                }
                            }
                        }
                    };
                } else {
                    let bit_offset = byte_off * 8;
                    let bit_size = size * 8;
                    return quote! {
                        {
                            match &#var_name {
                                Value::Struct(_) => {
                                    let __v = (#var_name).get_field(#field_name);
                                    if matches!(__v, Value::Default) { Value::uint(#field_bits, U256::ZERO) } else { __v }
                                }
                                Value::Default => Value::uint(#field_bits, U256::ZERO),
                                _ => {
                                    let __slot = #var_name.to_u256() + U256::from(#field_offset_u64);
                                    let __packed = ctx.sload(__slot);
                                    let __mask = if #bit_size >= 256u64 { U256::MAX } else { (U256::from(1u64) << #bit_size as usize) - U256::from(1u64) };
                                    let __val = (__packed >> #bit_offset as usize) & __mask;
                                    Value::uint(#field_bits, __val)
                                }
                            }
                        }
                    };
                }
            }
        }
    }

    // Struct field access — use get_field for Value::Struct
    let member = &ma.member_name;
    quote! {
        (#obj).get_field(#member)
    }
}

/// Generate code for type(X).min, type(X).max, type(X).interfaceId.
fn codegen_type_member(ctx: &mut CodegenCtx, ma: &MemberAccess) -> TokenStream {
    match ma.member_name.as_str() {
        "max" => {
            let type_str = &ma.expr.type_string;
            if type_str.contains("uint") {
                let bits = extract_bits_from_type(type_str);
                if bits == 256 {
                    quote! { Value::uint(256, U256::MAX) }
                } else {
                    let bits_u16 = bits;
                    quote! { Value::uint(#bits_u16, (U256::from(1u64) << #bits_u16) - U256::from(1u64)) }
                }
            } else if type_str.contains("int") {
                let bits = extract_bits_from_type(type_str);
                let bits_u16 = bits;
                quote! { Value::int(#bits_u16, I256::from_raw((U256::from(1u64) << (#bits_u16 - 1)) - U256::from(1u64))) }
            } else {
                quote! { Value::Default }
            }
        }
        "min" => {
            let type_str = &ma.expr.type_string;
            if type_str.contains("uint") {
                let bits = extract_bits_from_type(type_str);
                quote! { Value::uint(#bits, U256::ZERO) }
            } else if type_str.contains("int") {
                let bits = extract_bits_from_type(type_str);
                let bits_u16 = bits;
                quote! { Value::int(#bits_u16, I256::from_raw(U256::from(1u64) << (#bits_u16 - 1)).wrapping_neg()) }
            } else {
                quote! { Value::Default }
            }
        }
        "interfaceId" => {
            if let Some(interface_id) = extract_type_arg_contract_id(ctx, ma) {
                let iface_id_bytes = compute_interface_id(ctx, interface_id);
                let b0 = iface_id_bytes[0];
                let b1 = iface_id_bytes[1];
                let b2 = iface_id_bytes[2];
                let b3 = iface_id_bytes[3];
                quote! {
                    {
                        let mut __val = [0u8; 32];
                        __val[0] = #b0;
                        __val[1] = #b1;
                        __val[2] = #b2;
                        __val[3] = #b3;
                        Value::FixedBytes { size: 4, val: __val }
                    }
                }
            } else {
                quote! { Value::FixedBytes { size: 4, val: [0u8; 32] } }
            }
        }
        "name" => {
            // Need the base expression's type_string: "type(contract Foo)"
            // ma.expr.type_string is the result type ("string memory"), not the type() arg
            let base_type_str = match ctx.ast.locate(ma.expression) {
                Some(ASTNode::FunctionCall(fc)) => fc.expr.type_string.clone(),
                _ => ma.expr.type_string.clone(),
            };
            let name = extract_contract_name_from_type_string(&base_type_str);
            quote! { Value::String(#name.to_string()) }
        }
        "creationCode" | "runtimeCode" => {
            // Try to resolve bytecodes from the compiler output
            let contract_name = {
                let base_type_str = match ctx.ast.locate(ma.expression) {
                    Some(ASTNode::FunctionCall(fc)) => fc.expr.type_string.clone(),
                    _ => ma.expr.type_string.clone(),
                };
                extract_contract_name_from_type_string(&base_type_str)
            };
            if let Some((creation, runtime)) = ctx.bytecodes.get(&contract_name) {
                let hex_str = if ma.member_name == "creationCode" { creation } else { runtime };
                if !hex_str.is_empty() {
                    let bytes: Vec<u8> = (0..hex_str.len())
                        .step_by(2)
                        .filter_map(|i| u8::from_str_radix(&hex_str[i..i+2], 16).ok())
                        .collect();
                    let byte_lits: Vec<proc_macro2::TokenStream> = bytes.iter().map(|b| {
                        let b = *b;
                        quote! { #b }
                    }).collect();
                    quote! { Value::Bytes(vec![#(#byte_lits),*]) }
                } else {
                    quote! { Value::Bytes(vec![]) }
                }
            } else {
                quote! { Value::Bytes(vec![]) }
            }
        }
        _ => quote! { Value::Default },
    }
}

/// Extract the contract name from a type string like "type(contract Foo)" → "Foo".
fn extract_contract_name_from_type_string(type_str: &str) -> String {
    // Pattern: "type(contract Foo)" or "type(interface IFoo)"
    if let Some(start) = type_str.find("contract ").or_else(|| type_str.find("interface ")) {
        let after_keyword = if type_str[start..].starts_with("contract ") {
            &type_str[start + 9..]
        } else {
            &type_str[start + 10..]
        };
        let name: String = after_keyword.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        if !name.is_empty() {
            return name;
        }
    }
    // Fallback: try to find any identifier after "type("
    if let Some(start) = type_str.find("type(") {
        let inner = &type_str[start + 5..];
        if let Some(end) = inner.find(')') {
            return inner[..end].trim().to_string();
        }
    }
    String::new()
}

/// Extract the contract/interface NodeId from a type(X) expression chain.
/// MemberAccess.expression → FunctionCall("type") → arguments[0] → Identifier.referenced_declaration
fn extract_type_arg_contract_id(ctx: &CodegenCtx, ma: &MemberAccess) -> Option<NodeId> {
    // ma.expression should be a FunctionCall (type conversion)
    let fc = match ctx.ast.locate(ma.expression) {
        Some(ASTNode::FunctionCall(fc)) => fc,
        _ => return None,
    };
    if fc.arguments.is_empty() {
        return None;
    }
    // The argument to type() is an Identifier or a more complex expression
    match ctx.ast.locate(fc.arguments[0]) {
        Some(ASTNode::Identifier(ident)) => {
            let ref_id = ident.referenced_declaration;
            if ref_id > 0 {
                // Verify it's a ContractDefinition
                if let Some(ASTNode::ContractDefinition(_)) = ctx.ast.locate(ref_id) {
                    return Some(ref_id);
                }
            }
            None
        }
        _ => None,
    }
}

/// Compute EIP-165 interface ID: XOR of all function selectors in the interface.
fn compute_interface_id(ctx: &CodegenCtx, interface_id: NodeId) -> [u8; 4] {
    use alloy_primitives::keccak256;
    use solc_ast_rs::ast::constants::FunctionKind;

    let mut result = [0u8; 4];
    let children = ctx.ast.get_children(interface_id, false);

    for child in children {
        if let ASTNode::FunctionDefinition(func) = child {
            // Only include regular functions (not constructors, receive, fallback)
            if func.kind != FunctionKind::Function {
                continue;
            }
            if func.name.is_empty() {
                continue;
            }

            // Build canonical signature: "funcName(type1,type2,...)"
            let mut params = Vec::new();
            if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(func.parameters) {
                for &param_id in &pl.parameters {
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                        // Use type_string for canonical ABI type
                        // Normalize: remove "memory", "storage", "calldata" qualifiers
                        let canonical = normalize_abi_type(&var.type_string);
                        params.push(canonical);
                    }
                }
            }

            let sig = format!("{}({})", func.name, params.join(","));
            let hash = keccak256(sig.as_bytes());
            // XOR with first 4 bytes
            for i in 0..4 {
                result[i] ^= hash[i];
            }
        }
    }

    result
}

/// Normalize a Solidity type string for ABI encoding.
/// Removes data location qualifiers like "memory", "storage", "calldata".
fn normalize_abi_type(type_str: &str) -> String {
    type_str
        .replace(" memory", "")
        .replace(" storage", "")
        .replace(" calldata", "")
        .trim()
        .to_string()
}

/// Extract bit width from type string like "type(uint128)" or "uint256".
fn extract_bits_from_type(type_str: &str) -> u16 {
    for prefix in &["uint", "int"] {
        if let Some(pos) = type_str.find(prefix) {
            let after = &type_str[pos + prefix.len()..];
            let num_str: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(bits) = num_str.parse::<u16>() {
                if bits >= 8 && bits <= 256 {
                    return bits;
                }
            }
        }
    }
    256 // default
}

fn codegen_index_access(ctx: &mut CodegenCtx, ia: &IndexAccess) -> TokenStream {
    let base = codegen_expr(ctx, ia.base_expression);
    let index = ia.index_expression.map(|idx| codegen_expr(ctx, idx))
        .unwrap_or_else(|| quote! { Value::Default });

    let base_type = get_expr_type_string(ctx, ia.base_expression);

    // Fixed-bytes indexing: bytesN[i] returns single byte as bytes1
    if base_type.starts_with("bytes") && !base_type.contains("[") && !base_type.contains("(") {
        let suffix = &base_type[5..];
        if let Ok(n) = suffix.parse::<usize>() {
            if n >= 1 && n <= 32 {
                return quote! {
                    {
                        let __raw = (#base).to_fixed_bytes_raw();
                        let __i = (#index).to_u256().as_limbs()[0] as usize;
                        if __i < #n {
                            Value::FixedBytes { size: 1, val: { let mut __a = [0u8; 32]; __a[0] = __raw[__i]; __a } }
                        } else {
                            Value::Default
                        }
                    }
                };
            }
        }
    }

    if base_type.starts_with("mapping(") {
        quote! {
            mapping::value_mapping_get(&#base, &#index)
        }
    } else {
        quote! {
            array::value_array_get(&#base, &#index, &mut ctx.mem)?
        }
    }
}

/// Generate code for array slicing: arr[start:end].
fn codegen_index_range_access(ctx: &mut CodegenCtx, ira: &IndexRangeAccess) -> TokenStream {
    let base = codegen_expr(ctx, ira.base_expression);
    let start = ira.start_expression.map(|id| codegen_expr(ctx, id));
    let end = ira.end_expression.map(|id| codegen_expr(ctx, id));

    match (start, end) {
        (Some(s), Some(e)) => {
            quote! {
                {
                    let __base = #base;
                    let __start = (#s).to_u256().as_limbs()[0] as usize;
                    let __end = (#e).to_u256().as_limbs()[0] as usize;
                    match __base {
                        Value::Array(ref a) => Value::Array(a[__start..__end].to_vec()),
                        Value::Bytes(ref b) => Value::Bytes(b[__start..__end].to_vec()),
                        _ => Value::Default,
                    }
                }
            }
        }
        (Some(s), None) => {
            quote! {
                {
                    let __base = #base;
                    let __start = (#s).to_u256().as_limbs()[0] as usize;
                    match __base {
                        Value::Array(ref a) => Value::Array(a[__start..].to_vec()),
                        Value::Bytes(ref b) => Value::Bytes(b[__start..].to_vec()),
                        _ => Value::Default,
                    }
                }
            }
        }
        (None, Some(e)) => {
            quote! {
                {
                    let __base = #base;
                    let __end = (#e).to_u256().as_limbs()[0] as usize;
                    match __base {
                        Value::Array(ref a) => Value::Array(a[..__end].to_vec()),
                        Value::Bytes(ref b) => Value::Bytes(b[..__end].to_vec()),
                        _ => Value::Default,
                    }
                }
            }
        }
        (None, None) => {
            quote! { #base }
        }
    }
}

/// Generate code for `new` expressions.
fn codegen_new_expression(ctx: &mut CodegenCtx, ne: &NewExpression) -> TokenStream {
    let type_name_id = ne.type_name;
    match ctx.ast.locate(type_name_id) {
        Some(ASTNode::ArrayTypeName(at)) => {
            let elem_type_str = if let Some(ASTNode::ElementaryTypeName(etn)) = ctx.ast.locate(at.base_type) {
                etn.name.clone()
            } else {
                "uint256".to_string()
            };
            let elem_info = type_mapping::sol_type_to_rust(&elem_type_str);
            let default_val = elem_info.default_value_tokens();
            quote! {
                |__size: usize| -> Value {
                    Value::Array(vec![#default_val; __size])
                }
            }
        }
        Some(ASTNode::ElementaryTypeName(etn)) => {
            match etn.name.as_str() {
                "bytes" => {
                    quote! {
                        |__size: usize| -> Value {
                            Value::Bytes(vec![0u8; __size])
                        }
                    }
                }
                _ => quote! { Value::Default }
            }
        }
        Some(ASTNode::UserDefinedTypeName(_)) => {
            quote! {
                |_args: &[Value]| -> Value {
                    Value::Address(alloy_primitives::Address::ZERO)
                }
            }
        }
        _ => quote! { Value::Default },
    }
}

fn codegen_tuple(ctx: &mut CodegenCtx, te: &TupleExpression) -> TokenStream {
    if te.is_inline_array {
        let elems: Vec<TokenStream> = te.components.iter().map(|c| {
            match c {
                Some(id) => codegen_expr(ctx, *id),
                None => quote! { Value::Default },
            }
        }).collect();
        quote! { Value::Array(vec![#(#elems),*]) }
    } else {
        let elems: Vec<TokenStream> = te.components.iter().map(|c| {
            match c {
                Some(id) => codegen_expr(ctx, *id),
                None => quote! { Value::Default },
            }
        }).collect();
        if elems.len() == 1 {
            let e = &elems[0];
            quote! { #e }
        } else {
            quote! { Value::Tuple(vec![#(#elems),*]) }
        }
    }
}

fn codegen_elementary_type_expr(_ctx: &mut CodegenCtx, etne: &ElementaryTypeNameExpression) -> TokenStream {
    let type_str = match &etne.type_name {
        ElementaryTypeNameOrString::String(s) => s.clone(),
        ElementaryTypeNameOrString::Node(id) => format!("type_{id}"),
    };
    let ident = format_ident!("{}", type_str.replace(' ', "_").replace("(", "").replace(")", ""));
    quote! { #ident }
}

/// Build a Solidity function selector signature from a FunctionDefinition.
/// e.g., "transfer(address,uint256)"
fn build_function_signature(ctx: &CodegenCtx, fd: &FunctionDefinition) -> String {
    let mut sig = fd.name.clone();
    sig.push('(');
    if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(fd.parameters) {
        let param_types: Vec<String> = pl.parameters.iter().filter_map(|&param_id| {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                Some(solidity_abi_type_with_ast(&var.type_string, ctx.ast))
            } else {
                None
            }
        }).collect();
        sig.push_str(&param_types.join(","));
    }
    sig.push(')');
    sig
}

/// Build a function signature from a FunctionCall's argument type_strings.
/// Used as fallback when the referenced_declaration can't be resolved (e.g., cross-contract calls).
fn build_signature_from_call_args(ctx: &CodegenCtx, fn_name: &str, call: &FunctionCall) -> String {
    let mut sig = fn_name.to_string();
    sig.push('(');
    let param_types: Vec<String> = call.arguments.iter().map(|&arg_id| {
        let ts = get_expr_type_string(ctx, arg_id);
        if ts.is_empty() {
            "uint256".to_string()
        } else {
            solidity_abi_type_with_ast(&ts, ctx.ast)
        }
    }).collect();
    sig.push_str(&param_types.join(","));
    sig.push(')');
    sig
}

/// Generate selector tokens for a FunctionDefinition.
/// Uses the pre-computed selector from solc when available (handles struct tuple types correctly).
/// Falls back to computing from the signature string.
fn selector_tokens_for_fd(ctx: &CodegenCtx, fd: &FunctionDefinition) -> proc_macro2::TokenStream {
    if let Some(sel) = fd.selector {
        let [a, b, c, d] = sel;
        quote! { [#a, #b, #c, #d] }
    } else {
        let sig = build_function_signature(ctx, fd);
        quote! { abi::function_selector(#sig) }
    }
}

/// Build return data decode tokens for an external call based on the function's return parameters.
/// Handles single-return, multi-return (tuple), and void return.
fn build_return_decode_tokens(ctx: &CodegenCtx, ref_decl: i64) -> proc_macro2::TokenStream {
    // Try to get return parameter types from the FunctionDefinition
    if ref_decl > 0 {
        if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(ref_decl) {
            if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(fd.return_parameters) {
                let ret_types: Vec<String> = pl.parameters.iter().filter_map(|&p| {
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(p) {
                        Some(solidity_abi_type_with_ast(&var.type_string, ctx.ast))
                    } else {
                        None
                    }
                }).collect();

                if ret_types.is_empty() {
                    // void return
                    return quote! { Value::Default };
                }

                if ret_types.len() == 1 {
                    // Single return — decode with proper type
                    let type_str = &ret_types[0];
                    return quote! {
                        {
                            let __types = vec![abi::parse_abi_type(#type_str).unwrap_or(abi::AbiType::Uint(256))];
                            let __vals = abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                            __vals.into_iter().next().unwrap_or(Value::Default)
                        }
                    };
                }

                // Multi-return — decode all types, return as Tuple
                let type_parse: Vec<TokenStream> = ret_types.iter().map(|ts| {
                    quote! { abi::parse_abi_type(#ts).unwrap_or(abi::AbiType::Uint(256)) }
                }).collect();
                return quote! {
                    {
                        let __types: Vec<abi::AbiType> = vec![#(#type_parse),*];
                        let __vals = abi::abi_decode(&__result.return_data, &__types).unwrap_or_default();
                        if __vals.len() == 1 {
                            __vals.into_iter().next().unwrap()
                        } else {
                            Value::Tuple(__vals)
                        }
                    }
                };
            }
        }
    }

    // Fallback: decode as single uint256 (legacy behavior)
    quote! {
        if __result.return_data.len() >= 32 {
            Value::uint(256, U256::from_be_slice(&__result.return_data[..32]))
        } else if __result.return_data.is_empty() {
            Value::Default
        } else {
            Value::Bytes(__result.return_data)
        }
    }
}

/// Resolve the selector for abi.encodeCall's function reference argument.
/// The first arg is typically a MemberAccess (e.g., IFoo.bar) or Identifier whose
/// referenced_declaration points to a FunctionDefinition.
fn resolve_encode_call_selector(ctx: &CodegenCtx, arg_node_id: i64) -> Option<proc_macro2::TokenStream> {
    let ref_decl = match ctx.ast.locate(arg_node_id) {
        Some(ASTNode::MemberAccess(ma)) => ma.referenced_declaration,
        Some(ASTNode::Identifier(id)) => id.referenced_declaration,
        _ => return None,
    };
    if ref_decl <= 0 {
        return None;
    }
    if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(ref_decl) {
        Some(selector_tokens_for_fd(ctx, &fd))
    } else {
        None
    }
}

/// Convert a Solidity type_string to its ABI-canonical form (without AST context).
/// For struct types, falls back to "bytes" — use `solidity_abi_type_with_ast` when possible.
pub fn solidity_abi_type(type_string: &str) -> String {
    solidity_abi_type_inner(type_string, None)
}

/// Convert a Solidity type_string to its ABI-canonical form with AST context.
/// Resolves struct types to proper ABI tuple representation "(T1,T2,...)".
pub fn solidity_abi_type_with_ast(type_string: &str, ast: &solc_ast_rs::ast::context::ASTContext) -> String {
    solidity_abi_type_inner(type_string, Some(ast))
}

fn solidity_abi_type_inner(type_string: &str, ast: Option<&solc_ast_rs::ast::context::ASTContext>) -> String {
    let ts = type_string
        .replace(" memory", "")
        .replace(" storage", "")
        .replace(" calldata", "");

    // Array types MUST be checked first: T[] or T[N] — recursively resolve base type.
    // This ensures "interface IERC20[]" → "address[]", "struct Foo[]" → "(...)[]", etc.
    if ts.ends_with(']') {
        if let Some(bracket_start) = ts.rfind('[') {
            let base = &ts[..bracket_start];
            let suffix = &ts[bracket_start..];
            return format!("{}{}", solidity_abi_type_inner(base, ast), suffix);
        }
    }

    // Contract/interface types → address
    if ts.starts_with("contract ") || ts.starts_with("interface ") {
        return "address".to_string();
    }

    // Struct types → ABI tuple "(T1,T2,...)" if AST available, else "bytes"
    if ts.starts_with("struct ") {
        if let Some(ast) = ast {
            if let Some(tuple) = resolve_struct_abi_tuple(ast, &ts) {
                return tuple;
            }
        }
        return "bytes".to_string();
    }

    // Enum types → uint8
    if ts.starts_with("enum ") {
        return "uint8".to_string();
    }

    // Mapping types shouldn't appear in ABI, but handle gracefully
    if ts.starts_with("mapping(") {
        return "bytes".to_string();
    }

    ts
}

/// Resolve a struct type_string like "struct MyStruct" to ABI tuple "(uint256,address,...)".
/// Searches the AST for a StructDefinition matching the name and builds the tuple from members.
fn resolve_struct_abi_tuple(ast: &solc_ast_rs::ast::context::ASTContext, type_string: &str) -> Option<String> {
    // Extract struct name: "struct Foo.Bar" -> "Bar" or "Foo.Bar"
    let name = type_string.strip_prefix("struct ")?.trim();
    // Get the short name (after last dot)
    let short_name = name.rsplit('.').next().unwrap_or(name);

    // Search AST for matching StructDefinition
    for node in ast.nodes() {
        if let ASTNode::StructDefinition(sd) = node {
            if sd.name == short_name || name.ends_with(&sd.name) {
                // Build tuple from members
                let mut member_types = Vec::new();
                for &member_id in &sd.members {
                    if let Some(ASTNode::VariableDeclaration(var)) = ast.locate(member_id) {
                        member_types.push(solidity_abi_type_inner(&var.type_string, Some(ast)));
                    }
                }
                return Some(format!("({})", member_types.join(",")));
            }
        }
    }

    None
}

/// Reorder named function call arguments to match the function's parameter positional order.
///
/// In Solidity, named arguments like `f({b: 2, a: 1})` store arguments in SOURCE order
/// in the AST (b=2 first, a=1 second), but the function definition has `f(uint a, uint b)`.
/// The codegen must reorder arguments to match the definition order.
fn reorder_named_call_args(ctx: &CodegenCtx, call: &FunctionCall) -> FunctionCall {
    if call.names.is_empty()
        || call.kind == FunctionCallKind::StructConstructorCall
        || call.kind == FunctionCallKind::TypeConversion
    {
        return call.clone();
    }

    let callee_id = resolve_call_target_func_id(ctx, call.expression);
    if callee_id <= 0 {
        return call.clone();
    }

    // Get parameter names in definition order
    let param_names = match ctx.ast.locate(callee_id) {
        Some(ASTNode::FunctionDefinition(fd)) => {
            match ctx.ast.locate(fd.parameters) {
                Some(ASTNode::ParameterList(pl)) => {
                    pl.parameters.iter().filter_map(|&pid| {
                        if let Some(ASTNode::VariableDeclaration(v)) = ctx.ast.locate(pid) {
                            Some(v.name.clone())
                        } else {
                            None
                        }
                    }).collect::<Vec<_>>()
                }
                _ => return call.clone(),
            }
        }
        _ => return call.clone(),
    };

    if param_names.len() != call.names.len() || call.names.len() != call.arguments.len() {
        return call.clone();
    }

    // Already in correct order — skip clone+reorder
    if call.names == param_names {
        return call.clone();
    }

    // Build reordered arguments: for each param (definition order), find the matching named arg
    let mut reordered_args = Vec::with_capacity(call.arguments.len());
    let mut reordered_names = Vec::with_capacity(call.names.len());
    for param_name in &param_names {
        if let Some(idx) = call.names.iter().position(|n| n == param_name) {
            reordered_args.push(call.arguments[idx]);
            reordered_names.push(call.names[idx].clone());
        } else {
            // Name not found — shouldn't happen, bail
            return call.clone();
        }
    }

    let mut result = call.clone();
    result.arguments = reordered_args;
    result.names = reordered_names;
    result
}

/// Resolve the target function definition ID from a call expression.
fn resolve_call_target_func_id(ctx: &CodegenCtx, expr_id: NodeId) -> NodeId {
    match ctx.ast.locate(expr_id) {
        Some(ASTNode::Identifier(ident)) => ident.referenced_declaration,
        Some(ASTNode::MemberAccess(ma)) => ma.referenced_declaration,
        Some(ASTNode::IdentifierPath(ip)) => ip.referenced_declaration,
        Some(ASTNode::FunctionCallOptions(opts)) => resolve_call_target_func_id(ctx, opts.expression),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_scientific_integer() {
        assert_eq!(normalize_number_literal("1e18"), "1000000000000000000");
        assert_eq!(normalize_number_literal("5e3"), "5000");
    }

    #[test]
    fn test_normalize_scientific_decimal_exp_gt_frac() {
        assert_eq!(normalize_number_literal("1.5e18"), "1500000000000000000");
        assert_eq!(normalize_number_literal("2.5e3"), "2500");
    }

    #[test]
    fn test_normalize_scientific_decimal_exp_eq_frac() {
        assert_eq!(normalize_number_literal("1.5e1"), "15");
        assert_eq!(normalize_number_literal("3.14e2"), "314");
    }

    #[test]
    fn test_normalize_scientific_decimal_exp_lt_frac() {
        // 1.234e1 = 12.34 — Solidity only allows integer results,
        // so this would be a compiler error. Our function returns the decimal form.
        assert_eq!(normalize_number_literal("1.234e1"), "12.34");
    }

    #[test]
    fn test_normalize_underscores() {
        assert_eq!(normalize_number_literal("1_000_000"), "1000000");
        assert_eq!(normalize_number_literal("1_000e3"), "1000000");
    }

    #[test]
    fn test_normalize_plain() {
        assert_eq!(normalize_number_literal("42"), "42");
        assert_eq!(normalize_number_literal("0"), "0");
    }
}
