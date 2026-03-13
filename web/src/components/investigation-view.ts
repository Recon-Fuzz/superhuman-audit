/**
 * Investigation View — two-layer deep analysis of flagged vulnerability labels.
 *
 * Layer 1: Master bug pattern matching (existing)
 * Layer 2: Similar bugs per coverage class + LLM validation (new)
 */
import { LitElement, html, css, nothing } from 'lit';
import { customElement, property, state } from 'lit/decorators.js';
import type { FunctionCoverage } from '../lib/coverage-classes';
import type { AnnotationStore } from '../lib/review-store';
import { getLabelEntry } from '../lib/master-bugs';
import { hasSimilarBugsConfig } from '../lib/similar-bugs';
import {
  buildInvestigationTargets,
  investigateLabel,
  runAllInvestigations,
  loadInvestigationResults,
  saveInvestigationResults,
  type InvestigationTarget,
  type InvestigationResult,
  type InvestigationProgress,
} from '../lib/investigation';
import {
  runLayer2ForTarget,
  loadLayer2Results,
  saveLayer2Results,
  type Layer2Result,
  type Layer2BugMatch,
} from '../lib/investigation-layer2';

@customElement('investigation-view')
export class InvestigationView extends LitElement {
  static styles = css`
    :host { display: flex; height: 100%; overflow: hidden; }

    .sidebar {
      width: 280px; flex-shrink: 0; overflow-y: auto;
      border-right: 1px solid var(--border);
      background: var(--bg-secondary);
    }
    .sidebar-header {
      padding: 12px 14px; font-size: 12px; font-weight: 600;
      color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.5px;
      border-bottom: 1px solid var(--border);
      display: flex; align-items: center; gap: 8px;
    }
    .sidebar-header .count { font-weight: 400; font-size: 11px; }
    .sidebar-header .spacer { flex: 1; }

    .run-all-btn {
      font-size: 10px; padding: 3px 8px; border-radius: 4px;
      border: 1px solid var(--accent); background: transparent;
      color: var(--accent); cursor: pointer; font-family: var(--font-sans);
      font-weight: 500;
    }
    .run-all-btn:hover { background: rgba(108,92,231,0.1); }
    .run-all-btn.running { color: var(--yellow); border-color: var(--yellow); pointer-events: none; }

    .progress-bar {
      padding: 6px 14px; background: var(--bg-primary);
      border-bottom: 1px solid var(--border);
      font-size: 11px; color: var(--yellow);
    }

    .target-item {
      padding: 8px 14px; cursor: pointer;
      border-bottom: 1px solid var(--border);
      font-size: 12px;
    }
    .target-item:hover { background: var(--bg-tertiary); }
    .target-item.selected { background: var(--bg-tertiary); border-left: 2px solid var(--accent); }
    .target-item.has-result { border-left: 2px solid var(--green); }
    .target-item.has-result.applicable { border-left-color: #f85149; }

    .target-label {
      font-weight: 600; color: var(--text-primary);
      font-family: var(--font-mono, monospace); font-size: 11px;
    }
    .target-func {
      font-size: 11px; color: var(--text-muted); margin-top: 2px;
    }
    .target-classes {
      font-size: 10px; color: var(--text-muted); margin-top: 2px;
    }
    .target-status {
      display: inline-block; font-size: 9px; padding: 1px 5px; border-radius: 3px;
      font-weight: 700; text-transform: uppercase; margin-left: 4px;
    }
    .status-issue { background: rgba(248,81,73,0.15); color: #f85149; }
    .status-not-sure { background: rgba(210,153,34,0.15); color: #d29922; }

    /* ── Main panel ── */
    .main { flex: 1; overflow-y: auto; padding: 20px 24px; }

    .empty-state {
      color: var(--text-muted); font-size: 13px; padding: 40px 0; text-align: center;
      line-height: 1.6;
    }
    .empty-state b { color: var(--text-secondary); }

    .detail-header {
      display: flex; align-items: center; gap: 8px; margin-bottom: 16px;
    }
    .detail-header h2 {
      font-size: 15px; font-weight: 600; color: var(--text-primary); margin: 0;
    }
    .sev-badge {
      font-size: 9px; padding: 1px 5px; border-radius: 3px;
      font-weight: 700; text-transform: uppercase;
    }
    .sev-critical { background: rgba(248,81,73,0.2); color: #f85149; }
    .sev-high { background: rgba(248,81,73,0.15); color: #f85149; }
    .sev-medium { background: rgba(210,153,34,0.15); color: #d29922; }
    .sev-low { background: rgba(158,206,106,0.15); color: #9ece6a; }

    .label-title {
      font-size: 13px; color: var(--text-secondary); margin-bottom: 4px;
    }
    .func-name {
      font-size: 12px; color: var(--text-muted);
      font-family: var(--font-mono, monospace);
      margin-bottom: 12px;
    }

    .flagged-classes {
      margin-bottom: 16px;
    }
    .flagged-class {
      padding: 6px 10px; margin-bottom: 4px;
      background: var(--bg-secondary); border-radius: 4px;
      font-size: 11px; border: 1px solid var(--border);
    }
    .flagged-class-name { font-weight: 600; color: var(--text-primary); }
    .flagged-class-note { color: var(--text-muted); margin-top: 2px; }

    .investigate-btn {
      padding: 6px 16px; font-size: 12px; border-radius: 4px;
      border: 1px solid var(--accent); background: transparent;
      color: var(--accent); cursor: pointer; font-family: var(--font-sans);
      font-weight: 500; margin-bottom: 16px;
    }
    .investigate-btn:hover { background: rgba(108,92,231,0.1); }
    .investigate-btn.running { color: var(--yellow); border-color: var(--yellow); pointer-events: none; }

    /* ── Result display ── */
    .result {
      border: 1px solid var(--border); border-radius: 6px; overflow: hidden;
      margin-bottom: 16px;
    }
    .result.applicable { border-color: rgba(248,81,73,0.4); }
    .result.not-applicable { border-color: rgba(158,206,106,0.3); }

    .result-header {
      display: flex; align-items: center; gap: 8px;
      padding: 10px 14px; background: var(--bg-secondary);
      flex-wrap: wrap;
    }
    .result-badge {
      font-size: 10px; padding: 2px 8px; border-radius: 3px;
      font-weight: 700; text-transform: uppercase;
    }
    .result-badge.applicable { background: rgba(248,81,73,0.2); color: #f85149; }
    .result-badge.not-applicable { background: rgba(158,206,106,0.15); color: #9ece6a; }

    .result-variants {
      font-size: 11px; color: var(--text-secondary);
    }
    .confidence {
      font-size: 10px; color: var(--text-muted); margin-left: auto;
    }

    .result-body {
      padding: 12px 14px; font-size: 12px; line-height: 1.6;
    }
    .result-section {
      margin-bottom: 12px;
    }
    .result-section-title {
      font-size: 10px; font-weight: 600; color: var(--text-muted);
      text-transform: uppercase; letter-spacing: 0.5px;
      margin-bottom: 4px;
    }
    .result-section-content {
      color: var(--text-secondary); white-space: pre-wrap; word-break: break-word;
    }

    .add-finding-btn {
      font-size: 11px; padding: 4px 12px; border-radius: 4px; margin-top: 8px;
      border: 1px solid #f85149; background: transparent;
      color: #f85149; cursor: pointer; font-family: var(--font-sans);
    }
    .add-finding-btn:hover { background: rgba(248,81,73,0.1); }

    /* ── Layer 2 ── */
    .layer2-section {
      margin-top: 20px;
    }
    .layer2-header {
      display: flex; align-items: center; gap: 8px; margin-bottom: 12px;
      padding-bottom: 8px; border-bottom: 1px solid var(--border);
    }
    .layer2-header h3 {
      font-size: 13px; font-weight: 600; color: var(--text-primary); margin: 0;
    }
    .layer2-header .count {
      font-size: 10px; color: var(--text-muted);
    }
    .layer2-btn {
      font-size: 10px; padding: 3px 10px; border-radius: 4px;
      border: 1px solid var(--cyan); background: transparent;
      color: var(--cyan); cursor: pointer; font-family: var(--font-sans);
      font-weight: 500; margin-left: auto;
    }
    .layer2-btn:hover { background: rgba(103,232,249,0.1); }
    .layer2-btn.running { color: var(--yellow); border-color: var(--yellow); pointer-events: none; }

    .layer2-progress {
      font-size: 11px; color: var(--yellow); margin-bottom: 10px;
      padding: 4px 8px; background: var(--bg-primary); border-radius: 4px;
    }

    .layer2-class {
      margin-bottom: 14px;
    }
    .layer2-class-name {
      font-size: 12px; font-weight: 600; color: var(--text-primary);
      font-family: var(--font-mono, monospace); margin-bottom: 6px;
    }
    .layer2-class-error {
      font-size: 11px; color: var(--red); margin-bottom: 4px;
    }
    .layer2-no-matches {
      font-size: 11px; color: var(--text-muted); font-style: italic;
    }

    .similar-bug {
      border: 1px solid var(--border); border-radius: 5px;
      margin-bottom: 8px; overflow: hidden;
    }
    .similar-bug.validated { border-color: rgba(248,81,73,0.3); }
    .similar-bug.not-validated { border-color: rgba(158,206,106,0.2); }

    .similar-bug-header {
      display: flex; align-items: center; gap: 6px;
      padding: 8px 10px; background: var(--bg-secondary);
      cursor: pointer; font-size: 11px;
    }
    .similar-bug-header:hover { background: var(--bg-tertiary); }
    .similar-bug-title {
      font-weight: 500; color: var(--text-primary); flex: 1;
      overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    }
    .similar-bug-score {
      font-size: 10px; color: var(--text-muted); flex-shrink: 0;
    }
    .similar-bug-sev {
      font-size: 9px; padding: 1px 5px; border-radius: 3px;
      font-weight: 700; text-transform: uppercase; flex-shrink: 0;
    }

    .similar-bug-detail {
      padding: 10px; font-size: 11px; line-height: 1.5;
      border-top: 1px solid var(--border);
    }
    .similar-bug-meta {
      font-size: 10px; color: var(--text-muted); margin-bottom: 6px;
    }
    .similar-bug-analysis {
      color: var(--text-secondary); white-space: pre-wrap; word-break: break-word;
      margin-top: 6px;
    }
    .similar-bug-label {
      font-size: 10px; font-weight: 600; color: var(--text-muted);
      text-transform: uppercase; letter-spacing: 0.3px; margin-top: 6px; margin-bottom: 2px;
    }
  `;

