use std::collections::HashMap;

use crate::ast::constants::FunctionVisibility;
use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::ASTNode;
use crate::cfg::{build_all_cfgs, CFG};
use crate::constraints::detect_mul_after_div;
use crate::constraints::reentrancy::{self, ReentrancyFinding, Severity};
use crate::constraints::access_control::{self, AccessControlFinding};
use crate::constraints::VarRef;
use crate::paths::{
    enumerate_paths, inline_paths, filter_infeasible_paths, filter_infeasible_paths_with_env,
    EnumeratorConfig, InlinerConfig, Path, PathExit, AbsValue,
};

/// A unified finding from the analysis pipeline.
#[derive(Debug, Clone)]
pub enum Finding {
    Reentrancy(ReentrancyFinding),
    AccessControl(AccessControlFinding),
}

impl Finding {
    pub fn severity(&self) -> &Severity {
        match self {
            Finding::Reentrancy(f) => &f.severity,
            Finding::AccessControl(f) => &f.severity,
        }
    }

    pub fn category(&self) -> &'static str {
        match self {
            Finding::Reentrancy(_) => "reentrancy",
            Finding::AccessControl(_) => "access-control",
        }
    }
}

/// Results of analyzing a single function.
#[derive(Debug)]
pub struct FunctionAnalysis {
    pub function_id: NodeId,
    pub function_name: String,
    pub contract_name: Option<String>,
    /// Intra-procedural paths (before inlining).
    pub intra_paths: usize,
    /// Inter-procedural paths (after inlining).
    pub inter_paths: usize,
    /// Paths marked infeasible.
    pub infeasible_paths: usize,
    /// Feasible paths remaining.
    pub feasible_paths: usize,
    /// Return paths.
    pub return_paths: usize,
    /// Revert paths.
    pub revert_paths: usize,
    /// Detailed path info.
    pub paths: Vec<Path>,
    /// Which callees were inlined.
    pub inlined_callees: Vec<(String, usize)>, // (name, num_paths)
    /// Security findings for this function.
    pub findings: Vec<Finding>,
}

/// Configuration for the full analysis pipeline.
#[derive(Debug, Clone)]
pub struct AnalysisConfig {
    pub enumerator: EnumeratorConfig,
    pub inliner: InlinerConfig,
    /// Whether to run inter-procedural inlining.
    pub inline_calls: bool,
    /// Whether to run feasibility checking.
    pub check_feasibility: bool,
    /// Whether to inline external (cross-contract) calls when type is known.
    pub include_external: bool,
    /// Compiler version for type inference (used by external call resolution).
    pub compiler_version: String,
    /// Initial environment for feasibility checking.
    /// Maps variable references (state vars, params) to initial abstract values (ranges/points).
    /// Variables not in this map default to Top (unconstrained).
    pub initial_env: HashMap<VarRef, AbsValue>,
}

impl Default for AnalysisConfig {
    fn default() -> Self {
        Self {
            enumerator: EnumeratorConfig::default(),
            inliner: InlinerConfig::default(),
            inline_calls: true,
            check_feasibility: true,
            include_external: true,
            compiler_version: "0.8.20".to_string(),
            initial_env: HashMap::new(),
        }
    }
}

/// Run path analysis on a single function.
pub fn analyze_function(
    func_id: NodeId,
    ctx: &ASTContext,
    cfg_map: &HashMap<NodeId, CFG>,
    config: &AnalysisConfig,
) -> Option<FunctionAnalysis> {
    let cfg = cfg_map.get(&func_id)?;
    let func = match ctx.locate(func_id)? {
        ASTNode::FunctionDefinition(f) => f,
        _ => return None,
    };

    // Find contract name
    let contract_name = func.base.parent.and_then(|pid| {
        match ctx.locate(pid)? {
            ASTNode::ContractDefinition(c) => Some(c.name.clone()),
            _ => None,
        }
    });

    // Step 1: Enumerate intra-procedural paths
    let mut paths = enumerate_paths(cfg, ctx, &config.enumerator);
    let intra_count = paths.len();

    // Step 2: Inline internal calls (inter-procedural)
    let inter_count;
    if config.inline_calls {
        paths = inline_paths(paths, cfg_map, ctx, &config.inliner);
        inter_count = paths.len();
    } else {
        inter_count = intra_count;
    }

    // Step 2.5: Detect mul-after-div precision loss patterns (post-inlining)
    for path in &mut paths {
        let mul_after_div = detect_mul_after_div(&path.constraints);
        path.constraints.extend(mul_after_div);
    }

    // Step 3: Check feasibility (with initial bounds from setup config if provided)
    let infeasible_count;
    if config.check_feasibility {
        if config.initial_env.is_empty() {
            infeasible_count = filter_infeasible_paths(&mut paths);
        } else {
            infeasible_count = filter_infeasible_paths_with_env(&mut paths, &config.initial_env);
        }
    } else {
        infeasible_count = 0;
    }

    let feasible_count = paths.iter().filter(|p| p.feasible).count();
    let return_count = paths.iter().filter(|p| p.feasible && p.exit == PathExit::Return).count();
    let revert_count = paths.iter().filter(|p| p.feasible && p.exit == PathExit::Revert).count();

    // Collect unique inlined callees
    let mut callee_map: HashMap<String, usize> = HashMap::new();
    for path in &paths {
        for ic in &path.inlined_calls {
            callee_map.entry(ic.callee_name.clone())
                .and_modify(|v| *v = (*v).max(ic.callee_paths))
                .or_insert(ic.callee_paths);
        }
    }
    let inlined_callees: Vec<(String, usize)> = callee_map.into_iter().collect();

    // Step 4: Run security property checkers on feasible paths
    let mut findings = Vec::new();

    // Reentrancy: check each feasible path for CEI violations
    for path in &paths {
        let reentrancy_findings = reentrancy::check_reentrancy(path, ctx);
        for f in reentrancy_findings {
            findings.push(Finding::Reentrancy(f));
        }
    }

    // Access control: check if this function needs a msg.sender guard
    // Skip constructors — they run once at deploy time, access control is irrelevant
    if !func.is_constructor {
        if let Some(ac_finding) = access_control::check_access_control(func_id, &paths, ctx) {
            findings.push(Finding::AccessControl(ac_finding));
        }
    }

    // Use "constructor" for unnamed constructors
    let display_name = if func.name.is_empty() {
        if func.is_constructor { "constructor".to_string() } else { "<fallback>".to_string() }
    } else {
        func.name.clone()
    };

    Some(FunctionAnalysis {
        function_id: func_id,
        function_name: display_name,
        contract_name,
        intra_paths: intra_count,
        inter_paths: inter_count,
        infeasible_paths: infeasible_count,
        feasible_paths: feasible_count,
        return_paths: return_count,
        revert_paths: revert_count,
        paths,
        inlined_callees,
        findings,
    })
}

/// Analyze all functions in the context (or a filtered set).
///
/// When `contract_filter` is specified, includes all inherited functions from
/// base contracts (via C3 linearization), not just those directly defined in
/// the contract. Only the most-derived version of each function is included
/// (first match in linearization order). Private functions from base contracts
/// are excluded since they are not inherited.
pub fn analyze_all(
    ctx: &ASTContext,
    config: &AnalysisConfig,
    contract_filter: Option<&str>,
    entry_filter: Option<&str>,
) -> Vec<FunctionAnalysis> {
    let cfg_map = build_all_cfgs(ctx);
    analyze_all_with_cfgs(ctx, config, contract_filter, entry_filter, &cfg_map)
}

/// Like `analyze_all` but accepts a pre-built CFG map (avoids rebuilding for scoped analysis).
pub fn analyze_all_with_cfgs(
    ctx: &ASTContext,
    config: &AnalysisConfig,
    contract_filter: Option<&str>,
    entry_filter: Option<&str>,
    cfg_map: &HashMap<NodeId, CFG>,
) -> Vec<FunctionAnalysis> {
    // Collect function IDs to analyze
    let func_ids: Vec<NodeId> = if let Some(contract_name) = contract_filter {
        collect_contract_functions(ctx, &cfg_map, contract_name)
    } else {
        // No filter: all functions with CFGs
        cfg_map.keys().copied().collect()
    };

    let mut results = Vec::new();

    for func_id in func_ids {
        let func = match ctx.locate(func_id) {
            Some(ASTNode::FunctionDefinition(f)) => f,
            _ => continue,
        };

        // Apply entry filter (e.g., "Morpho.borrow")
        if let Some(entry) = entry_filter {
            let parts: Vec<&str> = entry.split('.').collect();
            let matches = if parts.len() == 2 {
                // For entry filter with "Contract.func", match against the target
                // contract name (the filtered contract, not the defining contract)
                let contract_match = contract_filter
                    .map(|c| c == parts[0])
                    .unwrap_or_else(|| {
                        func.base.parent.and_then(|pid| {
                            match ctx.locate(pid) {
                                Some(ASTNode::ContractDefinition(c)) => Some(c.name.as_str() == parts[0]),
                                _ => None,
                            }
                        }).unwrap_or(false)
                    });
                contract_match && func.name == parts[1]
            } else {
                func.name == entry
            };

            if !matches {
                continue;
            }
        }

        if let Some(analysis) = analyze_function(func_id, ctx, &cfg_map, config) {
            results.push(analysis);
        }
    }

    results
}

