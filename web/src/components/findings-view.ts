import { LitElement, html, css, nothing } from 'lit';
import { customElement, property, state } from 'lit/decorators.js';
import type { BugResult } from '../lib/auto-review';
import { deduplicateBugs, type DedupProgress } from '../lib/dedup-bugs';
import { getStoredKey } from '../lib/ai-config';
import { validateAllFindings, runValidationAgent, type ValidationResult, type ValidationStep, type ValidationProgress, type ToolContext } from '../lib/validate-finding';
import type { ContractInfo, SetupConfig } from '../types';
import type { FunctionCoverage } from '../lib/coverage-classes';

export interface StoredBug extends BugResult {
  id: string;
  contractName: string;
  functionName: string;
  className: string;
  dismissed: boolean;
  validation?: ValidationResult;
}

const STORAGE_KEY = 'solc-audit-findings';

function loadFindings(): StoredBug[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    return raw ? JSON.parse(raw) : [];
  } catch { return []; }
}

function saveFindings(bugs: StoredBug[]): void {
  try { localStorage.setItem(STORAGE_KEY, JSON.stringify(bugs)); } catch {}
}

/** Content-based fingerprint for dedup (same title + location = same finding). */
function findingFingerprint(f: { title: string; contractName: string; functionName: string }): string {
  return `${f.title.toLowerCase().trim()}::${f.contractName}::${f.functionName}`;
}

const SEV_ORDER: Record<string, number> = { critical: 0, high: 1, medium: 2, low: 3 };
const SEV_COLORS: Record<string, { bg: string; text: string }> = {
  critical: { bg: 'rgba(248,81,73,0.15)', text: '#f85149' },
  high: { bg: 'rgba(248,81,73,0.10)', text: '#f85149' },
  medium: { bg: 'rgba(210,153,34,0.15)', text: '#d29922' },
  low: { bg: 'rgba(56,189,248,0.12)', text: '#38bdf8' },
};

