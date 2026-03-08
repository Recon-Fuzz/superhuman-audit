use crate::config::ReportFormat;
use crate::modes::optimization::OptBest;
use recon_transpile::runtime::DynamicTransition;
use std::collections::HashMap;
use std::fmt;

/// Kind of finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FindingKind {
    PropertyViolation,
    AssertionFailure,
    Optimization,
    RevertDetected,
}

impl fmt::Display for FindingKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FindingKind::PropertyViolation => write!(f, "PROPERTY VIOLATION"),
            FindingKind::AssertionFailure => write!(f, "ASSERTION FAILURE"),
            FindingKind::Optimization => write!(f, "OPTIMIZATION"),
            FindingKind::RevertDetected => write!(f, "REVERT DETECTED"),
        }
    }
}

/// A single finding from the audit campaign.
#[derive(Debug, Clone)]
pub struct Finding {
    pub check_name: String,
    pub kind: FindingKind,
    pub message: String,
    pub sequence: Vec<DynamicTransition>,
    pub step: usize,
}

/// Aggregated results from an audit campaign.
#[derive(Debug, Default)]
pub struct AuditReport {
    pub findings: Vec<Finding>,
    pub optimizations: HashMap<String, OptBest>,
    pub total_sequences: usize,
    pub total_transitions: usize,
    pub duration_secs: f64,
    pub properties_checked: usize,
    pub assertions_checked: usize,
}

impl AuditReport {
    pub fn has_failures(&self) -> bool {
        self.findings.iter().any(|f| {
            f.kind == FindingKind::PropertyViolation || f.kind == FindingKind::AssertionFailure
        })
    }

    /// Merge findings from another report (from a worker).
    pub fn merge(&mut self, other: AuditReport) {
        self.findings.extend(other.findings);
        for (name, best) in other.optimizations {
            let is_better = match self.optimizations.get(&name) {
                None => true,
                Some(existing) => match best.direction {
                    crate::modes::OptDirection::Maximize => best.value > existing.value,
                    crate::modes::OptDirection::Minimize => best.value < existing.value,
                },
            };
            if is_better {
                self.optimizations.insert(name, best);
            }
        }
        self.total_sequences += other.total_sequences;
        self.total_transitions += other.total_transitions;
    }

    /// Format the report for output.
    pub fn format(&self, format: ReportFormat) -> String {
        match format {
            ReportFormat::Terminal => self.format_terminal(),
            ReportFormat::Json => self.format_json(),
            ReportFormat::Markdown => self.format_markdown(),
        }
    }

    fn format_terminal(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "\n=== Audit Report ===\n\
             Sequences: {}  Transitions: {}  Duration: {:.1}s\n\
             Properties: {}  Assertions: {}\n\n",
            self.total_sequences,
            self.total_transitions,
            self.duration_secs,
            self.properties_checked,
            self.assertions_checked,
        ));

        if self.findings.is_empty() && self.optimizations.is_empty() {
            out.push_str("No issues found.\n");
        }

        for finding in &self.findings {
            out.push_str(&format!(
                "[{}] {}: {}\n  Sequence ({} steps, failing at step {}):\n",
                finding.kind, finding.check_name, finding.message,
                finding.sequence.len(), finding.step,
            ));
            for (i, tx) in finding.sequence.iter().enumerate() {
                let marker = if i == finding.step { " <-- FAIL" } else { "" };
                out.push_str(&format!("    {}. {}{}\n", i, tx, marker));
            }
            out.push('\n');
        }

        for (name, opt) in &self.optimizations {
            out.push_str(&format!(
                "[OPTIMIZATION] {}: best = {} ({:?})\n  Sequence ({} steps):\n",
                name, opt.value, opt.direction, opt.sequence.len(),
            ));
            for (i, tx) in opt.sequence.iter().enumerate() {
                out.push_str(&format!("    {}. {}\n", i, tx));
            }
            out.push('\n');
        }

        out
    }

    fn format_json(&self) -> String {
        let findings: Vec<serde_json::Value> = self.findings.iter().map(|f| {
            serde_json::json!({
                "check": f.check_name,
                "kind": format!("{}", f.kind),
                "message": f.message,
                "step": f.step,
                "sequence_len": f.sequence.len(),
            })
        }).collect();

        let optimizations: Vec<serde_json::Value> = self.optimizations.iter().map(|(name, opt)| {
            serde_json::json!({
                "name": name,
                "value": format!("{}", opt.value),
                "direction": format!("{:?}", opt.direction),
                "sequence_len": opt.sequence.len(),
            })
        }).collect();

        serde_json::json!({
            "total_sequences": self.total_sequences,
            "total_transitions": self.total_transitions,
            "duration_secs": self.duration_secs,
            "findings": findings,
            "optimizations": optimizations,
        }).to_string()
    }

    fn format_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str("# Audit Report\n\n");
        out.push_str(&format!(
            "| Metric | Value |\n|--------|-------|\n\
             | Sequences | {} |\n| Transitions | {} |\n| Duration | {:.1}s |\n\n",
            self.total_sequences, self.total_transitions, self.duration_secs,
        ));

        if !self.findings.is_empty() {
            out.push_str("## Findings\n\n");
            for finding in &self.findings {
                out.push_str(&format!(
                    "### {} — {}\n\n**{}**: {}\n\nFailing step: {} of {}\n\n",
                    finding.kind, finding.check_name, finding.kind,
                    finding.message, finding.step, finding.sequence.len(),
                ));
            }
        }

        if !self.optimizations.is_empty() {
            out.push_str("## Optimizations\n\n");
            for (name, opt) in &self.optimizations {
                out.push_str(&format!(
                    "### {}\n\nBest: {} ({:?}), sequence: {} steps\n\n",
                    name, opt.value, opt.direction, opt.sequence.len(),
                ));
            }
        }

        out
    }
}
