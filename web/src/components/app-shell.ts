import { LitElement, html, css, nothing } from 'lit';
import { customElement, state } from 'lit/decorators.js';
import type {
  ContractInfo, AnalysisResult, ViewTab, GraphSubTab, SetupConfig,
  FunctionAnalysis, CFGData, CallGraphData, FunctionSummary, GlobalRange, StateVarAccess,
  SourceWithMapping, PathInfo, ContextMode,
} from '../types';
import * as api from '../api';
import { resolveContractBounds } from '../lib/resolve-bounds';
import { getStoredKey, getStoredModel, getStoredConcurrency, AI_MODELS, setStoredKey, setStoredModel, setStoredConcurrency } from '../lib/ai-config';
import { getSimilarBugsConfig, setSimilarBugsConfig } from '../lib/similar-bugs';
import { reviewAllClasses, mapResultToAnnotation } from '../lib/auto-review';
import type { ClassReviewOutput, ReviewProgress, BugResult } from '../lib/auto-review';
import type { StoredBug } from './findings-view';
import { loadAnnotations, saveAnnotations, emptyAnnotation } from '../lib/review-store';
import type { Annotation, AnnotationStore } from '../lib/review-store';
import { runAutoSetup } from '../lib/auto-setup';
import { exportSetupConfigSpec } from '../lib/export-setup-config';

@customElement('app-shell')
export class AppShell extends LitElement {
  static styles = css`
    :host { display: flex; flex-direction: column; height: 100vh; }

    /* ── Toolbar ── */
    .toolbar {
      display: flex; align-items: center; gap: 12px;
      padding: 10px 20px; background: var(--bg-secondary);
      border-bottom: 1px solid var(--border); flex-shrink: 0;
    }
    .logo { height: 20px; flex-shrink: 0; }
    .file-name { color: var(--text-muted); font-size: 12px; }
    .node-count { color: var(--text-muted); font-size: 11px; opacity: 0.7; }
    .spacer { flex: 1; }
    .analyze-btn {
      font-size: 12px; padding: 5px 16px; border-radius: 5px;
      background: var(--accent); color: #fff; border: none;
      font-weight: 500;
    }
    .analyze-btn:hover { background: var(--accent-hover); }
    .mode-toggle {
      font-size: 11px; padding: 4px 12px;
      background: transparent; border: 1px solid var(--border);
      border-radius: 5px; color: var(--text-muted); cursor: pointer;
      transition: all 0.15s; font-weight: 500;
    }
    .mode-toggle:hover { border-color: var(--accent); color: var(--text-secondary); }
    .mode-toggle.audit { border-color: var(--accent); color: var(--accent); background: var(--accent-dim); }
    .mode-toggle.audit-trail { border-color: var(--yellow); color: var(--yellow); }
    .analyze-btn.analyzing {
      background: transparent; border: 1px solid var(--yellow);
      color: var(--yellow);
      animation: pulse 1.5s infinite;
      pointer-events: none;
    }
    .analyzed-badge {
      font-size: 11px; color: var(--green);
      padding: 2px 8px; border-radius: 4px;
      background: rgba(74, 222, 128, 0.1);
    }
    .status-dot {
      width: 6px; height: 6px; border-radius: 50%;
      flex-shrink: 0;
    }
    .status-analyzing { background: var(--yellow); animation: pulse 1.5s infinite; }
    .status-analyzed { background: var(--green); }
    @keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.5; } }

    /* ── Layout ── */
    .main { display: flex; flex: 1; overflow: hidden; }
    .content { flex: 1; display: flex; flex-direction: column; overflow: hidden; min-height: 0; }
    .view { flex: 1; overflow: hidden; min-height: 0; display: flex; flex-direction: column; }

    /* ── Tab Bar ── */
    .tab-strip {
      display: flex; gap: 0; flex-shrink: 0;
      background: var(--bg-primary);
      border-bottom: 1px solid var(--border);
      padding: 0 12px;
    }
    .tab-btn {
      padding: 10px 18px;
      font-size: 13px; font-weight: 500;
      color: var(--text-muted); cursor: pointer;
      user-select: none; white-space: nowrap;
      border: none; background: none;
      border-bottom: 2px solid transparent;
      margin-bottom: -1px;
      transition: color 0.15s, border-color 0.15s;
      font-family: var(--font-sans);
    }
    .tab-btn:hover {
      color: var(--text-secondary);
    }
    .tab-btn.active {
      color: var(--accent);
      border-bottom-color: var(--accent);
    }

    /* ── Sub-tab bar ── */
    .sub-tab-strip {
      display: flex; gap: 0; flex-shrink: 0;
      background: var(--bg-tertiary);
      border-bottom: 1px solid var(--border);
      padding: 0 8px;
    }
    .sub-tab-btn {
      padding: 6px 14px;
      font-size: 12px; font-weight: 500;
      color: var(--text-muted); cursor: pointer;
      user-select: none; white-space: nowrap;
      border: none; background: none;
      border-bottom: 2px solid transparent;
      margin-bottom: -1px;
      transition: color 0.15s, border-color 0.15s;
      font-family: var(--font-sans);
    }
    .sub-tab-btn:hover { color: var(--text-secondary); }
    .sub-tab-btn.active {
      color: var(--accent);
      border-bottom-color: var(--accent);
    }

    /* ── Onboarding config form ── */
    .onboarding {
      display: flex; flex-direction: column;
      align-items: center; justify-content: center;
      height: 100%; gap: 16px;
    }
    .onboarding-card {
      width: 420px; max-width: 90%;
      background: var(--bg-secondary);
      border: 1px solid var(--border);
      border-radius: 8px;
      padding: 28px 32px;
    }
    .onboarding-title {
      font-size: 18px; font-weight: 600;
      color: var(--text-primary); margin-bottom: 20px;
    }
    .onboarding label {
      display: block; font-size: 11px; font-weight: 500;
      color: var(--text-muted); margin-bottom: 4px;
    }
    .onboarding input[type="password"],
    .onboarding input[type="text"],
    .onboarding input[type="number"] {
      width: 100%; box-sizing: border-box;
      font-size: 12px; padding: 8px 10px;
      background: var(--bg-primary); border: 1px solid var(--border);
      border-radius: 4px; color: var(--text-secondary);
      font-family: var(--font-mono, monospace); outline: none;
      margin-bottom: 12px;
    }
    .onboarding input:focus { border-color: var(--accent); }
    .onboarding select {
      width: 100%; box-sizing: border-box;
      font-size: 12px; padding: 8px 10px;
      background: var(--bg-primary); border: 1px solid var(--border);
      border-radius: 4px; color: var(--text-secondary);
      font-family: var(--font-sans); outline: none;
      margin-bottom: 12px; cursor: pointer;
    }
    .onboarding select:focus { border-color: var(--accent); }
    .onboarding .save-btn {
      width: 100%; padding: 8px; font-size: 13px;
      background: var(--accent); color: #fff; border: none;
      border-radius: 4px; cursor: pointer; font-family: var(--font-sans);
      font-weight: 500; margin-top: 4px;
    }
    .onboarding .save-btn:hover { opacity: 0.9; }
    .onboarding .save-btn:disabled { opacity: 0.5; cursor: default; }
    .onboarding .hint {
      font-size: 10px; color: var(--text-muted); margin-top: 10px; line-height: 1.4;
    }
    .onboarding .hint a { color: var(--accent); }
    .onboarding .section-divider {
      border: none; border-top: 1px solid var(--border); margin: 14px 0;
    }
    .onboarding .section-title {
      font-size: 11px; font-weight: 600; color: var(--text-muted); margin-bottom: 8px;
    }

    /* ── Source split panel ── */
    .source-split {
      display: flex; flex: 1; overflow: hidden; min-height: 0;
    }
    .source-left {
      flex: 60; min-width: 0; min-height: 0;
      overflow: hidden;
      position: relative;
    }
    .source-right {
      flex: 40; min-width: 0; min-height: 0;
      overflow: hidden;
      position: relative;
      border-left: 1px solid var(--border);
    }

    /* ── Context label ── */
    .context-bar {
      display: flex; align-items: center; gap: 8px;
      padding: 4px 16px;
      background: var(--bg-tertiary);
      border-bottom: 1px solid var(--border);
      font-size: 12px; color: var(--text-muted); flex-shrink: 0;
    }
    .context-label { color: var(--text-secondary); font-weight: 600; }
  `;

