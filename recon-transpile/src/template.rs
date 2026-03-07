use crate::harness::{FnInfo, HarnessInfo};
use crate::strategies::{strategy_for_type, strategy_to_code};
use heck::ToSnakeCase;

/// Generate the Cargo.toml for the output crate.
pub fn gen_cargo_toml(crate_name: &str, workspace_root: &str) -> String {
    format!(
        r#"[package]
name = "{crate_name}"
version = "0.1.0"
edition = "2021"

[workspace]

[dependencies]
sol-sym-engine = {{ path = "{workspace_root}/sol-sym-engine" }}
recon-transpile = {{ path = "{workspace_root}/recon-transpile" }}
rt-macros = {{ path = "{workspace_root}/rt-macros" }}
alloy-primitives = {{ version = "1", features = ["serde"] }}
serde = {{ version = "1", features = ["derive"] }}
serde_json = "1"
indexmap = {{ version = "2", features = ["serde"] }}
proptest = "1"
proptest-state-machine = "0.7"
"#,
        crate_name = crate_name,
        workspace_root = workspace_root,
    )
}

/// Generate the src/lib.rs content for the output crate.
pub fn gen_lib_rs() -> &'static str {
    r#"#![allow(unused_variables, unused_mut, unused_imports, unused_assignments, unused_must_use, unreachable_code, non_snake_case, dead_code, non_camel_case_types, non_upper_case_globals, ambiguous_glob_reexports)]
pub use sol_sym_engine::value::Value;
pub use sol_sym_engine::context::{ExecCtx, ArithMode, ArithGuard};
pub use sol_sym_engine::errors::{Revert, EngineResult};
pub use sol_sym_engine::arithmetic;
pub use sol_sym_engine::comparison;
pub use sol_sym_engine::bitwise;
pub use sol_sym_engine::cast;
pub use sol_sym_engine::events;
pub use sol_sym_engine::calls;
pub use sol_sym_engine::abi;
pub use sol_sym_engine::array;
pub use sol_sym_engine::mapping;
pub use sol_sym_engine::yul_ops;
pub use alloy_primitives::{U256, I256, keccak256};
pub use indexmap::IndexMap;
pub use sol_sym_engine::value::IntoValue;
pub use sol_sym_engine::{fn_guard, unchecked, yul_hex, sol_struct, revert};
pub use recon_transpile::dsl::{CallBuilder, TypedCallBuilder, DeployBuilder, CreateBuilder, DeployTarget, ContractApi, Constructable, AddressExt, ExecCtxDeploy, deploy, rt_contract};
pub mod contracts;
"#
}

/// Generate the Transition enum for the harness.
pub fn gen_transition_enum(harness: &HarnessInfo) -> String {
    let mut variants = String::new();
    for action in &harness.action_fns {
        let variant_name = action_variant_name(&action.info.name);
        variants.push_str(&format!("    {} {{\n", variant_name));
        variants.push_str("        time_delta_secs: u32,\n");
        variants.push_str("        msg_value: U256,\n");
        variants.push_str("        caller: Address,\n");
        for param in &action.info.params {
            let field_name = param.name.to_snake_case();
            variants.push_str(&format!("        {}: Value,\n", field_name));
        }
        variants.push_str("    },\n");
    }

    format!(
        r#"#[derive(Debug, Clone)]
pub enum Transition {{
{variants}}}
"#,
        variants = variants,
    )
}