  @property({ type: Object }) coverageMap: Map<string, FunctionCoverage[]> = new Map();
  @property({ type: Object }) annotations: AnnotationStore = {};

  @state() private targets: InvestigationTarget[] = [];
  @state() private results = loadInvestigationResults();
  @state() private layer2Results = loadLayer2Results();
  @state() private selectedIdx: number | null = null;
  @state() private runningAll = false;
  @state() private runningOne = new Set<string>();
  @state() private runningLayer2 = new Set<string>();
  @state() private progressMsg = '';
  @state() private layer2ProgressMsg = '';
  @state() private errors: string[] = [];
  @state() private expandedBugs = new Set<string>();
  private abortController: AbortController | null = null;
  private layer2AbortController: AbortController | null = null;

  updated(changed: Map<string, unknown>) {
    if (changed.has('coverageMap') || changed.has('annotations')) {
      this.targets = buildInvestigationTargets(this.coverageMap, this.annotations);
    }
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    this.abortController?.abort();
    this.layer2AbortController?.abort();
  }

  private targetKey(t: InvestigationTarget): string {
    return `${t.contractName}.${t.functionName}.${t.label}`;
  }

  render() {
    return html`
      <div class="sidebar">
        <div class="sidebar-header">
          Investigations
          <span class="count">${this.targets.length} targets</span>
          <span class="spacer"></span>
          ${this.targets.length > 0 ? html`
            <button class="run-all-btn ${this.runningAll ? 'running' : ''}"
              @click=${this.runAll}>
              ${this.runningAll ? 'Running...' : 'Run All'}
            </button>
          ` : nothing}
        </div>
        ${this.runningAll && this.progressMsg ? html`
          <div class="progress-bar">${this.progressMsg}</div>
        ` : nothing}
        ${this.errors.length > 0 ? html`
          <div style="padding:8px 14px;font-size:11px;color:#f85149;background:rgba(248,81,73,0.05);border-bottom:1px solid var(--border);">
            ${this.errors.map(e => html`<div>${e}</div>`)}
          </div>
        ` : nothing}
        ${this.targets.length === 0 ? html`
          <div style="padding:14px;font-size:12px;color:var(--text-muted);line-height:1.5;">
            No investigation targets found. Run AI Review first — labels flagged as
            "issue" or "not-sure" will appear here for deep investigation.
          </div>
        ` : nothing}
        ${this.targets.map((t, i) => this.renderTargetItem(t, i))}
      </div>
      <div class="main">
        ${this.selectedIdx != null ? this.renderDetail(this.targets[this.selectedIdx]) : html`
          <div class="empty-state">
            ${this.targets.length > 0
              ? html`Select a target from the sidebar to investigate, or click <b>Run All</b> to investigate everything.`
              : html`Run <b>AI Review</b> on coverage classes first.<br/>Labels flagged as issue or not-sure will become investigation targets.`
            }
          </div>
        `}
      </div>
    `;
  }

