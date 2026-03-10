//! Corpus management — crash artifact saving.

use std::path::{Path, PathBuf};

use crate::runtime::{DynamicTransition, HarnessConfig, InvariantViolation};

/// Save crash artifacts (regression.rs + poc.sol) to crash dir.
/// Returns the path to the crash directory.
pub fn save_crash_artifacts(
    dir: &Path,
    violation: &InvariantViolation,
    transitions: &[DynamicTransition],
    _config: &HarnessConfig,
) -> PathBuf {
    std::fs::create_dir_all(dir).expect("create crash dir");

    // Hash based on transitions JSON for unique naming
    let json = serde_json::to_vec(transitions).unwrap_or_default();
    let hash = alloy_primitives::keccak256(&json);
    let hash_hex = format!("{:x}", hash);
    let short_hash = &hash_hex[..16.min(hash_hex.len())];

    // Save regression test
    let reg_path = dir.join(format!("crash-{}.regression.rs", short_hash));
    std::fs::write(&reg_path, &violation.regression_code).expect("write regression test");

    // Save Solidity PoC
    let poc_path = dir.join(format!("crash-{}.poc.sol", short_hash));
    std::fs::write(&poc_path, &violation.sol_poc).expect("write Solidity PoC");

    // Save transitions as JSON for reproducibility
    let json_path = dir.join(format!("crash-{}.json", short_hash));
    if let Ok(json) = serde_json::to_string_pretty(transitions) {
        let _ = std::fs::write(&json_path, json);
    }

    eprintln!("[recon] Crash artifacts saved:");
    eprintln!("[recon]   {}", reg_path.display());
    eprintln!("[recon]   {}", poc_path.display());
    eprintln!("[recon]   {}", json_path.display());

    dir.to_path_buf()
}
