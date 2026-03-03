use std::collections::HashSet;
use std::path::{Path, PathBuf};

use heck::ToSnakeCase;
use solc_ast_rs::ast::context::ASTContext;
use solc_ast_rs::ast::nodes::ASTNode;
use solc_ast_rs::ast::reader::ASTReader;
use solc_ast_rs::NodeId;

use crate::harness::{detect_harnesses, HarnessInfo};
use crate::template;

/// Configuration for scaffold generation.
#[derive(Debug, Clone)]
pub struct ScaffoldConfig {
    /// Path to the Foundry project root.
    pub foundry_root: PathBuf,
    /// Output directory for the generated crate.
    pub output_dir: PathBuf,
    /// Specific harness contract name to target (None = auto-detect all).
    pub harness_name: Option<String>,
    /// Number of actor addresses for caller rotation.
    pub num_actors: usize,
    /// Maximum transitions per test sequence.
    pub max_transitions: usize,
    /// Number of proptest cases.
    pub cases: usize,
    /// Path to the recon-transpile workspace root (for dependency paths in generated Cargo.toml).
    pub workspace_root: PathBuf,
}

impl Default for ScaffoldConfig {
    fn default() -> Self {
        // Try to find workspace root from the recon-transpile crate location
        let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        Self {
            foundry_root: PathBuf::from("."),
            output_dir: PathBuf::from("recon-out"),
            harness_name: None,
            num_actors: 3,
            max_transitions: 200,
            cases: 256,
            workspace_root,
        }
    }
}

/// Error type for scaffold operations.
#[derive(Debug, thiserror::Error)]
pub enum ScaffoldError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("AST read error: {0}")]
    AstRead(String),
    #[error("No build-info found in {0}")]
    NoBuildInfo(String),
    #[error("No harness contract found")]
    NoHarness,
    #[error("Harness '{0}' not found")]
    HarnessNotFound(String),
    #[error("Forge build failed: {0}")]
    ForgeBuild(String),
}

/// Result of scaffold generation (one entry per harness in the single project).
pub struct ScaffoldResult {
    pub output_dir: PathBuf,
    pub harness_name: String,
    pub num_actions: usize,
    pub num_invariants: usize,
    pub files_written: Vec<PathBuf>,
}

/// Find the most recent build-info JSON file.
pub fn find_build_info(foundry_root: &Path) -> Result<PathBuf, ScaffoldError> {
    let build_info_dir = foundry_root.join("out").join("build-info");
    if !build_info_dir.exists() {
        return Err(ScaffoldError::NoBuildInfo(
            build_info_dir.display().to_string(),
        ));
    }

    let mut entries: Vec<_> = std::fs::read_dir(&build_info_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path()
                .extension()
                .map(|ext| ext == "json")
                .unwrap_or(false)
        })
        .collect();

    // Sort by modification time, newest first
    entries.sort_by(|a, b| {
        let a_time = a.metadata().and_then(|m| m.modified()).ok();
        let b_time = b.metadata().and_then(|m| m.modified()).ok();
        b_time.cmp(&a_time)
    });

    entries
        .first()
        .map(|e| e.path())
        .ok_or_else(|| ScaffoldError::NoBuildInfo(build_info_dir.display().to_string()))
}

/// Parse build-info JSON into ASTContext + source unit IDs.
/// Supports both old Forge format (output.sources embedded) and new Forge 1.5.x format
/// (ASTs in per-contract JSON files under out/).
pub fn parse_build_info(path: &Path) -> Result<(ASTContext, Vec<NodeId>), ScaffoldError> {
    let json_str = std::fs::read_to_string(path)?;
    let json: serde_json::Value = serde_json::from_str(&json_str)?;

    // Try old format: build-info has { output: { sources: { ... } } }
    if let Some(output) = json.get("output") {
        if let Some(sources) = output.get("sources") {
            if sources.is_object() && !sources.as_object().unwrap().is_empty() {
                let (ctx, source_units) = ASTReader::read(output, None)
                    .map_err(|e| ScaffoldError::AstRead(format!("{:?}", e)))?;
                return Ok((ctx, source_units));
            }
        }
    }

    // New Forge 1.5.x format: ASTs are in per-contract JSON files under the out/ directory.
    // The build-info dir is at out/build-info/, so out/ is the parent.
    let out_dir = path
        .parent()
        .and_then(|p| p.parent())
        .ok_or_else(|| ScaffoldError::AstRead("cannot find out/ dir from build-info path".into()))?;

    parse_forge_output_dir(out_dir)
}

