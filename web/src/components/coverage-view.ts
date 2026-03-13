import { LitElement, html, css, nothing } from 'lit';
import { customElement, property, state } from 'lit/decorators.js';
import type { AnalysisResult, FunctionAnalysis, ContractInfo } from '../types';
import {
  buildContractCoverageClasses,
  type FunctionCoverage,
  type SemanticClass,
  type InlineAnnotation,
} from '../lib/coverage-classes';
import {
  type Annotation,
  type AnnotationStore,
  type ReviewStatus,
  type ConcernColor,
  emptyAnnotation,
  getActiveConcerns,
  getConcernColor,
  aggregateStatus,
  loadAnnotations,
  saveAnnotations,
  CONCERN_PALETTE,
  CONCERN_COLOR_KEYS,
} from '../lib/review-store';
import {
  type SimilarBugResult,
  hasSimilarBugsConfig,
  buildFunctionQuery,
  fetchSimilarBugs,
} from '../lib/similar-bugs';
import { generateFindingForFunction, type FindingReport } from '../lib/finding-from-bug';

@customElement('coverage-view')
export class CoverageView extends LitElement {
  static styles = css`
    :host { display: flex; height: 100%; overflow: hidden; }

    /* ── Sidebar ── */
    .sidebar {
      width: 260px; flex-shrink: 0; overflow-y: auto;
      border-right: 1px solid var(--border);
      background: var(--bg-secondary);
    }
    .sidebar-header {
      padding: 12px 14px; font-size: 12px; font-weight: 600;
      color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.5px;
      border-bottom: 1px solid var(--border);
    }
    .global-progress {
      padding: 10px 14px; border-bottom: 1px solid var(--border);
      background: var(--bg-primary);
    }
    .global-progress-text {
      font-size: 11px; color: var(--text-muted); margin-bottom: 6px;
      display: flex; align-items: center; gap: 6px;
    }
    .global-progress-text b { color: var(--text-secondary); }
    .global-progress-bar {
      height: 4px; background: var(--bg-tertiary);
      border-radius: 2px; overflow: hidden;
    }
    .global-progress-fill {
      height: 100%; border-radius: 2px; transition: width 0.3s;
    }
    .gp-green { background: var(--green); }
    .gp-mixed { background: linear-gradient(90deg, #f85149 0%, #d29922 50%, var(--green) 100%); }
    .reviewed-check {
      font-size: 11px; color: var(--green); font-weight: 600;
    }
    .contract-item {
      padding: 8px 14px; cursor: pointer;
      border-bottom: 1px solid var(--border);
      transition: background 0.1s;
    }
    .contract-item:hover { background: var(--bg-tertiary); }
    .contract-item.active { background: var(--bg-tertiary); border-left: 3px solid var(--accent); }
    .contract-name { font-size: 13px; font-weight: 600; color: var(--text-primary); }
    .contract-stats { font-size: 11px; color: var(--text-muted); margin-top: 2px; }
    .contract-progress-bar {
      height: 3px; background: var(--bg-tertiary);
      border-radius: 2px; overflow: hidden; margin-top: 4px;
    }
    .contract-progress-fill {
      height: 100%; border-radius: 2px; transition: width 0.3s;
    }
    .cp-green { background: var(--green); }
    .cp-red { background: #f85149; }
    .cp-amber { background: #d29922; }
    .contract-reviewed-badge {
      display: inline-flex; align-items: center; gap: 3px;
      font-size: 10px; font-weight: 600; padding: 1px 5px; border-radius: 3px;
      margin-left: 6px;
    }
    .crb-done { background: rgba(158,206,106,0.15); color: var(--green); }
    .crb-issues { background: rgba(248,81,73,0.15); color: #f85149; }
    .func-list { padding: 0; }
    .func-item {
      padding: 4px 14px 4px 24px; cursor: pointer;
      font-size: 12px; color: var(--text-muted);
      display: flex; align-items: center; gap: 6px;
      transition: background 0.1s;
    }
    .func-item:hover { background: var(--bg-tertiary); color: var(--text-secondary); }
    .func-item.active { color: var(--accent); }
    .dep-header {
      padding: 6px 14px 2px 18px; font-size: 10px; font-weight: 600;
      color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.5px;
      border-top: 1px solid var(--border); margin-top: 4px;
    }
    .dep-group-header {
      padding: 2px 14px 2px 22px; font-size: 11px; font-weight: 600;
      color: var(--text-secondary); font-style: italic;
    }
    .progress-bar {
      width: 40px; height: 3px; background: var(--bg-tertiary);
      border-radius: 2px; overflow: hidden; flex-shrink: 0;
    }
    .progress-fill { height: 100%; background: var(--green); border-radius: 2px; }

    /* ── Main panel ── */
    .main { flex: 1; overflow-y: auto; padding: 16px; display: flex; flex-direction: column; gap: 12px; }
    .main-header {
      display: flex; align-items: center; gap: 12px;
      padding-bottom: 12px; border-bottom: 1px solid var(--border);
    }
    .main-header h2 { font-size: 15px; font-weight: 600; color: var(--text-primary); margin: 0; }
    .main-stat { font-size: 12px; color: var(--text-muted); }
    .main-stat b { color: var(--text-secondary); }

    .gates {
      font-size: 12px; color: var(--text-muted);
      padding: 8px 12px; background: var(--bg-secondary);
      border-radius: 4px; border: 1px solid var(--border);
    }
    .gates-label { font-weight: 600; color: var(--text-secondary); margin-bottom: 4px; }
    .gate { font-family: var(--font-mono, monospace); font-size: 11px; padding: 1px 0; }

    .empty { color: var(--text-muted); font-size: 13px; text-align: center; padding: 48px 0; }

    /* ── Class card ── */
    .class-card {
      border: 1px solid var(--border); border-radius: 6px;
      background: var(--bg-primary);
      transition: border-color 0.15s;
    }
    .class-card:hover { border-color: var(--text-muted); }
    .class-card.status-safe { border-left: 3px solid var(--green); }
    .class-card.status-issue { border-left: 3px solid #f85149; }
    .class-card.status-not-sure { border-left: 3px solid #d29922; }

    .card-header {
      display: flex; align-items: center; gap: 8px;
      padding: 10px 14px;
    }
    .class-name {
      font-size: 13px; font-weight: 600; color: var(--text-primary);
      font-family: var(--font-mono, monospace);
    }
    .path-count {
      font-size: 11px; color: var(--text-muted);
      background: var(--bg-tertiary); padding: 1px 6px; border-radius: 8px;
    }
    .result-badge {
      font-size: 10px; font-weight: 600; padding: 2px 6px; border-radius: 3px;
    }
    .result-success { background: rgba(158,206,106,0.15); color: var(--green); }
    .result-failure { background: rgba(248,81,73,0.15); color: #f85149; }

    .concern-badge {
      font-size: 10px; padding: 2px 6px; border-radius: 3px;
      font-weight: 500;
    }
    .spacer { flex: 1; }
    .status-indicator {
      width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0;
    }
    .si-safe { background: var(--green); }
    .si-issue { background: #f85149; }
    .si-not-sure { background: #d29922; }

    /* ── Expanded card body ── */
    .card-body { padding: 0 14px 14px; }

    .conditions {
      font-size: 12px; color: var(--text-muted);
      font-family: var(--font-mono, monospace);
      padding: 6px 10px; background: var(--bg-secondary);
      border-radius: 4px; margin-bottom: 10px;
      line-height: 1.6; white-space: pre-wrap;
    }

    .code-block {
      font-family: var(--font-mono, monospace);
      font-size: 12px; line-height: 1.4;
      padding: 6px 12px;
      background: var(--bg-tertiary);
      border-radius: 4px;
      overflow-x: auto;
      color: var(--text-secondary);
      max-height: 400px;
      overflow-y: auto;
      margin-bottom: 10px;
    }
    .code-line { display: flex; min-height: 18px; }
    .code-text { flex: 1; white-space: pre; }
    .func-link {
      color: var(--accent); cursor: pointer;
      text-decoration: underline; text-decoration-style: dotted;
      text-underline-offset: 2px;
    }
    .func-link:hover { text-decoration-style: solid; }
    .code-annotation {
      flex-shrink: 0; margin-left: 12px;
      font-size: 10px; padding: 1px 6px; border-radius: 3px;
      white-space: nowrap; align-self: center;
    }
    .ann-high { background: rgba(248,81,73,0.15); color: #f85149; }
    .ann-medium { background: rgba(210,153,34,0.15); color: #d29922; }
    .ann-low { background: rgba(56,189,248,0.15); color: #38bdf8; }

    /* ── Concerns section ── */
    .concerns-section { margin-bottom: 10px; }
    .concern-row {
      display: flex; align-items: center; gap: 6px;
      padding: 4px 8px; border-radius: 3px; margin-bottom: 4px;
      font-size: 12px;
    }
    .concern-dot {
      width: 8px; height: 8px; border-radius: 50%;
      flex-shrink: 0; cursor: pointer;
    }
    .concern-label { font-weight: 500; }
    .concern-status-btns { display: flex; gap: 2px; margin-left: auto; }
    .concern-status-btn {
      width: 20px; height: 20px; border-radius: 3px;
      border: 1px solid var(--border); background: none;
      cursor: pointer; font-size: 10px; display: flex;
      align-items: center; justify-content: center;
      color: var(--text-muted); transition: all 0.1s;
    }
    .concern-status-btn:hover { border-color: var(--text-secondary); }
    .concern-status-btn.active-safe { background: var(--green); color: #fff; border-color: var(--green); }
    .concern-status-btn.active-issue { background: #f85149; color: #fff; border-color: #f85149; }
    .concern-status-btn.active-not-sure { background: #d29922; color: #fff; border-color: #d29922; }
    .concern-note {
      width: 100%; font-size: 11px; padding: 3px 6px; margin-top: 2px;
      background: var(--bg-secondary); border: 1px solid var(--border);
      border-radius: 3px; color: var(--text-secondary);
      font-family: var(--font-sans); outline: none;
    }
    .concern-note:focus { border-color: var(--accent); }
    .dismiss-btn {
      font-size: 10px; color: var(--text-muted); cursor: pointer;
      border: none; background: none; padding: 2px;
    }
    .dismiss-btn:hover { color: #f85149; }
    .add-concern-btn {
      font-size: 11px; color: var(--accent); cursor: pointer;
      border: none; background: none; padding: 4px 0;
      font-family: var(--font-sans);
    }
    .add-concern-btn:hover { text-decoration: underline; }

    /* ── Annotation controls ── */
    .annotation-row {
      display: flex; align-items: center; gap: 8px;
      padding-top: 10px; border-top: 1px solid var(--border);
    }
    .status-btns { display: flex; gap: 4px; }
    .status-btn {
      padding: 3px 10px; border-radius: 3px; font-size: 11px;
      border: 1px solid var(--border); background: none;
      cursor: pointer; color: var(--text-muted); font-family: var(--font-sans);
      transition: all 0.15s;
    }
    .status-btn:hover { border-color: var(--text-secondary); }
    .status-btn.active-safe { background: var(--green); color: #fff; border-color: var(--green); }
    .status-btn.active-issue { background: #f85149; color: #fff; border-color: #f85149; }
    .status-btn.active-not-sure { background: #d29922; color: #fff; border-color: #d29922; }

    .flags { display: flex; gap: 4px; }
    .flag-btn {
      padding: 3px 8px; border-radius: 3px; font-size: 10px;
      border: 1px solid var(--border); background: none;
      cursor: pointer; color: var(--text-muted); font-family: var(--font-mono, monospace);
      transition: all 0.15s;
    }
    .flag-btn:hover { border-color: var(--text-secondary); }
    .flag-btn.active { background: var(--accent); color: #fff; border-color: var(--accent); }

    .note-input {
      flex: 1; font-size: 12px; padding: 4px 8px;
      background: var(--bg-secondary); border: 1px solid var(--border);
      border-radius: 3px; color: var(--text-secondary);
      font-family: var(--font-sans); outline: none;
    }
    .note-input:focus { border-color: var(--accent); }
    .note-input::placeholder { color: var(--text-muted); }

    .func-section { margin-bottom: 24px; }

    /* ── Similar Bugs ── */
    .similar-btn {
      font-size: 11px; padding: 3px 10px; border-radius: 4px;
      border: 1px solid var(--border); background: transparent;
      color: var(--text-muted); cursor: pointer; font-family: var(--font-sans);
      transition: all 0.15s;
    }
    .similar-btn:hover { border-color: var(--accent); color: var(--accent); }
    .similar-btn.loading { color: var(--yellow); border-color: var(--yellow); pointer-events: none; }
    .similar-bugs-list {
      margin-top: 12px; border: 1px solid var(--border); border-radius: 6px; overflow: hidden;
    }
    .similar-bugs-header {
      display: flex; align-items: center; gap: 8px;
      padding: 8px 12px; background: var(--bg-secondary);
      font-size: 12px; font-weight: 600; color: var(--text-primary);
    }
    .similar-bugs-header .count { font-weight: 400; color: var(--text-muted); font-size: 11px; }
    .similar-bugs-header .spacer { flex: 1; }
    .similar-bugs-close {
      font-size: 10px; padding: 2px 6px; border-radius: 3px;
      border: 1px solid var(--border); background: transparent;
      color: var(--text-muted); cursor: pointer; font-family: var(--font-sans);
    }
    .similar-bugs-close:hover { border-color: #f85149; color: #f85149; }
    .bug-card {
      border-top: 1px solid var(--border); padding: 8px 12px;
      font-size: 12px;
    }
    .bug-card-header {
      display: flex; align-items: center; gap: 8px; cursor: pointer;
    }
    .bug-card-header:hover { color: var(--text-primary); }
    .bug-sev {
      font-size: 9px; padding: 1px 5px; border-radius: 3px; font-weight: 700;
      text-transform: uppercase;
    }
    .bug-sev-critical { background: rgba(248,81,73,0.2); color: #f85149; }
    .bug-sev-high { background: rgba(248,81,73,0.15); color: #f85149; }
    .bug-sev-medium { background: rgba(210,153,34,0.15); color: #d29922; }
    .bug-sev-low { background: rgba(158,206,106,0.15); color: #9ece6a; }
    .bug-title { flex: 1; color: var(--text-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .bug-score { font-size: 10px; color: #e0af68; font-weight: 600; }
    .bug-expand { font-size: 10px; color: var(--text-muted); width: 12px; }
    .bug-detail {
      padding: 8px 0 4px 20px; font-size: 11px; line-height: 1.5;
      color: var(--text-muted);
    }
    .bug-meta { font-size: 10px; color: var(--text-muted); margin-bottom: 6px; }
    .bug-desc { white-space: pre-wrap; word-break: break-word; }
    .bug-actions { display: flex; gap: 6px; margin-top: 8px; }
    .validate-btn {
      font-size: 10px; padding: 2px 8px; border-radius: 3px;
      border: 1px solid var(--accent); background: transparent;
      color: var(--accent); cursor: pointer; font-family: var(--font-sans);
    }
    .validate-btn:hover { background: rgba(122,162,247,0.1); }
    .validate-btn.loading { color: var(--yellow); border-color: var(--yellow); pointer-events: none; }

    .finding-result {
      margin-top: 8px; padding: 8px; border-radius: 4px;
      border: 1px solid var(--border); background: var(--bg-secondary);
      font-size: 11px; line-height: 1.5;
    }
    .finding-applicable { border-color: rgba(248,81,73,0.4); }
    .finding-not-applicable { border-color: rgba(158,206,106,0.3); }
    .finding-badge {
      font-size: 9px; padding: 1px 5px; border-radius: 3px; font-weight: 700;
      text-transform: uppercase; margin-right: 6px;
    }
    .finding-badge.applicable { background: rgba(248,81,73,0.2); color: #f85149; }
    .finding-badge.not-applicable { background: rgba(158,206,106,0.15); color: #9ece6a; }
    .finding-title { font-weight: 600; color: var(--text-primary); }
    .finding-summary { margin-top: 4px; color: var(--text-secondary); }
    .finding-analysis { margin-top: 4px; color: var(--text-muted); white-space: pre-wrap; word-break: break-word; }
    .add-finding-btn {
      font-size: 10px; padding: 2px 8px; border-radius: 3px; margin-top: 6px;
      border: 1px solid #f85149; background: transparent;
      color: #f85149; cursor: pointer; font-family: var(--font-sans);
    }
    .add-finding-btn:hover { background: rgba(248,81,73,0.1); }
  `;

