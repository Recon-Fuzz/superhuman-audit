use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use solc_ast_rs::ast::nodes::*;
use solc_ast_rs::ast::node_id::NodeId;
use crate::codegen::CodegenCtx;
use crate::expressions::{codegen_expr, codegen_assignment_as_stmt};
use crate::names;
use crate::type_mapping;

/// Check if an event's referenced declaration belongs to a different contract.
/// Returns the owning contract name if the event is from a different contract/library/interface.
fn resolve_event_library(ctx: &CodegenCtx, ref_id: i64) -> Option<String> {
    if ref_id <= 0 {
        return None;
    }
    if ctx.ast.locate(ref_id).map_or(true, |n| !matches!(n, ASTNode::EventDefinition(_))) {
        return None;
    }
    // Walk all contracts in the AST to find the one that owns this event.
    for node in ctx.ast.nodes() {
        if let ASTNode::ContractDefinition(cd) = node {
            if cd.children.contains(&ref_id) {
                // This event is from this contract — check if it's the current contract
                if ctx.current_contract_id.map_or(true, |c| c != cd.base.id) {
                    return Some(cd.name.clone());
                }
                // Event is in the current contract — no prefix needed
                return None;
            }
        }
    }
    None
}

/// Check if the contract that owns an event is a library.
fn resolve_event_owner_is_library(ctx: &CodegenCtx, ref_id: i64) -> bool {
    if ref_id <= 0 { return false; }
    for node in ctx.ast.nodes() {
        if let ASTNode::ContractDefinition(cd) = node {
            if cd.children.contains(&ref_id) {
                return cd.kind == solc_ast_rs::ContractKind::Library;
            }
        }
    }
    false
}

