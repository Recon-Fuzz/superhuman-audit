use std::collections::HashSet;

use solc_ast_rs::ast::constants::{
    ContractKind, FunctionCallKind, FunctionKind, FunctionStateMutability, FunctionVisibility,
};
use solc_ast_rs::ast::context::ASTContext;
use solc_ast_rs::ast::nodes::ASTNode;
use solc_ast_rs::NodeId;

/// Information about a harness function parameter.
#[derive(Debug, Clone)]
pub struct ParamInfo {
    pub name: String,
    pub type_string: String,
    pub node_id: NodeId,
}

/// Information about a function in the harness.
#[derive(Debug, Clone)]
pub struct FnInfo {
    pub name: String,
    pub node_id: NodeId,
    pub selector: Option<[u8; 4]>,
    pub params: Vec<ParamInfo>,
}

/// An action function (state-changing, callable by the fuzzer).
#[derive(Debug, Clone)]
pub struct ActionFn {
    pub info: FnInfo,
    pub is_payable: bool,
}

/// An invariant function (checked after every transition).
#[derive(Debug, Clone)]
pub struct InvariantFn {
    pub info: FnInfo,
}

/// An optimization function (view, returns uint256 — fuzzer maximizes).
#[derive(Debug, Clone)]
pub struct OptimizeFn {
    pub info: FnInfo,
}

/// A contract deployed in setUp() via `new ContractName(...)`.
#[derive(Debug, Clone)]
pub struct DeployInfo {
    pub contract_name: String,
    /// The referenced declaration ID of the contract (if resolvable).
    pub contract_id: Option<NodeId>,
    /// The FunctionCall node ID of the `new X(...)` expression.
    pub call_node_id: NodeId,
}

/// State variable info for reference tracking.
#[derive(Debug, Clone)]
pub struct StateVarInfo {
    pub name: String,
    pub type_string: String,
    pub node_id: NodeId,
}

/// Full harness information extracted from AST.
#[derive(Debug, Clone)]
pub struct HarnessInfo {
    pub contract_name: String,
    pub contract_id: NodeId,
    pub setup_fn: Option<FnInfo>,
    pub action_fns: Vec<ActionFn>,
    pub invariant_fns: Vec<InvariantFn>,
    pub optimize_fns: Vec<OptimizeFn>,
    pub deployed_contracts: Vec<DeployInfo>,
    pub state_vars: Vec<StateVarInfo>,
    pub has_receive: bool,
    pub has_fallback: bool,
}

/// Check if a contract name looks like a harness/test contract.
pub fn is_harness_contract(name: &str) -> bool {
    name.ends_with("Test")
        || name.ends_with("Harness")
        || name.ends_with("Invariant")
        || name.ends_with("Tester")
        || name.starts_with("Test")
        || name.starts_with("Invariant")
        || name.starts_with("Crytic")
}

/// Names of framework contracts from sol-lib that should not be treated as harnesses.
const FRAMEWORK_CONTRACTS: &[&str] = &[
    "Asserts", "CryticAsserts", "BaseSetup", "BaseProperties",
    "BaseTargetFunctions", "ActorManager", "IHevm",
];

/// Detect all harness contracts in the AST.
pub fn detect_harnesses(ctx: &ASTContext) -> Vec<HarnessInfo> {
    let mut harnesses = Vec::new();

    // Find all SourceUnit nodes first, then walk contracts
    let source_units: Vec<NodeId> = ctx
        .iter()
        .filter_map(|(id, node)| {
            if matches!(node, ASTNode::SourceUnit(_)) {
                Some(*id)
            } else {
                None
            }
        })
        .collect();

    for su_id in source_units {
        if let Some(ASTNode::SourceUnit(su)) = ctx.locate(su_id) {
            for &child_id in &su.children {
                if let Some(ASTNode::ContractDefinition(cd)) = ctx.locate(child_id) {
                    // Skip libraries and interfaces
                    if matches!(cd.kind, ContractKind::Library | ContractKind::Interface) {
                        continue;
                    }
                    // Skip framework contracts from sol-lib
                    if FRAMEWORK_CONTRACTS.contains(&cd.name.as_str()) {
                        continue;
                    }

                    // Detect harness by name pattern or Chimera-style inheritance
                    let is_chimera = inherits_from_any(ctx, cd, &[
                        "CryticAsserts", "BaseTargetFunctions", "BaseProperties",
                    ]);
                    if is_harness_contract(&cd.name) || is_chimera {
                        if let Some(info) = extract_harness_info(ctx, child_id, cd) {
                            harnesses.push(info);
                        }
                    }
                }
            }
        }
    }

    harnesses
}

