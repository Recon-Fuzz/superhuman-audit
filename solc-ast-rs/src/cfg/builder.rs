use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::ASTNode;
use crate::ast::constants::FunctionCallKind;
use super::types::*;

/// Find the constructor FunctionDefinition for a ContractDefinition.
fn find_constructor(contract_id: NodeId, ctx: &ASTContext) -> Option<NodeId> {
    let contract = match ctx.locate(contract_id) {
        Some(ASTNode::ContractDefinition(cd)) => cd,
        _ => return None,
    };
    for &child_id in &contract.children {
        if let Some(ASTNode::FunctionDefinition(f)) = ctx.locate(child_id) {
            if f.is_constructor && f.body.is_some() {
                return Some(child_id);
            }
        }
    }
    None
}

/// A modifier body with its parameter bindings.
struct ModifierBody {
    /// The block NodeId of the modifier body.
    body: NodeId,
    /// Parameter bindings: (modifier_param_decl_id, invocation_arg_expr_id).
    bindings: Vec<(NodeId, NodeId)>,
}

/// Resolve modifier invocations into:
/// - `modifier_bodies`: regular modifier bodies (with `_;` placeholders) + parameter bindings
/// - `base_constructor_bodies`: base constructor bodies to prepend sequentially
fn resolve_modifiers(
    modifier_ids: &[NodeId],
    ctx: &ASTContext,
) -> (Vec<ModifierBody>, Vec<NodeId>) {
    let mut modifier_bodies = Vec::new();
    let mut base_constructor_bodies = Vec::new();

    for &mod_inv_id in modifier_ids {
        let mod_inv = match ctx.locate(mod_inv_id) {
            Some(ASTNode::ModifierInvocation(mi)) => mi,
            _ => continue,
        };

        // Resolve the modifier name reference
        let mod_name_node = match ctx.locate(mod_inv.modifier_name) {
            Some(n) => n,
            None => continue,
        };
        let ref_decl = match mod_name_node {
            ASTNode::Identifier(id) => id.referenced_declaration,
            ASTNode::IdentifierPath(ip) => ip.referenced_declaration,
            _ => continue,
        };

        match ctx.locate(ref_decl) {
            Some(ASTNode::ModifierDefinition(md)) => {
                // Regular modifier — add its body to the modifier chain
                if let Some(body) = md.body {
                    // Build parameter bindings: modifier params ← invocation args
                    let bindings = build_modifier_bindings(md.parameters, &mod_inv.arguments, ctx);
                    modifier_bodies.push(ModifierBody { body, bindings });
                }
            }
            Some(ASTNode::ContractDefinition(_)) => {
                // Base constructor specifier — find the base contract's constructor
                // and prepend its body to execute before modifiers + function body.
                if let Some(ctor_id) = find_constructor(ref_decl, ctx) {
                    if let Some(ASTNode::FunctionDefinition(ctor)) = ctx.locate(ctor_id) {
                        if let Some(body) = ctor.body {
                            base_constructor_bodies.push(body);
                        }
                    }
                }
            }
            _ => continue,
        }
    }

    (modifier_bodies, base_constructor_bodies)
}

/// Build parameter bindings for a modifier invocation.
/// Returns pairs of (modifier_param_decl_id, invocation_arg_expr_id).
fn build_modifier_bindings(
    param_list_id: NodeId,
    arg_ids: &[NodeId],
    ctx: &ASTContext,
) -> Vec<(NodeId, NodeId)> {
    let params = match ctx.locate(param_list_id) {
        Some(ASTNode::ParameterList(pl)) => &pl.parameters,
        _ => return Vec::new(),
    };

    params.iter()
        .zip(arg_ids.iter())
        .map(|(&param_id, &arg_id)| (param_id, arg_id))
        .collect()
}

