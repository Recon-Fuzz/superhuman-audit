use crate::harness::{FnInfo, HarnessInfo};
use heck::ToSnakeCase;

/// Generate the seed_constants vec![] code from extracted AST constants.
fn gen_seed_constants_code(constants: &[(String, String)]) -> String {
    if constants.is_empty() {
        return "vec![]".to_string();
    }
    let entries: Vec<String> = constants
        .iter()
        .map(|(_type_key, code)| format!("            {}", code))
        .collect();
    format!("vec![\n{}\n        ]", entries.join(",\n"))
}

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
rand = "0.8"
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

/// Generate the fuzz/Cargo.toml for the libfuzzer crate.
pub fn gen_fuzz_cargo_toml(crate_name: &str, workspace_root: &str, harness_names: &[String]) -> String {
    let mut bins = String::new();
    for name in harness_names {
        let snake = name.to_snake_case();
        bins.push_str(&format!(
            r#"
[[bin]]
name = "{snake}"
path = "fuzz_targets/{snake}.rs"
doc = false
"#,
            snake = snake,
        ));
    }

    format!(
        r#"[package]
name = "{crate_name}-fuzz"
version = "0.0.0"
edition = "2021"
publish = false

[package.metadata]
cargo-fuzz = true

[dependencies]
libfuzzer-sys = "0.4"
{crate_name} = {{ path = ".." }}
recon-transpile = {{ path = "{workspace_root}/recon-transpile" }}
sol-sym-engine = {{ path = "{workspace_root}/sol-sym-engine" }}
alloy-primitives = {{ version = "1", features = ["serde"] }}
{bins}
"#,
        crate_name = crate_name,
        workspace_root = workspace_root,
        bins = bins,
    )
}

/// Generate a libfuzzer fuzz target for a harness.
pub fn gen_fuzz_target(harness: &HarnessInfo, crate_name: &str) -> String {
    let crate_ident = crate_name.replace('-', "_");
    let harness_snake = harness.contract_name.to_snake_case();

    format!(
        r#"#![no_main]
use libfuzzer_sys::{{fuzz_target, fuzz_mutator, fuzz_crossover, Corpus}};
use std::sync::OnceLock;
use recon_transpile::runtime::*;
use recon_transpile::fuzzer;
use {crate_ident}::contracts;

// Import harness descriptors from test module
mod harness {{
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/{harness_snake}.rs"));
}}

static CONFIG: OnceLock<HarnessConfig> = OnceLock::new();

fn config() -> &'static HarnessConfig {{
    CONFIG.get_or_init(|| HarnessConfig {{
        actions: harness::harness_actions(),
        invariants: harness::harness_invariants(),
        optimizations: harness::harness_optimizations(),
        actors: build_actors(3),
        deploy_fn: Box::new(harness::deploy_contracts),
        before_hook: None,
        after_hook: None,
        phases: None,
        allowed_reverts: vec![],
        must_succeed_predicates: vec![],
        native_invariants: vec![],
        native_before_hook: None,
        native_after_hook: None,
        native_actions: vec![],
        dispatch_target: None, weights: vec![], preconditions: vec![], seed_constants: vec![],
    }})
}}

fuzz_target!(|data: &[u8]| -> Corpus {{
    if fuzzer::fuzz_harness(data, config()) {{
        Corpus::Keep
    }} else {{
        Corpus::Reject
    }}
}});

fuzz_mutator!(|data: &mut [u8], size: usize, max_size: usize, seed: u32| {{
    fuzzer::mutate_sequence(data, size, max_size, seed, config())
}});

fuzz_crossover!(|data1: &[u8], data2: &[u8], out: &mut [u8], seed: u32| {{
    fuzzer::crossover_sequences(data1, data2, out, seed, config())
}});
"#,
        crate_ident = crate_ident,
        harness_snake = harness_snake,
    )
}