/// Extract harness info from a contract definition.
/// Walks the contract's own children AND inherited functions from base contracts
/// (via linearized_base_contracts) to support Chimera-style inheritance chains.
fn extract_harness_info(
    ctx: &ASTContext,
    contract_id: NodeId,
    cd: &solc_ast_rs::ast::nodes::ContractDefinition,
) -> Option<HarnessInfo> {
    let mut info = HarnessInfo {
        contract_name: cd.name.clone(),
        contract_id,
        setup_fn: None,
        action_fns: Vec::new(),
        invariant_fns: Vec::new(),
        optimize_fns: Vec::new(),
        deployed_contracts: Vec::new(),
        state_vars: Vec::new(),
        has_receive: false,
        has_fallback: false,
    };

    // Track seen function names to avoid duplicates from overrides.
    // We process the leaf contract first, then walk bases in linearization order,
    // so the most-derived version is kept.
    let mut seen_fn_names: HashSet<String> = HashSet::new();

    // Process the leaf contract's own children first
    extract_from_children(ctx, &cd.children, &mut info, &mut seen_fn_names);

    // Walk base contracts (linearized_base_contracts includes self, skip it)
    for &base_id in &cd.linearized_base_contracts {
        if base_id == contract_id {
            continue;
        }
        if let Some(ASTNode::ContractDefinition(base_cd)) = ctx.locate(base_id) {
            // Skip framework contracts from sol-lib
            if FRAMEWORK_CONTRACTS.contains(&base_cd.name.as_str()) {
                continue;
            }
            extract_from_children(ctx, &base_cd.children, &mut info, &mut seen_fn_names);
        }
    }

    Some(info)
}

/// Extract functions and state variables from a list of contract children.
/// Skips functions whose names are already in `seen_fn_names`.
fn extract_from_children(
    ctx: &ASTContext,
    children: &[NodeId],
    info: &mut HarnessInfo,
    seen_fn_names: &mut HashSet<String>,
) {
    for &child_id in children {
        match ctx.locate(child_id) {
            Some(ASTNode::FunctionDefinition(fd)) => {
                match fd.kind {
                    FunctionKind::Constructor => {
                        // Skip constructors
                    }
                    FunctionKind::Receive => {
                        info.has_receive = true;
                    }
                    FunctionKind::Fallback => {
                        info.has_fallback = true;
                    }
                    FunctionKind::Function | FunctionKind::Free => {
                        // Skip if we already have a more-derived version
                        if seen_fn_names.contains(&fd.name) {
                            continue;
                        }
                        seen_fn_names.insert(fd.name.clone());

                        if fd.name == "setUp" || fd.name == "setup" {
                            // Detect deployed contracts from setUp/setup body
                            if let Some(body_id) = fd.body {
                                if info.deployed_contracts.is_empty() {
                                    info.deployed_contracts = detect_deploys(ctx, body_id);
                                }
                            }
                            // Only set setup_fn if it's externally callable
                            if matches!(
                                fd.visibility,
                                FunctionVisibility::Public | FunctionVisibility::External
                            ) {
                                let fn_info = extract_fn_info(ctx, child_id, fd);
                                info.setup_fn = Some(fn_info);
                            }
                        } else if fd.name.starts_with("invariant_") || fd.name.starts_with("invariant") && fd.name.len() > 9 {
                            let fn_info = extract_fn_info(ctx, child_id, fd);
                            info.invariant_fns.push(InvariantFn { info: fn_info });
                        } else if fd.name.starts_with("optimize_") {
                            // Optimization targets: view functions returning uint256
                            if matches!(
                                fd.state_mutability,
                                FunctionStateMutability::View | FunctionStateMutability::Pure
                            ) {
                                let fn_info = extract_fn_info(ctx, child_id, fd);
                                info.optimize_fns.push(OptimizeFn { info: fn_info });
                            }
                        } else if is_action_function(fd) {
                            let fn_info = extract_fn_info(ctx, child_id, fd);
                            info.action_fns.push(ActionFn {
                                is_payable: fd.state_mutability == FunctionStateMutability::Payable,
                                info: fn_info,
                            });
                        }
                    }
                }
            }
            Some(ASTNode::VariableDeclaration(vd)) => {
                if vd.state_variable {
                    info.state_vars.push(StateVarInfo {
                        name: vd.name.clone(),
                        type_string: vd.type_string.clone(),
                        node_id: child_id,
                    });
                }
            }
            _ => {}
        }
    }
}

