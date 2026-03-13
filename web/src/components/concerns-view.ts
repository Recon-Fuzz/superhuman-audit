import { LitElement, html, css } from 'lit';
import { customElement, property, state } from 'lit/decorators.js';
import type {
  AnalysisResult, FunctionAnalysis, SecurityFinding, PathInfo,
  ArithCheck, StatementInfo, FindingCategory, FindingSeverity,
} from '../types';
import { escalateConcern, type EscalationResult } from '../lib/escalate';
import { generateHarness, type TruncationKind, type HarnessInput } from '../lib/harness-gen';
import {
  reviewAllConcerns,
  loadConcernReviewResults,
  saveConcernReviewResults,
  type ConcernForReview,
  type ConcernReviewResult,
  type ConcernReviewProgress,
} from '../lib/auto-review-concerns';
import { getStoredKey } from '../lib/ai-config';

/** A deduplicated concern: same code fingerprint = same concern. */
interface DedupConcern {
  /** Unique key: category + code fingerprint */
  key: string;
  category: FindingCategory;
  severity: FindingSeverity;
  /** Human-readable label */
  label: string;
  /** The code statements (non-condition) that define this concern */
  codeFingerprint: string;
  /** All locations where this concern appears */
  locations: ConcernLocation[];
  /** Representative arith check details (if arithmetic) */
  check?: string;
  opText?: string;
  bound?: string;
  /** Reentrancy details */
  callKind?: string;
  stateWritesAfter?: string[];
  stateReadsBefore?: string[];
  /** Access control details */
  stateMutations?: string[];
  visibility?: string;
}

interface ConcernLocation {
  contractName: string;
  functionName: string;
  functionId: number;
  pathIndex?: number;
  opNode?: number;
}

const SEVERITY_ORDER: Record<string, number> = { Critical: 0, High: 1, Medium: 2, Low: 3 };
const CATEGORY_ICONS: Record<string, string> = {
  'reentrancy': 'CEI',
  'access-control': 'ACL',
  'arithmetic': 'MATH',
  'precision': 'PREC',
  'unchecked-return': 'RET',
};

