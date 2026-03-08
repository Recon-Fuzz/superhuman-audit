//! HTML report generation for fuzzing campaigns.
//!
//! Produces a self-contained HTML file with dark-theme styling,
//! coverage charts, crash details, and optimization results.

use std::path::Path;
use std::time::SystemTime;

use serde::Serialize;

use crate::runtime::{HarnessConfig, InvariantViolation};

// ─── Data Structs ────────────────────────────────────────────────

#[derive(Serialize)]
pub struct FuzzReport {
    pub campaign_name: String,
    pub start_time: String,
    pub elapsed_secs: f64,
    pub total_sequences: usize,
    pub sequences_run: usize,
    pub rate: f64,
    pub dict_size: usize,
    pub coverage_total: usize,
    pub corpus_size: usize,
    pub num_workers: usize,
    pub invariants: Vec<InvariantResult>,
    pub crashes: Vec<CrashEntry>,
    pub optimizations: Vec<OptimizationResult>,
    pub timeseries: Vec<TimeSeriesPoint>,
    pub coverage_breakdown: CoverageBreakdown,
}

#[derive(Serialize, Default)]
pub struct CoverageBreakdown {
    pub action_outcomes: usize,
    pub storage_states: usize,
    pub event_sigs: usize,
}

#[derive(Serialize)]
pub struct InvariantResult {
    pub name: String,
    pub passed: bool,
}

#[derive(Serialize)]
pub struct CrashEntry {
    pub invariant_name: String,
    pub report: String,
    pub regression_code: String,
    pub sol_poc: String,
    pub value_flow: String,
    pub causal_chain: String,
}

#[derive(Serialize)]
pub struct OptimizationResult {
    pub name: String,
    pub best_score: String,
    pub sequence_summary: String,
}

#[derive(Serialize)]
pub struct TimeSeriesPoint {
    pub elapsed_secs: f64,
    pub sequences_run: usize,
    pub coverage: usize,
    pub corpus_size: usize,
    pub dict_size: usize,
}

// ─── Implementation ─────────────────────────────────────────────

impl FuzzReport {
    pub fn new(campaign_name: &str) -> Self {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default();
        // ISO 8601 approximation without chrono
        let secs = now.as_secs();
        let start_time = format_unix_timestamp(secs);

        Self {
            campaign_name: campaign_name.to_string(),
            start_time,
            elapsed_secs: 0.0,
            total_sequences: 0,
            sequences_run: 0,
            rate: 0.0,
            dict_size: 0,
            coverage_total: 0,
            corpus_size: 0,
            num_workers: 1,
            invariants: Vec::new(),
            crashes: Vec::new(),
            optimizations: Vec::new(),
            timeseries: Vec::new(),
            coverage_breakdown: CoverageBreakdown::default(),
        }
    }

    /// Record a time-series sample.
    pub fn sample(
        &mut self,
        elapsed_secs: f64,
        sequences_run: usize,
        coverage: usize,
        corpus_size: usize,
        dict_size: usize,
    ) {
        self.timeseries.push(TimeSeriesPoint {
            elapsed_secs,
            sequences_run,
            coverage,
            corpus_size,
            dict_size,
        });
    }

    /// Record a crash from an invariant violation.
    pub fn record_crash(&mut self, violation: &InvariantViolation) {
        self.crashes.push(CrashEntry {
            invariant_name: violation.invariant_name.clone(),
            report: violation.report.clone(),
            regression_code: violation.regression_code.clone(),
            sol_poc: violation.sol_poc.clone(),
            value_flow: violation.value_flow.clone(),
            causal_chain: violation.causal_chain.clone(),
        });
    }

    /// Set coverage breakdown (action_outcomes, storage_states, event_sigs).
    pub fn set_coverage_breakdown(&mut self, action_outcomes: usize, storage_states: usize, event_sigs: usize) {
        self.coverage_breakdown = CoverageBreakdown { action_outcomes, storage_states, event_sigs };
    }