/// Build a CFG for the given function definition.
/// Handles modifiers: when a function has modifier invocations, the CFG
/// is built from the outermost modifier body, with PlaceholderStatement (`_;`)
/// replaced by the next modifier (or the function body for the innermost).
pub fn build_cfg(func_id: NodeId, ctx: &ASTContext) -> Option<CFG> {
    let node = ctx.locate(func_id)?;
    let func = match node {
        ASTNode::FunctionDefinition(f) => f,
        _ => return None,
    };
    let body_id = func.body?;
    let mut cfg = CFG::new(func_id, func.name.clone());

    let entry = cfg.add_block();
    let exit = cfg.add_block(); // implicit exit block

    // Resolve modifier bodies and base constructor bodies
    let (modifier_bodies, base_constructor_bodies) = resolve_modifiers(&func.modifiers, ctx);

    let mut builder = CfgBuilder {
        cfg: &mut cfg,
        ctx,
        loop_break_target: None,
        loop_continue_target: None,
        bodies_chain: Vec::new(),
        chain_depth: 0,
    };

    // Step 1: Build base constructor bodies sequentially (they run before everything)
    let mut current_block = entry;
    for base_body in &base_constructor_bodies {
        match builder.build_stmt(*base_body, current_block) {
            Some(next) => current_block = next,
            None => {
                // Base constructor terminated (return/revert) — no further execution
                // Don't connect to exit; the terminator is already set.
                // Skip to CFG finalization.
                current_block = entry; // sentinel, won't be used
                break;
            }
        }
    }

    // Step 2: Build modifier chain + function body
    if modifier_bodies.is_empty() {
        // No modifiers — build directly from function body
        let last = builder.build_stmt(body_id, current_block);
        if let Some(last) = last {
            builder.cfg.blocks[last].terminator = Terminator::Goto(exit);
        }
    } else {
        // Build from outermost modifier.
        // Chain: [modifier_1_body, modifier_2_body, ..., func_body]
        // mod0's `_;` expands chain[0], mod1's `_;` expands chain[1], etc.
        // Each chain entry has optional parameter bindings for the next modifier/body.
        let mut chain: Vec<(NodeId, Vec<(NodeId, NodeId)>)> = modifier_bodies[1..]
            .iter()
            .map(|mb| (mb.body, mb.bindings.clone()))
            .collect();
        // Function body has no extra bindings (function params are already in scope)
        chain.push((body_id, Vec::new()));
        builder.bodies_chain = chain;
        builder.chain_depth = 0;

        // Inject outermost modifier's parameter bindings on the current block
        if !modifier_bodies[0].bindings.is_empty() {
            builder.cfg.blocks[current_block].param_bindings = modifier_bodies[0].bindings.clone();
        }

        let last = builder.build_stmt(modifier_bodies[0].body, current_block);
        if let Some(last) = last {
            builder.cfg.blocks[last].terminator = Terminator::Goto(exit);
        }
    }

    // Mark exit block
    cfg.blocks[exit].terminator = Terminator::Return(None);
    cfg.exits.push(exit);

    // Also find all Return terminators
    for i in 0..cfg.blocks.len() {
        match &cfg.blocks[i].terminator {
            Terminator::Return(_) if i != exit => {
                cfg.exits.push(i);
            }
            Terminator::Revert(_) => {
                cfg.reverts.push(i);
            }
            _ => {}
        }
    }

    Some(cfg)
}

struct CfgBuilder<'a> {
    cfg: &'a mut CFG,
    ctx: &'a ASTContext,
    loop_break_target: Option<BlockId>,
    loop_continue_target: Option<BlockId>,
    /// Chain of bodies for modifier `_;` expansion.
    /// Each entry is (body_node_id, parameter_bindings).
    /// Index 0 = what the outermost modifier's `_;` should expand to,
    /// index 1 = what the next modifier's `_;` expands to, etc.
    /// For `function foo() mod1 mod2 { body }`:
    ///   bodies_chain = [(mod2_body, mod2_bindings), (func_body, [])]
    /// mod1's `_;` expands to bodies_chain[0] = mod2_body with bindings
    /// mod2's `_;` expands to bodies_chain[1] = func_body
    bodies_chain: Vec<(NodeId, Vec<(NodeId, NodeId)>)>,
    /// Current index into bodies_chain. Incremented when entering a `_;`
    /// expansion, decremented when returning. This allows multiple `_;`
    /// in the same modifier to expand to the same body.
    chain_depth: usize,
}