@customElement('findings-view')
export class FindingsView extends LitElement {
  static styles = css`
    :host { display: block; overflow-y: auto; padding: 20px 32px; }

    h2 { font-size: 16px; color: var(--text-primary); margin: 0 0 4px; }
    .subtitle { font-size: 12px; color: var(--text-muted); margin-bottom: 16px; }
    .empty { color: var(--text-muted); font-size: 13px; padding: 40px 0; text-align: center; }

    .summary-bar {
      display: flex; gap: 12px; margin-bottom: 16px; flex-wrap: wrap;
    }
    .summary-chip {
      font-size: 11px; font-weight: 600; padding: 3px 10px;
      border-radius: 4px; display: flex; align-items: center; gap: 4px;
    }

    .filter-bar {
      display: flex; gap: 6px; margin-bottom: 16px; align-items: center;
    }
    .filter-btn {
      font-size: 11px; padding: 3px 10px; border-radius: 4px;
      border: 1px solid var(--border); background: none;
      color: var(--text-muted); cursor: pointer; font-family: var(--font-sans);
    }
    .filter-btn:hover { border-color: var(--text-secondary); }
    .filter-btn.active { background: var(--accent); color: #fff; border-color: var(--accent); }

    .finding-card {
      border: 1px solid var(--border); border-radius: 6px;
      margin-bottom: 12px; overflow: hidden;
      transition: border-color 0.15s;
    }
    .finding-card:hover { border-color: var(--text-muted); }
    .finding-card.dismissed { opacity: 0.5; }
    .finding-card.validated { border-left: 3px solid #f85149; }
    .finding-card.rejected { border-left: 3px solid #9ece6a; }

    .finding-header {
      display: flex; align-items: center; gap: 8px;
      padding: 10px 14px; cursor: pointer;
      background: var(--bg-secondary);
    }
    .finding-title {
      font-size: 13px; font-weight: 600; color: var(--text-primary); flex: 1;
    }
    .sev-badge {
      font-size: 10px; font-weight: 700; padding: 2px 8px;
      border-radius: 3px; text-transform: uppercase;
    }
    .kind-badge {
      font-size: 10px; padding: 2px 6px; border-radius: 3px;
      background: rgba(167,139,250,0.12); color: #a78bfa;
      font-weight: 500;
    }
    .val-badge {
      font-size: 9px; font-weight: 700; padding: 2px 6px; border-radius: 3px;
      text-transform: uppercase;
    }
    .val-badge.confirmed { background: rgba(248,81,73,0.15); color: #f85149; }
    .val-badge.rejected { background: rgba(158,206,106,0.15); color: #9ece6a; }
    .val-badge.validating { background: rgba(210,153,34,0.15); color: #d29922; animation: pulse 1.5s infinite; }
    @keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.5; } }
    .finding-location {
      font-size: 11px; color: var(--text-muted);
      font-family: var(--font-mono, monospace);
    }

    .finding-body { padding: 12px 14px; }
    .finding-desc {
      font-size: 12px; color: var(--text-secondary);
      line-height: 1.6; margin-bottom: 10px;
      white-space: pre-wrap;
    }
    .finding-invariant {
      font-size: 11px; padding: 8px 12px;
      background: var(--bg-tertiary); border-radius: 4px;
      margin-bottom: 10px; font-family: var(--font-mono, monospace);
      color: var(--text-secondary);
    }
    .finding-invariant-label {
      font-size: 10px; font-weight: 600; color: var(--text-muted);
      margin-bottom: 4px; font-family: var(--font-sans);
    }
    .finding-actions {
      display: flex; gap: 6px; padding-top: 8px;
      border-top: 1px solid var(--border);
    }
    .action-btn {
      font-size: 11px; padding: 3px 10px; border-radius: 3px;
      border: 1px solid var(--border); background: none;
      color: var(--text-muted); cursor: pointer; font-family: var(--font-sans);
    }
    .action-btn:hover { border-color: var(--text-secondary); color: var(--text-secondary); }
    .action-btn.dismiss { color: #f85149; }
    .action-btn.dismiss:hover { background: rgba(248,81,73,0.1); }
    .action-btn.navigate { color: var(--accent); }
    .action-btn.navigate:hover { background: rgba(122,162,247,0.1); }
    .action-btn.validate { color: #d29922; }
    .action-btn.validate:hover { background: rgba(210,153,34,0.1); }

    .dedup-btn, .validate-all-btn {
      font-size: 11px; padding: 4px 12px; border-radius: 4px;
      border: 1px solid #a78bfa; background: transparent;
      color: #a78bfa; cursor: pointer; font-family: var(--font-sans);
      font-weight: 500;
    }
    .dedup-btn:hover, .validate-all-btn:hover { background: rgba(167,139,250,0.1); }
    .dedup-btn.running, .validate-all-btn.running { color: var(--yellow); border-color: var(--yellow); pointer-events: none; }
    .dedup-btn:disabled, .validate-all-btn:disabled { opacity: 0.4; cursor: not-allowed; }
    .validate-all-btn { border-color: #d29922; color: #d29922; }
    .validate-all-btn:hover { background: rgba(210,153,34,0.1); }

    .download-btn {
      font-size: 11px; padding: 4px 12px; border-radius: 4px;
      border: 1px solid var(--green, #9ece6a); background: transparent;
      color: var(--green, #9ece6a); cursor: pointer; font-family: var(--font-sans);
      font-weight: 500;
    }
    .download-btn:hover { background: rgba(158,206,106,0.1); }

    .dedup-progress, .validate-progress {
      font-size: 11px; color: var(--yellow); margin-bottom: 12px;
      padding: 6px 10px; background: var(--bg-secondary); border-radius: 4px;
    }
    .dedup-result {
      font-size: 11px; margin-bottom: 12px;
      padding: 6px 10px; border-radius: 4px;
      background: rgba(158,206,106,0.08); color: var(--green);
      border: 1px solid rgba(158,206,106,0.2);
    }

    .merged-locations {
      display: flex; gap: 4px; flex-wrap: wrap; margin-top: 4px;
    }
    .merged-loc {
      font-size: 10px; padding: 1px 6px; border-radius: 3px;
      background: rgba(167,139,250,0.1); color: #a78bfa;
      font-family: var(--font-mono, monospace); cursor: pointer;
    }
    .merged-loc:hover { background: rgba(167,139,250,0.2); }
    .merged-badge {
      font-size: 9px; padding: 1px 5px; border-radius: 3px;
      background: rgba(167,139,250,0.12); color: #a78bfa;
      font-weight: 600;
    }

    /* ── Validation result section ── */
    .validation-section {
      margin-top: 10px; padding: 10px 12px;
      border-radius: 4px; font-size: 12px; line-height: 1.5;
    }
    .validation-section.confirmed {
      background: rgba(248,81,73,0.05);
      border: 1px solid rgba(248,81,73,0.2);
    }
    .validation-section.rejected {
      background: rgba(158,206,106,0.05);
      border: 1px solid rgba(158,206,106,0.2);
    }
    .validation-header {
      display: flex; align-items: center; gap: 6px; margin-bottom: 6px;
    }
    .validation-label {
      font-size: 10px; font-weight: 700; text-transform: uppercase;
    }
    .validation-label.confirmed { color: #f85149; }
    .validation-label.rejected { color: #9ece6a; }
    .validation-confidence {
      font-size: 10px; color: var(--text-muted); font-weight: 500;
    }
    .validation-text {
      color: var(--text-secondary); white-space: pre-wrap;
    }
    .validation-scenario {
      margin-top: 6px; padding: 6px 8px;
      background: rgba(248,81,73,0.05); border-radius: 3px;
      font-size: 11px; color: var(--text-secondary); white-space: pre-wrap;
    }
    .validation-scenario-label {
      font-size: 10px; font-weight: 600; color: var(--text-muted);
      margin-bottom: 3px;
    }

    /* ── Investigation trail ── */
    .validation-section.undecided {
      background: rgba(210,153,34,0.05);
      border: 1px solid rgba(210,153,34,0.2);
    }
    .validation-label.undecided { color: #d29922; }
    .val-badge.undecided { background: rgba(210,153,34,0.15); color: #d29922; }

    .validation-steps { margin-top: 8px; }
    .validation-steps summary {
      font-size: 11px; color: var(--text-muted); cursor: pointer;
      padding: 4px 0; user-select: none;
    }
    .validation-steps summary:hover { color: var(--text-secondary); }
    .step-item { padding: 4px 0; border-bottom: 1px solid var(--border); font-size: 11px; }
    .step-item:last-child { border-bottom: none; }
    .step-tool-call { color: #7aa2f7; font-family: var(--font-mono, monospace); }
    .step-tool-result {
      margin-top: 2px;
    }
    .step-tool-result details { margin: 0; }
    .step-tool-result summary {
      font-size: 10px; color: var(--text-muted); cursor: pointer; padding: 2px 0;
    }
    .step-tool-result pre {
      font-size: 10px; line-height: 1.4; margin: 4px 0 0;
      padding: 6px 8px; background: var(--bg-tertiary); border-radius: 3px;
      overflow-x: auto; max-height: 200px; overflow-y: auto;
      color: var(--text-secondary); white-space: pre-wrap; word-break: break-word;
    }
    .step-thinking { color: var(--text-muted); font-style: italic; white-space: pre-wrap; }
    .step-decision { font-weight: 600; }
    .step-decision.confirm_issue { color: #f85149; }
    .step-decision.reject_issue { color: #9ece6a; }
    .step-decision.undecided { color: #d29922; }

    .step-live { padding: 4px 8px; font-size: 11px; color: #d29922; font-family: var(--font-mono, monospace); animation: pulse 1.5s infinite; }
  `;

