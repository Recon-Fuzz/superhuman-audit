use std::path::Path;

use recon_transpile::harness::detect_harnesses;
use recon_transpile::scaffold::{find_build_info, parse_build_info};
use recon_transpile::strategies::strategy_for_type;
use recon_transpile::template;

const FOUNDRY_ROOT: &str = "/tmp/recon-test-project";

/// Path to the defi-bugs test project (Chimera-style harnesses).
const DEFI_BUGS_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/test_projects/defi-bugs");

fn has_test_project() -> bool {
    Path::new(FOUNDRY_ROOT)
        .join("out")
        .join("build-info")
        .exists()
}

fn has_defi_bugs_project() -> bool {
    Path::new(DEFI_BUGS_ROOT)
        .join("out")
        .join("build-info")
        .exists()
}

#[test]
fn test_find_build_info() {
    if !has_test_project() {
        eprintln!("Skipping: no test project at {}", FOUNDRY_ROOT);
        return;
    }
    let path = find_build_info(Path::new(FOUNDRY_ROOT));
    assert!(path.is_ok(), "Failed to find build-info: {:?}", path.err());
    let path = path.unwrap();
    assert!(path.exists());
    assert!(path.extension().unwrap() == "json");
}

#[test]
fn test_parse_build_info() {
    if !has_test_project() {
        eprintln!("Skipping: no test project at {}", FOUNDRY_ROOT);
        return;
    }
    let path = find_build_info(Path::new(FOUNDRY_ROOT)).unwrap();
    let result = parse_build_info(&path);
    assert!(
        result.is_ok(),
        "Failed to parse build-info: {:?}",
        result.err()
    );
    let (_ctx, source_units) = result.unwrap();
    assert!(!source_units.is_empty(), "No source units found");
    eprintln!("Parsed {} source units", source_units.len());
}

#[test]
fn test_detect_harness() {
    if !has_test_project() {
        eprintln!("Skipping: no test project at {}", FOUNDRY_ROOT);
        return;
    }
    let path = find_build_info(Path::new(FOUNDRY_ROOT)).unwrap();
    let (ctx, _) = parse_build_info(&path).unwrap();

    let harnesses = detect_harnesses(&ctx);
    eprintln!("Found {} harness contracts", harnesses.len());

    // Should find SimpleTokenTest
    let token_harness = harnesses
        .iter()
        .find(|h| h.contract_name == "SimpleTokenTest");
    assert!(
        token_harness.is_some(),
        "Expected to find SimpleTokenTest harness. Found: {:?}",
        harnesses
            .iter()
            .map(|h| &h.contract_name)
            .collect::<Vec<_>>()
    );

    let harness = token_harness.unwrap();
    eprintln!("Harness: {}", harness.contract_name);
    eprintln!("  setUp: {:?}", harness.setup_fn.as_ref().map(|f| &f.name));
    eprintln!(
        "  Actions: {:?}",
        harness
            .action_fns
            .iter()
            .map(|a| &a.info.name)
            .collect::<Vec<_>>()
    );
    eprintln!(
        "  Invariants: {:?}",
        harness
            .invariant_fns
            .iter()
            .map(|i| &i.info.name)
            .collect::<Vec<_>>()
    );
    eprintln!(
        "  Deployed: {:?}",
        harness
            .deployed_contracts
            .iter()
            .map(|d| &d.contract_name)
            .collect::<Vec<_>>()
    );
    eprintln!(
        "  State vars: {:?}",
        harness
            .state_vars
            .iter()
            .map(|s| &s.name)
            .collect::<Vec<_>>()
    );

    // Verify setUp found
    assert!(harness.setup_fn.is_some(), "Expected setUp function");
    assert_eq!(harness.setup_fn.as_ref().unwrap().name, "setUp");

    // Verify action functions
    let action_names: Vec<&str> = harness
        .action_fns
        .iter()
        .map(|a| a.info.name.as_str())
        .collect();
    assert!(
        action_names.contains(&"doTransfer"),
        "Expected doTransfer action"
    );
    assert!(
        action_names.contains(&"doApprove"),
        "Expected doApprove action"
    );
    assert!(action_names.contains(&"doMint"), "Expected doMint action");
    assert!(action_names.contains(&"doBurn"), "Expected doBurn action");

    // Verify invariant functions
    let inv_names: Vec<&str> = harness
        .invariant_fns
        .iter()
        .map(|i| i.info.name.as_str())
        .collect();
    assert!(
        inv_names.contains(&"invariant_totalSupplyMatchesBalances"),
        "Expected invariant_totalSupplyMatchesBalances"
    );
    assert!(
        inv_names.contains(&"invariant_tokenNotDestroyed"),
        "Expected invariant_tokenNotDestroyed"
    );

    // Verify deployed contracts
    let deploy_names: Vec<&str> = harness
        .deployed_contracts
        .iter()
        .map(|d| d.contract_name.as_str())
        .collect();
    assert!(
        deploy_names.contains(&"SimpleToken"),
        "Expected SimpleToken deployment in setUp"
    );
}