  @property({ type: Array }) contracts: ContractInfo[] = [];
  @property({ type: Object }) analysisMap: Map<string, AnalysisResult> = new Map();
  @property({ type: String }) navigateToContract: string | null = null;
  @property({ type: String }) navigateToFunction: string | null = null;
  @property({ type: Number }) navigateSeq = 0;

  @state() private annotations: AnnotationStore = {};
  @state() private coverageMap = new Map<string, FunctionCoverage[]>();
  @state() private selectedContract: string | null = null;
  @state() private selectedFunction: string | null = null;
  // All classes are always expanded — no toggle state needed
  @state() private addingConcernFor: string | null = null;
  @state() private newConcernText = '';
  @state() private loading = false;
  @state() private loadingMsg = '';

  // Similar bugs state
  /** funcKey → results */
  @state() private similarBugsMap = new Map<string, SimilarBugResult[]>();
  @state() private similarBugsLoading = new Set<string>();
  @state() private expandedBugs = new Set<string>(); // "funcKey:bugId"
  /** "funcKey:bugId" → FindingReport */
  @state() private findingReports = new Map<string, FindingReport>();
  @state() private validatingBugs = new Set<string>(); // "funcKey:bugId"

  private saveTimer: ReturnType<typeof setTimeout> | null = null;
  private loadedContracts = new Set<string>();