/// Generate an inline event emission for events from non-library contracts.
/// This is used when a library needs to emit an event defined in an interface/contract.
fn generate_inline_event_emit(ctx: &CodegenCtx, event_id: i64, arg_names: &[proc_macro2::Ident]) -> Option<TokenStream> {
    let event = match ctx.ast.locate(event_id) {
        Some(ASTNode::EventDefinition(e)) => e.clone(),
        _ => return None,
    };
    let event_name = &event.name;
    let signature = if event.anonymous {
        String::new()
    } else {
        event.signature.clone().unwrap_or_default()
    };

    let mut indexed_args = Vec::new();
    let mut data_args = Vec::new();
    if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(event.parameters) {
        for (i, &param_id) in pl.parameters.iter().enumerate() {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                let name_str = &var.name;
                if i < arg_names.len() {
                    let arg = &arg_names[i];
                    if var.indexed {
                        indexed_args.push(quote! { (#name_str, #arg.clone()) });
                    } else {
                        data_args.push(quote! { (#name_str, #arg.clone()) });
                    }
                }
            }
        }
    }

    Some(quote! {
        events::emit_event(
            ctx,
            #event_name,
            #signature,
            &[#(#indexed_args),*],
            &[#(#data_args),*],
        )?;
    })
}

/// Generate code for a Block.
pub fn codegen_block(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let block = match ctx.ast.locate(node_id) {
        Some(ASTNode::Block(b)) => b.clone(),
        _ => return TokenStream::new(),
    };

    let stmts: Vec<TokenStream> = block.statements.iter().map(|&s| ctx.codegen_node(s)).collect();
    quote! { { #(#stmts)* } }
}

/// Generate the statements of a Block without wrapping braces.
/// Used for function bodies where the function signature already provides the scope.
pub fn codegen_block_stmts(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let block = match ctx.ast.locate(node_id) {
        Some(ASTNode::Block(b)) => b.clone(),
        _ => return TokenStream::new(),
    };

    let stmts: Vec<TokenStream> = block.statements.iter().map(|&s| ctx.codegen_node(s)).collect();
    quote! { #(#stmts)* }
}

/// Generate code for an UncheckedBlock.
pub fn codegen_unchecked_block(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let block = match ctx.ast.locate(node_id) {
        Some(ASTNode::UncheckedBlock(b)) => b.clone(),
        _ => return TokenStream::new(),
    };

    let stmts: Vec<TokenStream> = block.statements.iter().map(|&s| ctx.codegen_node(s)).collect();
    quote! {
        unchecked!(ctx, {
            #(#stmts)*
        });
    }
}

/// Generate code for an ExpressionStatement.
/// Detects Assignment expressions and uses the stmt-aware variant to avoid
/// unnecessary `.clone()` calls on the returned value (which is discarded anyway).
pub fn codegen_expression_stmt(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::ExpressionStatement(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    // If the expression is an Assignment, use the stmt-optimized path
    if let Some(ASTNode::Assignment(asgn)) = ctx.ast.locate(stmt.expression) {
        let asgn = asgn.clone();
        let code = codegen_assignment_as_stmt(ctx, &asgn);
        return quote! { #code; };
    }

    let expr = codegen_expr(ctx, stmt.expression);
    quote! { #expr; }
}

/// Generate code for an IfStatement.
pub fn codegen_if(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::IfStatement(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    let cond = codegen_expr(ctx, stmt.condition);
    let true_body = ensure_braces(ctx, stmt.true_body);
    let base = ctx.alloc_edge_ids(2);
    let edge_true = base;
    let edge_false = base + 1;

    if let Some(false_body_id) = stmt.false_body {
        let false_body = ensure_braces(ctx, false_body_id);
        quote! {
            if (#cond).is_true() { ctx.coverage_hit(#edge_true); #true_body }
            else { ctx.coverage_hit(#edge_false); #false_body }
        }
    } else {
        quote! {
            if (#cond).is_true() { ctx.coverage_hit(#edge_true); #true_body }
            else { ctx.coverage_hit(#edge_false); }
        }
    }
}

/// Ensure a node's generated code is wrapped in braces (Rust requires braces for if/while bodies).
fn ensure_braces(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let is_block = matches!(
        ctx.ast.locate(node_id),
        Some(ASTNode::Block(_)) | Some(ASTNode::UncheckedBlock(_))
    );
    let body = ctx.codegen_node(node_id);
    if is_block {
        body
    } else {
        quote! { { #body } }
    }
}

/// Generate code for a WhileStatement.
pub fn codegen_while(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::WhileStatement(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    let cond = codegen_expr(ctx, stmt.condition);
    let base = ctx.alloc_edge_ids(2);
    let edge_enter = base;
    let edge_exit = base + 1;
    ctx.loop_kind_stack.push(0); // while-loop
    let body = ctx.codegen_node(stmt.body);
    ctx.loop_kind_stack.pop();
    quote! {
        loop {
            let __c = #cond;
            if __c.is_true() { ctx.coverage_hit(#edge_enter); }
            else { ctx.coverage_hit(#edge_exit); break; }
            #body
        }
    }
}

/// Generate code for a DoWhileStatement.
pub fn codegen_do_while(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::DoWhileStatement(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    let cond = codegen_expr(ctx, stmt.condition);
    let base = ctx.alloc_edge_ids(2);
    let edge_continue = base;
    let edge_exit = base + 1;
    let depth = ctx.loop_kind_stack.iter().filter(|&&k| k == 2).count();
    let body_label = syn::Lifetime::new(
        &format!("'__dowhile_body_{}", depth),
        proc_macro2::Span::call_site(),
    );
    ctx.loop_kind_stack.push(2); // do-while loop
    let body = ctx.codegen_node(stmt.body);
    ctx.loop_kind_stack.pop();
    quote! {
        loop {
            #body_label: {
                #body
            }
            if !({ let __c = #cond; __c.is_true() }) {
                ctx.coverage_hit(#edge_exit);
                break;
            }
            ctx.coverage_hit(#edge_continue);
        }
    }
}

/// Generate code for a ForStatement.
/// Uses a labeled block `'__for_body` so that `continue` (emitted as `break '__for_body`)
/// skips the rest of the body but still runs the increment expression.
pub fn codegen_for(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::ForStatement(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    let init = stmt.initialization_expression.map(|id| ctx.codegen_node(id))
        .unwrap_or_default();
    let base = ctx.alloc_edge_ids(2);
    let edge_enter = base;
    let edge_exit = base + 1;
    let cond = stmt.condition.map(|id| {
        let c = codegen_expr(ctx, id);
        quote! {
            {
                let __c = #c;
                if __c.is_true() { ctx.coverage_hit(#edge_enter); }
                else { ctx.coverage_hit(#edge_exit); break; }
            }
        }
    }).unwrap_or_default();
    let incr = stmt.loop_expression.map(|id| ctx.codegen_node(id))
        .unwrap_or_default();

    let depth = ctx.loop_kind_stack.iter().filter(|&&k| k == 1).count();
    let body_label = syn::Lifetime::new(
        &format!("'__for_body_{}", depth),
        proc_macro2::Span::call_site(),
    );
    let loop_label = syn::Lifetime::new(
        &format!("'__for_loop_{}", depth),
        proc_macro2::Span::call_site(),
    );
    ctx.loop_kind_stack.push(1); // for-loop
    let body = ctx.codegen_node(stmt.body);
    ctx.loop_kind_stack.pop();

    quote! {
        {
            #init
            #loop_label: loop {
                #cond
                #body_label: {
                    #body
                }
                #incr
            }
        }
    }
}

/// Generate code for a Return statement.
/// When inside a modifier body with post-placeholder cleanup, emits `break '__mod_body_0`
/// instead of `return` so the modifier cleanup code (e.g., reentrancy guard reset) runs.
/// The label `__mod_body_0` targets the innermost modifier's labeled block (depth 0).
pub fn codegen_return(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::Return(r)) => r.clone(),
        _ => return TokenStream::new(),
    };

    if ctx.modifier_body_depth > 0 {
        // Break to the innermost modifier's labeled block (depth 0).
        // The label '__mod_body_0 matches the depth-0 label generated by modifiers.rs.
        if let Some(expr_id) = stmt.expression {
            let expr = codegen_return_expr_with_bytes_decode(ctx, expr_id);
            quote! { break '__mod_body_0 Some(Ok(#expr)); }
        } else {
            quote! { break '__mod_body_0 Some(Ok(())); }
        }
    } else {
        if let Some(expr_id) = stmt.expression {
            let expr = codegen_return_expr_with_bytes_decode(ctx, expr_id);
            quote! { return Ok(#expr); }
        } else {
            quote! { return Ok(()); }
        }
    }
}

/// Generate the return expression, wrapping it with bytes decode from __mem if the
/// returned variable was marshaled to memory during an assembly block,
/// or with memory array deserialization if returning a memory-array parameter.
fn codegen_return_expr_with_bytes_decode(ctx: &mut CodegenCtx, expr_id: NodeId) -> TokenStream {
    let ret_var_name = extract_return_var_name(ctx, expr_id);

    // Check for memory array params that were serialized to ctx.mem at function entry.
    // When returning such a param, read the array back from ctx.mem.
    if !ctx.fn_mem_array_params.is_empty() {
        if let Some(ref var_name) = ret_var_name {
            let rust_name = crate::names::to_rust_ident(var_name);
            if ctx.fn_mem_array_params.iter().any(|(n, _)| *n == rust_name) {
                let var_ident = format_ident!("{}", rust_name);
                return quote! {
                    {
                        // Read memory array back from ctx.mem at the stored pointer.
                        let __ptr = #var_ident.to_u256();
                        let __len = yul_ops::mload(&mut ctx.mem, __ptr).to::<u64>() as usize;
                        let mut __elems = Vec::with_capacity(__len);
                        for __i in 0..__len {
                            let __elem_ptr = __ptr + U256::from(32u64) + U256::from(__i as u64) * U256::from(32u64);
                            __elems.push(Value::uint(256u16, yul_ops::mload(&mut ctx.mem, __elem_ptr)));
                        }
                        Value::Array(__elems)
                    }
                };
            }
        }
    }

    if ctx.fn_marshaled_bytes_vars.is_empty() {
        return codegen_expr(ctx, expr_id);
    }

    // Check if the return expression references a marshaled bytes var
    // Walk through the expression to find the root identifier
    if let Some(ref var_name) = ret_var_name {
        let rust_name = crate::names::to_rust_ident(var_name);
        if let Some((_, is_string)) = ctx.fn_marshaled_bytes_vars.iter().find(|(n, _)| *n == rust_name) {
            let is_string = *is_string;
            let var_ident = format_ident!("{}", rust_name);
            if is_string {
                return quote! {
                    {
                        let __ptr = #var_ident.to_u256();
                        let __len = yul_ops::mload(&mut ctx.mem, __ptr).to::<u64>() as usize;
                        let __data = ctx.mem.read_bytes((__ptr + U256::from(32u64)).to::<u64>() as usize, __len);
                        Value::String(String::from_utf8_lossy(&__data).to_string())
                    }
                };
            } else {
                return quote! {
                    {
                        let __ptr = #var_ident.to_u256();
                        let __len = yul_ops::mload(&mut ctx.mem, __ptr).to::<u64>() as usize;
                        let __data = ctx.mem.read_bytes((__ptr + U256::from(32u64)).to::<u64>() as usize, __len);
                        Value::Bytes(__data)
                    }
                };
            }
        }
    }

    codegen_expr(ctx, expr_id)
}

/// Extract the variable name from a return expression (handles Identifier and type casts).
fn extract_return_var_name(ctx: &CodegenCtx, expr_id: NodeId) -> Option<String> {
    match ctx.ast.locate(expr_id) {
        Some(ASTNode::Identifier(ident)) => Some(ident.name.clone()),
        Some(ASTNode::FunctionCall(fc)) => {
            // Handle type casts like string(buffer) or bytes(x)
            if fc.kind == solc_ast_rs::ast::constants::FunctionCallKind::TypeConversion && !fc.arguments.is_empty() {
                return extract_return_var_name(ctx, fc.arguments[0]);
            }
            None
        }
        _ => None,
    }
}

/// Generate code for an EmitStatement.
pub fn codegen_emit(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::EmitStatement(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    // The event_call is a FunctionCall node — check if it's an event
    if let Some(ASTNode::FunctionCall(call)) = ctx.ast.locate(stmt.event_call) {
        let call = call.clone();
        let args: Vec<TokenStream> = call.arguments.iter().map(|&a| codegen_expr(ctx, a)).collect();
        // Pre-evaluate args into locals to avoid borrow checker issues
        // (e.g., self.emit_foo(ctx, &{ self.owner(ctx)? }, ...) borrows self twice)
        let mut pre_stmts = Vec::new();
        let mut arg_names = Vec::new();
        for (i, arg) in args.iter().enumerate() {
            let temp = format_ident!("__emit_arg_{}", i);
            pre_stmts.push(quote! { let #temp = #arg; });
            arg_names.push(temp);
        }
        let arg_refs: Vec<TokenStream> = arg_names.iter().map(|a| quote! { &#a }).collect();

        // Resolve the event name and its containing contract from the callee
        let (event_emit_name, event_lib) = if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(call.expression) {
            let lib = resolve_event_library(ctx, ident.referenced_declaration);
            let emit_name = crate::declarations::resolve_event_emit_name(ctx.ast, ident.referenced_declaration)
                .unwrap_or_else(|| format!("emit_{}", names::to_rust_fn_name(&ident.name)));
            (Some(emit_name), lib)
        } else if let Some(ASTNode::MemberAccess(ma)) = ctx.ast.locate(call.expression) {
            let lib = resolve_event_library(ctx, ma.referenced_declaration);
            let emit_name = crate::declarations::resolve_event_emit_name(ctx.ast, ma.referenced_declaration)
                .unwrap_or_else(|| format!("emit_{}", names::to_rust_fn_name(&ma.member_name)));
            (Some(emit_name), lib)
        } else {
            (None, None)
        };

        if let Some(emit_name) = event_emit_name {
            let fn_name = format_ident!("{}", emit_name);
            if let Some(ref lib_name) = event_lib {
                // Event from another contract. Check if that contract is a library
                // (standalone function) or a struct (method).
                let ref_id = if let Some(ASTNode::Identifier(ident)) = ctx.ast.locate(call.expression) {
                    ident.referenced_declaration
                } else if let Some(ASTNode::MemberAccess(ma)) = ctx.ast.locate(call.expression) {
                    ma.referenced_declaration
                } else { -1 };
                let owner_is_library = resolve_event_owner_is_library(ctx, ref_id);
                if owner_is_library {
                    let lib_mod = format_ident!("{}", crate::names::to_rust_struct_name(lib_name));
                    return quote! { { #(#pre_stmts)* #lib_mod::#fn_name(ctx, #(#arg_refs),*)?; } };
                } else {
                    // Event from a non-library contract — emit inline since we might be
                    // in a library context without access to the owning struct.
                    let inline_emit = generate_inline_event_emit(ctx, ref_id, &arg_names);
                    if let Some(emit_code) = inline_emit {
                        return quote! { { #(#pre_stmts)* #emit_code } };
                    }
                    // Fallback to self.emit or bare emit
                    if ctx.in_library {
                        return quote! { { #(#pre_stmts)* #fn_name(ctx, #(#arg_refs),*)?; } };
                    } else {
                        return quote! { { #(#pre_stmts)* self.#fn_name(ctx, #(#arg_refs),*)?; } };
                    }
                }
            } else if ctx.in_library {
                return quote! { { #(#pre_stmts)* #fn_name(ctx, #(#arg_refs),*)?; } };
            } else {
                return quote! { { #(#pre_stmts)* self.#fn_name(ctx, #(#arg_refs),*)?; } };
            }
        }
    }

    // Fallback: just generate the function call expression
    let call = codegen_expr(ctx, stmt.event_call);
    quote! { #call; }
}

/// Generate code for a RevertStatement.
pub fn codegen_revert(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::RevertStatement(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    // error_call is a FunctionCall to the error constructor
    if let Some(ASTNode::FunctionCall(call)) = ctx.ast.locate(stmt.error_call) {
        let call = call.clone();
        let args: Vec<TokenStream> = call.arguments.iter().map(|&a| codegen_expr(ctx, a)).collect();

        // Get error signature from the ErrorDefinition if available
        let error_sig = resolve_error_signature(ctx, call.expression);

        if args.is_empty() {
            quote! { revert!(#error_sig); }
        } else {
            quote! { revert!(#error_sig, #(#args),*); }
        }
    } else {
        // Bare revert without error: reverts with empty data (Solidity spec)
        quote! { return Err(Revert::raw(vec![])); }
    }
}

/// Resolve the error signature from a FunctionCall expression that references an ErrorDefinition.
/// Returns the full canonical signature (e.g. "InsufficientLiquidity(uint256)") by resolving
/// parameter types from the AST ParameterList.
fn resolve_error_signature(ctx: &CodegenCtx, expr_id: NodeId) -> String {
    let ref_id = match ctx.ast.locate(expr_id) {
        Some(ASTNode::Identifier(ident)) => ident.referenced_declaration,
        Some(ASTNode::IdentifierPath(ip)) => ip.referenced_declaration,
        Some(ASTNode::MemberAccess(ma)) => ma.referenced_declaration,
        _ => -1,
    };

    if ref_id > 0 {
        if let Some(sig) = ctx.build_error_signature(ref_id) {
            return sig;
        }
    }

    // Fallback to the name (shouldn't happen if AST is well-formed)
    match ctx.ast.locate(expr_id) {
        Some(ASTNode::Identifier(ident)) => ident.name.clone(),
        _ => "UnknownError".to_string(),
    }
}

/// Generate code for a VariableDeclarationStatement.
pub fn codegen_var_decl_stmt(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::VariableDeclarationStatement(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    // Register declaration IDs in local scope
    for decl in &stmt.declarations {
        if let Some(decl_id) = decl {
            ctx.local_scope_ids.insert(*decl_id);
        }
    }

    // Get initial value
    let init_expr = stmt.initial_value.map(|id| codegen_expr(ctx, id));

    // Handle single vs destructuring declaration
    if stmt.declarations.len() == 1 {
        if let Some(Some(decl_id)) = stmt.declarations.first() {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(*decl_id) {
                // If this is a storage ref (namespace, state var, mapping entry, etc.),
                // skip the `let mut` entirely — all reads/writes are redirected
                // to the actual storage location by the StoragePath system.
                if ctx.get_storage_ref(*decl_id).is_some() {
                    return TokenStream::new();
                }

                // Detect storage pointer variables: locals with DataLocation::Storage
                // that aren't handled by the StoragePath system.
                // These hold slot numbers from assembly-based functions (e.g. _unsafeAccess).
                // Member access on them must use sload/sstore instead of get_field/set_field.
                if var.storage_location == solc_ast_rs::ast::constants::DataLocation::Storage {
                    ctx.storage_pointer_vars.insert(*decl_id);
                    // Record the initializer expression so we can generate write-back
                    // code when fields are modified on the local copy.
                    if let Some(init_id) = stmt.initial_value {
                        ctx.storage_pointer_init_exprs.insert(*decl_id, init_id);
                    }
                }

                let var_name = format_ident!("{}", names::to_rust_ident(&var.name));
                let type_info = type_mapping::sol_type_to_rust(&var.type_string);
                let default_val = type_info.default_value_tokens();

                return if let Some(init) = init_expr {
                    quote! { let mut #var_name: Value = #init; }
                } else {
                    quote! { let mut #var_name: Value = #default_val; }
                };
            }
        }
    }

    // Destructuring: (uint a, uint b) = foo()
    let mut decl_names = Vec::new();
    for decl in &stmt.declarations {
        if let Some(decl_id) = decl {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(*decl_id) {
                let var_name = format_ident!("{}", names::to_rust_ident(&var.name));
                decl_names.push(Some(var_name));
            } else {
                decl_names.push(None);
            }
        } else {
            decl_names.push(None);
        }
    }

    if let Some(init) = init_expr {
        let temp = ctx.fresh_temp("tup");
        let mut assignments = Vec::new();
        for (i, name) in decl_names.iter().enumerate() {
            if let Some(n) = name {
                assignments.push(quote! { let mut #n = #temp.tuple_get(#i); });
            }
        }
        quote! {
            let #temp = #init;
            #(#assignments)*
        }
    } else {
        let mut decls = Vec::new();
        for (i, name) in decl_names.iter().enumerate() {
            if let Some(n) = name {
                if let Some(Some(decl_id)) = stmt.declarations.get(i) {
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(*decl_id) {
                        let type_info = type_mapping::sol_type_to_rust(&var.type_string);
                        let default_val = type_info.default_value_tokens();
                        decls.push(quote! { let mut #n: Value = #default_val; });
                    }
                }
            }
        }
        quote! { #(#decls)* }
    }
}

/// Generate code for a TryStatement.
pub fn codegen_try(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::TryStatement(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    // Determine return parameter count from the success clause to decide decoding strategy
    let success_return_count = stmt.clauses.iter().find_map(|&clause_id| {
        if let Some(ASTNode::TryCatchClause(clause)) = ctx.ast.locate(clause_id) {
            if clause.error_name.is_empty() {
                if let Some(params_id) = clause.parameters {
                    if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(params_id) {
                        return Some(pl.parameters.len());
                    }
                }
                return Some(0);
            }
        }
        None
    }).unwrap_or(0);

    // Collect return type strings for multi-return ABI decoding
    let return_type_strs: Vec<String> = if success_return_count > 1 {
        stmt.clauses.iter().find_map(|&clause_id| {
            if let Some(ASTNode::TryCatchClause(clause)) = ctx.ast.locate(clause_id) {
                if clause.error_name.is_empty() {
                    if let Some(params_id) = clause.parameters {
                        if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(params_id) {
                            let types: Vec<String> = pl.parameters.iter().filter_map(|&param_id| {
                                if let Some(ASTNode::VariableDeclaration(v)) = ctx.ast.locate(param_id) {
                                    Some(crate::expressions::solidity_abi_type(&v.type_string))
                                } else {
                                    None
                                }
                            }).collect();
                            return Some(types);
                        }
                    }
                }
            }
            None
        }).unwrap_or_default()
    } else {
        Vec::new()
    };

    let ext_call = codegen_expr(ctx, stmt.external_call);

    // For multi-return try-catch on external calls, the standard codegen_expr
    // only decodes the first 32 bytes. We need to wrap the result to handle
    // both internal calls (already a Tuple) and external calls (single Value
    // that needs re-decoding from returndata).
    let ext_call = if success_return_count > 1 && !return_type_strs.is_empty() {
        let type_strs = &return_type_strs;
        quote! {
            {
                let __raw_result = #ext_call;
                // If it's already a tuple (from internal call), use as-is
                match &__raw_result {
                    Value::Tuple(_) => __raw_result,
                    _ => {
                        // Re-decode from ctx.returndata which has the full ABI-encoded return
                        let __rd = ctx.returndata.clone();
                        if __rd.len() >= 64 {
                            let __types: Vec<abi::AbiType> = vec![#(abi::parse_abi_type(#type_strs)),*];
                            match abi::abi_decode(&__rd, &__types) {
                                Ok(__decoded) => Value::Tuple(__decoded),
                                Err(_) => __raw_result,
                            }
                        } else {
                            __raw_result
                        }
                    }
                }
            }
        }
    } else {
        ext_call
    };

    // Allocate coverage edges: one for success, one for each error clause, +1 for unmatched error fallback
    let try_edge_base = ctx.alloc_edge_ids(2 + stmt.clauses.len());
    let edge_try_ok = try_edge_base;
    let edge_try_err_base = try_edge_base + 1;

    // Generate match arms for each clause
    let mut ok_arm = TokenStream::new();
    // Separate success and error clauses
    // The first empty-error-name clause is the success clause; subsequent empty-name
    // clauses are `catch (bytes memory)` fallback handlers.
    let mut error_clauses: Vec<(String, NodeId)> = Vec::new(); // (error_name, clause_id)
    let mut found_success = false;

    for &clause_id in &stmt.clauses {
        if let Some(ASTNode::TryCatchClause(clause)) = ctx.ast.locate(clause_id) {
            if clause.error_name.is_empty() && !found_success {
                found_success = true;
                // Success clause
                let body = ctx.codegen_node(clause.block);
                if let Some(params_id) = clause.parameters {
                    if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(params_id) {
                        if pl.parameters.len() > 1 {
                            // Multi-return: try f() returns (uint a, address b)
                            let mut bindings = Vec::new();
                            for (i, &param_id) in pl.parameters.iter().enumerate() {
                                if let Some(ASTNode::VariableDeclaration(v)) = ctx.ast.locate(param_id) {
                                    let var_name = format_ident!("{}", names::to_rust_ident(&v.name));
                                    let idx = syn::Index::from(i);
                                    bindings.push(quote! { let #var_name = __try_ret.tuple_get(#idx); });
                                }
                            }
                            ok_arm = quote! { Ok(__try_ret) => { ctx.coverage_hit(#edge_try_ok); #(#bindings)* #body } };
                        } else if !pl.parameters.is_empty() {
                            let var = if let Some(ASTNode::VariableDeclaration(v)) = ctx.ast.locate(pl.parameters[0]) {
                                format_ident!("{}", names::to_rust_ident(&v.name))
                            } else {
                                format_ident!("__ret")
                            };
                            ok_arm = quote! { Ok(#var) => { ctx.coverage_hit(#edge_try_ok); #body } };
                        } else {
                            ok_arm = quote! { Ok(_) => { ctx.coverage_hit(#edge_try_ok); #body } };
                        }
                    }
                } else {
                    ok_arm = quote! { Ok(_) => { ctx.coverage_hit(#edge_try_ok); #body } };
                }
            } else {
                error_clauses.push((clause.error_name.clone(), clause_id));
            }
        }
    }

    // Build error matching: if/else chain on error type
    let catch_body = if error_clauses.is_empty() {
        let edge_err = edge_try_err_base;
        quote! { Err(__e) => { ctx.coverage_hit(#edge_err); return Err(__e); } }
    } else {
        let mut branches = Vec::new();
        let mut has_fallback = false;

        for (clause_idx, (error_name, clause_id)) in error_clauses.iter().enumerate() {
            let edge_clause = edge_try_err_base + clause_idx;
            if let Some(ASTNode::TryCatchClause(clause)) = ctx.ast.locate(*clause_id) {
                let clause = clause.clone();
                let body = ctx.codegen_node(clause.block);

                match error_name.as_str() {
                    "Error" => {
                        // catch Error(string memory reason) — match Revert::Error
                        let var_binding = if let Some(params_id) = clause.parameters {
                            if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(params_id) {
                                if !pl.parameters.is_empty() {
                                    if let Some(ASTNode::VariableDeclaration(v)) = ctx.ast.locate(pl.parameters[0]) {
                                        let var_name = format_ident!("{}", names::to_rust_ident(&v.name));
                                        Some(quote! { let mut #var_name = Value::String(__msg.clone()); })
                                    } else { None }
                                } else { None }
                            } else { None }
                        } else { None };
                        let binding = var_binding.unwrap_or_default();
                        branches.push(quote! {
                            if let Revert::Error { message: ref __msg } = __e {
                                ctx.coverage_hit(#edge_clause);
                                #binding
                                #body
                            }
                        });
                    }
                    "Panic" => {
                        // catch Panic(uint256 code) — match Revert::Panic
                        let var_binding = if let Some(params_id) = clause.parameters {
                            if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(params_id) {
                                if !pl.parameters.is_empty() {
                                    if let Some(ASTNode::VariableDeclaration(v)) = ctx.ast.locate(pl.parameters[0]) {
                                        let var_name = format_ident!("{}", names::to_rust_ident(&v.name));
                                        Some(quote! { let mut #var_name = Value::uint(256, U256::from(__code)); })
                                    } else { None }
                                } else { None }
                            } else { None }
                        } else { None };
                        let binding = var_binding.unwrap_or_default();
                        branches.push(quote! {
                            if let Revert::Panic { code: __code } = __e {
                                ctx.coverage_hit(#edge_clause);
                                #binding
                                #body
                            }
                        });
                    }
                    other if !other.is_empty() => {
                        // catch CustomError(uint a, string b) — match by selector
                        // Look up the error signature to compute selector
                        let error_sig = format!("{}({})", other, {
                            let mut param_types = Vec::new();
                            if let Some(params_id) = clause.parameters {
                                if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(params_id) {
                                    for &param_id in &pl.parameters {
                                        if let Some(ASTNode::VariableDeclaration(v)) = ctx.ast.locate(param_id) {
                                            param_types.push(crate::expressions::solidity_abi_type(&v.type_string));
                                        }
                                    }
                                }
                            }
                            param_types.join(",")
                        });
                        let mut var_bindings = Vec::new();
                        if let Some(params_id) = clause.parameters {
                            if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(params_id) {
                                // Build ABI type strings for decode
                                let mut abi_type_strs = Vec::new();
                                for &param_id in &pl.parameters {
                                    if let Some(ASTNode::VariableDeclaration(v)) = ctx.ast.locate(param_id) {
                                        abi_type_strs.push(crate::expressions::solidity_abi_type(&v.type_string));
                                    }
                                }
                                let type_strs = abi_type_strs.clone();
                                // Decode all params at once, then bind individually
                                var_bindings.push(quote! {
                                    let __types: Vec<abi::AbiType> = vec![#(abi::parse_abi_type(#type_strs)),*];
                                    let __decoded = abi::abi_decode(__data, &__types).unwrap_or_default();
                                });
                                for (i, &param_id) in pl.parameters.iter().enumerate() {
                                    if let Some(ASTNode::VariableDeclaration(v)) = ctx.ast.locate(param_id) {
                                        let var_name = format_ident!("{}", names::to_rust_ident(&v.name));
                                        var_bindings.push(quote! {
                                            let #var_name = __decoded.get(#i).cloned().unwrap_or(Value::Default);
                                        });
                                    }
                                }
                            }
                        }
                        branches.push(quote! {
                            if let Revert::Custom { selector: ref __sel, data: ref __data } = __e {
                                let __expected_sel = abi::function_selector(#error_sig);
                                if __sel[..] == __expected_sel[..] {
                                    ctx.coverage_hit(#edge_clause);
                                    #(#var_bindings)*
                                    #body
                                }
                            }
                        });
                    }
                    _ => {
                        // catch (bytes memory) — fallback for any error
                        has_fallback = true;
                        let var_binding = if let Some(params_id) = clause.parameters {
                            if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(params_id) {
                                if !pl.parameters.is_empty() {
                                    if let Some(ASTNode::VariableDeclaration(v)) = ctx.ast.locate(pl.parameters[0]) {
                                        let var_name = format_ident!("{}", names::to_rust_ident(&v.name));
                                        Some(quote! {
                                            let mut #var_name = match &__e {
                                                Revert::Error { message } => Value::Bytes(abi::encode_error_string(message)),
                                                Revert::Panic { code } => Value::Bytes(abi::encode_panic(*code)),
                                                Revert::Custom { selector, data } => {
                                                    let mut __full = selector.to_vec();
                                                    __full.extend_from_slice(data);
                                                    Value::Bytes(__full)
                                                }
                                                Revert::Raw { data } => Value::Bytes(data.clone()),
                                            };
                                        })
                                    } else { None }
                                } else { None }
                            } else { None }
                        } else { None };
                        let binding = var_binding.unwrap_or_default();
                        branches.push(quote! {
                            {
                                ctx.coverage_hit(#edge_clause);
                                #binding
                                #body
                            }
                        });
                    }
                }
            }
        }

        // Build the if/else chain
        if branches.len() == 1 && has_fallback {
            let b = &branches[0];
            quote! { Err(__e) => #b }
        } else {
            let mut chain = TokenStream::new();
            for (i, branch) in branches.iter().enumerate() {
                if i == 0 {
                    chain = branch.clone();
                } else if i == branches.len() - 1 && has_fallback {
                    chain = quote! { #chain else #branch };
                } else {
                    chain = quote! { #chain else #branch };
                }
            }
            if !has_fallback {
                chain = quote! { #chain else { return Err(__e); } };
            }
            quote! { Err(__e) => { #chain } }
        }
    };

    quote! {
        match (|| -> EngineResult<Value> { Ok(#ext_call) })() {
            #ok_arm,
            #catch_body,
        }
    }
}

/// Generate code for InlineAssembly.
pub fn codegen_inline_assembly(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::InlineAssembly(ia)) => ia.clone(),
        _ => return TokenStream::new(),
    };

    if let Some(yul_body) = stmt.yul_body {
        let body = crate::yul::codegen_yul_block(ctx, yul_body);

        // Parse external_references to find Solidity variables referenced in the Yul block.
        // These need to be converted from Value→U256 at entry and U256→Value at exit.
        let mut ext_vars = std::collections::BTreeMap::new(); // name → decl_id (deduped)
        for ext_ref in &stmt.external_references {
            if let Some(decl_id) = ext_ref.get("declaration").and_then(|d| d.as_i64()) {
                if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(decl_id) {
                    if !var.name.is_empty() {
                        ext_vars.insert(var.name.clone(), decl_id);
                    }
                }
            }
        }

        if ext_vars.is_empty() {
            // No external references — swap mem from ctx, emit body, swap back
            quote! { /* assembly */ {
                let mut __mem = std::mem::take(&mut ctx.mem);
                #body
                ctx.mem = __mem;
            } }
        } else {
            // Store the set of external variable names in context for Yul codegen
            // to wrap references with .to_u256() and assignments with Value::uint(256, ...)
            let ext_names: std::collections::HashSet<String> = ext_vars.keys().cloned().collect();
            // Track which external vars are constants (need () call syntax)
            let ext_consts: std::collections::HashSet<String> = ext_vars.iter()
                .filter_map(|(name, &decl_id)| {
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(decl_id) {
                        if var.constant { return Some(name.clone()); }
                    }
                    None
                })
                .collect();
            // Track type info for each external variable (for signed int wrapping)
            let ext_types: std::collections::HashMap<String, String> = ext_vars.iter()
                .filter_map(|(name, &decl_id)| {
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(decl_id) {
                        if !var.type_string.is_empty() {
                            return Some((name.clone(), var.type_string.clone()));
                        }
                    }
                    None
                })
                .collect();
            // Detect bytes/string external vars that need marshaling into __mem
            // Exclude storage vars (they use the storage param model, not memory marshaling)
            let bytes_vars: std::collections::HashSet<String> = ext_vars.iter()
                .filter_map(|(name, &decl_id)| {
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(decl_id) {
                        let ts = &var.type_string;
                        // Skip storage variables
                        if var.state_variable || ts.contains("storage")
                            || matches!(var.storage_location, solc_ast_rs::ast::constants::DataLocation::Storage)
                        {
                            return None;
                        }
                        if ts == "bytes" || ts == "bytes memory" || ts == "bytes calldata"
                            || ts == "string" || ts == "string memory" || ts == "string calldata"
                        {
                            return Some(name.clone());
                        }
                    }
                    None
                })
                .collect();

            // Detect memory/calldata array INPUT vars that need marshaling into __mem
            // (e.g. uint256[] memory arr used in assembly as a raw memory pointer)
            // Only marshal INPUT parameters (being READ by assembly), not return parameters
            // (being WRITTEN by assembly — those get decoded in the post-assembly step).
            let array_marshal_vars: std::collections::HashSet<String> = ext_vars.iter()
                .filter_map(|(name, &decl_id)| {
                    if bytes_vars.contains(name) { return None; }
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(decl_id) {
                        let ts = &var.type_string;
                        if !ts.contains("[]") || ts.starts_with("mapping(") {
                            return None;
                        }
                        // Skip storage arrays (those use Value model directly)
                        if var.state_variable || ts.contains("storage")
                            || matches!(var.storage_location, solc_ast_rs::ast::constants::DataLocation::Storage)
                        {
                            return None;
                        }
                        // Skip return parameters — they are WRITTEN by assembly, not read
                        let is_return_param = if var.scope > 0 {
                            if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(var.scope) {
                                if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(fd.return_parameters) {
                                    pl.parameters.contains(&decl_id)
                                } else { false }
                            } else { false }
                        } else { false };
                        if is_return_param { return None; }
                        // Memory or calldata arrays need marshaling
                        let is_memory = ts.contains("memory")
                            || matches!(var.storage_location, solc_ast_rs::ast::constants::DataLocation::Memory);
                        let is_calldata = ts.contains("calldata")
                            || matches!(var.storage_location, solc_ast_rs::ast::constants::DataLocation::CallData);
                        if is_memory || is_calldata {
                            return Some(name.clone());
                        }
                    }
                    None
                })
                .collect();

            ctx.yul_external_vars = ext_names;
            ctx.yul_external_constants = ext_consts;
            ctx.yul_external_var_types = ext_types;
            ctx.yul_external_bytes_vars = bytes_vars.clone();
            // Re-generate body with the external var info
            let body = crate::yul::codegen_yul_block(ctx, stmt.yul_body.unwrap());
            ctx.yul_external_vars.clear();
            ctx.yul_external_constants.clear();
            ctx.yul_external_var_types.clear();
            ctx.yul_external_bytes_vars.clear();

            // Generate marshaling code for bytes/string vars
            // Uses Value::uint(256, ptr) like arrays so post-assembly decode can read back
            let marshal_stmts: Vec<TokenStream> = bytes_vars.iter().map(|name| {
                let var_ident = format_ident!("{}", crate::names::to_rust_ident(name));
                quote! {
                    // Marshal bytes var into __mem as ABI memory layout: [length][data...]
                    // Skip if already a memory pointer (Value::Uint) — e.g., from array element access
                    // where the bytes element was already allocated in memory during array marshaling.
                    #var_ident = match &#var_ident {
                        Value::Uint { .. } => #var_ident.clone(),
                        _ => {
                            let __bytes_data = #var_ident.to_bytes();
                            let __ptr = yul_ops::mload(&mut __mem, U256::from(0x40u64));
                            let __ptr = if __ptr.is_zero() { U256::from(0x80u64) } else { __ptr };
                            yul_ops::mstore(&mut __mem, __ptr, U256::from(__bytes_data.len()));
                            __mem.write_bytes((__ptr + U256::from(32u64)).to::<u64>() as usize, &__bytes_data);
                            let __new_fp = __ptr + U256::from(32u64) + U256::from((__bytes_data.len() + 31) / 32 * 32);
                            yul_ops::mstore(&mut __mem, U256::from(0x40u64), __new_fp);
                            Value::uint(256u16, __ptr)
                        }
                    };
                }
            }).collect();

            // Generate marshaling code for array vars (serialize Value::Array into __mem)
            // The variable stays as Value (holding Value::uint(256, ptr)) so post-assembly
            // decode can convert it back to Value::Array.
            let array_marshal_stmts: Vec<TokenStream> = array_marshal_vars.iter().map(|name| {
                let var_ident = format_ident!("{}", crate::names::to_rust_ident(name));
                quote! {
                    // Marshal array var into __mem as EVM memory layout.
                    // For arrays of value types: [length][val0][val1]...
                    // For arrays of dynamic types (bytes/string): [length][ptr0][ptr1]...
                    //   where each ptr points to a separate memory allocation [len][data...]
                    // This matches Solidity's memory layout exactly.
                    if matches!(&#var_ident, Value::Array(_)) {
                        #var_ident = {
                            let __arr_elems = match &#var_ident {
                                Value::Array(a) => a.clone(),
                                _ => vec![],
                            };
                            let __ptr = {
                                let fp = yul_ops::mload(&mut __mem, U256::from(0x40u64));
                                if fp.is_zero() { U256::from(0x80u64) } else { fp }
                            };
                            let __arr_len = __arr_elems.len();
                            // Write array length at ptr
                            yul_ops::mstore(&mut __mem, __ptr, U256::from(__arr_len));
                            // Reserve header space: ptr + 32 + n*32
                            let __header_end = __ptr + U256::from(32u64) + U256::from(__arr_len as u64) * U256::from(32u64);
                            yul_ops::mstore(&mut __mem, U256::from(0x40u64), __header_end);
                            // Write each element
                            for (__i, __elem) in __arr_elems.iter().enumerate() {
                                let __slot = __ptr + U256::from(32u64) + U256::from(__i as u64) * U256::from(32u64);
                                let __elem_val = match __elem {
                                    // Dynamic bytes: allocate in memory, store pointer
                                    Value::Bytes(b) => {
                                        let __fp = yul_ops::mload(&mut __mem, U256::from(0x40u64));
                                        yul_ops::mstore(&mut __mem, __fp, U256::from(b.len()));
                                        __mem.write_bytes((__fp + U256::from(32u64)).to::<u64>() as usize, b);
                                        let __new_fp = __fp + U256::from(32u64) + U256::from((b.len() + 31) / 32 * 32);
                                        yul_ops::mstore(&mut __mem, U256::from(0x40u64), __new_fp);
                                        __fp
                                    }
                                    // Dynamic string: allocate in memory, store pointer
                                    Value::String(s) => {
                                        let b = s.as_bytes();
                                        let __fp = yul_ops::mload(&mut __mem, U256::from(0x40u64));
                                        yul_ops::mstore(&mut __mem, __fp, U256::from(b.len()));
                                        __mem.write_bytes((__fp + U256::from(32u64)).to::<u64>() as usize, b);
                                        let __new_fp = __fp + U256::from(32u64) + U256::from((b.len() + 31) / 32 * 32);
                                        yul_ops::mstore(&mut __mem, U256::from(0x40u64), __new_fp);
                                        __fp
                                    }
                                    // Value types: store directly
                                    _ => __elem.to_u256(),
                                };
                                yul_ops::mstore(&mut __mem, __slot, __elem_val);
                            }
                            Value::uint(256u16, __ptr)
                        };
                    }
                }
            }).collect();

            // Identify state variables referenced by the assembly block for materialize/reconcile.
            let state_ext_vars: Vec<(String, String)> = ext_vars.iter()
                .filter(|(_, &decl_id)| ctx.state_var_ids.contains(&decl_id))
                .filter_map(|(_name, &decl_id)| {
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(decl_id) {
                        let field_name = ctx.resolve_state_var_field_name(decl_id, &var.name);
                        Some((field_name, var.type_string.clone()))
                    } else {
                        None
                    }
                })
                .collect();

            // Only reconcile storage params if assembly actually writes to storage (sstore).
            let asm_has_sstore = assembly_contains_sstore(ctx, node_id);

            // Identify storage-ref parameters referenced in assembly (library functions).
            // After assembly, reconcile these params from ctx.storage.
            let storage_param_reconcile_stmts: Vec<TokenStream> = if !asm_has_sstore { vec![] } else { ext_vars.iter()
                .filter_map(|(name, &decl_id)| {
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(decl_id) {
                        if var.state_variable { return None; }
                        let is_storage_ref = matches!(var.storage_location, solc_ast_rs::ast::constants::DataLocation::Storage)
                            || var.type_string.contains("storage ref")
                            || var.type_string.contains("storage pointer");
                        if !is_storage_ref { return None; }
                        // Check if this is a function parameter (uses &mut Value) vs local variable
                        let is_fn_param = if var.scope > 0 {
                            if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(var.scope) {
                                if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(fd.parameters) {
                                    pl.parameters.contains(&decl_id)
                                } else { false }
                            } else { false }
                        } else { false };
                        let var_ident = format_ident!("{}", crate::names::to_rust_ident(name));
                        let param_name = name.as_str();
                        // After assembly, reconcile this storage param from ctx.storage.
                        // Use storage_ref_slots to find the slot.
                        let base_type = var.type_string.replace(" storage ref", "").replace(" storage pointer", "");
                        if base_type.contains("[]") {
                            // Array type: read length from slot, resize Value::Array
                            if is_fn_param {
                                Some(quote! {
                                    {
                                        let __slot = ctx.resolve_storage_ref(#param_name, &#var_ident);
                                        let __len = ctx.sload(__slot);
                                        let __len_usize = __len.as_limbs()[0] as usize;
                                        match #var_ident {
                                            Value::Array(ref mut a) => {
                                                a.resize(__len_usize, Value::Default);
                                            }
                                            _ => {
                                                let mut __arr = Vec::with_capacity(__len_usize);
                                                __arr.resize(__len_usize, Value::Default);
                                                *#var_ident = Value::Array(__arr);
                                            }
                                        }
                                    }
                                })
                            } else {
                                Some(quote! {
                                    {
                                        let __slot = ctx.resolve_storage_ref(#param_name, &#var_ident);
                                        let __len = ctx.sload(__slot);
                                        let __len_usize = __len.as_limbs()[0] as usize;
                                        match &mut #var_ident {
                                            Value::Array(a) => {
                                                a.resize(__len_usize, Value::Default);
                                            }
                                            _ => {
                                                let mut __arr = Vec::with_capacity(__len_usize);
                                                __arr.resize(__len_usize, Value::Default);
                                                #var_ident = Value::Array(__arr);
                                            }
                                        }
                                    }
                                })
                            }
                        } else {
                            // Simple value type: read from slot
                            if is_fn_param {
                                Some(quote! {
                                    {
                                        let __slot = ctx.resolve_storage_ref(#param_name, &#var_ident);
                                        let __val = ctx.sload(__slot);
                                        *#var_ident = Value::uint(256u16, __val);
                                    }
                                })
                            } else {
                                Some(quote! {
                                    {
                                        let __slot = ctx.resolve_storage_ref(#param_name, &#var_ident);
                                        let __val = ctx.sload(__slot);
                                        #var_ident = Value::uint(256u16, __val);
                                    }
                                })
                            }
                        }
                    } else {
                        None
                    }
                })
                .collect() };

            // Generate materialize/reconcile if any state vars are referenced
            let (mat_prologue, mat_epilogue) = if !state_ext_vars.is_empty() {
                if let Some(ref layout) = ctx.storage_layout {
                    generate_materialize_reconcile(layout, &state_ext_vars, Some(ctx.ast))
                } else {
                    (TokenStream::new(), TokenStream::new())
                }
            } else {
                (TokenStream::new(), TokenStream::new())
            };

            // Generate post-assembly decode for LOCAL array-typed variables
            // (assembly may construct arrays in memory as [length][elem0][elem1]...)
            // Only for local variables (not function parameters, which already hold Value::Array)
            let array_decode_stmts: Vec<TokenStream> = ext_vars.iter()
                .filter_map(|(name, &decl_id)| {
                    if bytes_vars.contains(name) { return None; }
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(decl_id) {
                        let ts = &var.type_string;
                        // Only decode local memory arrays, skip:
                        // - storage refs (use Value::Array directly)
                        // - function parameters (already Value::Array, not memory-constructed)
                        // Only decode LOCAL vars, NOT function parameters.
                        // Check if this var is a parameter by looking at the enclosing
                        // FunctionDefinition's parameter lists.
                        // Only skip INPUT parameters (already hold Value::Array).
                        // Return parameters assigned in assembly DO need decoding.
                        let is_input_param = if var.scope > 0 {
                            if let Some(ASTNode::FunctionDefinition(fd)) = ctx.ast.locate(var.scope) {
                                if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(fd.parameters) {
                                    pl.parameters.contains(&decl_id)
                                } else { false }
                            } else {
                                false
                            }
                        } else {
                            false
                        };
                        let is_local = !var.state_variable
                            && !is_input_param
                            && !matches!(var.storage_location, solc_ast_rs::ast::constants::DataLocation::Storage)
                            && !ts.contains("storage");
                        if ts.contains("[]") && !ts.starts_with("mapping(") && is_local {
                            let var_ident = format_ident!("{}", crate::names::to_rust_ident(name));
                            return Some(quote! {
                                // Decode memory-layout array back to Value::Array
                                #var_ident = {
                                    let __ptr = #var_ident.to_u256();
                                    let __len = yul_ops::mload(&mut __mem, __ptr).to::<u64>() as usize;
                                    let mut __elems = Vec::with_capacity(__len);
                                    for __i in 0..__len {
                                        let __elem_ptr = __ptr + U256::from(32u64) + U256::from(__i as u64) * U256::from(32u64);
                                        __elems.push(Value::uint(256u16, yul_ops::mload(&mut __mem, __elem_ptr)));
                                    }
                                    Value::Array(__elems)
                                };
                            });
                        }
                    }
                    None
                })
                .collect();

            // Register marshaled bytes vars for function-level decode (before return).
            // Don't decode here — later code may still use the pointer (e.g., Strings
            // computes `ptr = buffer + 0x20 + length` and writes digits via mstore8(ptr)).
            // The decode happens at explicit `return` statements via
            // `codegen_return_expr_with_bytes_decode`, and at the implicit function return
            // for named return parameters.
            for (name, &decl_id) in &ext_vars {
                if !bytes_vars.contains(name) { continue; }
                if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(decl_id) {
                    let rust_name = crate::names::to_rust_ident(name);
                    let is_string = var.type_string.contains("string");
                    if !ctx.fn_marshaled_bytes_vars.iter().any(|(n, _)| n == &rust_name) {
                        ctx.fn_marshaled_bytes_vars.push((rust_name, is_string));
                    }
                }
            }

            // Generate post-assembly decode for fixed-bytes (bytesN) typed variables.
            // Assembly produces Value::uint(256, mload_result) but Solidity treats bytesN
            // as left-aligned. Converting to Value::FixedBytes ensures correct truncation
            // semantics (bytes32→bytes1 takes the HIGH byte, not the low byte).
            let fixed_bytes_decode_stmts: Vec<TokenStream> = ext_vars.iter()
                .filter_map(|(name, &decl_id)| {
                    if bytes_vars.contains(name) { return None; } // skip bytes memory vars
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(decl_id) {
                        // Skip constants (immutable, generated as functions)
                        if var.constant { return None; }
                        // Skip state variables
                        if var.state_variable { return None; }
                        // Skip storage refs
                        if matches!(var.storage_location, solc_ast_rs::ast::constants::DataLocation::Storage)
                            || var.type_string.contains("storage") { return None; }
                        let ts = &var.type_string;
                        // Match "bytes1" through "bytes32" (fixed-size byte arrays)
                        if let Some(rest) = ts.strip_prefix("bytes") {
                            if let Ok(n) = rest.parse::<u8>() {
                                if n >= 1 && n <= 32 {
                                    let var_ident = format_ident!("{}", crate::names::to_rust_ident(name));
                                    let size_lit = proc_macro2::Literal::u8_unsuffixed(n);
                                    return Some(quote! {
                                        // Convert uint256 back to bytesN (left-aligned)
                                        if let Value::Uint { val: __v, .. } = &#var_ident {
                                            let __be = __v.to_be_bytes::<32>();
                                            #var_ident = Value::FixedBytes { size: #size_lit, val: __be };
                                        }
                                    });
                                }
                            }
                        }
                    }
                    None
                })
                .collect();

            quote! { /* assembly */ {
                let mut __mem = std::mem::take(&mut ctx.mem);
                #(#marshal_stmts)*
                #(#array_marshal_stmts)*
                #mat_prologue
                #body
                #mat_epilogue
                #(#storage_param_reconcile_stmts)*
                #(#array_decode_stmts)*
                #(#fixed_bytes_decode_stmts)*
                ctx.mem = __mem;
            } }
        }
    } else {
        quote! { /* assembly (legacy) */ }
    }
}

/// Check if an InlineAssembly node (or its Yul body) contains an `sstore` call.
fn assembly_contains_sstore(ctx: &CodegenCtx, node_id: NodeId) -> bool {
    fn walk_for_sstore(ctx: &CodegenCtx, nid: NodeId) -> bool {
        let node = match ctx.ast.locate(nid) {
            Some(n) => n.clone(),
            None => return false,
        };
        match &node {
            ASTNode::YulFunctionCall(yfc) => {
                if let Some(ASTNode::YulIdentifier(yi)) = ctx.ast.locate(yfc.function_name) {
                    if yi.name == "sstore" {
                        return true;
                    }
                }
                yfc.arguments.iter().any(|&a| walk_for_sstore(ctx, a))
            }
            _ => node.children_ids().iter().any(|&c| walk_for_sstore(ctx, c)),
        }
    }
    walk_for_sstore(ctx, node_id)
}

/// Generate materialize prologue and reconcile epilogue for state vars in assembly blocks.
fn generate_materialize_reconcile(
    layout: &[crate::storage_layout::SlotAssignment],
    state_ext_vars: &[(String, String)], // (field_name, type_string)
    ast: Option<&solc_ast_rs::ast::context::ASTContext>,
) -> (TokenStream, TokenStream) {
    use quote::format_ident;

    // Build VarSlotInfo entries for state vars that appear in both the layout and the ext var list
    let mut var_infos = Vec::new();
    let mut field_idents_ref = Vec::new();   // for materialize: (&str, &self.field)
    let mut field_idents_mut = Vec::new();   // for reconcile: (&str, &mut self.field)

    for (field_name, _type_string) in state_ext_vars {
        if let Some(slot) = layout.iter().find(|s| s.var_name == *field_name) {
            let name_str = &slot.var_name;
            let type_str = &slot.type_string;
            let slot_val = slot.slot;
            let offset = slot.offset;
            let size_bytes = slot.size_bytes;
            let field_ident = format_ident!("{}", crate::names::to_rust_ident(field_name));

            // Generate struct_fields for struct-typed vars
            let struct_fields_tokens = if type_str.starts_with("struct ") && ast.is_some() {
                let ast_ref = ast.unwrap();
                if let Some(struct_def_id) = crate::storage_layout::resolve_struct_def_id(ast_ref, slot.var_id) {
                    let fields_layout = crate::storage_layout::compute_struct_fields_layout(ast_ref, struct_def_id);
                    let sf_items: Vec<_> = fields_layout.iter().map(|(name, ts, s, o, sz)| {
                        quote! {
                            sol_sym_engine::storage_oracle::VarSlotInfo {
                                var_name: #name,
                                type_string: #ts.into(),
                                base_slot: U256::from(#s),
                                offset: #o,
                                size_bytes: #sz,
                                struct_fields: vec![],
                            }
                        }
                    }).collect();
                    quote! { vec![#(#sf_items),*] }
                } else {
                    quote! { vec![] }
                }
            } else {
                quote! { vec![] }
            };

            var_infos.push(quote! {
                sol_sym_engine::storage_oracle::VarSlotInfo {
                    var_name: #name_str,
                    type_string: #type_str.into(),
                    base_slot: U256::from(#slot_val),
                    offset: #offset,
                    size_bytes: #size_bytes,
                    struct_fields: #struct_fields_tokens,
                }
            });

            field_idents_ref.push(quote! { (#name_str, &self.#field_ident) });
            field_idents_mut.push(quote! { (#name_str, &mut self.#field_ident) });
        }
    }

    if var_infos.is_empty() {
        return (TokenStream::new(), TokenStream::new());
    }

    let prologue = quote! {
        let __materialize_snapshot = {
            let __layout = sol_sym_engine::storage_oracle::ContractStorageLayout {
                vars: vec![#(#var_infos),*],
            };
            let mut __keccak_log = sol_sym_engine::storage_oracle::KeccakLog::new();
            let __fields: Vec<(&str, &Value)> = vec![#(#field_idents_ref),*];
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
            let __keccak_log = ctx.keccak_log.take().unwrap_or_default();
            {
                let __storage = std::rc::Rc::make_mut(&mut ctx.storage).entry(ctx.this).or_default();
                let mut __fields_mut: Vec<(&str, &mut Value)> = vec![#(#field_idents_mut),*];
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