#[test]
fn test_detect_chimera_harness() {
    if !has_defi_bugs_project() {
        eprintln!("Skipping: no defi-bugs project at {}", DEFI_BUGS_ROOT);
        return;
    }
    let path = find_build_info(Path::new(DEFI_BUGS_ROOT)).unwrap();
    let (ctx, _) = parse_build_info(&path).unwrap();

    let harnesses = detect_harnesses(&ctx);

    // Should find VaultInflationTest (Chimera-style with inherited functions)
    let vault_harness = harnesses
        .iter()
        .find(|h| h.contract_name == "VaultInflationTest");
    assert!(
        vault_harness.is_some(),
        "Expected to find VaultInflationTest harness. Found: {:?}",
        harnesses
            .iter()
            .map(|h| &h.contract_name)
            .collect::<Vec<_>>()
    );

    let harness = vault_harness.unwrap();
    eprintln!("Harness: {}", harness.contract_name);
    eprintln!("  setUp: {:?}", harness.setup_fn.as_ref().map(|f| &f.name));
    eprintln!(
        "  Actions: {:?}",
        harness
            .action_fns
            .iter()
            .map(|a| &a.info.name)
            .collect::<Vec<_>>()
    );
    eprintln!(
        "  Invariants: {:?}",
        harness
            .invariant_fns
            .iter()
            .map(|i| &i.info.name)
            .collect::<Vec<_>>()
    );
    eprintln!(
        "  Deployed: {:?}",
        harness
            .deployed_contracts
            .iter()
            .map(|d| &d.contract_name)
            .collect::<Vec<_>>()
    );

    // Chimera pattern: setup() is internal, so setup_fn should be None
    assert!(
        harness.setup_fn.is_none(),
        "Chimera harness setup() is internal — setup_fn should be None"
    );

    // Verify inherited action functions from TargetFunctions
    let action_names: Vec<&str> = harness
        .action_fns
        .iter()
        .map(|a| a.info.name.as_str())
        .collect();
    assert!(
        action_names.contains(&"target_deposit"),
        "Expected target_deposit action, got: {:?}",
        action_names
    );
    assert!(
        action_names.contains(&"target_donate"),
        "Expected target_donate action, got: {:?}",
        action_names
    );

    // Verify inherited invariant function from Properties
    let inv_names: Vec<&str> = harness
        .invariant_fns
        .iter()
        .map(|i| i.info.name.as_str())
        .collect();
    assert!(
        inv_names.contains(&"invariant_noZeroShareDeposit"),
        "Expected invariant_noZeroShareDeposit, got: {:?}",
        inv_names
    );

    // Verify deployed contracts from inherited setup() body
    let deploy_names: Vec<&str> = harness
        .deployed_contracts
        .iter()
        .map(|d| d.contract_name.as_str())
        .collect();
    assert!(
        deploy_names.contains(&"SimpleToken"),
        "Expected SimpleToken deployment from inherited setup(), got: {:?}",
        deploy_names
    );
    assert!(
        deploy_names.contains(&"BuggyVault"),
        "Expected BuggyVault deployment from inherited setup(), got: {:?}",
        deploy_names
    );
}

#[test]
fn test_gen_harness_test_file() {
    if !has_test_project() {
        eprintln!("Skipping: no test project at {}", FOUNDRY_ROOT);
        return;
    }
    let path = find_build_info(Path::new(FOUNDRY_ROOT)).unwrap();
    let (ctx, _) = parse_build_info(&path).unwrap();

    let harnesses = detect_harnesses(&ctx);
    let harness = harnesses
        .iter()
        .find(|h| h.contract_name == "SimpleTokenTest")
        .unwrap();

    let test_file = template::gen_harness_test_file(harness, 3, "recon-simpletokentest");
    eprintln!("Generated test file ({} bytes):\n", test_file.len());
    // Print first 100 lines
    for (i, line) in test_file.lines().enumerate() {
        if i > 100 {
            eprintln!("  ... ({} more lines)", test_file.lines().count() - i);
            break;
        }
        eprintln!("  {}", line);
    }

    // Verify key content
    assert!(
        test_file.contains("enum Transition"),
        "Expected Transition enum"
    );
    assert!(
        test_file.contains("ActionDoTransfer"),
        "Expected ActionDoTransfer variant"
    );
    assert!(
        test_file.contains("ActionDoApprove"),
        "Expected ActionDoApprove variant"
    );
    assert!(
        test_file.contains("ActionDoMint"),
        "Expected ActionDoMint variant"
    );
    assert!(
        test_file.contains("ActionDoBurn"),
        "Expected ActionDoBurn variant"
    );
    assert!(
        test_file.contains("ReferenceStateMachine"),
        "Expected ReferenceStateMachine impl"
    );
    assert!(
        test_file.contains("StateMachineTest"),
        "Expected StateMachineTest impl"
    );
    assert!(
        test_file.contains("check_invariants"),
        "Expected check_invariants"
    );
    assert!(
        test_file.contains("prop_state_machine!"),
        "Expected prop_state_machine! macro"
    );
    assert!(
        test_file.contains("SimpleTokenTest"),
        "Expected SimpleTokenTest references"
    );
}

#[test]
fn test_strategy_for_action_params() {
    if !has_test_project() {
        eprintln!("Skipping: no test project at {}", FOUNDRY_ROOT);
        return;
    }
    let path = find_build_info(Path::new(FOUNDRY_ROOT)).unwrap();
    let (ctx, _) = parse_build_info(&path).unwrap();

    let harnesses = detect_harnesses(&ctx);
    let harness = harnesses
        .iter()
        .find(|h| h.contract_name == "SimpleTokenTest")
        .unwrap();

    // Check that strategy generation works for all action params
    for action in &harness.action_fns {
        for param in &action.info.params {
            let strat = strategy_for_type(&param.type_string);
            eprintln!(
                "  {}.{}: {} -> {:?}",
                action.info.name, param.name, param.type_string, strat
            );
        }
    }
}