  connectedCallback() {
    super.connectedCallback();
    this.annotations = loadAnnotations();
    // Listen for annotation updates from auto-review
    this._annotationHandler = () => {
      if (!this._selfUpdate) this.annotations = loadAnnotations();
    };
    window.addEventListener('annotations-updated', this._annotationHandler);
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    if (this._annotationHandler) window.removeEventListener('annotations-updated', this._annotationHandler);
  }
  private _annotationHandler: (() => void) | null = null;
  private _selfUpdate = false;

  /** Refresh annotations from localStorage (called externally or via event) */
  refreshAnnotations() {
    this.annotations = loadAnnotations();
  }

  /** Check if a contract should be excluded from coverage classes */
  private isExcludedContract(name: string): boolean {
    const c = this.contracts.find(ct => ct.name === name);
    if (!c) return false;
    const kind = c.kind.toLowerCase();
    return kind === 'interface' || c.isAbstract;
  }

  updated(changed: Map<string, unknown>) {
    if (changed.has('analysisMap') || changed.has('contracts')) {
      // Remove contracts no longer in analysisMap (e.g., marked as discard in scope)
      const currentNames = new Set(this.analysisMap.keys());
      const toRemove = [...this.coverageMap.keys()].filter(name => !currentNames.has(name));
      if (toRemove.length > 0) {
        const next = new Map(this.coverageMap);
        for (const name of toRemove) {
          next.delete(name);
          this.loadedContracts.delete(name);
        }
        this.coverageMap = next;
        if (this.selectedContract && !next.has(this.selectedContract)) {
          this.selectedContract = next.size > 0 ? [...next.keys()][0] : null;
        }
        this.dispatchEvent(new CustomEvent('coverage-map-changed', {
          bubbles: true, composed: true,
          detail: { coverageMap: this.coverageMap },
        }));
      }

      for (const [name, analysis] of this.analysisMap) {
        if (!this.loadedContracts.has(name) && !this.isExcludedContract(name)) {
          this.loadedContracts.add(name);
          this.loadContract(name, analysis.functions);
        }
      }
      if (!this.selectedContract && this.coverageMap.size > 0) {
        this.selectedContract = [...this.coverageMap.keys()][0];
      }
    }
    // Handle external navigation requests
    if (changed.has('navigateSeq') && this.navigateToContract) {
      const target = this.navigateToContract;
      const func = this.navigateToFunction;
      if (this.coverageMap.has(target)) {
        // Direct match — contract exists in coverage map
        this.selectedContract = target;
        this.selectedFunction = func;
      } else {
        // Contract not in coverage map (abstract/library) — find concrete contracts that have it as a dep
        const resolved = this.resolveDepContract(target, func);
        if (resolved) {
          this.selectedContract = resolved.contract;
          this.selectedFunction = resolved.func;
        }
      }
    }
  }