/// Generate the strategies function (transitions).
pub fn gen_transitions_strategy(harness: &HarnessInfo) -> String {
    let mut branches = Vec::new();

    for action in &harness.action_fns {
        let variant_name = action_variant_name(&action.info.name);
        let mut strat_params = Vec::new();
        let mut param_names = Vec::new();

        // Time delta strategy: 30% no delay, 70% various time jumps
        strat_params.push("prop_oneof![3 => Just(0u32), 2 => (1u32..3600), 2 => (3600u32..86400), 2 => (86400u32..604800), 1 => (604800u32..2592000)].boxed()".to_string());
        param_names.push("time_delta_secs".to_string());

        // Msg value strategy: zero for non-payable, fuzzed ETH amounts for payable
        if action.is_payable {
            strat_params.push("prop_oneof![2 => Just(U256::ZERO), 3 => (1u64..10_000_000_000_000_000_000u64).prop_map(U256::from)].boxed()".to_string());
        } else {
            strat_params.push("Just(U256::ZERO)".to_string());
        }
        param_names.push("msg_value".to_string());

        // Caller strategy
        strat_params.push("prop::sample::select(actors.clone())".to_string());
        param_names.push("caller".to_string());

        for param in &action.info.params {
            let strat = strategy_for_type(&param.type_string);
            let code = strategy_to_code(&strat, "address_pool");
            strat_params.push(code);
            param_names.push(param.name.to_snake_case());
        }

        let tuple_strat = format!("({})", strat_params.join(", "));
        let destructure = format!("({})", param_names.join(", "));
        let fields: Vec<String> = param_names.iter().map(|n| format!("{n}")).collect();
        let construct = format!(
            "Transition::{} {{ {} }}",
            variant_name,
            fields.join(", ")
        );

        branches.push(format!(
            "            {tuple_strat}.prop_map(|{destructure}| {construct})"
        ));
    }

    if branches.is_empty() {
        return "// No action functions found\n".to_string();
    }

    let branch_list = branches.join(",\n");

    format!(
        r#"pub fn transition_strategy(
    actors: &[Address],
    address_pool: &[Address],
) -> BoxedStrategy<Transition> {{
    let actors = actors.to_vec();
    let address_pool = address_pool.to_vec();
    prop_oneof![
{branch_list}
    ].boxed()
}}
"#,
    )
}

/// Generate the RefState struct.
pub fn gen_ref_state(_harness: &HarnessInfo) -> String {
    format!(
        r#"#[derive(Debug, Clone)]
pub struct RefState {{
    pub step_count: usize,
    pub actor_addresses: Vec<Address>,
}}
"#
    )
}

/// Generate the ReferenceStateMachine impl.
pub fn gen_reference_state_machine(_harness: &HarnessInfo, num_actors: usize) -> String {
    format!(
        r#"impl ReferenceStateMachine for RefState {{
    type State = RefState;
    type Transition = Transition;

    fn init_state() -> BoxedStrategy<Self::State> {{
        Just(RefState {{
            step_count: 0,
            actor_addresses: vec![
                {actor_addrs}
            ],
        }}).boxed()
    }}

    fn transitions(state: &Self::State) -> BoxedStrategy<Self::Transition> {{
        let address_pool = state.actor_addresses.clone();
        transition_strategy(&state.actor_addresses, &address_pool)
    }}

    fn apply(mut state: Self::State, _transition: &Self::Transition) -> Self::State {{
        state.step_count += 1;
        state
    }}

    fn preconditions(_state: &Self::State, _transition: &Self::Transition) -> bool {{
        true
    }}
}}
"#,
        actor_addrs = (0..num_actors)
            .map(|i| {
                let mut bytes = [0u8; 20];
                bytes[0] = 0xAC;
                let idx_bytes = (i as u64).to_be_bytes();
                // Build address literal
                format!(
                    "Address::from([{}]),",
                    bytes
                        .iter()
                        .enumerate()
                        .map(|(j, _)| {
                            if j == 0 {
                                "0xAC".to_string()
                            } else if j >= 12 {
                                format!("0x{:02x}", idx_bytes[j - 12])
                            } else {
                                "0x00".to_string()
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })
            .collect::<Vec<_>>()
            .join("\n                "),
    )
}

/// Generate the Sut (System Under Test) struct.
pub fn gen_sut_struct(_harness: &HarnessInfo) -> String {
    format!(
        r#"pub struct Sut {{
    pub world: std::cell::UnsafeCell<World>,
    pub harness_addr: Address,
}}

// SAFETY: We only use UnsafeCell for interior mutability in check_invariants
// which uses snapshot/revert (no actual state change). Single-threaded proptest.
unsafe impl Sync for Sut {{}}
"#
    )
}

