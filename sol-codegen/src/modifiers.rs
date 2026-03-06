use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use solc_ast_rs::ast::context::ASTContext;
use solc_ast_rs::ast::nodes::*;
use solc_ast_rs::ast::node_id::NodeId;
use solc_ast_rs::ModifierInvocationKind;

use crate::codegen::CodegenCtx;
use crate::expressions::codegen_expr;
use crate::names;

/// Inline modifiers around a function body.
/// Given function modifiers [m1, m2, m3] and body B:
/// Result is: m1_body(m2_body(m3_body(B)))
/// Where each modifier's PlaceholderStatement (_) is replaced with the next layer.
pub fn inline_modifiers(ctx: &mut CodegenCtx, func_id: NodeId) -> TokenStream {
    let func = match ctx.ast.locate(func_id) {
        Some(ASTNode::FunctionDefinition(f)) => f.clone(),
        _ => return TokenStream::new(),
    };

    let body_id = match func.body {
        Some(id) => id,
        None => return TokenStream::new(),
    };

    // Collect non-base modifier invocations
    let mut modifier_invocations: Vec<(NodeId, Vec<NodeId>)> = Vec::new();
    for &mod_inv_id in &func.modifiers {
        if let Some(ASTNode::ModifierInvocation(inv)) = ctx.ast.locate(mod_inv_id) {
            // Skip base constructor calls
            if inv.kind == Some(ModifierInvocationKind::BaseConstructorSpecifier) {
                continue;
            }

            // Resolve the modifier definition
            let mod_def_id = resolve_modifier_def(ctx.ast, inv.modifier_name);
            if let Some(def_id) = mod_def_id {
                modifier_invocations.push((def_id, inv.arguments.clone()));
            }
        }
    }

    if modifier_invocations.is_empty() {
        return ctx.codegen_node(body_id);
    }

    // Check if any modifier has post-placeholder cleanup code.
    // If so, `return` in the function body must become `break` to let cleanup run.
    let has_post_placeholder = modifier_invocations.iter().any(|(mod_def_id, _)| {
        modifier_has_post_placeholder(ctx.ast, *mod_def_id)
    });

    if has_post_placeholder {
        ctx.modifier_body_depth += 1;
    }

    // Build from inside out: start with function body, wrap with each modifier
    let mut current_body = ctx.codegen_node(body_id);

    if has_post_placeholder {
        ctx.modifier_body_depth -= 1;
    }

    // Wrap modifiers from innermost to outermost.
    // modifier_invocations is [m1, m2, m3], reversed = [m3, m2, m1].
    // We track depth: innermost = 0, outer modifiers get higher depth.
    let total_modifiers = modifier_invocations.len();
    for (i, (mod_def_id, args)) in modifier_invocations.iter().rev().enumerate() {
        // depth 0 = innermost, depth (total-1) = outermost
        let depth = i;
        let is_outermost = depth == total_modifiers - 1;
        current_body = expand_modifier_body(ctx, *mod_def_id, args, &current_body, depth, is_outermost);
    }

    current_body
}

/// Check if a modifier definition has statements after its PlaceholderStatement (_).
fn modifier_has_post_placeholder(ast: &ASTContext, mod_def_id: NodeId) -> bool {
    let mod_def = match ast.locate(mod_def_id) {
        Some(ASTNode::ModifierDefinition(m)) => m,
        _ => return false,
    };
    let body_id = match mod_def.body {
        Some(id) => id,
        None => return false,
    };
    let block = match ast.locate(body_id) {
        Some(ASTNode::Block(b)) => b,
        _ => return false,
    };
    let placeholder_idx = block.statements.iter().position(|&s| {
        matches!(ast.locate(s), Some(ASTNode::PlaceholderStatement(_)))
    });
    placeholder_idx.map_or(false, |idx| idx + 1 < block.statements.len())
}

