use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::{Parser, Subcommand};
use heck::ToSnakeCase;
use recon_transpile::scaffold::{ScaffoldConfig, scaffold_all, find_build_info, parse_build_info};
use solc_ast_rs::ast::nodes::ASTNode;

#[derive(Parser)]
#[command(name = "rt", about = "Recon Transpile — Solidity-to-Rust transpiler + coverage-guided fuzzing")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// One-command setup: forge build + transpile + scaffold harnesses
    Init {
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
    /// Run the fuzzer (random sequences + invariant checking)
    Fuzz {
        /// Output directory containing the generated crate
        #[arg(long, short, default_value = "recon")]
        output: PathBuf,
        /// Specific suite/harness to fuzz (default: all)
        #[arg(long)]
        suite: Option<String>,
        /// Directory for corpus persistence and crash artifacts
        #[arg(long)]
        corpus_dir: Option<PathBuf>,
        /// Number of parallel fuzzing workers (default: 1)
        #[arg(long, default_value = "1")]
        workers: usize,
        /// Additional arguments to pass to `cargo test`
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },
    /// Add a new fuzzing suite (stub)
    Add {
        /// Name of the new suite
        name: String,
        /// Output directory
        #[arg(long, short, default_value = "recon")]
        output: PathBuf,
    },
    /// Replay a regression test or crash file
    Replay {
        /// Name or path of the regression test / crash file
        file: String,
        /// Output directory containing the generated crate
        #[arg(long, short, default_value = "recon")]
        output: PathBuf,
    },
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
    /// Transpile + scaffold fuzz harnesses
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
    /// Mine invariant candidates from state exploration
    Mine {
        /// Output directory containing the generated crate
        #[arg(long, short, default_value = "recon")]
        output: PathBuf,
        /// Number of random sequences to explore
        #[arg(long, default_value = "50")]
        sequences: usize,
        /// Length of each random sequence
        #[arg(long, default_value = "100")]
        seq_len: usize,
        /// Minimum confidence threshold (0.0 - 1.0)
        #[arg(long, default_value = "0.7")]
        min_confidence: f64,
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
        Commands::Init { foundry_root, harness, output, actors, skip_forge } => {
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
                    eprintln!("[rt] Init complete! {} harness(es) → {}", results.len(), config.output_dir.display());
                    for r in &results {
                        eprintln!("  {} — {} actions, {} invariants", r.harness_name, r.num_actions, r.num_invariants);
                    }
                    eprintln!("\nRun `rt fuzz` to start fuzzing.");
                }
                Err(e) => fatal(&format!("{}", e)),
            }
        }

        Commands::Fuzz { output, suite, corpus_dir, workers, args } => {
            // Default corpus dir: {output}/corpus/{suite_name}/ or {output}/corpus/
            let effective_corpus_dir = corpus_dir.unwrap_or_else(|| {
                let base = output.join("corpus");
                if let Some(ref name) = suite {
                    base.join(name.to_snake_case())
                } else {
                    base
                }
            });
            run_tests(&output, suite.as_deref(), &args, &effective_corpus_dir, workers);
        }

        Commands::Add { name, output } => {
            if !output.join("Cargo.toml").exists() {
                fatal(&format!("No Cargo.toml in '{}'. Run `rt init` first.", output.display()));
            }

            let snake_name = name.to_snake_case();
            let tests_dir = output.join("tests");
            std::fs::create_dir_all(&tests_dir).expect("Failed to create tests directory");

            let test_path = tests_dir.join(format!("{}.rs", snake_name));
            if test_path.exists() {
                fatal(&format!("Suite '{}' already exists at {}", name, test_path.display()));
            }

            let crate_name = output
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("recon");

            let template = recon_transpile::template::gen_suite_template(&name, crate_name);
            std::fs::write(&test_path, &template).expect("Failed to write suite template");
            eprintln!("[rt] Created suite template: {}", test_path.display());
            eprintln!("[rt] Edit the file to add your actions and invariants, then run `rt fuzz`.");
        }

        Commands::Replay { file, output } => {
            if !output.join("Cargo.toml").exists() {
                fatal(&format!("No Cargo.toml in '{}'. Run `rt init` first.", output.display()));
            }
            let test_name = file.trim_end_matches(".rs");
            let mut cmd = Command::new("cargo");
            cmd.arg("test")
                .arg("--test")
                .arg(test_name)
                .arg("--")
                .arg("--nocapture")
                .current_dir(&output);
            eprintln!("[rt] Replaying regression test: {}", test_name);
            match cmd.status() {
                Ok(s) if s.success() => eprintln!("[rt] Replay passed (bug no longer reproduces)."),
                Ok(_) => eprintln!("[rt] Replay confirmed: bug still reproduces."),
                Err(e) => fatal(&format!("Failed to run cargo test: {}", e)),
            }
        }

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
                    eprintln!("\nRun `rt fuzz` to start fuzzing.");
                }
                Err(e) => fatal(&format!("{}", e)),
            }
        }

        Commands::Mine { output, sequences, seq_len, min_confidence } => {
            if !output.join("Cargo.toml").exists() {
                fatal(&format!("No Cargo.toml in '{}'. Run `rt init` first.", output.display()));
            }

            let tests_dir = output.join("tests");
            let test_files: Vec<String> = std::fs::read_dir(&tests_dir)
                .unwrap_or_else(|_| fatal("No tests/ directory found"))
                .filter_map(|e| e.ok())
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().to_string();
                    if name.ends_with(".rs") && name != "__mine__.rs" {
                        Some(name.trim_end_matches(".rs").to_string())
                    } else {
                        None
                    }
                })
                .collect();

            if test_files.is_empty() {
                fatal("No test files found. Run `rt init` first.");
            }

            let harness_sources: Vec<(String, String)> = test_files
                .iter()
                .filter_map(|name| {
                    let path = tests_dir.join(format!("{}.rs", name));
                    let source = std::fs::read_to_string(&path).ok()?;
                    let harness = recon_transpile::template::extract_harness_source(&source);
                    Some((name.clone(), harness))
                })
                .collect();

            let mine_test = recon_transpile::template::gen_mine_test(
                &harness_sources, sequences, seq_len, min_confidence,
            );
            let mine_path = tests_dir.join("__mine__.rs");
            std::fs::write(&mine_path, &mine_test).expect("Failed to write mine test");

            eprintln!("[rt] Mining invariants ({} sequences x {} steps)...", sequences, seq_len);
            let mut cmd = Command::new("cargo");
            cmd.arg("test")
                .arg("--test")
                .arg("__mine__")
                .arg("--")
                .arg("--nocapture")
                .current_dir(&output);

            let status = cmd.status();
            let _ = std::fs::remove_file(&mine_path);

            match status {
                Ok(s) if s.success() => eprintln!("[rt] Mining complete."),
                Ok(_) => eprintln!("[rt] Mining finished with errors."),
                Err(e) => fatal(&format!("Failed to run mining: {}", e)),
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
        Err(e) => fatal(&format!("failed to run forge: {} — is Foundry installed?", e)),
    }
}