  private renderTargetItem(t: InvestigationTarget, idx: number) {
    const key = this.targetKey(t);
    const result = this.results.get(key);
    const l2 = this.layer2Results.get(key);
    const selected = this.selectedIdx === idx;

    const issueCount = t.classes.filter(c => c.status === 'issue').length;
    const notSureCount = t.classes.filter(c => c.status === 'not-sure').length;
    const l2ValidCount = l2 ? l2.classes.reduce((n, c) => n + c.bugs.filter(b => b.report.applicable).length, 0) : 0;

    return html`
      <div class="target-item ${selected ? 'selected' : ''} ${result ? (result.applicable ? 'has-result applicable' : 'has-result') : ''}"
        @click=${() => { this.selectedIdx = idx; }}>
        <div class="target-label">${t.label}</div>
        <div class="target-func">${t.contractName}.${t.functionName}</div>
        <div class="target-classes">
          ${t.classes.length} class${t.classes.length !== 1 ? 'es' : ''}
          ${issueCount > 0 ? html`<span class="target-status status-issue">${issueCount} issue</span>` : nothing}
          ${notSureCount > 0 ? html`<span class="target-status status-not-sure">${notSureCount} not-sure</span>` : nothing}
          ${result ? html`<span class="target-status ${result.applicable ? 'status-issue' : ''}" style="margin-left:4px;">${result.applicable ? 'CONFIRMED' : 'SAFE'}</span>` : nothing}
          ${l2ValidCount > 0 ? html`<span class="target-status status-issue" style="margin-left:4px;">${l2ValidCount} similar</span>` : nothing}
        </div>
      </div>
    `;
  }