  @property({ type: Array }) contracts: ContractInfo[] = [];
  @property({ attribute: false }) coverageMap = new Map<string, FunctionCoverage[]>();
  @property({ attribute: false }) setupConfig: SetupConfig = { contracts: {}, relations: [], assets: [], actors: [] };
  @state() private findings: StoredBug[] = [];
  @state() private expanded = new Set<string>();
  @state() private filter: string | null = null;
  @state() private showDismissed = false;
  @state() private deduping = false;
  @state() private dedupProgress = '';
  @state() private dedupResult = '';
  private dedupAbort: AbortController | null = null;
  @state() private validating = false;
  @state() private validateProgress = '';
  @state() private validatingIds = new Set<string>();
  @state() private liveSteps = new Map<string, ValidationStep[]>();
  private validateAbort: AbortController | null = null;

  connectedCallback() {
    super.connectedCallback();
    this.findings = this.deduplicateFindings(loadFindings());
    this._storageHandler = () => { this.findings = this.deduplicateFindings(loadFindings()); };
    window.addEventListener('storage', this._storageHandler);
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    if (this._storageHandler) window.removeEventListener('storage', this._storageHandler);
  }
  private _storageHandler: (() => void) | null = null;

  /** Called externally to add new bugs from auto-review (content-deduped). */
  addBugs(bugs: StoredBug[]) {
    const existingFps = new Set(this.findings.map(f => findingFingerprint(f)));
    const newBugs = bugs.filter(b => {
      const fp = findingFingerprint(b);
      if (existingFps.has(fp)) return false;
      existingFps.add(fp); // also dedup within the incoming batch
      return true;
    });
    if (newBugs.length === 0) return;
    this.findings = [...this.findings, ...newBugs];
    saveFindings(this.findings);
  }