@customElement('concerns-view')
export class ConcernsView extends LitElement {
  static styles = css`
    :host { display: flex; flex-direction: column; height: 100%; overflow: hidden; }

    .header {
      display: flex; align-items: center; gap: 12px;
      padding: 12px 16px; flex-shrink: 0;
      background: var(--bg-secondary);
      border-bottom: 1px solid var(--border);
    }
    .header h2 { font-size: 14px; font-weight: 600; color: var(--text-primary); margin: 0; }
    .stat { font-size: 12px; color: var(--text-muted); }
    .stat b { color: var(--text-secondary); }

    .filters {
      display: flex; gap: 6px; padding: 8px 16px; flex-shrink: 0;
      border-bottom: 1px solid var(--border);
      flex-wrap: wrap;
    }
    .filter-btn {
      font-size: 11px; padding: 3px 10px; border-radius: 12px;
      border: 1px solid var(--border); background: var(--bg-tertiary);
      color: var(--text-muted); cursor: pointer; font-family: var(--font-sans);
      transition: all 0.15s;
    }
    .filter-btn:hover { border-color: var(--accent); color: var(--text-secondary); }
    .filter-btn.active { background: var(--accent); color: #fff; border-color: var(--accent); }

    .list { flex: 1; overflow-y: auto; padding: 8px 0; }

    .concern {
      padding: 10px 16px;
      border-bottom: 1px solid var(--border);
      cursor: pointer;
      transition: background 0.1s;
    }
    .concern:hover { background: var(--bg-tertiary); }
    .concern.expanded { background: var(--bg-secondary); }

    .concern-header {
      display: flex; align-items: center; gap: 8px;
    }
    .severity-badge {
      font-size: 10px; font-weight: 700; padding: 2px 6px;
      border-radius: 3px; text-transform: uppercase; flex-shrink: 0;
    }
    .severity-Critical { background: #f85149; color: #fff; }
    .severity-High { background: #da3633; color: #fff; }
    .severity-Medium { background: #d29922; color: #fff; }
    .severity-Low { background: #388bfd; color: #fff; }

    .category-badge {
      font-size: 10px; font-weight: 600; padding: 2px 6px;
      border-radius: 3px; background: var(--bg-tertiary);
      color: var(--text-muted); flex-shrink: 0;
      font-family: var(--font-mono, monospace);
    }

    .concern-label {
      font-size: 13px; color: var(--text-primary); flex: 1;
      overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    }

    .loc-count {
      font-size: 11px; color: var(--text-muted); flex-shrink: 0;
      background: var(--bg-tertiary); padding: 1px 6px; border-radius: 8px;
    }

    .concern-detail {
      margin-top: 8px; padding: 8px 12px;
      background: var(--bg-primary); border-radius: 4px;
      border: 1px solid var(--border);
    }

    .fingerprint {
      font-size: 12px; color: var(--text-secondary);
      font-family: var(--font-mono, monospace);
      white-space: pre-wrap; line-height: 1.5;
      max-height: 200px; overflow-y: auto;
      margin-bottom: 8px;
    }

    .locations { margin-top: 6px; }
    .loc-item {
      display: flex; align-items: center; gap: 6px;
      padding: 3px 0; font-size: 12px;
      color: var(--text-muted);
    }
    .loc-link {
      color: var(--accent); cursor: pointer; text-decoration: none;
    }
    .loc-link:hover { text-decoration: underline; }

    .empty {
      display: flex; align-items: center; justify-content: center;
      height: 100%; color: var(--text-muted); font-size: 13px;
    }

    .summary-bar {
      display: flex; gap: 12px; align-items: center;
    }

    /* Escalation */
    .escalate-btn {
      font-size: 11px; padding: 3px 10px; border-radius: 3px;
      border: 1px solid var(--accent); background: transparent;
      color: var(--accent); cursor: pointer; font-family: var(--font-sans);
      transition: all 0.15s; margin-top: 8px;
    }
    .escalate-btn:hover { background: var(--accent); color: #fff; }
    .escalate-btn:disabled { opacity: 0.4; cursor: not-allowed; }
    .escalate-btn.running {
      border-color: var(--yellow); color: var(--yellow);
      animation: pulse 1.5s infinite;
    }
    @keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.5; } }

    .escalation-result {
      margin-top: 8px; padding: 8px 12px;
      border-radius: 4px; font-size: 12px;
    }
    .escalation-result.has-loss {
      background: rgba(248, 81, 73, 0.1);
      border: 1px solid rgba(248, 81, 73, 0.3);
      color: #f85149;
    }
    .escalation-result.no-loss {
      background: rgba(158, 206, 106, 0.1);
      border: 1px solid rgba(158, 206, 106, 0.3);
      color: var(--green);
    }
    .escalation-result.error {
      background: rgba(210, 153, 34, 0.1);
      border: 1px solid rgba(210, 153, 34, 0.3);
      color: var(--yellow);
    }
    .max-loss {
      font-size: 16px; font-weight: 700;
      font-family: var(--font-mono, monospace);
    }
    .harness-toggle {
      font-size: 11px; color: var(--accent); cursor: pointer;
      margin-top: 4px; display: inline-block;
    }
    .harness-source {
      margin-top: 4px; padding: 8px;
      background: var(--bg-primary); border-radius: 3px;
      font-family: var(--font-mono, monospace);
      font-size: 11px; white-space: pre-wrap;
      max-height: 200px; overflow-y: auto;
      color: var(--text-secondary);
    }
    .escalate-all-btn {
      font-size: 12px; padding: 4px 14px; border-radius: 3px;
      border: 1px solid var(--accent); background: var(--accent);
      color: #fff; cursor: pointer; font-family: var(--font-sans);
    }
    .escalate-all-btn:hover { opacity: 0.9; }
    .escalate-all-btn:disabled { opacity: 0.4; cursor: not-allowed; }

    /* AI Review */
    .ai-review-btn {
      font-size: 12px; padding: 4px 14px; border-radius: 3px;
      border: 1px solid var(--accent); background: transparent;
      color: var(--accent); cursor: pointer; font-family: var(--font-sans);
    }
    .ai-review-btn:hover { background: rgba(122,162,247,0.1); }
    .ai-review-btn.running { color: var(--yellow); border-color: var(--yellow); pointer-events: none; }
    .ai-review-btn:disabled { opacity: 0.4; cursor: not-allowed; }

    .ai-progress {
      font-size: 11px; color: var(--yellow); padding: 6px 16px;
      border-bottom: 1px solid var(--border); background: var(--bg-primary);
    }

    .ai-verdict {
      display: inline-flex; align-items: center; gap: 4px;
      font-size: 10px; padding: 1px 6px; border-radius: 3px;
      font-weight: 600; flex-shrink: 0; margin-left: auto;
    }
    .ai-verdict.safe { background: rgba(158,206,106,0.15); color: var(--green); }
    .ai-verdict.issue { background: rgba(248,81,73,0.15); color: #f85149; }
    .ai-verdict.not-sure { background: rgba(210,153,34,0.15); color: #d29922; }

    .ai-inline-note {
      font-size: 11px; color: var(--text-muted); margin-top: 4px;
      padding: 3px 0 0 28px; line-height: 1.4;
      overflow: hidden; text-overflow: ellipsis;
      display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical;
    }
    .ai-inline-note .mapped-label {
      font-family: var(--font-mono, monospace); font-size: 10px;
      color: var(--accent); margin-left: 4px;
    }
    .ai-inline-bug {
      font-size: 10px; color: #f85149; font-weight: 600; margin-left: 6px;
    }
    .ai-note {
      font-size: 11px; color: var(--text-muted); margin-top: 6px;
      padding: 4px 8px; background: var(--bg-tertiary); border-radius: 3px;
      line-height: 1.4;
    }
    .ai-note .mapped-label {
      font-family: var(--font-mono, monospace); font-size: 10px;
      color: var(--accent); margin-left: 4px;
    }
    .ai-bug {
      margin-top: 6px; padding: 6px 8px; border-radius: 3px;
      border: 1px solid rgba(248,81,73,0.3); background: rgba(248,81,73,0.05);
      font-size: 11px;
    }
    .ai-bug-title { font-weight: 600; color: #f85149; }
    .ai-bug-desc { color: var(--text-muted); margin-top: 2px; white-space: pre-wrap; }
    .ai-add-finding-btn {
      font-size: 10px; padding: 2px 8px; border-radius: 3px; margin-top: 4px;
      border: 1px solid #f85149; background: transparent;
      color: #f85149; cursor: pointer; font-family: var(--font-sans);
    }
    .ai-add-finding-btn:hover { background: rgba(248,81,73,0.1); }

    .ai-summary {
      display: flex; gap: 12px; align-items: center;
      padding: 6px 16px; font-size: 11px;
      border-bottom: 1px solid var(--border);
      background: var(--bg-secondary);
    }
    .ai-summary-stat { color: var(--text-muted); }
    .ai-summary-stat b { font-weight: 600; }
    .ai-summary-stat b.issues { color: #f85149; }
    .ai-summary-stat b.not-sure { color: #d29922; }
    .ai-summary-stat b.safe { color: var(--green); }
    .ai-summary-stat b.bugs { color: #f85149; }
  `;

