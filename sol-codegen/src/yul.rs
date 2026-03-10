use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use solc_ast_rs::ast::nodes::*;
use solc_ast_rs::ast::node_id::NodeId;

use crate::codegen::CodegenCtx;
use crate::names;

/// Generate code for a YulBlock (wrapped in braces).
pub fn codegen_yul_block(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let block = match ctx.ast.locate(node_id) {
        Some(ASTNode::YulBlock(b)) => b.clone(),
        _ => return TokenStream::new(),
    };

    let stmts: Vec<TokenStream> = block.statements.iter().map(|&s| ctx.codegen_node(s)).collect();
    quote! { { #(#stmts)* } }
}

/// Generate a YulBlock's statements WITHOUT wrapping braces (for for-loop pre/post).
fn codegen_yul_block_inner(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let block = match ctx.ast.locate(node_id) {
        Some(ASTNode::YulBlock(b)) => b.clone(),
        _ => return TokenStream::new(),
    };

    let stmts: Vec<TokenStream> = block.statements.iter().map(|&s| ctx.codegen_node(s)).collect();
    quote! { #(#stmts)* }
}

/// Generate code for a YulVariableDeclaration.
pub fn codegen_yul_var_decl(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let decl = match ctx.ast.locate(node_id) {
        Some(ASTNode::YulVariableDeclaration(d)) => d.clone(),
        _ => return TokenStream::new(),
    };

    let init = decl.value.map(|v| codegen_yul_expr(ctx, v))
        .unwrap_or_else(|| quote! { U256::ZERO });

    if decl.variables.len() == 1 {
        let var_name = yul_var_name(ctx, decl.variables[0]);
        quote! { let mut #var_name: U256 = #init; }
    } else {
        // Multi-value: let (a, b) = ...
        let names: Vec<_> = decl.variables.iter().map(|&v| yul_var_name(ctx, v)).collect();
        // For now, init is a single value — multi-return from Yul functions needs tuple
        let temp = ctx.fresh_temp("yul");
        let mut assigns = Vec::new();
        for (i, name) in names.iter().enumerate() {
            let idx = syn::Index::from(i);
            assigns.push(quote! { let mut #name: U256 = #temp.#idx; });
        }
        quote! {
            let #temp = #init;
            #(#assigns)*
        }
    }
}

/// Generate code for a YulAssignment.
pub fn codegen_yul_assignment(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let asgn = match ctx.ast.locate(node_id) {
        Some(ASTNode::YulAssignment(a)) => a.clone(),
        _ => return TokenStream::new(),
    };

    let value = codegen_yul_expr(ctx, asgn.value);

    if asgn.variable_names.len() == 1 {
        let var_name_str = if let Some(ASTNode::YulIdentifier(ident)) = ctx.ast.locate(asgn.variable_names[0]) {
            Some(ident.name.clone())
        } else {
            None
        };

        // Handle `.slot` and `.offset` assignments on storage reference variables.
        // `r.slot := expr` → assign the slot value to the base variable `r`.
        // `r.offset := expr` → no-op (byte offset within slot, not applicable).
        if let Some(ref name) = var_name_str {
            if let Some(base) = name.strip_suffix(".slot") {
                let base_ident = format_ident!("{}", names::to_rust_ident(base));
                if ctx.yul_external_vars.contains(base) {
                    // External var is Value type — wrap U256 back to Value
                    return quote! { #base_ident = Value::uint(256u16, #value); };
                }
                // Yul locals or already-marshaled bytes/string vars — assign U256 directly
                return quote! { #base_ident = #value; };
            }
            if name.ends_with(".offset") {
                // Byte offset within a storage slot — not meaningful in our engine
                return TokenStream::new();
            }
        }

        let var = yul_ident_name(ctx, asgn.variable_names[0]);
        if var_name_str.as_ref().map_or(false, |n| ctx.yul_external_vars.contains(n))
        {
            // Check type string to determine wrapping behavior
            let type_str = var_name_str.as_ref()
                .and_then(|n| ctx.yul_external_var_types.get(n))
                .cloned()
                .unwrap_or_default();

            // Non-state-var reference types (storage params): assignment is a Value copy
            let is_reference_type = type_str.contains("[]")
                || type_str.starts_with("struct ")
                || type_str.starts_with("mapping(");
            let is_non_state_var = var_name_str.as_ref().map_or(true, |name| {
                !ctx.state_var_ids.iter().any(|&id| {
                    ctx.ast.locate(id).map_or(false, |n| {
                        if let ASTNode::VariableDeclaration(v) = n { v.name == *name } else { false }
                    })
                })
            });

            if is_reference_type && is_non_state_var {
                // Storage param reference type — `result := store` is a Value copy
                if let Some(ASTNode::YulIdentifier(rhs_ident)) = ctx.ast.locate(asgn.value) {
                    if ctx.yul_external_vars.contains(&rhs_ident.name)
                    {
                        let rhs_type = ctx.yul_external_var_types.get(&rhs_ident.name)
                            .cloned()
                            .unwrap_or_default();
                        let rhs_is_ref = rhs_type.contains("[]")
                            || rhs_type.starts_with("struct ")
                            || rhs_type.starts_with("mapping(");
                        if rhs_is_ref {
                            let rhs_name = format_ident!("{}", names::to_rust_ident(&rhs_ident.name));
                            return quote! { #var = #rhs_name.clone(); };
                        }
                    }
                }
                // RHS is a U256 yul expression — wrap for Value compatibility
                return quote! { #var = Value::uint(256u16, #value); };
            }

            if type_str.starts_with("int") {
                // Signed integer type
                let bits: u16 = type_str.strip_prefix("int")
                    .and_then(|s| if s.is_empty() { Some(256u16) } else { s.parse().ok() })
                    .unwrap_or(256);
                let bits_lit = proc_macro2::Literal::u16_unsuffixed(bits);
                quote! { #var = Value::Int { bits: #bits_lit, val: alloy_primitives::I256::from_raw(#value) }; }
            } else {
                quote! { #var = Value::uint(256u16, #value); }
            }
        } else {
            quote! { #var = #value; }
        }
    } else {
        let temp = ctx.fresh_temp("yul");
        let mut assigns = Vec::new();
        for (i, &vid) in asgn.variable_names.iter().enumerate() {
            let name = yul_ident_name(ctx, vid);
            let idx = syn::Index::from(i);
            assigns.push(quote! { #name = #temp.#idx; });
        }
        quote! {
            let #temp = #value;
            #(#assigns)*
        }
    }
}

/// Generate code for a YulExpressionStatement.
pub fn codegen_yul_expr_stmt(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::YulExpressionStatement(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    let expr = codegen_yul_expr(ctx, stmt.expression);
    quote! { #expr; }
}

/// Generate code for a YulIf.
pub fn codegen_yul_if(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::YulIf(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    let cond = codegen_yul_expr(ctx, stmt.condition);
    let body = codegen_yul_block(ctx, stmt.body);
    let base = ctx.alloc_edge_ids(2);
    let edge_true = base;
    let edge_false = base + 1;
    quote! { if !#cond.is_zero() { ctx.coverage_hit(#edge_true); #body } else { ctx.coverage_hit(#edge_false); } }
}

/// Generate code for a YulSwitch.
pub fn codegen_yul_switch(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::YulSwitch(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    let expr = codegen_yul_expr(ctx, stmt.expression);
    let temp = ctx.fresh_temp("sw");

    // Allocate coverage edges: one per case + one for default
    let case_count = stmt.cases.len();
    let switch_edge_base = ctx.alloc_edge_ids(case_count + 1);

    let mut arms = Vec::new();
    let mut default_body = None;
    let mut case_idx = 0usize;

    for &case_id in &stmt.cases {
        if let Some(ASTNode::YulCase(case)) = ctx.ast.locate(case_id) {
            let body = codegen_yul_block(ctx, case.body);
            let edge = switch_edge_base + case_idx;
            case_idx += 1;
            match &case.value {
                YulCaseValue::Default => {
                    default_body = Some(quote! { { ctx.coverage_hit(#edge); #body } });
                }
                YulCaseValue::Node(lit_id) => {
                    let lit = codegen_yul_expr(ctx, *lit_id);
                    arms.push(quote! { if #temp == #lit { ctx.coverage_hit(#edge); #body } });
                }
            }
        }
    }

    // Build if / else if / else chain manually
    let mut chain = TokenStream::new();
    for (i, arm) in arms.iter().enumerate() {
        if i == 0 {
            chain.extend(arm.clone());
        } else {
            chain.extend(quote! { else });
            chain.extend(arm.clone());
        }
    }
    if let Some(body) = default_body {
        if arms.is_empty() {
            chain.extend(body);
        } else {
            chain.extend(quote! { else #body });
        }
    }

    quote! {
        {
            let #temp = #expr;
            #chain
        }
    }
}

/// Generate code for a YulForLoop.
///
/// Yul `continue` must execute the post block before re-checking the condition.
/// We use a labeled block for the body so `YulContinue` emits `break '__yul_for_body`
/// which jumps past the body but still executes the post block.
pub fn codegen_yul_for(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let stmt = match ctx.ast.locate(node_id) {
        Some(ASTNode::YulForLoop(s)) => s.clone(),
        _ => return TokenStream::new(),
    };

    let label_id = ctx.next_label_id();
    let body_label = syn::Lifetime::new(
        &format!("'__yul_for_body_{}", label_id),
        proc_macro2::Span::call_site(),
    );

    let base = ctx.alloc_edge_ids(2);
    let edge_enter = base;
    let edge_exit = base + 1;

    // pre block statements are inlined (not wrapped) so vars are in scope for the loop
    let pre = codegen_yul_block_inner(ctx, stmt.pre);
    let cond = codegen_yul_expr(ctx, stmt.condition);
    let post = codegen_yul_block_inner(ctx, stmt.post);

    // Push the label so YulContinue can reference it
    ctx.yul_for_labels.push(body_label.clone());
    let body = codegen_yul_block(ctx, stmt.body);
    ctx.yul_for_labels.pop();

    quote! {
        {
            #pre
            loop {
                if (#cond).is_zero() { ctx.coverage_hit(#edge_exit); break; }
                ctx.coverage_hit(#edge_enter);
                #body_label: {
                    #body
                }
                #post
            }
        }
    }
}

/// Generate code for a YulFunctionDefinition.
pub fn codegen_yul_fn_def(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let func = match ctx.ast.locate(node_id) {
        Some(ASTNode::YulFunctionDefinition(f)) => f.clone(),
        _ => return TokenStream::new(),
    };

    let fn_name = format_ident!("yul_{}", names::to_rust_ident(&func.name));

    let params: Vec<_> = func.parameters.iter().map(|&p| {
        let name = yul_var_name(ctx, p);
        quote! { #name: U256 }
    }).collect();

    let ret_vars: Vec<_> = func.return_variables.iter().map(|&r| yul_var_name(ctx, r)).collect();
    let ret_inits: Vec<_> = ret_vars.iter().map(|n| quote! { let mut #n: U256 = U256::ZERO; }).collect();

    let body = codegen_yul_block(ctx, func.body);

    let return_expr = if ret_vars.len() == 1 {
        let r = &ret_vars[0];
        quote! { #r }
    } else if ret_vars.is_empty() {
        TokenStream::new()
    } else {
        quote! { (#(#ret_vars),*) }
    };

    let ret_type = if ret_vars.len() == 1 {
        quote! { -> U256 }
    } else if ret_vars.is_empty() {
        TokenStream::new()
    } else {
        let types: Vec<_> = ret_vars.iter().map(|_| quote! { U256 }).collect();
        quote! { -> (#(#types),*) }
    };

    quote! {
        let #fn_name = |ctx: &mut ExecCtx, __mem: &mut sol_sym_engine::memory::Memory, #(#params),*| #ret_type {
            #(#ret_inits)*
            #body
            #return_expr
        };
    }
}

/// Generate code for a YulFunctionCall.
pub fn codegen_yul_fn_call(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let call = match ctx.ast.locate(node_id) {
        Some(ASTNode::YulFunctionCall(c)) => c.clone(),
        _ => return quote! { U256::ZERO },
    };

    let fn_name = if let Some(ASTNode::YulIdentifier(ident)) = ctx.ast.locate(call.function_name) {
        ident.name.clone()
    } else {
        return quote! { U256::ZERO };
    };

    let raw_args: Vec<TokenStream> = call.arguments.iter().map(|&a| codegen_yul_expr(ctx, a)).collect();

    // For opcodes that use &mut __mem, pre-evaluate args into temps to avoid double borrow.
    // This is needed when nested calls like create(ctx, &mut __mem, mload(&mut __mem, x), ...)
    // would cause Rust's borrow checker to reject the code.
    let uses_mem = matches!(fn_name.as_str(),
        "mload" | "mstore" | "mstore8" | "msize" | "mcopy" | "keccak256" |
        "call" | "delegatecall" | "staticcall" | "create" | "create2" |
        "calldatacopy" | "returndatacopy" | "codecopy" | "extcodecopy" | "log0" |
        "log1" | "log2" | "log3" | "log4" | "return" | "revert"
    );
    let (pre_stmts, args): (Vec<TokenStream>, Vec<TokenStream>) = if uses_mem && !raw_args.is_empty() {
        let mut stmts = Vec::new();
        let mut temps = Vec::new();
        for (i, arg) in raw_args.into_iter().enumerate() {
            let temp = format_ident!("__yul_arg_{}", i);
            stmts.push(quote! { let #temp = #arg; });
            temps.push(quote! { #temp });
        }
        (stmts, temps)
    } else {
        (Vec::new(), raw_args)
    };

    // Map Yul built-in opcode names to engine functions
    let result = match fn_name.as_str() {
        // Arithmetic
        "add" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::add(#a, #b) } }
        "sub" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::sub(#a, #b) } }
        "mul" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::mul(#a, #b) } }
        "div" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::div(#a, #b) } }
        "sdiv" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::sdiv(#a, #b) } }
        "mod" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::r#mod(#a, #b) } }
        "smod" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::smod(#a, #b) } }
        "exp" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::exp(#a, #b) } }
        "addmod" => { let (a, b, m) = (&args[0], &args[1], &args[2]); quote! { yul_ops::addmod(#a, #b, #m) } }
        "mulmod" => { let (a, b, m) = (&args[0], &args[1], &args[2]); quote! { yul_ops::mulmod(#a, #b, #m) } }
        "signextend" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::signextend(#a, #b) } }

        // Comparison
        "lt" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::lt(#a, #b) } }
        "gt" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::gt(#a, #b) } }
        "slt" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::slt(#a, #b) } }
        "sgt" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::sgt(#a, #b) } }
        "eq" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::eq(#a, #b) } }
        "iszero" => { let a = &args[0]; quote! { yul_ops::iszero(#a) } }

        // Bitwise
        "and" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::and(#a, #b) } }
        "or" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::or(#a, #b) } }
        "xor" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::xor(#a, #b) } }
        "not" => { let a = &args[0]; quote! { yul_ops::not(#a) } }
        "shl" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::shl(#a, #b) } }
        "shr" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::shr(#a, #b) } }
        "sar" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::sar(#a, #b) } }
        "byte" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::byte(#a, #b) } }

        // Memory
        "mload" => { let a = &args[0]; quote! { yul_ops::mload(&mut __mem, #a) } }
        "mstore" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::mstore(&mut __mem, #a, #b) } }
        "mstore8" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::mstore8(&mut __mem, #a, #b) } }
        "msize" => quote! { yul_ops::msize(&__mem) },
        "mcopy" => {
            let (d, s, l) = (&args[0], &args[1], &args[2]);
            quote! { yul_ops::mcopy(&mut __mem, #d, #s, #l) }
        }

        // Storage
        "sload" => { let a = &args[0]; quote! { yul_ops::sload(ctx, #a) } }
        "sstore" => {
            // All sstore calls go through the EVM storage slot map.
            // Materialize/reconcile at assembly boundaries handles converting
            // between high-level Value fields and flat slot storage.
            let (a, b) = (&args[0], &args[1]);
            quote! { yul_ops::sstore(ctx, #a, #b)? }
        }

        // Transient Storage (EIP-1153)
        "tload" => { let a = &args[0]; quote! { yul_ops::tload(ctx, #a) } }
        "tstore" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::tstore(ctx, #a, #b)? } }

        // Hash
        "keccak256" => { let (a, b) = (&args[0], &args[1]); quote! { yul_ops::yul_keccak256(ctx, &mut __mem, #a, #b) } }

        // Block info
        "address" => quote! { yul_ops::address(ctx) },
        "balance" => { let a = &args[0]; quote! { yul_ops::balance(ctx, #a) } },
        "origin" => quote! { yul_ops::origin(ctx) },
        "caller" => quote! { yul_ops::caller(ctx) },
        "callvalue" => quote! { yul_ops::callvalue(ctx) },
        "timestamp" => quote! { yul_ops::timestamp(ctx) },
        "number" => quote! { yul_ops::number(ctx) },
        "coinbase" => quote! { yul_ops::coinbase(ctx) },
        "gaslimit" => quote! { yul_ops::gaslimit(ctx) },
        "chainid" => quote! { yul_ops::chainid(ctx) },
        "basefee" => quote! { yul_ops::basefee(ctx) },
        "prevrandao" => quote! { yul_ops::prevrandao(ctx) },
        "selfbalance" => quote! { yul_ops::selfbalance(ctx) },
        "difficulty" => quote! { yul_ops::difficulty(ctx) },
        "blockhash" => { let a = &args[0]; quote! { yul_ops::blockhash(ctx, #a) } }
        "blobhash" => { let a = &args[0]; quote! { yul_ops::blobhash(ctx, #a) } }
        "blobbasefee" => quote! { yul_ops::blobbasefee(ctx) },
        "gas" => quote! { yul_ops::gas(ctx) },

        // Calldata
        "calldataload" => { let a = &args[0]; quote! { yul_ops::calldataload(ctx, #a) } }
        "calldatasize" => quote! { yul_ops::calldatasize(ctx) },
        "calldatacopy" => {
            let (d, o, s) = (&args[0], &args[1], &args[2]);
            quote! { yul_ops::calldatacopy(ctx, &mut __mem, #d, #o, #s) }
        }

        // Returndata
        "returndatasize" => quote! { yul_ops::returndatasize(ctx) },
        "returndatacopy" => {
            let (d, o, s) = (&args[0], &args[1], &args[2]);
            quote! { yul_ops::returndatacopy(ctx, &mut __mem, #d, #o, #s)? }
        }

        // Calls — pre-evaluate args to avoid double mutable borrow of __mem
        "call" => {
            let (g, a, v, ao, al, ro, rl) = (&args[0], &args[1], &args[2], &args[3], &args[4], &args[5], &args[6]);
            quote! { { let (__g, __a, __v, __ao, __al, __ro, __rl) = (#g, #a, #v, #ao, #al, #ro, #rl); yul_ops::yul_call(ctx, &mut __mem, __g, __a, __v, __ao, __al, __ro, __rl) } }
        }
        "delegatecall" => {
            let (g, a, ao, al, ro, rl) = (&args[0], &args[1], &args[2], &args[3], &args[4], &args[5]);
            quote! { { let (__g, __a, __ao, __al, __ro, __rl) = (#g, #a, #ao, #al, #ro, #rl); yul_ops::yul_delegatecall(ctx, &mut __mem, __g, __a, __ao, __al, __ro, __rl) } }
        }
        "staticcall" => {
            let (g, a, ao, al, ro, rl) = (&args[0], &args[1], &args[2], &args[3], &args[4], &args[5]);
            quote! { { let (__g, __a, __ao, __al, __ro, __rl) = (#g, #a, #ao, #al, #ro, #rl); yul_ops::yul_staticcall(ctx, &mut __mem, __g, __a, __ao, __al, __ro, __rl) } }
        }
        "callcode" => {
            let (g, a, v, ao, al, ro, rl) = (&args[0], &args[1], &args[2], &args[3], &args[4], &args[5], &args[6]);
            quote! { { let (__g, __a, __v, __ao, __al, __ro, __rl) = (#g, #a, #v, #ao, #al, #ro, #rl); yul_ops::yul_callcode(ctx, &mut __mem, __g, __a, __v, __ao, __al, __ro, __rl) } }
        }

        // Halt
        "return" => {
            let (o, s) = (&args[0], &args[1]);
            quote! { { let _ = yul_ops::yul_return(&mut __mem, #o, #s); ctx.mem = __mem; return Ok(()) } }
        }
        "revert" => {
            let (o, s) = (&args[0], &args[1]);
            quote! { { let (__o, __s) = (#o, #s); return Err(yul_ops::yul_revert(&mut __mem, __o, __s)) } }
        }
        "stop" => quote! { return yul_ops::stop() },
        "invalid" => quote! { return Err(yul_ops::invalid()) },

        // Log
        "log0" => { let (o, s) = (&args[0], &args[1]); quote! { yul_ops::log0(ctx, &mut __mem, #o, #s)? } }
        "log1" => { let (o, s, t1) = (&args[0], &args[1], &args[2]); quote! { yul_ops::log1(ctx, &mut __mem, #o, #s, #t1)? } }
        "log2" => { let (o, s, t1, t2) = (&args[0], &args[1], &args[2], &args[3]); quote! { yul_ops::log2(ctx, &mut __mem, #o, #s, #t1, #t2)? } }
        "log3" => { let (o, s, t1, t2, t3) = (&args[0], &args[1], &args[2], &args[3], &args[4]); quote! { yul_ops::log3(ctx, &mut __mem, #o, #s, #t1, #t2, #t3)? } }
        "log4" => {
            let (o, s, t1, t2, t3, t4) = (&args[0], &args[1], &args[2], &args[3], &args[4], &args[5]);
            quote! { yul_ops::log4(ctx, &mut __mem, #o, #s, #t1, #t2, #t3, #t4)? }
        }

        // Code/ext
        "codesize" => quote! { yul_ops::codesize(ctx) },
        "extcodesize" => { let a = &args[0]; quote! { yul_ops::extcodesize(ctx, #a) } },
        "extcodehash" => { let a = &args[0]; quote! { yul_ops::extcodehash(ctx, #a) } },
        "codecopy" => { let (d, o, s) = (&args[0], &args[1], &args[2]); quote! { yul_ops::codecopy(ctx, &mut __mem, #d, #o, #s) } }
        "extcodecopy" => {
            let (a, d, o, s) = (&args[0], &args[1], &args[2], &args[3]);
            quote! { yul_ops::extcodecopy(ctx, &mut __mem, #a, #d, #o, #s) }
        }

        // Yul object system stubs
        "datasize" => { let a = &args[0]; quote! { yul_ops::datasize(#a) } }
        "dataoffset" => { let a = &args[0]; quote! { yul_ops::dataoffset(#a) } }
        "datacopy" => {
            let (d, o, s) = (&args[0], &args[1], &args[2]);
            quote! { yul_ops::datacopy(&mut __mem, #d, #o, #s) }
        }

        // Create
        "create" => { let (v, o, s) = (&args[0], &args[1], &args[2]); quote! { yul_ops::create(ctx, &mut __mem, #v, #o, #s) } }
        "create2" => { let (v, o, s, salt) = (&args[0], &args[1], &args[2], &args[3]); quote! { yul_ops::create2(ctx, &mut __mem, #v, #o, #s, #salt) } }

        // Misc
        "pop" => { let a = &args[0]; quote! { yul_ops::pop(#a) } }
        "selfdestruct" => { let a = &args[0]; quote! { yul_ops::selfdestruct(ctx, #a)? } }

        // User-defined Yul function
        _ => {
            let fn_ident = format_ident!("yul_{}", names::to_rust_ident(&fn_name));
            quote! { #fn_ident(ctx, &mut __mem, #(#args),*) }
        }
    };

    // Wrap with pre-evaluated arg statements if needed
    if pre_stmts.is_empty() {
        result
    } else {
        quote! { { #(#pre_stmts)* #result } }
    }
}

/// Generate code for a YulLiteral.
pub fn codegen_yul_literal(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let lit = match ctx.ast.locate(node_id) {
        Some(ASTNode::YulLiteral(l)) => l.clone(),
        _ => return quote! { U256::ZERO },
    };

    match lit.kind.as_str() {
        "number" => {
            let val_str = lit.value.as_deref().unwrap_or("0");
            if val_str.starts_with("0x") || val_str.starts_with("0X") {
                let hex = val_str.trim_start_matches("0x").trim_start_matches("0X");
                quote! { yul_hex!(#hex) }
            } else {
                quote! { U256::from_str_radix(#val_str, 10).unwrap_or(U256::ZERO) }
            }
        }
        "bool" => {
            let is_true = lit.value.as_deref() == Some("true");
            if is_true {
                quote! { U256::from(1) }
            } else {
                quote! { U256::ZERO }
            }
        }
        "string" => {
            let val = lit.value.as_deref().unwrap_or("");
            // String literals in Yul are left-padded 32-byte values
            quote! { {
                let __s = #val.as_bytes();
                let mut __b = [0u8; 32];
                let __len = __s.len().min(32);
                __b[..__len].copy_from_slice(&__s[..__len]);
                U256::from_be_bytes(__b)
            } }
        }
        _ => quote! { U256::ZERO },
    }
}

/// Generate code for a YulIdentifier.
pub fn codegen_yul_identifier(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    let ident = match ctx.ast.locate(node_id) {
        Some(ASTNode::YulIdentifier(i)) => i.clone(),
        _ => return quote! { U256::ZERO },
    };

    // Handle Solidity Yul `.slot` and `.offset` suffixes on storage reference variables.
    // When a storage layout is available (assembly has materialize/reconcile), emit
    // the actual compile-time slot number and byte offset. Otherwise fall back to
    // converting the base variable to U256.
    if let Some(base) = ident.name.strip_suffix(".slot") {
        // Try to find the actual slot from the storage layout (state vars)
        if let Some(ref layout) = ctx.storage_layout {
            if let Some(slot_info) = layout.iter().find(|s| s.var_name == base) {
                let slot_val = slot_info.slot;
                return quote! { U256::from(#slot_val) };
            }
        }
        // For storage params: look up slot at runtime from ctx.storage_ref_slots.
        // This is set by callers when passing state vars as storage references.
        let base_str = names::to_rust_ident(base);
        let base_ident = format_ident!("{}", &base_str);
        if ctx.yul_external_vars.contains(base) {
            return quote! { ctx.resolve_storage_ref(#base_str, &#base_ident) };
        }
        return quote! { #base_ident };
    }
    if let Some(base) = ident.name.strip_suffix(".offset") {
        // Try to find the actual offset from the storage layout
        if let Some(ref layout) = ctx.storage_layout {
            if let Some(slot_info) = layout.iter().find(|s| s.var_name == base) {
                let offset_val = slot_info.offset;
                return quote! { U256::from(#offset_val) };
            }
        }
        return quote! { U256::ZERO };
    }

    // Handle `.length` suffix — returns the length of a bytes/string variable in memory.
    // In Yul, `x.length` reads the length word from the memory pointer stored in `x`.
    // After bytes marshaling, external vars hold memory pointers (U256), so we read
    // the length from memory at that pointer address.
    if let Some(base) = ident.name.strip_suffix(".length") {
        let base_ident = format_ident!("{}", names::to_rust_ident(base));
        if ctx.yul_external_vars.contains(base) {
            // External variable — after marshaling it's a memory pointer (Value::uint).
            // Read the length word from memory at the pointer address.
            return quote! { yul_ops::mload(&mut __mem, #base_ident.to_u256()) };
        }
        // Yul-local variable (memory pointer) — read length word from memory
        return quote! { yul_ops::mload(&mut __mem, #base_ident) };
    }

    let name = format_ident!("{}", names::to_rust_ident(&ident.name));
    // If this identifier references an external Solidity variable (Value type),
    // convert it to U256 for Yul operations.
    if ctx.yul_external_vars.contains(&ident.name) {
        if ctx.yul_external_constants.contains(&ident.name) {
            // Constants are functions — need () call before .to_u256()
            // In non-library contracts, qualify with Self::
            if ctx.in_library {
                quote! { #name().to_u256() }
            } else {
                quote! { Self::#name().to_u256() }
            }
        } else {
            quote! { #name.to_u256() }
        }
    } else {
        quote! { #name }
    }
}

// --- Helpers ---

/// Get the variable name for a YulTypedName node.
fn yul_var_name(ctx: &CodegenCtx, node_id: NodeId) -> proc_macro2::Ident {
    if let Some(ASTNode::YulTypedName(tn)) = ctx.ast.locate(node_id) {
        format_ident!("{}", names::to_rust_ident(&tn.name))
    } else {
        format_ident!("__yul_{}", node_id as u64)
    }
}

/// Get the identifier name for a YulIdentifier node.
fn yul_ident_name(ctx: &CodegenCtx, node_id: NodeId) -> proc_macro2::Ident {
    if let Some(ASTNode::YulIdentifier(ident)) = ctx.ast.locate(node_id) {
        format_ident!("{}", names::to_rust_ident(&ident.name))
    } else {
        format_ident!("__yul_{}", node_id as u64)
    }
}

/// Generate a Yul expression (dispatches to literal, identifier, or function call).
fn codegen_yul_expr(ctx: &mut CodegenCtx, node_id: NodeId) -> TokenStream {
    match ctx.ast.locate(node_id) {
        Some(ASTNode::YulLiteral(_)) => codegen_yul_literal(ctx, node_id),
        Some(ASTNode::YulIdentifier(_)) => codegen_yul_identifier(ctx, node_id),
        Some(ASTNode::YulFunctionCall(_)) => codegen_yul_fn_call(ctx, node_id),
        _ => quote! { U256::ZERO },
    }
}