  private get filtered(): StoredBug[] {
    let list = this.findings;
    if (!this.showDismissed) list = list.filter(f => !f.dismissed);
    if (this.filter) list = list.filter(f => f.severity === this.filter);
    return list.sort((a, b) => (SEV_ORDER[a.severity] ?? 9) - (SEV_ORDER[b.severity] ?? 9));
  }

  private get sevCounts(): Record<string, number> {
    const counts: Record<string, number> = { critical: 0, high: 0, medium: 0, low: 0 };
    for (const f of this.findings) {
      if (!f.dismissed) counts[f.severity] = (counts[f.severity] || 0) + 1;
    }
    return counts;
  }

  render() {
    const counts = this.sevCounts;
    const total = Object.values(counts).reduce((s, n) => s + n, 0);
    const filtered = this.filtered;
    const validateScope = this.showDismissed ? this.findings : this.findings.filter(f => !f.dismissed);
    const unvalidated = validateScope.filter(f => !f.validation).length;
    const validateCount = validateScope.length;

    return html`
      <h2>Findings</h2>
      <div class="subtitle">${total} active finding${total !== 1 ? 's' : ''} from AI auto-review</div>

      ${total > 0 || this.findings.length > 0 ? html`
        <div class="summary-bar">
          ${(['critical', 'high', 'medium', 'low'] as const).map(sev => {
            const c = SEV_COLORS[sev];
            return counts[sev] > 0 ? html`
              <span class="summary-chip" style="background:${c.bg};color:${c.text}">
                ${counts[sev]} ${sev}
              </span>
            ` : nothing;
          })}
        </div>

        <div class="filter-bar">
          <button class="filter-btn ${!this.filter ? 'active' : ''}"
            @click=${() => this.filter = null}>All</button>
          ${(['critical', 'high', 'medium', 'low'] as const).map(sev => html`
            <button class="filter-btn ${this.filter === sev ? 'active' : ''}"
              @click=${() => this.filter = this.filter === sev ? null : sev}>${sev}</button>
          `)}
          <span style="flex:1"></span>
          <button class="filter-btn ${this.showDismissed ? 'active' : ''}"
            @click=${() => this.showDismissed = !this.showDismissed}>
            ${this.showDismissed ? 'Hide' : 'Show'} dismissed
          </button>
          ${getStoredKey() && validateCount > 0 ? html`
            <button class="validate-all-btn ${this.validating ? 'running' : ''}"
              ?disabled=${this.validating}
              @click=${this.onValidateAll}>
              ${this.validating ? 'Validating...' : unvalidated < validateCount ? `Re-Validate All (${validateCount})` : `Validate All (${validateCount})`}
            </button>
          ` : nothing}
          ${getStoredKey() && total >= 2 ? html`
            <button class="dedup-btn ${this.deduping ? 'running' : ''}"
              ?disabled=${this.deduping}
              @click=${this.onDedup}>
              ${this.deduping ? 'Merging...' : 'Merge Duplicates'}
            </button>
          ` : nothing}
          ${total > 0 ? html`
            <button class="download-btn" @click=${this.downloadReport}>Download Report</button>
          ` : nothing}
        </div>
        ${this.validateProgress ? html`<div class="validate-progress">${this.validateProgress}</div>` : nothing}
        ${this.dedupProgress ? html`<div class="dedup-progress">${this.dedupProgress}</div>` : nothing}
        ${this.dedupResult ? html`<div class="dedup-result">${this.dedupResult}</div>` : nothing}
      ` : nothing}

      ${filtered.length === 0 ? html`
        <div class="empty">
          ${this.findings.length === 0
            ? 'No findings yet. Run AI Auto-Review from the Coverage Classes tab to generate findings.'
            : 'No findings match the current filter.'}
        </div>
      ` : nothing}

      ${filtered.map(f => this.renderFinding(f))}
    `;
  }