/// Parse Forge 1.5.x output directory where ASTs are in per-contract JSON files.
/// Each `out/{SourceFile}.sol/{ContractName}.json` has an `ast` field with the SourceUnit AST.
fn parse_forge_output_dir(out_dir: &Path) -> Result<(ASTContext, Vec<NodeId>), ScaffoldError> {
    let mut seen_paths: HashSet<String> = HashSet::new();
    let mut ast_nodes = Vec::new();

    for entry in std::fs::read_dir(out_dir)? {
        let entry = entry?;
        let dir_path = entry.path();
        if !dir_path.is_dir() {
            continue;
        }
        // Skip build-info and cache dirs
        let dir_name = dir_path.file_name().unwrap_or_default().to_string_lossy();
        if dir_name == "build-info" || dir_name == "cache" {
            continue;
        }

        // Each subdir (e.g., VaultInflationTest.sol/) may contain multiple contract JSONs
        for json_entry in std::fs::read_dir(&dir_path)? {
            let json_entry = json_entry?;
            let json_path = json_entry.path();
            if json_path.extension().map(|e| e == "json").unwrap_or(false) {
                let json_str = std::fs::read_to_string(&json_path)?;
                let json: serde_json::Value = serde_json::from_str(&json_str)?;

                if let Some(ast) = json.get("ast") {
                    if let Some(abs_path) = ast.get("absolutePath").and_then(|v| v.as_str()) {
                        // Deduplicate: same source unit AST appears in multiple contract JSONs
                        if seen_paths.insert(abs_path.to_string()) {
                            ast_nodes.push(ast.clone());
                        }
                    }
                }
            }
        }
    }

    if ast_nodes.is_empty() {
        return Err(ScaffoldError::AstRead(
            "no ASTs found in Forge output directory".into(),
        ));
    }

    // Build a synthetic output structure that ASTReader can parse:
    // { "sources": { "path": { "ast": {...} } } }
    let mut sources = serde_json::Map::new();
    for ast in &ast_nodes {
        if let Some(abs_path) = ast.get("absolutePath").and_then(|v| v.as_str()) {
            let mut source_entry = serde_json::Map::new();
            source_entry.insert("ast".to_string(), ast.clone());
            sources.insert(abs_path.to_string(), serde_json::Value::Object(source_entry));
        }
    }

    let output = serde_json::json!({ "sources": sources });
    let (ctx, source_units) = ASTReader::read(&output, None)
        .map_err(|e| ScaffoldError::AstRead(format!("{:?}", e)))?;

    Ok((ctx, source_units))
}

/// Compute the union source filter across all harnesses.
/// Excludes forge-std and test/script dirs except those containing harness SUs
/// or contracts deployed by any of the harnesses.
fn compute_source_filter_union(ctx: &ASTContext, harnesses: &[&HarnessInfo]) -> HashSet<i64> {
    // Collect all harness source unit IDs
    let mut harness_su_ids: HashSet<i64> = HashSet::new();
    for harness in harnesses {
        for (id, node) in ctx.iter() {
            if let ASTNode::SourceUnit(su) = node {
                if su.children.contains(&harness.contract_id) {
                    harness_su_ids.insert(*id);
                }
            }
        }
    }

    // Collect all deployed contract names across all harnesses
    let all_deployed: HashSet<&str> = harnesses
        .iter()
        .flat_map(|h| h.deployed_contracts.iter().map(|d| d.contract_name.as_str()))
        .collect();

    let mut source_unit_ids: HashSet<i64> = HashSet::new();
    for (id, node) in ctx.iter() {
        if let ASTNode::SourceUnit(su) = node {
            let path = su.absolute_path.to_lowercase();

            // Always include harness source units
            if harness_su_ids.contains(id) {
                source_unit_ids.insert(*id);
                continue;
            }

            // Exclude forge-std library
            if path.contains("lib/forge-std")
                || path.contains("lib\\forge-std")
                || path.contains("forge-std/")
                || path.contains("forge-std\\")
            {
                continue;
            }

            // Exclude recon sol-lib framework files
            if path.contains("recon/")
                || path.contains("recon\\")
                || path.contains("sol-lib/")
                || path.contains("sol-lib\\")
            {
                continue;
            }

            // Exclude test/tests/script directories (harnesses already included above)
            let is_excluded_dir = path.contains("/test/")
                || path.starts_with("test/")
                || path.starts_with("test\\")
                || path.contains("\\test\\")
                || path.contains("/tests/")
                || path.starts_with("tests/")
                || path.contains("\\tests\\")
                || path.contains("/script/")
                || path.starts_with("script/")
                || path.contains("\\script\\");
            if is_excluded_dir {
                // Keep only if it contains a contract deployed by any harness
                let has_needed = su.children.iter().any(|&child_id| {
                    if let Some(ASTNode::ContractDefinition(cd)) = ctx.locate(child_id) {
                        all_deployed.contains(cd.name.as_str())
                    } else {
                        false
                    }
                });
                if !has_needed {
                    continue;
                }
            }

            source_unit_ids.insert(*id);
        }
    }

    source_unit_ids
}

/// Derive a crate name from the output directory basename.
fn crate_name_from_output_dir(output_dir: &Path) -> String {
    let basename = output_dir
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "recon-project".to_string());
    // Ensure valid crate name: lowercase, replace non-alphanumeric with hyphens
    let sanitized: String = basename
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect();
    if sanitized.is_empty() {
        "recon-project".to_string()
    } else {
        sanitized.to_lowercase()
    }
}