/// Generate a runtime-driven harness test file.
/// This generates descriptor functions + deploy function, with a `#[test]` that
/// runs random sequences. Compatible with both `cargo test` and libfuzzer fuzz targets.
pub fn gen_harness_test_file_runtime(
    harness: &HarnessInfo,
    num_actors: usize,
    crate_name: &str,
    ast_constants: &[(String, String)],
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

    // Generate optimization descriptors
    let mut optimization_entries = Vec::new();
    for opt in &harness.optimize_fns {
        let selector_str = build_selector_expr(opt.info.selector.as_ref(), &opt.info);
        optimization_entries.push(format!(
            "        OptimizationDescriptor {{
            name: \"{name}\".into(),
            selector: {selector},
        }}",
            name = opt.info.name,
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

    // Setup call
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
        r#"//! Auto-generated runtime-driven harness for {contract_name}.
//! Generated by recon-transpile.

use alloy_primitives::{{Address, U256}};
use recon_transpile::world::World;
use recon_transpile::runtime::*;

use {crate_ident}::contracts;

pub fn harness_actions() -> Vec<ActionDescriptor> {{
    vec![
{actions}
    ]
}}

pub fn harness_invariants() -> Vec<InvariantDescriptor> {{
    vec![
{invariants}
    ]
}}

pub fn harness_optimizations() -> Vec<OptimizationDescriptor> {{
    vec![
{optimizations}
    ]
}}

pub fn deploy_contracts(world: &mut World) -> Address {{
{deploys}
{setup_code}
    harness_addr
}}

#[cfg(test)]
mod tests {{
    use super::*;
    use recon_transpile::fuzzer;

    #[test]
    fn {test_name}() {{
        let config = HarnessConfig {{
            actions: harness_actions(),
            invariants: harness_invariants(),
            optimizations: harness_optimizations(),
            actors: build_actors({num_actors}),
            deploy_fn: Box::new(deploy_contracts),
            before_hook: None,
            after_hook: None,
            phases: None,
            allowed_reverts: vec![],
            must_succeed_predicates: vec![],
            native_invariants: vec![],
            native_before_hook: None,
            native_after_hook: None,
            native_actions: vec![],
            dispatch_target: None, weights: vec![], preconditions: vec![], seed_constants: {seed_constants},
        }};

        let cases = std::env::var("RECON_BENCH_CASES").ok()
            .and_then(|s| s.parse::<usize>().ok()).unwrap_or(256);
        let seq_len_max = std::env::var("RECON_BENCH_SEQ_LEN_MAX").ok()
            .and_then(|s| s.parse::<usize>().ok()).unwrap_or(200);
        let num_workers = std::env::var("RECON_WORKERS").ok()
            .and_then(|s| s.parse::<usize>().ok()).unwrap_or(1);
        let corpus_dir = std::env::var("RECON_CORPUS_DIR").ok().map(std::path::PathBuf::from);

        let bench_start = std::time::Instant::now();

        let config = std::sync::Arc::new(config);
        if num_workers > 1 {{
            fuzzer::run_random_sequences_parallel(&config, cases, 1..seq_len_max, corpus_dir.as_deref(), num_workers);
        }} else {{
            fuzzer::run_random_sequences(&config, cases, 1..seq_len_max, corpus_dir.as_deref());
        }}

        let elapsed_ms = bench_start.elapsed().as_millis();
        eprintln!("[recon-bench] harness={test_name} cases={{}} elapsed_ms={{}}", cases, elapsed_ms);
    }}
}}
"#,
        contract_name = harness.contract_name,
        crate_ident = crate_ident,
        actions = action_entries.join(",\n"),
        invariants = invariant_entries.join(",\n"),
        optimizations = optimization_entries.join(",\n"),
        deploys = deploy_lines.join("\n"),
        setup_code = setup_code,
        num_actors = num_actors,
        test_name = test_name,
        seed_constants = gen_seed_constants_code(ast_constants),
    )
}