  private renderFinding(f: StoredBug) {
    const isExpanded = this.expanded.has(f.id);
    const c = SEV_COLORS[f.severity] || SEV_COLORS.medium;
    const v = f.validation;
    const isValidating = this.validatingIds.has(f.id);

    const cardClass = f.dismissed ? 'dismissed' : v ? (v.validated === true ? 'validated' : v.validated === false ? 'rejected' : '') : '';

    return html`
      <div class="finding-card ${cardClass}">
        <div class="finding-header" @click=${() => this.toggleExpand(f.id)}>
          <span class="sev-badge" style="background:${c.bg};color:${c.text}">${f.severity}</span>
          <span class="finding-title">${f.title}</span>
          ${f.kind === 'verify-via-traversal' ? html`
            <span class="kind-badge">needs verification</span>
          ` : nothing}
          ${isValidating ? html`
            <span class="val-badge validating">validating...</span>
          ` : v ? html`
            <span class="val-badge ${v.validated === true ? 'confirmed' : v.validated === false ? 'rejected' : 'undecided'}">
              ${v.validated === true ? 'confirmed' : v.validated === false ? 'rejected' : 'undecided'}
            </span>
          ` : nothing}
          ${(f as any).mergedLocations ? html`
            <span class="merged-badge">${(f as any).mergedLocations.length} locations</span>
          ` : nothing}
          <span class="finding-location">${f.contractName}.${f.functionName}</span>
        </div>
        ${isExpanded ? html`
          <div class="finding-body">
            <div class="finding-desc">${f.description}</div>
            ${(f as any).mergedLocations ? html`
              <div class="merged-locations">
                ${((f as any).mergedLocations as string[]).map(loc => html`
                  <span class="merged-loc" @click=${() => {
                    const [cn, fn] = loc.split('.');
                    this.dispatchEvent(new CustomEvent('navigate-to-classes', {
                      bubbles: true, composed: true,
                      detail: { contractName: cn, functionName: fn },
                    }));
                  }}>${loc}</span>
                `)}
              </div>
            ` : nothing}
            ${f.invariant ? html`
              <div class="finding-invariant-label">Invariant to verify:</div>
              <div class="finding-invariant">
                ${f.invariant.description}
                <br/><code>${f.invariant.assert}</code>
              </div>
            ` : nothing}
            ${isValidating && this.liveSteps.has(f.id) ? html`
              <div style="margin-top:8px">
                ${(this.liveSteps.get(f.id) || []).slice(-5).map(step => html`
                  <div class="step-live">${step.type === 'tool_call' ? `${step.toolName}(${Object.values(step.toolArgs || {}).map(v => JSON.stringify(v)).join(', ')})` : step.type === 'decision' ? `Decision: ${step.toolName}` : step.type === 'thinking' ? (step.result || '').slice(0, 100) : `${step.toolName} result`}</div>
                `)}
              </div>
            ` : nothing}
            ${v ? this.renderValidation(v) : nothing}
            <div class="finding-actions">
              <button class="action-btn navigate"
                @click=${() => this.navigateToClass(f)}>Go to class</button>
              ${getStoredKey() ? html`
                <button class="action-btn validate"
                  ?disabled=${isValidating}
                  @click=${() => this.validateOne(f)}>
                  ${isValidating ? 'Validating...' : v ? 'Re-Validate' : 'Validate'}
                </button>
              ` : nothing}
              <button class="action-btn dismiss"
                @click=${() => this.toggleDismiss(f)}>
                ${f.dismissed ? 'Restore' : 'Dismiss'}
              </button>
            </div>
          </div>
        ` : nothing}
      </div>
    `;
  }

