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
pub mod abi_codegen;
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
pub fn transpile_files(ctx: &ASTContext, config: TranspileConfig) -> Vec<(String, String)> {
    let mut codegen = CodegenCtx::new(ctx, config);
    codegen.generate_files()
}