  @property({ type: Object }) analysisMap: Map<string, AnalysisResult> = new Map();
  @property({ type: Array }) contracts: { name: string; id: number; functions: { id: number; name: string }[] }[] = [];

  @state() private expandedKey: string | null = null;
  @state() private activeCategory: FindingCategory | null = null;
  @state() private activeSeverity: FindingSeverity | null = null;
  @state() private escalationResults = new Map<string, EscalationResult>();
  @state() private escalatingKey: string | null = null;
  @state() private escalationProgress: string = '';
  @state() private editorConcern: DedupConcern | null = null;

  // AI review state
  @state() private aiReviewResults = loadConcernReviewResults();
  @state() private aiReviewing = false;
  @state() private aiReviewProgress = '';
  private aiReviewAbort: AbortController | null = null;

  private get allConcerns(): DedupConcern[] {
    const concerns: DedupConcern[] = [];
    const seen = new Map<string, DedupConcern>();

    for (const [contractName, analysis] of this.analysisMap.entries()) {
      for (const func of analysis.functions) {
        // Process SecurityFindings
        for (const finding of func.findings) {
          const key = this.findingKey(finding, func);
          const existing = seen.get(key);
          const loc: ConcernLocation = {
            contractName: func.contractName ?? contractName,
            functionName: func.functionName,
            functionId: func.functionId,
            opNode: finding.opNode,
          };

          if (existing) {
            existing.locations.push(loc);
            // Upgrade severity if higher
            if (SEVERITY_ORDER[finding.severity] < SEVERITY_ORDER[existing.severity]) {
              existing.severity = finding.severity;
            }
          } else {
            const concern: DedupConcern = {
              key,
              category: finding.category,
              severity: finding.severity,
              label: this.findingLabel(finding),
              codeFingerprint: this.findingFingerprint(finding),
              locations: [loc],
              check: finding.check,
              opText: (finding as any).opText,
              bound: finding.bound,
              callKind: finding.callKind,
              stateWritesAfter: finding.stateWritesAfter?.map(w => w.varName),
              stateReadsBefore: finding.stateReadsBefore?.map(r => r.varName),
              stateMutations: finding.stateMutations,
              visibility: finding.visibility,
            };
            seen.set(key, concern);
            concerns.push(concern);
          }
        }

        // Process ArithChecks from paths
        if (func.paths) {
          for (let pi = 0; pi < func.paths.length; pi++) {
            const path = func.paths[pi];
            if (!path.feasible) continue;
            for (const ac of (path.arithChecks ?? [])) {
              const cat = this.arithCategory(ac.check);
              const key = `arith:${ac.check}:${ac.opText ?? ac.bound}`;
              const existing = seen.get(key);
              const loc: ConcernLocation = {
                contractName: func.contractName ?? contractName,
                functionName: func.functionName,
                functionId: func.functionId,
                pathIndex: pi,
                opNode: ac.opNode,
              };

              if (existing) {
                // Deduplicate same function — only add if different function
                if (!existing.locations.some(l => l.functionId === loc.functionId && l.opNode === loc.opNode)) {
                  existing.locations.push(loc);
                }
              } else {
                const concern: DedupConcern = {
                  key,
                  category: cat,
                  severity: this.arithSeverity(ac.check) as FindingSeverity,
                  label: `${ac.check}: ${ac.opText ?? ac.bound}`,
                  codeFingerprint: ac.opText ?? ac.bound,
                  locations: [loc],
                  check: ac.check,
                  opText: ac.opText,
                  bound: ac.bound,
                };
                seen.set(key, concern);
                concerns.push(concern);
              }
            }
          }
        }
      }
    }

    // Sort: severity then category
    concerns.sort((a, b) => {
      const sd = (SEVERITY_ORDER[a.severity] ?? 9) - (SEVERITY_ORDER[b.severity] ?? 9);
      if (sd !== 0) return sd;
      return a.category.localeCompare(b.category);
    });

    // Only show escalatable (fuzzable) concerns
    return concerns.filter(c => this.isEscalatable(c));
  }

