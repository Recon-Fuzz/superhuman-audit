use std::collections::HashSet;
use std::path::PathBuf;
use std::process::Command;

use clap::{Parser, Subcommand};
use heck::ToSnakeCase;
use recon_fuzzer::scaffold::{ScaffoldConfig, scaffold_all, find_build_info, parse_build_info};
use solc_ast_rs::ast::nodes::ASTNode;

#[derive(Parser)]
#[command(name = "recon", about = "Stateful fuzzing framework for Solidity")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Build: compile Foundry project, transpile, and scaffold proptest crate
    Build {
        /// Path to the Foundry project root
        #[arg(long, default_value = ".")]
        foundry_root: PathBuf,
        /// Specific harness contract name to target (default: all harnesses)
        #[arg(long)]
        harness: Option<String>,
        /// Output directory for the generated crate
        #[arg(long, default_value = "recon")]
        output: PathBuf,
        /// Number of actor addresses for caller rotation
        #[arg(long, default_value = "3")]
        actors: usize,
        /// Skip `forge build` (assume already built)
        #[arg(long)]
        skip_forge: bool,
    },
    /// Test: execute generated proptest crate
    Test {
        /// Output directory containing the generated crate
        #[arg(long, default_value = "recon")]
        output: PathBuf,
        /// Specific harness to test (default: all)
        #[arg(long)]
        harness: Option<String>,
        /// Additional arguments to pass to `cargo test`
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },
    /// Run: alias for `test`
    Run {
        /// Output directory containing the generated crate
        #[arg(long, default_value = "recon")]
        output: PathBuf,
        /// Specific harness to test (default: all)
        #[arg(long)]
        harness: Option<String>,
        /// Additional arguments to pass to `cargo test`
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },
    /// Transpile: convert all Solidity contracts to Rust (no harness required)
    Transpile {
        /// Path to the Foundry project root
        #[arg(long, default_value = ".")]
        foundry_root: PathBuf,
        /// Output directory for the generated crate
        #[arg(long, default_value = "rust-ctf")]
        output: PathBuf,
        /// Skip `forge build` (assume already built)
        #[arg(long)]
        skip_forge: bool,
    },
    /// Clean: remove the generated crate directory
    Clean {
        /// Output directory to remove
        #[arg(long, default_value = "recon")]
        output: PathBuf,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Build {
            foundry_root,
            harness,
            output,
            actors,
            skip_forge,
        } => {
            // Run forge build if not skipped
            if !skip_forge {
                eprintln!("[recon] Running forge build --build-info...");
                let status = Command::new("forge")
                    .args(["build", "--build-info"])
                    .current_dir(&foundry_root)
                    .status();

                match status {
                    Ok(s) if s.success() => {
                        eprintln!("[recon] Forge build succeeded.");
                    }
                    Ok(s) => {
                        eprintln!("[recon] Forge build failed with exit code: {}", s);
                        std::process::exit(1);
                    }
                    Err(e) => {
                        eprintln!("[recon] Failed to run forge: {}", e);
                        eprintln!("[recon] Make sure Foundry is installed (https://book.getfoundry.sh/)");
                        std::process::exit(1);
                    }
                }
            }

            let config = ScaffoldConfig {
                foundry_root,
                output_dir: output,
                harness_name: harness,
                num_actors: actors,
                ..Default::default()
            };

            match scaffold_all(&config) {
                Ok(results) => {
                    eprintln!(
                        "[recon] Scaffold complete! {} harness(es) → {}",
                        results.len(),
                        config.output_dir.display(),
                    );
                    for result in &results {
                        eprintln!(
                            "  {} — {} actions, {} invariants",
                            result.harness_name,
                            result.num_actions,
                            result.num_invariants,
                        );
                    }
                    eprintln!();
                    eprintln!("Run `recon test` to start fuzzing.");
                }
                Err(e) => {
                    eprintln!("[recon] Error: {}", e);
                    std::process::exit(1);
                }
            }
        }

        Commands::Transpile {
            foundry_root,
            output,
            skip_forge,
        } => {
            if !skip_forge {
                eprintln!("[recon] Running forge build --build-info...");
                let status = Command::new("forge")
                    .args(["build", "--build-info"])
                    .current_dir(&foundry_root)
                    .status();
                match status {
                    Ok(s) if s.success() => eprintln!("[recon] Forge build succeeded."),
                    Ok(s) => {
                        eprintln!("[recon] Forge build failed: {}", s);
                        std::process::exit(1);
                    }
                    Err(e) => {
                        eprintln!("[recon] Failed to run forge: {}", e);
                        std::process::exit(1);
                    }
                }
            }

            match transpile_all(&foundry_root, &output) {
                Ok(count) => {
                    eprintln!("[recon] Transpiled {} source units → {}", count, output.display());
                }
                Err(e) => {
                    eprintln!("[recon] Error: {}", e);
                    std::process::exit(1);
                }
            }
        }

        Commands::Test { output, harness, args } | Commands::Run { output, harness, args } => {
            run_tests(&output, harness.as_deref(), &args);
        }

        Commands::Clean { output } => {
            if output.exists() {
                eprintln!("[recon] Removing {}...", output.display());
                std::fs::remove_dir_all(&output).expect("Failed to remove output directory");
                eprintln!("[recon] Cleaned.");
            } else {
                eprintln!(
                    "[recon] Nothing to clean (directory '{}' does not exist).",
                    output.display()
                );
            }
        }
    }
}