/// Generate the StateMachineTest impl.
pub fn gen_state_machine_test(harness: &HarnessInfo) -> String {
    // Generate deploy calls - uses re-exported names from contracts module
    let mut deploy_lines = Vec::new();
    for dep in &harness.deployed_contracts {
        deploy_lines.push(format!(
            "        let {snake}_addr = world.deploy_handler(\"{name}\", Box::new(contracts::{name}::new()), vec![]).expect(\"deploy {name}\");",
            snake = dep.contract_name.to_snake_case(),
            name = dep.contract_name,
        ));
    }

    // Generate the harness deploy
    deploy_lines.push(format!(
        "        let harness_addr = world.deploy_handler(\"{name}\", Box::new(contracts::{name}::new()), vec![]).expect(\"deploy {name}\");",
        name = harness.contract_name,
    ));

    // Generate match arms for apply
    let mut match_arms = Vec::new();
    for action in &harness.action_fns {
        let variant = action_variant_name(&action.info.name);
        let selector = action
            .info
            .selector
            .map(|s| format!("[0x{:02x}, 0x{:02x}, 0x{:02x}, 0x{:02x}]", s[0], s[1], s[2], s[3]))
            .unwrap_or_else(|| {
                // Compute selector from name + param types
                let sig = format!(
                    "{}({})",
                    action.info.name,
                    action
                        .info
                        .params
                        .iter()
                        .map(|p| p.type_string.as_str())
                        .collect::<Vec<_>>()
                        .join(",")
                );
                format!(
                    "sol_sym_engine::abi::function_selector(\"{}\")",
                    sig
                )
            });

        let param_names: Vec<String> = action
            .info
            .params
            .iter()
            .map(|p| p.name.to_snake_case())
            .collect();

        let field_list = std::iter::once("time_delta_secs".to_string())
            .chain(std::iter::once("msg_value".to_string()))
            .chain(std::iter::once("caller".to_string()))
            .chain(param_names.iter().cloned())
            .collect::<Vec<_>>()
            .join(", ");

        let args_vec = if param_names.is_empty() {
            "vec![]".to_string()
        } else {
            format!(
                "vec![{}]",
                param_names
                    .iter()
                    .map(|n| format!("{}.clone()", n))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };

        match_arms.push(format!(
            "            Transition::{variant} {{ {field_list} }} => {{
                if time_delta_secs > 0 {{
                    let ts = world.timestamp();
                    world.warp(ts + U256::from(time_delta_secs));
                    let bn = world.block_number();
                    world.roll(bn + U256::from(time_delta_secs / 12 + 1));
                }}
                let _ = world.call(
                    caller,
                    state.harness_addr,
                    {selector},
                    {args_vec},
                    msg_value,
                );
            }}",
            variant = variant,
            field_list = field_list,
            selector = selector,
            args_vec = args_vec,
        ));
    }

    // Generate invariant checks
    let mut invariant_checks = Vec::new();
    for inv in &harness.invariant_fns {
        let selector = inv
            .info
            .selector
            .map(|s| format!("[0x{:02x}, 0x{:02x}, 0x{:02x}, 0x{:02x}]", s[0], s[1], s[2], s[3]))
            .unwrap_or_else(|| {
                format!(
                    "sol_sym_engine::abi::function_selector(\"{}()\")",
                    inv.info.name
                )
            });

        invariant_checks.push(format!(
            "        {{
            let result = world.call_view(
                world.deployer,
                state.harness_addr,
                {selector},
                vec![],
            );
            assert!(result.is_ok(), \"{name}() failed: {{:?}}\", result.err());
        }}",
            selector = selector,
            name = inv.info.name,
        ));
    }

    let deploys = deploy_lines.join("\n");
    let matches = if match_arms.is_empty() {
        "            // No action functions".to_string()
    } else {
        format!(
            "        match transition {{\n{}\n        }}",
            match_arms.join("\n")
        )
    };
    let invariants = if invariant_checks.is_empty() {
        "        // No invariant functions".to_string()
    } else {
        invariant_checks.join("\n")
    };

    // Setup call — only if there's an externally-callable setUp/setup function.
    let setup_code = if let Some(ref setup_fn) = harness.setup_fn {
        let setup_selector = setup_fn
            .selector
            .map(|s| format!("[0x{:02x}, 0x{:02x}, 0x{:02x}, 0x{:02x}]", s[0], s[1], s[2], s[3]))
            .unwrap_or_else(|| {
                format!(
                    "sol_sym_engine::abi::function_selector(\"{}()\")",
                    setup_fn.name
                )
            });
        format!(
            "        // Call {name}()\n        let setup_sel = {sel};\n        let deployer = world.deployer;\n        let _ = world.call(\n            deployer,\n            harness_addr,\n            setup_sel,\n            vec![],\n            U256::ZERO,\n        );",
            name = setup_fn.name,
            sel = setup_selector
        )
    } else {
        "        // Constructor calls setup() — no external setUp needed".to_string()
    };

    format!(
        r#"impl StateMachineTest for Sut {{
    type SystemUnderTest = Sut;
    type Reference = RefState;

    fn init_test(ref_state: &RefState) -> Self::SystemUnderTest {{
        let mut world = World::new(ref_state.actor_addresses.len());
{deploys}
{setup_code}
        Sut {{ world: std::cell::UnsafeCell::new(world), harness_addr }}
    }}

    fn apply(mut state: Sut, _ref: &RefState, transition: Transition) -> Sut {{
        let world = state.world.get_mut();
{matches}
        state
    }}

    fn check_invariants(state: &Sut, _ref: &RefState) {{
        // SAFETY: call_view uses snapshot/revert, leaving state unchanged.
        // proptest-state-machine requires &self but our engine needs &mut for snapshot.
        let world = unsafe {{ &mut *state.world.get() }};
{invariants}
    }}
}}
"#,
        deploys = deploys,
        setup_code = setup_code,
        matches = matches,
        invariants = invariants,
    )
}