  /**
   * Resolve a dependency contract+function to the concrete contract that contains it.
   * Returns the first concrete contract that has a dep function matching the target.
   */
  private resolveDepContract(depContract: string, funcName: string | null): { contract: string; func: string } | null {
    for (const [mapKey, coverages] of this.coverageMap) {
      for (const fc of coverages) {
        if (fc.contractName === depContract && fc.contractName !== mapKey) {
          if (!funcName || fc.functionName === funcName) {
            return {
              contract: mapKey,
              func: `${fc.contractName}.${fc.functionName}`,
            };
          }
        }
      }
    }
    return null;
  }

  /**
   * Find all concrete contracts that have a given abstract/library contract as a dependency.
   * Returns array of { concreteContract, funcSelectName } entries.
   */
  resolveAllDepUsages(depContract: string, funcName?: string): { contract: string; func: string }[] {
    const results: { contract: string; func: string }[] = [];
    const seen = new Set<string>();
    for (const [mapKey, coverages] of this.coverageMap) {
      for (const fc of coverages) {
        if (fc.contractName === depContract && fc.contractName !== mapKey) {
          if (!funcName || fc.functionName === funcName) {
            const key = `${mapKey}:${fc.functionName}`;
            if (!seen.has(key)) {
              seen.add(key);
              results.push({
                contract: mapKey,
                func: `${fc.contractName}.${fc.functionName}`,
              });
            }
          }
        }
      }
    }
    return results;
  }

  /** Get the display name for a function — qualified if from a different contract */
  private funcDisplayName(fc: FunctionCoverage, parentContract: string): string {
    if (fc.contractName && fc.contractName !== parentContract) {
      return `${fc.contractName}.${fc.functionName}`;
    }
    return fc.functionName;
  }

  /** Get the selectable name — use qualified name for deps so navigation works */
  private funcSelectName(fc: FunctionCoverage, parentContract: string): string {
    if (fc.contractName && fc.contractName !== parentContract) {
      return `${fc.contractName}.${fc.functionName}`;
    }
    return fc.functionName;
  }

  private renderFuncList(contractKey: string, funcs: FunctionCoverage[]) {
    // Split into own functions and dependencies (from parent/library contracts)
    const own: FunctionCoverage[] = [];
    const deps: FunctionCoverage[] = [];
    for (const f of funcs) {
      if (f.contractName && f.contractName !== contractKey) {
        deps.push(f);
      } else {
        own.push(f);
      }
    }

    // Group deps by their original contract
    const depGroups = new Map<string, FunctionCoverage[]>();
    for (const f of deps) {
      const key = f.contractName || 'Unknown';
      if (!depGroups.has(key)) depGroups.set(key, []);
      depGroups.get(key)!.push(f);
    }

    return html`
      ${own.map(f => this.renderFuncItem(contractKey, f))}
      ${depGroups.size > 0 ? html`
        <div class="dep-header">Dependencies</div>
        ${[...depGroups.entries()].map(([depContract, depFuncs]) => html`
          <div class="dep-group-header">${depContract}</div>
          ${depFuncs.map(f => this.renderFuncItem(contractKey, f))}
        `)}
      ` : nothing}
    `;
  }

  private renderFuncItem(contractKey: string, f: FunctionCoverage) {
    const selectName = this.funcSelectName(f, contractKey);
    const displayName = this.funcDisplayName(f, contractKey);
    const fActive = this.selectedFunction === selectName;
    const fReviewed = this.countFuncReviewed(contractKey, f);
    const total = f.semanticClasses.length;
    const pct = total > 0 ? (fReviewed / total) * 100 : 0;
    const allDone = total > 0 && fReviewed === total;
    return html`
      <div class="func-item ${fActive ? 'active' : ''}"
        @click=${(e: Event) => { e.stopPropagation(); this.selectCoverage(contractKey, fActive ? null : selectName); }}>
        <span>${displayName}</span>
        <span style="color:${allDone ? 'var(--green)' : 'var(--text-muted)'};font-size:10px;">${fReviewed}/${total}</span>
        <div class="progress-bar"><div class="progress-fill" style="width:${pct}%;${allDone ? 'background:var(--green)' : ''}"></div></div>
      </div>
    `;
  }

  private selectCoverage(contract: string, func: string | null) {
    this.selectedContract = contract;
    this.selectedFunction = func;
    this.dispatchEvent(new CustomEvent('coverage-navigate', {
      bubbles: true, composed: true,
      detail: { contract, func },
    }));
  }

  private async loadContract(name: string, functions: import('../types').FunctionAnalysis[]) {
    this.loading = true;
    this.loadingMsg = `Building classes for ${name}...`;
    try {
      const coverages = await buildContractCoverageClasses(name, functions, msg => {
        this.loadingMsg = `${name}: ${msg}`;
      });
      if (coverages.length > 0) {
        const next = new Map(this.coverageMap);
        next.set(name, coverages);
        this.coverageMap = next;
        if (!this.selectedContract) this.selectedContract = name;
        this.dispatchEvent(new CustomEvent('coverage-map-changed', {
          bubbles: true, composed: true,
          detail: { coverageMap: this.coverageMap },
        }));
      }
    } catch (err) {
      console.error(`Failed to build coverage for ${name}:`, err);
    } finally {
      this.loading = false;
      this.loadingMsg = '';
    }
  }