  @state() private aiConfigured = !!getStoredKey();
  @state() private loaded = false;
  @state() private analyzing = false;
  @state() private analyzingAll = false;
  @state() private analyzeAllProgress = '';
  @state() private fileName = '';
  @state() private nodeCount = 0;
  @state() private sourceUnits: number[] = [];
  @state() private contracts: ContractInfo[] = [];
  @state() private analysisMap = new Map<string, AnalysisResult>();
  @state() private setupConfig: SetupConfig = { contracts: {}, relations: [], assets: [], actors: [] };
  @state() private selectedContractId: number | null = null;
  @state() private selectedFunctionId: number | null = null;
  @state() private activeTab: ViewTab = 'scope';
  @state() private graphSubTab: GraphSubTab = 'cfg';
  @state() private viewMode: 'audit' | 'experimental' | 'audit-trail' = 'audit';

  // Source + mapping
  @state() private sourceCode = '';
  @state() private sourceMapping: SourceWithMapping | null = null;
  @state() private sourceLabel = '';

  // Analysis detail
  @state() private cfgData: CFGData | null = null;
  @state() private selectedFuncAnalysis: FunctionAnalysis | null = null;
  @state() private pathDetail: PathInfo[] | null = null;

  // Navigation
  @state() private contextMode: ContextMode = 'overview';
  @state() private selectedPathIndex: number | null = null;
  @state() private selectedStepIndex: number | null = null;

  // Classes tab navigation
  @state() private classesNavContract: string | null = null;
  @state() private classesNavFunction: string | null = null;
  @state() private classesNavSeq = 0;
  @state() private coverageMap = new Map<string, import('../lib/coverage-classes').FunctionCoverage[]>();

  // AI auto-review
  @state() private autoReviewing = false;
  @state() private autoReviewProgress = '';
  @state() private autoSetupRunning = false;
  @state() private autoSetupStatus = '';
  private autoReviewAbort: AbortController | null = null;
  @state() private autoSetupConfig: SetupConfig | null = null;

  // Investigation annotations — refreshed on annotation updates
  @state() private _investigationAnnotations: import('../lib/review-store').AnnotationStore = {};

  // Onboarding form state
  @state() private _obKey = getStoredKey();
  @state() private _obModel = getStoredModel();
  @state() private _obConcurrency = getStoredConcurrency();
  @state() private _obBugsUrl = '';
  @state() private _obBugsUser = '';
  @state() private _obBugsPass = '';

  // ─── Computed Properties ──────────────────────────────────────

  private get selectedContract(): ContractInfo | null {
    if (!this.selectedContractId) return null;
    return this.contracts.find(c => c.id === this.selectedContractId) ?? null;
  }