/// Resolve a modifier name (Identifier or IdentifierPath) to its ModifierDefinition NodeId.
fn resolve_modifier_def(ast: &ASTContext, name_id: NodeId) -> Option<NodeId> {
    match ast.locate(name_id) {
        Some(ASTNode::Identifier(ident)) => {
            let ref_id = ident.referenced_declaration;
            if ref_id > 0 {
                Some(ref_id)
            } else {
                None
            }
        }
        Some(ASTNode::IdentifierPath(path)) => {
            let ref_id = path.referenced_declaration;
            if ref_id > 0 {
                Some(ref_id)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Expand a modifier body, replacing PlaceholderStatement (_) with the inner body.
fn expand_modifier_body(
    ctx: &mut CodegenCtx,
    mod_def_id: NodeId,
    args: &[NodeId],
    inner_body: &TokenStream,
    depth: usize,
    is_outermost: bool,
) -> TokenStream {
    let mod_def = match ctx.ast.locate(mod_def_id) {
        Some(ASTNode::ModifierDefinition(m)) => m.clone(),
        _ => return inner_body.clone(),
    };

    // Generate parameter bindings with unique names to avoid shadowing function params.
    // We use __mod_{counter}_{name} and register a rename so the modifier body
    // references the renamed variable instead of the original name.
    let mut param_bindings = Vec::new();
    let mut rename_entries: Vec<(NodeId, String)> = Vec::new();
    if let Some(ASTNode::ParameterList(pl)) = ctx.ast.locate(mod_def.parameters) {
        for (i, &param_id) in pl.parameters.iter().enumerate() {
            if let Some(ASTNode::VariableDeclaration(var)) = ctx.ast.locate(param_id) {
                let unique_name = format!("__mod_{}_{}", ctx.temp_counter, names::to_rust_ident(&var.name));
                ctx.temp_counter += 1;
                let param_name = format_ident!("{}", &unique_name);
                rename_entries.push((param_id, unique_name));
                if let Some(&arg_id) = args.get(i) {
                    let arg_expr = codegen_expr(ctx, arg_id);
                    param_bindings.push(quote! { let #param_name: Value = #arg_expr; });
                }
            }
        }
    }

    // Register renames so codegen_identifier resolves modifier params to the unique names
    for (node_id, renamed) in &rename_entries {
        ctx.modifier_var_renames.insert(*node_id, renamed.clone());
    }

    // Generate the modifier body, replacing PlaceholderStatement with inner_body
    let body_tokens = if let Some(body_id) = mod_def.body {
        codegen_block_with_placeholder(ctx, body_id, inner_body, depth, is_outermost)
    } else {
        inner_body.clone()
    };

    // Remove renames after modifier body codegen (the inner_body was already generated
    // before this function was called, so it uses the original parameter names correctly)
    for (node_id, _) in &rename_entries {
        ctx.modifier_var_renames.remove(node_id);
    }

    quote! {
        {
            #(#param_bindings)*
            #body_tokens
        }
    }
}

/// Generate code for a Block, but replace any PlaceholderStatement with the given inner body.
/// When there are statements after the placeholder (e.g., reentrancy guard cleanup),
/// wraps the inner body in a labeled block so `return` becomes `break` and cleanup runs.
///
/// `depth` is the modifier nesting depth (0 = innermost).
/// `is_outermost` is true for the outermost modifier in the chain.
fn codegen_block_with_placeholder(
    ctx: &mut CodegenCtx,
    block_id: NodeId,
    inner_body: &TokenStream,
    depth: usize,
    is_outermost: bool,
) -> TokenStream {
    let block = match ctx.ast.locate(block_id) {
        Some(ASTNode::Block(b)) => b.clone(),
        _ => return inner_body.clone(),
    };

    // Check if there are statements after the placeholder
    let placeholder_idx = block.statements.iter().position(|&s| {
        matches!(ctx.ast.locate(s), Some(ASTNode::PlaceholderStatement(_)))
    });

    let has_post_placeholder_code = placeholder_idx
        .map_or(false, |idx| idx + 1 < block.statements.len());

    if has_post_placeholder_code {
        // There's code after the placeholder (e.g., _nonReentrantAfter).
        // Use labeled block so `return` in inner body becomes `break` and
        // the cleanup code still runs.
        let mut pre_stmts = Vec::new();
        let mut post_stmts = Vec::new();
        let mut found_placeholder = false;

        for &s in &block.statements {
            if let Some(ASTNode::PlaceholderStatement(_)) = ctx.ast.locate(s) {
                found_placeholder = true;
            } else if found_placeholder {
                post_stmts.push(ctx.codegen_node(s));
            } else {
                pre_stmts.push(ctx.codegen_node(s));
            }
        }

        // Use a unique label per modifier depth to avoid shadowing.
        let label: syn::Lifetime = syn::parse_str(&format!("'__mod_body_{}", depth)).unwrap();

        let wrapped_inner = inner_body.clone();

        // After post-cleanup runs, propagate return value.
        // If outermost: use `return __rv` to exit the function.
        // If not outermost: use `break` to the outer modifier's label.
        let propagate = if is_outermost {
            quote! {
                if let Some(__rv) = __mod_result {
                    return __rv;
                }
            }
        } else {
            let outer_label: syn::Lifetime = syn::parse_str(&format!("'__mod_body_{}", depth + 1)).unwrap();
            quote! {
                if let Some(__rv) = __mod_result {
                    break #outer_label Some(__rv);
                }
            }
        };

        quote! {
            {
                #(#pre_stmts)*
                #[allow(unreachable_code)]
                let __mod_result: Option<EngineResult<_>> = #label: {
                    #wrapped_inner
                    None
                };
                #(#post_stmts)*
                #propagate
            }
        }
    } else {
        // No post-placeholder code — simple replacement
        let stmts: Vec<TokenStream> = block.statements.iter().map(|&s| {
            if let Some(ASTNode::PlaceholderStatement(_)) = ctx.ast.locate(s) {
                inner_body.clone()
            } else {
                ctx.codegen_node(s)
            }
        }).collect();

        // Even without post code, if this is NOT the outermost modifier,
        // inner modifiers may try to `break` to this depth's label.
        // We need a labeled block so those breaks have a target.
        if !is_outermost {
            let label: syn::Lifetime = syn::parse_str(&format!("'__mod_body_{}", depth)).unwrap();
            let propagate = {
                let outer_label: syn::Lifetime = syn::parse_str(&format!("'__mod_body_{}", depth + 1)).unwrap();
                quote! {
                    if let Some(__rv) = __mod_result {
                        break #outer_label Some(__rv);
                    }
                }
            };
            quote! {
                {
                    #[allow(unreachable_code)]
                    let __mod_result: Option<EngineResult<_>> = #label: {
                        #(#stmts)*
                        None
                    };
                    #propagate
                }
            }
        } else {
            // Outermost with no post code — needs labeled block for inner breaks
            // and then return propagation
            if depth > 0 {
                // There are inner modifiers that may break to this label
                let label: syn::Lifetime = syn::parse_str(&format!("'__mod_body_{}", depth)).unwrap();
                quote! {
                    {
                        #[allow(unreachable_code)]
                        let __mod_result: Option<EngineResult<_>> = #label: {
                            #(#stmts)*
                            None
                        };
                        if let Some(__rv) = __mod_result {
                            return __rv;
                        }
                    }
                }
            } else {
                // Single modifier (depth 0, outermost), no post code — simple
                quote! { { #(#stmts)* } }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_modifiers_compiles() {
        // Real tests require an ASTContext with modifiers
    }
}
