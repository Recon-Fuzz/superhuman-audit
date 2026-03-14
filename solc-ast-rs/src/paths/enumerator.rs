use crate::ast::context::ASTContext;
use crate::cfg::{CFG, BlockId, Terminator};
use crate::constraints::{
    Constraint,
    collect_statement_constraints, ast_expr_to_constraint,
};
use super::types::*;

/// Configuration for path enumeration.
#[derive(Debug, Clone)]
pub struct EnumeratorConfig {
    /// Maximum number of paths to enumerate per function.
    pub max_paths: usize,
    /// Maximum times a loop header can be visited on a single path.
    pub loop_bound: usize,
}

impl Default for EnumeratorConfig {
    fn default() -> Self {
        Self {
            max_paths: 1000,
            loop_bound: 1,
        }
    }
}

/// Enumerate all paths through a function's CFG.
pub fn enumerate_paths(
    cfg: &CFG,
    ctx: &ASTContext,
    config: &EnumeratorConfig,
) -> Vec<Path> {
    let mut paths = Vec::new();
    let mut state = EnumState {
        cfg,
        ctx,
        config,
        paths: &mut paths,
    };

    let initial = Path::new(cfg.function_id);
    state.explore(cfg.entry, initial, &mut Vec::new());
    paths
}

struct EnumState<'a> {
    cfg: &'a CFG,
    ctx: &'a ASTContext,
    config: &'a EnumeratorConfig,
    paths: &'a mut Vec<Path>,
}

impl<'a> EnumState<'a> {
    fn explore(
        &mut self,
        block_id: BlockId,
        mut path: Path,
        visit_counts: &mut Vec<(BlockId, usize)>,
    ) {
        if self.paths.len() >= self.config.max_paths {
            return;
        }

        // Check loop bound
        let visit_count = visit_counts.iter_mut().find(|(b, _)| *b == block_id);
        if let Some((_, count)) = visit_count {
            *count += 1;
            if *count > self.config.loop_bound {
                path.exit = PathExit::Truncated;
                path.feasible = true;
                self.paths.push(path);
                return;
            }
        } else {
            visit_counts.push((block_id, 1));
        }

        path.blocks.push(block_id);

        // Collect constraints from this block's statements
        let block = &self.cfg.blocks[block_id];

        // Emit parameter bindings (modifier params ← invocation args)
        for &(param_id, arg_id) in &block.param_bindings {
            use crate::constraints::VarRef;
            let value = ast_expr_to_constraint(arg_id, self.ctx);
            path.constraints.push(Constraint::Assign {
                target: VarRef::Local(param_id),
                value,
                source: Some(arg_id),
            });
        }

        for &stmt_id in &block.stmts {
            // Always emit a statement marker for source mapping.
            // This ensures each statement's node ID appears in the path's
            // constraints, enabling coverage-class differentiation by branch.
            path.constraints.push(Constraint::Stmt(stmt_id));
            let stmt_constraints = collect_statement_constraints(stmt_id, self.ctx);
            path.constraints.extend(stmt_constraints);
        }

        // Follow terminator
        match &block.terminator {
            Terminator::Goto(target) => {
                self.explore(*target, path, visit_counts);
            }

            Terminator::Branch { condition, true_block, false_block } => {
                let cond = *condition;
                let tb = *true_block;
                let fb = *false_block;

                let cond_expr = ast_expr_to_constraint(cond, self.ctx);

                // True branch
                let mut true_path = path.clone();
                true_path.constraints.push(Constraint::Assert { expr: cond_expr.clone(), source: Some(cond) });
                let mut true_visits = visit_counts.clone();
                self.explore(tb, true_path, &mut true_visits);

                // False branch
                let mut false_path = path;
                false_path.constraints.push(Constraint::AssertNot { expr: cond_expr, source: Some(cond) });
                self.explore(fb, false_path, visit_counts);
            }

            Terminator::Return(_expr) => {
                path.exit = PathExit::Return;
                self.paths.push(path);
            }

            Terminator::Revert(_reason) => {
                path.exit = PathExit::Revert;
                self.paths.push(path);
            }

            Terminator::LoopBack(target) => {
                self.explore(*target, path, visit_counts);
            }

            Terminator::LoopBreak(target) => {
                self.explore(*target, path, visit_counts);
            }

            Terminator::Unreachable => {
                // Dead path, don't add
            }
        }

        // Restore visit count
        if let Some((_, count)) = visit_counts.iter_mut().find(|(b, _)| *b == block_id) {
            *count -= 1;
        }
    }
}
