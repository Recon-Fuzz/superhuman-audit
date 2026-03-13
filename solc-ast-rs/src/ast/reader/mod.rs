mod modern;

pub use modern::*;

use crate::ast::context::{ASTContext, ContextError};
use crate::ast::node_id::NodeId;

use serde_json::Value;
use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use thiserror::Error;

/// Counter for generating synthetic node IDs for nodes that lack them (e.g., Yul nodes
/// in older Solidity compiler output). Starts at -1_000_000 to avoid collisions with
/// real node IDs (which are positive) and the builtin sentinel (-1).
static SYNTHETIC_ID_SEQ: AtomicI64 = AtomicI64::new(-1_000_000);

/// Generate a unique synthetic node ID.
pub(crate) fn next_synthetic_id() -> NodeId {
    SYNTHETIC_ID_SEQ.fetch_sub(1, Ordering::Relaxed)
}

/// Errors from AST reading.
#[derive(Error, Debug)]
pub enum ReaderError {
    #[error("Unknown node type: {0}")]
    UnknownNodeType(String),
    #[error("Missing required field '{field}' in {node_type} (id={id})")]
    MissingField {
        node_type: String,
        field: String,
        id: NodeId,
    },
    #[error("Invalid field value for '{field}' in {node_type}: {details}")]
    InvalidField {
        node_type: String,
        field: String,
        details: String,
    },
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Context error: {0}")]
    Context(#[from] ContextError),
}

/// Source file map: maps file index to (filename, source content).
pub type FileMap = HashMap<String, String>;

/// The main AST reader. Converts Solc JSON output to a typed AST.
///
/// This is the Rust equivalent of the TypeScript `ASTReader` class.
/// Only supports modern AST format (Solidity >= 0.5.0, uses `nodeType` field).
pub struct ASTReader;

impl ASTReader {
    /// Read one or more SourceUnit nodes from Solc compiler output.
    ///
    /// Supports multiple input formats:
    ///
    /// 1. **Standard JSON** (`solc --standard-json`):
    ///    `{ "sources": { "file.sol": { "ast": {...} } } }`
    ///
    /// 2. **Combined JSON** (`solc --combined-json ast`):
    ///    `{ "contracts": {...}, "sourceList": [...], "sources": { "file.sol": { "AST": {...} } } }`
    ///    Note: uses uppercase `"AST"` key.
    ///
    /// 3. **Foundry/Hardhat build-info**:
    ///    `{ "output": { "sources": { "file.sol": { "ast": {...} } } }, "solcVersion": "..." }`
    ///
    /// 4. **Single AST node** (e.g., a SourceUnit directly):
    ///    `{ "nodeType": "SourceUnit", ... }`
    ///
    /// Returns a context containing all parsed nodes and the list of SourceUnit IDs.
    pub fn read(
        data: &Value,
        _sources: Option<&FileMap>,
    ) -> Result<(ASTContext, Vec<NodeId>), ReaderError> {
        let mut ctx = ASTContext::new();
        let mut source_units = Vec::new();

        // Try to extract source ASTs from the JSON in priority order.

        // Format 1 & 2: Top-level "sources" object (standard-json or combined-json)
        if let Some(sources_obj) = data.get("sources").and_then(|s| s.as_object()) {
            Self::read_sources(sources_obj, &mut ctx, &mut source_units)?;
        }
        // Format 3: Foundry/Hardhat build-info: { "output": { "sources": {...} } }
        else if let Some(output) = data.get("output") {
            if let Some(sources_obj) = output.get("sources").and_then(|s| s.as_object()) {
                Self::read_sources(sources_obj, &mut ctx, &mut source_units)?;
            }
        }
        // Format 4: Single AST node directly (e.g., just a SourceUnit)
        else if data.get("nodeType").is_some() {
            let su_id = modern::convert_modern_node(data, "", &mut ctx)?;
            source_units.push(su_id);
        }

        // Set parent references
        ctx.accept_children();

        Ok((ctx, source_units))
    }

