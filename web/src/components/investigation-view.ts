/**
 * Phase 2: Investigation View — deep analysis of flagged vulnerability labels.
 *
 * Shows investigation targets (label × function pairs flagged as issue/not-sure),
 * allows running investigations individually or all at once, and displays results.
 */
import { LitElement, html, css, nothing } from 'lit';
import { customElement, property, state } from 'lit/decorators.js';
import type { FunctionCoverage } from '../lib/coverage-classes';
import type { AnnotationStore } from '../lib/review-store';
import { getLabelEntry } from '../lib/master-bugs';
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
    .run-all-btn:hover { background: rgba(122,162,247,0.1); }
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
    .investigate-btn:hover { background: rgba(122,162,247,0.1); }
    .investigate-btn.running { color: var(--yellow); border-color: var(--yellow); pointer-events: none; }

    /* ── Result display ── */
    .result {
      border: 1px solid var(--border); border-radius: 6px; overflow: hidden;
    }
    .result.applicable { border-color: rgba(248,81,73,0.4); }
    .result.not-applicable { border-color: rgba(158,206,106,0.3); }

    .result-header {
      display: flex; align-items: center; gap: 8px;
      padding: 10px 14px; background: var(--bg-secondary);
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
  `;

  @property({ type: Object }) coverageMap: Map<string, FunctionCoverage[]> = new Map();
  @property({ type: Object }) annotations: AnnotationStore = {};

  @state() private targets: InvestigationTarget[] = [];
  @state() private results = loadInvestigationResults();
  @state() private selectedIdx: number | null = null;
  @state() private runningAll = false;
  @state() private runningOne = new Set<string>();
  @state() private progressMsg = '';
  @state() private errors: string[] = [];
  private abortController: AbortController | null = null;

  updated(changed: Map<string, unknown>) {
    if (changed.has('coverageMap') || changed.has('annotations')) {
      this.targets = buildInvestigationTargets(this.coverageMap, this.annotations);
    }
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    this.abortController?.abort();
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
    const selected = this.selectedIdx === idx;
    const labelEntry = getLabelEntry(t.label);

    const issueCount = t.classes.filter(c => c.status === 'issue').length;
    const notSureCount = t.classes.filter(c => c.status === 'not-sure').length;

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
        </div>
      </div>
    `;
  }

  private renderDetail(target: InvestigationTarget) {
    const key = this.targetKey(target);
    const result = this.results.get(key);
    const isRunning = this.runningOne.has(key);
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

  // ─── Actions ────────────────────────────────────────────────

  private async runOne(target: InvestigationTarget) {
    const key = this.targetKey(target);
    if (this.runningOne.has(key)) return;

    this.runningOne = new Set([...this.runningOne, key]);
    try {
      const result = await investigateLabel(target);
      this.results = new Map([...this.results, [key, result]]);
      saveInvestigationResults(this.results);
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
    if (remaining.length === 0) return;

    this.runningAll = true;
    this.errors = [];
    this.abortController = new AbortController();

    try {
      await runAllInvestigations(
        remaining,
        (progress: InvestigationProgress) => {
          this.progressMsg = progress.current
            ? `${progress.current} (${progress.completed}/${progress.total})`
            : '';
        },
        (result: InvestigationResult) => {
          const key = `${result.contractName}.${result.functionName}.${result.label}`;
          this.results = new Map([...this.results, [key, result]]);
          saveInvestigationResults(this.results);
          // Auto-select the latest completed target
          const idx = this.targets.findIndex(t => this.targetKey(t) === key);
          if (idx >= 0) this.selectedIdx = idx;
        },
        this.abortController.signal,
        (target, error) => {
          this.errors = [...this.errors, `${target.label}: ${error}`];
        },
      );
    } finally {
      this.runningAll = false;
      this.progressMsg = '';
    }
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
}