  // ─── Render ──────────────────────────────────────────────────

  render() {
    if (this.coverageMap.size === 0 && !this.loading) {
      return html`<div class="empty" style="width:100%;padding-top:120px;">Analyze contracts first to see coverage classes</div>`;
    }
    if (this.coverageMap.size === 0 && this.loading) {
      return html`<div class="empty" style="width:100%;padding-top:120px;">${this.loadingMsg || 'Loading...'}</div>`;
    }

    return html`
      ${this.renderSidebar()}
      <div class="main">
        ${this.renderMainPanel()}
      </div>
    `;
  }

  private getContractStatus(name: string, funcs: FunctionCoverage[]): { total: number; reviewed: number; issues: number; safe: number } {
    let total = 0, reviewed = 0, issues = 0, safe = 0;
    for (const f of funcs) {
      for (const sc of f.semanticClasses) {
        total++;
        const key = `${f.contractName}.${f.functionName}.${sc.name}`;
        const ann = this.annotations[key];
        const activeConcerns = getActiveConcerns(sc.concerns, ann);
        const status = aggregateStatus(ann, activeConcerns);
        if (status) {
          reviewed++;
          if (status === 'issue') issues++;
          else if (status === 'safe') safe++;
        }
      }
    }
    return { total, reviewed, issues, safe };
  }

  private renderSidebar() {
    // Global progress
    let globalTotal = 0, globalReviewed = 0, globalIssues = 0;
    for (const [name, funcs] of this.coverageMap) {
      const s = this.getContractStatus(name, funcs);
      globalTotal += s.total;
      globalReviewed += s.reviewed;
      globalIssues += s.issues;
    }
    const globalPct = globalTotal > 0 ? (globalReviewed / globalTotal) * 100 : 0;
    const globalDone = globalTotal > 0 && globalReviewed === globalTotal;
    const globalBarClass = globalIssues > 0 ? 'gp-mixed' : 'gp-green';

    return html`
      <div class="sidebar">
        <div class="sidebar-header">Contracts</div>
        ${globalTotal > 0 ? html`
          <div class="global-progress">
            <div class="global-progress-text">
              ${globalDone
                ? html`<span class="reviewed-check">\u2713 All reviewed</span>`
                : html`<b>${globalReviewed}</b>/<b>${globalTotal}</b> classes reviewed`}
              ${globalIssues > 0 ? html`<span style="color:#f85149;font-size:10px;">${globalIssues} issues</span>` : nothing}
            </div>
            <div class="global-progress-bar">
              <div class="global-progress-fill ${globalBarClass}" style="width:${globalPct}%"></div>
            </div>
          </div>
        ` : nothing}
        ${[...this.coverageMap.entries()].map(([name, funcs]) => {
          const isActive = this.selectedContract === name;
          const s = this.getContractStatus(name, funcs);
          const pct = s.total > 0 ? (s.reviewed / s.total) * 100 : 0;
          const allDone = s.total > 0 && s.reviewed === s.total;
          const barClass = s.issues > 0 ? 'cp-red' : s.reviewed > 0 ? 'cp-green' : 'cp-amber';

          return html`
            <div class="contract-item ${isActive ? 'active' : ''}"
              @click=${() => { this.selectCoverage(name, null); }}>
              <div class="contract-name">
                ${name}
                ${allDone ? html`<span class="contract-reviewed-badge ${s.issues > 0 ? 'crb-issues' : 'crb-done'}">${s.issues > 0 ? `${s.issues} issues` : '\u2713 done'}</span>` : nothing}
              </div>
              <div class="contract-stats">
                ${funcs.length} functions, ${s.total} classes
                — <b style="color:${s.issues > 0 ? '#f85149' : 'var(--green)'}">${s.reviewed}/${s.total}</b> reviewed
              </div>
              ${s.total > 0 ? html`
                <div class="contract-progress-bar">
                  <div class="contract-progress-fill ${barClass}" style="width:${pct}%"></div>
                </div>
              ` : nothing}
            </div>
            ${isActive ? html`
              <div class="func-list">
                ${this.renderFuncList(name, funcs)}
              </div>
            ` : nothing}
          `;
        })}
      </div>
    `;
  }

  private renderMainPanel() {
    if (!this.selectedContract) {
      return html`<div class="empty">Select a contract</div>`;
    }

    const funcs = this.coverageMap.get(this.selectedContract);
    if (!funcs || funcs.length === 0) {
      return html`<div class="empty">No coverage classes for ${this.selectedContract}</div>`;
    }

    const filtered = this.selectedFunction
      ? funcs.filter(f =>
          f.functionName === this.selectedFunction ||
          `${f.contractName}.${f.functionName}` === this.selectedFunction)
      : funcs;

    return html`
      ${filtered.map(f => this.renderFunction(f))}
    `;
  }

  private renderFunction(func: FunctionCoverage) {
    const funcKey = `${func.contractName}.${func.functionName}`;
    const hasBugsConfig = hasSimilarBugsConfig();
    const isLoadingBugs = this.similarBugsLoading.has(funcKey);
    const bugs = this.similarBugsMap.get(funcKey);

    return html`
      <div class="func-section">
        <div class="main-header">
          <h2>${func.contractName}.${func.functionName}</h2>
          <span class="main-stat"><b>${func.totalPaths}</b> paths</span>
          <span class="main-stat"><b>${func.uniqueClasses}</b> classes</span>
          ${hasBugsConfig ? html`
            <button class="similar-btn ${isLoadingBugs ? 'loading' : ''}"
              @click=${() => this.fetchBugsForFunction(func)}>
              ${isLoadingBugs ? 'Searching...' : bugs ? `Similar Bugs (${bugs.length})` : 'Similar Bugs'}
            </button>
          ` : nothing}
        </div>
        ${bugs && bugs.length > 0 ? this.renderSimilarBugsList(funcKey, func, bugs) : nothing}
        ${func.gates.length > 0 ? html`
          <div class="gates">
            <div class="gates-label">Gates (preconditions)</div>
            ${func.gates.map(g => html`<div class="gate">${g}</div>`)}
          </div>
        ` : nothing}
        ${func.semanticClasses.map(sc => this.renderClassCard(func, sc))}
      </div>
    `;
  }

