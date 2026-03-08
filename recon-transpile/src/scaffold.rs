use std::collections::HashSet;
use std::path::{Path, PathBuf};

use heck::ToSnakeCase;
use solc_ast_rs::ast::constants::{LiteralKind, Mutability};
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
    /// Number of fuzz cases (random sequences per test run).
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

/// Extract numeric constants from the AST for dictionary seeding.
/// Walks all source units and collects:
/// - Numeric literals (with their type from type_descriptions)
/// - Constant state variable initializers
/// - Immutable state variable initializers
///
/// Returns pairs of `(type_key, rust_code)` where `rust_code` is a string like
/// `("uint256", Value::uint(256, U256::from(1000000u64)))`.
fn extract_ast_constants(ctx: &ASTContext) -> Vec<(String, String)> {
    let mut constants: Vec<(String, String)> = Vec::new();
    let mut seen_values: HashSet<String> = HashSet::new();

    for node in ctx.nodes() {
        match node {
            // Constant / immutable state variables with initializer
            ASTNode::VariableDeclaration(vd) => {
                if !vd.state_variable {
                    continue;
                }
                if !vd.constant && vd.mutability != Mutability::Immutable {
                    continue;
                }
                // Try to evaluate the initializer
                if let Some(init_id) = vd.value {
                    if let Some(lit_val) = solc_ast_rs::types::eval_const::eval_constant_expr(init_id, ctx) {
                        if let Some(u) = lit_val.to_u256() {
                            // Skip trivial values (0, 1 already in default dict)
                            if u > alloy_primitives::U256::from(1u64) {
                                let type_key = type_key_from_type_string(&vd.type_string);
                                let key = format!("{}:{}", type_key, u);
                                if seen_values.insert(key) {
                                    constants.push((
                                        type_key.clone(),
                                        format_value_code(&type_key, &u),
                                    ));
                                }
                            }
                        }
                    }
                }
            }

            // Standalone numeric literals in code
            ASTNode::Literal(lit) => {
                if lit.kind != LiteralKind::Number {
                    continue;
                }
                if let Some(ref cv) = lit.computed_value {
                    if let Some(u) = cv.to_u256() {
                        if u > alloy_primitives::U256::from(1u64) {
                            let type_key = type_key_from_type_string(&lit.expr.type_string);
                            if type_key.is_empty() {
                                continue;
                            }
                            let key = format!("{}:{}", type_key, u);
                            if seen_values.insert(key) {
                                constants.push((
                                    type_key.clone(),
                                    format_value_code(&type_key, &u),
                                ));
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    constants
}

/// Map a Solidity type_string to a dictionary type key.
fn type_key_from_type_string(ts: &str) -> String {
    let ts = ts.trim();
    if ts.starts_with("uint") {
        // e.g. "uint256", "uint8"
        if ts.starts_with("uint") && ts[4..].parse::<u32>().is_ok() {
            return ts.to_string();
        }
        return "uint256".to_string();
    }
    if ts.starts_with("int") && !ts.starts_with("internal") {
        if ts[3..].parse::<u32>().is_ok() {
            return ts.to_string();
        }
        return "int256".to_string();
    }
    if ts == "address" || ts == "address payable" {
        return "address".to_string();
    }
    // For rational_const, literal types, etc. — default to uint256
    if ts.contains("int_const") || ts.contains("rational_const") || ts.contains("literal") {
        return "uint256".to_string();
    }
    String::new()
}

/// Format a U256 value as Rust code for seed_constants.
fn format_value_code(type_key: &str, val: &alloy_primitives::U256) -> String {
    if type_key.starts_with("uint") {
        let bits: u16 = type_key[4..].parse().unwrap_or(256);
        // Use compact representation when possible
        if *val <= alloy_primitives::U256::from(u64::MAX) {
            format!(
                "(\"{}\".into(), Value::uint({}, U256::from({}u64)))",
                type_key, bits, val
            )
        } else {
            format!(
                "(\"{}\".into(), Value::uint({}, U256::from_str_radix(\"{}\", 10).unwrap()))",
                type_key, bits, val
            )
        }
    } else if type_key.starts_with("int") {
        let bits: u16 = type_key[3..].parse().unwrap_or(256);
        if *val <= alloy_primitives::U256::from(u64::MAX) {
            format!(
                "(\"{}\".into(), Value::uint({}, U256::from({}u64)))",
                type_key, bits, val
            )
        } else {
            format!(
                "(\"{}\".into(), Value::uint({}, U256::from_str_radix(\"{}\", 10).unwrap()))",
                type_key, bits, val
            )
        }
    } else {
        format!(
            "(\"{}\".into(), Value::uint(256, U256::from({}u64)))",
            type_key,
            if *val <= alloy_primitives::U256::from(u64::MAX) {
                val.to_string()
            } else {
                "0".to_string()
            }
        )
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

    // 4b. Extract AST constants for dictionary seeding
    let ast_constants = extract_ast_constants(&ctx);

    // 5. Compute union source filter across all selected harnesses
    let source_filter = compute_source_filter_union(&ctx, &harnesses);

    // 6. Transpile once with the union filter
    let mut transpile_config = sol_codegen::config::TranspileConfig::default();
    transpile_config.source_filter = Some(source_filter.clone());
    transpile_config.module_prefix = Some("contracts".to_string());
    let transpiled_files = sol_codegen::transpile_files(&ctx, transpile_config);

    // 7. Generate single output crate
    let output_dir = &config.output_dir;
    std::fs::create_dir_all(output_dir)?;
    std::fs::create_dir_all(output_dir.join("src").join("contracts"))?;
    std::fs::create_dir_all(output_dir.join("tests"))?;

    // 7b. Write transpiled contract files
    for (filename, content) in &transpiled_files {
        let target = if filename == "lib.rs" {
            output_dir.join("src/contracts/mod.rs")
        } else {
            output_dir.join("src/contracts").join(filename)
        };
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&target, content)?;
    }

    // 7c. Append re-exports to contracts/mod.rs so generated tests can use
    // `contracts::ContractName` instead of the full nested module path.
    // The test harness module already does `pub use crate::contracts::src::*`
    // so re-exporting from the test module gives us all handler structs.
    {
        let mod_rs_path = output_dir.join("src/contracts/mod.rs");
        let mut reexports = String::new();
        let test_dir = output_dir.join("src/contracts/test");
        for harness in &harnesses {
            // Transpiler uses .to_lowercase() for module names (no underscores)
            let harness_mod = harness.contract_name.to_lowercase();
            // Only add re-export if the module file actually exists (inner contracts
            // like Properties/TargetFunctions don't get their own module file)
            if !test_dir.join(format!("{}.rs", harness_mod)).exists() {
                continue;
            }
            // The test module (e.g. test::synthlendtest) re-exports all src contracts
            // plus the harness struct itself. Glob re-export from there.
            reexports.push_str(&format!(
                "pub use self::test::{}::*;\n",
                harness_mod
            ));
        }
        if !reexports.is_empty() {
            let mut existing = std::fs::read_to_string(&mod_rs_path).unwrap_or_default();
            existing.push_str("\n// Re-exports for generated harness tests\n");
            existing.push_str(&reexports);
            std::fs::write(&mod_rs_path, existing)?;
        }
    }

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
            template::gen_harness_test_file_runtime(harness, config.num_actors, &crate_name, &ast_constants);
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

    // 8b. Write libfuzzer dictionary file
    {
        let actors = crate::runtime::build_actors(config.num_actors);
        let dict_path = output_dir.join("dictionary.txt");
        crate::dictionary::write_libfuzzer_dictionary(&dict_path, &actors);
        all_files_written.push(dict_path);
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