  /** Analysis map filtered to only non-discard contracts (per scope config) */
  private get scopedAnalysisMap(): Map<string, AnalysisResult> {
    if (Object.keys(this.setupConfig.contracts).length === 0) return this.analysisMap;
    const filtered = new Map<string, AnalysisResult>();
    for (const [name, result] of this.analysisMap) {
      const cls = this.setupConfig.contracts[name]?.classification;
      if (cls !== 'discard') {
        filtered.set(name, result);
      }
    }
    return filtered;
  }

  private get currentAnalysis(): AnalysisResult | null {
    const c = this.selectedContract;
    if (!c) return null;
    return this.analysisMap.get(c.name) ?? null;
  }

  private get isCurrentAnalyzed(): boolean {
    return this.currentAnalysis !== null;
  }

  private get scopeLabel(): string {
    if (!this.selectedFunctionId) {
      const c = this.selectedContract;
      return c ? `All functions in ${c.name}` : '';
    }
    return this.sourceLabel || '';
  }

  private get scopedFunctions(): FunctionAnalysis[] {
    const analysis = this.currentAnalysis;
    if (!analysis) return [];
    if (this.selectedFunctionId) {
      return analysis.functions.filter(f => f.functionId === this.selectedFunctionId);
    }
    return analysis.functions;
  }

  private get scopedSummaries(): FunctionSummary[] {
    const analysis = this.currentAnalysis;
    if (!analysis) return [];
    if (this.selectedFunctionId) {
      return analysis.summaries.filter(s => s.functionId === this.selectedFunctionId);
    }
    return analysis.summaries;
  }

  private get scopedRanges(): GlobalRange[] {
    const analysis = this.currentAnalysis;
    if (!analysis) return [];
    if (!this.selectedFunctionId) return analysis.globalRanges;
    const touchedVarIds = this.touchedStateVarIds;
    if (!touchedVarIds) return analysis.globalRanges;
    return analysis.globalRanges.filter(r => touchedVarIds.has(r.varId));
  }

  private get scopedStateVars(): StateVarAccess[] {
    const analysis = this.currentAnalysis;
    if (!analysis) return [];
    if (!this.selectedFunctionId) return analysis.stateVarAnalysis;
    const touchedVarIds = this.touchedStateVarIds;
    if (!touchedVarIds) return analysis.stateVarAnalysis;
    return analysis.stateVarAnalysis.filter(v => touchedVarIds.has(v.varId));
  }

  private get touchedStateVarIds(): Set<number> | null {
    const analysis = this.currentAnalysis;
    if (!analysis || !this.selectedFunctionId) return null;
    const ids = new Set<number>();
    for (const v of analysis.stateVarAnalysis) {
      const touches = v.readers.some(r => r.funcId === this.selectedFunctionId) ||
                      v.writers.some(w => w.funcId === this.selectedFunctionId);
      if (touches) ids.add(v.varId);
    }
    return ids;
  }

  /** Scope call graph to selected function's transitive call tree */
  private get scopedCallGraph(): CallGraphData | null {
    const analysis = this.currentAnalysis;
    if (!analysis?.callGraph) return null;
    const cg = analysis.callGraph;
    if (!this.selectedFunctionId) return cg;

    // BFS from selected function to find all transitive callees
    const reachable = new Set<number>();
    const queue = [this.selectedFunctionId];
    while (queue.length > 0) {
      const id = queue.pop()!;
      if (reachable.has(id)) continue;
      reachable.add(id);
      for (const edge of cg.edges) {
        if (edge.from === id && edge.to != null && !reachable.has(edge.to)) {
          queue.push(edge.to);
        }
      }
    }

    return {
      nodes: cg.nodes.filter(n => reachable.has(n.id)),
      edges: cg.edges.filter(e => e.from != null && e.to != null && reachable.has(e.from) && reachable.has(e.to)),
      recursiveFunctions: cg.recursiveFunctions.filter(id => reachable.has(id)),
    };
  }

  // ─── Render ───────────────────────────────────────────────────