  private renderDetail(target: InvestigationTarget) {
    const key = this.targetKey(target);
    const result = this.results.get(key);
    const l2 = this.layer2Results.get(key);
    const isRunning = this.runningOne.has(key);
    const isRunningL2 = this.runningLayer2.has(key);
    const labelEntry = getLabelEntry(target.label);

    return html`
      <div class="detail-header">
        <h2>${target.label}</h2>
        ${labelEntry ? html`
          <span class="sev-badge sev-${labelEntry.severity_typical.toLowerCase()}">${labelEntry.severity_typical}</span>
        ` : nothing}
      </div>

      <div class="label-title">${labelEntry?.title || target.label}</div>
      <div class="func-name">${target.contractName}.${target.functionName}</div>

      <div class="flagged-classes">
        ${target.classes.map(c => html`
          <div class="flagged-class">
            <div class="flagged-class-name">
              ${c.sc.name}
              <span class="target-status ${c.status === 'issue' ? 'status-issue' : 'status-not-sure'}">${c.status}</span>
            </div>
            ${c.note ? html`<div class="flagged-class-note">${c.note}</div>` : nothing}
          </div>
        `)}
      </div>

      ${!result ? html`
        <button class="investigate-btn ${isRunning ? 'running' : ''}"
          @click=${() => this.runOne(target)}>
          ${isRunning ? 'Investigating...' : 'Investigate with Master Bug Report'}
        </button>
      ` : nothing}

      ${result ? this.renderResult(result) : nothing}

      <!-- Layer 2: Similar Bugs -->
      ${result ? this.renderLayer2Section(target, key, l2, isRunningL2) : nothing}
    `;
  }

