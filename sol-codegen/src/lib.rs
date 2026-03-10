pub mod config;
pub mod codegen;
pub mod names;
pub mod type_mapping;
pub mod declarations;
pub mod expressions;
pub mod statements;
pub mod yul;
pub mod inheritance;
pub mod modifiers;
pub mod storage_layout;
pub mod dispatch;
pub mod storage_ref;
pub mod proxy;

pub use codegen::source_unit_path;
use codegen::CodegenCtx;
use config::TranspileConfig;
use solc_ast_rs::ast::context::ASTContext;

/// Transpile a Solidity AST into Rust source code (single string).
///
/// For single-source-unit projects, output is flat.
/// For multi-source-unit projects, each source unit is wrapped in a `pub mod` block
/// with ImportDirective-driven `use` statements between modules.
pub fn transpile(ctx: &ASTContext, config: TranspileConfig) -> String {
    let mut codegen = CodegenCtx::new(ctx, config);
    codegen.generate()
}

/// Transpile a Solidity AST into multiple Rust files (one per source unit).
///
/// Returns a list of (relative_path, content) pairs.
/// The first entry is always `lib.rs` with `mod` declarations.
/// Remaining entries are `<module_name>.rs` files for each source unit.
/// Result of transpilation: generated files + metadata.
pub struct TranspileResult {
    pub files: Vec<(String, String)>,
    /// Total number of coverage edge IDs allocated during transpilation.
    pub coverage_edge_count: usize,
}

pub fn transpile_files(ctx: &ASTContext, config: TranspileConfig) -> Vec<(String, String)> {
    let result = transpile_files_with_coverage(ctx, config);
    result.files
}

pub fn transpile_files_with_coverage(ctx: &ASTContext, config: TranspileConfig) -> TranspileResult {
    let mut codegen = CodegenCtx::new(ctx, config);
    let files = codegen.generate_files();
    TranspileResult {
        files,
        coverage_edge_count: codegen.next_edge_id,
    }
}