/// Generate the test entry point.
pub fn gen_test_entry(harness: &HarnessInfo) -> String {
    let test_name = format!("fuzz_{}", harness.contract_name.to_snake_case());
    format!(
        r#"#[cfg(test)]
mod tests {{
    use super::*;

    prop_state_machine! {{
        #[test]
        fn {test_name}(sequential 1..200 => Sut);
    }}
}}
"#,
        test_name = test_name,
    )
}

/// Generate the full harness test file content.
/// `crate_name` is the Cargo package name (e.g., "recon-simpletokentest").
pub fn gen_harness_test_file(
    harness: &HarnessInfo,
    num_actors: usize,
    crate_name: &str,
) -> String {
    let transition_enum = gen_transition_enum(harness);
    let ref_state = gen_ref_state(harness);
    let sut_struct = gen_sut_struct(harness);
    let strategies = gen_transitions_strategy(harness);
    let ref_machine = gen_reference_state_machine(harness, num_actors);
    let sut_test = gen_state_machine_test(harness);
    let entry = gen_test_entry(harness);

    // Convert crate name to Rust identifier (replace hyphens with underscores)
    let crate_ident = crate_name.replace('-', "_");

    format!(
        r#"//! Auto-generated proptest-state-machine harness for {contract_name}.
//! Generated by recon-transpile.

use alloy_primitives::{{Address, U256, I256}};
use sol_sym_engine::Value;
use sol_sym_engine::context::ExecCtx;
use recon_transpile::world::World;
use proptest::prelude::*;
use proptest_state_machine::{{ReferenceStateMachine, StateMachineTest, prop_state_machine}};
use indexmap::IndexMap;

use {crate_ident}::contracts;

// ─── Transition Enum ────────────────────────────────────────────

{transition_enum}

// ─── Strategies ─────────────────────────────────────────────────

{strategies}

// ─── Reference State ────────────────────────────────────────────

{ref_state}

{ref_machine}

// ─── System Under Test ──────────────────────────────────────────

{sut_struct}

{sut_test}

// ─── Test Entry Point ───────────────────────────────────────────

{entry}
"#,
        contract_name = harness.contract_name,
        crate_ident = crate_ident,
        transition_enum = transition_enum,
        strategies = strategies,
        ref_state = ref_state,
        ref_machine = ref_machine,
        sut_struct = sut_struct,
        sut_test = sut_test,
        entry = entry,
    )
}