/// Generate a Suite-based test template for `rt add <name>`.
pub fn gen_suite_template(name: &str, crate_name: &str) -> String {
    let crate_ident = crate_name.replace('-', "_");
    format!(
        r#"//! Custom fuzzing suite: {name}
//! Generated by `rt add`. Edit this file to configure your fuzzing campaign.

use alloy_primitives::{{Address, U256}};
use recon_transpile::suite::{{Suite, Phase}};
use recon_transpile::world::World;
use {crate_ident}::contracts;

/// Deploy contracts and return the (harness_addr, state).
fn setup(world: &mut World) -> (Address, ()) {{
    // TODO: Deploy your contracts here.
    // Example:
    //   let token_addr = world.deploy_handler("Token", Box::new(contracts::Token::new()), vec![])
    //       .expect("deploy Token");
    //   let harness_addr = world.deploy_handler("Harness", Box::new(contracts::Harness::new()), vec![])
    //       .expect("deploy Harness");
    //   (harness_addr, ())
    todo!("Deploy contracts and return (harness_address, state)")
}}

#[test]
fn {test_fn}() {{
    Suite::new(setup)
        // TODO: Add your actions (Solidity signature strings)
        // .action("doDeposit(uint256)")
        //     .clamp(0, 0u64..=1_000_000u64)
        // TODO: Add your invariants
        // .check("solvency", |w, _s| Ok(()))
        .num_actors(3)
        .num_cases(256)
        .sequence_length(1..200)
        .run();
}}
"#,
        name = name,
        crate_ident = crate_ident,
        test_fn = format!("fuzz_{}", name.to_snake_case()),
    )
}

/// Generate a mine test that explores state space and mines invariant candidates.
pub fn gen_mine_test(
    harness_sources: &[(String, String)],
    num_sequences: usize,
    seq_len: usize,
    min_confidence: f64,
) -> String {
    let mut lines = Vec::new();
    lines.push("//! Auto-generated mining test. Do not edit — will be cleaned up after mining.".into());
    lines.push(String::new());
    lines.push("#![allow(unused_imports, dead_code)]".into());
    lines.push(String::new());

    for (module_name, source) in harness_sources {
        lines.push(format!("mod {} {{", module_name));
        for line in source.lines() {
            lines.push(format!("    {}", line));
        }
        lines.push("}".into());
        lines.push(String::new());
    }

    lines.push("use recon_transpile::suite::Suite;".into());
    lines.push("use recon_transpile::mining::MiningEngine;".into());
    lines.push(String::new());

    lines.push("#[test]".into());
    lines.push("fn mine_invariants() {".into());

    for (module_name, _) in harness_sources {
        lines.push(format!("    eprintln!(\"\\n[mine] Exploring {} ...\");", module_name));
        lines.push(format!("    let actions = {}::harness_actions();", module_name));
        lines.push(format!("    let suite = Suite::new(|w| ({}::deploy_contracts(w), ()))", module_name));
        lines.push("        .num_actors(3);".into());
        lines.push(String::new());
        lines.push(format!(
            "    let snapshots = suite.explore({}, {});",
            num_sequences, seq_len
        ));
        lines.push("    let mut engine = MiningEngine::new();".into());
        lines.push("    for seq in &snapshots {".into());
        lines.push("        for snap in seq {".into());
        lines.push("            engine.observe_raw(snap);".into());
        lines.push("        }".into());
        lines.push("    }".into());
        lines.push(String::new());
        lines.push(format!(
            "    eprintln!(\"[mine] Collected {{}} snapshots from {} sequences\", engine.snapshot_count());",
            num_sequences
        ));
        lines.push("    let mined = engine.mine();".into());
        lines.push(format!(
            "    let filtered: Vec<_> = mined.iter().filter(|m| m.confidence >= {:.2}).collect();",
            min_confidence
        ));
        lines.push(String::new());
        lines.push("    if filtered.is_empty() {".into());
        lines.push("        eprintln!(\"[mine] No invariant candidates found above confidence threshold.\");".into());
        lines.push("    } else {".into());
        lines.push("        eprintln!(\"[mine] Found {} invariant candidate(s):\", filtered.len());".into());
        lines.push("        for (i, inv) in filtered.iter().enumerate() {".into());
        lines.push("            eprintln!(\"  {}. [confidence={:.2}] {}\", i + 1, inv.confidence, inv.description);".into());
        lines.push("            eprintln!(\"     Suggested code:\");".into());
        lines.push("            for line in inv.rust_code.lines() {".into());
        lines.push("                eprintln!(\"       {}\", line);".into());
        lines.push("            }".into());
        lines.push("        }".into());
        lines.push("    }".into());
    }

    lines.push("}".into());
    lines.join("\n")
}