  render() {
    if (!this.loaded) {
      if (!this.aiConfigured) {
        return this.renderOnboarding();
      }
      return html`
        <div style="position:absolute;top:12px;right:16px;z-index:10">
          <ai-settings @ai-config-changed=${this.onAiConfigChanged}></ai-settings>
        </div>
        <file-loader @file-loaded=${this.onFileLoaded}></file-loader>
      `;
    }

    const contract = this.selectedContract;
    const analyzed = this.isCurrentAnalyzed;

    return html`
      <div class="toolbar">
        <img class="logo" src="/logo.png" alt="VRECON" />
        <span class="file-name">${this.fileName}</span>
        <span class="node-count">${this.nodeCount.toLocaleString()} nodes</span>
        <span class="spacer"></span>
        ${this.analyzingAll ? html`
          <span class="status-dot status-analyzing"></span>
          <button class="analyze-btn analyzing" disabled>${this.analyzeAllProgress}</button>
        ` : contract ? html`
          ${this.analyzing ? html`
            <span class="status-dot status-analyzing"></span>
            <button class="analyze-btn analyzing" disabled>Analyzing ${contract.name}...</button>
          ` : analyzed ? html`
            <span class="status-dot status-analyzed"></span>
            <span class="analyzed-badge">${contract.name} analyzed</span>
            <button class="analyze-btn" @click=${this.runContractAnalysis} style="opacity:0.7">Re-analyze</button>
          ` : html`
            <button class="analyze-btn" @click=${this.runContractAnalysis}>Analyze ${contract.name}</button>
          `}
        ` : nothing}
        ${this.autoReviewing ? html`
          <span class="status-dot status-analyzing"></span>
          <button class="analyze-btn analyzing" disabled>${this.autoReviewProgress}</button>
          <button class="analyze-btn" style="color:#f85149" @click=${this.stopAutoReview}>Stop</button>
        ` : this.coverageMap.size > 0 && getStoredKey() ? html`
          <button class="analyze-btn" @click=${this.runAutoReview}>AI Review</button>
        ` : nothing}
        <ai-settings @ai-config-changed=${this.onAiConfigChanged}></ai-settings>
        <button class="mode-toggle ${this.viewMode}"
          @click=${() => this.toggleViewMode()}
        >${this.viewMode === 'audit' ? 'Audit Mode' : this.viewMode === 'experimental' ? 'Experimental' : 'Audit Trail'}</button>
      </div>
      <div class="main">
        ${this.viewMode === 'audit-trail' ? html`
          <div class="content">
            <div class="view">
              <audit-trail-view style="flex:1;min-height:0;"></audit-trail-view>
            </div>
          </div>
        ` : html`
          ${this.viewMode === 'experimental' ? html`<audit-sidebar
            .contracts=${this.contracts}
            .selectedContractId=${this.selectedContractId}
            .selectedFunctionId=${this.selectedFunctionId}
            .analysisMap=${this.analysisMap}
            @select-contract=${this.onSelectContract}
            @select-function=${this.onSelectFunction}
          ></audit-sidebar>` : nothing}
          <div class="content">
            ${this.renderTabStrip()}
            ${this.viewMode === 'experimental' && this.sourceLabel ? html`
              <div class="context-bar">
                <span class="context-label">${this.sourceLabel}</span>
              </div>
            ` : ''}
            <div class="view">
              ${this.renderView()}
              <coverage-view
                style="${this.activeTab === 'classes' ? 'flex:1;min-height:0;' : 'display:none'}"
                .contracts=${this.contracts}
                .analysisMap=${this.scopedAnalysisMap}
                .navigateToContract=${this.classesNavContract}
                .navigateToFunction=${this.classesNavFunction}
                .navigateSeq=${this.classesNavSeq}
                @coverage-navigate=${this.onCoverageNavigate}
                @coverage-map-changed=${this.onCoverageMapChanged}
                @add-finding=${this.onAddFinding}
              ></coverage-view>
              <findings-view
                style="${this.activeTab === 'findings' ? 'flex:1;min-height:0;' : 'display:none'}"
                .contracts=${this.contracts}
                .coverageMap=${this.coverageMap}
                .setupConfig=${this.setupConfig}
                @navigate-to-classes=${this.onNavigateToClasses}
              ></findings-view>
              <investigation-view
                style="${this.activeTab === 'investigations' ? 'flex:1;min-height:0;' : 'display:none'}"
                .coverageMap=${this.coverageMap}
                .annotations=${this._investigationAnnotations}
                @add-finding=${this.onAddFinding}
              ></investigation-view>
            </div>
          </div>
        `}
      </div>
    `;
  }

  private onAiConfigChanged() {
    this.aiConfigured = !!getStoredKey();
    this.requestUpdate();
  }

  private renderOnboarding() {
    return html`
      <div class="onboarding">
        <img src="/logo.png" alt="RECON" style="height:28px;margin-bottom:8px;" />
        <div class="onboarding-card">
          <div class="onboarding-title">Configure AI</div>

          <label>OpenRouter API Key</label>
          <input type="password" placeholder="sk-or-..."
            .value=${this._obKey}
            @input=${(e: Event) => this._obKey = (e.target as HTMLInputElement).value}
          />

          <label>Model</label>
          <select .value=${this._obModel}
            @change=${(e: Event) => this._obModel = (e.target as HTMLSelectElement).value}>
            ${AI_MODELS.map(m => html`
              <option value=${m.value} ?selected=${m.value === this._obModel}>
                ${m.label} (${m.provider})
              </option>
            `)}
          </select>

          <label>Concurrency (parallel LLM calls)</label>
          <input type="number" min="1" max="16" style="font-family:var(--font-sans);"
            .value=${String(this._obConcurrency)}
            @input=${(e: Event) => {
              const n = parseInt((e.target as HTMLInputElement).value, 10);
              if (n >= 1 && n <= 16) this._obConcurrency = n;
            }}
          />

          <hr class="section-divider" />
          <div class="section-title">Similar Bugs API (optional)</div>

          <label>Endpoint URL</label>
          <input type="text" placeholder="https://..."
            .value=${this._obBugsUrl}
            @input=${(e: Event) => this._obBugsUrl = (e.target as HTMLInputElement).value}
          />

          <label>Username</label>
          <input type="text" placeholder="username"
            .value=${this._obBugsUser}
            @input=${(e: Event) => this._obBugsUser = (e.target as HTMLInputElement).value}
          />

          <label>Password</label>
          <input type="password" placeholder="password"
            .value=${this._obBugsPass}
            @input=${(e: Event) => this._obBugsPass = (e.target as HTMLInputElement).value}
          />

          <button class="save-btn" @click=${this.saveOnboarding}
            ?disabled=${!this._obKey.trim()}>
            Save
          </button>

          <div class="hint">
            Get an API key at <a href="https://openrouter.ai/keys" target="_blank">openrouter.ai/keys</a>.
            Key is stored locally in your browser.
          </div>
        </div>
      </div>
    `;
  }

  private saveOnboarding() {
    setStoredKey(this._obKey.trim());
    setStoredModel(this._obModel);
    setStoredConcurrency(this._obConcurrency);
    setSimilarBugsConfig(this._obBugsUrl.trim(), this._obBugsUser.trim(), this._obBugsPass.trim());
    this.aiConfigured = true;
  }

