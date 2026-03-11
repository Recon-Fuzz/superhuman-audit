use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::{Parser, Subcommand};
use solc_ast_rs::ast::nodes::ASTNode;

#[derive(Parser)]
#[command(name = "rt", about = "Recon Transpile -- Solidity-to-Rust transpiler")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Transpile all Solidity contracts to Rust
    Transpile {
        /// Path to the Foundry project root
        #[arg(long, default_value = ".")]
        foundry_root: PathBuf,
        /// Output directory
        #[arg(long, short, default_value = "recon")]
        output: PathBuf,
        /// Skip `forge build` (assume already built)
        #[arg(long)]
        skip_forge: bool,
        /// Include test/ and script/ files (normally excluded)
        #[arg(long)]
        no_ignore: bool,
    },
    /// Remove the generated output directory
    Clean {
        /// Output directory to remove
        #[arg(long, short, default_value = "recon")]
        output: PathBuf,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Transpile { foundry_root, output, skip_forge, no_ignore } => {
            run_forge_build(&foundry_root, skip_forge);
            match transpile_all(&foundry_root, &output, no_ignore) {
                Ok(count) => eprintln!("[rt] Transpiled {} source units -> {}", count, output.display()),
                Err(e) => fatal(&e),
            }
        }

        Commands::Clean { output } => {
            if output.exists() {
                eprintln!("[rt] Removing {}...", output.display());
                std::fs::remove_dir_all(&output).expect("Failed to remove output directory");
                eprintln!("[rt] Cleaned.");
            } else {
                eprintln!("[rt] Nothing to clean ('{}' does not exist).", output.display());
            }
        }
    }
}

fn fatal(msg: &str) -> ! {
    eprintln!("[rt] Error: {}", msg);
    std::process::exit(1);
}

fn run_forge_build(foundry_root: &Path, skip: bool) {
    if skip { return; }
    eprintln!("[rt] Running forge build --build-info...");
    match Command::new("forge")
        .args(["build", "--build-info"])
        .current_dir(foundry_root)
        .status()
    {
        Ok(s) if s.success() => eprintln!("[rt] Forge build succeeded."),
        Ok(s) => fatal(&format!("forge build failed (exit {})", s)),
        Err(e) => fatal(&format!("failed to run forge: {} -- is Foundry installed?", e)),
    }
}

fn transpile_all(foundry_root: &Path, output: &Path, no_ignore: bool) -> Result<usize, String> {
    eprintln!("[rt] Finding build-info...");
    let build_info_path = recon_transpile::build_info::find_build_info(foundry_root).map_err(|e| format!("{}", e))?;
    eprintln!("[rt] Parsing build-info ({})...", build_info_path.display());
    let parse_start = std::time::Instant::now();
    let (ctx, _) = recon_transpile::build_info::parse_build_info(&build_info_path).map_err(|e| format!("{}", e))?;
    eprintln!("[rt] Parsed AST in {:.1}s ({} nodes)", parse_start.elapsed().as_secs_f64(), ctx.iter().count());

    let mut source_filter: HashSet<i64> = HashSet::new();
    for (id, node) in ctx.iter() {
        if let ASTNode::SourceUnit(su) = node {
            let p = su.absolute_path.to_lowercase();
            if p.contains("forge-std") || p.contains("forge_std") { continue; }
            if p.contains("setup-helpers") || p.contains("setup_helpers") || p.contains("setup-utils") || p.contains("setup_utils") { continue; }
            if p.contains("chimera") { continue; }
            if !no_ignore {
                if p.starts_with("test/") || p.starts_with("tests/") || p.starts_with("script/") || p.starts_with("scripts/") { continue; }
                if p.contains("/test/") || p.contains("/tests/") || p.contains("/script/") || p.contains("/scripts/") { continue; }
            }
            source_filter.insert(*id);
        }
    }

    let count = source_filter.len();
    eprintln!("[rt] Transpiling {} source units...", count);

    let transpile_start = std::time::Instant::now();
    let mut transpile_config = sol_codegen::config::TranspileConfig::default();
    transpile_config.source_filter = Some(source_filter);
    transpile_config.module_prefix = Some("contracts".to_string());
    let transpile_result = sol_codegen::transpile_files_with_coverage(&ctx, transpile_config);
    let transpiled_files = transpile_result.files;
    let coverage_edge_count = transpile_result.coverage_edge_count;
    eprintln!("[rt] Transpiled {} files in {:.1}s ({} coverage edges)", transpiled_files.len(), transpile_start.elapsed().as_secs_f64(), coverage_edge_count);

    std::fs::create_dir_all(output.join("src/contracts")).map_err(|e| format!("{}", e))?;

    for (filename, content) in &transpiled_files {
        let target = if filename == "lib.rs" {
            output.join("src/contracts/mod.rs")
        } else {
            output.join("src/contracts").join(filename)
        };
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}", e))?;
        }
        std::fs::write(&target, content).map_err(|e| format!("{}", e))?;
    }

    // Write lib.rs with pub use re-exports so child modules can `use crate::*;`
    let lib_rs = format!(
        r#"#![allow(
    unused_variables,
    unused_mut,
    unused_imports,
    unused_assignments,
    unused_must_use,
    unreachable_code,
    non_snake_case,
    dead_code,
    non_camel_case_types,
    non_upper_case_globals,
    ambiguous_glob_reexports
)]
pub use alloy_primitives::{{keccak256, I256, U256}};
pub use indexmap::IndexMap;
pub use recon_transpile::dsl::{{
    deploy, rt_contract, AddressExt, CallBuilder, Constructable, ContractApi, CreateBuilder,
    DeployBuilder, DeployTarget, ExecCtxDeploy, TypedCallBuilder,
}};
pub use sol_sym_engine::abi;
pub use sol_sym_engine::arithmetic;
pub use sol_sym_engine::array;
pub use sol_sym_engine::bitwise;
pub use sol_sym_engine::calls;
pub use sol_sym_engine::cast;
pub use sol_sym_engine::comparison;
pub use sol_sym_engine::context::{{ArithGuard, ArithMode, ExecCtx}};
pub use sol_sym_engine::errors::{{EngineResult, Revert}};
pub use sol_sym_engine::events;
pub use sol_sym_engine::mapping;
pub use sol_sym_engine::value::{{IntoValue, Value}};
pub use sol_sym_engine::yul_ops;
pub use sol_sym_engine::{{fn_guard, revert, sol_struct, unchecked, yul_hex}};
pub mod contracts;

/// Total number of codegen-instrumented coverage edges.
pub const __COVERAGE_EDGE_COUNT: usize = {};
"#,
        coverage_edge_count,
    );
    std::fs::write(output.join("src/lib.rs"), lib_rs).map_err(|e| format!("{}", e))?;

    eprintln!("[rt] Running cargo fmt...");
    let _ = Command::new("cargo").arg("fmt").current_dir(output).output();
    eprintln!("[rt] Running cargo fix...");
    let _ = Command::new("cargo").args(["fix", "--allow-dirty"]).current_dir(output).output();

    Ok(count)
}