fn transpile_all(foundry_root: &Path, output: &Path, no_ignore: bool) -> Result<usize, String> {
    eprintln!("[rt] Finding build-info...");
    let build_info_path = find_build_info(foundry_root).map_err(|e| format!("{}", e))?;
    eprintln!("[rt] Parsing build-info ({})...", build_info_path.display());
    let parse_start = std::time::Instant::now();
    let (ctx, _) = parse_build_info(&build_info_path).map_err(|e| format!("{}", e))?;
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

    let lib_rs = format!(
        "{}\n/// Total number of codegen-instrumented coverage edges.\npub const __COVERAGE_EDGE_COUNT: usize = {};\n",
        recon_transpile::template::gen_lib_rs(),
        coverage_edge_count,
    );
    std::fs::write(output.join("src/lib.rs"), lib_rs).map_err(|e| format!("{}", e))?;

    let ws_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(|p| p.canonicalize().unwrap_or_else(|_| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));

    let crate_name = output
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("recon");

    let cargo_toml = recon_transpile::template::gen_cargo_toml(crate_name, &ws_root.display().to_string());
    std::fs::write(output.join("Cargo.toml"), &cargo_toml).map_err(|e| format!("{}", e))?;

    eprintln!("[rt] Running cargo fmt...");
    let _ = Command::new("cargo").arg("fmt").current_dir(output).output();
    eprintln!("[rt] Running cargo fix...");
    let _ = Command::new("cargo").args(["fix", "--allow-dirty"]).current_dir(output).output();

    Ok(count)
}

fn run_tests(output: &Path, harness: Option<&str>, extra_args: &[String], corpus_dir: &Path, workers: usize) {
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
    cmd.env("RECON_CORPUS_DIR", corpus_dir);
    if workers > 1 {
        cmd.env("RECON_WORKERS", workers.to_string());
    }

    eprintln!(
        "[rt] Running fuzzer in {}{} (corpus: {})...",
        output.display(),
        harness.map(|h| format!(" (harness: {})", h)).unwrap_or_default(),
        corpus_dir.display(),
    );

    match cmd.status() {
        Ok(s) if s.success() => eprintln!("[rt] All tests passed."),
        Ok(_) => fatal("Tests failed — invariant violated (BUG FOUND)."),
        Err(e) => fatal(&format!("Failed to run cargo test: {}", e)),
    }
}