  private renderClassCard(func: FunctionCoverage, sc: SemanticClass) {
    const key = `${func.contractName}.${func.functionName}.${sc.name}`;
    const ann = this.annotations[key];
    const activeConcerns = getActiveConcerns(sc.concerns, ann);
    const status = aggregateStatus(ann, activeConcerns);

    return html`
      <div class="class-card ${status ? `status-${status}` : ''}">
        <div class="card-header">
          <span class="class-name">${sc.name}</span>
          <span class="path-count">${sc.pathCount} ${sc.pathCount === 1 ? 'path' : 'paths'}</span>
          <span class="result-badge ${sc.result === 'success' ? 'result-success' : 'result-failure'}">
            ${sc.result}
          </span>
          ${activeConcerns.map(c => {
            const color = getConcernColor(c, ann, !!(ann?.addedConcerns?.includes(c)));
            const p = CONCERN_PALETTE[color];
            return html`<span class="concern-badge" style="background:${p.bg};color:${p.text};border:1px solid ${p.border}">${c}</span>`;
          })}
          <span class="spacer"></span>
          ${status ? html`<span class="status-indicator si-${status}"></span>` : nothing}
        </div>
        ${this.renderCardBody(func, sc, key, ann, activeConcerns)}
      </div>
    `;
  }

  private renderCardBody(
    func: FunctionCoverage,
    sc: SemanticClass,
    key: string,
    ann: Annotation | undefined,
    activeConcerns: string[],
  ) {
    const addedSet = new Set(ann?.addedConcerns || []);

    return html`
      <div class="card-body">
        ${sc.conditions ? html`<div class="conditions">${sc.conditions}</div>` : nothing}
        ${this.renderAnnotatedCode(sc, func.functionRefs)}

        <!-- Concerns -->
        <div class="concerns-section">
          ${activeConcerns.map(c => this.renderConcernRow(key, c, ann, addedSet.has(c)))}
          ${this.addingConcernFor === key ? html`
            <div style="display:flex;gap:4px;align-items:center;margin-top:4px;">
              <input class="note-input" style="flex:1;font-size:11px;"
                placeholder="Concern label..."
                .value=${this.newConcernText}
                @input=${(e: Event) => this.newConcernText = (e.target as HTMLInputElement).value}
                @keydown=${(e: KeyboardEvent) => {
                  if (e.key === 'Enter' && this.newConcernText.trim()) {
                    this.addConcern(key, this.newConcernText.trim());
                  } else if (e.key === 'Escape') {
                    this.addingConcernFor = null;
                  }
                }}
              />
              <button class="status-btn" @click=${() => {
                if (this.newConcernText.trim()) this.addConcern(key, this.newConcernText.trim());
              }}>Add</button>
            </div>
          ` : html`
            <button class="add-concern-btn" @click=${(e: Event) => {
              e.stopPropagation();
              this.addingConcernFor = key;
              this.newConcernText = '';
            }}>+ Add concern</button>
          `}
        </div>

        <!-- Annotation controls -->
        ${this.renderAnnotationControls(key, ann)}
      </div>
    `;
  }

  /**
   * Build map of function name → {contract (coverageMap key), func (selectName)} from coverage map.
   * Only linkable if the function has been analyzed and has coverage classes.
   */
  private get knownFunctions(): Map<string, { contract: string; func: string }> {
    const map = new Map<string, { contract: string; func: string }>();
    for (const [mapKey, coverages] of this.coverageMap) {
      for (const fc of coverages) {
        // Use qualified name for deps, bare name for own
        const selectName = fc.contractName && fc.contractName !== mapKey
          ? `${fc.contractName}.${fc.functionName}`
          : fc.functionName;
        // Map by bare name — if multiple contracts have same func, last one wins
        // (same behavior as cc-web)
        map.set(fc.functionName, { contract: mapKey, func: selectName });
      }
    }
    return map;
  }

  /** Linkify known function references in a code line */
  private linkifyLine(line: string, refs: import('../api').FunctionRef[]) {
    if (!refs || refs.length === 0) return line;
    const known = this.knownFunctions;

    // Sort refs by name length desc so longer names match first
    const sorted = [...refs].sort((a, b) => b.name.length - a.name.length);

    // Find all matches with positions, only for functions that have coverage
    const matches: { start: number; end: number; name: string; target: { contract: string; func: string } }[] = [];
    for (const ref of sorted) {
      const target = known.get(ref.name);
      if (!target) continue; // not analyzed — don't link
      const pattern = new RegExp(`\\b${ref.name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\s*\\(`, 'g');
      let m: RegExpExecArray | null;
      while ((m = pattern.exec(line)) !== null) {
        const overlap = matches.some(x => m!.index < x.end && m!.index + ref.name.length > x.start);
        if (!overlap) {
          matches.push({ start: m.index, end: m.index + ref.name.length, name: ref.name, target });
        }
      }
    }

    if (matches.length === 0) return line;

    matches.sort((a, b) => a.start - b.start);
    const parts: (string | ReturnType<typeof html>)[] = [];
    let pos = 0;
    for (const m of matches) {
      if (m.start > pos) parts.push(line.slice(pos, m.start));
      parts.push(html`<a class="func-link" @click=${(e: Event) => {
        e.preventDefault();
        this.selectCoverage(m.target.contract, m.target.func);
      }}>${m.name}</a>`);
      pos = m.end;
    }
    if (pos < line.length) parts.push(line.slice(pos));
    return parts;
  }

  private renderAnnotatedCode(sc: SemanticClass, refs?: import('../api').FunctionRef[]) {
    if (!sc.code) return html`<div class="code-block">(no code)</div>`;

    const lines = sc.code.split('\n');
    // Build line → annotations lookup
    const lineAnns = new Map<number, InlineAnnotation[]>();
    for (const a of sc.inlineAnnotations) {
      if (!lineAnns.has(a.line)) lineAnns.set(a.line, []);
      lineAnns.get(a.line)!.push(a);
    }

    return html`
      <div class="code-block">
        ${lines.map((line, i) => {
          if (line.trim() === '') return nothing;
          const anns = lineAnns.get(i + 1); // 1-based
          const content = this.linkifyLine(line, refs ?? []);
          return html`
            <div class="code-line">
              <span class="code-text">${content}</span>
              ${anns ? anns.map(a => html`
                <span class="code-annotation ann-${a.severity}">${a.check}${a.opText ? `: ${a.opText}` : ''}</span>
              `) : nothing}
            </div>
          `;
        })}
      </div>
    `;
  }