fn transpile_all(foundry_root: &PathBuf, output: &PathBuf) -> Result<usize, String> {
    let build_info_path = find_build_info(foundry_root).map_err(|e| format!("{}", e))?;
    let (ctx, _source_units) = parse_build_info(&build_info_path).map_err(|e| format!("{}", e))?;

    // Build source filter: include everything except forge-std, test/, and script/
    let mut source_filter: HashSet<i64> = HashSet::new();
    for (id, node) in ctx.iter() {
        if let ASTNode::SourceUnit(su) = node {
            let path = &su.absolute_path;
            let path_lower = path.to_lowercase();
            // Exclude forge-std
            if path_lower.contains("forge-std") || path_lower.contains("forge_std") {
                continue;
            }
            // Exclude test/ and script/ directories
            if path_lower.starts_with("test/") || path_lower.starts_with("script/") {
                continue;
            }
            if path_lower.contains("/test/") || path_lower.contains("/script/") {
                continue;
            }
            source_filter.insert(*id);
        }
    }

    let count = source_filter.len();

    // Transpile
    let mut transpile_config = sol_codegen::config::TranspileConfig::default();
    transpile_config.source_filter = Some(source_filter.clone());
    transpile_config.module_prefix = Some("contracts".to_string());
    let transpiled_files = sol_codegen::transpile_files(&ctx, transpile_config);

    // Write output
    std::fs::create_dir_all(output.join("src").join("contracts")).map_err(|e| format!("{}", e))?;

    // Write transpiled contracts
    for (filename, content) in &transpiled_files {
        let target_path = if filename == "lib.rs" {
            output.join("src").join("contracts").join("mod.rs")
        } else {
            output.join("src").join("contracts").join(filename)
        };
        if let Some(parent) = target_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}", e))?;
        }
        std::fs::write(&target_path, content).map_err(|e| format!("{}", e))?;
    }

    // src/lib.rs
    let lib_rs = recon_fuzzer::template::gen_lib_rs();
    std::fs::write(output.join("src").join("lib.rs"), lib_rs).map_err(|e| format!("{}", e))?;

    // Cargo.toml
    let ws_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(|p| p.canonicalize().unwrap_or_else(|_| p.to_path_buf()))
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    let cargo_toml = format!(
        r#"[package]
name = "rust-ctf"
version = "0.1.0"
edition = "2021"

[workspace]

[dependencies]
sol-sym-engine = {{ path = "{ws_root}/sol-sym-engine" }}
recon-fuzzer = {{ path = "{ws_root}/recon-fuzzer" }}
alloy-primitives = {{ version = "1", features = ["serde"] }}
serde = {{ version = "1", features = ["derive"] }}
serde_json = "1"
indexmap = {{ version = "2", features = ["serde"] }}
"#,
        ws_root = ws_root.display()
    );
    std::fs::write(output.join("Cargo.toml"), &cargo_toml).map_err(|e| format!("{}", e))?;

    // cargo fmt (best-effort)
    let _ = std::process::Command::new("cargo")
        .arg("fmt")
        .current_dir(output)
        .output();

    Ok(count)
}

fn run_tests(output: &PathBuf, harness: Option<&str>, args: &[String]) {
    if !output.join("Cargo.toml").exists() {
        eprintln!(
            "[recon] No Cargo.toml in '{}'. Run `recon build` first.",
            output.display()
        );
        std::process::exit(1);
    }

    let mut cmd = Command::new("cargo");
    cmd.arg("test");

    // If a specific harness is requested, map to --test {snake_name}
    if let Some(name) = harness {
        let snake = name.to_snake_case();
        cmd.arg("--test").arg(&snake);
    }

    cmd.arg("--").arg("--nocapture");

    for arg in args {
        cmd.arg(arg);
    }

    cmd.current_dir(output);

    eprintln!(
        "[recon] Running tests in {}{}...",
        output.display(),
        harness
            .map(|h| format!(" (harness: {})", h))
            .unwrap_or_default()
    );

    match cmd.status() {
        Ok(s) if s.success() => {
            eprintln!("[recon] All tests passed (no invariant violations).");
        }
        Ok(_) => {
            eprintln!("[recon] Tests failed — invariant violated (BUG FOUND).");
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("[recon] Failed to run cargo test: {}", e);
            std::process::exit(1);
        }
    }
}