  private renderResult(r: InvestigationResult) {
    return html`
      <div class="result ${r.applicable ? 'applicable' : 'not-applicable'}">
        <div class="result-header">
          <span class="result-badge ${r.applicable ? 'applicable' : 'not-applicable'}">
            ${r.applicable ? 'VULNERABILITY CONFIRMED' : 'NOT APPLICABLE'}
          </span>
          <span class="sev-badge sev-${r.severity}">${r.severity}</span>
          ${r.matchedVariants.length > 0 ? html`
            <span class="result-variants">Variants: ${r.matchedVariants.join(', ')}</span>
          ` : nothing}
          <span class="confidence">confidence: ${r.confidence}</span>
        </div>
        <div class="result-body">
          <div class="result-section">
            <div class="result-section-title">Summary</div>
            <div class="result-section-content">${r.classNote}</div>
          </div>

          <div class="result-section">
            <div class="result-section-title">Evidence</div>
            <div class="result-section-content">${r.evidence}</div>
          </div>

          ${r.exploitScenario ? html`
            <div class="result-section">
              <div class="result-section-title">Exploit Scenario</div>
              <div class="result-section-content">${r.exploitScenario}</div>
            </div>
          ` : nothing}

          ${r.mitigationsPresent ? html`
            <div class="result-section">
              <div class="result-section-title">Existing Mitigations</div>
              <div class="result-section-content">${r.mitigationsPresent}</div>
            </div>
          ` : nothing}

          <div class="result-section">
            <div class="result-section-title">Recommendation</div>
            <div class="result-section-content">${r.recommendation}</div>
          </div>

          ${r.applicable ? html`
            <button class="add-finding-btn" @click=${() => this.addToFindings(r)}>
              Add to Findings
            </button>
          ` : nothing}
        </div>
      </div>
    `;
  }