/// Collect all function IDs that belong to a contract, including inherited ones.
/// Uses C3 linearization order. Only the most-derived version of each function
/// is included. Private base functions are excluded.
fn collect_contract_functions(
    ctx: &ASTContext,
    cfg_map: &HashMap<NodeId, CFG>,
    contract_name: &str,
) -> Vec<NodeId> {
    // Find the target contract
    let contract = ctx.iter()
        .find_map(|(&_id, node)| {
            if let ASTNode::ContractDefinition(c) = node {
                if c.name == contract_name {
                    return Some(c);
                }
            }
            None
        });

    let contract = match contract {
        Some(c) => c,
        None => return Vec::new(),
    };

    // Walk linearized base contracts in C3 order (most derived first).
    // Track seen function signatures to skip overridden versions.
    let mut seen_signatures: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut func_ids = Vec::new();

    for &base_id in &contract.linearized_base_contracts {
        let base = match ctx.locate(base_id) {
            Some(ASTNode::ContractDefinition(c)) => c,
            _ => continue,
        };

        let is_target = base.name == contract_name;

        for &child_id in &base.children {
            let func = match ctx.locate(child_id) {
                Some(ASTNode::FunctionDefinition(f)) => f,
                _ => continue,
            };

            // Skip functions without CFGs (no body / abstract)
            if !cfg_map.contains_key(&child_id) {
                continue;
            }

            // Skip private functions from base contracts (they're not inherited)
            if !is_target && func.visibility == FunctionVisibility::Private {
                continue;
            }

            // Build a signature key for deduplication.
            // For constructors/fallback/receive, use the kind as the key.
            let sig_key = if func.name.is_empty() {
                format!("{:?}", func.kind)
            } else {
                // Use name + parameter types for proper overload handling
                let param_types = func.base.parent.and_then(|_| {
                    if let Some(ASTNode::ParameterList(params)) = ctx.locate(func.parameters) {
                        let types: Vec<String> = params.parameters.iter()
                            .filter_map(|&pid| {
                                if let Some(ASTNode::VariableDeclaration(vd)) = ctx.locate(pid) {
                                    Some(vd.type_string.clone())
                                } else {
                                    None
                                }
                            })
                            .collect();
                        Some(types.join(","))
                    } else {
                        None
                    }
                }).unwrap_or_default();
                format!("{}({})", func.name, param_types)
            };

            // First match in C3 order is the most-derived version
            if seen_signatures.insert(sig_key) {
                func_ids.push(child_id);
            }
        }
    }

    func_ids
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::node_factory::ASTNodeFactory;
    use crate::ast::constants::*;
    use crate::cfg::build_all_cfgs;
    use crate::constraints::{Constraint, ArithCheck};
    use crate::paths::*;

    /// Build a minimal AST for testing:
    ///
    /// ```solidity
    /// contract Test {
    ///     function bar(bool x) internal returns (uint256) {
    ///         if (x) {
    ///             return 1;  // true branch
    ///         } else {
    ///             return 0;  // false branch
    ///         }
    ///     }
    ///
    ///     function foo() public {
    ///         bar(true);   // should eliminate the else branch
    ///     }
    /// }
    /// ```
    fn build_test_ast() -> (ASTContext, NodeId, NodeId) {
        let mut ctx = ASTContext::new();
        let mut f = ASTNodeFactory::new(&mut ctx);

        // Source unit
        let su = f.make_source_unit("test.sol", 0, "test.sol", vec![], None);

        // Contract (children will be added after we create functions)
        let contract = f.make_contract_definition(
            "Test", su, ContractKind::Contract,
            false, true, vec![], vec![], vec![], None, vec![],
        );

        // --- bar(bool x) ---
        // Parameter: bool x
        let x_decl = f.make_variable_declaration(
            "x", contract, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Internal, None, None, None,
        );
        let bar_params = f.make_parameter_list(vec![x_decl]);
        let bar_ret_params = f.make_parameter_list(vec![]);

        // if(x) condition: identifier "x" referencing x_decl
        let x_ident = f.make_identifier("x", x_decl, "bool", None);

        // true branch: return 1
        let lit_1 = f.make_literal(LiteralKind::Number, Some("1"), "1", None);
        let ret_1 = f.make_return(bar_ret_params, Some(lit_1));
        let true_block = f.make_block(vec![ret_1]);

        // false branch: return 0
        let lit_0 = f.make_literal(LiteralKind::Number, Some("0"), "0", None);
        let ret_0 = f.make_return(bar_ret_params, Some(lit_0));
        let false_block = f.make_block(vec![ret_0]);

        // if statement
        let if_stmt = f.make_if_statement(x_ident, true_block, Some(false_block));
        let bar_body = f.make_block(vec![if_stmt]);

        let bar_func = f.make_function_definition(
            contract, FunctionKind::Function, "bar",
            false, FunctionVisibility::Internal,
            FunctionStateMutability::NonPayable, false,
            bar_params, bar_ret_params, vec![], None,
            Some(bar_body), None, None,
        );

        // --- foo() ---
        let foo_params = f.make_parameter_list(vec![]);
        let foo_ret_params = f.make_parameter_list(vec![]);

        // bar(true) call
        let bar_ident = f.make_identifier("bar", bar_func, "function (bool) returns (uint256)", None);
        let true_lit = f.make_literal(LiteralKind::Bool, Some("true"), "01", None);
        let bar_call = f.make_function_call(bar_ident, vec![true_lit], FunctionCallKind::FunctionCall);
        let bar_call_stmt = f.make_expression_statement(bar_call);

        let foo_body = f.make_block(vec![bar_call_stmt]);

        let foo_func = f.make_function_definition(
            contract, FunctionKind::Function, "foo",
            false, FunctionVisibility::Public,
            FunctionStateMutability::NonPayable, false,
            foo_params, foo_ret_params, vec![], None,
            Some(foo_body), None, None,
        );

        // Wire up children lists so parent pointers get set correctly
        // SourceUnit -> ContractDefinition
        if let Some(ASTNode::SourceUnit(su_node)) = ctx.get_mut(su) {
            su_node.children = vec![contract];
        }
        // ContractDefinition -> bar, foo
        if let Some(ASTNode::ContractDefinition(cd)) = ctx.get_mut(contract) {
            cd.children = vec![bar_func, foo_func];
        }
        // Set parent references
        ctx.accept_children();

        (ctx, foo_func, bar_func)
    }

    #[test]
    fn test_cfg_building() {
        let (ctx, foo_func, bar_func) = build_test_ast();
        let cfgs = build_all_cfgs(&ctx);

        assert!(cfgs.contains_key(&foo_func), "foo should have a CFG");
        assert!(cfgs.contains_key(&bar_func), "bar should have a CFG");

        let bar_cfg = &cfgs[&bar_func];
        // bar has: entry, if-true-block, if-false-block, merge, exit + branches
        assert!(bar_cfg.blocks.len() >= 4, "bar CFG should have at least 4 blocks, got {}", bar_cfg.blocks.len());
    }

    #[test]
    fn test_intra_procedural_paths() {
        let (ctx, foo_func, bar_func) = build_test_ast();
        let cfgs = build_all_cfgs(&ctx);

        let config = EnumeratorConfig::default();

        // bar should have 2 intra-procedural paths (true branch, false branch)
        let bar_paths = enumerate_paths(&cfgs[&bar_func], &ctx, &config);
        assert_eq!(bar_paths.len(), 2, "bar should have 2 paths, got {}", bar_paths.len());

        // foo should have 1 intra-procedural path (straight-line)
        let foo_paths = enumerate_paths(&cfgs[&foo_func], &ctx, &config);
        assert_eq!(foo_paths.len(), 1, "foo should have 1 path before inlining, got {}", foo_paths.len());
    }

    #[test]
    fn test_inter_procedural_inlining() {
        let (ctx, foo_func, _bar_func) = build_test_ast();
        let cfgs = build_all_cfgs(&ctx);

        let enum_config = EnumeratorConfig::default();
        let inline_config = InlinerConfig::default();

        let foo_paths = enumerate_paths(&cfgs[&foo_func], &ctx, &enum_config);
        assert_eq!(foo_paths.len(), 1);

        // After inlining, foo should have 2 paths (bar's true + false branches)
        let inlined = inline_paths(foo_paths, &cfgs, &ctx, &inline_config);
        assert_eq!(inlined.len(), 2, "foo should have 2 paths after inlining bar, got {}", inlined.len());

        // Check that inlining info is tracked
        for path in &inlined {
            assert!(!path.inlined_calls.is_empty(), "paths should have inlined call info");
            assert_eq!(path.inlined_calls[0].callee_name, "bar");
        }
    }

    #[test]
    fn test_feasibility_filters_infeasible_branch() {
        let (ctx, foo_func, _bar_func) = build_test_ast();
        let cfgs = build_all_cfgs(&ctx);

        let config = AnalysisConfig::default();
        let analysis = analyze_function(foo_func, &ctx, &cfgs, &config).unwrap();

        // After inlining bar(true), the false branch of bar should be infeasible
        // because we assert x == true on the true branch and assert NOT(x == true) on the false branch,
        // but x is bound to true via argument propagation.
        assert!(analysis.infeasible_paths > 0,
            "should have infeasible paths after inlining bar(true), got {} infeasible out of {} total",
            analysis.infeasible_paths, analysis.inter_paths);

        assert_eq!(analysis.feasible_paths, 1,
            "only the true branch should be feasible when calling bar(true), got {}",
            analysis.feasible_paths);
    }

    /// Build AST for testing checked arithmetic:
    ///
    /// ```solidity
    /// contract Arith {
    ///     function divvy(uint256 a, uint256 b) internal returns (uint256) {
    ///         return a / b;
    ///     }
    ///     function caller() public {
    ///         divvy(10, 0);  // b=0, div-by-zero should be detected
    ///     }
    /// }
    /// ```
    fn build_arith_test_ast() -> (ASTContext, NodeId, NodeId) {
        let mut ctx = ASTContext::new();
        let mut f = ASTNodeFactory::new(&mut ctx);

        let su = f.make_source_unit("arith.sol", 0, "arith.sol", vec![], None);
        let contract = f.make_contract_definition(
            "Arith", su, ContractKind::Contract,
            false, true, vec![], vec![], vec![], None, vec![],
        );

        // divvy(uint256 a, uint256 b)
        let a_decl = f.make_variable_declaration(
            "a", contract, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Internal, None, None, None,
        );
        let b_decl = f.make_variable_declaration(
            "b", contract, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Internal, None, None, None,
        );
        let divvy_params = f.make_parameter_list(vec![a_decl, b_decl]);
        let divvy_ret_params = f.make_parameter_list(vec![]);

        // return a / b
        let a_ident = f.make_identifier("a", a_decl, "uint256", None);
        let b_ident = f.make_identifier("b", b_decl, "uint256", None);
        let div_op = f.make_binary_operation("/", a_ident, b_ident, None);
        let ret = f.make_return(divvy_ret_params, Some(div_op));
        let divvy_body = f.make_block(vec![ret]);

        let divvy_func = f.make_function_definition(
            contract, FunctionKind::Function, "divvy",
            false, FunctionVisibility::Internal,
            FunctionStateMutability::NonPayable, false,
            divvy_params, divvy_ret_params, vec![], None,
            Some(divvy_body), None, None,
        );

        // caller() { divvy(10, 0); }
        let caller_params = f.make_parameter_list(vec![]);
        let caller_ret_params = f.make_parameter_list(vec![]);

        let divvy_ident = f.make_identifier("divvy", divvy_func, "function", None);
        let lit_10 = f.make_literal(LiteralKind::Number, Some("10"), "a", None);
        let lit_0 = f.make_literal(LiteralKind::Number, Some("0"), "0", None);
        let divvy_call = f.make_function_call(divvy_ident, vec![lit_10, lit_0], FunctionCallKind::FunctionCall);
        let call_stmt = f.make_expression_statement(divvy_call);

        let caller_body = f.make_block(vec![call_stmt]);

        let caller_func = f.make_function_definition(
            contract, FunctionKind::Function, "caller",
            false, FunctionVisibility::Public,
            FunctionStateMutability::NonPayable, false,
            caller_params, caller_ret_params, vec![], None,
            Some(caller_body), None, None,
        );

        if let Some(ASTNode::SourceUnit(su_node)) = ctx.get_mut(su) {
            su_node.children = vec![contract];
        }
        if let Some(ASTNode::ContractDefinition(cd)) = ctx.get_mut(contract) {
            cd.children = vec![divvy_func, caller_func];
        }
        ctx.accept_children();

        (ctx, caller_func, divvy_func)
    }

    #[test]
    fn test_div_by_zero_constraint() {
        let (ctx, caller_func, _divvy_func) = build_arith_test_ast();
        let cfgs = build_all_cfgs(&ctx);

        let config = AnalysisConfig::default();
        let analysis = analyze_function(caller_func, &ctx, &cfgs, &config).unwrap();

        // When divvy(10, 0) is inlined, b=0, and the path contains a CheckedArith(DivByZero)
        // constraint that `b != 0` which evaluates to false -> infeasible.
        // The path through divvy is just one path (straight-line return a/b).
        // After inlining with b=0, the div-by-zero check should mark it infeasible.
        assert_eq!(analysis.inter_paths, 1, "should have 1 inlined path");

        // Check that we detected the CheckedArith constraints
        let has_arith = analysis.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { .. }))
        });
        assert!(has_arith, "should have CheckedArith constraints from a/b");

        // The path should be infeasible because b=0 triggers div-by-zero
        assert_eq!(analysis.infeasible_paths, 1,
            "divvy(10, 0) should be infeasible due to div-by-zero, got {} infeasible",
            analysis.infeasible_paths);
    }

    #[test]
    fn test_text_output() {
        let (ctx, foo_func, _) = build_test_ast();
        let cfgs = build_all_cfgs(&ctx);

        let config = AnalysisConfig::default();
        let analysis = analyze_function(foo_func, &ctx, &cfgs, &config).unwrap();

        let text = crate::output::format_analysis_text(&[analysis]);
        assert!(text.contains("Intra-procedural paths:"), "output should show intra paths");
        assert!(text.contains("Inter-procedural paths:"), "output should show inter paths");
        assert!(text.contains("Infeasible paths:"), "output should show infeasible count");
        assert!(text.contains("bar"), "output should mention inlined callee bar");
    }

    /// Build AST for testing modifier handling:
    ///
    /// ```solidity
    /// contract Guarded {
    ///     modifier onlyOwner() {
    ///         require(msg.sender == owner);
    ///         _;
    ///     }
    ///
    ///     function setFee(uint256 fee) public onlyOwner {
    ///         require(fee != 0);
    ///     }
    /// }
    /// ```
    fn build_modifier_test_ast() -> (ASTContext, NodeId) {
        let mut ctx = ASTContext::new();
        let mut f = ASTNodeFactory::new(&mut ctx);

        let su = f.make_source_unit("guard.sol", 0, "guard.sol", vec![], None);
        let contract = f.make_contract_definition(
            "Guarded", su, ContractKind::Contract,
            false, true, vec![], vec![], vec![], None, vec![],
        );

        // modifier onlyOwner() { require(msg.sender == owner); _; }
        let mod_params = f.make_parameter_list(vec![]);
        // Simulate require(msg.sender == owner) — use an opaque state var read
        // so feasibility checker can't resolve it (stays Top)
        let owner_var = f.make_variable_declaration(
            "owner", contract, false, false, Mutability::Mutable,
            None, DataLocation::Default, true, // state_variable = true
            StateVariableVisibility::Internal, None, None, None,
        );
        let owner_ident = f.make_identifier("owner", owner_var, "address", None);
        let require_ident = f.make_identifier("require", -1, "function (bool)", None);
        let require_call = f.make_function_call(require_ident, vec![owner_ident], FunctionCallKind::FunctionCall);
        let require_stmt = f.make_expression_statement(require_call);
        let placeholder = f.make_placeholder_statement();
        let mod_body = f.make_block(vec![require_stmt, placeholder]);

        let modifier_def = f.make_modifier_definition(
            "onlyOwner", false, "internal", mod_params, None, Some(mod_body), None, None,
        );

        // function setFee(uint256 fee) public onlyOwner { require(fee != 0); }
        let fee_decl = f.make_variable_declaration(
            "fee", contract, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Internal, None, None, None,
        );
        let func_params = f.make_parameter_list(vec![fee_decl]);
        let func_ret_params = f.make_parameter_list(vec![]);

        // require(fee != 0) in body
        let fee_ident = f.make_identifier("fee", fee_decl, "uint256", None);
        let zero_lit = f.make_literal(LiteralKind::Number, Some("0"), "0", None);
        let neq_expr = f.make_binary_operation("!=", fee_ident, zero_lit, None);
        let req_ident2 = f.make_identifier("require", -1, "function (bool)", None);
        let req_call2 = f.make_function_call(req_ident2, vec![neq_expr], FunctionCallKind::FunctionCall);
        let req_stmt2 = f.make_expression_statement(req_call2);
        let func_body = f.make_block(vec![req_stmt2]);

        // ModifierInvocation: references the onlyOwner ModifierDefinition
        let mod_name_ident = f.make_identifier("onlyOwner", modifier_def, "modifier ()", None);
        let mod_invocation = f.make_modifier_invocation(
            mod_name_ident, vec![], Some(ModifierInvocationKind::ModifierInvocation),
        );

        let set_fee_func = f.make_function_definition(
            contract, FunctionKind::Function, "setFee",
            false, FunctionVisibility::Public,
            FunctionStateMutability::NonPayable, false,
            func_params, func_ret_params, vec![mod_invocation], None,
            Some(func_body), None, None,
        );

        // Wire up
        if let Some(ASTNode::SourceUnit(su_node)) = ctx.get_mut(su) {
            su_node.children = vec![contract];
        }
        if let Some(ASTNode::ContractDefinition(cd)) = ctx.get_mut(contract) {
            cd.children = vec![modifier_def, set_fee_func];
        }
        ctx.accept_children();

        (ctx, set_fee_func)
    }

    #[test]
    fn test_modifier_paths() {
        let (ctx, set_fee_func) = build_modifier_test_ast();
        let cfgs = build_all_cfgs(&ctx);

        let config = AnalysisConfig::default();
        let analysis = analyze_function(set_fee_func, &ctx, &cfgs, &config).unwrap();

        // setFee with onlyOwner should have 3 paths:
        // 1. modifier require fails -> revert
        // 2. modifier passes, body require fails -> revert
        // 3. modifier passes, body require passes -> return
        assert_eq!(analysis.intra_paths, 3,
            "setFee with onlyOwner should have 3 paths (modifier require + body require + return), got {}",
            analysis.intra_paths);

        assert_eq!(analysis.return_paths, 1, "should have 1 return path");
        assert_eq!(analysis.revert_paths, 2, "should have 2 revert paths");
    }

    /// Test multiple modifiers chaining:
    ///
    /// ```solidity
    /// modifier mod1() { require(cond1); _; }
    /// modifier mod2() { require(cond2); _; }
    /// function guarded() mod1 mod2 { require(cond3); }
    /// ```
    ///
    /// Expected: 4 paths (mod1 fail, mod2 fail, body fail, body pass)
    #[test]
    fn test_multiple_modifiers() {
        let mut ctx = ASTContext::new();
        let mut f = ASTNodeFactory::new(&mut ctx);

        let su = f.make_source_unit("multi.sol", 0, "multi.sol", vec![], None);
        let contract = f.make_contract_definition(
            "Multi", su, ContractKind::Contract,
            false, true, vec![], vec![], vec![], None, vec![],
        );

        // State var for opaque conditions
        let sv1 = f.make_variable_declaration(
            "cond1", contract, false, false, Mutability::Mutable,
            None, DataLocation::Default, true,
            StateVariableVisibility::Internal, None, None, None,
        );
        let sv2 = f.make_variable_declaration(
            "cond2", contract, false, false, Mutability::Mutable,
            None, DataLocation::Default, true,
            StateVariableVisibility::Internal, None, None, None,
        );
        let sv3 = f.make_variable_declaration(
            "cond3", contract, false, false, Mutability::Mutable,
            None, DataLocation::Default, true,
            StateVariableVisibility::Internal, None, None, None,
        );

        // modifier mod1() { require(cond1); _; }
        let mod1_params = f.make_parameter_list(vec![]);
        let c1_ident = f.make_identifier("cond1", sv1, "bool", None);
        let req1_ident = f.make_identifier("require", -1, "function (bool)", None);
        let req1_call = f.make_function_call(req1_ident, vec![c1_ident], FunctionCallKind::FunctionCall);
        let req1_stmt = f.make_expression_statement(req1_call);
        let ph1 = f.make_placeholder_statement();
        let mod1_body = f.make_block(vec![req1_stmt, ph1]);
        let mod1_def = f.make_modifier_definition(
            "mod1", false, "internal", mod1_params, None, Some(mod1_body), None, None,
        );

        // modifier mod2() { require(cond2); _; }
        let mod2_params = f.make_parameter_list(vec![]);
        let c2_ident = f.make_identifier("cond2", sv2, "bool", None);
        let req2_ident = f.make_identifier("require", -1, "function (bool)", None);
        let req2_call = f.make_function_call(req2_ident, vec![c2_ident], FunctionCallKind::FunctionCall);
        let req2_stmt = f.make_expression_statement(req2_call);
        let ph2 = f.make_placeholder_statement();
        let mod2_body = f.make_block(vec![req2_stmt, ph2]);
        let mod2_def = f.make_modifier_definition(
            "mod2", false, "internal", mod2_params, None, Some(mod2_body), None, None,
        );

        // function guarded() mod1 mod2 { require(cond3); }
        let func_params = f.make_parameter_list(vec![]);
        let func_ret_params = f.make_parameter_list(vec![]);
        let c3_ident = f.make_identifier("cond3", sv3, "bool", None);
        let req3_ident = f.make_identifier("require", -1, "function (bool)", None);
        let req3_call = f.make_function_call(req3_ident, vec![c3_ident], FunctionCallKind::FunctionCall);
        let req3_stmt = f.make_expression_statement(req3_call);
        let func_body = f.make_block(vec![req3_stmt]);

        let mod1_name = f.make_identifier("mod1", mod1_def, "modifier ()", None);
        let mod1_inv = f.make_modifier_invocation(
            mod1_name, vec![], Some(ModifierInvocationKind::ModifierInvocation),
        );
        let mod2_name = f.make_identifier("mod2", mod2_def, "modifier ()", None);
        let mod2_inv = f.make_modifier_invocation(
            mod2_name, vec![], Some(ModifierInvocationKind::ModifierInvocation),
        );

        let guarded_func = f.make_function_definition(
            contract, FunctionKind::Function, "guarded",
            false, FunctionVisibility::Public,
            FunctionStateMutability::NonPayable, false,
            func_params, func_ret_params, vec![mod1_inv, mod2_inv], None,
            Some(func_body), None, None,
        );

        if let Some(ASTNode::SourceUnit(su_node)) = ctx.get_mut(su) {
            su_node.children = vec![contract];
        }
        if let Some(ASTNode::ContractDefinition(cd)) = ctx.get_mut(contract) {
            cd.children = vec![mod1_def, mod2_def, guarded_func];
        }
        ctx.accept_children();

        let cfgs = build_all_cfgs(&ctx);
        let config = AnalysisConfig::default();
        let analysis = analyze_function(guarded_func, &ctx, &cfgs, &config).unwrap();

        // 4 paths: mod1 revert, mod2 revert, body revert, body pass
        assert_eq!(analysis.intra_paths, 4,
            "guarded() with mod1+mod2 should have 4 paths, got {}", analysis.intra_paths);
        assert_eq!(analysis.return_paths, 1);
        assert_eq!(analysis.revert_paths, 3);
    }

    /// Test inlining a callee that itself has a modifier:
    ///
    /// ```solidity
    /// modifier guard() { require(cond); _; }
    ///
    /// function callee() internal guard { return 1; }
    ///   // callee has 2 paths: guard fails -> revert, guard passes -> return 1
    ///
    /// function caller() public { callee(); }
    ///   // After inlining: 2 paths from callee (1 return, 1 revert)
    /// ```
    #[test]
    fn test_inline_callee_with_modifier() {
        let mut ctx = ASTContext::new();
        let mut f = ASTNodeFactory::new(&mut ctx);

        let su = f.make_source_unit("modcall.sol", 0, "modcall.sol", vec![], None);
        let contract = f.make_contract_definition(
            "ModCall", su, ContractKind::Contract,
            false, true, vec![], vec![], vec![], None, vec![],
        );

        // State var for opaque condition
        let sv = f.make_variable_declaration(
            "cond", contract, false, false, Mutability::Mutable,
            None, DataLocation::Default, true,
            StateVariableVisibility::Internal, None, None, None,
        );

        // modifier guard() { require(cond); _; }
        let mod_params = f.make_parameter_list(vec![]);
        let cond_ident = f.make_identifier("cond", sv, "bool", None);
        let req_ident = f.make_identifier("require", -1, "function (bool)", None);
        let req_call = f.make_function_call(req_ident, vec![cond_ident], FunctionCallKind::FunctionCall);
        let req_stmt = f.make_expression_statement(req_call);
        let ph = f.make_placeholder_statement();
        let mod_body = f.make_block(vec![req_stmt, ph]);
        let guard_def = f.make_modifier_definition(
            "guard", false, "internal", mod_params, None, Some(mod_body), None, None,
        );

        // function callee() internal guard { return 1; }
        let callee_params = f.make_parameter_list(vec![]);
        let callee_ret_params = f.make_parameter_list(vec![]);
        let lit_1 = f.make_literal(LiteralKind::Number, Some("1"), "1", None);
        let ret = f.make_return(callee_ret_params, Some(lit_1));
        let callee_body = f.make_block(vec![ret]);

        let guard_name = f.make_identifier("guard", guard_def, "modifier ()", None);
        let guard_inv = f.make_modifier_invocation(
            guard_name, vec![], Some(ModifierInvocationKind::ModifierInvocation),
        );

        let callee_func = f.make_function_definition(
            contract, FunctionKind::Function, "callee",
            false, FunctionVisibility::Internal,
            FunctionStateMutability::NonPayable, false,
            callee_params, callee_ret_params, vec![guard_inv], None,
            Some(callee_body), None, None,
        );

        // function caller() public { callee(); }
        let caller_params = f.make_parameter_list(vec![]);
        let caller_ret_params = f.make_parameter_list(vec![]);
        let callee_ident = f.make_identifier("callee", callee_func, "function", None);
        let callee_call = f.make_function_call(callee_ident, vec![], FunctionCallKind::FunctionCall);
        let call_stmt = f.make_expression_statement(callee_call);
        let caller_body = f.make_block(vec![call_stmt]);

        let caller_func = f.make_function_definition(
            contract, FunctionKind::Function, "caller",
            false, FunctionVisibility::Public,
            FunctionStateMutability::NonPayable, false,
            caller_params, caller_ret_params, vec![], None,
            Some(caller_body), None, None,
        );

        if let Some(ASTNode::SourceUnit(su_node)) = ctx.get_mut(su) {
            su_node.children = vec![contract];
        }
        if let Some(ASTNode::ContractDefinition(cd)) = ctx.get_mut(contract) {
            cd.children = vec![guard_def, callee_func, caller_func];
        }
        ctx.accept_children();

        let cfgs = build_all_cfgs(&ctx);

        // Verify callee has 2 paths (guard revert + return)
        let callee_config = AnalysisConfig { inline_calls: false, ..Default::default() };
        let callee_analysis = analyze_function(callee_func, &ctx, &cfgs, &callee_config).unwrap();
        assert_eq!(callee_analysis.intra_paths, 2,
            "callee with guard modifier should have 2 paths, got {}", callee_analysis.intra_paths);

        // Verify caller inlines callee and gets both paths
        let config = AnalysisConfig::default();
        let analysis = analyze_function(caller_func, &ctx, &cfgs, &config).unwrap();

        assert_eq!(analysis.intra_paths, 1, "caller has 1 intra path (straight-line)");
        assert_eq!(analysis.inter_paths, 2,
            "after inlining callee (which has guard modifier), caller should have 2 paths, got {}",
            analysis.inter_paths);
        assert_eq!(analysis.return_paths, 1, "1 return path (guard passes, callee returns)");
        assert_eq!(analysis.revert_paths, 1, "1 revert path (guard fails)");
    }

    #[test]
    fn test_base_constructor() {
        // contract Base {
        //     bool cond;
        //     constructor() { require(cond); }
        // }
        // contract Derived is Base {
        //     bool flag;
        //     constructor() Base() { require(flag); }
        // }
        //
        // Derived constructor should have paths from:
        //   base constructor (require(cond): revert/pass)
        //   × derived body (require(flag): revert/pass)
        // = 3 paths: base-revert, base-pass+derived-revert, base-pass+derived-pass

        let mut ctx = ASTContext::new();
        let mut f = ASTNodeFactory::new(&mut ctx);

        let su = f.make_source_unit("base.sol", 0, "base.sol", vec![], None);

        // -- Base contract --
        let base_contract = f.make_contract_definition(
            "Base", su, ContractKind::Contract,
            false, true, vec![], vec![], vec![], None, vec![],
        );

        let base_sv = f.make_variable_declaration(
            "cond", base_contract, false, false, Mutability::Mutable,
            None, DataLocation::Default, true,
            StateVariableVisibility::Internal, None, None, None,
        );

        // Base constructor: require(cond);
        let base_params = f.make_parameter_list(vec![]);
        let base_ret_params = f.make_parameter_list(vec![]);
        let cond_ident = f.make_identifier("cond", base_sv, "bool", None);
        let req_ident = f.make_identifier("require", -1, "function (bool)", None);
        let req_call = f.make_function_call(req_ident, vec![cond_ident], FunctionCallKind::FunctionCall);
        let req_stmt = f.make_expression_statement(req_call);
        let base_body = f.make_block(vec![req_stmt]);

        let base_ctor = f.make_function_definition(
            base_contract, FunctionKind::Constructor, "",
            false, FunctionVisibility::Public,
            FunctionStateMutability::NonPayable, true,
            base_params, base_ret_params, vec![], None,
            Some(base_body), None, None,
        );

        // -- Derived contract --
        let derived_contract = f.make_contract_definition(
            "Derived", su, ContractKind::Contract,
            false, true, vec![base_contract], vec![], vec![], None, vec![],
        );

        let derived_sv = f.make_variable_declaration(
            "flag", derived_contract, false, false, Mutability::Mutable,
            None, DataLocation::Default, true,
            StateVariableVisibility::Internal, None, None, None,
        );

        // Derived constructor: Base() modifier invocation as BaseConstructorSpecifier
        let derived_params = f.make_parameter_list(vec![]);
        let derived_ret_params = f.make_parameter_list(vec![]);

        // The modifier name references the Base ContractDefinition
        let base_name = f.make_identifier("Base", base_contract, "type(contract Base)", None);
        let base_inv = f.make_modifier_invocation(
            base_name, vec![], Some(ModifierInvocationKind::BaseConstructorSpecifier),
        );

        // Derived body: require(flag);
        let flag_ident = f.make_identifier("flag", derived_sv, "bool", None);
        let req_ident2 = f.make_identifier("require", -1, "function (bool)", None);
        let req_call2 = f.make_function_call(req_ident2, vec![flag_ident], FunctionCallKind::FunctionCall);
        let req_stmt2 = f.make_expression_statement(req_call2);
        let derived_body = f.make_block(vec![req_stmt2]);

        let derived_ctor = f.make_function_definition(
            derived_contract, FunctionKind::Constructor, "",
            false, FunctionVisibility::Public,
            FunctionStateMutability::NonPayable, true,
            derived_params, derived_ret_params, vec![base_inv], None,
            Some(derived_body), None, None,
        );

        // Wire up children
        if let Some(ASTNode::SourceUnit(su_node)) = ctx.get_mut(su) {
            su_node.children = vec![base_contract, derived_contract];
        }
        if let Some(ASTNode::ContractDefinition(cd)) = ctx.get_mut(base_contract) {
            cd.children = vec![base_sv, base_ctor];
        }
        if let Some(ASTNode::ContractDefinition(cd)) = ctx.get_mut(derived_contract) {
            cd.children = vec![derived_sv, derived_ctor];
        }
        ctx.accept_children();

        let cfgs = build_all_cfgs(&ctx);

        // Derived constructor should have 3 paths:
        // 1. base require(cond) reverts
        // 2. base passes, derived require(flag) reverts
        // 3. base passes, derived passes -> return
        let config = AnalysisConfig { inline_calls: false, ..Default::default() };
        let analysis = analyze_function(derived_ctor, &ctx, &cfgs, &config).unwrap();

        assert_eq!(analysis.intra_paths, 3,
            "derived constructor with base constructor should have 3 paths (base-revert, derived-revert, return), got {}",
            analysis.intra_paths);
        assert_eq!(analysis.return_paths, 1, "1 return path");
        assert_eq!(analysis.revert_paths, 2, "2 revert paths (base-revert + derived-revert)");
    }

    #[test]
    fn test_diamond_super_calls() {
        // Diamond inheritance with super.add() calls:
        //
        //         A (base)
        //        / \
        //       B   C
        //        \ /
        //         D
        //
        // C3 linearization for `contract D is B, C`: D → C → B → A
        // super.add() in D → C.add()
        // super.add() in C → B.add()
        // super.add() in B → A.add()
        //
        // All functions are straight-line (emit + return), so:
        // D.demo() → D.add() → C.add() → B.add() → A.add()
        // = 1 path through the full 4-level chain

        let mut ctx = ASTContext::new();
        let mut f = ASTNodeFactory::new(&mut ctx);

        let su = f.make_source_unit("diamond.sol", 0, "diamond.sol", vec![], None);

        // -- Contract A --
        let contract_a = f.make_contract_definition(
            "A", su, ContractKind::Contract,
            false, true, vec![], vec![], vec![], None, vec![],
        );

        // A.add(uint256 x) public virtual returns (uint256) { return x + 1; }
        let a_x_decl = f.make_variable_declaration(
            "x", contract_a, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Default, None, None, None,
        );
        let a_params = f.make_parameter_list(vec![a_x_decl]);
        let a_ret_decl = f.make_variable_declaration(
            "", contract_a, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Default, None, None, None,
        );
        let a_ret_params = f.make_parameter_list(vec![a_ret_decl]);
        let a_x_ident = f.make_identifier("x", a_x_decl, "uint256", None);
        let one_lit = f.make_literal(LiteralKind::Number, Some("1"), "1", None);
        let a_add_expr = f.make_binary_operation("+", a_x_ident, one_lit, None);
        let a_ret = f.make_return(a_ret_params, Some(a_add_expr));
        let a_body = f.make_block(vec![a_ret]);
        let a_add = f.make_function_definition(
            contract_a, FunctionKind::Function, "add",
            true, FunctionVisibility::Public,
            FunctionStateMutability::NonPayable, false,
            a_params, a_ret_params, vec![], None,
            Some(a_body), None, None,
        );

        // -- Contract B is A --
        let contract_b = f.make_contract_definition(
            "B", su, ContractKind::Contract,
            false, true, vec![contract_a], vec![], vec![], None, vec![],
        );

        // B.add(uint256 x): uint256 y = super.add(x + 1); return y + 1;
        let b_x_decl = f.make_variable_declaration(
            "x", contract_b, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Default, None, None, None,
        );
        let b_params = f.make_parameter_list(vec![b_x_decl]);
        let b_ret_decl = f.make_variable_declaration(
            "", contract_b, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Default, None, None, None,
        );
        let b_ret_params = f.make_parameter_list(vec![b_ret_decl]);

        // super.add(x + 1) — MemberAccess on super, referenced_declaration = A.add
        let b_x_ident = f.make_identifier("x", b_x_decl, "uint256", None);
        let b_one_lit = f.make_literal(LiteralKind::Number, Some("1"), "1", None);
        let b_arg = f.make_binary_operation("+", b_x_ident, b_one_lit, None);
        let b_super_ident = f.make_identifier("super", contract_b, "type(contract B)", None);
        // super.add references A.add (resolved by solc's C3 linearization)
        let b_super_add = f.make_member_access(b_super_ident, "add", a_add);
        let b_call = f.make_function_call(b_super_add, vec![b_arg], FunctionCallKind::FunctionCall);
        let b_y_decl = f.make_variable_declaration(
            "y", contract_b, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Default, None, None, None,
        );
        let b_y_assign = f.make_variable_declaration_statement(vec![Some(b_y_decl)], Some(b_call));
        let b_y_ident = f.make_identifier("y", b_y_decl, "uint256", None);
        let b_one_lit2 = f.make_literal(LiteralKind::Number, Some("1"), "1", None);
        let b_ret_expr = f.make_binary_operation("+", b_y_ident, b_one_lit2, None);
        let b_ret = f.make_return(b_ret_params, Some(b_ret_expr));
        let b_body = f.make_block(vec![b_y_assign, b_ret]);
        let b_add = f.make_function_definition(
            contract_b, FunctionKind::Function, "add",
            true, FunctionVisibility::Public,
            FunctionStateMutability::NonPayable, false,
            b_params, b_ret_params, vec![], None,
            Some(b_body), None, None,
        );

        // -- Contract C is A --
        let contract_c = f.make_contract_definition(
            "C", su, ContractKind::Contract,
            false, true, vec![contract_a], vec![], vec![], None, vec![],
        );

        // C.add(uint256 x): uint256 y = super.add(x * 2); return y * 2;
        let c_x_decl = f.make_variable_declaration(
            "x", contract_c, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Default, None, None, None,
        );
        let c_params = f.make_parameter_list(vec![c_x_decl]);
        let c_ret_decl = f.make_variable_declaration(
            "", contract_c, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Default, None, None, None,
        );
        let c_ret_params = f.make_parameter_list(vec![c_ret_decl]);

        // super.add(x * 2) — references B.add (C3: D→C→B→A, so super of C is B)
        let c_x_ident = f.make_identifier("x", c_x_decl, "uint256", None);
        let c_two_lit = f.make_literal(LiteralKind::Number, Some("2"), "2", None);
        let c_arg = f.make_binary_operation("*", c_x_ident, c_two_lit, None);
        let c_super_ident = f.make_identifier("super", contract_c, "type(contract C)", None);
        // super.add in C references B.add (C3 linearization)
        let c_super_add = f.make_member_access(c_super_ident, "add", b_add);
        let c_call = f.make_function_call(c_super_add, vec![c_arg], FunctionCallKind::FunctionCall);
        let c_y_decl = f.make_variable_declaration(
            "y", contract_c, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Default, None, None, None,
        );
        let c_y_assign = f.make_variable_declaration_statement(vec![Some(c_y_decl)], Some(c_call));
        let c_y_ident = f.make_identifier("y", c_y_decl, "uint256", None);
        let c_two_lit2 = f.make_literal(LiteralKind::Number, Some("2"), "2", None);
        let c_ret_expr = f.make_binary_operation("*", c_y_ident, c_two_lit2, None);
        let c_ret = f.make_return(c_ret_params, Some(c_ret_expr));
        let c_body = f.make_block(vec![c_y_assign, c_ret]);
        let c_add = f.make_function_definition(
            contract_c, FunctionKind::Function, "add",
            true, FunctionVisibility::Public,
            FunctionStateMutability::NonPayable, false,
            c_params, c_ret_params, vec![], None,
            Some(c_body), None, None,
        );

        // -- Contract D is B, C --
        let contract_d = f.make_contract_definition(
            "D", su, ContractKind::Contract,
            false, true, vec![contract_b, contract_c], vec![], vec![], None, vec![],
        );

        // D.add(uint256 x): uint256 y = super.add(x + 5); return y + 10;
        let d_x_decl = f.make_variable_declaration(
            "x", contract_d, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Default, None, None, None,
        );
        let d_params = f.make_parameter_list(vec![d_x_decl]);
        let d_ret_decl = f.make_variable_declaration(
            "", contract_d, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Default, None, None, None,
        );
        let d_ret_params = f.make_parameter_list(vec![d_ret_decl]);

        // super.add(x + 5) — references C.add (C3 linearization: D→C→B→A)
        let d_x_ident = f.make_identifier("x", d_x_decl, "uint256", None);
        let d_five_lit = f.make_literal(LiteralKind::Number, Some("5"), "5", None);
        let d_arg = f.make_binary_operation("+", d_x_ident, d_five_lit, None);
        let d_super_ident = f.make_identifier("super", contract_d, "type(contract D)", None);
        // super.add in D references C.add (C3 linearization)
        let d_super_add = f.make_member_access(d_super_ident, "add", c_add);
        let d_call = f.make_function_call(d_super_add, vec![d_arg], FunctionCallKind::FunctionCall);
        let d_y_decl = f.make_variable_declaration(
            "y", contract_d, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Default, None, None, None,
        );
        let d_y_assign = f.make_variable_declaration_statement(vec![Some(d_y_decl)], Some(d_call));
        let d_y_ident = f.make_identifier("y", d_y_decl, "uint256", None);
        let d_ten_lit = f.make_literal(LiteralKind::Number, Some("10"), "10", None);
        let d_ret_expr = f.make_binary_operation("+", d_y_ident, d_ten_lit, None);
        let d_ret = f.make_return(d_ret_params, Some(d_ret_expr));
        let d_body = f.make_block(vec![d_y_assign, d_ret]);
        let d_add = f.make_function_definition(
            contract_d, FunctionKind::Function, "add",
            false, FunctionVisibility::Public,
            FunctionStateMutability::NonPayable, false,
            d_params, d_ret_params, vec![], None,
            Some(d_body), None, None,
        );

        // D.demo(uint256 input) external returns (uint256) { return add(input); }
        let demo_x_decl = f.make_variable_declaration(
            "input", contract_d, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Default, None, None, None,
        );
        let demo_params = f.make_parameter_list(vec![demo_x_decl]);
        let demo_ret_decl = f.make_variable_declaration(
            "", contract_d, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Default, None, None, None,
        );
        let demo_ret_params = f.make_parameter_list(vec![demo_ret_decl]);
        let demo_input_ident = f.make_identifier("input", demo_x_decl, "uint256", None);
        // add(input) — references D.add (resolved by solc as the most-derived add)
        let add_ident = f.make_identifier("add", d_add, "function (uint256) returns (uint256)", None);
        let demo_call = f.make_function_call(add_ident, vec![demo_input_ident], FunctionCallKind::FunctionCall);
        let demo_ret = f.make_return(demo_ret_params, Some(demo_call));
        let demo_body = f.make_block(vec![demo_ret]);
        let demo_func = f.make_function_definition(
            contract_d, FunctionKind::Function, "demo",
            false, FunctionVisibility::External,
            FunctionStateMutability::NonPayable, false,
            demo_params, demo_ret_params, vec![], None,
            Some(demo_body), None, None,
        );

        // Wire up children
        if let Some(ASTNode::SourceUnit(su_node)) = ctx.get_mut(su) {
            su_node.children = vec![contract_a, contract_b, contract_c, contract_d];
        }
        if let Some(ASTNode::ContractDefinition(cd)) = ctx.get_mut(contract_a) {
            cd.children = vec![a_add];
        }
        if let Some(ASTNode::ContractDefinition(cd)) = ctx.get_mut(contract_b) {
            cd.children = vec![b_add];
        }
        if let Some(ASTNode::ContractDefinition(cd)) = ctx.get_mut(contract_c) {
            cd.children = vec![c_add];
        }
        if let Some(ASTNode::ContractDefinition(cd)) = ctx.get_mut(contract_d) {
            cd.children = vec![d_add, demo_func];
        }
        ctx.accept_children();

        let cfgs = build_all_cfgs(&ctx);

        // Each function is straight-line (no branching), so 1 intra-procedural path each.
        // D.add: 1 path with 1 InternalCall (super.add → C.add)
        let d_add_analysis = analyze_function(d_add, &ctx, &cfgs,
            &AnalysisConfig { inline_calls: false, ..Default::default() }).unwrap();
        assert_eq!(d_add_analysis.intra_paths, 1, "D.add is straight-line, 1 intra path");

        // With inlining, D.add → C.add → B.add → A.add (3 levels, all 1 path each)
        let d_add_inlined = analyze_function(d_add, &ctx, &cfgs, &AnalysisConfig::default()).unwrap();
        assert_eq!(d_add_inlined.inter_paths, 1,
            "D.add with full inlining: 1×1×1 = 1 path through the chain, got {}",
            d_add_inlined.inter_paths);
        // All 3 callees are named "add" so they deduplicate to 1 entry in inlined_callees
        // Verify via inlined_calls on the path instead (3 InlinedCallInfo entries)
        assert_eq!(d_add_inlined.paths[0].inlined_calls.len(), 3,
            "D.add should have 3 inlined calls (C.add, B.add, A.add), got {:?}",
            d_add_inlined.paths[0].inlined_calls.iter()
                .map(|ic| (ic.callee_function_id, &ic.callee_name))
                .collect::<Vec<_>>());

        // D.demo: calls D.add → 4-level chain
        let demo_analysis = analyze_function(demo_func, &ctx, &cfgs, &AnalysisConfig::default()).unwrap();
        assert_eq!(demo_analysis.intra_paths, 1, "demo is straight-line");
        assert_eq!(demo_analysis.inter_paths, 1,
            "demo after full inlining: 1 path through D.add→C.add→B.add→A.add, got {}",
            demo_analysis.inter_paths);
        // demo inlines D.add, then recursively C.add, B.add, A.add = 4 levels total
        assert_eq!(demo_analysis.paths[0].inlined_calls.len(), 4,
            "demo should have 4 inlined calls (D.add, C.add, B.add, A.add), got {:?}",
            demo_analysis.paths[0].inlined_calls.iter()
                .map(|ic| (ic.callee_function_id, &ic.callee_name))
                .collect::<Vec<_>>());
        assert_eq!(demo_analysis.return_paths, 1, "1 return path");
        assert_eq!(demo_analysis.revert_paths, 0, "0 revert paths (no requires)");
    }

    /// Load a solc combined-json AST and run analysis, returning results keyed by function name.
    fn load_and_analyze(json_path: &str) -> HashMap<String, FunctionAnalysis> {
        let json_str = std::fs::read_to_string(json_path)
            .unwrap_or_else(|e| panic!("Failed to read {}: {}", json_path, e));
        let json: serde_json::Value = serde_json::from_str(&json_str).expect("Invalid JSON");
        let (ctx, _) = crate::ASTReader::read(&json, None).expect("Failed to read AST");
        let config = AnalysisConfig::default();
        let results = analyze_all(&ctx, &config, None, None);
        let mut map = HashMap::new();
        for r in results {
            let key = if let Some(ref c) = r.contract_name {
                format!("{}.{}", c, r.function_name)
            } else {
                r.function_name.clone()
            };
            map.insert(key, r);
        }
        map
    }

    #[test]
    fn test_early_return_patterns() {
        let results = load_and_analyze("test_data/EarlyReturnPatterns.json");

        // Helper to get a result and print debug on failure
        let get = |name: &str| -> &FunctionAnalysis {
            results.get(name).unwrap_or_else(|| {
                panic!("Function {} not found. Available: {:?}",
                    name, results.keys().collect::<Vec<_>>());
            })
        };

        // _er1: if (x==0) return 100; return x+10;
        // 2 paths: early return, trailing return
        let er1 = get("EarlyReturnPatterns._er1");
        assert_eq!(er1.intra_paths, 2, "_er1 intra: {}", er1.intra_paths);
        assert_eq!(er1.return_paths, 2, "_er1 returns: {}", er1.return_paths);
        assert_eq!(er1.revert_paths, 0, "_er1 reverts: {}", er1.revert_paths);

        // _er2: if (x<10) return x*2; else x+=5; return x+100;
        // 2 paths: early return, fall-through
        let er2 = get("EarlyReturnPatterns._er2");
        assert_eq!(er2.intra_paths, 2, "_er2 intra: {}", er2.intra_paths);
        assert_eq!(er2.return_paths, 2, "_er2 returns: {}", er2.return_paths);

        // _er3: if (x%2==0) x=x/2; else return x*3+1; return x+7;
        // 2 paths: fall-through, early return from else
        let er3 = get("EarlyReturnPatterns._er3");
        assert_eq!(er3.intra_paths, 2, "_er3 intra: {}", er3.intra_paths);
        assert_eq!(er3.return_paths, 2, "_er3 returns: {}", er3.return_paths);

        // _er4: if (x==1) return 11; else return x+20;
        // 2 paths: both branches return
        let er4 = get("EarlyReturnPatterns._er4");
        assert_eq!(er4.intra_paths, 2, "_er4 intra: {}", er4.intra_paths);
        assert_eq!(er4.return_paths, 2, "_er4 returns: {}", er4.return_paths);

        // _er5: if/else-if/else-if ladder: 2 early returns + 2 fall-through paths = 4
        let er5 = get("EarlyReturnPatterns._er5");
        assert_eq!(er5.intra_paths, 4, "_er5 intra: {}", er5.intra_paths);
        assert_eq!(er5.return_paths, 4, "_er5 returns: {}", er5.return_paths);

        // _er6: 2 early explicit returns + 1 implicit return = 3
        let er6 = get("EarlyReturnPatterns._er6");
        assert_eq!(er6.intra_paths, 3, "_er6 intra: {}", er6.intra_paths);
        assert_eq!(er6.return_paths, 3, "_er6 returns: {}", er6.return_paths);

        // _er7: 2 early returns + 1 implicit return = 3
        let er7 = get("EarlyReturnPatterns._er7");
        assert_eq!(er7.intra_paths, 3, "_er7 intra: {}", er7.intra_paths);
        assert_eq!(er7.return_paths, 3, "_er7 returns: {}", er7.return_paths);

        // _er8: 2 early returns + 1 trailing = 3
        let er8 = get("EarlyReturnPatterns._er8");
        assert_eq!(er8.intra_paths, 3, "_er8 intra: {}", er8.intra_paths);
        assert_eq!(er8.return_paths, 3, "_er8 returns: {}", er8.return_paths);

        // _er9: nested ifs → 4 paths
        let er9 = get("EarlyReturnPatterns._er9");
        assert_eq!(er9.intra_paths, 4, "_er9 intra: {}", er9.intra_paths);
        assert_eq!(er9.return_paths, 4, "_er9 returns: {}", er9.return_paths);

        // _er10: loop with early return, loop_bound=2
        // Paths: (exit loop immediately), (1 iter + early return), (1 iter + exit)
        // = 3 intra paths
        let er10 = get("EarlyReturnPatterns._er10");
        assert_eq!(er10.intra_paths, 3, "_er10 intra: {}", er10.intra_paths);

        // Now test inter-procedural: each call_erN wraps _erN, so
        // call_erN should have 1 intra path but inter paths = _erN's paths
        let call1 = get("EarlyReturnPatterns.call_er1");
        assert_eq!(call1.intra_paths, 1, "call_er1 intra");
        assert_eq!(call1.inter_paths, 2, "call_er1 inter: {}", call1.inter_paths);

        let call4 = get("EarlyReturnPatterns.call_er4");
        assert_eq!(call4.intra_paths, 1, "call_er4 intra");
        assert_eq!(call4.inter_paths, 2, "call_er4 inter: {}", call4.inter_paths);

        let call5 = get("EarlyReturnPatterns.call_er5");
        assert_eq!(call5.intra_paths, 1, "call_er5 intra");
        assert_eq!(call5.inter_paths, 4, "call_er5 inter: {}", call5.inter_paths);

        let call9 = get("EarlyReturnPatterns.call_er9");
        assert_eq!(call9.intra_paths, 1, "call_er9 intra");
        assert_eq!(call9.inter_paths, 4, "call_er9 inter: {}", call9.inter_paths);
    }

    #[test]
    fn test_combined_json_format() {
        // Verify that the combined-json format (solc --combined-json ast) parses correctly.
        // It uses uppercase "AST" key instead of lowercase "ast".
        let results = load_and_analyze("test_data/EarlyReturnPatterns_combined.json");
        assert!(!results.is_empty(), "combined-json should produce results, got none");

        // Spot check: same path counts as standard-json
        let er1 = results.get("EarlyReturnPatterns._er1")
            .expect("_er1 not found in combined-json results");
        assert_eq!(er1.intra_paths, 2, "_er1 intra from combined-json: {}", er1.intra_paths);

        let er5 = results.get("EarlyReturnPatterns._er5")
            .expect("_er5 not found in combined-json results");
        assert_eq!(er5.intra_paths, 4, "_er5 intra from combined-json: {}", er5.intra_paths);
    }

    #[test]
    fn test_build_info_format() {
        // Verify the Foundry build-info format (output.sources.{file}.ast) works.
        let json_path = "/Users/kn0t/Projects/recon-fuzzer/morpho/out/build-info/e1b30cd7f3602b43.json";
        if !std::path::Path::new(json_path).exists() {
            eprintln!("Skipping build-info test: {} not found", json_path);
            return;
        }
        let results = load_and_analyze(json_path);
        assert!(!results.is_empty(), "build-info should produce results");

        // Spot check: Morpho.borrow should exist
        assert!(results.contains_key("Morpho.borrow"),
            "Morpho.borrow not found in build-info results. Keys: {:?}",
            results.keys().filter(|k| k.starts_with("Morpho.")).collect::<Vec<_>>());
    }

    #[test]
    fn test_named_returns() {
        // Tests named returns with interface structs, early returns, and implicit returns.
        let results = load_and_analyze("test_data/ComplexNamedReturns.json");
        assert!(!results.is_empty(), "ComplexNamedReturns should produce results");

        let get = |name: &str| -> &FunctionAnalysis {
            results.get(name).unwrap_or_else(|| {
                panic!("Function {} not found. Available: {:?}",
                    name, results.keys().collect::<Vec<_>>());
            })
        };

        // createProfile: straight-line, all assignments to named return var `profile`
        // No branches → 1 path (implicit return)
        let cp = get("ComplexNamedReturns.createProfile");
        assert_eq!(cp.intra_paths, 1, "createProfile intra: {}", cp.intra_paths);
        assert_eq!(cp.inter_paths, 1, "createProfile inter: {}", cp.inter_paths);

        // validateProfile: 3 sequential if statements:
        //   if (id == 0) { ...; return result; }          // early return
        //   if (name.length == 0) { ...; return result; }  // early return
        //   if (scores.length == 0) { ...; }               // no return, falls through
        //   // implicit return
        // 4 intra paths: id==0, name empty, no scores, has scores
        let vp = get("ComplexNamedReturns.validateProfile");
        assert_eq!(vp.intra_paths, 4, "validateProfile intra: {}", vp.intra_paths);
        assert_eq!(vp.revert_paths, 0, "validateProfile reverts: {}", vp.revert_paths);

        // processAndValidate: straight-line, 1 intra path
        // Calls createProfile (1 path) and validateProfile (4 paths)
        // Inter = 1 × 1 × 4 = 4 paths after inlining
        let pv = get("ComplexNamedReturns.processAndValidate");
        assert_eq!(pv.intra_paths, 1, "processAndValidate intra: {}", pv.intra_paths);
        assert_eq!(pv.inter_paths, 4, "processAndValidate inter: {}", pv.inter_paths);
        assert_eq!(pv.revert_paths, 0);

        // buildProcessingResult: for loop + calls createProfile (1 path)
        // Loop with loop_bound=2: 2 intra paths (exit, 1 iter+exit)
        // After inlining createProfile (1 path): inter = 2 × 1 = 2
        let bpr = get("ComplexNamedReturns.buildProcessingResult");
        assert_eq!(bpr.intra_paths, 2, "buildProcessingResult intra: {}", bpr.intra_paths);
        assert_eq!(bpr.inter_paths, 2, "buildProcessingResult inter: {}", bpr.inter_paths);

        // processUser: 2 sequential if statements (no else) = 4 intra paths
        // Calls buildProcessingResult (2 paths after inlining) and
        // processAndValidate (4 paths after inlining)
        // Inter = 4 × 2 × 4 = 32 (or whatever cross-product the inliner produces)
        let pu = get("ComplexNamedReturns.processUser");
        assert_eq!(pu.intra_paths, 4, "processUser intra: {}", pu.intra_paths);
        assert!(pu.inter_paths >= 4, "processUser inter should expand: {}", pu.inter_paths);
        assert_eq!(pu.revert_paths, 0, "processUser reverts: {}", pu.revert_paths);

        // getValidationRule: 2 if statements with early `return rule;` + implicit return
        //   if (keccak == "id")    → early return (1)
        //   if (keccak == "score") → early return (2)
        //   // fall-through: implicit return (3)
        let gvr = get("ComplexNamedReturns.getValidationRule");
        assert_eq!(gvr.intra_paths, 3, "getValidationRule intra: {}", gvr.intra_paths);
        assert_eq!(gvr.revert_paths, 0, "getValidationRule reverts: {}", gvr.revert_paths);
    }

    #[test]
    fn test_nested_calls() {
        // Tests deeply nested internal function calls in arguments.
        // Key: `divide` has require(b != 0) → 2 paths (revert + return).
        // All other basic functions (add, multiply, increment, double) are 1 path.
        let results = load_and_analyze("test_data/ComplexNestedCalls.json");
        assert!(!results.is_empty(), "ComplexNestedCalls should produce results");

        let get = |name: &str| -> &FunctionAnalysis {
            results.get(name).unwrap_or_else(|| {
                panic!("Function {} not found. Available: {:?}",
                    name, results.keys().collect::<Vec<_>>());
            })
        };

        // Basic functions: all straight-line except divide (which has require)
        let add_fn = get("ComplexNestedCalls.add");
        assert_eq!(add_fn.intra_paths, 1, "add: {}", add_fn.intra_paths);

        let mul_fn = get("ComplexNestedCalls.multiply");
        assert_eq!(mul_fn.intra_paths, 1, "multiply: {}", mul_fn.intra_paths);

        let div_fn = get("ComplexNestedCalls.divide");
        assert_eq!(div_fn.intra_paths, 2, "divide (require + return): {}", div_fn.intra_paths);
        assert_eq!(div_fn.return_paths, 1);
        assert_eq!(div_fn.revert_paths, 1);

        let inc_fn = get("ComplexNestedCalls.increment");
        assert_eq!(inc_fn.intra_paths, 1, "increment: {}", inc_fn.intra_paths);

        let dbl_fn = get("ComplexNestedCalls.double");
        assert_eq!(dbl_fn.intra_paths, 1, "double: {}", dbl_fn.intra_paths);

        // deepNesting: add(multiply(double(val), increment(val)), divide(add(val,5), 2))
        // 1 intra path. divide creates 2 inter paths (revert + return).
        let dn = get("ComplexNestedCalls.deepNesting");
        assert_eq!(dn.intra_paths, 1, "deepNesting intra: {}", dn.intra_paths);
        // divide(add(val,5), 2): divisor is literal 2, so require(2 != 0) is always true.
        // Feasibility checker correctly prunes the revert path → 1 infeasible.
        assert_eq!(dn.inter_paths, 2,
            "deepNesting inter (divide produces 2 paths): {}", dn.inter_paths);
        assert_eq!(dn.infeasible_paths, 1,
            "deepNesting infeasible (divide(_, 2) revert is provably impossible): {}", dn.infeasible_paths);
        assert_eq!(dn.return_paths, 1, "deepNesting returns: {}", dn.return_paths);
        assert_eq!(dn.revert_paths, 0, "deepNesting reverts (pruned by feasibility): {}", dn.revert_paths);

        // multipleNestedInSameArg: divide(multiply(b,2), add(a,1))
        // Divisor is add(a,1) — unknown → can't prune revert
        let mn = get("ComplexNestedCalls.multipleNestedInSameArg");
        assert_eq!(mn.intra_paths, 1, "multipleNested intra: {}", mn.intra_paths);
        assert_eq!(mn.inter_paths, 2,
            "multipleNested inter (one divide): {}", mn.inter_paths);
        assert_eq!(mn.revert_paths, 1, "multipleNested reverts (unknown divisor): {}", mn.revert_paths);

        // conditionalNesting: 2 intra (if/else)
        // True branch: divide(add(x,double(x)), increment(x)) — divisor unknown → 2 paths
        // False branch: no divide → 1 path
        // Total: 2 + 1 = 3
        let cn = get("ComplexNestedCalls.conditionalNesting");
        assert_eq!(cn.intra_paths, 2, "conditionalNesting intra: {}", cn.intra_paths);
        assert_eq!(cn.inter_paths, 3,
            "conditionalNesting inter (divide in true branch): {}", cn.inter_paths);

        // assignmentNesting: 1 intra, no divide calls → 1 inter
        let an = get("ComplexNestedCalls.assignmentNesting");
        assert_eq!(an.intra_paths, 1, "assignmentNesting intra: {}", an.intra_paths);
        assert_eq!(an.inter_paths, 1, "assignmentNesting inter (no divides): {}", an.inter_paths);

        // loopNesting: 2 intra (loop_bound=2), no divide → 2 inter
        let ln = get("ComplexNestedCalls.loopNesting");
        assert_eq!(ln.intra_paths, 2, "loopNesting intra: {}", ln.intra_paths);
        assert_eq!(ln.inter_paths, 2, "loopNesting inter (no divides): {}", ln.inter_paths);

        // arrayAccessNesting: divide(4, 2) — divisor is literal 2 → revert pruned
        let aan = get("ComplexNestedCalls.arrayAccessNesting");
        assert_eq!(aan.intra_paths, 1, "arrayAccessNesting intra: {}", aan.intra_paths);
        assert_eq!(aan.inter_paths, 2,
            "arrayAccessNesting inter (divide in index): {}", aan.inter_paths);
        assert_eq!(aan.infeasible_paths, 1,
            "arrayAccessNesting infeasible (divide(4,2) revert pruned): {}", aan.infeasible_paths);

        // earlyReturnNesting: 2 intra (if x > 10 / else).
        // True branch: no divide → 1 path.
        // False branch: divide(add(x,increment(x)), double(1))
        //   double(1) = 2, so divisor is known → revert pruned
        let ern = get("ComplexNestedCalls.earlyReturnNesting");
        assert_eq!(ern.intra_paths, 2, "earlyReturnNesting intra: {}", ern.intra_paths);
        assert_eq!(ern.inter_paths, 3,
            "earlyReturnNesting inter (divide in else): {}", ern.inter_paths);

        // complexExpression: 1 intra, has 2 divide calls (sequential after inlining)
        // divide1(multiply(o,2)+111, add(m,n)) — unknown divisor → revert possible
        // divide2(add(n,o), increment(m)) — unknown divisor → revert possible
        // But: if divide1 reverts, divide2 is never reached.
        // Paths: divide1 reverts (1), divide1 passes + divide2 reverts (2),
        //        divide1 passes + divide2 passes (3) = 3 inter paths
        let ce = get("ComplexNestedCalls.complexExpression");
        assert_eq!(ce.intra_paths, 1, "complexExpression intra: {}", ce.intra_paths);
        assert_eq!(ce.inter_paths, 3,
            "complexExpression inter (2 sequential divides → 3): {}", ce.inter_paths);
        assert_eq!(ce.revert_paths, 2, "complexExpression reverts: {}", ce.revert_paths);
        assert_eq!(ce.return_paths, 1, "complexExpression returns: {}", ce.return_paths);
    }

    #[test]
    fn test_path_statements_rendering() {
        // Verifies that path statement rendering produces meaningful Solidity-like
        // output with resolved variable names, proper require() for branches,
        // and correct argument propagation through inlined calls.
        let json_str = std::fs::read_to_string("test_data/ComplexNestedCalls.json")
            .expect("Failed to read ComplexNestedCalls.json");
        let json: serde_json::Value = serde_json::from_str(&json_str).expect("Invalid JSON");
        let (ctx, _) = crate::ASTReader::read(&json, None).expect("Failed to read AST");
        let config = AnalysisConfig::default();
        let results = analyze_all(&ctx, &config, None, None);

        // Find deepNesting function
        let dn = results.iter()
            .find(|r| r.function_name == "deepNesting")
            .expect("deepNesting not found");

        let output = crate::output::format_path_statements(dn, &ctx);
        println!("{}", output);

        // Should have 2 paths (1 infeasible revert from divide, 1 feasible return)
        assert!(output.contains("Path #1"), "should have path 1");
        assert!(output.contains("Path #2"), "should have path 2");
        assert!(output.contains("RETURN"), "should have a return path");
        assert!(output.contains("INFEASIBLE"), "should have an infeasible path");

        // The require() from divide's `require(b != 0)` should appear in both paths
        assert!(output.contains("require("), "should have require statements from inlined divide");

        // Find the divide function to verify its path rendering directly
        let div = results.iter()
            .find(|r| r.function_name == "divide")
            .expect("divide not found");
        let div_output = crate::output::format_path_statements(div, &ctx);
        println!("--- divide ---\n{}", div_output);
        // divide has 2 paths: revert (require fails) and return (require passes)
        assert!(div_output.contains("REVERT"), "divide should have revert path");
        assert!(div_output.contains("RETURN"), "divide should have return path");
        assert!(div_output.contains("require("), "divide should show require condition");

        // Find add function — single path, no require
        let add_fn = results.iter()
            .find(|r| r.function_name == "add")
            .expect("add not found");
        let add_output = crate::output::format_path_statements(add_fn, &ctx);
        println!("--- add ---\n{}", add_output);
        assert!(add_output.contains("RETURN"), "add should have return path");
        assert_eq!(add_fn.paths.len(), 1, "add should have exactly 1 path");

        // Render all paths for multipleNestedInSameArg to verify complex nesting
        let mn = results.iter()
            .find(|r| r.function_name == "multipleNestedInSameArg")
            .expect("multipleNestedInSameArg not found");
        let mn_output = crate::output::format_path_statements(mn, &ctx);
        println!("--- multipleNestedInSameArg ---\n{}", mn_output);
        // Should show inlined callees
        assert!(mn_output.contains("inlined:"), "should show inlined callee info");

        // Verify complexExpression shows 3 paths with sequential divide handling
        let ce = results.iter()
            .find(|r| r.function_name == "complexExpression")
            .expect("complexExpression not found");
        let ce_output = crate::output::format_path_statements(ce, &ctx);
        println!("--- complexExpression ---\n{}", ce_output);
        assert!(ce_output.contains("Path #1"), "complexExpr path 1");
        assert!(ce_output.contains("Path #2"), "complexExpr path 2");
        assert!(ce_output.contains("Path #3"), "complexExpr path 3");
    }

    #[test]
    fn test_inherited_functions() {
        // Tests that analyze_all with contract_filter includes inherited functions
        // from base contracts, uses the most-derived version of overridden functions,
        // and excludes private base functions.
        let results = load_and_analyze("test_data/InheritedFunctions.json");

        // Verify all 3 contracts have their direct functions
        assert!(results.contains_key("Base.setValue"), "Base.setValue should exist");
        assert!(results.contains_key("Base.getValue"), "Base.getValue should exist");
        assert!(results.contains_key("Base._internalHelper"), "Base._internalHelper should exist");
        assert!(results.contains_key("Base._privateHelper"), "Base._privateHelper should exist");
        assert!(results.contains_key("Middle.setExtra"), "Middle.setExtra should exist");
        assert!(results.contains_key("Middle.setValue"), "Middle.setValue (override) should exist");
        assert!(results.contains_key("Derived.setBonus"), "Derived.setBonus should exist");
        assert!(results.contains_key("Derived.doubleBonus"), "Derived.doubleBonus should exist");

        // Now test with contract filter — Derived should include inherited functions
        let json_str = std::fs::read_to_string("test_data/InheritedFunctions.json")
            .expect("Failed to read");
        let json: serde_json::Value = serde_json::from_str(&json_str).expect("Invalid JSON");
        let (ctx, _) = crate::ASTReader::read(&json, None).expect("Failed to read AST");
        let config = AnalysisConfig::default();

        let derived_results = analyze_all(&ctx, &config, Some("Derived"), None);
        let derived_names: Vec<&str> = derived_results.iter()
            .map(|r| r.function_name.as_str())
            .collect();

        println!("Derived contract functions: {:?}", derived_names);

        // Derived should include:
        // - setBonus (own)
        // - doubleBonus (own)
        // - setValue (inherited from Middle, overriding Base)
        // - getValue (inherited from Base)
        // - setExtra (inherited from Middle)
        // - _internalHelper (inherited from Base — internal is visible)
        // Should NOT include:
        // - _privateHelper (private in Base — not inherited)
        // - Base.setValue (overridden by Middle.setValue)

        assert!(derived_names.contains(&"setBonus"), "Derived should have setBonus");
        assert!(derived_names.contains(&"doubleBonus"), "Derived should have doubleBonus");
        assert!(derived_names.contains(&"setExtra"), "Derived should have inherited setExtra");
        assert!(derived_names.contains(&"getValue"), "Derived should have inherited getValue");
        assert!(derived_names.contains(&"_internalHelper"), "Derived should have inherited _internalHelper");
        assert!(derived_names.contains(&"setValue"),
            "Derived should have setValue (Middle's override)");

        // Private function should NOT be inherited
        assert!(!derived_names.contains(&"_privateHelper"),
            "Derived should NOT have _privateHelper (private in Base)");

        // setValue should be Middle's version (has "Too large" require), not Base's version
        let set_value = derived_results.iter()
            .find(|r| r.function_name == "setValue")
            .expect("setValue not found");
        // Middle.setValue has require(_val < 1000) → 2 paths (revert + return)
        assert_eq!(set_value.intra_paths, 2,
            "setValue should be Middle's override (2 paths from require): {}", set_value.intra_paths);

        // Verify the contract_name is set to the defining contract
        // (Middle for setValue, Base for getValue)
        let get_value = derived_results.iter()
            .find(|r| r.function_name == "getValue")
            .expect("getValue not found");
        assert_eq!(get_value.contract_name.as_deref(), Some("Base"),
            "getValue's contract_name should be Base (where it's defined)");

        // Middle contract should include Base's functions but not Derived's
        let middle_results = analyze_all(&ctx, &config, Some("Middle"), None);
        let middle_names: Vec<&str> = middle_results.iter()
            .map(|r| r.function_name.as_str())
            .collect();
        println!("Middle contract functions: {:?}", middle_names);

        assert!(middle_names.contains(&"setExtra"), "Middle should have setExtra");
        assert!(middle_names.contains(&"setValue"), "Middle should have setValue (own override)");
        assert!(middle_names.contains(&"getValue"), "Middle should have inherited getValue");
        assert!(middle_names.contains(&"_internalHelper"), "Middle should have inherited _internalHelper");
        assert!(!middle_names.contains(&"_privateHelper"), "Middle should NOT have _privateHelper");
        assert!(!middle_names.contains(&"setBonus"), "Middle should NOT have Derived's setBonus");
        assert!(!middle_names.contains(&"doubleBonus"), "Middle should NOT have Derived's doubleBonus");
    }

    #[test]
    fn test_nested_modifiers_with_inlining() {
        // Tests that when a function with modifiers calls another function with modifiers,
        // the inlining correctly handles the modifier bodies on both sides.
        //
        // Contract: NestedModifier
        //   auth modifier: require(msg.sender != address(0))
        //   validate(amount) modifier: require(amount > 0); _; emit ValueUpdated(value);
        //   updateValue(newValue) auth: { setValue(newValue); value += 10; }
        //   setValue(amount) validate(amount): { value = amount; emit ValueUpdated(amount); }
        let results = load_and_analyze("test_data/NestedModifier.json");

        let get = |name: &str| -> &FunctionAnalysis {
            results.get(name).unwrap_or_else(|| {
                panic!("Function {} not found. Available: {:?}",
                    name, results.keys().collect::<Vec<_>>());
            })
        };

        // setValue: validate modifier → 2 intra paths (revert + return)
        let sv = get("NestedModifier.setValue");
        assert_eq!(sv.intra_paths, 2,
            "setValue should have 2 intra paths (validate require): {}", sv.intra_paths);
        assert_eq!(sv.return_paths, 1, "setValue returns: {}", sv.return_paths);
        assert_eq!(sv.revert_paths, 1, "setValue reverts: {}", sv.revert_paths);

        // updateValue: auth modifier → 2 intra paths (revert + return)
        let uv = get("NestedModifier.updateValue");
        assert_eq!(uv.intra_paths, 2,
            "updateValue should have 2 intra paths (auth require): {}", uv.intra_paths);

        // After inlining setValue (which has validate modifier):
        // Path 1: auth reverts → REVERT
        // Path 2: auth passes → setValue's validate reverts → REVERT
        // Path 3: auth passes → setValue's validate passes → body → RETURN
        // Total: 3 inter paths
        assert_eq!(uv.inter_paths, 3,
            "updateValue inter (auth × setValue w/ validate): {}", uv.inter_paths);
        assert_eq!(uv.revert_paths, 2, "updateValue reverts: {}", uv.revert_paths);
        assert_eq!(uv.return_paths, 1, "updateValue returns: {}", uv.return_paths);

        // Verify inlined callee info
        assert!(!uv.inlined_callees.is_empty(), "updateValue should have inlined callees");
        let has_set_value = uv.inlined_callees.iter().any(|(name, _)| name == "setValue");
        assert!(has_set_value, "updateValue should inline setValue");

        // Now verify the path statements show the correct structure
        let json_str = std::fs::read_to_string("test_data/NestedModifier.json")
            .expect("Failed to read");
        let json: serde_json::Value = serde_json::from_str(&json_str).expect("Invalid JSON");
        let (ctx, _) = crate::ASTReader::read(&json, None).expect("Failed to read AST");
        let config = AnalysisConfig::default();
        let all = analyze_all(&ctx, &config, None, None);

        let uv_analysis = all.iter()
            .find(|r| r.function_name == "updateValue")
            .expect("updateValue not found");
        let output = crate::output::format_path_statements(uv_analysis, &ctx);
        println!("{}", output);

        // The return path should contain:
        // 1. auth's require (msg.sender != address(0))
        // 2. validate's require (_amount > 0) from inlined setValue
        // 3. The body statements
        let return_path = uv_analysis.paths.iter()
            .find(|p| p.feasible && p.exit == PathExit::Return)
            .expect("should have a feasible return path");
        let stmts = crate::output::render_path_statements(return_path, &ctx);
        let stmts_joined = stmts.join("\n");
        println!("Return path statements:\n{}", stmts_joined);

        // Should have at least 2 require() statements (auth + validate)
        let require_count = stmts.iter().filter(|s| s.starts_with("require(")).count();
        assert!(require_count >= 2,
            "Return path should have at least 2 require() (auth + validate), got {}", require_count);
    }

    #[test]
    fn test_modifier_arg_binding() {
        // Tests that modifier arguments are properly bound to modifier parameters.
        // Uses distinct names to make binding visible in path statements.
        let json_str = std::fs::read_to_string("test_data/ModifierArgBinding.json")
            .expect("Failed to read");
        let json: serde_json::Value = serde_json::from_str(&json_str).expect("Invalid JSON");
        let (ctx, _) = crate::ASTReader::read(&json, None).expect("Failed to read AST");
        let config = AnalysisConfig::default();
        let results = analyze_all(&ctx, &config, None, None);

        // setInRange: rangeCheck(lo, hi) modifier
        // Modifier params: minVal, maxVal
        // Expected binding: minVal = lo, maxVal = hi
        let sir = results.iter()
            .find(|r| r.function_name == "setInRange")
            .expect("setInRange not found");
        assert_eq!(sir.intra_paths, 2, "setInRange: require in rangeCheck → 2 paths");
        let sir_output = crate::output::format_path_statements(sir, &ctx);
        println!("--- setInRange ---\n{}", sir_output);
        // Should show: minVal = lo, maxVal = hi
        assert!(sir_output.contains("minVal = lo"), "should bind minVal = lo, got:\n{}", sir_output);
        assert!(sir_output.contains("maxVal = hi"), "should bind maxVal = hi, got:\n{}", sir_output);

        // setChecked: notZero(x) + rangeCheck(lo, hi)
        // Expected: val = x (notZero), then minVal = lo, maxVal = hi (rangeCheck)
        let sc = results.iter()
            .find(|r| r.function_name == "setChecked")
            .expect("setChecked not found");
        // notZero: 2 paths (revert + pass), rangeCheck: 2 paths each
        // Total: revert(notZero) + pass(notZero)×revert(rangeCheck) + pass×pass = 3
        assert_eq!(sc.intra_paths, 3,
            "setChecked: notZero + rangeCheck → 3 paths: {}", sc.intra_paths);
        let sc_output = crate::output::format_path_statements(sc, &ctx);
        println!("--- setChecked ---\n{}", sc_output);
        assert!(sc_output.contains("val = x"), "should bind val = x, got:\n{}", sc_output);
        assert!(sc_output.contains("minVal = lo"), "should bind minVal = lo, got:\n{}", sc_output);
        assert!(sc_output.contains("maxVal = hi"), "should bind maxVal = hi, got:\n{}", sc_output);

        // setWithExprArg: notZero(x + 1)
        // Expected: val = (x + 1)
        let sea = results.iter()
            .find(|r| r.function_name == "setWithExprArg")
            .expect("setWithExprArg not found");
        assert_eq!(sea.intra_paths, 2, "setWithExprArg: notZero → 2 paths");
        let sea_output = crate::output::format_path_statements(sea, &ctx);
        println!("--- setWithExprArg ---\n{}", sea_output);
        // Should show: val = (x + 1)
        assert!(sea_output.contains("val = (x + 1)"),
            "should bind val = (x + 1), got:\n{}", sea_output);
    }

    #[test]
    fn test_enumerable_set_library() {
        // Tests library functions with `using ... for` syntax, private→internal
        // call chains, storage pointer patterns, and multi-level inlining.
        //
        // EnumerableSet library:
        //   add(AddressSet, address) → _add(Set, bytes32) → _contains(Set, bytes32)
        //   remove(AddressSet, address) → _remove(Set, bytes32) (has nested if/else)
        //   contains(AddressSet, address) → _contains(Set, bytes32)
        //
        // NestedEnumerableSet contract:
        //   enumerableSetOperations calls .add(), .contains(), .remove() via `using`
        let json_str = std::fs::read_to_string("test_data/NestedEnumerableSet.json")
            .expect("Failed to read");
        let json: serde_json::Value = serde_json::from_str(&json_str).expect("Invalid JSON");
        let (ctx, _) = crate::ASTReader::read(&json, None).expect("Failed to read AST");
        let config = AnalysisConfig::default();
        let results = analyze_all(&ctx, &config, None, None);

        // Print all available function names for debugging
        let all_names: Vec<String> = results.iter()
            .map(|r| {
                if let Some(ref c) = r.contract_name {
                    format!("{}.{}", c, r.function_name)
                } else {
                    r.function_name.clone()
                }
            })
            .collect();
        println!("All functions: {:?}", all_names);

        // Library private functions
        // _contains: 1 path (single return expression)
        let contains_private = results.iter()
            .find(|r| r.function_name == "_contains")
            .expect("_contains not found");
        assert_eq!(contains_private.intra_paths, 1, "_contains: single expression → 1 path");

        // _add: if/else with _contains call → 2 intra paths
        let add_private = results.iter()
            .find(|r| r.function_name == "_add")
            .expect("_add not found");
        assert_eq!(add_private.intra_paths, 2, "_add: if/else → 2 intra paths");
        // After inlining _contains: still 2 (it's just a boolean, no branching)
        println!("_add: intra={} inter={} inlined={:?}",
            add_private.intra_paths, add_private.inter_paths, add_private.inlined_callees);

        // _remove: if(position != 0) + if(valueIndex != lastIndex) → multiple paths
        let remove_private = results.iter()
            .find(|r| r.function_name == "_remove")
            .expect("_remove not found");
        println!("_remove: intra={} inter={}", remove_private.intra_paths, remove_private.inter_paths);
        // if position != 0: true has nested if(valueIndex != lastIndex), false returns false
        // true+inner_true: 1 path, true+inner_false: 1 path, false: 1 path → 3 intra
        assert_eq!(remove_private.intra_paths, 3, "_remove: nested if/else → 3 intra paths");

        // Library internal functions (wrappers)
        // add(AddressSet, address) calls _add(set._inner, bytes32(...))
        let add_internal = results.iter()
            .find(|r| r.function_name == "add" && r.contract_name.as_deref() == Some("EnumerableSet"))
            .expect("EnumerableSet.add not found");
        println!("EnumerableSet.add: intra={} inter={} inlined={:?}",
            add_internal.intra_paths, add_internal.inter_paths, add_internal.inlined_callees);

        // contains(AddressSet, address) calls _contains
        let contains_internal = results.iter()
            .find(|r| r.function_name == "contains" && r.contract_name.as_deref() == Some("EnumerableSet"))
            .expect("EnumerableSet.contains not found");
        println!("EnumerableSet.contains: intra={} inter={} inlined={:?}",
            contains_internal.intra_paths, contains_internal.inter_paths, contains_internal.inlined_callees);

        // The main entry function
        let main_fn = results.iter()
            .find(|r| r.function_name == "enumerableSetOperations")
            .expect("enumerableSetOperations not found");
        println!("\nenumerableSetOperations: intra={} inter={} feasible={} infeasible={}",
            main_fn.intra_paths, main_fn.inter_paths,
            main_fn.feasible_paths, main_fn.infeasible_paths);
        println!("  return={} revert={}", main_fn.return_paths, main_fn.revert_paths);
        println!("  inlined callees: {:?}", main_fn.inlined_callees);

        // Print full path statements for the main function
        let main_output = crate::output::format_path_statements(main_fn, &ctx);
        println!("\n{}", main_output);

        // The main function should have at least 1 path
        assert!(main_fn.inter_paths >= 1, "should have at least 1 inter path");
    }

    #[test]
    fn test_simple_access_control() {
        // Tests deep inlining chain:
        // upgradeToAndCall → _authorizeUpgrade (onlyRole modifier)
        //   → _checkRole(role) → _checkRole(role, _msgSender())
        //     → hasRole(role, account) → _getAccessControlStorage()
        //     → _msgSender() → msg.sender
        //
        // Also tests: modifier arg binding (onlyRole(DEFAULT_ADMIN_ROLE)),
        // function overloading (_checkRole has 1-arg and 2-arg versions),
        // and custom error revert.
        let json_str = std::fs::read_to_string("test_data/SimpleAccessControl.json")
            .expect("Failed to read");
        let json: serde_json::Value = serde_json::from_str(&json_str).expect("Invalid JSON");
        let (ctx, _) = crate::ASTReader::read(&json, None).expect("Failed to read AST");
        let config = AnalysisConfig::default();
        let results = analyze_all(&ctx, &config, None, None);

        let all_names: Vec<String> = results.iter()
            .map(|r| format!("{}.{}", r.contract_name.as_deref().unwrap_or("?"), r.function_name))
            .collect();
        println!("All functions: {:?}", all_names);

        // Print each function's path info
        for r in &results {
            println!("{}.{}: intra={} inter={} return={} revert={} inlined={:?}",
                r.contract_name.as_deref().unwrap_or("?"), r.function_name,
                r.intra_paths, r.inter_paths, r.return_paths, r.revert_paths,
                r.inlined_callees);
        }

        // _msgSender: 1 path (just returns msg.sender)
        let msg_sender = results.iter()
            .find(|r| r.function_name == "_msgSender")
            .expect("_msgSender not found");
        assert_eq!(msg_sender.intra_paths, 1);

        // _getAccessControlStorage: 1 path (assembly)
        let get_storage = results.iter()
            .find(|r| r.function_name == "_getAccessControlStorage")
            .expect("_getAccessControlStorage not found");
        assert_eq!(get_storage.intra_paths, 1);

        // hasRole: 1 intra path. Inlines _getAccessControlStorage (1 path) → still 1.
        let has_role = results.iter()
            .find(|r| r.function_name == "hasRole")
            .expect("hasRole not found");
        println!("\nhasRole: intra={} inter={}", has_role.intra_paths, has_role.inter_paths);
        assert_eq!(has_role.intra_paths, 1);

        // _checkRole(role, account): if(!hasRole) revert → 2 paths
        let check_role_2 = results.iter()
            .find(|r| r.function_name == "_checkRole" && r.intra_paths == 2)
            .expect("_checkRole(role, account) not found (2 intra paths)");
        println!("_checkRole(2-arg): intra={} inter={} inlined={:?}",
            check_role_2.intra_paths, check_role_2.inter_paths, check_role_2.inlined_callees);

        // _checkRole(role): calls _checkRole(role, _msgSender()) → inlines both
        let check_role_1 = results.iter()
            .find(|r| r.function_name == "_checkRole" && r.intra_paths == 1)
            .expect("_checkRole(role) not found (1 intra path)");
        println!("_checkRole(1-arg): intra={} inter={} inlined={:?}",
            check_role_1.intra_paths, check_role_1.inter_paths, check_role_1.inlined_callees);

        // _authorizeUpgrade: has onlyRole(DEFAULT_ADMIN_ROLE) modifier
        // Modifier calls _checkRole(role), which inlines the full chain
        let auth_upgrade = results.iter()
            .find(|r| r.function_name == "_authorizeUpgrade")
            .expect("_authorizeUpgrade not found");
        println!("\n_authorizeUpgrade: intra={} inter={} inlined={:?}",
            auth_upgrade.intra_paths, auth_upgrade.inter_paths, auth_upgrade.inlined_callees);

        // upgradeToAndCall: calls _authorizeUpgrade
        let upgrade = results.iter()
            .find(|r| r.function_name == "upgradeToAndCall")
            .expect("upgradeToAndCall not found");
        println!("upgradeToAndCall: intra={} inter={} return={} revert={}",
            upgrade.intra_paths, upgrade.inter_paths,
            upgrade.return_paths, upgrade.revert_paths);
        println!("  inlined: {:?}", upgrade.inlined_callees);

        // Print full path statements for upgradeToAndCall
        let upgrade_output = crate::output::format_path_statements(upgrade, &ctx);
        println!("\n{}", upgrade_output);

        // upgradeToAndCall should have 2 inter paths:
        // 1. authorized → RETURN (hasRole is true)
        // 2. unauthorized → REVERT (hasRole is false, custom error revert)
        assert_eq!(upgrade.inter_paths, 2,
            "upgradeToAndCall should have 2 inter paths (auth + unauth): {}",
            upgrade.inter_paths);
        assert_eq!(upgrade.return_paths, 1, "upgradeToAndCall returns: {}", upgrade.return_paths);
        assert_eq!(upgrade.revert_paths, 1, "upgradeToAndCall reverts: {}", upgrade.revert_paths);

        // Verify the return path has the full inlining chain visible
        let return_path = upgrade.paths.iter()
            .find(|p| p.feasible && p.exit == PathExit::Return)
            .expect("should have a return path");
        let stmts = crate::output::render_path_statements(return_path, &ctx);
        let stmts_joined = stmts.join("\n");
        println!("Return path:\n{}", stmts_joined);

        // Should contain the modifier arg binding (role = DEFAULT_ADMIN_ROLE)
        // and the hasRole check
        assert!(stmts.iter().any(|s| s.contains("require")),
            "return path should have require from _checkRole's if(!hasRole) branch");
    }

    #[test]
    fn test_struct_dependencies() {
        // Tests: interface struct types (nested CombinedData → BaseData, ExtendedData),
        // struct constructor calls with named arguments, keccak256 builtin,
        // external interface call, constructor.
        let json_str = std::fs::read_to_string("test_data/StructDependencies.json")
            .expect("Failed to read");
        let json: serde_json::Value = serde_json::from_str(&json_str).expect("Invalid JSON");
        let (ctx, _) = crate::ASTReader::read(&json, None).expect("Failed to read AST");
        let config = AnalysisConfig::default();
        let results = analyze_all(&ctx, &config, None, None);

        let all_names: Vec<String> = results.iter()
            .map(|r| format!("{}.{}", r.contract_name.as_deref().unwrap_or("?"), r.function_name))
            .collect();
        println!("All functions: {:?}", all_names);

        for r in &results {
            println!("{}.{}: intra={} inter={} return={} revert={}",
                r.contract_name.as_deref().unwrap_or("?"), r.function_name,
                r.intra_paths, r.inter_paths, r.return_paths, r.revert_paths);
        }

        // constructor: 1 path (just assigns dataInterface)
        let ctor = results.iter()
            .find(|r| r.function_name == "constructor")
            .expect("constructor not found");
        assert_eq!(ctor.intra_paths, 1, "constructor: {}", ctor.intra_paths);

        // process: 1 path (no branching — struct construction + external call)
        let process = results.iter()
            .find(|r| r.function_name == "process")
            .expect("process not found");
        println!("\nprocess: intra={} inter={}", process.intra_paths, process.inter_paths);

        // Print path statements
        let output = crate::output::format_path_statements(process, &ctx);
        println!("\n{}", output);

        // Should have 1 path (no internal calls with branching)
        // The struct constructors are StructConstructorCall kind, not inlined
        // The external call (dataInterface.processData) is not inlined
        assert_eq!(process.intra_paths, 1, "process should have 1 intra path");
        assert_eq!(process.inter_paths, 1, "process should have 1 inter path (no internal calls)");
        assert_eq!(process.return_paths, 1, "process should return");
        assert_eq!(process.revert_paths, 0, "process should not revert");
    }

    #[test]
    fn test_library_usage() {
        // Tests cross-library calls, interface enums, library errors/events/constants,
        // and the key observation: MathUtils.validate() calls Foo.foo() which always reverts.
        let json_str = std::fs::read_to_string("test_data/LibraryUsageTest.json")
            .expect("Failed to read");
        let json: serde_json::Value = serde_json::from_str(&json_str).expect("Invalid JSON");
        let (ctx, _) = crate::ASTReader::read(&json, None).expect("Failed to read AST");
        let config = AnalysisConfig::default();

        // First, analyze ALL functions (no contract filter) to see library functions too
        let results = analyze_all(&ctx, &config, None, None);

        let all_names: Vec<String> = results.iter()
            .map(|r| format!("{}.{}", r.contract_name.as_deref().unwrap_or("?"), r.function_name))
            .collect();
        println!("All functions: {:?}", all_names);

        for r in &results {
            println!("{}.{}: intra={} inter={} return={} revert={}",
                r.contract_name.as_deref().unwrap_or("?"), r.function_name,
                r.intra_paths, r.inter_paths, r.return_paths, r.revert_paths);

            let output = crate::output::format_path_statements(r, &ctx);
            println!("{}", output);
        }

        // --- Library Foo ---

        // Foo.foo: always reverts (emit + getPrice + revert Bar())
        let foo_foo = results.iter()
            .find(|r| r.contract_name.as_deref() == Some("Foo") && r.function_name == "foo")
            .expect("Foo.foo not found");
        assert_eq!(foo_foo.return_paths, 0, "Foo.foo should never return");
        assert!(foo_foo.revert_paths >= 1, "Foo.foo should always revert");

        // Foo.tooo: 1 path, returns (just assigns local variable)
        let foo_tooo = results.iter()
            .find(|r| r.contract_name.as_deref() == Some("Foo") && r.function_name == "tooo")
            .expect("Foo.tooo not found");
        assert_eq!(foo_tooo.return_paths, 1, "Foo.tooo should return");
        assert_eq!(foo_tooo.revert_paths, 0, "Foo.tooo should not revert");

        // --- Library MathUtils ---

        // MathUtils.validate: calls Foo.foo() and Foo.tooo() in the passing branch.
        // Since Foo.foo() always reverts, the passing branch of validate always reverts too.
        // The failing branch (value out of range) also reverts with OutOfRange.
        // So validate() should have ALL revert paths after inlining.
        let validate = results.iter()
            .find(|r| r.contract_name.as_deref() == Some("MathUtils") && r.function_name == "validate")
            .expect("MathUtils.validate not found");
        println!("\nvalidate: intra={} inter={} return={} revert={}",
            validate.intra_paths, validate.inter_paths, validate.return_paths, validate.revert_paths);
        // After inlining Foo.foo() (always reverts), the passing branch also reverts
        // So validate should have 0 return paths after inlining
        assert_eq!(validate.return_paths, 0,
            "validate should have 0 return paths (Foo.foo always reverts)");

        // MathUtils.multiply: 2 intra paths (isValid revert, overflow revert, or return)
        let multiply = results.iter()
            .find(|r| r.contract_name.as_deref() == Some("MathUtils") && r.function_name == "multiply")
            .expect("MathUtils.multiply not found");
        println!("\nmultiply: intra={} inter={} return={} revert={}",
            multiply.intra_paths, multiply.inter_paths, multiply.return_paths, multiply.revert_paths);
        // multiply has no internal calls, just branching
        assert!(multiply.return_paths >= 1, "multiply should have at least 1 return path");
        assert!(multiply.revert_paths >= 1, "multiply should have at least 1 revert path");

        // --- Contract LibraryUsageTest ---

        let contract_results = analyze_all(&ctx, &config, Some("LibraryUsageTest"), None);
        for r in &contract_results {
            println!("\nLibraryUsageTest.{}: intra={} inter={} return={} revert={}",
                r.function_name, r.intra_paths, r.inter_paths, r.return_paths, r.revert_paths);
            let output = crate::output::format_path_statements(r, &ctx);
            println!("{}", output);
        }

        // performCalculation: calls validate twice (which always reverts after inlining)
        // So performCalculation should also always revert
        let perform = contract_results.iter()
            .find(|r| r.function_name == "performCalculation")
            .expect("performCalculation not found");
        assert_eq!(perform.return_paths, 0,
            "performCalculation should have 0 return paths (validate always reverts)");
        assert!(perform.revert_paths >= 1,
            "performCalculation should always revert");

        // getMaxValue/getMinValue: pure, no calls to inline, 1 return path each
        let get_max = contract_results.iter()
            .find(|r| r.function_name == "getMaxValue")
            .expect("getMaxValue not found");
        assert_eq!(get_max.return_paths, 1);
        assert_eq!(get_max.revert_paths, 0);

        let get_min = contract_results.iter()
            .find(|r| r.function_name == "getMinValue")
            .expect("getMinValue not found");
        assert_eq!(get_min.return_paths, 1);
        assert_eq!(get_min.revert_paths, 0);

        // triggerInvalidInput: calls multiply with isValid=false → should revert
        let trigger_invalid = contract_results.iter()
            .find(|r| r.function_name == "triggerInvalidInput")
            .expect("triggerInvalidInput not found");
        println!("\ntriggerInvalidInput: return={} revert={}", trigger_invalid.return_paths, trigger_invalid.revert_paths);
        assert!(trigger_invalid.revert_paths >= 1,
            "triggerInvalidInput should revert");

        // triggerOutOfRange: calls validate(MAX_VALUE + 1) which reverts with OutOfRange
        // (the validate function always reverts anyway after inlining)
        let trigger_oor = contract_results.iter()
            .find(|r| r.function_name == "triggerOutOfRange")
            .expect("triggerOutOfRange not found");
        assert!(trigger_oor.revert_paths >= 1,
            "triggerOutOfRange should revert");

        println!("\nAll assertions passed for LibraryUsageTest!");
    }

    #[test]
    fn test_binary_operations() {
        let results = load_and_analyze("test_data/BinaryOperations.json");

        let get = |name: &str| -> &FunctionAnalysis {
            results.get(name).unwrap_or_else(|| {
                let available: Vec<_> = results.keys().collect();
                panic!("{name} not found. Available: {available:?}");
            })
        };

        // double(x): return x * 2 → overflow check on x * 2
        let double = get("BinaryOperations.double");
        println!("double: return={} revert={}", double.return_paths, double.revert_paths);
        let has_overflow = double.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::Overflow, .. }))
        });
        assert!(has_overflow, "double(x) should have overflow check on x * 2");

        // increment(x): return x + 1 → overflow check on x + 1
        let increment = get("BinaryOperations.increment");
        println!("increment: return={} revert={}", increment.return_paths, increment.revert_paths);
        let has_overflow = increment.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::Overflow, .. }))
        });
        assert!(has_overflow, "increment(x) should have overflow check on x + 1");

        // add(a, b): return uint8(a + b) → overflow on a + b, downcast uint256→uint8
        let add = get("BinaryOperations.add");
        println!("add: return={} revert={}", add.return_paths, add.revert_paths);
        let has_overflow = add.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::Overflow, .. }))
        });
        let has_downcast = add.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::DowncastTruncation, .. }))
        });
        assert!(has_overflow, "add(a,b) should have overflow check on a + b");
        assert!(has_downcast, "add(a,b) should have downcast truncation check uint256→uint8");

        // sub(a): return a - uint8(100) → underflow check on a - 100
        let sub = get("BinaryOperations.sub");
        println!("sub: return={} revert={}", sub.return_paths, sub.revert_paths);
        let has_underflow = sub.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::Underflow, .. }))
        });
        assert!(has_underflow, "sub(a) should have underflow check on a - 100");

        // unchecked_sub(a): inside unchecked block → NO checked arith constraints
        let unchecked_sub = get("BinaryOperations.unchecked_sub");
        println!("unchecked_sub: return={} revert={}", unchecked_sub.return_paths, unchecked_sub.revert_paths);
        let has_arith = unchecked_sub.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { .. }))
        });
        assert!(!has_arith, "unchecked_sub(a) should have NO checked arith constraints");

        // binaryInArgs(a, b): return add(double(a) + 1, increment(b) + 2)
        // After inlining: overflow checks from double(a), increment(b), and add()
        let bin_in_args = get("BinaryOperations.binaryInArgs");
        println!("binaryInArgs: return={} revert={} paths={}",
            bin_in_args.return_paths, bin_in_args.revert_paths, bin_in_args.paths.len());
        let overflow_count: usize = bin_in_args.paths.iter().map(|p| {
            p.constraints.iter().filter(|c| matches!(c,
                Constraint::CheckedArith { check: ArithCheck::Overflow, .. }
            )).count()
        }).max().unwrap_or(0);
        // Should have multiple overflow checks: x*2, x+1, double(a)+1, increment(b)+2, a+b
        assert!(overflow_count >= 3,
            "binaryInArgs should have at least 3 overflow checks per path after inlining, got {overflow_count}");

        // checkedSub(a): return sub(uint8(a)) → downcast uint256→uint8 + underflow from sub
        let checked_sub = get("BinaryOperations.checkedSub");
        println!("checkedSub: return={} revert={}", checked_sub.return_paths, checked_sub.revert_paths);
        let has_downcast = checked_sub.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::DowncastTruncation, .. }))
        });
        let has_underflow = checked_sub.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::Underflow, .. }))
        });
        assert!(has_downcast, "checkedSub should have downcast truncation");
        assert!(has_underflow, "checkedSub should have underflow from sub()");

        // uncheckedSub(a): return unchecked_sub(uint8(a)) → downcast only (no underflow since unchecked)
        let unchecked_sub_caller = get("BinaryOperations.uncheckedSub");
        println!("uncheckedSub: return={} revert={}", unchecked_sub_caller.return_paths, unchecked_sub_caller.revert_paths);
        let has_downcast = unchecked_sub_caller.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::DowncastTruncation, .. }))
        });
        assert!(has_downcast, "uncheckedSub should have downcast truncation for uint8(a)");

        // precisionLossTypeCasting(a): return uint8(a) → downcast truncation
        let precision_loss = get("BinaryOperations.precisionLossTypeCasting");
        println!("precisionLossTypeCasting: return={} revert={}", precision_loss.return_paths, precision_loss.revert_paths);
        let has_downcast = precision_loss.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::DowncastTruncation, .. }))
        });
        assert!(has_downcast, "precisionLossTypeCasting should have downcast truncation");

        println!("\nAll assertions passed for BinaryOperations!");
    }

    #[test]
    fn test_precision_loss() {
        let results = load_and_analyze("test_data/PrecisionLoss.json");

        let get = |name: &str| -> &FunctionAnalysis {
            results.get(name).unwrap_or_else(|| {
                let available: Vec<_> = results.keys().collect();
                panic!("{name} not found. Available: {available:?}");
            })
        };

        // divTruncation: a / b → DivisionTruncation + DivByZero
        let div_trunc = get("PrecisionLoss.divTruncation");
        println!("divTruncation constraints:");
        for p in &div_trunc.paths {
            for c in &p.constraints {
                if matches!(c, Constraint::CheckedArith { .. }) { println!("  {c}"); }
            }
        }
        let has_div_trunc = div_trunc.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::DivisionTruncation, .. }))
        });
        let has_div_zero = div_trunc.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::DivByZero, .. }))
        });
        assert!(has_div_trunc, "divTruncation should have DivisionTruncation");
        assert!(has_div_zero, "divTruncation should have DivByZero");

        // rightShiftLoss: a >> 3 → RightShiftTruncation
        let rshift = get("PrecisionLoss.rightShiftLoss");
        println!("\nrightShiftLoss constraints:");
        for p in &rshift.paths {
            for c in &p.constraints {
                if matches!(c, Constraint::CheckedArith { .. }) { println!("  {c}"); }
            }
        }
        let has_rshift = rshift.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::RightShiftTruncation, .. }))
        });
        assert!(has_rshift, "rightShiftLoss should have RightShiftTruncation");

        // mulAfterDiv: (a / b) * c → DivisionTruncation + MulAfterDiv
        let mad = get("PrecisionLoss.mulAfterDiv");
        println!("\nmulAfterDiv constraints:");
        for p in &mad.paths {
            for c in &p.constraints {
                if matches!(c, Constraint::CheckedArith { .. }) { println!("  {c}"); }
            }
        }
        let has_div_trunc = mad.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::DivisionTruncation, .. }))
        });
        let has_mul_after_div = mad.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::MulAfterDiv, .. }))
        });
        assert!(has_div_trunc, "mulAfterDiv should have DivisionTruncation");
        assert!(has_mul_after_div, "mulAfterDiv should have MulAfterDiv");

        // indirectMulAfterDiv: ratio = a / b; return ratio * c → MulAfterDiv
        let indirect = get("PrecisionLoss.indirectMulAfterDiv");
        println!("\nindirectMulAfterDiv constraints:");
        for p in &indirect.paths {
            for c in &p.constraints {
                if matches!(c, Constraint::CheckedArith { .. }) { println!("  {c}"); }
            }
        }
        let has_mul_after_div = indirect.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::MulAfterDiv, .. }))
        });
        assert!(has_mul_after_div, "indirectMulAfterDiv should have MulAfterDiv");

        // safeOrder: (a * c) / b → DivisionTruncation but NO MulAfterDiv
        let safe = get("PrecisionLoss.safeOrder");
        println!("\nsafeOrder constraints:");
        for p in &safe.paths {
            for c in &p.constraints {
                if matches!(c, Constraint::CheckedArith { .. }) { println!("  {c}"); }
            }
        }
        let has_mul_after_div = safe.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::MulAfterDiv, .. }))
        });
        assert!(!has_mul_after_div, "safeOrder should NOT have MulAfterDiv (multiply before divide)");

        // crossCallMulAfterDiv: _getRate(amount, total) * shares → MulAfterDiv after inlining
        let cross = get("PrecisionLoss.crossCallMulAfterDiv");
        println!("\ncrossCallMulAfterDiv constraints:");
        for p in &cross.paths {
            for c in &p.constraints {
                if matches!(c, Constraint::CheckedArith { .. }) { println!("  {c}"); }
            }
        }
        let has_mul_after_div = cross.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::MulAfterDiv, .. }))
        });
        assert!(has_mul_after_div, "crossCallMulAfterDiv should have MulAfterDiv after inlining _getRate");

        // compoundDivMul: a /= b; return a * c → MulAfterDiv
        let compound = get("PrecisionLoss.compoundDivMul");
        println!("\ncompoundDivMul constraints:");
        for p in &compound.paths {
            for c in &p.constraints {
                if matches!(c, Constraint::CheckedArith { .. }) { println!("  {c}"); }
            }
        }
        let has_mul_after_div = compound.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::MulAfterDiv, .. }))
        });
        assert!(has_mul_after_div, "compoundDivMul should have MulAfterDiv");

        // pureMul: a * b → NO precision loss (just overflow)
        let pure_mul = get("PrecisionLoss.pureMul");
        println!("\npureMul constraints:");
        for p in &pure_mul.paths {
            for c in &p.constraints {
                if matches!(c, Constraint::CheckedArith { .. }) { println!("  {c}"); }
            }
        }
        let has_precision_loss = pure_mul.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c,
                Constraint::CheckedArith { check: ArithCheck::DivisionTruncation | ArithCheck::RightShiftTruncation | ArithCheck::MulAfterDiv, .. }
            ))
        });
        assert!(!has_precision_loss, "pureMul should have NO precision loss checks");

        println!("\nAll assertions passed for PrecisionLoss!");
    }

    #[test]
    fn test_nested_precision_loss() {
        let results = load_and_analyze("test_data/NestedPrecisionLoss.json");

        let get = |name: &str| -> &FunctionAnalysis {
            results.get(name).unwrap_or_else(|| {
                let available: Vec<_> = results.keys().collect();
                panic!("{name} not found. Available: {available:?}");
            })
        };

        // Helper to count specific ArithCheck kinds on a function's paths
        let count_check = |analysis: &FunctionAnalysis, check_kind: ArithCheck| -> usize {
            analysis.paths.iter()
                .filter(|p| p.feasible)
                .flat_map(|p| p.constraints.iter())
                .filter(|c| matches!(c, Constraint::CheckedArith { check, .. } if *check == check_kind))
                .count()
        };
        let has_check = |analysis: &FunctionAnalysis, check_kind: ArithCheck| -> bool {
            count_check(analysis, check_kind) > 0
        };

        // ─── swap ───
        // swap → _convertAmount → _getExchangeRate → _divideRaw
        // _divideRaw does `amount / price` → DivisionTruncation
        // _getExchangeRate returns division result
        // _convertAmount does `rate * amount` → MulAfterDiv (cross-call)
        // Then _applyFee does `(converted * feeBps) / 10000` → another DivisionTruncation
        let swap = get("NestedPrecisionLoss.swap");
        println!("=== swap ===");
        println!("  paths={} return={} revert={}", swap.paths.len(), swap.return_paths, swap.revert_paths);
        for p in &swap.paths {
            if !p.feasible { continue; }
            for c in &p.constraints {
                if matches!(c, Constraint::CheckedArith { .. }) { println!("  {c}"); }
            }
        }
        assert!(has_check(swap, ArithCheck::DivisionTruncation),
            "swap should have DivisionTruncation (from _divideRaw and _applyFee)");
        assert!(has_check(swap, ArithCheck::MulAfterDiv),
            "swap should have MulAfterDiv (rate * amount after division)");
        assert!(has_check(swap, ArithCheck::DivByZero),
            "swap should have DivByZero checks");
        let div_trunc_count = count_check(swap, ArithCheck::DivisionTruncation);
        assert!(div_trunc_count >= 2,
            "swap should have at least 2 DivisionTruncation (from _divideRaw + _applyFee), got {div_trunc_count}");

        // ─── deposit ───
        // deposit → _computeShares → _divideRaw (div) then ratio * totalShares (mul-after-div)
        // then _applyFee (another div)
        let deposit = get("NestedPrecisionLoss.deposit");
        println!("\n=== deposit ===");
        println!("  paths={} return={} revert={}", deposit.paths.len(), deposit.return_paths, deposit.revert_paths);
        for p in &deposit.paths {
            if !p.feasible { continue; }
            for c in &p.constraints {
                if matches!(c, Constraint::CheckedArith { .. }) { println!("  {c}"); }
            }
        }
        assert!(has_check(deposit, ArithCheck::DivisionTruncation),
            "deposit should have DivisionTruncation");
        assert!(has_check(deposit, ArithCheck::MulAfterDiv),
            "deposit should have MulAfterDiv from _computeShares");

        // ─── tripleNested ───
        // 3 levels: _convertAmount (div+mul) → _computeShares (div+mul) → _applyFee (mul+div)
        let triple = get("NestedPrecisionLoss.tripleNested");
        println!("\n=== tripleNested ===");
        println!("  paths={} return={} revert={}", triple.paths.len(), triple.return_paths, triple.revert_paths);
        for p in &triple.paths {
            if !p.feasible { continue; }
            for c in &p.constraints {
                if matches!(c, Constraint::CheckedArith { .. }) { println!("  {c}"); }
            }
        }
        assert!(has_check(triple, ArithCheck::DivisionTruncation),
            "tripleNested should have DivisionTruncation");
        assert!(has_check(triple, ArithCheck::MulAfterDiv),
            "tripleNested should have MulAfterDiv");
        // Should have multiple division truncations from the 3 levels
        let div_trunc_count = count_check(triple, ArithCheck::DivisionTruncation);
        assert!(div_trunc_count >= 3,
            "tripleNested should have at least 3 DivisionTruncation, got {div_trunc_count}");

        // ─── shiftThenMultiply ───
        // _fastDivide returns x >> 10 → RightShiftTruncation
        // then reduced * scale → MulAfterDiv
        let shift_mul = get("NestedPrecisionLoss.shiftThenMultiply");
        println!("\n=== shiftThenMultiply ===");
        for p in &shift_mul.paths {
            if !p.feasible { continue; }
            for c in &p.constraints {
                if matches!(c, Constraint::CheckedArith { .. }) { println!("  {c}"); }
            }
        }
        assert!(has_check(shift_mul, ArithCheck::RightShiftTruncation),
            "shiftThenMultiply should have RightShiftTruncation from _fastDivide");
        assert!(has_check(shift_mul, ArithCheck::MulAfterDiv),
            "shiftThenMultiply should have MulAfterDiv (reduced * scale)");

        // ─── shiftFeeChain ───
        // _fastDivide (>>) then _applyFee which internally does (amount * feeBps) / 10000
        // The amount param of _applyFee is the shift result — so mul-after-div
        let shift_fee = get("NestedPrecisionLoss.shiftFeeChain");
        println!("\n=== shiftFeeChain ===");
        for p in &shift_fee.paths {
            if !p.feasible { continue; }
            for c in &p.constraints {
                if matches!(c, Constraint::CheckedArith { .. }) { println!("  {c}"); }
            }
        }
        assert!(has_check(shift_fee, ArithCheck::RightShiftTruncation),
            "shiftFeeChain should have RightShiftTruncation");
        assert!(has_check(shift_fee, ArithCheck::MulAfterDiv),
            "shiftFeeChain should have MulAfterDiv (shift result fed into multiply inside _applyFee)");

        // ─── safePath ───
        // _safeConvert does (amount * reserves1) / reserves0 — multiply first
        // then _applyFee multiplies again, but the division is AFTER the multiply
        // so _safeConvert itself should NOT produce mul-after-div
        let safe = get("NestedPrecisionLoss.safePath");
        println!("\n=== safePath ===");
        for p in &safe.paths {
            if !p.feasible { continue; }
            for c in &p.constraints {
                if matches!(c, Constraint::CheckedArith { .. }) { println!("  {c}"); }
            }
        }
        assert!(has_check(safe, ArithCheck::DivisionTruncation),
            "safePath should have DivisionTruncation (from the /reserves0 and /10000)");
        // Note: safePath WILL have MulAfterDiv because _safeConvert does a division,
        // and _applyFee then multiplies the result. The cross-call pattern picks this up:
        // _safeConvert returns (amount * reserves1) / reserves0 → DivisionTruncation in path,
        // then _applyFee does converted * feeBps → multiplication after the division.
        // This IS a real precision loss: the division in _safeConvert truncates,
        // then _applyFee multiplies that truncated result.
        assert!(has_check(safe, ArithCheck::MulAfterDiv),
            "safePath should have MulAfterDiv (_safeConvert's division result is multiplied in _applyFee)");

        // ─── conditionalPrecisionLoss ───
        // Two paths: if(useDiv) has div+mul, else has mul+div
        let cond = get("NestedPrecisionLoss.conditionalPrecisionLoss");
        println!("\n=== conditionalPrecisionLoss ===");
        println!("  total paths={} feasible={}",
            cond.paths.len(),
            cond.paths.iter().filter(|p| p.feasible).count());
        for (i, p) in cond.paths.iter().enumerate() {
            if !p.feasible { continue; }
            println!("  Path #{i}:");
            for c in &p.constraints {
                if matches!(c, Constraint::CheckedArith { .. }) { println!("    {c}"); }
            }
        }
        // At least one path (the if-true branch) should have MulAfterDiv
        assert!(has_check(cond, ArithCheck::MulAfterDiv),
            "conditionalPrecisionLoss should have MulAfterDiv on the if(useDiv) branch");
        assert!(has_check(cond, ArithCheck::DivisionTruncation),
            "conditionalPrecisionLoss should have DivisionTruncation");

        println!("\nAll assertions passed for NestedPrecisionLoss!");
    }

    /// Complex DeFi lending pool test: library math (mulWad/divWad/bps),
    /// 4+ levels of call nesting, conditional paths, compound assignments,
    /// and cross-library mul-after-div chains.
    #[test]
    fn test_defi_precision_loss() {
        let results = load_and_analyze("test_data/DefiPrecisionLoss.json");

        let get = |name: &str| -> &FunctionAnalysis {
            results.get(name).unwrap_or_else(|| {
                let available: Vec<_> = results.keys().collect();
                panic!("{name} not found.\nAvailable: {available:#?}");
            })
        };

        let count_check = |analysis: &FunctionAnalysis, check_kind: ArithCheck| -> usize {
            analysis.paths.iter()
                .filter(|p| p.feasible)
                .flat_map(|p| p.constraints.iter())
                .filter(|c| matches!(c, Constraint::CheckedArith { check, .. } if *check == check_kind))
                .count()
        };
        let has_check = |analysis: &FunctionAnalysis, check_kind: ArithCheck| -> bool {
            count_check(analysis, check_kind) > 0
        };

        let print_checks = |analysis: &FunctionAnalysis| {
            for (i, p) in analysis.paths.iter().enumerate() {
                if !p.feasible { continue; }
                let checks: Vec<_> = p.constraints.iter()
                    .filter(|c| matches!(c, Constraint::CheckedArith { .. }))
                    .collect();
                if checks.is_empty() { continue; }
                let inlined: Vec<&str> = p.inlined_calls.iter()
                    .map(|ic| ic.callee_name.as_str()).collect();
                println!("  Path #{i} (inlined: {}):", inlined.join(", "));
                for c in &checks { println!("    {c}"); }
            }
        };

        // ────────────── Library leaf functions ──────────────

        // mulWad: (x * y) / WAD → Overflow on x*y, DivByZero on WAD (constant, but checked),
        //         DivisionTruncation
        let mul_wad = get("FixedPointMath.mulWad");
        println!("=== FixedPointMath.mulWad ===");
        print_checks(mul_wad);
        assert!(has_check(mul_wad, ArithCheck::DivisionTruncation),
            "mulWad should have DivisionTruncation from (x*y)/WAD");

        // divWad: (x * WAD) / y → DivisionTruncation + DivByZero
        let div_wad = get("FixedPointMath.divWad");
        println!("\n=== FixedPointMath.divWad ===");
        print_checks(div_wad);
        assert!(has_check(div_wad, ArithCheck::DivisionTruncation),
            "divWad should have DivisionTruncation from (x*WAD)/y");
        assert!(has_check(div_wad, ArithCheck::DivByZero),
            "divWad should have DivByZero");

        // bps: (amount * basisPoints) / 10000 → DivisionTruncation
        let bps_fn = get("FixedPointMath.bps");
        println!("\n=== FixedPointMath.bps ===");
        print_checks(bps_fn);
        assert!(has_check(bps_fn, ArithCheck::DivisionTruncation),
            "bps should have DivisionTruncation");

        // avg: (a + b) / 2 → DivisionTruncation
        let avg_fn = get("FixedPointMath.avg");
        println!("\n=== FixedPointMath.avg ===");
        print_checks(avg_fn);
        assert!(has_check(avg_fn, ArithCheck::DivisionTruncation),
            "avg should have DivisionTruncation from (a+b)/2");

        // rayToWad: x / 1e9 → DivisionTruncation
        let ray_to_wad = get("FixedPointMath.rayToWad");
        println!("\n=== FixedPointMath.rayToWad ===");
        print_checks(ray_to_wad);
        assert!(has_check(ray_to_wad, ArithCheck::DivisionTruncation),
            "rayToWad should have DivisionTruncation from x / 1e9");

        // ────────────── LendingPool mid-level ──────────────

        // _sharesToAmount: shares.mulWad(totalDeposits.divWad(totalShares))
        //   divWad → DivisionTruncation
        //   mulWad uses that truncated result → MulAfterDiv
        let shares_to_amount = get("LendingPool._sharesToAmount");
        println!("\n=== LendingPool._sharesToAmount ===");
        print_checks(shares_to_amount);
        assert!(has_check(shares_to_amount, ArithCheck::DivisionTruncation),
            "_sharesToAmount should have DivisionTruncation from divWad");
        assert!(has_check(shares_to_amount, ArithCheck::MulAfterDiv),
            "_sharesToAmount should have MulAfterDiv (mulWad of divWad result)");

        // _interestOwed: divWad(currentIndex, borrowIndex) then mulWad(principal, ratio-WAD)
        //   divWad → DivisionTruncation
        //   mulWad of the truncated ratio → MulAfterDiv
        let interest_owed = get("LendingPool._interestOwed");
        println!("\n=== LendingPool._interestOwed ===");
        print_checks(interest_owed);
        assert!(has_check(interest_owed, ArithCheck::DivisionTruncation),
            "_interestOwed should have DivisionTruncation");
        assert!(has_check(interest_owed, ArithCheck::MulAfterDiv),
            "_interestOwed should have MulAfterDiv (mulWad of truncated indexRatio)");

        // _liquidationSeizeAmount:
        //   mulWad(debtAmount, debtPrice) → DivisionTruncation
        //   bps(debtValueUsd, 10000+bonus) → mul of truncated + DivisionTruncation
        //   divWad(bonusValue, collateralPrice) → mul of truncated + DivisionTruncation
        //   At least 3 DivisionTruncation, at least 1 MulAfterDiv
        let liq_seize = get("LendingPool._liquidationSeizeAmount");
        println!("\n=== LendingPool._liquidationSeizeAmount ===");
        print_checks(liq_seize);
        let div_count = count_check(liq_seize, ArithCheck::DivisionTruncation);
        assert!(div_count >= 3,
            "_liquidationSeizeAmount should have >=3 DivisionTruncation, got {div_count}");
        assert!(has_check(liq_seize, ArithCheck::MulAfterDiv),
            "_liquidationSeizeAmount should have MulAfterDiv (chained truncated multiplies)");

        // ────────────── LendingPool top-level ──────────────

        // withdraw: _sharesToAmount (div+mul) → _reserveShare (bps: mul+div)
        //   Deep chain: shares→amount conversion has mul-after-div,
        //   then fee calculation adds another layer
        let withdraw = get("LendingPool.withdraw");
        println!("\n=== LendingPool.withdraw ===");
        println!("  paths={} return={} revert={} intra={}",
            withdraw.paths.len(), withdraw.return_paths, withdraw.revert_paths, withdraw.intra_paths);
        print_checks(withdraw);
        assert!(has_check(withdraw, ArithCheck::DivisionTruncation),
            "withdraw should have DivisionTruncation");
        assert!(has_check(withdraw, ArithCheck::MulAfterDiv),
            "withdraw should have MulAfterDiv");

        // liquidate: the deepest chain
        //   → _accrueInterest (div)
        //   → _liquidationSeizeAmount → mulWad → bps → divWad (3 levels of div+mul)
        //   → _amountToShares → divWad → mulWad (another div+mul)
        let liquidate = get("LendingPool.liquidate");
        println!("\n=== LendingPool.liquidate ===");
        println!("  paths={} return={} revert={} intra={} inter={}",
            liquidate.paths.len(), liquidate.return_paths, liquidate.revert_paths,
            liquidate.intra_paths, liquidate.inter_paths);
        print_checks(liquidate);
        let div_count = count_check(liquidate, ArithCheck::DivisionTruncation);
        let mad_count = count_check(liquidate, ArithCheck::MulAfterDiv);
        println!("  → DivisionTruncation count: {div_count}");
        println!("  → MulAfterDiv count: {mad_count}");
        assert!(div_count >= 4,
            "liquidate should have >=4 DivisionTruncation (mulWad+bps+divWad+amountToShares), got {div_count}");
        assert!(mad_count >= 2,
            "liquidate should have >=2 MulAfterDiv (seize chain + shares conversion), got {mad_count}");

        // compoundAndDistribute: accrueInterest → interestOwed → reserveShare → amountToShares
        //   4 layers deep, each adding division precision loss
        let compound = get("LendingPool.compoundAndDistribute");
        println!("\n=== LendingPool.compoundAndDistribute ===");
        println!("  paths={} return={} revert={}",
            compound.paths.len(), compound.return_paths, compound.revert_paths);
        print_checks(compound);
        assert!(has_check(compound, ArithCheck::DivisionTruncation),
            "compoundAndDistribute should have DivisionTruncation");
        assert!(has_check(compound, ArithCheck::MulAfterDiv),
            "compoundAndDistribute should have MulAfterDiv");

        // getNetValue: sharesToAmount + interestOwed, both mul-after-div chains
        //   Then multiplied by price → further amplification
        let net_value = get("LendingPool.getNetValue");
        println!("\n=== LendingPool.getNetValue ===");
        println!("  paths={} return={} revert={}",
            net_value.paths.len(), net_value.return_paths, net_value.revert_paths);
        print_checks(net_value);
        assert!(has_check(net_value, ArithCheck::DivisionTruncation),
            "getNetValue should have DivisionTruncation");
        assert!(has_check(net_value, ArithCheck::MulAfterDiv),
            "getNetValue should have MulAfterDiv");

        // ────────────── Summary ──────────────

        println!("\n=== SUMMARY ===");
        let all_functions = [
            "FixedPointMath.mulWad", "FixedPointMath.divWad", "FixedPointMath.bps",
            "FixedPointMath.avg", "FixedPointMath.rayToWad",
            "LendingPool._sharesToAmount", "LendingPool._interestOwed",
            "LendingPool._liquidationSeizeAmount",
            "LendingPool.withdraw", "LendingPool.liquidate",
            "LendingPool.compoundAndDistribute", "LendingPool.getNetValue",
        ];
        for name in &all_functions {
            let a = get(name);
            let dt = count_check(a, ArithCheck::DivisionTruncation);
            let rs = count_check(a, ArithCheck::RightShiftTruncation);
            let mad = count_check(a, ArithCheck::MulAfterDiv);
            let dbz = count_check(a, ArithCheck::DivByZero);
            let ov = count_check(a, ArithCheck::Overflow);
            println!("  {name:<45} DivTrunc={dt} RShift={rs} MulAfterDiv={mad} DivZero={dbz} Overflow={ov}");
        }

        println!("\nAll assertions passed for DefiPrecisionLoss!");
    }

    /// Build an AST for try-catch testing:
    ///
    /// ```solidity
    /// interface IExternal {
    ///     function externalCall(uint256 x) external returns (uint256);
    /// }
    ///
    /// contract TryCatchTest {
    ///     function tryCatchMultiple(IExternal ext, uint256 x) public returns (uint256) {
    ///         try ext.externalCall(x) returns (uint256 result) {
    ///             return result + 1;  // success path
    ///         } catch Error(string memory reason) {
    ///             return 0;  // catch Error path
    ///         } catch (bytes memory lowLevelData) {
    ///             return 42;  // catch fallback path
    ///         }
    ///     }
    /// }
    /// ```
    fn build_try_catch_ast() -> (ASTContext, NodeId) {
        let mut ctx = ASTContext::new();
        let mut f = ASTNodeFactory::new(&mut ctx);

        let su = f.make_source_unit("test.sol", 0, "test.sol", vec![], None);
        let contract = f.make_contract_definition(
            "TryCatchTest", su, ContractKind::Contract,
            false, true, vec![], vec![], vec![], None, vec![],
        );

        let params = f.make_parameter_list(vec![]);
        let ret_params = f.make_parameter_list(vec![]);

        // External call (simulated as a function call expression)
        let ext_call = f.make_literal(LiteralKind::Number, Some("0"), "0", None);

        // Success clause body: return result + 1
        let lit_1 = f.make_literal(LiteralKind::Number, Some("1"), "1", None);
        let ret_success = f.make_return(ret_params, Some(lit_1));
        let success_block = f.make_block(vec![ret_success]);
        let success_clause = f.make_try_catch_clause("", None, success_block);

        // Catch Error clause body: return 0
        let lit_0 = f.make_literal(LiteralKind::Number, Some("0"), "0", None);
        let ret_catch1 = f.make_return(ret_params, Some(lit_0));
        let catch1_block = f.make_block(vec![ret_catch1]);
        let catch1_clause = f.make_try_catch_clause("Error", None, catch1_block);

        // Catch fallback clause body: return 42
        let lit_42 = f.make_literal(LiteralKind::Number, Some("42"), "42", None);
        let ret_catch2 = f.make_return(ret_params, Some(lit_42));
        let catch2_block = f.make_block(vec![ret_catch2]);
        let catch2_clause = f.make_try_catch_clause("", None, catch2_block);

        // Try statement
        let try_stmt = f.make_try_statement(ext_call, vec![
            success_clause, catch1_clause, catch2_clause,
        ]);
        let func_body = f.make_block(vec![try_stmt]);

        let func = f.make_function_definition(
            contract, FunctionKind::Function, "tryCatchMultiple",
            false, FunctionVisibility::Public,
            FunctionStateMutability::NonPayable, false,
            params, ret_params, vec![], None,
            Some(func_body), None, None,
        );

        // Wire up
        if let Some(ASTNode::SourceUnit(su_node)) = ctx.get_mut(su) {
            su_node.children = vec![contract];
        }
        if let Some(ASTNode::ContractDefinition(cd)) = ctx.get_mut(contract) {
            cd.children = vec![func];
        }
        ctx.accept_children();

        (ctx, func)
    }

    #[test]
    fn test_try_catch_paths() {
        let (ctx, func) = build_try_catch_ast();
        let cfgs = build_all_cfgs(&ctx);

        assert!(cfgs.contains_key(&func), "tryCatchMultiple should have a CFG");
        let cfg = &cfgs[&func];

        let config = EnumeratorConfig::default();
        let paths = enumerate_paths(cfg, &ctx, &config);

        // With 3 clauses (1 success + 2 catch), we expect 3 separate paths:
        // - success path (return result + 1)
        // - catch Error path (return 0)
        // - catch fallback path (return 42)
        // Each catch clause should generate an INDEPENDENT path, not be chained.
        assert!(paths.len() >= 3,
            "try-catch with 2 catch clauses should produce at least 3 paths (success + 2 catches), got {}",
            paths.len());

        // Verify that paths are independent — no path should contain statements
        // from multiple catch clauses. Each path should have exactly one return.
        for (i, path) in paths.iter().enumerate() {
            println!("  Path {i}: {} constraints, exit={:?}", path.constraints.len(), path.exit);
        }

        println!("\ntry-catch test passed: {} paths generated", paths.len());
    }

    /// Build an AST for recursive inlining testing:
    ///
    /// ```solidity
    /// contract RecursionTest {
    ///     function factorial(uint256 n) internal returns (uint256) {
    ///         if (n <= 1) {
    ///             return 1;
    ///         }
    ///         return n * factorial(n - 1);  // recursive call
    ///     }
    ///
    ///     function callFactorial() public returns (uint256) {
    ///         return factorial(5);
    ///     }
    /// }
    /// ```
    fn build_recursive_ast() -> (ASTContext, NodeId, NodeId) {
        let mut ctx = ASTContext::new();
        let mut f = ASTNodeFactory::new(&mut ctx);

        let su = f.make_source_unit("test.sol", 0, "test.sol", vec![], None);
        let contract = f.make_contract_definition(
            "RecursionTest", su, ContractKind::Contract,
            false, true, vec![], vec![], vec![], None, vec![],
        );

        // --- factorial(uint256 n) ---
        let n_decl = f.make_variable_declaration(
            "n", contract, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Internal, None, None, None,
        );
        let fact_params = f.make_parameter_list(vec![n_decl]);
        let fact_ret_params = f.make_parameter_list(vec![]);

        // if (n <= 1) condition
        let n_ident1 = f.make_identifier("n", n_decl, "uint256", None);
        let lit_1 = f.make_literal(LiteralKind::Number, Some("1"), "1", None);
        let cond = f.make_binary_operation("<=", n_ident1, lit_1, None);

        // true branch: return 1
        let lit_1_ret = f.make_literal(LiteralKind::Number, Some("1"), "1", None);
        let ret_base = f.make_return(fact_ret_params, Some(lit_1_ret));
        let true_block = f.make_block(vec![ret_base]);

        // We'll create the function first (for self-reference), then build the false branch
        // Using a placeholder body initially
        let placeholder_body = f.make_block(vec![]);
        let factorial_func = f.make_function_definition(
            contract, FunctionKind::Function, "factorial",
            false, FunctionVisibility::Internal,
            FunctionStateMutability::NonPayable, false,
            fact_params, fact_ret_params, vec![], None,
            Some(placeholder_body), None, None,
        );

        // false branch: return n * factorial(n - 1)
        let n_ident2 = f.make_identifier("n", n_decl, "uint256", None);
        let n_ident3 = f.make_identifier("n", n_decl, "uint256", None);
        let lit_1_sub = f.make_literal(LiteralKind::Number, Some("1"), "1", None);
        let n_minus_1 = f.make_binary_operation("-", n_ident3, lit_1_sub, None);
        let fact_ident = f.make_identifier("factorial", factorial_func, "function (uint256) returns (uint256)", None);
        let recursive_call = f.make_function_call(fact_ident, vec![n_minus_1], FunctionCallKind::FunctionCall);
        let mul_expr = f.make_binary_operation("*", n_ident2, recursive_call, None);
        let ret_recursive = f.make_return(fact_ret_params, Some(mul_expr));
        let false_block = f.make_block(vec![ret_recursive]);

        // if statement
        let if_stmt = f.make_if_statement(cond, true_block, Some(false_block));
        let real_body = f.make_block(vec![if_stmt]);

        // --- callFactorial() ---
        let caller_params = f.make_parameter_list(vec![]);
        let caller_ret_params = f.make_parameter_list(vec![]);
        let fact_ident2 = f.make_identifier("factorial", factorial_func, "function (uint256) returns (uint256)", None);
        let lit_5 = f.make_literal(LiteralKind::Number, Some("5"), "5", None);
        let call_expr = f.make_function_call(fact_ident2, vec![lit_5], FunctionCallKind::FunctionCall);
        let call_stmt = f.make_expression_statement(call_expr);
        let caller_body = f.make_block(vec![call_stmt]);

        let caller_func = f.make_function_definition(
            contract, FunctionKind::Function, "callFactorial",
            false, FunctionVisibility::Public,
            FunctionStateMutability::NonPayable, false,
            caller_params, caller_ret_params, vec![], None,
            Some(caller_body), None, None,
        );

        // Drop factory to release mutable borrow on ctx
        drop(f);

        // Update factorial's body
        if let Some(ASTNode::FunctionDefinition(fd)) = ctx.get_mut(factorial_func) {
            fd.body = Some(real_body);
        }

        // Wire up
        if let Some(ASTNode::SourceUnit(su_node)) = ctx.get_mut(su) {
            su_node.children = vec![contract];
        }
        if let Some(ASTNode::ContractDefinition(cd)) = ctx.get_mut(contract) {
            cd.children = vec![factorial_func, caller_func];
        }
        ctx.accept_children();

        (ctx, caller_func, factorial_func)
    }

    #[test]
    fn test_recursive_inlining() {
        let (ctx, caller_func, factorial_func) = build_recursive_ast();
        let cfgs = build_all_cfgs(&ctx);

        assert!(cfgs.contains_key(&factorial_func), "factorial should have a CFG");
        assert!(cfgs.contains_key(&caller_func), "callFactorial should have a CFG");

        let enum_config = EnumeratorConfig::default();
        let inline_config = InlinerConfig {
            max_depth: 10,
            max_paths: 100,
            max_callee_paths: 500,
            loop_bound: 2,
        };

        // callFactorial has 1 intra path
        let caller_paths = enumerate_paths(&cfgs[&caller_func], &ctx, &enum_config);
        assert_eq!(caller_paths.len(), 1, "callFactorial should have 1 intra path");

        // After inlining, the recursive call to factorial should be detected and
        // NOT inlined (cycle detection), so we should get a bounded number of paths.
        let inlined = inline_paths(caller_paths, &cfgs, &ctx, &inline_config);

        println!("Recursive inlining: {} paths generated", inlined.len());
        for (i, path) in inlined.iter().enumerate() {
            println!("  Path {i}: {} constraints, exit={:?}, inlined: {:?}",
                path.constraints.len(), path.exit,
                path.inlined_calls.iter().map(|ic| &ic.callee_name).collect::<Vec<_>>());
        }

        // Key assertion: the number of paths should be bounded (not exponential).
        // factorial(5) with self-recursion detected should produce a small number of paths.
        // Without cycle detection, depth 10 with 2 branches = up to 1024 paths.
        assert!(inlined.len() <= 20,
            "recursive inlining should be bounded, got {} paths (would be exponential without cycle detection)",
            inlined.len());

        // The inlined paths should include factorial as an inlined callee
        assert!(inlined.iter().any(|p| p.inlined_calls.iter().any(|ic| ic.callee_name == "factorial")),
            "factorial should appear in inlined calls");

        println!("\nRecursive inlining test passed!");
    }

    /// Test for mutual recursion: A calls B, B calls A
    fn build_mutual_recursion_ast() -> (ASTContext, NodeId, NodeId, NodeId) {
        let mut ctx = ASTContext::new();
        let mut f = ASTNodeFactory::new(&mut ctx);

        let su = f.make_source_unit("test.sol", 0, "test.sol", vec![], None);
        let contract = f.make_contract_definition(
            "MutualRecursion", su, ContractKind::Contract,
            false, true, vec![], vec![], vec![], None, vec![],
        );

        // --- funcA(uint256 n) --- calls funcB
        let a_n_decl = f.make_variable_declaration(
            "n", contract, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Internal, None, None, None,
        );
        let a_params = f.make_parameter_list(vec![a_n_decl]);
        let a_ret_params = f.make_parameter_list(vec![]);
        let a_placeholder = f.make_block(vec![]);
        let func_a = f.make_function_definition(
            contract, FunctionKind::Function, "funcA",
            false, FunctionVisibility::Internal,
            FunctionStateMutability::NonPayable, false,
            a_params, a_ret_params, vec![], None,
            Some(a_placeholder), None, None,
        );

        // --- funcB(uint256 n) --- calls funcA
        let b_n_decl = f.make_variable_declaration(
            "n", contract, false, false, Mutability::Mutable,
            None, DataLocation::Default, false,
            StateVariableVisibility::Internal, None, None, None,
        );
        let b_params = f.make_parameter_list(vec![b_n_decl]);
        let b_ret_params = f.make_parameter_list(vec![]);
        let b_placeholder = f.make_block(vec![]);
        let func_b = f.make_function_definition(
            contract, FunctionKind::Function, "funcB",
            false, FunctionVisibility::Internal,
            FunctionStateMutability::NonPayable, false,
            b_params, b_ret_params, vec![], None,
            Some(b_placeholder), None, None,
        );

        // funcA body: return funcB(n)
        let b_ident_in_a = f.make_identifier("funcB", func_b, "function (uint256) returns (uint256)", None);
        let a_n_ident = f.make_identifier("n", a_n_decl, "uint256", None);
        let call_b = f.make_function_call(b_ident_in_a, vec![a_n_ident], FunctionCallKind::FunctionCall);
        let a_call_stmt = f.make_expression_statement(call_b);
        let a_body = f.make_block(vec![a_call_stmt]);

        // funcB body: return funcA(n)
        let a_ident_in_b = f.make_identifier("funcA", func_a, "function (uint256) returns (uint256)", None);
        let b_n_ident = f.make_identifier("n", b_n_decl, "uint256", None);
        let call_a = f.make_function_call(a_ident_in_b, vec![b_n_ident], FunctionCallKind::FunctionCall);
        let b_call_stmt = f.make_expression_statement(call_a);
        let b_body = f.make_block(vec![b_call_stmt]);

        // --- caller() --- calls funcA
        let caller_params = f.make_parameter_list(vec![]);
        let caller_ret_params = f.make_parameter_list(vec![]);
        let a_ident_in_caller = f.make_identifier("funcA", func_a, "function (uint256) returns (uint256)", None);
        let lit_5 = f.make_literal(LiteralKind::Number, Some("5"), "5", None);
        let call_a_from_caller = f.make_function_call(a_ident_in_caller, vec![lit_5], FunctionCallKind::FunctionCall);
        let caller_stmt = f.make_expression_statement(call_a_from_caller);
        let caller_body = f.make_block(vec![caller_stmt]);

        let caller_func = f.make_function_definition(
            contract, FunctionKind::Function, "caller",
            false, FunctionVisibility::Public,
            FunctionStateMutability::NonPayable, false,
            caller_params, caller_ret_params, vec![], None,
            Some(caller_body), None, None,
        );

        // Drop factory to release mutable borrow on ctx
        drop(f);

        // Set funcA body
        if let Some(ASTNode::FunctionDefinition(fd)) = ctx.get_mut(func_a) {
            fd.body = Some(a_body);
        }
        // Set funcB body
        if let Some(ASTNode::FunctionDefinition(fd)) = ctx.get_mut(func_b) {
            fd.body = Some(b_body);
        }

        // Wire up
        if let Some(ASTNode::SourceUnit(su_node)) = ctx.get_mut(su) {
            su_node.children = vec![contract];
        }
        if let Some(ASTNode::ContractDefinition(cd)) = ctx.get_mut(contract) {
            cd.children = vec![func_a, func_b, caller_func];
        }
        ctx.accept_children();

        (ctx, caller_func, func_a, func_b)
    }

    #[test]
    fn test_mutual_recursion_inlining() {
        let (ctx, caller_func, _func_a, _func_b) = build_mutual_recursion_ast();
        let cfgs = build_all_cfgs(&ctx);

        let enum_config = EnumeratorConfig::default();
        let inline_config = InlinerConfig {
            max_depth: 10,
            max_paths: 100,
            max_callee_paths: 500,
            loop_bound: 2,
        };

        let caller_paths = enumerate_paths(&cfgs[&caller_func], &ctx, &enum_config);
        let inlined = inline_paths(caller_paths, &cfgs, &ctx, &inline_config);

        println!("Mutual recursion: {} paths generated", inlined.len());

        // Mutual recursion (A→B→A) should be bounded by max_depth.
        // Without any bounding, this would loop forever.
        assert!(inlined.len() <= 20,
            "mutual recursion should be bounded, got {} paths", inlined.len());

        println!("Mutual recursion test passed!");
    }

    #[test]
    fn test_struct_input_paths_and_constraints() {
        let results = load_and_analyze("test_data/TestStructInput.json");
        assert!(!results.is_empty(), "TestStructInput should produce results");

        let get = |name: &str| -> &FunctionAnalysis {
            results.get(name).unwrap_or_else(|| {
                panic!("Function {} not found. Available: {:?}",
                    name, results.keys().collect::<Vec<_>>());
            })
        };

        // --- processUser ---
        // 4 branches in nested if/else-if chain:
        //   1. user.age > 65 → return balance + 1000
        //   2. user.age >= 18 && user.isActive → return balance * 2
        //   3. user.age < 18 → return balance / 2
        //   4. else → return balance
        // Each branch is a separate path with its own return.
        let pu = get("TestStructInput.processUser");
        println!("\n=== processUser ===");
        println!("  intra_paths: {}", pu.intra_paths);
        println!("  inter_paths: {}", pu.inter_paths);
        println!("  return_paths: {}", pu.return_paths);
        println!("  revert_paths: {}", pu.revert_paths);
        println!("  feasible_paths: {}", pu.feasible_paths);
        println!("  infeasible_paths: {}", pu.infeasible_paths);

        // The if/else-if/else-if/else creates 4 paths
        assert_eq!(pu.intra_paths, 4,
            "processUser should have 4 intra paths (4 branches), got {}", pu.intra_paths);
        assert_eq!(pu.return_paths + pu.revert_paths, pu.feasible_paths,
            "all feasible paths should be return or revert");

        // Print constraint details for each path
        for (i, path) in pu.paths.iter().enumerate() {
            println!("\n  Path #{i} (exit: {:?}):", path.exit);
            for c in &path.constraints {
                match c {
                    Constraint::Assert { expr: e, .. } => println!("    assert: {e:?}"),
                    Constraint::AssertNot { expr: e, .. } => println!("    assert_not: {e:?}"),
                    Constraint::Assign { target, value, .. } => println!("    assign: {target:?} = {value:?}"),
                    Constraint::CheckedArith { check, bound, .. } => println!("    checked_{check:?}: {bound:?}"),
                    Constraint::Stmt(_) => println!("    stmt"),
                    _ => println!("    {c}"),
                }
            }
        }

        // Check arithmetic constraints: balance + 1000 (overflow), balance * 2 (overflow), balance / 2 (div-by-zero + truncation)
        let has_overflow = pu.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::Overflow, .. }))
        });
        assert!(has_overflow, "processUser should have overflow checks (balance + 1000, balance * 2)");

        let has_div_truncation = pu.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::DivisionTruncation, .. }))
        });
        assert!(has_div_truncation, "processUser should have DivisionTruncation (balance / 2)");

        // --- calculateDistance ---
        // 2 branches: distanceSquared > 1000, else
        let cd = get("TestStructInput.calculateDistance");
        println!("\n=== calculateDistance ===");
        println!("  intra_paths: {}", cd.intra_paths);
        println!("  inter_paths: {}", cd.inter_paths);
        println!("  return_paths: {}", cd.return_paths);
        println!("  revert_paths: {}", cd.revert_paths);

        assert_eq!(cd.intra_paths, 2,
            "calculateDistance should have 2 intra paths (if/else), got {}", cd.intra_paths);

        for (i, path) in cd.paths.iter().enumerate() {
            println!("\n  Path #{i} (exit: {:?}):", path.exit);
            for c in &path.constraints {
                match c {
                    Constraint::Assert { expr: e, .. } => println!("    assert: {e:?}"),
                    Constraint::AssertNot { expr: e, .. } => println!("    assert_not: {e:?}"),
                    Constraint::Assign { target, value, .. } => println!("    assign: {target:?} = {value:?}"),
                    Constraint::CheckedArith { check, bound, .. } => println!("    checked_{check:?}: {bound:?}"),
                    _ => {}
                }
            }
        }

        // Should have underflow checks for int16 subtraction (dx = p1.x - p2.x could underflow)
        let has_underflow = cd.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::Underflow, .. }))
        });
        assert!(has_underflow, "calculateDistance should have underflow checks (int16 subtraction)");

        // Should have overflow checks for multiplication (dx * dx)
        let has_mul_overflow = cd.paths.iter().any(|p| {
            p.constraints.iter().any(|c| matches!(c, Constraint::CheckedArith { check: ArithCheck::Overflow, .. }))
        });
        assert!(has_mul_overflow, "calculateDistance should have overflow checks (dx * dx + dy * dy)");

        // Note: int16 -> uint16 is a same-width sign change, not a bit-width downcast.
        // The DowncastTruncation check only fires for actual bit-width reductions.
        // Both int16 and uint16 are 16 bits, so no DowncastTruncation is emitted here.

        // --- validateUser ---
        // Sequential if-return checks create a chain of paths:
        //   1. age == 0 → return false (early return)
        //   2. age > 150 → return false (early return)
        //   3. balance > 50000 && age < 18 → return false (early return)
        //   4. !isActive && balance > 10000 → return false (early return)
        //   5. fallthrough → return true
        let vu = get("TestStructInput.validateUser");
        println!("\n=== validateUser ===");
        println!("  intra_paths: {}", vu.intra_paths);
        println!("  inter_paths: {}", vu.inter_paths);
        println!("  return_paths: {}", vu.return_paths);
        println!("  revert_paths: {}", vu.revert_paths);
        println!("  feasible_paths: {}", vu.feasible_paths);
        println!("  infeasible_paths: {}", vu.infeasible_paths);

        // 4 sequential if-return statements + final return = 5 paths
        assert_eq!(vu.intra_paths, 5,
            "validateUser should have 5 intra paths (4 early returns + 1 fallthrough), got {}", vu.intra_paths);

        // All paths are returns (no reverts — just boolean returns)
        assert_eq!(vu.revert_paths, 0,
            "validateUser should have 0 reverts, got {}", vu.revert_paths);

        for (i, path) in vu.paths.iter().enumerate() {
            println!("\n  Path #{i} (exit: {:?}):", path.exit);
            let asserts: Vec<_> = path.constraints.iter().filter(|c| {
                matches!(c, Constraint::Assert { .. } | Constraint::AssertNot { .. })
            }).collect();
            for a in &asserts {
                match a {
                    Constraint::Assert { expr: e, .. } => println!("    assert: {e:?}"),
                    Constraint::AssertNot { expr: e, .. } => println!("    assert_not: {e:?}"),
                    _ => {}
                }
            }
            println!("    ({} total constraints)", path.constraints.len());
        }

        // Path 0 should have assert(age == 0) — the first early return
        // Path 4 should have assert_not for all conditions — the fallthrough
        let fallthrough_path = &vu.paths[vu.paths.len() - 1];
        let assert_not_count = fallthrough_path.constraints.iter().filter(|c| {
            matches!(c, Constraint::AssertNot { .. })
        }).count();
        assert!(assert_not_count >= 4,
            "validateUser fallthrough path should have at least 4 assert_not constraints (negation of all guards), got {}",
            assert_not_count);

        println!("\nAll TestStructInput assertions passed!");
    }

    // ============================================================
    // Feasibility pruning tests — many small focused contracts
    // ============================================================

    #[test]
    fn test_feas_struct_field_consistency() {
        // FeasStructField.classifyUser: u.age > 65, else u.age >= 18, else minor
        // 3 paths: senior (age>65), adult (age<=65 && age>=18), minor (age<18)
        // All should be feasible — no contradictions.
        let results = load_and_analyze("test_data/FeasStructField.json");
        let cu = results.get("FeasStructField.classifyUser").unwrap_or_else(|| {
            panic!("classifyUser not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });

        println!("\n=== classifyUser ===");
        println!("  intra_paths: {}", cu.intra_paths);
        println!("  feasible: {}, infeasible: {}", cu.feasible_paths, cu.infeasible_paths);
        for (i, path) in cu.paths.iter().enumerate() {
            println!("  Path #{i} feasible={} exit={:?}", path.feasible, path.exit);
            for c in &path.constraints {
                match c {
                    Constraint::Assert { expr: e, .. } => println!("    assert: {e:?}"),
                    Constraint::AssertNot { expr: e, .. } => println!("    assert_not: {e:?}"),
                    _ => {}
                }
            }
        }

        // All 3 paths should be feasible (no contradictions in this contract)
        assert_eq!(cu.intra_paths, 3,
            "classifyUser should have 3 paths (senior, adult, minor)");
        assert_eq!(cu.infeasible_paths, 0,
            "classifyUser: all paths should be feasible, got {} infeasible", cu.infeasible_paths);
    }

    #[test]
    fn test_feas_bool_narrowing() {
        // FeasBoolNarrow.checkBool: if(flag) then if(!flag) → infeasible
        let results = load_and_analyze("test_data/FeasBoolNarrow.json");

        let cb = results.get("FeasBoolNarrow.checkBool").unwrap_or_else(|| {
            panic!("checkBool not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });
        println!("\n=== checkBool ===");
        println!("  intra_paths: {}, feasible: {}, infeasible: {}",
            cb.intra_paths, cb.feasible_paths, cb.infeasible_paths);
        for (i, path) in cb.paths.iter().enumerate() {
            println!("  Path #{i} feasible={}", path.feasible);
        }
        // One path should be infeasible: flag=true then !flag
        assert!(cb.infeasible_paths >= 1,
            "checkBool should have at least 1 infeasible path (flag && !flag), got {}", cb.infeasible_paths);

        let nb = results.get("FeasBoolNarrow.negatedBool").unwrap_or_else(|| {
            panic!("negatedBool not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });
        println!("\n=== negatedBool ===");
        println!("  infeasible: {}", nb.infeasible_paths);
        assert!(nb.infeasible_paths >= 1,
            "negatedBool should have at least 1 infeasible path (!flag && flag), got {}", nb.infeasible_paths);
    }

    #[test]
    fn test_feas_equality_then_comparison() {
        // FeasEqThenCmp.exactMatch: x==10 then x>20 → infeasible
        let results = load_and_analyze("test_data/FeasEqThenCmp.json");

        let em = results.get("FeasEqThenCmp.exactMatch").unwrap_or_else(|| {
            panic!("exactMatch not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });
        println!("\n=== exactMatch ===");
        println!("  intra_paths: {}, feasible: {}, infeasible: {}",
            em.intra_paths, em.feasible_paths, em.infeasible_paths);
        for (i, path) in em.paths.iter().enumerate() {
            println!("  Path #{i} feasible={}", path.feasible);
        }
        assert!(em.infeasible_paths >= 1,
            "exactMatch should prune x==10 && x>20 as infeasible, got {}", em.infeasible_paths);

        let et = results.get("FeasEqThenCmp.exactThenLt").unwrap_or_else(|| {
            panic!("exactThenLt not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });
        println!("\n=== exactThenLt ===");
        println!("  infeasible: {}", et.infeasible_paths);
        assert!(et.infeasible_paths >= 1,
            "exactThenLt should prune x==50 && x<30 as infeasible, got {}", et.infeasible_paths);
    }

    #[test]
    fn test_feas_range_narrowing() {
        // FeasRangeNarrow.rangeCheck: x in [10,20] then x>30 → infeasible
        let results = load_and_analyze("test_data/FeasRangeNarrow.json");

        let rc = results.get("FeasRangeNarrow.rangeCheck").unwrap_or_else(|| {
            panic!("rangeCheck not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });
        println!("\n=== rangeCheck ===");
        println!("  intra_paths: {}, feasible: {}, infeasible: {}",
            rc.intra_paths, rc.feasible_paths, rc.infeasible_paths);
        for (i, path) in rc.paths.iter().enumerate() {
            println!("  Path #{i} feasible={}", path.feasible);
        }
        assert!(rc.infeasible_paths >= 1,
            "rangeCheck should prune x in [10,20] && x>30 as infeasible, got {}", rc.infeasible_paths);

        let tr = results.get("FeasRangeNarrow.tightRange").unwrap_or_else(|| {
            panic!("tightRange not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });
        println!("\n=== tightRange ===");
        println!("  infeasible: {}", tr.infeasible_paths);
        assert!(tr.infeasible_paths >= 1,
            "tightRange should prune x==100 && x>100 as infeasible, got {}", tr.infeasible_paths);
    }

    #[test]
    fn test_feas_multi_field() {
        // FeasMultiField.multiField: age>100 && balance>1000, then age<50 → infeasible
        let results = load_and_analyze("test_data/FeasMultiField.json");

        let mf = results.get("FeasMultiField.multiField").unwrap_or_else(|| {
            panic!("multiField not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });
        println!("\n=== multiField ===");
        println!("  intra_paths: {}, feasible: {}, infeasible: {}",
            mf.intra_paths, mf.feasible_paths, mf.infeasible_paths);
        for (i, path) in mf.paths.iter().enumerate() {
            println!("  Path #{i} feasible={}", path.feasible);
        }
        assert!(mf.infeasible_paths >= 1,
            "multiField should prune age>100 && age<50 as infeasible, got {}", mf.infeasible_paths);
    }

    #[test]
    fn test_feas_assign_then_compare() {
        // FeasAssignCmp.assignThenCompare: y=x, y==5, y>10 → infeasible
        let results = load_and_analyze("test_data/FeasAssignCmp.json");

        let atc = results.get("FeasAssignCmp.assignThenCompare").unwrap_or_else(|| {
            panic!("assignThenCompare not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });
        println!("\n=== assignThenCompare ===");
        println!("  intra_paths: {}, feasible: {}, infeasible: {}",
            atc.intra_paths, atc.feasible_paths, atc.infeasible_paths);
        for (i, path) in atc.paths.iter().enumerate() {
            println!("  Path #{i} feasible={}", path.feasible);
        }
        assert!(atc.infeasible_paths >= 1,
            "assignThenCompare should prune y==5 && y>10 as infeasible, got {}", atc.infeasible_paths);
    }

    #[test]
    fn test_feas_chained_comparisons() {
        // FeasChainedCmp.chainedNarrow: x>10, x<20, x>25 → infeasible
        let results = load_and_analyze("test_data/FeasChainedCmp.json");

        let cn = results.get("FeasChainedCmp.chainedNarrow").unwrap_or_else(|| {
            panic!("chainedNarrow not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });
        println!("\n=== chainedNarrow ===");
        println!("  intra_paths: {}, feasible: {}, infeasible: {}",
            cn.intra_paths, cn.feasible_paths, cn.infeasible_paths);
        for (i, path) in cn.paths.iter().enumerate() {
            println!("  Path #{i} feasible={}", path.feasible);
        }
        assert!(cn.infeasible_paths >= 1,
            "chainedNarrow should prune x in [11,19] && x>25 as infeasible, got {}", cn.infeasible_paths);

        let sg = results.get("FeasChainedCmp.sequentialGuards").unwrap_or_else(|| {
            panic!("sequentialGuards not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });
        println!("\n=== sequentialGuards ===");
        println!("  intra_paths: {}, feasible: {}, infeasible: {}",
            sg.intra_paths, sg.feasible_paths, sg.infeasible_paths);
        // All 4 paths should be feasible (no contradictions)
        assert_eq!(sg.infeasible_paths, 0,
            "sequentialGuards should have 0 infeasible paths (all ranges are valid), got {}", sg.infeasible_paths);
    }

    #[test]
    fn test_feas_gt_lt_combo() {
        // FeasGtLtCombo: various > then < contradictions
        let results = load_and_analyze("test_data/FeasGtLtCombo.json");

        let gl = results.get("FeasGtLtCombo.gtThenLt").unwrap_or_else(|| {
            panic!("gtThenLt not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });
        println!("\n=== gtThenLt ===");
        println!("  infeasible: {}", gl.infeasible_paths);
        assert!(gl.infeasible_paths >= 1,
            "gtThenLt should prune x>100 && x<50, got {}", gl.infeasible_paths);

        let lg = results.get("FeasGtLtCombo.ltThenGt").unwrap_or_else(|| {
            panic!("ltThenGt not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });
        println!("\n=== ltThenGt ===");
        println!("  infeasible: {}", lg.infeasible_paths);
        assert!(lg.infeasible_paths >= 1,
            "ltThenGt should prune x<10 && x>20, got {}", lg.infeasible_paths);

        let gel = results.get("FeasGtLtCombo.geqThenLt").unwrap_or_else(|| {
            panic!("geqThenLt not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });
        println!("\n=== geqThenLt ===");
        println!("  infeasible: {}", gel.infeasible_paths);
        assert!(gel.infeasible_paths >= 1,
            "geqThenLt should prune x>=50 && x<50, got {}", gel.infeasible_paths);
    }

    #[test]
    fn test_feas_struct_bool_combined() {
        // FeasStructBool.checkConfig: bool + comparison narrowing
        let results = load_and_analyze("test_data/FeasStructBool.json");

        let cc = results.get("FeasStructBool.checkConfig").unwrap_or_else(|| {
            panic!("checkConfig not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });
        println!("\n=== checkConfig ===");
        println!("  intra_paths: {}, feasible: {}, infeasible: {}",
            cc.intra_paths, cc.feasible_paths, cc.infeasible_paths);
        for (i, path) in cc.paths.iter().enumerate() {
            println!("  Path #{i} feasible={}", path.feasible);
        }
        // At least 1 infeasible: enabled=true then !enabled
        // And: threshold>200 then threshold<100
        assert!(cc.infeasible_paths >= 1,
            "checkConfig should have at least 1 infeasible path, got {}", cc.infeasible_paths);
    }

    // Include auto-generated feasibility tests (1570 contracts)
    include!("../test_data/generated_feas_tests.rs");

    #[test]
    fn test_feas_all_feasible() {
        // FeasAllFeasible: all paths should be feasible
        let results = load_and_analyze("test_data/FeasAllFeasible.json");

        let nc = results.get("FeasAllFeasible.noContradiction").unwrap_or_else(|| {
            panic!("noContradiction not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });
        println!("\n=== noContradiction ===");
        println!("  intra_paths: {}, feasible: {}, infeasible: {}",
            nc.intra_paths, nc.feasible_paths, nc.infeasible_paths);
        assert_eq!(nc.infeasible_paths, 0,
            "noContradiction should have 0 infeasible paths, got {}", nc.infeasible_paths);
        assert_eq!(nc.feasible_paths, 3,
            "noContradiction should have 3 feasible paths");

        let bb = results.get("FeasAllFeasible.boolBranches").unwrap_or_else(|| {
            panic!("boolBranches not found. Available: {:?}", results.keys().collect::<Vec<_>>());
        });
        println!("\n=== boolBranches ===");
        println!("  intra_paths: {}, feasible: {}, infeasible: {}",
            bb.intra_paths, bb.feasible_paths, bb.infeasible_paths);
        assert_eq!(bb.infeasible_paths, 0,
            "boolBranches should have 0 infeasible paths, got {}", bb.infeasible_paths);
    }
}