    /// Finalize stats at the end of the campaign.
    pub fn finalize(
        &mut self,
        elapsed_secs: f64,
        sequences_run: usize,
        total_sequences: usize,
        rate: f64,
        dict_size: usize,
        coverage_total: usize,
        corpus_size: usize,
        num_workers: usize,
        config: &HarnessConfig,
        failed_invariants: &std::collections::HashSet<String>,
    ) {
        self.elapsed_secs = elapsed_secs;
        self.sequences_run = sequences_run;
        self.total_sequences = total_sequences;
        self.rate = rate;
        self.dict_size = dict_size;
        self.coverage_total = coverage_total;
        self.corpus_size = corpus_size;
        self.num_workers = num_workers;

        // Ensure timeseries has at least start + end points for chart rendering
        if self.timeseries.is_empty() {
            self.timeseries.push(TimeSeriesPoint {
                elapsed_secs: 0.0, sequences_run: 0, coverage: 0, corpus_size: 0, dict_size: 0,
            });
        }
        self.timeseries.push(TimeSeriesPoint {
            elapsed_secs, sequences_run, coverage: coverage_total, corpus_size, dict_size,
        });

        self.invariants = config
            .invariants
            .iter()
            .map(|inv| InvariantResult {
                name: inv.name.clone(),
                passed: !failed_invariants.contains(&inv.name),
            })
            .collect();

        // Add native invariants
        for ni in &config.native_invariants {
            self.invariants.push(InvariantResult {
                name: ni.name.clone(),
                passed: !failed_invariants.contains(&ni.name),
            });
        }

        // Collect optimization results
        for opt in &config.optimizations {
            if let Some((score, transitions)) =
                crate::runtime::get_best_score_and_transitions(&opt.name)
            {
                let summary: Vec<String> = transitions.iter().map(|t| format!("{}", t)).collect();
                self.optimizations.push(OptimizationResult {
                    name: opt.name.clone(),
                    best_score: format!("{}", score),
                    sequence_summary: summary.join("\n"),
                });
            }
        }
    }

    /// Write the HTML report to disk.
    pub fn write_html(&self, path: &Path) {
        let json = match serde_json::to_string(self) {
            Ok(j) => j,
            Err(e) => {
                eprintln!("[recon] Failed to serialize report: {}", e);
                return;
            }
        };

        let html = REPORT_TEMPLATE.replace("__REPORT_DATA__", &json);

        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match std::fs::write(path, html) {
            Ok(_) => eprintln!("[recon] Report written to {}", path.display()),
            Err(e) => eprintln!("[recon] Failed to write report: {}", e),
        }
    }
}

fn format_unix_timestamp(secs: u64) -> String {
    let days = secs / 86400;
    let time_secs = secs % 86400;
    let hours = time_secs / 3600;
    let mins = (time_secs % 3600) / 60;
    let s = time_secs % 60;

    // Simple days-since-epoch to Y-M-D (good enough for display)
    let (year, month, day) = days_to_ymd(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, month, day, hours, mins, s
    )
}

fn days_to_ymd(mut days: u64) -> (u64, u64, u64) {
    // Algorithm from http://howardhinnant.github.io/date_algorithms.html
    days += 719468;
    let era = days / 146097;
    let doe = days - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}

// ─── HTML Template ──────────────────────────────────────────────

