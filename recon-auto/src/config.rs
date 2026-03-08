use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

/// Test mode selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TestMode {
    Property,
    Assertion,
    Optimization,
    All,
}

impl Default for TestMode {
    fn default() -> Self {
        TestMode::All
    }
}

/// Report output format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReportFormat {
    Terminal,
    Json,
    Markdown,
}

impl Default for ReportFormat {
    fn default() -> Self {
        ReportFormat::Terminal
    }
}

/// Configuration for an audit campaign.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditConfig {
    /// Total test sequences (default 50_000).
    #[serde(default = "default_test_limit")]
    pub test_limit: usize,

    /// Max transitions per sequence (default 100).
    #[serde(default = "default_seq_len")]
    pub seq_len: usize,

    /// Parallel worker count (default 4).
    #[serde(default = "default_workers")]
    pub workers: usize,

    /// Max campaign duration in seconds (default 300 = 5min).
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,

    /// Number of fuzzing actors (default 3).
    #[serde(default = "default_actors")]
    pub actors: usize,

    /// Test mode.
    #[serde(default)]
    pub test_mode: TestMode,

    /// Function name prefix filter.
    #[serde(default)]
    pub prefix: String,

    /// Save/load interesting sequences.
    #[serde(default)]
    pub corpus_dir: Option<PathBuf>,

    /// Deterministic seed for reproducibility.
    #[serde(default)]
    pub seed: Option<u64>,

    /// Max shrink iterations (default 5000).
    #[serde(default = "default_shrink_limit")]
    pub shrink_limit: usize,

    /// Run mining before fuzzing.
    #[serde(default)]
    pub mine: bool,

    /// Mining phase sequence count (default 500).
    #[serde(default = "default_mine_sequences")]
    pub mine_sequences: usize,

    /// Report output format.
    #[serde(default)]
    pub report_format: ReportFormat,
}

fn default_test_limit() -> usize { 50_000 }
fn default_seq_len() -> usize { 100 }
fn default_workers() -> usize { 4 }
fn default_timeout_secs() -> u64 { 300 }
fn default_actors() -> usize { 3 }
fn default_shrink_limit() -> usize { 5000 }
fn default_mine_sequences() -> usize { 500 }

impl Default for AuditConfig {
    fn default() -> Self {
        AuditConfig {
            test_limit: default_test_limit(),
            seq_len: default_seq_len(),
            workers: default_workers(),
            timeout_secs: default_timeout_secs(),
            actors: default_actors(),
            test_mode: TestMode::default(),
            prefix: String::new(),
            corpus_dir: None,
            seed: None,
            shrink_limit: default_shrink_limit(),
            mine: false,
            mine_sequences: default_mine_sequences(),
            report_format: ReportFormat::default(),
        }
    }
}

impl AuditConfig {
    /// Load config from a YAML file, falling back to defaults for missing fields.
    pub fn from_yaml(path: &str) -> Result<Self, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read config file '{}': {}", path, e))?;
        serde_yaml::from_str(&content)
            .map_err(|e| format!("Failed to parse config file '{}': {}", path, e))
    }

    /// Campaign timeout as Duration.
    pub fn timeout(&self) -> Duration {
        Duration::from_secs(self.timeout_secs)
    }

    /// Test sequences per worker.
    pub fn tests_per_worker(&self) -> usize {
        self.test_limit / self.workers.max(1)
    }
}