impl<'a> CfgBuilder<'a> {
    /// Build statements into blocks. Returns the last block ID if not terminated,
    /// or None if the block ended with a return/revert/break/continue.
    fn build_stmt(&mut self, stmt_id: NodeId, current: BlockId) -> Option<BlockId> {
        let node = match self.ctx.locate(stmt_id) {
            Some(n) => n.clone(),
            None => return Some(current),
        };

        match &node {
            ASTNode::Block(block) => {
                let mut cur = current;
                for &child_id in &block.statements {
                    match self.build_stmt(child_id, cur) {
                        Some(next) => cur = next,
                        None => return None,
                    }
                }
                Some(cur)
            }

            ASTNode::UncheckedBlock(block) => {
                let mut cur = current;
                for &child_id in &block.statements {
                    match self.build_stmt(child_id, cur) {
                        Some(next) => cur = next,
                        None => return None,
                    }
                }
                Some(cur)
            }

            ASTNode::ExpressionStatement(expr_stmt) => {
                // Check for require/assert calls that create implicit branches
                if let Some(revert_info) = self.check_require_assert(expr_stmt.expression) {
                    return self.build_require(revert_info, stmt_id, current);
                }
                self.cfg.blocks[current].stmts.push(stmt_id);
                Some(current)
            }

            ASTNode::VariableDeclarationStatement(_) => {
                self.cfg.blocks[current].stmts.push(stmt_id);
                Some(current)
            }

            ASTNode::IfStatement(if_stmt) => {
                let true_block = self.cfg.add_block();
                let false_block = self.cfg.add_block();
                let merge_block = self.cfg.add_block();

                self.cfg.blocks[current].terminator = Terminator::Branch {
                    condition: if_stmt.condition,
                    true_block,
                    false_block,
                };

                let true_end = self.build_stmt(if_stmt.true_body, true_block);
                if let Some(te) = true_end {
                    self.cfg.blocks[te].terminator = Terminator::Goto(merge_block);
                }

                let false_end = if let Some(fb) = if_stmt.false_body {
                    self.build_stmt(fb, false_block)
                } else {
                    Some(false_block)
                };
                if let Some(fe) = false_end {
                    self.cfg.blocks[fe].terminator = Terminator::Goto(merge_block);
                }

                // If both branches terminated, merge is unreachable
                if true_end.is_none() && false_end.is_none() {
                    None
                } else {
                    Some(merge_block)
                }
            }

            ASTNode::WhileStatement(while_stmt) => {
                let cond_block = self.cfg.add_block();
                let body_block = self.cfg.add_block();
                let exit_block = self.cfg.add_block();

                self.cfg.blocks[current].terminator = Terminator::Goto(cond_block);
                self.cfg.blocks[cond_block].terminator = Terminator::Branch {
                    condition: while_stmt.condition,
                    true_block: body_block,
                    false_block: exit_block,
                };

                let old_break = self.loop_break_target.replace(exit_block);
                let old_continue = self.loop_continue_target.replace(cond_block);

                let body_end = self.build_stmt(while_stmt.body, body_block);
                if let Some(be) = body_end {
                    self.cfg.blocks[be].terminator = Terminator::LoopBack(cond_block);
                }

                self.loop_break_target = old_break;
                self.loop_continue_target = old_continue;

                Some(exit_block)
            }

            ASTNode::DoWhileStatement(do_while) => {
                let body_block = self.cfg.add_block();
                let cond_block = self.cfg.add_block();
                let exit_block = self.cfg.add_block();

                self.cfg.blocks[current].terminator = Terminator::Goto(body_block);

                let old_break = self.loop_break_target.replace(exit_block);
                let old_continue = self.loop_continue_target.replace(cond_block);

                let body_end = self.build_stmt(do_while.body, body_block);
                if let Some(be) = body_end {
                    self.cfg.blocks[be].terminator = Terminator::Goto(cond_block);
                }

                self.cfg.blocks[cond_block].terminator = Terminator::Branch {
                    condition: do_while.condition,
                    true_block: body_block,
                    false_block: exit_block,
                };

                self.loop_break_target = old_break;
                self.loop_continue_target = old_continue;

                Some(exit_block)
            }

            ASTNode::ForStatement(for_stmt) => {
                // Init
                let mut cur = current;
                if let Some(init) = for_stmt.initialization_expression {
                    match self.build_stmt(init, cur) {
                        Some(c) => cur = c,
                        None => return None,
                    }
                }

                let cond_block = self.cfg.add_block();
                let body_block = self.cfg.add_block();
                let incr_block = self.cfg.add_block();
                let exit_block = self.cfg.add_block();

                self.cfg.blocks[cur].terminator = Terminator::Goto(cond_block);

                // Condition (or unconditional)
                if let Some(cond) = for_stmt.condition {
                    self.cfg.blocks[cond_block].terminator = Terminator::Branch {
                        condition: cond,
                        true_block: body_block,
                        false_block: exit_block,
                    };
                } else {
                    self.cfg.blocks[cond_block].terminator = Terminator::Goto(body_block);
                }

                let old_break = self.loop_break_target.replace(exit_block);
                let old_continue = self.loop_continue_target.replace(incr_block);

                let body_end = self.build_stmt(for_stmt.body, body_block);
                if let Some(be) = body_end {
                    self.cfg.blocks[be].terminator = Terminator::Goto(incr_block);
                }

                // Increment
                if let Some(incr) = for_stmt.loop_expression {
                    let _ = self.build_stmt(incr, incr_block);
                }
                self.cfg.blocks[incr_block].terminator = Terminator::LoopBack(cond_block);

                self.loop_break_target = old_break;
                self.loop_continue_target = old_continue;

                Some(exit_block)
            }

            ASTNode::Return(ret) => {
                self.cfg.blocks[current].stmts.push(stmt_id);
                self.cfg.blocks[current].terminator = Terminator::Return(ret.expression);
                None
            }

            ASTNode::RevertStatement(_) => {
                self.cfg.blocks[current].stmts.push(stmt_id);
                self.cfg.blocks[current].terminator = Terminator::Revert(Some(stmt_id));
                None
            }

            ASTNode::Throw(_) => {
                self.cfg.blocks[current].stmts.push(stmt_id);
                self.cfg.blocks[current].terminator = Terminator::Revert(None);
                None
            }

            ASTNode::Break(_) => {
                if let Some(target) = self.loop_break_target {
                    self.cfg.blocks[current].terminator = Terminator::LoopBreak(target);
                }
                None
            }

            ASTNode::Continue(_) => {
                if let Some(target) = self.loop_continue_target {
                    self.cfg.blocks[current].terminator = Terminator::LoopBack(target);
                }
                None
            }

            ASTNode::TryStatement(try_stmt) => {
                // try/catch creates two paths: success and error
                // First clause is the success clause, rest are catch clauses.
                // Catch clauses are ALTERNATIVES (only one executes), not sequential.
                let clauses = try_stmt.clauses.clone();
                let external_call = try_stmt.external_call;

                if clauses.is_empty() {
                    self.cfg.blocks[current].stmts.push(stmt_id);
                    return Some(current);
                }

                // The external call goes in the current block
                self.cfg.blocks[current].stmts.push(external_call);

                let merge_block = self.cfg.add_block();

                // Success clause (first clause, error_name is empty)
                let success_block = self.cfg.add_block();

                // Build success clause body
                if let Some(first_clause) = clauses.first() {
                    if let Some(ASTNode::TryCatchClause(clause)) = self.ctx.locate(*first_clause) {
                        let block_id = clause.block;
                        let end = self.build_stmt(block_id, success_block);
                        if let Some(e) = end {
                            self.cfg.blocks[e].terminator = Terminator::Goto(merge_block);
                        }
                    }
                }

                let catch_clauses: Vec<NodeId> = clauses[1..].to_vec();

                if catch_clauses.is_empty() {
                    // No catch clauses — just branch success vs merge
                    let catch_block = self.cfg.add_block();
                    self.cfg.blocks[current].terminator = Terminator::Branch {
                        condition: external_call,
                        true_block: success_block,
                        false_block: catch_block,
                    };
                    self.cfg.blocks[catch_block].terminator = Terminator::Goto(merge_block);
                } else if catch_clauses.len() == 1 {
                    // Single catch clause — branch success vs catch
                    let catch_block = self.cfg.add_block();
                    self.cfg.blocks[current].terminator = Terminator::Branch {
                        condition: external_call,
                        true_block: success_block,
                        false_block: catch_block,
                    };
                    if let Some(ASTNode::TryCatchClause(clause)) = self.ctx.locate(catch_clauses[0]) {
                        let block_id = clause.block;
                        let end = self.build_stmt(block_id, catch_block);
                        if let Some(e) = end {
                            self.cfg.blocks[e].terminator = Terminator::Goto(merge_block);
                        }
                    }
                } else {
                    // Multiple catch clauses — chain branches like if/else-if:
                    // current -> Branch(success_block, catch_dispatch_1)
                    // catch_dispatch_1 -> Branch(catch1_block, catch_dispatch_2)
                    // catch_dispatch_2 -> Branch(catch2_block, catch3_block)
                    // Each catch block flows independently to merge.
                    let first_dispatch = self.cfg.add_block();
                    self.cfg.blocks[current].terminator = Terminator::Branch {
                        condition: external_call,
                        true_block: success_block,
                        false_block: first_dispatch,
                    };

                    let mut dispatch_block = first_dispatch;
                    for (i, &clause_id) in catch_clauses.iter().enumerate() {
                        let catch_block = self.cfg.add_block();

                        if i == catch_clauses.len() - 2 {
                            // Second-to-last: branch to this catch vs the last catch
                            let last_catch_block = self.cfg.add_block();
                            self.cfg.blocks[dispatch_block].terminator = Terminator::Branch {
                                condition: clause_id, // dispatch condition
                                true_block: catch_block,
                                false_block: last_catch_block,
                            };

                            // Build this catch clause
                            if let Some(ASTNode::TryCatchClause(clause)) = self.ctx.locate(clause_id) {
                                let end = self.build_stmt(clause.block, catch_block);
                                if let Some(e) = end {
                                    self.cfg.blocks[e].terminator = Terminator::Goto(merge_block);
                                }
                            }

                            // Build the last catch clause
                            let last_clause_id = catch_clauses[i + 1];
                            if let Some(ASTNode::TryCatchClause(clause)) = self.ctx.locate(last_clause_id) {
                                let end = self.build_stmt(clause.block, last_catch_block);
                                if let Some(e) = end {
                                    self.cfg.blocks[e].terminator = Terminator::Goto(merge_block);
                                }
                            }
                            break;
                        } else {
                            // Not the second-to-last: branch to this catch vs next dispatch
                            let next_dispatch = self.cfg.add_block();
                            self.cfg.blocks[dispatch_block].terminator = Terminator::Branch {
                                condition: clause_id,
                                true_block: catch_block,
                                false_block: next_dispatch,
                            };

                            if let Some(ASTNode::TryCatchClause(clause)) = self.ctx.locate(clause_id) {
                                let end = self.build_stmt(clause.block, catch_block);
                                if let Some(e) = end {
                                    self.cfg.blocks[e].terminator = Terminator::Goto(merge_block);
                                }
                            }

                            dispatch_block = next_dispatch;
                        }
                    }
                }

                Some(merge_block)
            }

            ASTNode::PlaceholderStatement(_) => {
                // `_;` in a modifier — splice the next body from the chain.
                // chain_depth tracks which level we're at:
                // - mod0's `_;` uses bodies_chain[0]
                // - mod1's `_;` uses bodies_chain[1]
                // - etc.
                // Increment depth before building (for nested modifiers),
                // decrement after (so a second `_;` at the same level re-uses same body).
                if self.chain_depth < self.bodies_chain.len() {
                    let (body_to_splice, ref bindings) = self.bodies_chain[self.chain_depth].clone();
                    // Inject parameter bindings for the next modifier/body
                    if !bindings.is_empty() {
                        self.cfg.blocks[current].param_bindings.extend(bindings);
                    }
                    self.chain_depth += 1;
                    let result = self.build_stmt(body_to_splice, current);
                    self.chain_depth -= 1;
                    result
                } else {
                    // No body to splice — treat as no-op
                    self.cfg.blocks[current].stmts.push(stmt_id);
                    Some(current)
                }
            }

            ASTNode::EmitStatement(_)
            | ASTNode::InlineAssembly(_) => {
                self.cfg.blocks[current].stmts.push(stmt_id);
                Some(current)
            }

            _ => {
                // Unknown statement kind, just add to current block
                self.cfg.blocks[current].stmts.push(stmt_id);
                Some(current)
            }
        }
    }

