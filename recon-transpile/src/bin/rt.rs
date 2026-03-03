use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::{Parser, Subcommand};
use heck::ToSnakeCase;
use recon_transpile::scaffold::{ScaffoldConfig, scaffold_all, find_build_info, parse_build_info};
use solc_ast_rs::ast::nodes::ASTNode;

#[derive(Parser)]
#[command(name = "rt", about = "Recon Transpile — Solidity-to-Rust transpiler + stateful fuzzing")]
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
    /// Transpile + scaffold proptest-state-machine harnesses
    Build {
        /// Path to the Foundry project root
        #[arg(long, default_value = ".")]
        foundry_root: PathBuf,
        /// Specific harness contract name (default: all)
        #[arg(long)]
        harness: Option<String>,
        /// Output directory
        #[arg(long, short, default_value = "recon")]
        output: PathBuf,
        /// Number of actor addresses for caller rotation
        #[arg(long, default_value = "3")]
        actors: usize,
        /// Skip `forge build` (assume already built)
        #[arg(long)]
        skip_forge: bool,
    },
    /// Run generated proptest harnesses
    Test {
        /// Output directory containing the generated crate
        #[arg(long, short, default_value = "recon")]
        output: PathBuf,
        /// Specific harness to test (default: all)
        #[arg(long)]
        harness: Option<String>,
        /// Additional arguments to pass to `cargo test`
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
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
                Ok(count) => eprintln!("[rt] Transpiled {} source units → {}", count, output.display()),
                Err(e) => fatal(&e),
            }
        }

        Commands::Build { foundry_root, harness, output, actors, skip_forge } => {
            run_forge_build(&foundry_root, skip_forge);

            let config = ScaffoldConfig {
                foundry_root,
                output_dir: output,
                harness_name: harness,
                num_actors: actors,
                ..Default::default()
            };

            match scaffold_all(&config) {
                Ok(results) => {
                    eprintln!("[rt] Scaffold complete! {} harness(es) → {}", results.len(), config.output_dir.display());
                    for r in &results {
                        eprintln!("  {} — {} actions, {} invariants", r.harness_name, r.num_actions, r.num_invariants);
                    }
                    eprintln!("\nRun `rt test` to start fuzzing.");
                }
                Err(e) => fatal(&format!("{}", e)),
            }
        }

        Commands::Test { output, harness, args } => {
            run_tests(&output, harness.as_deref(), &args);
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
        Err(e) => fatal(&format!("failed to run forge: {} — is Foundry installed?", e)),
    }
}

fn transpile_all(foundry_root: &Path, output: &Path, no_ignore: bool) -> Result<usize, String> {
    let build_info_path = find_build_info(foundry_root).map_err(|e| format!("{}", e))?;
    let (ctx, _) = parse_build_info(&build_info_path).map_err(|e| format!("{}", e))?;

    let mut source_filter: HashSet<i64> = HashSet::new();
    for (id, node) in ctx.iter() {
        if let ASTNode::SourceUnit(su) = node {
            let p = su.absolute_path.to_lowercase();
            // forge-std is ALWAYS ignored (too large, not needed for transpilation)
            if p.contains("forge-std") || p.contains("forge_std") { continue; }
            if !no_ignore {
                if p.starts_with("test/") || p.starts_with("script/") { continue; }
                if p.contains("/test/") || p.contains("/script/") { continue; }
            }
            source_filter.insert(*id);
        }
    }

    let count = source_filter.len();

    let mut transpile_config = sol_codegen::config::TranspileConfig::default();
    transpile_config.source_filter = Some(source_filter);
    transpile_config.module_prefix = Some("contracts".to_string());
    let transpiled_files = sol_codegen::transpile_files(&ctx, transpile_config);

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

    let lib_rs = recon_transpile::template::gen_lib_rs();
    std::fs::write(output.join("src/lib.rs"), lib_rs).map_err(|e| format!("{}", e))?;

    let ws_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(|p| p.canonicalize().unwrap_or_else(|_| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));

    let crate_name = output
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("recon");

    let cargo_toml = format!(
        r#"[package]
name = "{crate_name}"
version = "0.1.0"
edition = "2021"

[workspace]

[dependencies]
sol-sym-engine = {{ path = "{ws_root}/sol-sym-engine" }}
recon-transpile = {{ path = "{ws_root}/recon-transpile" }}
alloy-primitives = {{ version = "1", features = ["serde"] }}
serde = {{ version = "1", features = ["derive"] }}
serde_json = "1"
indexmap = {{ version = "2", features = ["serde"] }}
"#,
        crate_name = crate_name,
        ws_root = ws_root.display(),
    );
    std::fs::write(output.join("Cargo.toml"), &cargo_toml).map_err(|e| format!("{}", e))?;

    let _ = Command::new("cargo").arg("fmt").current_dir(output).output();
    let _ = Command::new("cargo").args(["fix", "--allow-dirty"]).current_dir(output).output();

    Ok(count)
}

fn run_tests(output: &Path, harness: Option<&str>, extra_args: &[String]) {
    if !output.join("Cargo.toml").exists() {
        fatal(&format!("No Cargo.toml in '{}'. Run `rt build` first.", output.display()));
    }

    let mut cmd = Command::new("cargo");
    cmd.arg("test");

    if let Some(name) = harness {
        cmd.arg("--test").arg(name.to_snake_case());
    }

    cmd.arg("--").arg("--nocapture");
    for arg in extra_args {
        cmd.arg(arg);
    }
    cmd.current_dir(output);

    eprintln!(
        "[rt] Running tests in {}{}...",
        output.display(),
        harness.map(|h| format!(" (harness: {})", h)).unwrap_or_default()
    );

    match cmd.status() {
        Ok(s) if s.success() => eprintln!("[rt] All tests passed."),
        Ok(_) => fatal("Tests failed — invariant violated (BUG FOUND)."),
        Err(e) => fatal(&format!("Failed to run cargo test: {}", e)),
    }
}