  private renderTabStrip() {
    const allTabs: { key: ViewTab; label: string; mode: 'audit' | 'experimental' | 'both' }[] = [
      { key: 'scope', label: 'Scope', mode: 'both' },
      { key: 'classes', label: 'Coverage Classes', mode: 'both' },
      { key: 'manual-concerns', label: 'Concerns', mode: 'both' },
      { key: 'concerns', label: 'Escalation', mode: 'both' },
      { key: 'investigations', label: 'Investigations', mode: 'both' },
      { key: 'code', label: 'Code', mode: 'experimental' },
      { key: 'graphs', label: 'Graphs', mode: 'experimental' },
      { key: 'findings', label: 'Findings', mode: 'both' },
    ];
    const tabs = allTabs.filter(t =>
      t.mode === 'both' || t.mode === this.viewMode
    );

    return html`
      <div class="tab-strip">
        ${tabs.map(t => html`
          <button class="tab-btn ${this.activeTab === t.key ? 'active' : ''}"
            @click=${() => { this.activeTab = t.key as ViewTab; }}
          >${t.label}</button>
        `)}
      </div>
    `;
  }

  private renderView() {
    switch (this.activeTab) {
      case 'code':
        return this.renderCodeView();
      case 'graphs':
        return this.renderGraphsView();
      case 'classes':
        return nothing; // coverage-view is always rendered (hidden when not active) for map persistence
      case 'concerns':
        return html`<concerns-view
          .analysisMap=${this.scopedAnalysisMap}
          .contracts=${this.contracts}
          @navigate-to-classes=${this.onNavigateToClasses}
          @add-finding=${this.onAddFinding}
        ></concerns-view>`;
      case 'manual-concerns':
        return html`<manual-concerns-view
          .coverageMap=${this.coverageMap}
          @navigate-to-classes=${this.onNavigateToClasses}
        ></manual-concerns-view>`;
      case 'findings':
        return nothing; // findings-view is always rendered (hidden when not active)
      case 'investigations':
        return nothing; // investigation-view is always rendered (hidden when not active)
      case 'scope':
        return html`<scope-view
          .contracts=${this.contracts}
          .analysisMap=${this.analysisMap}
          .externalConfig=${this.autoSetupConfig}
          .aiSetupRunning=${this.autoSetupRunning}
          .aiSetupStatus=${this.autoSetupStatus}
          @scope-config-changed=${this.onScopeConfigChanged}
          @run-auto-setup=${this.onRunAutoSetup}
        ></scope-view>`;
      default:
        return html``;
    }
  }

  private renderCodeView() {
    return html`
      <div class="source-split">
        <div class="source-left">
          <annotated-source
            .source=${this.sourceMapping?.source ?? this.sourceCode}
            .lineMap=${this.sourceMapping?.lineMap ?? []}
            .analysis=${this.selectedFuncAnalysis}
            .pathDetail=${this.pathDetail}
            .stateVarAccess=${this.scopedStateVars}
            .globalRanges=${this.scopedRanges}
            .selectedPathIndex=${this.selectedPathIndex}
            .selectedStepIndex=${this.selectedStepIndex}
            @select-line=${this.onSelectLine}
          ></annotated-source>
        </div>
        <div class="source-right">
          <context-panel
            .mode=${this.contextMode}
            .functions=${this.scopedFunctions}
            .selectedFunctionId=${this.selectedFunctionId}
            .selectedPathIndex=${this.selectedPathIndex}
            .analysis=${this.selectedFuncAnalysis}
            .pathDetail=${this.pathDetail}
            .stateVarAccess=${this.scopedStateVars}
            .globalRanges=${this.scopedRanges}
            .callGraph=${this.currentAnalysis?.callGraph ?? null}
            .summaries=${this.scopedSummaries}
            @select-path=${this.onSelectPath}
            @highlight-step=${this.onHighlightStep}
            @back-to-overview=${this.onBackToOverview}
            @switch-mode=${this.onSwitchMode}
            @inspect-variable=${this.onInspectVariable}
            @navigate-to-function=${this.onNavigateToFunction}
          ></context-panel>
        </div>
      </div>
    `;
  }

  private renderGraphsView() {
    const subTabs: { key: GraphSubTab; label: string }[] = [
      { key: 'cfg', label: 'Inlined CFG' },
      { key: 'call-graph', label: 'Call Graph' },
      { key: 'state-flow', label: 'State Flow' },
    ];

    return html`
      <div style="display:flex;flex-direction:column;height:100%;">
        <div class="sub-tab-strip">
          ${subTabs.map(t => html`
            <button class="sub-tab-btn ${this.graphSubTab === t.key ? 'active' : ''}"
              @click=${() => this.graphSubTab = t.key}
            >${t.label}</button>
          `)}
        </div>
        <div style="flex:1;overflow:hidden;">
          ${this.renderGraphContent()}
        </div>
      </div>
    `;
  }

  private renderGraphContent() {
    switch (this.graphSubTab) {
      case 'cfg':
        return html`<cfg-view
          .data=${this.cfgData}
          .functionId=${this.selectedFunctionId}
        ></cfg-view>`;
      case 'call-graph':
        return html`<call-graph-view .data=${this.scopedCallGraph}></call-graph-view>`;
      case 'state-flow':
        return html`<state-var-graph .data=${this.scopedStateVars} .scopeLabel=${this.scopeLabel}></state-var-graph>`;
      default:
        return html``;
    }
  }

  // ─── Event Handlers ───────────────────────────────────────────

  private loadSetupConfig() {
    try {
      const saved = localStorage.getItem('scope-config');
      if (saved) this.setupConfig = JSON.parse(saved);
    } catch { /* ignore */ }
  }