    /// Check if an expression is a require/assert call.
    /// Returns the condition NodeId if so.
    fn check_require_assert(&self, expr_id: NodeId) -> Option<RequireInfo> {
        let node = self.ctx.locate(expr_id)?;
        let func_call = match node {
            ASTNode::FunctionCall(fc) => fc,
            _ => return None,
        };

        if func_call.kind != FunctionCallKind::FunctionCall {
            return None;
        }

        let callee = self.ctx.locate(func_call.expression)?;
        let name = match callee {
            ASTNode::Identifier(id) => &id.name,
            _ => return None,
        };

        match name.as_str() {
            "require" | "assert" if !func_call.arguments.is_empty() => {
                Some(RequireInfo {
                    condition: func_call.arguments[0],
                    call_id: expr_id,
                })
            }
            _ => None,
        }
    }

    /// Build a require/assert as a conditional branch:
    /// condition true -> continue, condition false -> revert
    fn build_require(
        &mut self,
        info: RequireInfo,
        stmt_id: NodeId,
        current: BlockId,
    ) -> Option<BlockId> {
        let continue_block = self.cfg.add_block();
        let revert_block = self.cfg.add_block();

        self.cfg.blocks[current].terminator = Terminator::Branch {
            condition: info.condition,
            true_block: continue_block,
            false_block: revert_block,
        };
        self.cfg.blocks[revert_block].stmts.push(stmt_id);
        self.cfg.blocks[revert_block].terminator = Terminator::Revert(Some(info.call_id));

        Some(continue_block)
    }
}

struct RequireInfo {
    condition: NodeId,
    call_id: NodeId,
}