  private renderValidation(v: ValidationResult) {
    const cls = v.validated === true ? 'confirmed' : v.validated === false ? 'rejected' : 'undecided';
    const label = v.validated === true ? 'Vulnerability Confirmed' : v.validated === false ? 'Not Applicable' : 'Undecided';
    return html`
      <div class="validation-section ${cls}">
        <div class="validation-header">
          <span class="validation-label ${cls}">${label}</span>
          <span class="validation-confidence">${v.confidence} confidence</span>
        </div>
        <div class="validation-text">${v.analysis}</div>
        ${v.validated && v.scenario ? html`
          <div class="validation-scenario-label">Attack / Failure Scenario:</div>
          <div class="validation-scenario">${v.scenario}</div>
        ` : nothing}
        ${v.recommendation ? html`
          <div style="margin-top:6px;font-size:11px;color:var(--text-muted);">
            <strong>Recommendation:</strong> ${v.recommendation}
          </div>
        ` : nothing}
        ${v.steps && v.steps.length > 0 ? html`
          <details class="validation-steps">
            <summary>Investigation Trail (${v.steps.length} steps)</summary>
            ${v.steps.map(step => this.renderStep(step))}
          </details>
        ` : nothing}
      </div>
    `;
  }

  private renderStep(step: ValidationStep) {
    switch (step.type) {
      case 'tool_call': {
        const argsStr = step.toolArgs ? Object.entries(step.toolArgs).map(([k, v]) => `${k}=${JSON.stringify(v)}`).join(', ') : '';
        return html`<div class="step-item"><span class="step-tool-call">${step.toolName}(${argsStr})</span></div>`;
      }
      case 'tool_result': {
        const preview = (step.result || '').slice(0, 80);
        const full = step.result || '';
        return html`
          <div class="step-item step-tool-result">
            <details>
              <summary>${step.toolName} result (${full.length} chars): ${preview}${full.length > 80 ? '...' : ''}</summary>
              <pre>${full}</pre>
            </details>
          </div>`;
      }
      case 'thinking':
        return html`<div class="step-item step-thinking">${step.result}</div>`;
      case 'decision':
        return html`<div class="step-item step-decision ${step.toolName || ''}">${step.toolName === 'confirm_issue' ? 'CONFIRMED' : step.toolName === 'reject_issue' ? 'REJECTED' : 'UNDECIDED'}: ${step.result || ''}</div>`;
      default:
        return nothing;
    }
  }

  // ─── Download Report ─────────────────────────────────────────