  private get filteredConcerns(): DedupConcern[] {
    let list = this.allConcerns;
    if (this.activeCategory) {
      list = list.filter(c => c.category === this.activeCategory);
    }
    if (this.activeSeverity) {
      list = list.filter(c => c.severity === this.activeSeverity);
    }
    return list;
  }

  private get categoryCounts(): Map<FindingCategory, number> {
    const counts = new Map<FindingCategory, number>();
    for (const c of this.allConcerns) {
      counts.set(c.category, (counts.get(c.category) ?? 0) + 1);
    }
    return counts;
  }

  private get severityCounts(): Map<FindingSeverity, number> {
    const counts = new Map<FindingSeverity, number>();
    for (const c of this.allConcerns) {
      counts.set(c.severity, (counts.get(c.severity) ?? 0) + 1);
    }
    return counts;
  }

  render() {
    const all = this.allConcerns;
    const filtered = this.filteredConcerns;
    const totalLocs = all.reduce((s, c) => s + c.locations.length, 0);

    if (this.editorConcern) {
      return this.renderEditor(this.editorConcern);
    }

    if (this.analysisMap.size === 0) {
      return html`<div class="empty">Analyze contracts first to see escalatable concerns</div>`;
    }
    if (all.length === 0) {
      return html`<div class="empty">No escalatable (fuzzable) concerns found</div>`;
    }

    return html`
      <div class="header">
        <h2>Escalation (Fuzz)</h2>
        <div class="summary-bar">
          <span class="stat"><b>${all.length}</b> unique</span>
          <span class="stat"><b>${totalLocs}</b> total locations</span>
          <span class="stat"><b>${this.analysisMap.size}</b> contracts analyzed</span>
          ${this.truncationConcerns.length > 0 ? html`
            <button class="escalate-all-btn"
              ?disabled=${this.escalatingKey !== null}
              @click=${this.onEscalateAll}>
              ${this.escalatingKey ? 'Escalating...' : `Escalate ${this.truncationConcerns.length} Truncation`}
            </button>
          ` : ''}
        </div>
      </div>

      <div class="filters">
        ${(['Critical', 'High', 'Medium', 'Low'] as FindingSeverity[]).map(s => {
          const count = this.severityCounts.get(s) ?? 0;
          if (count === 0) return '';
          return html`<button
            class="filter-btn ${this.activeSeverity === s ? 'active' : ''}"
            @click=${() => { this.activeSeverity = this.activeSeverity === s ? null : s; }}
          >${s} (${count})</button>`;
        })}
        <span style="width:1px;background:var(--border);margin:0 4px;"></span>
        ${(['reentrancy', 'access-control', 'arithmetic', 'precision', 'unchecked-return'] as FindingCategory[]).map(cat => {
          const count = this.categoryCounts.get(cat) ?? 0;
          if (count === 0) return '';
          return html`<button
            class="filter-btn ${this.activeCategory === cat ? 'active' : ''}"
            @click=${() => { this.activeCategory = this.activeCategory === cat ? null : cat; }}
          >${cat} (${count})</button>`;
        })}
      </div>

      <div class="list">
        ${filtered.map(c => this.renderConcern(c))}
      </div>
    `;
  }

