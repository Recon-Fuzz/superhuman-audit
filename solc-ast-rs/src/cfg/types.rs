use crate::ast::node_id::NodeId;
use std::collections::HashMap;

/// Unique identifier for a basic block within a CFG.
pub type BlockId = usize;

/// A basic block in the control-flow graph.
#[derive(Debug, Clone)]
pub struct BasicBlock {
    pub id: BlockId,
    /// AST statement NodeIds in this block (executed sequentially).
    pub stmts: Vec<NodeId>,
    /// The kind of terminator for this block.
    pub terminator: Terminator,
    /// Parameter bindings to emit at the start of this block.
    /// Each entry is (param_var_decl_id, arg_expression_id).
    /// Used for modifier parameter binding: `modifier validate(uint _amount)`
    /// invoked as `validate(x)` produces `(_amount_decl_id, x_expr_id)`.
    pub param_bindings: Vec<(NodeId, NodeId)>,
}

/// How a basic block ends.
#[derive(Debug, Clone)]
pub enum Terminator {
    /// Falls through to the next block (no branching).
    Goto(BlockId),
    /// Conditional branch: condition NodeId, then-block, else-block.
    Branch {
        condition: NodeId,
        true_block: BlockId,
        false_block: BlockId,
    },
    /// Function return (may or may not have an expression).
    Return(Option<NodeId>),
    /// Revert (require fail, revert statement, etc.).
    Revert(Option<NodeId>),
    /// Loop back-edge (for/while continue target).
    LoopBack(BlockId),
    /// Break out of a loop.
    LoopBreak(BlockId),
    /// Unreachable (after revert/throw).
    Unreachable,
}

/// A complete control-flow graph for one function.
#[derive(Debug, Clone)]
pub struct CFG {
    /// The function definition node this CFG was built from.
    pub function_id: NodeId,
    /// The function name (for display).
    pub function_name: String,
    /// All basic blocks, indexed by BlockId.
    pub blocks: Vec<BasicBlock>,
    /// Entry block ID (always 0).
    pub entry: BlockId,
    /// Exit block IDs (blocks with Return terminators).
    pub exits: Vec<BlockId>,
    /// Revert block IDs (blocks with Revert terminators).
    pub reverts: Vec<BlockId>,
}

impl CFG {
    pub fn new(function_id: NodeId, function_name: String) -> Self {
        Self {
            function_id,
            function_name,
            blocks: Vec::new(),
            entry: 0,
            exits: Vec::new(),
            reverts: Vec::new(),
        }
    }

    pub fn add_block(&mut self) -> BlockId {
        let id = self.blocks.len();
        self.blocks.push(BasicBlock {
            id,
            stmts: Vec::new(),
            terminator: Terminator::Unreachable,
            param_bindings: Vec::new(),
        });
        id
    }

    /// Get successors of a block.
    pub fn successors(&self, block_id: BlockId) -> Vec<BlockId> {
        match &self.blocks[block_id].terminator {
            Terminator::Goto(target) => vec![*target],
            Terminator::Branch { true_block, false_block, .. } => {
                vec![*true_block, *false_block]
            }
            Terminator::LoopBack(target) => vec![*target],
            Terminator::LoopBreak(target) => vec![*target],
            Terminator::Return(_) | Terminator::Revert(_) | Terminator::Unreachable => vec![],
        }
    }
}

/// Build CFGs for all function definitions in the AST context.
/// Returns a map from function NodeId to its CFG.
pub fn build_all_cfgs(ctx: &crate::ASTContext) -> HashMap<NodeId, CFG> {
    build_all_cfgs_scoped(ctx, None)
}

/// Build CFGs only for functions in the allowed set (or all if None).
pub fn build_all_cfgs_scoped(ctx: &crate::ASTContext, allowed_functions: Option<&std::collections::HashSet<NodeId>>) -> HashMap<NodeId, CFG> {
    let mut cfgs = HashMap::new();
    for (&node_id, node) in ctx.iter() {
        if let crate::ast::nodes::ASTNode::FunctionDefinition(func) = node {
            if func.body.is_some() {
                if let Some(ref allowed) = allowed_functions {
                    if !allowed.contains(&node_id) {
                        continue;
                    }
                }
                if let Some(cfg) = super::builder::build_cfg(node_id, ctx) {
                    cfgs.insert(node_id, cfg);
                }
            }
        }
    }
    cfgs
}