  private async onFileLoaded(e: CustomEvent) {
    const { jsonStr, fileName } = e.detail;
    try {
      const { nodeCount, sourceUnits } = await api.loadFile(jsonStr);
      this.nodeCount = nodeCount;
      this.fileName = fileName;
      this.sourceUnits = sourceUnits;
      this.contracts = await api.getContractList();
      this.loadSetupConfig();
      this.loaded = true;
      // Auto-analyze all contracts after loading
      this.activeTab = 'classes';
      this.runAnalyzeAll();
    } catch (err) {
      console.error('Failed to load file:', err);
    }
  }

  private async runContractAnalysis() {
    const contract = this.selectedContract;
    if (!contract || this.analyzing) return;

    this.analyzing = true;
    try {
      const config = this.buildAnalysisConfig(contract);
      const result = await api.analyzeContract(contract.name, config);
      const next = new Map(this.analysisMap);
      next.set(contract.name, result);
      this.analysisMap = next;
      // Stay on code tab — no more findings redirect
      this.activeTab = 'code';
    } catch (err) {
      console.error(`Analysis of ${contract.name} failed:`, err);
    } finally {
      this.analyzing = false;
    }
  }

  private async runAnalyzeAll() {
    if (this.analyzingAll || this.analyzing) return;

    // Get analyzable contracts: respect kind filtering + scope classification
    const analyzable = this.contracts.filter(c => this.isAnalyzable(c));

    if (analyzable.length === 0) return;

    this.analyzingAll = true;
    const next = new Map(this.analysisMap);
    let done = 0;

    for (const contract of analyzable) {
      if (next.has(contract.name)) { done++; continue; } // skip already analyzed
      this.analyzeAllProgress = `Analyzing ${contract.name} (${done + 1}/${analyzable.length})...`;
      try {
        const config = this.buildAnalysisConfig(contract);
        const result = await api.analyzeContract(contract.name, config);
        next.set(contract.name, result);
        this.analysisMap = new Map(next);
      } catch (err) {
        console.error(`Analysis of ${contract.name} failed:`, err);
      }
      done++;
    }

    this.analysisMap = next;
    this.analyzingAll = false;
    this.analyzeAllProgress = '';
  }

  private async onSelectContract(e: CustomEvent) {
    const contractId = e.detail.id;
    this.selectedContractId = contractId;
    this.selectedFunctionId = null;
    this.activeTab = 'code';
    this.contextMode = 'overview';
    this.selectedPathIndex = null;
    this.selectedStepIndex = null;
    this.pathDetail = null;

    try {
      const mapping = await api.writeNodeWithMapping(contractId);
      this.sourceMapping = mapping;
      this.sourceCode = mapping.source;
      const c = this.contracts.find(c => c.id === contractId);
      this.sourceLabel = c ? c.name : '';
    } catch {
      this.sourceMapping = null;
      this.sourceCode = '';
      this.sourceLabel = '';
    }
  }

  private async onSelectFunction(e: CustomEvent) {
    const funcId = e.detail.id;
    this.selectedFunctionId = funcId;

    // If on Classes tab, navigate the coverage view to this function
    if (this.activeTab === 'classes') {
      for (const c of this.contracts) {
        const f = c.functions.find(fn => fn.id === funcId);
        if (f) {
          this.classesNavContract = c.name;
          this.classesNavFunction = f.name || (f.isConstructor ? 'constructor' : '');
          this.classesNavSeq++;
          return;
        }
      }
    }
    this.contextMode = 'overview';
    this.selectedPathIndex = null;
    this.selectedStepIndex = null;
    this.pathDetail = null;

    // Find function name + contract
    let funcName = '';
    let contractName = '';
    let contractId: number | null = null;
    for (const c of this.contracts) {
      const f = c.functions.find(fn => fn.id === funcId);
      if (f) {
        funcName = f.name || (f.isConstructor ? 'constructor' : '');
        contractName = c.name;
        contractId = c.id;
        break;
      }
    }
    this.sourceLabel = contractName ? `${contractName}.${funcName}` : funcName;
    this.activeTab = 'code';

    // Track contract selection
    if (contractId && contractId !== this.selectedContractId) {
      this.selectedContractId = contractId;
    }

    // Load FUNCTION-ONLY source (not whole contract)
    try {
      const mapping = await api.writeNodeWithMapping(funcId);
      this.sourceMapping = mapping;
      this.sourceCode = mapping.source;
    } catch {
      this.sourceMapping = null;
      this.sourceCode = '';
    }

    // Load CFG in background
    api.getCFG(funcId).then(cfg => { this.cfgData = cfg; }).catch(() => {});

    // Find function analysis + lazy-load path detail
    this.selectedFuncAnalysis = null;
    for (const analysis of this.analysisMap.values()) {
      const fa = analysis.functions.find(f => f.functionId === funcId);
      if (fa) {
        this.selectedFuncAnalysis = fa;
        api.getPathDetail(funcId).then(detailedPaths => {
          if (this.selectedFunctionId === funcId) {
            this.pathDetail = detailedPaths;
            this.selectedFuncAnalysis = { ...fa, paths: detailedPaths };
          }
        }).catch(() => {});
        break;
      }
    }
  }

  private onSelectPath(e: CustomEvent) {
    const { pathIndex } = e.detail;
    this.contextMode = 'path';
    this.selectedPathIndex = pathIndex;
    this.selectedStepIndex = 0;
  }

  private onHighlightStep(e: CustomEvent) {
    const { stepIndex } = e.detail;
    this.selectedStepIndex = stepIndex;
  }

  private onBackToOverview() {
    this.contextMode = 'overview';
    this.selectedPathIndex = null;
    this.selectedStepIndex = null;
  }

  private onSwitchMode(e: CustomEvent) {
    const { mode } = e.detail;
    this.contextMode = mode;
  }