  private renderConcern(c: DedupConcern) {
    const expanded = this.expandedKey === c.key;
    const aiResult = this.aiReviewResults.get(c.key);

    return html`
      <div class="concern ${expanded ? 'expanded' : ''}"
        @click=${() => { this.expandedKey = expanded ? null : c.key; }}>
        <div class="concern-header">
          <span class="severity-badge severity-${c.severity}">${c.severity}</span>
          <span class="category-badge">${CATEGORY_ICONS[c.category] ?? c.category}</span>
          <span class="concern-label">${c.label}</span>
          ${c.locations.length > 1 ? html`
            <span class="loc-count">${c.locations.length} locations</span>
          ` : ''}
          ${aiResult ? html`
            <span class="ai-verdict ${aiResult.status}">${aiResult.status}</span>
          ` : ''}
        </div>
        ${aiResult ? html`
          <div class="ai-inline-note">
            ${aiResult.note}
            ${aiResult.mappedLabel ? html`<span class="mapped-label">${aiResult.mappedLabel}</span>` : ''}
            ${aiResult.bug ? html`<span class="ai-inline-bug">${aiResult.bug.title}</span>` : ''}
          </div>
        ` : ''}
        ${expanded ? html`
          <div class="concern-detail">
            ${c.codeFingerprint ? html`
              <div class="fingerprint">${c.codeFingerprint}</div>
            ` : ''}
            ${this.renderExtraDetail(c)}
            ${aiResult?.bug ? this.renderAiResult(c, aiResult) : ''}
            <div class="locations">
              ${c.locations.map(loc => html`
                <div class="loc-item">
                  <span class="loc-link" @click=${(e: Event) => {
                    e.stopPropagation();
                    this.navigateToFunction(loc);
                  }}>${loc.contractName}.${loc.functionName}</span>
                  ${loc.pathIndex != null ? html`<span style="color:var(--text-muted);font-size:11px;">path #${loc.pathIndex}</span>` : ''}
                </div>
              `)}
            </div>
          </div>
        ` : ''}
      </div>
    `;
  }

  private renderAiResult(c: DedupConcern, r: ConcernReviewResult) {
    return html`
      <div class="ai-note">
        ${r.note}
        ${r.mappedLabel ? html`<span class="mapped-label">${r.mappedLabel}</span>` : ''}
      </div>
      ${r.bug ? html`
        <div class="ai-bug">
          <div class="ai-bug-title">${r.bug.title} [${r.bug.severity}]</div>
          <div class="ai-bug-desc">${r.bug.description}</div>
          <button class="ai-add-finding-btn" @click=${(e: Event) => {
            e.stopPropagation();
            this.addConcernFinding(c, r);
          }}>Add to Findings</button>
        </div>
      ` : ''}
    `;
  }

  private renderAiSummary() {
    let safe = 0, issues = 0, notSure = 0, bugs = 0;
    for (const r of this.aiReviewResults.values()) {
      if (r.status === 'safe') safe++;
      else if (r.status === 'issue') issues++;
      else notSure++;
      if (r.bug) bugs++;
    }
    return html`
      <div class="ai-summary">
        <span class="ai-summary-stat">AI reviewed: <b>${this.aiReviewResults.size}</b></span>
        <span class="ai-summary-stat"><b class="safe">${safe}</b> safe</span>
        <span class="ai-summary-stat"><b class="issues">${issues}</b> issues</span>
        <span class="ai-summary-stat"><b class="not-sure">${notSure}</b> not-sure</span>
        ${bugs > 0 ? html`<span class="ai-summary-stat"><b class="bugs">${bugs}</b> bugs found</span>` : ''}
      </div>
    `;
  }

  private renderExtraDetail(c: DedupConcern) {
    const escalatable = this.isEscalatable(c);
    const result = this.escalationResults.get(c.key);
    const isEscalating = this.escalatingKey === c.key;

    const escalationBlock = escalatable ? html`
      ${isEscalating ? html`
        <button class="escalate-btn running" disabled>
          ${this.escalationProgress || 'Escalating...'}
        </button>
      ` : result ? html`
        ${this.renderEscalationResult(result)}
        <button class="escalate-btn" style="margin-top:4px;" @click=${(e: Event) => this.openEditor(c, e)}>
          Edit Harness
        </button>
      ` : html`
        <button class="escalate-btn" @click=${(e: Event) => this.onEscalateConcern(c, e)}>
          Fuzz for worst-case loss
        </button>
        <button class="escalate-btn" style="margin-left:4px;" @click=${(e: Event) => this.openEditor(c, e)}>
          Edit & Fuzz
        </button>
      `}
    ` : '';

    if (c.category === 'reentrancy') {
      return html`
        ${c.callKind ? html`<div style="font-size:12px;color:var(--text-muted);margin-bottom:4px;">Call: <b>${c.callKind}</b></div>` : ''}
        ${c.stateWritesAfter?.length ? html`<div style="font-size:12px;color:#f85149;margin-bottom:4px;">Writes after call: ${c.stateWritesAfter.join(', ')}</div>` : ''}
        ${c.stateReadsBefore?.length ? html`<div style="font-size:12px;color:#d29922;margin-bottom:4px;">Stale reads: ${c.stateReadsBefore.join(', ')}</div>` : ''}
      `;
    }
    if (c.category === 'access-control') {
      return html`
        ${c.visibility ? html`<div style="font-size:12px;color:var(--text-muted);margin-bottom:4px;">Visibility: <b>${c.visibility}</b></div>` : ''}
        ${c.stateMutations?.length ? html`<div style="font-size:12px;color:#f85149;margin-bottom:4px;">Mutates: ${c.stateMutations.join(', ')}</div>` : ''}
      `;
    }

    return html`
      ${c.bound ? html`<div style="font-size:12px;color:var(--text-muted);margin-bottom:4px;">Bound: <code>${c.bound}</code></div>` : ''}
      ${escalationBlock}
    `;
  }

  @state() private showHarnessFor: string | null = null;

  private renderEscalationResult(result: EscalationResult) {
    if (result.error) {
      return html`
        <div class="escalation-result error">
          <div>Escalation failed: ${result.error}</div>
        </div>
        <span class="harness-toggle" @click=${(e: Event) => {
          e.stopPropagation();
          this.showHarnessFor = this.showHarnessFor === result.fnName ? null : result.fnName;
        }}>Show harness source</span>
        ${this.showHarnessFor === result.fnName ? html`
          <div class="harness-source">${result.harnessSource}</div>
        ` : ''}
      `;
    }

    return html`
      <div class="escalation-result ${result.hasLoss ? 'has-loss' : 'no-loss'}">
        ${result.hasLoss ? html`
          <div>Worst-case precision loss:</div>
          <div class="max-loss">${result.maxLoss}</div>
          <div style="font-size:11px;margin-top:2px;opacity:0.8;">${result.iterations.toLocaleString()} iterations</div>
        ` : html`
          <div>No precision loss detected (${result.iterations.toLocaleString()} iterations)</div>
        `}
      </div>
      <span class="harness-toggle" @click=${(e: Event) => {
        e.stopPropagation();
        this.showHarnessFor = this.showHarnessFor === result.fnName ? null : result.fnName;
      }}>Show harness source</span>
      ${this.showHarnessFor === result.fnName ? html`
        <div class="harness-source">${result.harnessSource}</div>
      ` : ''}
    `;
  }

  private get truncationConcerns(): DedupConcern[] {
    return this.allConcerns.filter(c =>
      c.category === 'precision' ||
      (c.category === 'arithmetic' && ['DowncastTruncation'].includes(c.check ?? ''))
    );
  }

  private isEscalatable(c: DedupConcern): boolean {
    const truncKinds = ['DivisionTruncation', 'DowncastTruncation', 'MulAfterDiv', 'RightShiftTruncation'];
    return truncKinds.includes(c.check ?? '');
  }

  private toHarnessInput(c: DedupConcern, index: number): HarnessInput {
    return {
      kind: c.check as TruncationKind,
      opText: c.opText ?? c.codeFingerprint,
      bound: c.bound,
      index,
    };
  }

  private async onEscalateConcern(c: DedupConcern, e: Event) {
    e.stopPropagation();
    if (this.escalatingKey) return;

    this.escalatingKey = c.key;
    this.escalationProgress = 'Starting...';

    const input = this.toHarnessInput(c, 0);
    const result = await escalateConcern(input, 50000, (msg) => {
      this.escalationProgress = msg;
    });

    const next = new Map(this.escalationResults);
    next.set(c.key, result);
    this.escalationResults = next;
    this.escalatingKey = null;
    this.escalationProgress = '';
  }

  private async onEscalateAll() {
    if (this.escalatingKey) return;

    const truncation = this.truncationConcerns.filter(c => this.isEscalatable(c));
    for (let i = 0; i < truncation.length; i++) {
      const c = truncation[i];
      if (this.escalationResults.has(c.key)) continue; // skip already done

      this.escalatingKey = c.key;
      this.expandedKey = c.key; // auto-expand to show progress
      this.escalationProgress = `[${i + 1}/${truncation.length}] Starting...`;

      const input = this.toHarnessInput(c, i);
      const result = await escalateConcern(input, 50000, (msg) => {
        this.escalationProgress = `[${i + 1}/${truncation.length}] ${msg}`;
      });

      const next = new Map(this.escalationResults);
      next.set(c.key, result);
      this.escalationResults = next;
    }

    this.escalatingKey = null;
    this.escalationProgress = '';
  }

  // ── Dedup helpers ──

  /** Key for SecurityFinding dedup: same category + same code pattern */
  private findingKey(f: SecurityFinding, func: FunctionAnalysis): string {
    switch (f.category) {
      case 'reentrancy': {
        // Same external call kind + same state vars affected = same concern
        const writes = (f.stateWritesAfter ?? []).map(w => w.varName).sort().join(',');
        const reads = (f.stateReadsBefore ?? []).map(r => r.varName).sort().join(',');
        return `reentrancy:${f.callKind}:w=${writes}:r=${reads}`;
      }
      case 'access-control': {
        const muts = (f.stateMutations ?? []).sort().join(',');
        return `acl:${f.visibility}:${muts}`;
      }
      default: {
        // Arithmetic/precision: same check type + same operation text
        return `arith:${f.check}:${f.bound ?? f.opNode}`;
      }
    }
  }

  private findingLabel(f: SecurityFinding): string {
    switch (f.category) {
      case 'reentrancy': {
        const vars = (f.stateWritesAfter ?? []).map(w => w.varName);
        const reads = (f.stateReadsBefore ?? []).map(r => r.varName);
        const parts = [];
        if (vars.length) parts.push(`writes ${vars.join(', ')} after ${f.callKind ?? 'external call'}`);
        if (reads.length) parts.push(`stale read of ${reads.join(', ')}`);
        return parts.join('; ') || `Reentrancy via ${f.callKind}`;
      }
      case 'access-control':
        return `${f.visibility} function mutates ${(f.stateMutations ?? []).join(', ')} without sender check`;
      default:
        return `${f.check}: ${f.bound ?? ''}`;
    }
  }

  private findingFingerprint(f: SecurityFinding): string {
    switch (f.category) {
      case 'reentrancy':
        return [
          f.callKind ? `// external ${f.callKind}` : '',
          ...(f.stateWritesAfter ?? []).map(w => `${w.varName} = ... // write after call`),
          ...(f.stateReadsBefore ?? []).map(r => `... ${r.varName} ... // stale read`),
        ].filter(Boolean).join('\n');
      case 'access-control':
        return (f.stateMutations ?? []).map(m => `${m} = ... // no msg.sender check`).join('\n');
      default:
        return f.bound ?? '';
    }
  }

  private arithCategory(check: string): FindingCategory {
    if (['DivisionTruncation', 'RightShiftTruncation', 'MulAfterDiv', 'DowncastTruncation'].includes(check)) {
      return 'precision';
    }
    if (check === 'UncheckedReturn') return 'unchecked-return';
    return 'arithmetic';
  }

  private arithSeverity(check: string): string {
    if (['Overflow', 'Underflow', 'DivByZero', 'ExpOverflow'].includes(check)) return 'High';
    return 'Medium';
  }

  private navigateToFunction(loc: ConcernLocation) {
    this.dispatchEvent(new CustomEvent('navigate-to-classes', {
      detail: { contractName: loc.contractName, functionName: loc.functionName },
      bubbles: true, composed: true,
    }));
  }

  // ─── AI Review ──────────────────────────────────────────────

  private async onAiReview() {
    if (this.aiReviewing) return;

    const all = this.allConcerns;
    // Convert DedupConcern to ConcernForReview (skip already reviewed)
    const toReview: ConcernForReview[] = all
      .filter(c => !this.aiReviewResults.has(c.key))
      .map(c => ({
        key: c.key,
        category: c.category,
        severity: c.severity,
        label: c.label,
        codeFingerprint: c.codeFingerprint,
        locations: c.locations.map(l => ({ contractName: l.contractName, functionName: l.functionName })),
        callKind: c.callKind,
        stateWritesAfter: c.stateWritesAfter,
        stateReadsBefore: c.stateReadsBefore,
        stateMutations: c.stateMutations,
        visibility: c.visibility,
        check: c.check,
        opText: c.opText,
        bound: c.bound,
      }));

    if (toReview.length === 0) return;

    this.aiReviewing = true;
    this.aiReviewAbort = new AbortController();

    try {
      await reviewAllConcerns(
        toReview,
        (progress: ConcernReviewProgress) => {
          this.aiReviewProgress = progress.current
            ? `AI Review: ${progress.current} (${progress.completed}/${progress.total})`
            : '';
        },
        (results: ConcernReviewResult[]) => {
          const next = new Map(this.aiReviewResults);
          const allKeys = new Set(this.allConcerns.map(c => c.key));
          for (const r of results) {
            next.set(r.concernKey, r);
            if (!allKeys.has(r.concernKey)) {
              console.warn('[ConcernReview] Key mismatch — AI returned:', JSON.stringify(r.concernKey), 'Available keys:', [...allKeys].slice(0, 5));
            }
          }
          this.aiReviewResults = next;
          saveConcernReviewResults(next);
        },
        this.aiReviewAbort.signal,
      );
    } finally {
      this.aiReviewing = false;
      this.aiReviewProgress = '';
    }
  }

  private openEditor(c: DedupConcern, e: Event) {
    e.stopPropagation();
    this.editorConcern = c;
  }

  private renderEditor(c: DedupConcern) {
    const harness = generateHarness(this.toHarnessInput(c, 0));
    return html`
      <fuzz-editor
        .initialSource=${harness.source}
        .concernLabel=${c.label}
        .concernCategory=${c.category}
        .concernSeverity=${c.severity}
        .concernCheck=${c.check || ''}
        .concernOpText=${c.opText || ''}
        .concernBound=${c.bound || ''}
        @close-editor=${() => { this.editorConcern = null; }}
      ></fuzz-editor>
    `;
  }

  private addConcernFinding(c: DedupConcern, r: ConcernReviewResult) {
    if (!r.bug) return;
    const finding = {
      id: `concern_${Date.now()}_${Math.random().toString(36).slice(2, 6)}`,
      title: r.bug.title,
      severity: r.bug.severity,
      description: r.bug.description,
      contractName: c.locations[0]?.contractName || '',
      functionName: c.locations[0]?.functionName || '',
      className: '',
      dismissed: false,
      kind: 'valid-bug' as const,
      userNote: `From automated concern: ${c.label}${r.mappedLabel ? ` (${r.mappedLabel})` : ''}`,
    };

    this.dispatchEvent(new CustomEvent('add-finding', {
      bubbles: true, composed: true,
      detail: finding,
    }));
  }
}