/// Generate a minimal runtime-driven harness test file.
/// Instead of emitting Transition enums and match arms, this generates
/// only descriptors + deploy function, delegating all logic to `recon_transpile::runtime`.
pub fn gen_harness_test_file_runtime(
    harness: &HarnessInfo,
    num_actors: usize,
    crate_name: &str,
) -> String {
    let crate_ident = crate_name.replace('-', "_");

    // Generate action descriptors
    let mut action_entries = Vec::new();
    for action in &harness.action_fns {
        let selector_str = build_selector_expr(action.info.selector.as_ref(), &action.info);
        let mut param_entries = Vec::new();
        for param in &action.info.params {
            param_entries.push(format!(
                "                ParamDescriptor {{ name: \"{}\".into(), type_string: \"{}\".into() }}",
                param.name, param.type_string,
            ));
        }
        let params_vec = if param_entries.is_empty() {
            "vec![]".to_string()
        } else {
            format!("vec![\n{}\n            ]", param_entries.join(",\n"))
        };
        action_entries.push(format!(
            "        ActionDescriptor {{
            name: \"{name}\".into(),
            selector: {selector},
            params: {params},
            is_payable: {payable},
        }}",
            name = action.info.name,
            selector = selector_str,
            params = params_vec,
            payable = action.is_payable,
        ));
    }

    // Generate invariant descriptors
    let mut invariant_entries = Vec::new();
    for inv in &harness.invariant_fns {
        let selector_str = build_selector_expr(inv.info.selector.as_ref(), &inv.info);
        invariant_entries.push(format!(
            "        InvariantDescriptor {{
            name: \"{name}\".into(),
            selector: {selector},
        }}",
            name = inv.info.name,
            selector = selector_str,
        ));
    }

    // Generate deploy lines
    let mut deploy_lines = Vec::new();
    for dep in &harness.deployed_contracts {
        deploy_lines.push(format!(
            "    let _{snake}_addr = world.deploy_handler(\"{name}\", Box::new(contracts::{name}::new()), vec![]).expect(\"deploy {name}\");",
            snake = dep.contract_name.to_snake_case(),
            name = dep.contract_name,
        ));
    }
    deploy_lines.push(format!(
        "    let harness_addr = world.deploy_handler(\"{name}\", Box::new(contracts::{name}::new()), vec![]).expect(\"deploy {name}\");",
        name = harness.contract_name,
    ));

    // Setup call — only if there's an externally-callable setUp/setup function.
    // In Chimera-style contracts, setup() is internal and called from the constructor,
    // so we skip the external call.
    let setup_code = if let Some(ref setup_fn) = harness.setup_fn {
        let setup_selector = setup_fn
            .selector
            .map(|s| format!("[0x{:02x}, 0x{:02x}, 0x{:02x}, 0x{:02x}]", s[0], s[1], s[2], s[3]))
            .unwrap_or_else(|| {
                format!(
                    "sol_sym_engine::abi::function_selector(\"{}()\")",
                    setup_fn.name
                )
            });
        format!(
            "    // Call {}()\n    let setup_sel = {};\n    let deployer = world.deployer;\n    let _ = world.call(deployer, harness_addr, setup_sel, vec![], U256::ZERO);",
            setup_fn.name, setup_selector
        )
    } else {
        "    // Constructor calls setup() — no external setUp needed".to_string()
    };

    let test_name = format!("fuzz_{}", harness.contract_name.to_snake_case());

    format!(
        r#"//! Auto-generated runtime-driven proptest-state-machine harness for {contract_name}.
//! Generated by recon-transpile (runtime mode).

use alloy_primitives::{{Address, U256}};
use sol_sym_engine::Value;
use recon_transpile::world::World;
use recon_transpile::runtime::*;

use {crate_ident}::contracts;

fn harness_actions() -> Vec<ActionDescriptor> {{
    vec![
{actions}
    ]
}}

fn harness_invariants() -> Vec<InvariantDescriptor> {{
    vec![
{invariants}
    ]
}}

fn deploy_contracts(world: &mut World) -> Address {{
{deploys}
{setup_code}
    harness_addr
}}

#[cfg(test)]
mod tests {{
    use super::*;
    use proptest::prelude::*;
    use proptest_state_machine::{{ReferenceStateMachine, StateMachineTest}};

    #[test]
    fn {test_name}() {{
        set_harness_config(HarnessConfig {{
            actions: harness_actions(),
            invariants: harness_invariants(),
            actors: build_actors({num_actors}),
            deploy_fn: Box::new(deploy_contracts),
        }});

        let config = proptest::test_runner::Config {{
            cases: 256,
            max_shrink_iters: 10_000,
            ..Default::default()
        }};

        proptest::test_runner::TestRunner::new(config.clone())
            .run(
                &DynamicRefState::sequential_strategy(1..200),
                |(initial_state, transitions, seen_counter)| {{
                    DynamicSut::test_sequential(
                        config.clone(), initial_state, transitions, seen_counter,
                    );
                    Ok(())
                }},
            )
            .unwrap();
    }}
}}
"#,
        contract_name = harness.contract_name,
        crate_ident = crate_ident,
        actions = action_entries.join(",\n"),
        invariants = invariant_entries.join(",\n"),
        deploys = deploy_lines.join("\n"),
        setup_code = setup_code,
        num_actors = num_actors,
        test_name = test_name,
    )
}