  private renderLayer2Section(
    target: InvestigationTarget,
    key: string,
    l2: Layer2Result | undefined,
    isRunning: boolean,
  ) {
    const hasConfig = hasSimilarBugsConfig();
    const validCount = l2 ? l2.classes.reduce((n, c) => n + c.bugs.filter(b => b.report.applicable).length, 0) : 0;
    const totalBugs = l2 ? l2.classes.reduce((n, c) => n + c.bugs.length, 0) : 0;

    return html`
      <div class="layer2-section">
        <div class="layer2-header">
          <h3>Similar Bugs Analysis</h3>
          ${l2 ? html`
            <span class="count">${validCount} valid / ${totalBugs} checked</span>
          ` : nothing}
          ${!l2 && hasConfig ? html`
            <button class="layer2-btn ${isRunning ? 'running' : ''}"
              @click=${() => this.runLayer2(target, key)}>
              ${isRunning ? 'Scanning...' : 'Run Similar Bugs Scan'}
            </button>
          ` : nothing}
          ${!hasConfig ? html`
            <span class="count" style="color:var(--text-muted);">Configure Similar Bugs API in settings</span>
          ` : nothing}
        </div>

        ${isRunning && this.layer2ProgressMsg ? html`
          <div class="layer2-progress">${this.layer2ProgressMsg}</div>
        ` : nothing}

        ${l2 ? l2.classes.map(cr => this.renderLayer2Class(cr, target)) : nothing}
      </div>
    `;
  }

  private renderLayer2Class(cr: import('../lib/investigation-layer2').Layer2ClassResult, target: InvestigationTarget) {
    const validBugs = cr.bugs.filter(b => b.report.applicable);
    const invalidBugs = cr.bugs.filter(b => !b.report.applicable);

    return html`
      <div class="layer2-class">
        <div class="layer2-class-name">
          ${cr.className}
          ${validBugs.length > 0 ? html`<span class="target-status status-issue">${validBugs.length} valid</span>` : nothing}
          ${cr.bugs.length === 0 && !cr.error ? html`<span style="font-size:10px;color:var(--text-muted);font-weight:400;"> — no matches</span>` : nothing}
        </div>
        ${cr.error ? html`<div class="layer2-class-error">${cr.error}</div>` : nothing}

        ${validBugs.map(m => this.renderSimilarBug(m, target, true))}
        ${invalidBugs.map(m => this.renderSimilarBug(m, target, false))}
      </div>
    `;
  }

  private renderSimilarBug(match: Layer2BugMatch, target: InvestigationTarget, isValid: boolean) {
    const bugKey = `${target.contractName}.${target.functionName}.${match.bug.id}`;
    const expanded = this.expandedBugs.has(bugKey);

    return html`
      <div class="similar-bug ${isValid ? 'validated' : 'not-validated'}">
        <div class="similar-bug-header" @click=${() => this.toggleBug(bugKey)}>
          <span class="result-badge ${isValid ? 'applicable' : 'not-applicable'}" style="font-size:8px;padding:1px 4px;">
            ${isValid ? 'VALID' : 'N/A'}
          </span>
          <span class="similar-bug-sev sev-${match.report.severity}">${match.report.severity}</span>
          <span class="similar-bug-title">${match.report.title || match.bug.title}</span>
          <span class="similar-bug-score">${(match.bug.similarity_score * 100).toFixed(0)}%</span>
        </div>
        ${expanded ? html`
          <div class="similar-bug-detail">
            <div class="similar-bug-meta">
              Original: ${match.bug.title}
              ${match.bug.metadata?.protocol ? html` | ${match.bug.metadata.protocol}` : nothing}
              ${match.bug.metadata?.firm ? html` | ${match.bug.metadata.firm}` : nothing}
              ${match.bug.metadata?.category ? html` | ${match.bug.metadata.category}` : nothing}
            </div>

            <div class="similar-bug-label">Summary</div>
            <div class="similar-bug-analysis">${match.report.summary}</div>

            <div class="similar-bug-label">Analysis</div>
            <div class="similar-bug-analysis">${match.report.analysis}</div>

            <div class="similar-bug-label">Recommendation</div>
            <div class="similar-bug-analysis">${match.report.recommendation}</div>

            ${isValid ? html`
              <button class="add-finding-btn" style="margin-top:8px;"
                @click=${(e: Event) => { e.stopPropagation(); this.addSimilarBugToFindings(match, target); }}>
                Add to Findings
              </button>
            ` : nothing}
          </div>
        ` : nothing}
      </div>
    `;
  }

