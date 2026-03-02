/// Configuration for the transpiler.
#[derive(Debug, Clone)]
pub struct TranspileConfig {
    /// Solidity compiler version (determines default checked/unchecked mode).
    pub compiler_version: semver::Version,
    /// Whether to generate debug logging (event console.log equivalents).
    pub debug_events: bool,
    /// Whether to generate inline comments with original Solidity source.
    pub emit_comments: bool,
    /// Whether to generate dispatch tables for contracts.
    pub emit_dispatch_table: bool,
    /// Map of contract name → (creation_bytecode_hex, runtime_bytecode_hex).
    /// Populated from solc compiler output for type(C).creationCode/runtimeCode resolution.
    pub bytecodes: std::collections::HashMap<String, (String, String)>,
    /// If set, only transpile source units whose NodeId is in this set.
    /// When None, all source units are transpiled.
    pub source_filter: Option<std::collections::HashSet<i64>>,
    /// Module prefix for crate-relative import paths.
    /// E.g., "contracts" generates `crate::contracts::module` instead of `crate::module`.
    pub module_prefix: Option<String>,
}

impl TranspileConfig {
    /// Default checked arithmetic (>= 0.8.0).
    pub fn is_checked_default(&self) -> bool {
        self.compiler_version >= semver::Version::new(0, 8, 0)
    }
}

impl Default for TranspileConfig {
    fn default() -> Self {
        Self {
            compiler_version: semver::Version::new(0, 8, 0),
            debug_events: true,
            emit_comments: true,
            emit_dispatch_table: true,
            bytecodes: std::collections::HashMap::new(),
            source_filter: None,
            module_prefix: None,
        }
    }
}
