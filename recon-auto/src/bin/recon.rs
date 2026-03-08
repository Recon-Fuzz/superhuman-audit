use clap::{Parser, Subcommand};
use recon_auto::config::{AuditConfig, ReportFormat, TestMode};

#[derive(Parser)]
#[command(name = "recon", about = "Automated Solidity audit platform")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Fuzz transpiled contracts
    Fuzz {
        /// Path to transpiled crate
        #[arg(default_value = ".")]
        crate_path: String,

        /// Config file path
        #[arg(long, default_value = "recon.yaml")]
        config: String,

        /// Test mode: property, assertion, optimization, all
        #[arg(long)]
        test_mode: Option<String>,

        /// Number of parallel workers
        #[arg(long)]
        workers: Option<usize>,

        /// Total test sequences
        #[arg(long)]
        test_limit: Option<usize>,

        /// Max transitions per sequence
        #[arg(long)]
        seq_len: Option<usize>,

        /// Timeout in seconds
        #[arg(long)]
        timeout: Option<u64>,

        /// Corpus directory
        #[arg(long)]
        corpus_dir: Option<String>,

        /// Random seed
        #[arg(long)]
        seed: Option<u64>,

        /// Max shrink iterations
        #[arg(long)]
        shrink_limit: Option<usize>,
    },

    /// Mine invariants from random sequences
    Mine {
        /// Path to transpiled crate
        #[arg(default_value = ".")]
        crate_path: String,

        /// Number of random sequences to execute
        #[arg(long, default_value = "500")]
        sequences: usize,

        /// Output file for discovered invariants
        #[arg(long, default_value = "invariants.rs")]
        output: String,
    },

    /// Generate report from last campaign
    Report {
        /// Path to transpiled crate
        #[arg(default_value = ".")]
        crate_path: String,

        /// Output format: terminal, json, markdown
        #[arg(long, default_value = "terminal")]
        format: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Fuzz {
            crate_path,
            config: config_path,
            test_mode,
            workers,
            test_limit,
            seq_len,
            timeout,
            corpus_dir,
            seed,
            shrink_limit,
        } => {
            // Load config from file, then override with CLI args
            let mut config = AuditConfig::from_yaml(&config_path).unwrap_or_default();

            if let Some(mode) = test_mode {
                config.test_mode = match mode.as_str() {
                    "property" => TestMode::Property,
                    "assertion" => TestMode::Assertion,
                    "optimization" => TestMode::Optimization,
                    "all" => TestMode::All,
                    _ => {
                        eprintln!("Unknown test mode: {}. Using 'all'.", mode);
                        TestMode::All
                    }
                };
            }
            if let Some(w) = workers { config.workers = w; }
            if let Some(t) = test_limit { config.test_limit = t; }
            if let Some(s) = seq_len { config.seq_len = s; }
            if let Some(t) = timeout { config.timeout_secs = t; }
            if let Some(d) = corpus_dir { config.corpus_dir = Some(d.into()); }
            if let Some(s) = seed { config.seed = Some(s); }
            if let Some(s) = shrink_limit { config.shrink_limit = s; }

            println!("recon fuzz: crate={}, mode={:?}, workers={}, limit={}",
                crate_path, config.test_mode, config.workers, config.test_limit);
            println!("Note: programmatic API usage required — CLI autodiscovery coming soon.");
        }

        Commands::Mine {
            crate_path,
            sequences,
            output,
        } => {
            println!("recon mine: crate={}, sequences={}, output={}",
                crate_path, sequences, output);
            println!("Note: programmatic API usage required — CLI autodiscovery coming soon.");
        }

        Commands::Report {
            crate_path,
            format,
        } => {
            let _format = match format.as_str() {
                "json" => ReportFormat::Json,
                "markdown" | "md" => ReportFormat::Markdown,
                _ => ReportFormat::Terminal,
            };
            println!("recon report: crate={}, format={}", crate_path, format);
            println!("Note: programmatic API usage required — CLI autodiscovery coming soon.");
        }
    }
}
