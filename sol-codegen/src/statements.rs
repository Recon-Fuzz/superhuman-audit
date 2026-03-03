use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use solc_ast_rs::ast::nodes::*;
use solc_ast_rs::ast::node_id::NodeId;
use crate::codegen::CodegenCtx;
use crate::expressions::{codegen_expr, codegen_assignment_as_stmt};
use crate::names;
use crate::type_mapping;

/// Check if an event's referenced declaration belongs to a library contract.
/// Returns the library name if so.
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
            if cd.kind == solc_ast_rs::ContractKind::Library && cd.children.contains(&ref_id) {
                // This event is from a library — check if it's the current contract's own library
                if ctx.current_contract_id.map_or(true, |c| c != cd.base.id) {
                    return Some(cd.name.clone());
                }
            }
        }
    }
    None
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

/// Generate code for an UncheckedBlock.
pub fn codegen_unchecked_block(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let block = match ctx.ast.locate(node_id) {
        Some(ASTNode::UncheckedBlock(b)) => b.clone(),
        _ => return TokenStream::new(),
    };

    let stmts: Vec<TokenStream> = block.statements.iter().map(|&s| ctx.codegen_node(s)).collect();
    quote! {
        {
            let __saved_arith = ctx.arith_mode;
            ctx.arith_mode = ArithMode::Unchecked;
            #(#stmts)*
            ctx.arith_mode = __saved_arith;
        }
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

    if let Some(false_body_id) = stmt.false_body {
        let false_body = ensure_braces(ctx, false_body_id);
        quote! {
            if (#cond).is_true() #true_body else #false_body
        }
    } else {
        quote! {
            if (#cond).is_true() #true_body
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
    let body = ctx.codegen_node(stmt.body);
    quote! {
        while ({ let __c = #cond; __c.is_true() }) #body
    }
}

/// Generate code for a DoWhileStatement.
pub fn codegen_do_while(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::DoWhileStatement(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    let cond = codegen_expr(ctx, stmt.condition);
    let body = ctx.codegen_node(stmt.body);
    quote! {
        loop {
            #body
            if !({ let __c = #cond; __c.is_true() }) { break; }
        }
    }
}

/// Generate code for a ForStatement.
pub fn codegen_for(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::ForStatement(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    let init = stmt.initialization_expression.map(|id| ctx.codegen_node(id))
        .unwrap_or_default();
    let cond = stmt.condition.map(|id| {
        let c = codegen_expr(ctx, id);
        quote! { if !({ let __c = #c; __c.is_true() }) { break; } }
    }).unwrap_or_default();
    let incr = stmt.loop_expression.map(|id| ctx.codegen_node(id))
        .unwrap_or_default();
    let body = ctx.codegen_node(stmt.body);

    quote! {
        {
            #init
            loop {
                #cond
                #body
                #incr
            }
        }
    }
}

/// Generate code for a Return statement.
/// When inside a modifier body with post-placeholder cleanup, emits `break '__mod_body`
/// instead of `return` so the modifier cleanup code (e.g., reentrancy guard reset) runs.
pub fn codegen_return(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::Return(r)) => r.clone(),
        _ => return TokenStream::new(),
    };

    if ctx.modifier_body_depth > 0 {
        // Inside modifier body — break to labeled block instead of returning.
        // Wraps in Some() so the fallthrough can be None (no explicit return).
        if let Some(expr_id) = stmt.expression {
            let expr = codegen_expr(ctx, expr_id);
            quote! { break '__mod_body Some(Ok(#expr)); }
        } else {
            quote! { break '__mod_body Some(Ok(())); }
        }
    } else {
        if let Some(expr_id) = stmt.expression {
            let expr = codegen_expr(ctx, expr_id);
            quote! { return Ok(#expr); }
        } else {
            quote! { return Ok(()); }
        }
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
        let arg_refs: Vec<TokenStream> = args.iter().map(|a| quote! { &#a }).collect();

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
            if let Some(lib_name) = event_lib {
                let lib_mod = format_ident!("{}", crate::names::to_rust_struct_name(&lib_name));
                return quote! { #lib_mod::#fn_name(ctx, #(#arg_refs),*); };
            } else if ctx.in_library {
                return quote! { #fn_name(ctx, #(#arg_refs),*); };
            } else {
                return quote! { self.#fn_name(ctx, #(#arg_refs),*); };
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

        quote! {
            return Err(abi::encode_custom_error(#error_sig, &[#(#args),*]));
        }
    } else {
        quote! { return Err(Revert::error("revert")); }
    }
}

/// Resolve the error signature from a FunctionCall expression that references an ErrorDefinition.
fn resolve_error_signature(ctx: &CodegenCtx, expr_id: NodeId) -> String {
    let ref_id = match ctx.ast.locate(expr_id) {
        Some(ASTNode::Identifier(ident)) => ident.referenced_declaration,
        Some(ASTNode::IdentifierPath(ip)) => ip.referenced_declaration,
        Some(ASTNode::MemberAccess(ma)) => ma.referenced_declaration,
        _ => -1,
    };

    if ref_id > 0 {
        if let Some(ASTNode::ErrorDefinition(ed)) = ctx.ast.locate(ref_id) {
            if let Some(ref sig) = ed.signature {
                return sig.clone();
            }
            return ed.name.clone();
        }
    }

    // Fallback to the name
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

    // Generate match arms for each clause
    let mut ok_arm = TokenStream::new();
    let mut catch_body = TokenStream::new();
    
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
                            ok_arm = quote! { Ok(__try_ret) => { #(#bindings)* #body } };
                        } else if !pl.parameters.is_empty() {
                            let var = if let Some(ASTNode::VariableDeclaration(v)) = ctx.ast.locate(pl.parameters[0]) {
                                format_ident!("{}", names::to_rust_ident(&v.name))
                            } else {
                                format_ident!("__ret")
                            };
                            ok_arm = quote! { Ok(#var) => #body };
                        } else {
                            ok_arm = quote! { Ok(_) => #body };
                        }
                    }
                } else {
                    ok_arm = quote! { Ok(_) => #body };
                }
            } else {
                error_clauses.push((clause.error_name.clone(), clause_id));
            }
        }
    }

    // Build error matching: if/else chain on error type
    if error_clauses.is_empty() {
        catch_body = quote! { Err(__e) => { return Err(__e); } };
    } else {
        let mut branches = Vec::new();
        let mut has_fallback = false;

        for (error_name, clause_id) in &error_clauses {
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
                                        Some(quote! { let #var_name = Value::String(__msg.clone()); })
                                    } else { None }
                                } else { None }
                            } else { None }
                        } else { None };
                        let binding = var_binding.unwrap_or_default();
                        branches.push(quote! {
                            if let Revert::Error { message: ref __msg } = __e {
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
                                        Some(quote! { let #var_name = Value::uint(256, U256::from(__code)); })
                                    } else { None }
                                } else { None }
                            } else { None }
                        } else { None };
                        let binding = var_binding.unwrap_or_default();
                        branches.push(quote! {
                            if let Revert::Panic { code: __code } = __e {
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
                                            let #var_name = match &__e {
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
            catch_body = quote! { Err(__e) => #b };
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
            catch_body = quote! { Err(__e) => { #chain } };
        }
    }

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
            // No external references — emit directly
            quote! { /* assembly */ #body }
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
            let bytes_vars: std::collections::HashSet<String> = ext_vars.iter()
                .filter_map(|(name, &decl_id)| {
                    if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(decl_id) {
                        let ts = &var.type_string;
                        if ts == "bytes" || ts == "bytes memory" || ts == "bytes calldata"
                            || ts == "string" || ts == "string memory" || ts == "string calldata"
                        {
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
            let marshal_stmts: Vec<TokenStream> = bytes_vars.iter().map(|name| {
                let var_ident = format_ident!("{}", crate::names::to_rust_ident(name));
                quote! {
                    // Marshal bytes var into __mem as ABI memory layout: [length][data...]
                    let mut #var_ident: U256 = {
                        let __bytes_data = #var_ident.to_bytes();
                        let __ptr = yul_ops::mload(&mut __mem, U256::from(0x40u64));
                        // Ensure free memory pointer is initialized
                        let __ptr = if __ptr.is_zero() { U256::from(0x80u64) } else { __ptr };
                        // Write length at ptr
                        yul_ops::mstore(&mut __mem, __ptr, U256::from(__bytes_data.len()));
                        // Write data at ptr + 32
                        __mem.write_bytes((__ptr + U256::from(32u64)).to::<u64>() as usize, &__bytes_data);
                        // Update free memory pointer (align to 32 bytes)
                        let __new_fp = __ptr + U256::from(32u64) + U256::from((__bytes_data.len() + 31) / 32 * 32);
                        yul_ops::mstore(&mut __mem, U256::from(0x40u64), __new_fp);
                        __ptr
                    };
                }
            }).collect();

            if marshal_stmts.is_empty() {
                quote! { /* assembly */ #body }
            } else {
                quote! { /* assembly */ { #(#marshal_stmts)* #body } }
            }
        }
    } else {
        quote! { /* assembly (legacy) */ }
    }
}
