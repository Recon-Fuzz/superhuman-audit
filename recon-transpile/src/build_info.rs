//! Foundry build-info discovery and parsing.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use solc_ast_rs::ast::context::ASTContext;
use solc_ast_rs::ast::reader::ASTReader;
use solc_ast_rs::NodeId;

/// Error type for build-info operations.
#[derive(Debug, thiserror::Error)]
pub enum BuildInfoError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("AST read error: {0}")]
    AstRead(String),
    #[error("No build-info found in {0}")]
    NoBuildInfo(String),
}

/// Find the most recent build-info JSON file.
pub fn find_build_info(foundry_root: &Path) -> Result<PathBuf, BuildInfoError> {
    let build_info_dir = foundry_root.join("out").join("build-info");
    if !build_info_dir.exists() {
        return Err(BuildInfoError::NoBuildInfo(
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

    entries.sort_by(|a, b| {
        let a_time = a.metadata().and_then(|m| m.modified()).ok();
        let b_time = b.metadata().and_then(|m| m.modified()).ok();
        b_time.cmp(&a_time)
    });

    entries
        .first()
        .map(|e| e.path())
        .ok_or_else(|| BuildInfoError::NoBuildInfo(build_info_dir.display().to_string()))
}

/// Parse build-info JSON into ASTContext + source unit IDs.
/// Supports both old Forge format (output.sources embedded) and new Forge 1.5.x format
/// (ASTs in per-contract JSON files under out/).
pub fn parse_build_info(path: &Path) -> Result<(ASTContext, Vec<NodeId>), BuildInfoError> {
    let json_str = std::fs::read_to_string(path)?;
    let json: serde_json::Value = serde_json::from_str(&json_str)?;

    // Try old format: build-info has { output: { sources: { ... } } }
    if let Some(output) = json.get("output") {
        if let Some(sources) = output.get("sources") {
            if sources.is_object() && !sources.as_object().unwrap().is_empty() {
                let (ctx, source_units) = ASTReader::read(output, None)
                    .map_err(|e| BuildInfoError::AstRead(format!("{:?}", e)))?;
                return Ok((ctx, source_units));
            }
        }
    }

    // New Forge 1.5.x format: ASTs are in per-contract JSON files under the out/ directory.
    let out_dir = path
        .parent()
        .and_then(|p| p.parent())
        .ok_or_else(|| BuildInfoError::AstRead("cannot find out/ dir from build-info path".into()))?;

    parse_forge_output_dir(out_dir)
}

fn parse_forge_output_dir(out_dir: &Path) -> Result<(ASTContext, Vec<NodeId>), BuildInfoError> {
    let mut seen_paths: HashSet<String> = HashSet::new();
    let mut ast_nodes = Vec::new();

    for entry in std::fs::read_dir(out_dir)? {
        let entry = entry?;
        let dir_path = entry.path();
        if !dir_path.is_dir() {
            continue;
        }
        let dir_name = dir_path.file_name().unwrap_or_default().to_string_lossy();
        if dir_name == "build-info" || dir_name == "cache" {
            continue;
        }

        for json_entry in std::fs::read_dir(&dir_path)? {
            let json_entry = json_entry?;
            let json_path = json_entry.path();
            if json_path.extension().map(|e| e == "json").unwrap_or(false) {
                let json_str = std::fs::read_to_string(&json_path)?;
                let json: serde_json::Value = serde_json::from_str(&json_str)?;

                if let Some(ast) = json.get("ast") {
                    if let Some(abs_path) = ast.get("absolutePath").and_then(|v| v.as_str()) {
                        if seen_paths.insert(abs_path.to_string()) {
                            ast_nodes.push(ast.clone());
                        }
                    }
                }
            }
        }
    }

    if ast_nodes.is_empty() {
        return Err(BuildInfoError::AstRead(
            "no ASTs found in Forge output directory".into(),
        ));
    }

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
        .map_err(|e| BuildInfoError::AstRead(format!("{:?}", e)))?;

    Ok((ctx, source_units))
}