/// Build a selector expression string from optional raw bytes or computed from signature.
fn build_selector_expr(selector: Option<&[u8; 4]>, info: &FnInfo) -> String {
    if let Some(s) = selector {
        format!(
            "[0x{:02x}, 0x{:02x}, 0x{:02x}, 0x{:02x}]",
            s[0], s[1], s[2], s[3]
        )
    } else {
        let sig = format!(
            "{}({})",
            info.name,
            info.params
                .iter()
                .map(|p| p.type_string.as_str())
                .collect::<Vec<_>>()
                .join(",")
        );
        format!(
            "sol_sym_engine::abi::function_selector(\"{}\")",
            sig
        )
    }
}

/// Convert function name to PascalCase variant name for Transition enum.
fn action_variant_name(fn_name: &str) -> String {
    // "doTransfer" -> "ActionDoTransfer"
    let pascal = fn_name
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default()
        + &fn_name[1..];
    format!("Action{}", pascal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_action_variant_name() {
        assert_eq!(action_variant_name("transfer"), "ActionTransfer");
        assert_eq!(action_variant_name("doSomething"), "ActionDoSomething");
    }

    #[test]
    fn test_gen_cargo_toml() {
        let toml = gen_cargo_toml("my-fuzz-test", "/path/to/workspace");
        assert!(toml.contains("proptest"));
        assert!(toml.contains("proptest-state-machine"));
        assert!(toml.contains("sol-sym-engine"));
    }

    fn mock_harness(payable: bool) -> HarnessInfo {
        use crate::harness::*;
        HarnessInfo {
            contract_name: "MockTest".to_string(),
            contract_id: 1,
            setup_fn: Some(FnInfo {
                name: "setUp".to_string(),
                node_id: 2,
                selector: None,
                params: vec![],
            }),
            action_fns: vec![
                ActionFn {
                    info: FnInfo {
                        name: "doDeposit".to_string(),
                        node_id: 3,
                        selector: None,
                        params: vec![ParamInfo {
                            name: "amount".to_string(),
                            type_string: "uint256".to_string(),
                            node_id: 4,
                        }],
                    },
                    is_payable: payable,
                },
                ActionFn {
                    info: FnInfo {
                        name: "doWithdraw".to_string(),
                        node_id: 5,
                        selector: None,
                        params: vec![],
                    },
                    is_payable: false,
                },
            ],
            invariant_fns: vec![InvariantFn {
                info: FnInfo {
                    name: "invariant_ok".to_string(),
                    node_id: 6,
                    selector: None,
                    params: vec![],
                },
            }],
            deployed_contracts: vec![],
            state_vars: vec![],
            has_receive: false,
            has_fallback: false,
        }
    }

    #[test]
    fn test_time_delta_in_transition_enum() {
        let harness = mock_harness(false);
        let enum_code = gen_transition_enum(&harness);
        assert!(
            enum_code.contains("time_delta_secs: u32"),
            "Transition enum must include time_delta_secs field"
        );
        // Every variant should have it
        assert_eq!(
            enum_code.matches("time_delta_secs: u32").count(),
            2,
            "Both variants need time_delta_secs"
        );
    }

    #[test]
    fn test_msg_value_in_transition_enum() {
        let harness = mock_harness(true);
        let enum_code = gen_transition_enum(&harness);
        assert!(
            enum_code.contains("msg_value: U256"),
            "Transition enum must include msg_value field"
        );
        assert_eq!(
            enum_code.matches("msg_value: U256").count(),
            2,
            "Both variants need msg_value"
        );
    }

    #[test]
    fn test_time_delta_strategy() {
        let harness = mock_harness(false);
        let strat = gen_transitions_strategy(&harness);
        assert!(
            strat.contains("Just(0u32)"),
            "Time delta strategy must include zero option"
        );
        assert!(
            strat.contains("604800u32..2592000"),
            "Time delta strategy must include week-to-month range"
        );
    }

    #[test]
    fn test_payable_msg_value_strategy() {
        let harness = mock_harness(true);
        let strat = gen_transitions_strategy(&harness);
        // The payable action (doDeposit) should have a non-zero value strategy
        assert!(
            strat.contains("10_000_000_000_000_000_000"),
            "Payable action should have ETH value range up to ~10 ETH"
        );
        // The non-payable action (doWithdraw) should have Just(U256::ZERO)
        assert!(
            strat.contains("Just(U256::ZERO)"),
            "Non-payable action should have zero value"
        );
    }

    #[test]
    fn test_non_payable_msg_value_strategy() {
        let harness = mock_harness(false);
        let strat = gen_transitions_strategy(&harness);
        // Both actions are non-payable — both should have Just(U256::ZERO)
        assert_eq!(
            strat.matches("Just(U256::ZERO)").count(),
            2,
            "Both non-payable actions should have zero value strategy"
        );
        assert!(
            !strat.contains("10_000_000_000_000_000_000"),
            "No non-payable action should have ETH value range"
        );
    }

    #[test]
    fn test_time_warp_in_apply() {
        let harness = mock_harness(false);
        let smt = gen_state_machine_test(&harness);
        assert!(
            smt.contains("world.warp(ts + U256::from(time_delta_secs))"),
            "Apply should advance block.timestamp"
        );
        assert!(
            smt.contains("world.roll(bn + U256::from(time_delta_secs / 12 + 1))"),
            "Apply should advance block.number"
        );
    }

    #[test]
    fn test_msg_value_passed_to_call() {
        let harness = mock_harness(true);
        let smt = gen_state_machine_test(&harness);
        assert!(
            smt.contains("msg_value,"),
            "world.call() should receive msg_value"
        );
        // Should NOT contain the old hardcoded zero
        assert!(
            !smt.contains("U256::ZERO /* TODO: fuzz value */"),
            "Should no longer have TODO placeholder"
        );
    }

    #[test]
    fn test_gen_runtime_harness() {
        let harness = mock_harness(true);
        let code = gen_harness_test_file_runtime(&harness, 3, "recon-mocktest");
        // Should contain runtime imports
        assert!(code.contains("use recon_transpile::runtime::*;"));
        // Should contain action descriptors, not a Transition enum
        assert!(code.contains("ActionDescriptor"));
        assert!(code.contains("InvariantDescriptor"));
        assert!(!code.contains("pub enum Transition"));
        // Should contain deploy function
        assert!(code.contains("fn deploy_contracts"));
        // Should contain test entry
        assert!(code.contains("fn fuzz_mock_test"));
        // Should contain set_harness_config
        assert!(code.contains("set_harness_config"));
        // Should contain both actions
        assert!(code.contains("doDeposit"));
        assert!(code.contains("doWithdraw"));
        // Should contain invariant
        assert!(code.contains("invariant_ok"));
        // Should mark payable correctly
        assert!(code.contains("is_payable: true"));
        assert!(code.contains("is_payable: false"));
        // Should contain param descriptor for amount
        assert!(code.contains("\"amount\""));
        assert!(code.contains("\"uint256\""));
    }

    #[test]
    fn test_runtime_harness_smaller_than_static() {
        let harness = mock_harness(true);
        let static_code = gen_harness_test_file(&harness, 3, "recon-mocktest");
        let runtime_code = gen_harness_test_file_runtime(&harness, 3, "recon-mocktest");
        // Runtime version should be significantly smaller
        assert!(
            runtime_code.len() < static_code.len(),
            "Runtime ({} bytes) should be smaller than static ({} bytes)",
            runtime_code.len(),
            static_code.len(),
        );
    }
}
