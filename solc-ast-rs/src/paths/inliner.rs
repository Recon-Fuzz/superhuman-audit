use std::collections::HashMap;

use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::ASTNode;
use crate::cfg::CFG;
use crate::constraints::Constraint;
use super::types::*;
use super::enumerator::{enumerate_paths, EnumeratorConfig};

/// Configuration for inter-procedural path inlining.
#[derive(Debug, Clone)]
pub struct InlinerConfig {
    /// Maximum inlining depth (how many levels of calls to inline).
    pub max_depth: usize,
    /// Maximum total paths after inlining (per caller function).
    pub max_paths: usize,
    /// Maximum callee paths used per call site (limits cross-product explosion).
    /// E.g., if a callee has 712 paths but max_callee_paths=10, only 10 are used.
    pub max_callee_paths: usize,
    /// Loop bound for callee path enumeration.
    pub loop_bound: usize,
}

impl Default for InlinerConfig {
    fn default() -> Self {
        Self {
            max_depth: 10,
            max_paths: 5000,
            max_callee_paths: 500,
            loop_bound: 1,
        }
    }
}

/// Inline internal calls in the given paths.
///
/// For each path, scan for `InternalCall` constraints. For each call:
/// 1. Look up the callee's CFG and enumerate its paths
/// 2. Bind callee params to caller args (Assign constraints)
/// 3. Cross-product: each callee path produces a new caller path variant
/// 4. Callee paths that revert -> caller path also reverts at that point
///
/// This is the core of inter-procedural analysis.
pub fn inline_paths(
    caller_paths: Vec<Path>,
    cfg_map: &HashMap<NodeId, CFG>,
    ctx: &ASTContext,
    config: &InlinerConfig,
) -> Vec<Path> {
    let enum_config = EnumeratorConfig {
        max_paths: config.max_paths,
        loop_bound: config.loop_bound,
    };

    // Cache callee paths to avoid re-enumeration
    let mut callee_cache: HashMap<NodeId, Vec<Path>> = HashMap::new();

    let mut result = Vec::new();

    for path in caller_paths {
        let expanded = inline_single_path(
            path,
            cfg_map,
            ctx,
            config,
            &enum_config,
            &mut callee_cache,
            0,
        );
        for p in expanded {
            if result.len() >= config.max_paths {
                return result;
            }
            result.push(p);
        }
    }

    result
}

/// Inline internal calls in a single path, recursively.
fn inline_single_path(
    path: Path,
    cfg_map: &HashMap<NodeId, CFG>,
    ctx: &ASTContext,
    config: &InlinerConfig,
    enum_config: &EnumeratorConfig,
    callee_cache: &mut HashMap<NodeId, Vec<Path>>,
    depth: usize,
) -> Vec<Path> {
    if depth >= config.max_depth {
        return vec![path];
    }

    // Find the first InternalCall constraint
    let call_idx = path.constraints.iter().position(|c| {
        matches!(c, Constraint::InternalCall { .. })
    });

    let call_idx = match call_idx {
        Some(idx) => idx,
        None => return vec![path], // No more calls to inline
    };

    // Extract call info
    let (call_node, callee_function_id, arguments, callee_params) = match &path.constraints[call_idx] {
        Constraint::InternalCall {
            call_node,
            callee_function_id,
            arguments,
            callee_params,
        } => (*call_node, *callee_function_id, arguments.clone(), callee_params.clone()),
        _ => unreachable!(),
    };

    // Cycle detection: skip inlining if the callee is the same as the root
    // function being analyzed. This catches direct self-recursion (f calls f)
    // and chain-back-to-root recursion (f calls g calls f). Other mutual
    // recursion patterns (g calls h calls g) are bounded by max_depth/max_paths.
    if callee_function_id == path.function_id {
        return vec![path];
    }

    // Get callee CFG
    let callee_cfg = match cfg_map.get(&callee_function_id) {
        Some(cfg) => cfg,
        None => return vec![path], // Can't inline, keep as-is
    };

    // Get or enumerate callee paths
    let all_callee_paths = callee_cache.entry(callee_function_id).or_insert_with(|| {
        enumerate_paths(callee_cfg, ctx, enum_config)
    }).clone();

    let callee_name = callee_cfg.function_name.clone();
    let total_callee_paths = all_callee_paths.len();

    // Cap callee paths per call site to prevent cross-product explosion.
    // E.g., _processUserAccountData has 712 paths — using all in a cross-product
    // with multiple call sites would blow up to millions of paths.
    let callee_paths: &[Path] = if all_callee_paths.len() > config.max_callee_paths {
        &all_callee_paths[..config.max_callee_paths]
    } else {
        &all_callee_paths
    };

    // Split caller constraints: before call, after call
    let before_call: Vec<Constraint> = path.constraints[..call_idx].to_vec();
    let after_call: Vec<Constraint> = path.constraints[call_idx + 1..].to_vec();

    let mut expanded = Vec::new();

    for callee_path in callee_paths {
        // Build the param binding constraints:
        // param_0 = arg_0, param_1 = arg_1, ...
        let mut param_bindings: Vec<Constraint> = Vec::new();
        for (param_ref, arg_expr) in callee_params.iter().zip(arguments.iter()) {
            param_bindings.push(Constraint::Assign {
                target: param_ref.clone(),
                value: arg_expr.clone(),
                source: None,
            });
        }

        let mut new_path = Path::new(path.function_id);
        new_path.blocks = path.blocks.clone();

        // Constraints: before_call + param_bindings + callee_constraints + after_call
        new_path.constraints = before_call.clone();
        new_path.constraints.extend(param_bindings);
        new_path.constraints.extend(callee_path.constraints.clone());

        if callee_path.exit == PathExit::Revert {
            // Callee reverted — the caller path also reverts at this point.
            // Don't append after_call constraints (they're unreachable).
            new_path.exit = PathExit::Revert;
        } else {
            // Callee returned normally — continue with remaining caller constraints.
            new_path.constraints.extend(after_call.clone());
            new_path.exit = path.exit;
        }

        // Track inlining info
        new_path.inlined_calls = path.inlined_calls.clone();
        new_path.inlined_calls.push(InlinedCallInfo {
            call_node,
            callee_function_id,
            callee_name: callee_name.clone(),
            callee_paths: total_callee_paths,
            feasible_paths: total_callee_paths, // Updated later by feasibility checker
        });

        // Recursively inline remaining calls in the expanded path
        let further = inline_single_path(
            new_path,
            cfg_map,
            ctx,
            config,
            enum_config,
            callee_cache,
            depth + 1,
        );
        expanded.extend(further);

        if expanded.len() >= config.max_paths {
            break;
        }
    }

    expanded
}

/// Get the parameter VariableDeclaration NodeIds for a function.
pub fn get_function_params(func_id: NodeId, ctx: &ASTContext) -> Vec<NodeId> {
    let node = match ctx.locate(func_id) {
        Some(n) => n,
        None => return vec![],
    };
    let func = match node {
        ASTNode::FunctionDefinition(f) => f,
        _ => return vec![],
    };
    let param_list = match ctx.locate(func.parameters) {
        Some(ASTNode::ParameterList(pl)) => pl,
        _ => return vec![],
    };
    param_list.parameters.clone()
}