/// Check if a contract inherits from any of the given base contract names.
/// Uses linearized_base_contracts which contains ContractDefinition NodeIds.
fn inherits_from_any(
    ctx: &ASTContext,
    cd: &solc_ast_rs::ast::nodes::ContractDefinition,
    base_names: &[&str],
) -> bool {
    for &base_id in &cd.linearized_base_contracts {
        if let Some(ASTNode::ContractDefinition(base_cd)) = ctx.locate(base_id) {
            if base_names.iter().any(|bn| base_cd.name == *bn) {
                return true;
            }
        }
    }
    false
}

/// Check if a function should be treated as an action (state-changing, externally callable).
fn is_action_function(
    fd: &solc_ast_rs::ast::nodes::FunctionDefinition,
) -> bool {
    // Must be public or external
    if !matches!(
        fd.visibility,
        FunctionVisibility::Public | FunctionVisibility::External
    ) {
        return false;
    }

    // Must not be view or pure
    if matches!(
        fd.state_mutability,
        FunctionStateMutability::View | FunctionStateMutability::Pure | FunctionStateMutability::Constant
    ) {
        return false;
    }

    // Must have a body
    if fd.body.is_none() {
        return false;
    }

    true
}

/// Extract function info (name, selector, params).
fn extract_fn_info(
    ctx: &ASTContext,
    fn_id: NodeId,
    fd: &solc_ast_rs::ast::nodes::FunctionDefinition,
) -> FnInfo {
    let mut params = Vec::new();

    if let Some(ASTNode::ParameterList(pl)) = ctx.locate(fd.parameters) {
        for &param_id in &pl.parameters {
            if let Some(ASTNode::VariableDeclaration(vd)) = ctx.locate(param_id) {
                params.push(ParamInfo {
                    name: vd.name.clone(),
                    type_string: vd.type_string.clone(),
                    node_id: param_id,
                });
            }
        }
    }

    FnInfo {
        name: fd.name.clone(),
        node_id: fn_id,
        selector: fd.selector,
        params,
    }
}

/// Detect `new ContractName(...)` calls in a function body.
fn detect_deploys(ctx: &ASTContext, body_id: NodeId) -> Vec<DeployInfo> {
    let mut deploys = Vec::new();

    ctx.walk(body_id, &mut |node| {
        if let ASTNode::FunctionCall(fc) = node {
            if fc.kind == FunctionCallKind::FunctionCall {
                // Check if the expression is a NewExpression
                if let Some(ASTNode::NewExpression(ne)) = ctx.locate(fc.expression) {
                    // Get the type name being constructed
                    if let Some(ASTNode::UserDefinedTypeName(udt)) = ctx.locate(ne.type_name) {
                        let contract_name = udt
                            .name
                            .clone()
                            .unwrap_or_else(|| {
                                // Try to resolve from path
                                if let Some(path_id) = udt.path {
                                    if let Some(ASTNode::IdentifierPath(ip)) = ctx.locate(path_id) {
                                        return ip.name.clone();
                                    }
                                }
                                String::new()
                            });

                        if !contract_name.is_empty() {
                            deploys.push(DeployInfo {
                                contract_name,
                                contract_id: Some(udt.referenced_declaration),
                                call_node_id: fc.base.id,
                            });
                        }
                    }
                }
            }
        }
    });

    deploys
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_harness_contract() {
        assert!(is_harness_contract("MyTokenTest"));
        assert!(is_harness_contract("VaultHarness"));
        assert!(is_harness_contract("InvariantLending"));
        assert!(is_harness_contract("TestToken"));
        assert!(is_harness_contract("CryticTester"));
        assert!(is_harness_contract("MyVaultTester"));
        assert!(!is_harness_contract("MyToken"));
        assert!(!is_harness_contract("ERC20"));
    }
}
