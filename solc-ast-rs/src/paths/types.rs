use crate::ast::node_id::NodeId;
use crate::cfg::BlockId;
use crate::constraints::Constraint;
use std::fmt;

/// How a path terminates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathExit {
    /// Normal return from the function.
    Return,
    /// Revert (require failure, revert statement, etc.).
    Revert,
    /// Reached max depth / loop bound without terminating.
    Truncated,
}

/// A single execution path through a function (or inlined cross-function path).
#[derive(Debug, Clone)]
pub struct Path {
    /// The function this path belongs to.
    pub function_id: NodeId,
    /// Sequence of basic blocks visited.
    pub blocks: Vec<BlockId>,
    /// Accumulated constraints along this path.
    pub constraints: Vec<Constraint>,
    /// How this path terminates.
    pub exit: PathExit,
    /// Whether feasibility analysis determined this path is infeasible.
    pub feasible: bool,
    /// Inlining info: which callees were inlined and how many paths each produced.
    pub inlined_calls: Vec<InlinedCallInfo>,
}

impl Path {
    pub fn new(function_id: NodeId) -> Self {
        Self {
            function_id,
            blocks: Vec::new(),
            constraints: Vec::new(),
            exit: PathExit::Return,
            feasible: true,
            inlined_calls: Vec::new(),
        }
    }

    /// Count InternalCall constraints remaining (not yet inlined).
    pub fn pending_internal_calls(&self) -> usize {
        self.constraints.iter().filter(|c| matches!(c, Constraint::InternalCall { .. })).count()
    }
}

/// Info about an inlined callee.
#[derive(Debug, Clone)]
pub struct InlinedCallInfo {
    pub call_node: NodeId,
    pub callee_function_id: NodeId,
    pub callee_name: String,
    pub callee_paths: usize,
    pub feasible_paths: usize,
}

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Path[fn#{}] blocks={:?} exit={:?} feasible={} constraints={}",
            self.function_id,
            self.blocks,
            self.exit,
            self.feasible,
            self.constraints.len(),
        )?;
        if !self.inlined_calls.is_empty() {
            write!(f, " inlined=[")?;
            for (i, ic) in self.inlined_calls.iter().enumerate() {
                if i > 0 { write!(f, ", ")?; }
                write!(f, "{}({}/{})", ic.callee_name, ic.feasible_paths, ic.callee_paths)?;
            }
            write!(f, "]")?;
        }
        Ok(())
    }
}