  private renderConcernRow(key: string, label: string, ann: Annotation | undefined, isCustom: boolean) {
    const ca = ann?.concernAnnotations?.[label];
    const color = getConcernColor(label, ann, isCustom);
    const p = CONCERN_PALETTE[color];

    return html`
      <div class="concern-row" style="background:${p.bg}">
        <span class="concern-dot" style="background:${p.text}"></span>
        <span class="concern-label" style="color:${p.text}">${label}</span>
        <div class="concern-status-btns">
          ${this.renderConcernStatusBtn(key, label, ca?.status, 'safe', '\u2713')}
          ${this.renderConcernStatusBtn(key, label, ca?.status, 'issue', '!')}
          ${this.renderConcernStatusBtn(key, label, ca?.status, 'not-sure', '?')}
        </div>
        <button class="dismiss-btn" @click=${(e: Event) => { e.stopPropagation(); this.dismissConcern(key, label, isCustom); }}>\u2715</button>
      </div>
      <input class="concern-note" placeholder="Add note on this concern..."
        .value=${ca?.note ?? ''}
        @input=${(e: Event) => this.updateConcernNote(key, label, (e.target as HTMLInputElement).value)}
        @click=${(e: Event) => e.stopPropagation()}
      />
    `;
  }

  private renderConcernStatusBtn(key: string, label: string, current: ReviewStatus | undefined, target: ReviewStatus, icon: string) {
    const isActive = current === target;
    return html`
      <button class="concern-status-btn ${isActive ? `active-${target}` : ''}"
        @click=${(e: Event) => { e.stopPropagation(); this.setConcernStatus(key, label, isActive ? null : target); }}>
        ${icon}
      </button>
    `;
  }

  private renderAnnotationControls(key: string, ann: Annotation | undefined) {
    const a = ann ?? emptyAnnotation();

    return html`
      <div class="annotation-row">
        <div class="status-btns">
          ${this.renderStatusBtn(key, a.status, 'safe', '\u2713 Safe')}
          ${this.renderStatusBtn(key, a.status, 'issue', '! Issue')}
          ${this.renderStatusBtn(key, a.status, 'not-sure', '? Unsure')}
        </div>
        <div class="flags">
          ${this.renderFlagBtn(key, a, 'fv', 'FV')}
          ${this.renderFlagBtn(key, a, 'fuzz', 'Fuzz')}
          ${this.renderFlagBtn(key, a, 'ut', 'UT')}
        </div>
        <input class="note-input" placeholder="Class note..."
          .value=${a.note}
          @input=${(e: Event) => this.updateNote(key, (e.target as HTMLInputElement).value)}
          @click=${(e: Event) => e.stopPropagation()}
        />
      </div>
    `;
  }

  private renderStatusBtn(key: string, current: ReviewStatus, target: ReviewStatus, label: string) {
    const isActive = current === target;
    return html`
      <button class="status-btn ${isActive ? `active-${target}` : ''}"
        @click=${(e: Event) => { e.stopPropagation(); this.setClassStatus(key, isActive ? null : target); }}>
        ${label}
      </button>
    `;
  }

  private renderFlagBtn(key: string, a: Annotation, flag: 'fv' | 'fuzz' | 'ut', label: string) {
    return html`
      <button class="flag-btn ${a.flags[flag] ? 'active' : ''}"
        @click=${(e: Event) => { e.stopPropagation(); this.toggleFlag(key, flag); }}>
        ${label}
      </button>
    `;
  }

  // ─── State mutations ────────────────────────────────────────

  private mutateAnnotation(key: string, updater: (a: Annotation) => void) {
    const a = this.annotations[key] ? { ...this.annotations[key] } : emptyAnnotation();
    updater(a);
    this.annotations = { ...this.annotations, [key]: a };
    this.debounceSave();
  }

  private setClassStatus(key: string, status: ReviewStatus) {
    this.mutateAnnotation(key, a => { a.status = status; a.statusOverride = true; });
  }

  private toggleFlag(key: string, flag: 'fv' | 'fuzz' | 'ut') {
    this.mutateAnnotation(key, a => { a.flags = { ...a.flags, [flag]: !a.flags[flag] }; });
  }

  private updateNote(key: string, note: string) {
    this.mutateAnnotation(key, a => { a.note = note; });
  }

  private setConcernStatus(key: string, label: string, status: ReviewStatus) {
    this.mutateAnnotation(key, a => {
      a.concernAnnotations = { ...a.concernAnnotations };
      const existing = a.concernAnnotations[label] ?? { status: null, note: '' };
      a.concernAnnotations[label] = { ...existing, status };
    });
  }

  private updateConcernNote(key: string, label: string, note: string) {
    this.mutateAnnotation(key, a => {
      a.concernAnnotations = { ...a.concernAnnotations };
      const existing = a.concernAnnotations[label] ?? { status: null, note: '' };
      a.concernAnnotations[label] = { ...existing, note };
    });
  }

  private dismissConcern(key: string, label: string, isCustom: boolean) {
    this.mutateAnnotation(key, a => {
      if (isCustom) {
        a.addedConcerns = (a.addedConcerns ?? []).filter(c => c !== label);
      } else {
        a.dismissedConcerns = [...(a.dismissedConcerns ?? []), label];
      }
    });
  }

  private addConcern(key: string, label: string) {
    this.mutateAnnotation(key, a => {
      a.addedConcerns = [...(a.addedConcerns ?? []), label];
    });
    this.addingConcernFor = null;
    this.newConcernText = '';
  }

  private debounceSave() {
    if (this.saveTimer) clearTimeout(this.saveTimer);
    this.saveTimer = setTimeout(() => {
      this._selfUpdate = true;
      saveAnnotations(this.annotations);
      window.dispatchEvent(new Event('annotations-updated'));
      this._selfUpdate = false;
    }, 1000);
  }

  // ─── Similar Bugs ──────────────────────────────────────────

  private async fetchBugsForFunction(func: FunctionCoverage) {
    const funcKey = `${func.contractName}.${func.functionName}`;
    if (this.similarBugsLoading.has(funcKey)) return;

    this.similarBugsLoading = new Set([...this.similarBugsLoading, funcKey]);
    try {
      const query = buildFunctionQuery(func);
      console.log('[Similar Bugs] query for', funcKey, ':', query);
      const results = await fetchSimilarBugs(query, 15);
      console.log('[Similar Bugs] got', results.length, 'results for', funcKey, results);
      const next = new Map(this.similarBugsMap);
      next.set(funcKey, results);
      this.similarBugsMap = next;
      this.requestUpdate();
    } catch (err: any) {
      console.warn('Similar bugs fetch failed:', err.message);
    } finally {
      const next = new Set(this.similarBugsLoading);
      next.delete(funcKey);
      this.similarBugsLoading = next;
    }
  }