  private toggleBug(bugKey: string) {
    const next = new Set(this.expandedBugs);
    if (next.has(bugKey)) next.delete(bugKey);
    else next.add(bugKey);
    this.expandedBugs = next;
  }

  // ─── Actions ────────────────────────────────────────────────

  private async runOne(target: InvestigationTarget) {
    const key = this.targetKey(target);
    if (this.runningOne.has(key)) return;

    this.runningOne = new Set([...this.runningOne, key]);
    try {
      const result = await investigateLabel(target);
      this.results = new Map([...this.results, [key, result]]);
      saveInvestigationResults(this.results);
      if (result.applicable) this.addToFindings(result);
    } catch (err: any) {
      if (err.name !== 'AbortError') {
        this.errors = [...this.errors, `${target.label}: ${err.message}`];
        console.warn('Investigation failed:', err.message);
      }
    } finally {
      const next = new Set(this.runningOne);
      next.delete(key);
      this.runningOne = next;
    }
  }

  private async runAll() {
    if (this.runningAll) {
      this.abortController?.abort();
      this.runningAll = false;
      return;
    }

    // Filter out already-investigated targets
    const remaining = this.targets.filter(t => !this.results.has(this.targetKey(t)));
    if (remaining.length === 0) {
      // If all Layer 1 done, run Layer 2 for all that don't have it yet
      if (hasSimilarBugsConfig()) {
        await this.runAllLayer2();
      }
      return;
    }

    this.runningAll = true;
    this.errors = [];
    this.abortController = new AbortController();

    try {
      await runAllInvestigations(
        remaining,
        (progress: InvestigationProgress) => {
          this.progressMsg = progress.current
            ? `L1: ${progress.current} (${progress.completed}/${progress.total})`
            : '';
        },
        (result: InvestigationResult) => {
          const key = `${result.contractName}.${result.functionName}.${result.label}`;
          this.results = new Map([...this.results, [key, result]]);
          saveInvestigationResults(this.results);
          if (result.applicable) this.addToFindings(result);
          const idx = this.targets.findIndex(t => this.targetKey(t) === key);
          if (idx >= 0) this.selectedIdx = idx;
        },
        this.abortController.signal,
        (target, error) => {
          this.errors = [...this.errors, `${target.label}: ${error}`];
        },
      );

      // After Layer 1 completes, auto-run Layer 2 if configured
      if (hasSimilarBugsConfig() && !this.abortController.signal.aborted) {
        this.progressMsg = 'Starting Layer 2: Similar Bugs Scan...';
        await this.runAllLayer2();
      }
    } finally {
      this.runningAll = false;
      this.progressMsg = '';
    }
  }

  private async runAllLayer2() {
    const targetsNeedingL2 = this.targets.filter(t => {
      const key = this.targetKey(t);
      return this.results.has(key) && !this.layer2Results.has(key);
    });
    if (targetsNeedingL2.length === 0) return;

    for (let i = 0; i < targetsNeedingL2.length; i++) {
      if (this.abortController?.signal.aborted) break;
      const target = targetsNeedingL2[i];
      const key = this.targetKey(target);
      this.progressMsg = `L2: ${target.functionName} × ${target.label} (${i + 1}/${targetsNeedingL2.length})`;
      await this.runLayer2(target, key);
    }
  }