/// Run the scaffold pipeline: generates a single Cargo project with all harnesses.
/// Each harness gets its own `tests/{harness_snake_name}.rs` file.
/// Contracts are transpiled once with a union source filter.
///
/// When `config.harness_name` is Some, only that harness is included.
/// When None, all detected harnesses are included.
pub fn scaffold_all(config: &ScaffoldConfig) -> Result<Vec<ScaffoldResult>, ScaffoldError> {
    // 1. Find build-info
    let build_info_path = find_build_info(&config.foundry_root)?;

    // 2. Parse ASTs once
    let (ctx, _source_units) = parse_build_info(&build_info_path)?;

    // 3. Detect harnesses
    let all_harnesses = detect_harnesses(&ctx);
    if all_harnesses.is_empty() {
        return Err(ScaffoldError::NoHarness);
    }

    // 4. Filter to requested harness(es)
    let harnesses: Vec<&HarnessInfo> = if let Some(ref name) = config.harness_name {
        let h = all_harnesses
            .iter()
            .find(|h| h.contract_name == *name)
            .ok_or_else(|| ScaffoldError::HarnessNotFound(name.clone()))?;
        vec![h]
    } else {
        all_harnesses.iter().collect()
    };

    // 5. Compute union source filter across all selected harnesses
    let source_filter = compute_source_filter_union(&ctx, &harnesses);

    // 6. Transpile once with the union filter
    let mut transpile_config = sol_codegen::config::TranspileConfig::default();
    transpile_config.source_filter = Some(source_filter.clone());
    transpile_config.module_prefix = Some("contracts".to_string());
    sol_codegen::transpile_files(&ctx, transpile_config);

    // 7. Generate single output crate
    let output_dir = &config.output_dir;
    std::fs::create_dir_all(output_dir)?;
    std::fs::create_dir_all(output_dir.join("src").join("contracts"))?;
    std::fs::create_dir_all(output_dir.join("tests"))?;

    let mut all_files_written = Vec::new();

    // Cargo.toml — crate name from output dir basename
    let crate_name = crate_name_from_output_dir(output_dir);
    let ws_root = config
        .workspace_root
        .canonicalize()
        .unwrap_or_else(|_| config.workspace_root.clone());
    let cargo_toml = template::gen_cargo_toml(&crate_name, &ws_root.display().to_string());
    let cargo_path = output_dir.join("Cargo.toml");
    std::fs::write(&cargo_path, &cargo_toml)?;
    all_files_written.push(cargo_path);

    // src/lib.rs
    let lib_rs = template::gen_lib_rs();
    let lib_path = output_dir.join("src").join("lib.rs");
    std::fs::write(&lib_path, lib_rs)?;
    all_files_written.push(lib_path);

    // 8. Generate one test file per harness: tests/{harness_snake_name}.rs
    let mut results = Vec::new();
    for harness in &harnesses {
        let harness_snake = harness.contract_name.to_snake_case();
        let test_filename = format!("{}.rs", harness_snake);
        let harness_test =
            template::gen_harness_test_file_runtime(harness, config.num_actors, &crate_name);
        let test_path = output_dir.join("tests").join(&test_filename);
        std::fs::write(&test_path, &harness_test)?;
        all_files_written.push(test_path);

        results.push(ScaffoldResult {
            output_dir: output_dir.clone(),
            harness_name: harness.contract_name.clone(),
            num_actions: harness.action_fns.len(),
            num_invariants: harness.invariant_fns.len(),
            files_written: vec![], // individual file tracking not needed
        });
    }

    // 9. Run cargo fmt + cargo fix once (best-effort)
    let _ = std::process::Command::new("cargo")
        .arg("fmt")
        .current_dir(output_dir)
        .output();
    let _ = std::process::Command::new("cargo")
        .args(["fix", "--allow-dirty"])
        .current_dir(output_dir)
        .output();

    if results.is_empty() {
        return Err(ScaffoldError::NoHarness);
    }

    Ok(results)
}

/// Convenience wrapper: scaffold a single harness.
pub fn scaffold(config: &ScaffoldConfig) -> Result<ScaffoldResult, ScaffoldError> {
    scaffold_all(config).map(|mut v| v.remove(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = ScaffoldConfig::default();
        assert_eq!(config.num_actors, 3);
        assert_eq!(config.max_transitions, 200);
        assert_eq!(config.cases, 256);
    }

    #[test]
    fn test_crate_name_from_output_dir() {
        assert_eq!(crate_name_from_output_dir(Path::new("recon")), "recon");
        assert_eq!(
            crate_name_from_output_dir(Path::new("/foo/bar/recon-defi-bugs")),
            "recon-defi-bugs"
        );
        assert_eq!(
            crate_name_from_output_dir(Path::new("My Project")),
            "my-project"
        );
    }
}