  private renderSimilarBugsList(funcKey: string, func: FunctionCoverage, bugs: SimilarBugResult[]) {
    return html`
      <div class="similar-bugs-list">
        <div class="similar-bugs-header">
          Similar Bugs
          <span class="count">${bugs.length} matches</span>
          <span class="spacer"></span>
          <button class="similar-bugs-close" @click=${() => {
            const next = new Map(this.similarBugsMap);
            next.delete(funcKey);
            this.similarBugsMap = next;
          }}>Close</button>
        </div>
        ${bugs.map(bug => this.renderBugCard(funcKey, func, bug))}
      </div>
    `;
  }

  private renderBugCard(funcKey: string, func: FunctionCoverage, bug: SimilarBugResult) {
    const bugKey = `${funcKey}:${bug.id}`;
    const expanded = this.expandedBugs.has(bugKey);
    const report = this.findingReports.get(bugKey);
    const isValidating = this.validatingBugs.has(bugKey);

    return html`
      <div class="bug-card">
        <div class="bug-card-header" @click=${() => {
          const next = new Set(this.expandedBugs);
          if (next.has(bugKey)) next.delete(bugKey); else next.add(bugKey);
          this.expandedBugs = next;
        }}>
          <span class="bug-expand">${expanded ? '\u25BC' : '\u25B6'}</span>
          <span class="bug-sev bug-sev-${bug.severity.toLowerCase()}">${bug.severity}</span>
          <span class="bug-title">${bug.title}</span>
          <span class="bug-score">${(bug.similarity_score * 100).toFixed(0)}%</span>
        </div>
        ${expanded ? html`
          <div class="bug-detail">
            ${bug.metadata?.category || bug.metadata?.protocol ? html`
              <div class="bug-meta">
                ${bug.metadata.category ? `Category: ${bug.metadata.category}${bug.metadata.subcategory ? ` / ${bug.metadata.subcategory}` : ''}` : ''}
                ${bug.metadata.protocol ? ` | Protocol: ${bug.metadata.protocol}` : ''}
                ${bug.metadata.firm ? ` | Firm: ${bug.metadata.firm}` : ''}
              </div>
            ` : nothing}
            <div class="bug-desc">${bug.description}</div>
            <div class="bug-actions">
              ${!report ? html`
                <button class="validate-btn ${isValidating ? 'loading' : ''}"
                  @click=${() => this.validateBug(funcKey, func, bug)}>
                  ${isValidating ? 'Validating...' : 'Validate with AI'}
                </button>
              ` : nothing}
            </div>
            ${report ? this.renderFindingReport(funcKey, func, bug, report) : nothing}
          </div>
        ` : nothing}
      </div>
    `;
  }

  private renderFindingReport(funcKey: string, func: FunctionCoverage, bug: SimilarBugResult, report: FindingReport) {
    return html`
      <div class="finding-result ${report.applicable ? 'finding-applicable' : 'finding-not-applicable'}">
        <div>
          <span class="finding-badge ${report.applicable ? 'applicable' : 'not-applicable'}">
            ${report.applicable ? 'APPLICABLE' : 'NOT APPLICABLE'}
          </span>
          <span class="bug-sev bug-sev-${report.severity}">${report.severity}</span>
          ${report.confidence ? html`<span style="font-size:10px;color:var(--text-muted);margin-left:4px;">confidence: ${report.confidence}</span>` : nothing}
        </div>
        <div class="finding-title">${report.title}</div>
        <div class="finding-summary">${report.summary}</div>
        ${report.analysis ? html`<div class="finding-analysis">${report.analysis}</div>` : nothing}
        ${report.recommendation ? html`<div class="finding-analysis" style="margin-top:4px;color:var(--green);">${report.recommendation}</div>` : nothing}
        ${report.applicable ? html`
          <button class="add-finding-btn" @click=${() => this.addBugToFindings(func, bug, report)}>
            Add to Findings
          </button>
        ` : nothing}
      </div>
    `;
  }

  private async validateBug(funcKey: string, func: FunctionCoverage, bug: SimilarBugResult) {
    const bugKey = `${funcKey}:${bug.id}`;
    if (this.validatingBugs.has(bugKey)) return;

    this.validatingBugs = new Set([...this.validatingBugs, bugKey]);
    try {
      const report = await generateFindingForFunction(bug, func, this.annotations);
      this.findingReports = new Map([...this.findingReports, [bugKey, report]]);
    } catch (err: any) {
      console.warn('Bug validation failed:', err.message);
    } finally {
      const next = new Set(this.validatingBugs);
      next.delete(bugKey);
      this.validatingBugs = next;
    }
  }

  private addBugToFindings(func: FunctionCoverage, bug: SimilarBugResult, report: FindingReport) {
    const finding = {
      id: `bug_${Date.now()}_sim_${Math.random().toString(36).slice(2, 6)}`,
      title: report.title,
      severity: report.severity,
      description: `**Confidence:** ${report.confidence}\n\n${report.summary}\n\n**Analysis:**\n${report.analysis}\n\n**Recommendation:**\n${report.recommendation}`,
      contractName: func.contractName,
      functionName: func.functionName,
      className: func.semanticClasses[0]?.name || 'general',
      dismissed: false,
      kind: 'valid-bug' as const,
      userNote: `Generated from similar bug: ${bug.title} (${(bug.similarity_score * 100).toFixed(1)}% match)`,
    };

    // Dispatch event for app-shell / findings-view to pick up
    this.dispatchEvent(new CustomEvent('add-finding', {
      bubbles: true, composed: true,
      detail: finding,
    }));
  }

  // ─── Helpers ────────────────────────────────────────────────

  private countReviewed(contractName: string, funcs: FunctionCoverage[]): number {
    let count = 0;
    for (const f of funcs) {
      count += this.countFuncReviewed(contractName, f);
    }
    return count;
  }

  private countFuncReviewed(_contractName: string, f: FunctionCoverage): number {
    let count = 0;
    for (const sc of f.semanticClasses) {
      const key = `${f.contractName}.${f.functionName}.${sc.name}`;
      const ann = this.annotations[key];
      const activeConcerns = getActiveConcerns(sc.concerns, ann);
      const status = aggregateStatus(ann, activeConcerns);
      if (status) count++;
    }
    return count;
  }
}