/// Extract the harness source code from a test file (everything before `#[cfg(test)]`).
pub fn extract_harness_source(test_source: &str) -> String {
    let mut result = String::new();
    for line in test_source.lines() {
        if line.trim() == "#[cfg(test)]" {
            break;
        }
        result.push_str(line);
        result.push('\n');
    }
    result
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gen_cargo_toml() {
        let toml = gen_cargo_toml("my-fuzz-test", "/path/to/workspace");
        assert!(toml.contains("rand"));
        assert!(toml.contains("sol-sym-engine"));
        assert!(!toml.contains("proptest"));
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
            optimize_fns: vec![],
            deployed_contracts: vec![],
            state_vars: vec![],
            has_receive: false,
            has_fallback: false,
        }
    }

    #[test]
    fn test_gen_runtime_harness() {
        let harness = mock_harness(true);
        let code = gen_harness_test_file_runtime(&harness, 3, "recon-mocktest", &[]);
        assert!(code.contains("use recon_transpile::runtime::*;"));
        assert!(code.contains("ActionDescriptor"));
        assert!(code.contains("InvariantDescriptor"));
        assert!(code.contains("fn deploy_contracts"));
        assert!(code.contains("fn fuzz_mock_test"));
        assert!(code.contains("fuzzer::run_random_sequences"));
        assert!(code.contains("doDeposit"));
        assert!(code.contains("doWithdraw"));
        assert!(code.contains("invariant_ok"));
        assert!(code.contains("is_payable: true"));
        assert!(code.contains("is_payable: false"));
        assert!(code.contains("\"amount\""));
        assert!(code.contains("\"uint256\""));
        // Should NOT contain proptest
        assert!(!code.contains("proptest"));
    }

    #[test]
    fn test_gen_suite_template() {
        let template = gen_suite_template("MyNewSuite", "recon-test");
        assert!(template.contains("use recon_transpile::suite"));
        assert!(template.contains("use recon_test::contracts"));
        assert!(template.contains("fn setup(world: &mut World)"));
        assert!(template.contains("fn fuzz_my_new_suite()"));
        assert!(template.contains("Suite::new(setup)"));
        assert!(template.contains("TODO"));
        assert!(template.contains("todo!"));
    }

    #[test]
    fn test_gen_suite_template_crate_hyphen() {
        let template = gen_suite_template("FooBar", "my-recon-project");
        assert!(template.contains("use my_recon_project::contracts"));
    }

    #[test]
    fn test_runtime_harness_no_proptest() {
        let harness = mock_harness(true);
        let code = gen_harness_test_file_runtime(&harness, 3, "recon-mocktest", &[]);
        assert!(!code.contains("proptest"), "Should not reference proptest");
        assert!(!code.contains("prop_state_machine"), "Should not reference prop_state_machine");
        assert!(!code.contains("BoxedStrategy"), "Should not reference BoxedStrategy");
    }

    #[test]
    fn test_gen_fuzz_target() {
        let harness = mock_harness(true);
        let code = gen_fuzz_target(&harness, "recon-mocktest");
        assert!(code.contains("#![no_main]"));
        assert!(code.contains("libfuzzer_sys"));
        assert!(code.contains("fuzz_target!"));
        assert!(code.contains("fuzz_mutator!"));
        assert!(code.contains("fuzz_crossover!"));
        assert!(code.contains("Corpus::Keep"));
        assert!(code.contains("Corpus::Reject"));
    }

    #[test]
    fn test_gen_fuzz_cargo_toml() {
        let toml = gen_fuzz_cargo_toml("recon-test", "/ws", &["MockTest".into()]);
        assert!(toml.contains("libfuzzer-sys"));
        assert!(toml.contains("mock_test"));
        assert!(toml.contains("[[bin]]"));
        assert!(!toml.contains("proptest"));
    }
}
