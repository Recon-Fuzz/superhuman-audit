//! Corpus management — save/load/process crash files.

use std::path::{Path, PathBuf};

use crate::encoding::{decode_sequence, encode_sequence};
use crate::runtime::{DynamicTransition, HarnessConfig, InvariantDescriptor, InvariantViolation};
use crate::world::World;

/// Save a transition sequence as a corpus file.
pub fn save_corpus_entry(
    dir: &Path,
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
) -> PathBuf {
    std::fs::create_dir_all(dir).expect("create corpus dir");
    let encoded = encode_sequence(transitions, &config.actions, &config.actors);
    let hash = alloy_primitives::keccak256(&encoded);
    let filename = format!("{:x}", hash);
    let path = dir.join(&filename);
    std::fs::write(&path, &encoded).expect("write corpus entry");
    path
}

/// Load a corpus entry from a crash/corpus file.
pub fn load_corpus_entry(
    path: &Path,
    config: &HarnessConfig,
) -> Option<Vec<DynamicTransition>> {
    let data = std::fs::read(path).ok()?;
    decode_sequence(&data, &config.actions, &config.actors)
}

/// Load all corpus entries from a directory.
/// Returns a vec of transition sequences (one per file). Invalid files are skipped.
pub fn load_corpus_dir(
    dir: &Path,
    config: &HarnessConfig,
) -> Vec<Vec<DynamicTransition>> {
    let mut results = Vec::new();
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return results,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            if let Some(seq) = load_corpus_entry(&path, config) {
                if !seq.is_empty() {
                    results.push(seq);
                }
            }
        }
    }
    results
}

/// Save crash artifacts (binary + regression.rs + poc.sol) to crash dir.
/// Returns the path to the binary crash file.
pub fn save_crash_artifacts(
    dir: &Path,
    violation: &InvariantViolation,
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
) -> PathBuf {
    std::fs::create_dir_all(dir).expect("create crash dir");

    // Save binary corpus file
    let encoded = encode_sequence(transitions, &config.actions, &config.actors);
    let hash = alloy_primitives::keccak256(&encoded);
    let hash_hex = format!("{:x}", hash);
    let short_hash = &hash_hex[..16.min(hash_hex.len())];

    let bin_path = dir.join(format!("crash-{}.bin", short_hash));
    std::fs::write(&bin_path, &encoded).expect("write crash binary");

    // Save regression test
    let reg_path = dir.join(format!("crash-{}.regression.rs", short_hash));
    std::fs::write(&reg_path, &violation.regression_code).expect("write regression test");

    // Save Solidity PoC
    let poc_path = dir.join(format!("crash-{}.poc.sol", short_hash));
    std::fs::write(&poc_path, &violation.sol_poc).expect("write Solidity PoC");

    eprintln!("[recon] Crash artifacts saved:");
    eprintln!("[recon]   {}", bin_path.display());
    eprintln!("[recon]   {}", reg_path.display());
    eprintln!("[recon]   {}", poc_path.display());

    bin_path
}

/// Decode a crash file, run semantic shrink, and generate regression test + Solidity PoC.
pub fn process_crash(
    crash_path: &Path,
    config: &HarnessConfig,
    output_dir: &Path,
) -> Result<String, String> {
    let transitions = load_corpus_entry(crash_path, config)
        .ok_or_else(|| format!("Failed to decode crash file: {}", crash_path.display()))?;

    eprintln!(
        "[recon] Loaded crash file: {} ({} transitions)",
        crash_path.display(),
        transitions.len()
    );

    // Find which invariant fails
    let failing_invariant = find_failing_invariant(&transitions, config);
    let inv = match failing_invariant {
        Some(inv) => inv,
        None => {
            return Err("Crash file does not reproduce any invariant violation".into());
        }
    };

    eprintln!("[recon] Failing invariant: {}", inv.name);

    // Run semantic shrink
    let shrunk = crate::runtime::semantic_shrink(
        &transitions,
        config,
        config.actors.len(),
        &inv,
    );

    eprintln!(
        "[recon] Shrunk: {} → {} transitions",
        transitions.len(),
        shrunk.len()
    );

    // Generate regression test
    let regression_name = format!("regression_{}", inv.name);
    let regression_code =
        crate::regression::generate_regression_test(&shrunk, config, &inv.name, &regression_name);

    // Generate Solidity PoC
    let sol_poc = crate::regression::generate_solidity_poc(&shrunk, config, &inv.name);

    // Save regression test
    let tests_dir = output_dir.join("tests");
    std::fs::create_dir_all(&tests_dir).map_err(|e| format!("{}", e))?;
    let test_path = tests_dir.join(format!("{}.rs", regression_name));
    std::fs::write(&test_path, &regression_code).map_err(|e| format!("{}", e))?;

    eprintln!("[recon] Regression test: {}", test_path.display());
    eprintln!("[recon] Solidity PoC:");
    eprintln!("{}", sol_poc);

    Ok(regression_name)
}

/// Find the first invariant that fails for the given transitions.
fn find_failing_invariant(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
) -> Option<InvariantDescriptor> {
    for inv in &config.invariants {
        let mut world = World::new(config.actors.len());
        let harness_addr = (config.deploy_fn)(&mut world);

        for t in transitions {
            if t.time_delta_secs > 0 {
                let ts = world.timestamp();
                world.warp(ts + alloy_primitives::U256::from(t.time_delta_secs));
                let bn = world.block_number();
                world.roll(bn + alloy_primitives::U256::from(t.time_delta_secs / 12 + 1));
            }

            let action = &config.actions[t.action_index];
            world.ctx.vm_state.assume_failed = false;
            let _ = world.call(
                t.caller,
                harness_addr,
                action.selector,
                t.args.clone(),
                t.msg_value,
            );
            if world.ctx.vm_state.assume_failed {
                world.ctx.vm_state.assume_failed = false;
            }
        }

        let result = world.call_view(world.deployer, harness_addr, inv.selector, vec![]);
        if result.is_err() {
            return Some(inv.clone());
        }
    }
    None
}