const REPORT_TEMPLATE: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Recon Fuzz Report</title>
<style>
*{margin:0;padding:0;box-sizing:border-box}
body{background:#1a1a2e;color:#e0e0e0;font-family:'SF Mono','Fira Code','Cascadia Code',monospace;font-size:14px;line-height:1.6}
.container{max-width:1200px;margin:0 auto;padding:24px}
h1{color:#e94560;font-size:24px;margin-bottom:8px}
h2{color:#e94560;font-size:18px;margin:32px 0 16px;border-bottom:1px solid #2a2a4a;padding-bottom:8px}
h3{color:#c4c4d4;font-size:15px;margin:16px 0 8px}
.subtitle{color:#888;font-size:13px;margin-bottom:24px}
.stats-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:12px;margin-bottom:24px}
.stat-card{background:#16213e;border-radius:8px;padding:16px;text-align:center;border:1px solid #2a2a4a}
.stat-value{font-size:24px;font-weight:700;color:#e94560}
.stat-label{font-size:11px;color:#888;text-transform:uppercase;margin-top:4px}
.badge{display:inline-block;padding:2px 10px;border-radius:4px;font-size:12px;font-weight:600}
.badge-pass{background:#1b4332;color:#52b788}
.badge-fail{background:#4a1520;color:#e94560}
table{width:100%;border-collapse:collapse;margin-bottom:16px}
th,td{text-align:left;padding:8px 12px;border-bottom:1px solid #2a2a4a}
th{color:#888;font-size:12px;text-transform:uppercase}
.crash-card{background:#16213e;border:1px solid #2a2a4a;border-radius:8px;margin-bottom:16px;overflow:hidden}
.crash-header{padding:12px 16px;cursor:pointer;display:flex;justify-content:space-between;align-items:center;user-select:none}
.crash-header:hover{background:#1c2a4e}
.crash-body{padding:0 16px 16px;display:none}
.crash-card.open .crash-body{display:block}
.crash-card.open .arrow{transform:rotate(90deg)}
.arrow{color:#888;transition:transform 0.2s}
pre{background:#0f0f23;border-radius:6px;padding:12px;overflow-x:auto;font-size:13px;margin:8px 0;position:relative}
pre code{color:#c4c4d4}
.copy-btn{position:absolute;top:8px;right:8px;background:#2a2a4a;color:#888;border:none;border-radius:4px;padding:4px 8px;cursor:pointer;font-size:11px;font-family:inherit}
.copy-btn:hover{background:#3a3a5a;color:#e0e0e0}
.chart-container{background:#16213e;border:1px solid #2a2a4a;border-radius:8px;padding:16px;margin-bottom:16px}
svg text{fill:#888;font-size:11px;font-family:inherit}
svg .axis-line{stroke:#2a2a4a}
svg .grid-line{stroke:#2a2a4a;stroke-dasharray:4,4}
.legend{display:flex;gap:16px;margin-top:8px;font-size:12px}
.legend-item{display:flex;align-items:center;gap:6px}
.legend-dot{width:10px;height:10px;border-radius:50%;display:inline-block}
.opt-card{background:#16213e;border:1px solid #2a2a4a;border-radius:8px;padding:16px;margin-bottom:12px}
.footer{text-align:center;color:#555;font-size:11px;margin-top:40px;padding-top:16px;border-top:1px solid #2a2a4a}
</style>
</head>
<body>
<div class="container">
<h1>Recon Fuzz Report</h1>
<div class="subtitle" id="subtitle"></div>

<div class="stats-grid" id="stats-grid"></div>

<h2>Invariant Results</h2>
<table id="inv-table"><thead><tr><th>Invariant</th><th>Result</th></tr></thead><tbody></tbody></table>

<h2>Coverage Breakdown</h2>
<div class="stats-grid" id="cov-breakdown"></div>

<h2>Coverage Over Time</h2>
<div class="chart-container" id="chart-container">
<svg id="chart" width="100%" height="300"></svg>
<div class="legend">
<div class="legend-item"><span class="legend-dot" style="background:#e94560"></span>Coverage</div>
<div class="legend-item"><span class="legend-dot" style="background:#52b788"></span>Corpus</div>
<div class="legend-item"><span class="legend-dot" style="background:#4ea8de"></span>Dictionary</div>
</div>
</div>

<h2 id="crashes-heading" style="display:none">Crashes</h2>
<div id="crashes"></div>

<h2 id="opt-heading" style="display:none">Optimization Results</h2>
<div id="optimizations"></div>

<div class="footer">Generated by <strong>recon</strong> &mdash; stateful fuzzing for Solidity</div>
</div>

<script>
const DATA = JSON.parse('__REPORT_DATA__');

// Subtitle
document.getElementById('subtitle').textContent =
  DATA.campaign_name + ' \u2014 ' + DATA.start_time + ' \u2014 ' + fmt_duration(DATA.elapsed_secs);

// Stats grid
const stats = [
  ['Elapsed', fmt_duration(DATA.elapsed_secs)],
  ['Sequences', DATA.sequences_run.toLocaleString() + '/' + DATA.total_sequences.toLocaleString()],
  ['Rate', DATA.rate.toFixed(0) + '/s'],
  ['Coverage', DATA.coverage_total.toLocaleString()],
  ['Corpus', DATA.corpus_size.toLocaleString()],
  ['Dictionary', DATA.dict_size.toLocaleString()],
  ['Workers', DATA.num_workers],
  ['Crashes', DATA.crashes.length],
];
const grid = document.getElementById('stats-grid');
stats.forEach(([label, value]) => {
  const card = document.createElement('div');
  card.className = 'stat-card';
  card.innerHTML = '<div class="stat-value">' + esc(String(value)) + '</div><div class="stat-label">' + esc(label) + '</div>';
  grid.appendChild(card);
});

// Invariant table
const tbody = document.querySelector('#inv-table tbody');
DATA.invariants.forEach(inv => {
  const tr = document.createElement('tr');
  tr.innerHTML = '<td>' + esc(inv.name) + '</td><td><span class="badge ' +
    (inv.passed ? 'badge-pass">PASS' : 'badge-fail">FAIL') + '</span></td>';
  tbody.appendChild(tr);
});

// Crashes
if (DATA.crashes.length > 0) {
  document.getElementById('crashes-heading').style.display = '';
  const container = document.getElementById('crashes');
  DATA.crashes.forEach((crash, i) => {
    const card = document.createElement('div');
    card.className = 'crash-card';
    card.innerHTML =
      '<div class="crash-header" onclick="this.parentElement.classList.toggle(\'open\')">' +
      '<span>' + esc(crash.invariant_name) + '</span><span class="arrow">&#9654;</span></div>' +
      '<div class="crash-body">' +
      '<h3>Report</h3>' + codeBlock(crash.report, 'report-' + i) +
      (crash.value_flow ? '<h3>Value Flow</h3>' + codeBlock(crash.value_flow, 'vf-' + i) : '') +
      (crash.causal_chain ? '<h3>Causal Chain</h3>' + codeBlock(crash.causal_chain, 'cc-' + i) : '') +
      '<h3>Regression Test (Rust)</h3>' + codeBlock(crash.regression_code, 'reg-' + i) +
      '<h3>Solidity PoC (Foundry)</h3>' + codeBlock(crash.sol_poc, 'sol-' + i) +
      '</div>';
    container.appendChild(card);
  });
}

// Optimizations
if (DATA.optimizations.length > 0) {
  document.getElementById('opt-heading').style.display = '';
  const container = document.getElementById('optimizations');
  DATA.optimizations.forEach(opt => {
    const card = document.createElement('div');
    card.className = 'opt-card';
    card.innerHTML = '<h3>' + esc(opt.name) + '</h3>' +
      '<div style="margin:8px 0"><strong>Best score:</strong> ' + esc(opt.best_score) + '</div>' +
      (opt.sequence_summary ? codeBlock(opt.sequence_summary, 'opt-' + opt.name) : '');
    container.appendChild(card);
  });
}

// Coverage breakdown
const cb = DATA.coverage_breakdown;
const cbGrid = document.getElementById('cov-breakdown');
[['Action Outcomes', cb.action_outcomes], ['Storage States', cb.storage_states], ['Event Signatures', cb.event_sigs], ['Total', cb.action_outcomes + cb.storage_states + cb.event_sigs]].forEach(([label, value]) => {
  const card = document.createElement('div');
  card.className = 'stat-card';
  card.innerHTML = '<div class="stat-value">' + value + '</div><div class="stat-label">' + esc(label) + '</div>';
  cbGrid.appendChild(card);
});

// Chart
drawChart();

function drawChart() {
  const ts = DATA.timeseries;
  if (ts.length < 2) return;

  const svg = document.getElementById('chart');
  const rect = svg.getBoundingClientRect();
  const W = rect.width || 800;
  const H = 280;
  const pad = {top: 20, right: 20, bottom: 40, left: 60};
  const cw = W - pad.left - pad.right;
  const ch = H - pad.top - pad.bottom;

  svg.setAttribute('viewBox', '0 0 ' + W + ' ' + H);

  const maxT = ts[ts.length - 1].elapsed_secs || 1;
  const maxCov = Math.max(...ts.map(p => p.coverage)) || 1;
  const maxCorpus = Math.max(...ts.map(p => p.corpus_size)) || 1;
  const maxDict = Math.max(...ts.map(p => p.dict_size)) || 1;
  const maxY = Math.max(maxCov, maxCorpus, maxDict) || 1;

  const x = t => pad.left + (t / maxT) * cw;
  const y = v => pad.top + ch - (v / maxY) * ch;

  let html = '';
  // Grid lines
  for (let i = 0; i <= 4; i++) {
    const yy = pad.top + (ch / 4) * i;
    const val = Math.round(maxY * (1 - i / 4));
    html += '<line class="grid-line" x1="' + pad.left + '" y1="' + yy + '" x2="' + (W - pad.right) + '" y2="' + yy + '"/>';
    html += '<text x="' + (pad.left - 8) + '" y="' + (yy + 4) + '" text-anchor="end">' + val + '</text>';
  }
  // X axis labels
  for (let i = 0; i <= 4; i++) {
    const xx = pad.left + (cw / 4) * i;
    const val = (maxT * i / 4).toFixed(0) + 's';
    html += '<text x="' + xx + '" y="' + (H - 8) + '" text-anchor="middle">' + val + '</text>';
  }

  // Lines
  html += polyline(ts, p => x(p.elapsed_secs), p => y(p.coverage), '#e94560');
  html += polyline(ts, p => x(p.elapsed_secs), p => y(p.corpus_size), '#52b788');
  html += polyline(ts, p => x(p.elapsed_secs), p => y(p.dict_size), '#4ea8de');

  svg.innerHTML = html;
}

function polyline(data, xFn, yFn, color) {
  const pts = data.map(p => xFn(p) + ',' + yFn(p)).join(' ');
  return '<polyline points="' + pts + '" fill="none" stroke="' + color + '" stroke-width="2"/>';
}

function codeBlock(text, id) {
  return '<pre><code id="cb-' + id + '">' + esc(text) + '</code>' +
    '<button class="copy-btn" onclick="copyCode(\'cb-' + id + '\')">copy</button></pre>';
}

function copyCode(id) {
  const el = document.getElementById(id);
  if (el) navigator.clipboard.writeText(el.textContent);
}

function esc(s) {
  return s.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
}

function fmt_duration(s) {
  const m = Math.floor(s / 60);
  const sec = Math.floor(s % 60);
  return m + 'm ' + sec + 's';
}
</script>
</body>
</html>
"##;