  private async runLayer2(target: InvestigationTarget, key: string) {
    if (this.runningLayer2.has(key)) return;

    // Find the FunctionCoverage for this target
    const fc = this.findFunctionCoverage(target);
    if (!fc) {
      this.errors = [...this.errors, `Layer2: Could not find function coverage for ${target.contractName}.${target.functionName}`];
      return;
    }

    this.runningLayer2 = new Set([...this.runningLayer2, key]);
    this.layer2AbortController = new AbortController();

    try {
      const l2Result = await runLayer2ForTarget(
        target,
        fc,
        this.annotations,
        (progress) => {
          this.layer2ProgressMsg = `${progress.currentClass} (${progress.completedClasses}/${progress.totalClasses}) — ${progress.currentPhase}`;
        },
        this.layer2AbortController.signal,
      );

      this.layer2Results = new Map([...this.layer2Results, [key, l2Result]]);
      saveLayer2Results(this.layer2Results);
      // Auto-add applicable similar bug findings
      for (const cr of l2Result.classes) {
        for (const match of cr.bugs) {
          if (match.report.applicable) this.addSimilarBugToFindings(match, target);
        }
      }
    } catch (err: any) {
      if (err.name !== 'AbortError') {
        this.errors = [...this.errors, `Layer2 ${target.label}: ${err.message}`];
        console.warn('Layer 2 investigation failed:', err.message);
      }
    } finally {
      const next = new Set(this.runningLayer2);
      next.delete(key);
      this.runningLayer2 = next;
      this.layer2ProgressMsg = '';
    }
  }

  private findFunctionCoverage(target: InvestigationTarget): FunctionCoverage | undefined {
    for (const [_, funcs] of this.coverageMap) {
      for (const fc of funcs) {
        if (fc.contractName === target.contractName && fc.functionName === target.functionName) {
          return fc;
        }
      }
    }
    return undefined;
  }

  private addToFindings(r: InvestigationResult) {
    const finding = {
      id: `inv_${Date.now()}_${Math.random().toString(36).slice(2, 6)}`,
      title: `[${r.label}] ${r.classNote.slice(0, 80)}`,
      severity: r.severity,
      description: [
        `**Label:** ${r.label}`,
        `**Matched Variants:** ${r.matchedVariants.join(', ') || 'none'}`,
        `**Confidence:** ${r.confidence}`,
        '',
        r.classNote,
        '',
        '**Evidence:**',
        r.evidence,
        '',
        r.exploitScenario ? `**Exploit Scenario:**\n${r.exploitScenario}` : '',
        '',
        `**Recommendation:**\n${r.recommendation}`,
      ].filter(Boolean).join('\n'),
      contractName: r.contractName,
      functionName: r.functionName,
      className: '',
      dismissed: false,
      kind: 'valid-bug' as const,
      userNote: `Generated from master bug investigation: ${r.label}`,
    };

    this.dispatchEvent(new CustomEvent('add-finding', {
      bubbles: true, composed: true,
      detail: finding,
    }));
  }

  private addSimilarBugToFindings(match: Layer2BugMatch, target: InvestigationTarget) {
    const finding = {
      id: `inv_l2_${Date.now()}_${Math.random().toString(36).slice(2, 6)}`,
      title: match.report.title || match.bug.title,
      severity: match.report.severity,
      description: [
        `**Similar Bug:** ${match.bug.title}`,
        `**Similarity:** ${(match.bug.similarity_score * 100).toFixed(0)}%`,
        `**Confidence:** ${match.report.confidence}`,
        match.bug.metadata?.protocol ? `**Protocol:** ${match.bug.metadata.protocol}` : '',
        match.bug.metadata?.firm ? `**Firm:** ${match.bug.metadata.firm}` : '',
        '',
        '**Summary:**',
        match.report.summary,
        '',
        '**Analysis:**',
        match.report.analysis,
        '',
        '**Recommendation:**',
        match.report.recommendation,
      ].filter(Boolean).join('\n'),
      contractName: target.contractName,
      functionName: target.functionName,
      className: '',
      dismissed: false,
      kind: 'valid-bug' as const,
      userNote: `Generated from similar bug scan (Layer 2): ${match.bug.title}`,
    };

    this.dispatchEvent(new CustomEvent('add-finding', {
      bubbles: true, composed: true,
      detail: finding,
    }));
  }
}