  private downloadReport() {
    const active = this.findings.filter(f => !f.dismissed);
    const counts = this.sevCounts;
    const total = Object.values(counts).reduce((s, n) => s + n, 0);

    const lines: string[] = [
      '# Findings Report',
      '',
      `**${total} active findings** from AI auto-review`,
      '',
    ];

    // Summary
    const summary = (['critical', 'high', 'medium', 'low'] as const)
      .filter(s => counts[s] > 0)
      .map(s => `- **${counts[s]}** ${s}`)
      .join('\n');
    if (summary) {
      lines.push('## Summary', '', summary, '');
    }

    // Findings grouped by severity
    const sorted = [...active].sort((a, b) => (SEV_ORDER[a.severity] ?? 9) - (SEV_ORDER[b.severity] ?? 9));
    let lastSev = '';
    for (const f of sorted) {
      if (f.severity !== lastSev) {
        lastSev = f.severity;
        lines.push(`## ${f.severity.charAt(0).toUpperCase() + f.severity.slice(1)}`, '');
      }
      lines.push(`### ${f.title}`, '');
      lines.push(`- **Severity:** ${f.severity}`);
      lines.push(`- **Location:** \`${f.contractName}.${f.functionName}\``);
      if ((f as any).mergedLocations) {
        const locs = ((f as any).mergedLocations as string[]).map(l => `\`${l}\``).join(', ');
        lines.push(`- **Additional locations:** ${locs}`);
      }
      if (f.kind) lines.push(`- **Kind:** ${f.kind}`);
      if (f.validation) {
        lines.push(`- **Validation:** ${f.validation.validated ? 'Confirmed' : 'Rejected'} (${f.validation.confidence} confidence)`);
      }
      lines.push('', f.description, '');
      if (f.invariant) {
        lines.push('**Invariant to verify:**', '', f.invariant.description, '', '```', f.invariant.assert, '```', '');
      }
      if (f.validation) {
        lines.push('**Validation Analysis:**', '', f.validation.analysis, '');
        if (f.validation.validated && f.validation.scenario) {
          lines.push('**Attack / Failure Scenario:**', '', f.validation.scenario, '');
        }
        if (f.validation.recommendation) {
          lines.push('**Recommendation:**', '', f.validation.recommendation, '');
        }
      }
      lines.push('---', '');
    }

    const md = lines.join('\n');
    const blob = new Blob([md], { type: 'text/markdown;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = 'findings-report.md';
    a.click();
    URL.revokeObjectURL(url);
  }

  // ─── Actions ─────────────────────────────────────────────────

  private toggleExpand(id: string) {
    const next = new Set(this.expanded);
    if (next.has(id)) next.delete(id); else next.add(id);
    this.expanded = next;
  }

  private toggleDismiss(f: StoredBug) {
    this.findings = this.findings.map(b =>
      b.id === f.id ? { ...b, dismissed: !b.dismissed } : b
    );
    saveFindings(this.findings);
  }

  /** Remove duplicates, keeping the first occurrence (by content fingerprint). */
  private deduplicateFindings(findings: StoredBug[]): StoredBug[] {
    const seen = new Set<string>();
    const deduped: StoredBug[] = [];
    for (const f of findings) {
      const fp = findingFingerprint(f);
      if (seen.has(fp)) continue;
      seen.add(fp);
      deduped.push(f);
    }
    if (deduped.length < findings.length) {
      console.log(`[Findings] Deduped ${findings.length - deduped.length} duplicate finding(s)`);
      saveFindings(deduped);
    }
    return deduped;
  }

  // ─── Validation ──────────────────────────────────────────────

  private buildToolContext(): ToolContext {
    return {
      contracts: this.contracts,
      coverageMap: this.coverageMap,
      setupConfig: this.setupConfig,
      allFindings: this.findings,
    };
  }

  private async validateOne(f: StoredBug) {
    if (!getStoredKey() || this.validatingIds.has(f.id)) return;

    const next = new Set(this.validatingIds);
    next.add(f.id);
    this.validatingIds = next;

    // Clear live steps for this finding
    const nextLive = new Map(this.liveSteps);
    nextLive.set(f.id, []);
    this.liveSteps = nextLive;

    try {
      const { getStoredModel } = await import('../lib/ai-config');
      const ctx = this.buildToolContext();
      const result = await runValidationAgent(
        f, ctx,
        (step) => {
          const updated = new Map(this.liveSteps);
          const steps = [...(updated.get(f.id) || []), step];
          updated.set(f.id, steps);
          this.liveSteps = updated;
        },
        getStoredKey(), getStoredModel(),
      );
      this.applyValidation(f.id, result);
    } catch (err: any) {
      console.warn(`Validation failed for "${f.title}":`, err.message);
    } finally {
      const next2 = new Set(this.validatingIds);
      next2.delete(f.id);
      this.validatingIds = next2;
      // Clear live steps
      const nextLive2 = new Map(this.liveSteps);
      nextLive2.delete(f.id);
      this.liveSteps = nextLive2;
    }
  }

  private async onValidateAll() {
    if (this.validating) {
      this.validateAbort?.abort();
      this.validating = false;
      this.validateProgress = '';
      return;
    }

    this.validating = true;
    this.validateAbort = new AbortController();

    // When showing dismissed, re-validate everything; otherwise only non-dismissed
    // Clear all validation results and restore auto-dismissed findings
    this.findings = this.findings.map(f =>
      f.dismissed && f.validation && !f.validation.validated
        ? { ...f, validation: undefined, dismissed: false }
        : { ...f, validation: undefined }
    );
    saveFindings(this.findings);
    const toValidate = this.showDismissed
      ? [...this.findings]
      : this.findings.filter(f => !f.dismissed);

    try {
      const ctx = this.buildToolContext();
      await validateAllFindings(
        toValidate,
        ctx,
        (progress: ValidationProgress) => {
          this.validateProgress = progress.current
            ? `Validating: ${progress.current} (${progress.completed}/${progress.total})`
            : '';
        },
        (finding, result) => {
          this.applyValidation(finding.id, result, true);
        },
        (findingId, step) => {
          const updated = new Map(this.liveSteps);
          const steps = [...(updated.get(findingId) || []), step];
          updated.set(findingId, steps);
          this.liveSteps = updated;
        },
        this.validateAbort.signal,
      );
    } catch (err: any) {
      if (err.name !== 'AbortError') {
        console.warn('Validate all failed:', err.message);
      }
    } finally {
      this.validating = false;
      this.validateProgress = '';
    }
  }

  private applyValidation(findingId: string, result: ValidationResult, autoDismiss = false) {
    this.findings = this.findings.map(b =>
      b.id === findingId ? { ...b, validation: result } : b
    );
    saveFindings(this.findings);

    // Auto-dismiss rejected findings only during batch validation
    if (autoDismiss && result.validated === false) {
      this.findings = this.findings.map(b =>
        b.id === findingId ? { ...b, dismissed: true } : b
      );
      saveFindings(this.findings);
    }
  }

  // ─── Dedup ───────────────────────────────────────────────────

  private async onDedup() {
    if (this.deduping) return;
    const active = this.findings.filter(f => !f.dismissed);
    if (active.length < 2) return;

    this.deduping = true;
    this.dedupResult = '';
    this.dedupAbort = new AbortController();

    try {
      const merged = await deduplicateBugs(
        this.findings,
        (progress: DedupProgress) => {
          this.dedupProgress = progress.detail || progress.phase;
        },
        this.dedupAbort.signal,
      );
      const removed = this.findings.length - merged.length;
      this.findings = merged;
      saveFindings(merged);
      this.dedupResult = removed > 0
        ? `Merged ${removed} duplicate finding${removed !== 1 ? 's' : ''}`
        : 'No duplicates found';
    } catch (err: any) {
      if (err.name !== 'AbortError') {
        this.dedupResult = `Dedup failed: ${err.message}`;
      }
    } finally {
      this.deduping = false;
      this.dedupProgress = '';
    }
  }

  private navigateToClass(f: StoredBug) {
    this.dispatchEvent(new CustomEvent('navigate-to-classes', {
      bubbles: true, composed: true,
      detail: { contractName: f.contractName, functionName: f.functionName },
    }));
  }
}