    /// Extract ASTs from a `sources` object.
    /// Handles both lowercase `"ast"` (standard-json, build-info) and
    /// uppercase `"AST"` (combined-json).
    fn read_sources(
        sources_obj: &serde_json::Map<String, Value>,
        ctx: &mut ASTContext,
        source_units: &mut Vec<NodeId>,
    ) -> Result<(), ReaderError> {
        for (source_key, source_val) in sources_obj {
            // Try lowercase "ast" first (standard-json, build-info), then uppercase "AST" (combined-json)
            let ast = source_val.get("ast").or_else(|| source_val.get("AST"));
            if let Some(ast) = ast {
                // Skip empty AST objects (e.g., interface-only sources in build-info)
                if ast.as_object().map_or(false, |o| o.is_empty()) {
                    continue;
                }
                let su_id = modern::convert_modern_node(ast, source_key, ctx)?;
                source_units.push(su_id);
            }
        }
        Ok(())
    }
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

/// Extract a required string field from a JSON value.
pub(crate) fn get_str<'a>(raw: &'a Value, field: &str) -> Result<&'a str, ReaderError> {
    raw.get(field)
        .and_then(|v| v.as_str())
        .ok_or_else(|| ReaderError::MissingField {
            node_type: raw
                .get("nodeType")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string(),
            field: field.to_string(),
            id: raw.get("id").and_then(|v| v.as_i64()).unwrap_or(-1),
        })
}

/// Extract a required i64 field.
pub(crate) fn get_i64(raw: &Value, field: &str) -> Result<i64, ReaderError> {
    raw.get(field)
        .and_then(|v| v.as_i64())
        .ok_or_else(|| ReaderError::MissingField {
            node_type: raw
                .get("nodeType")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string(),
            field: field.to_string(),
            id: raw.get("id").and_then(|v| v.as_i64()).unwrap_or(-1),
        })
}

/// Extract an optional string field.
pub(crate) fn get_opt_str(raw: &Value, field: &str) -> Option<String> {
    raw.get(field)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

/// Extract an optional i64 field.
pub(crate) fn get_opt_i64(raw: &Value, field: &str) -> Option<i64> {
    raw.get(field).and_then(|v| v.as_i64())
}

/// Extract an optional bool field.
pub(crate) fn get_bool(raw: &Value, field: &str) -> bool {
    raw.get(field).and_then(|v| v.as_bool()).unwrap_or(false)
}

/// Extract a node ID from "id" field.
pub(crate) fn get_node_id(raw: &Value) -> Result<NodeId, ReaderError> {
    get_i64(raw, "id")
}

/// Extract a node ID, falling back to a synthetic ID if the field is missing.
/// Used for Yul nodes in older compiler output that lack explicit IDs.
pub(crate) fn get_node_id_or_synthetic(raw: &Value) -> NodeId {
    raw.get("id")
        .and_then(|v| v.as_i64())
        .unwrap_or_else(next_synthetic_id)
}

/// Extract the "src" field, with a fallback for nodes that may lack it.
pub(crate) fn get_src_or_default(raw: &Value) -> String {
    raw.get("src")
        .and_then(|v| v.as_str())
        .unwrap_or("-1:-1:-1")
        .to_string()
}

/// Extract the "src" field.
pub(crate) fn get_src(raw: &Value) -> Result<String, ReaderError> {
    get_str(raw, "src").map(|s| s.to_string())
}

/// Extract type descriptions from a modern AST node.
pub(crate) fn get_type_descriptions(raw: &Value) -> (String, Option<String>) {
    let td = raw.get("typeDescriptions");
    let type_string = td
        .and_then(|td| td.get("typeString"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let type_identifier = td
        .and_then(|td| td.get("typeIdentifier"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    (type_string, type_identifier)
}

/// Extract an array of node IDs from a JSON array of objects with "id" fields.
pub(crate) fn get_node_id_array(raw: &Value, field: &str) -> Vec<NodeId> {
    raw.get(field)
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_i64())
                .collect()
        })
        .unwrap_or_default()
}