  private onInspectVariable(e: CustomEvent) {
    this.contextMode = 'variable';
  }

  private async onNavigateToFunction(e: CustomEvent) {
    const { functionId } = e.detail;
    this.onSelectFunction(new CustomEvent('select-function', { detail: { id: functionId } }));
  }

  private onScopeConfigChanged(e: CustomEvent) {
    this.setupConfig = e.detail.config;
  }

  /** Build the analysis config object with resolved bounds from setup config */
  private buildAnalysisConfig(contract: ContractInfo): Record<string, unknown> {
    const bounds = resolveContractBounds(contract, this.setupConfig);
    if (bounds.length === 0) return {};
    return { initialBounds: bounds };
  }

  /** Check if a contract is enabled for analysis (not discard, not interface/abstract) */
  private isAnalyzable(c: ContractInfo): boolean {
    const k = c.kind.toLowerCase();
    if (k === 'interface' || k === 'library' || c.isAbstract) return false;
    if (c.functions.length === 0) return false;
    const cls = this.setupConfig.contracts[c.name]?.classification;
    if (cls === 'discard') return false;
    return true;
  }

  private onCoverageNavigate(e: CustomEvent) {
    const { contract, func } = e.detail;
    this.classesNavContract = contract ?? null;
    this.classesNavFunction = func ?? null;
    // Don't increment classesNavSeq — this is the coverage-view telling us its state, not a request
  }

  private onCoverageMapChanged(e: CustomEvent) {
    this.coverageMap = e.detail.coverageMap;
  }

  private onNavigateToClasses(e: CustomEvent) {
    const { contractName, functionName } = e.detail;
    this.classesNavContract = contractName;
    this.classesNavFunction = functionName ?? null;
    this.classesNavSeq++;
    this.activeTab = 'classes';
  }

  private onAddFinding(e: CustomEvent) {
    const finding = e.detail;
    const findingsEl = this.shadowRoot?.querySelector('findings-view') as any;
    if (findingsEl?.addBugs) {
      findingsEl.addBugs([finding]);
    } else {
      try {
        const existing = JSON.parse(localStorage.getItem('solc-audit-findings') || '[]');
        localStorage.setItem('solc-audit-findings', JSON.stringify([...existing, finding]));
      } catch {}
    }
  }

  // ─── AI Auto-Review ─────────────────────────────────────────

  private async runAutoReview() {
    const apiKey = getStoredKey();
    if (!apiKey) return;
    if (this.coverageMap.size === 0) return;

    this.autoReviewing = true;
    this.autoReviewAbort = new AbortController();
    const annotations = loadAnnotations();
    let bugUid = 0;
    const findingsEl = this.shadowRoot?.querySelector('findings-view') as any;

    // Build setup config spec for deployment context
    const setupConfigSpec = exportSetupConfigSpec(this.setupConfig, this.contracts);

    // Build per-contract state var analysis map
    const stateVarMap = new Map<string, StateVarAccess[]>();
    for (const [contractName, analysis] of this.analysisMap) {
      if (analysis.stateVarAnalysis && analysis.stateVarAnalysis.length > 0) {
        stateVarMap.set(contractName, analysis.stateVarAnalysis);
      }
    }

    await reviewAllClasses(
      this.coverageMap,
      apiKey,
      getStoredModel(),
      setupConfigSpec,
      stateVarMap,
      (progress: ReviewProgress) => {
        this.autoReviewProgress = `Reviewing ${progress.current} (${progress.completed}/${progress.total})`;
      },
      (_contractKey, fc, sc, result) => {
        // Apply annotation
        const key = `${fc.contractName}.${fc.functionName}.${sc.name}`;
        const existing = annotations[key];
        const patch = mapResultToAnnotation(result, sc.concerns, existing);
        const merged: Annotation = {
          ...(existing || emptyAnnotation()),
          ...patch,
          concernAnnotations: { ...(existing?.concernAnnotations || {}), ...patch.concernAnnotations },
        } as Annotation;
        annotations[key] = merged;
        saveAnnotations(annotations);
        // Notify coverage-view to refresh
        window.dispatchEvent(new Event('annotations-updated'));

        // Push bugs to findings in real-time
        if (result.bugs.length > 0) {
          const newBugs: StoredBug[] = result.bugs.map(bug => ({
            ...bug,
            id: `bug_${Date.now()}_${bugUid++}`,
            contractName: fc.contractName || _contractKey,
            functionName: fc.functionName,
            className: sc.name,
            dismissed: false,
          }));
          if (findingsEl?.addBugs) {
            findingsEl.addBugs(newBugs);
          }
        }
      },
      this.autoReviewAbort.signal,
      annotations,
      getStoredConcurrency(),
    );

    this.autoReviewing = false;
    this.autoReviewProgress = '';
    this.autoReviewAbort = null;
  }

  private stopAutoReview() {
    this.autoReviewAbort?.abort();
    this.autoReviewing = false;
    this.autoReviewProgress = '';
  }

  // ─── AI Auto-Setup ─────────────────────────────────────────

  private async onRunAutoSetup(e: CustomEvent) {
    const { scopingMessage } = e.detail;
    const apiKey = getStoredKey();
    if (!apiKey) return;

    this.autoSetupRunning = true;
    this.autoSetupStatus = 'Generating setup...';

    try {
      // Get source for each contract
      const sources: Record<string, string> = {};
      for (let i = 0; i < this.contracts.length; i++) {
        const c = this.contracts[i];
        this.autoSetupStatus = `Reading source ${i + 1}/${this.contracts.length}: ${c.name}`;
        try {
          sources[c.name] = await api.writeNode(c.id);
        } catch {
          sources[c.name] = '(source unavailable)';
        }
      }

      this.autoSetupStatus = `Calling AI model — analyzing ${this.contracts.length} contracts...`;

      const { config, reasoning } = await runAutoSetup({
        contracts: this.contracts,
        sources,
        scopingMessage,
        apiKey,
        model: getStoredModel(),
      });

      console.log('AI Setup reasoning:', reasoning);

      this.setupConfig = config;
      this.autoSetupConfig = config;
    } catch (err: any) {
      console.error('Auto-setup failed:', err);
      this.autoSetupRunning = false;
      this.autoSetupStatus = `Error: ${err.message}`;
      setTimeout(() => { this.autoSetupStatus = ''; }, 5000);
      return;
    }
    this.autoSetupRunning = false;
    this.autoSetupStatus = '';
  }

  private toggleViewMode() {
    const modes = ['audit', 'experimental', 'audit-trail'] as const;
    const idx = modes.indexOf(this.viewMode);
    this.viewMode = modes[(idx + 1) % modes.length];
    // If current tab isn't available in new mode, switch to scope
    if (this.viewMode !== 'experimental' && (this.activeTab === 'code' || this.activeTab === 'graphs')) {
      this.activeTab = 'scope';
    }
  }

  private onSelectLine(e: CustomEvent) {
    // Could navigate to variable inspector if a variable is on this line
  }

  // ─── URL Routing (hash-based) ──────────────────────────────────

  private _popstateHandler = () => this.restoreFromUrl();
  private _suppressUrlSync = false;

  private _annotationsHandler = () => {
    this._investigationAnnotations = loadAnnotations();
  };

  connectedCallback() {
    super.connectedCallback();
    window.addEventListener('popstate', this._popstateHandler);
    window.addEventListener('annotations-updated', this._annotationsHandler);
    this._investigationAnnotations = loadAnnotations();
    const bugsConfig = getSimilarBugsConfig();
    this._obBugsUrl = bugsConfig.url;
    this._obBugsUser = bugsConfig.user;
    this._obBugsPass = bugsConfig.pass;
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    window.removeEventListener('popstate', this._popstateHandler);
    window.removeEventListener('annotations-updated', this._annotationsHandler);
  }

  /** Build URL hash from current navigation state */
  private buildHash(): string {
    const tab = this.activeTab;
    switch (tab) {
      case 'classes': {
        const parts = ['classes'];
        if (this.classesNavContract) parts.push(encodeURIComponent(this.classesNavContract));
        if (this.classesNavFunction) parts.push(encodeURIComponent(this.classesNavFunction));
        return '#/' + parts.join('/');
      }
      case 'concerns':
        return '#/concerns';
      case 'manual-concerns':
        return '#/manual-concerns';
      case 'scope':
        return '#/scope';
      case 'graphs':
        return `#/graphs/${this.graphSubTab}`;
      case 'code':
      default: {
        const parts = ['code'];
        if (this.selectedContractId != null) parts.push(String(this.selectedContractId));
        if (this.selectedFunctionId != null) parts.push(String(this.selectedFunctionId));
        return '#/' + parts.join('/');
      }
    }
  }

  /** Push current state to URL */
  private syncToUrl() {
    if (this._suppressUrlSync) return;
    const hash = this.buildHash();
    if (window.location.hash !== hash) {
      history.pushState(null, '', hash);
    }
  }

  /** Restore navigation state from URL hash */
  private restoreFromUrl() {
    const hash = window.location.hash.replace(/^#\/?/, '');
    if (!hash) return;
    const parts = hash.split('/').map(decodeURIComponent);
    const tab = parts[0];

    this._suppressUrlSync = true;
    try {
      switch (tab) {
        case 'classes':
          this.activeTab = 'classes';
          if (parts[1]) {
            this.classesNavContract = parts[1];
            this.classesNavFunction = parts[2] ?? null;
            this.classesNavSeq++;
          }
          break;
        case 'concerns':
          this.activeTab = 'concerns';
          break;
        case 'manual-concerns':
          this.activeTab = 'manual-concerns';
          break;
        case 'scope':
          this.activeTab = 'scope';
          break;
        case 'graphs':
          this.activeTab = 'graphs';
          if (parts[1] && ['cfg', 'call-graph', 'state-flow'].includes(parts[1])) {
            this.graphSubTab = parts[1] as GraphSubTab;
          }
          break;
        case 'code':
        default:
          this.activeTab = 'code';
          if (parts[1]) {
            const cid = Number(parts[1]);
            if (!isNaN(cid) && cid !== this.selectedContractId) {
              this.onSelectContract(new CustomEvent('select-contract', { detail: { id: cid } }));
            }
            if (parts[2]) {
              const fid = Number(parts[2]);
              if (!isNaN(fid) && fid !== this.selectedFunctionId) {
                this.onSelectFunction(new CustomEvent('select-function', { detail: { id: fid } }));
              }
            }
          }
          break;
      }
    } finally {
      this._suppressUrlSync = false;
    }
  }

  /** Called after Lit updates — sync URL when navigation state changes */
  updated(changed: Map<string, unknown>) {
    // Restore URL state once data is loaded
    if (this._pendingUrlRestore && this.loaded) {
      this._pendingUrlRestore = false;
      this.restoreFromUrl();
      return;
    }
    const navKeys = ['activeTab', 'graphSubTab', 'selectedContractId', 'selectedFunctionId',
      'classesNavContract', 'classesNavFunction', 'classesNavSeq'];
    if (navKeys.some(k => changed.has(k)) && this.loaded) {
      this.syncToUrl();
    }
  }

  firstUpdated() {
    if (window.location.hash) {
      this._pendingUrlRestore = true;
    }
  }
  private _pendingUrlRestore = false;
}
