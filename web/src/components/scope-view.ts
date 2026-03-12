import { LitElement, html, css, nothing } from 'lit';
import { customElement, state, property } from 'lit/decorators.js';
import type {
  ContractInfo, ContractClassification, SetupConfig, ContractSetup,
  ContractRelation, ParamValueSource, AssetEntry, ActorEntry, AnalysisResult,
} from '../types';
import { exportSetupConfigSpec } from '../lib/export-setup-config';

type ScopeStep = 'classify' | 'relate' | 'configure' | 'export';

const CLASSIFICATIONS: ContractClassification[] = ['full', 'mock', 'absorb', 'discard'];
const CLASS_COLORS: Record<ContractClassification, string> = {
  full: 'color: var(--green); background: rgba(158,206,106,0.12); border-color: rgba(158,206,106,0.3)',
  mock: 'color: var(--yellow); background: rgba(224,175,104,0.12); border-color: rgba(224,175,104,0.3)',
  absorb: 'color: var(--blue); background: rgba(122,162,247,0.12); border-color: rgba(122,162,247,0.3)',
  discard: 'color: var(--text-muted); background: rgba(255,255,255,0.04); border-color: rgba(255,255,255,0.1)',
};

const CARDINALITIES = ['1:1', '1:N', 'N:M'] as const;
const RELATION_TYPES = ['calls', 'reads', 'writes', 'inherits', 'creates'] as const;

let _uid = 1;
function uid(): string { return `_${Date.now()}_${_uid++}`; }

/** Longest shared directory prefix */
function commonPathPrefix(paths: string[]): string {
  if (paths.length === 0) return '';
  const parts = paths.map(p => p.split('/'));
  const prefix: string[] = [];
  for (let i = 0; i < parts[0].length - 1; i++) {
    const seg = parts[0][i];
    if (parts.every(p => p[i] === seg)) prefix.push(seg);
    else break;
  }
  return prefix.length > 0 ? prefix.join('/') + '/' : '';
}

function topFolder(file: string, prefix: string): string {
  const rel = file.startsWith(prefix) ? file.slice(prefix.length) : file;
  const slash = rel.indexOf('/');
  return slash >= 0 ? rel.slice(0, slash) : '(root)';
}

@customElement('scope-view')
export class ScopeView extends LitElement {
  static styles = css`
    :host { display: flex; flex-direction: column; height: 100%; overflow: hidden; font-size: 12px; }

    /* Step tabs */
    .step-strip {
      display: flex; align-items: center; gap: 2px; padding: 6px 12px;
      background: var(--bg-secondary); border-bottom: 1px solid var(--border); flex-shrink: 0;
    }
    .step-btn {
      padding: 4px 12px; font-size: 11px; font-weight: 500; cursor: pointer;
      border: none; background: none; color: var(--text-muted); border-radius: 4px;
      transition: background 0.15s, color 0.15s; font-family: var(--font-sans);
    }
    .step-btn:hover { color: var(--text-secondary); background: var(--bg-tertiary); }
    .step-btn.active { color: var(--accent); background: var(--bg-tertiary); }
    .step-spacer { flex: 1; }
    .step-summary { font-size: 10px; color: var(--text-muted); }
    .ai-setup-btn {
      font-size: 11px; padding: 3px 10px; border-radius: 4px;
      border: 1px solid var(--accent); background: transparent;
      color: var(--accent); cursor: pointer; font-family: var(--font-sans);
    }
    .ai-setup-btn:hover { background: rgba(122,162,247,0.1); }
    .ai-setup-panel {
      padding: 10px 16px; border-bottom: 1px solid var(--border);
      background: var(--bg-tertiary);
    }
    .ai-setup-panel label {
      font-size: 11px; color: var(--text-muted); display: block; margin-bottom: 4px;
    }
    .ai-setup-panel textarea {
      width: 100%; box-sizing: border-box; min-height: 60px;
      font-size: 12px; padding: 6px 8px;
      background: var(--bg-secondary); border: 1px solid var(--border);
      border-radius: 4px; color: var(--text-secondary);
      font-family: var(--font-sans); outline: none; resize: vertical;
    }
    .ai-setup-panel textarea:focus { border-color: var(--accent); }
    .ai-setup-actions { display: flex; gap: 6px; margin-top: 6px; }
    .ai-run-btn {
      font-size: 12px; padding: 5px 16px; border: none;
      background: var(--accent); color: #fff; border-radius: 4px;
      cursor: pointer; font-family: var(--font-sans);
    }
    .ai-run-btn:hover { opacity: 0.9; }
    .ai-run-btn:disabled { opacity: 0.5; cursor: default; }
    .ai-cancel-btn {
      font-size: 12px; padding: 5px 12px; border: 1px solid var(--border);
      background: none; color: var(--text-muted); border-radius: 4px;
      cursor: pointer; font-family: var(--font-sans);
    }
    .ai-progress {
      display: flex; align-items: center; gap: 10px;
      padding: 10px 16px; border-bottom: 1px solid var(--border);
      background: rgba(122,162,247,0.06);
    }
    .ai-spinner {
      width: 14px; height: 14px; border-radius: 50%;
      border: 2px solid var(--border);
      border-top-color: var(--accent);
      animation: spin 0.8s linear infinite;
      flex-shrink: 0;
    }
    @keyframes spin { to { transform: rotate(360deg); } }
    .ai-progress-text {
      font-size: 12px; color: var(--accent); font-weight: 500;
    }
    .ai-setup-btn.running {
      border-color: var(--accent); color: var(--accent);
      animation: pulse 1.5s infinite;
    }
    @keyframes pulse { 0%,100% { opacity: 1; } 50% { opacity: 0.5; } }
    .ai-error {
      padding: 8px 16px; font-size: 12px;
      background: rgba(248,81,73,0.08); color: #f85149;
      border-bottom: 1px solid rgba(248,81,73,0.2);
    }

    /* Content area */
    .content { flex: 1; overflow-y: auto; padding: 12px 16px; }

    /* Classify */
    .classify-header { display: flex; align-items: center; gap: 12px; margin-bottom: 8px; }
    .classify-header input {
      padding: 3px 8px; font-size: 11px; background: var(--bg-tertiary);
      border: 1px solid var(--border); border-radius: 4px; color: var(--text-primary);
      width: 200px; outline: none; font-family: var(--font-sans);
    }
    .classify-header input:focus { border-color: var(--accent); }

    .folder-group { margin-bottom: 4px; }
    .folder-header {
      display: flex; align-items: center; gap: 6px; padding: 3px 6px;
      border-radius: 4px; cursor: pointer; user-select: none;
    }
    .folder-header:hover { background: var(--bg-tertiary); }
    .folder-toggle { font-size: 9px; color: var(--text-muted); width: 10px; text-align: center; }
    .folder-name { font-size: 11px; font-weight: 600; color: var(--text-secondary); }
    .folder-count { font-size: 10px; color: var(--text-muted); }
    .folder-btns {
      display: flex; gap: 2px; margin-left: 4px; opacity: 0; transition: opacity 0.15s;
    }
    .folder-header:hover .folder-btns { opacity: 1; }

    .contract-row {
      display: flex; align-items: center; gap: 8px; padding: 4px 8px 4px 24px;
    }
    .contract-row.discard { opacity: 0.3; }
    .contract-name { font-weight: 500; color: var(--text-secondary); white-space: nowrap; }
    .contract-name.discard { text-decoration: line-through; color: var(--text-muted); }
    .contract-file { font-size: 10px; color: var(--text-muted); }

    .cls-group { display: flex; gap: 2px; background: var(--bg-tertiary); border-radius: 4px; padding: 2px; }
    .cls-btn {
      padding: 2px 6px; font-size: 9px; font-weight: 600; border: 1px solid transparent;
      border-radius: 3px; cursor: pointer; background: none; color: var(--text-muted);
      transition: all 0.15s; font-family: var(--font-sans);
    }
    .cls-btn:hover { color: var(--text-secondary); }

    /* Relate */
    .relate-layout { display: flex; gap: 16px; }
    .relate-left { width: 180px; flex-shrink: 0; }
    .relate-right { flex: 1; min-width: 0; }
    .relate-form { display: flex; align-items: flex-end; gap: 6px; flex-wrap: wrap; margin-bottom: 12px; }
    .form-field label { display: block; font-size: 10px; color: var(--text-muted); margin-bottom: 2px; }
    .form-field select, .form-field input {
      padding: 3px 6px; font-size: 11px; background: var(--bg-tertiary);
      border: 1px solid var(--border); border-radius: 4px; color: var(--text-primary);
      font-family: var(--font-sans); outline: none;
    }
    .form-field select:focus, .form-field input:focus { border-color: var(--accent); }

    .rel-row {
      display: flex; align-items: center; gap: 6px; padding: 4px 8px;
      background: var(--bg-tertiary); border-radius: 4px; margin-bottom: 3px; font-size: 11px;
    }
    .rel-badge { font-size: 10px; padding: 1px 4px; border-radius: 3px; background: var(--bg-secondary); color: var(--text-muted); }
    .rel-remove { cursor: pointer; color: var(--text-muted); margin-left: auto; }
    .rel-remove:hover { color: var(--red); }

    .deploy-order { display: flex; flex-wrap: wrap; gap: 4px; margin-top: 8px; }
    .deploy-badge {
      font-size: 10px; padding: 2px 8px; border-radius: 4px;
      background: var(--bg-tertiary); color: var(--text-secondary);
    }
    .deploy-badge.cycle { color: var(--yellow); background: rgba(224,175,104,0.12); }

    /* Configure */
    .config-layout { display: flex; height: 100%; }
    .config-left {
      width: 200px; flex-shrink: 0; border-right: 1px solid var(--border);
      overflow-y: auto; padding: 8px;
    }
    .config-right { flex: 1; overflow-y: auto; padding: 12px 16px; }
    .config-contract-btn {
      display: flex; align-items: center; gap: 6px; width: 100%; text-align: left;
      padding: 4px 8px; border: none; background: none; color: var(--text-secondary);
      font-size: 11px; cursor: pointer; border-radius: 4px; font-family: var(--font-sans);
    }
    .config-contract-btn:hover { background: var(--bg-tertiary); }
    .config-contract-btn.active { background: var(--bg-tertiary); color: var(--accent); }
    .config-progress { font-size: 10px; color: var(--text-muted); margin-left: auto; }
    .config-progress.done { color: var(--green); }
    .config-progress.partial { color: var(--yellow); }

    .param-section { margin-bottom: 16px; }
    .param-section-title { font-size: 11px; font-weight: 600; color: var(--text-muted); margin-bottom: 6px; }

    .param-row {
      display: flex; align-items: center; gap: 8px; padding: 4px 0;
      border-bottom: 1px solid rgba(255,255,255,0.04);
    }
    .param-name { font-size: 11px; color: var(--text-secondary); min-width: 100px; }
    .param-type { font-size: 10px; color: var(--text-muted); min-width: 80px; }
    .param-source-select {
      flex: 1; padding: 3px 6px; font-size: 11px; background: var(--bg-tertiary);
      border: 1px solid var(--border); border-radius: 4px; color: var(--text-primary);
      font-family: var(--font-sans); outline: none;
    }
    .param-value-input {
      width: 120px; padding: 3px 6px; font-size: 11px; background: var(--bg-tertiary);
      border: 1px solid var(--border); border-radius: 4px; color: var(--text-primary);
      font-family: var(--font-sans); outline: none;
    }

    /* Dictionary */
    .dict-section { margin-top: 12px; padding-top: 12px; border-top: 1px solid var(--border); }
    .dict-title { font-size: 11px; font-weight: 600; color: var(--text-muted); margin-bottom: 6px; }
    .dict-row { display: flex; align-items: center; gap: 6px; margin-bottom: 4px; }
    .dict-row input {
      padding: 3px 6px; font-size: 11px; background: var(--bg-tertiary);
      border: 1px solid var(--border); border-radius: 4px; color: var(--text-primary);
      font-family: var(--font-sans); outline: none;
    }
    .dict-remove { cursor: pointer; color: var(--text-muted); font-size: 10px; }
    .dict-remove:hover { color: var(--red); }

    .add-btn {
      padding: 3px 10px; font-size: 10px; border: 1px solid var(--border);
      border-radius: 4px; background: var(--bg-tertiary); color: var(--text-secondary);
      cursor: pointer; font-family: var(--font-sans);
    }
    .add-btn:hover { background: var(--bg-secondary); }
    .add-btn:disabled { opacity: 0.3; cursor: not-allowed; }

    /* Export */
    .export-header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 8px; }
    .export-meta { font-size: 10px; color: var(--text-muted); margin-left: 8px; }
    .download-btn {
      padding: 4px 12px; font-size: 11px; font-weight: 500;
      background: var(--bg-tertiary); border: 1px solid var(--border); border-radius: 4px;
      color: var(--text-primary); cursor: pointer; font-family: var(--font-sans);
    }
    .download-btn:hover { background: var(--bg-secondary); }
    .json-preview {
      flex: 1; overflow: auto; background: var(--bg-primary);
      border: 1px solid var(--border); border-radius: 4px; padding: 12px;
      font-family: var(--font-mono); font-size: 11px; color: var(--text-secondary);
      line-height: 1.5; white-space: pre;
    }

    .kind-badge {
      font-size: 9px; font-weight: 600; padding: 1px 4px; border-radius: 3px;
      margin-left: 4px; vertical-align: middle;
    }
    .kind-interface { color: var(--blue); background: rgba(122,162,247,0.15); }
    .kind-library { color: var(--magenta); background: rgba(187,154,247,0.15); }
    .kind-abstract { color: var(--yellow); background: rgba(224,175,104,0.15); }

    .section-label { font-size: 10px; color: var(--text-muted); font-weight: 600; margin-bottom: 4px; }
    .empty { font-size: 11px; color: var(--text-muted); font-style: italic; padding: 8px 0; }
    .warn-banner {
      font-size: 11px; color: var(--yellow); padding: 4px 8px; border-radius: 4px;
      background: rgba(224,175,104,0.1); border: 1px solid rgba(224,175,104,0.25);
      margin-bottom: 8px;
    }
  `;

  @property({ type: Array }) contracts: ContractInfo[] = [];
  @property({ type: Object }) analysisMap: Map<string, AnalysisResult> = new Map();
  @property({ type: Object }) externalConfig: SetupConfig | null = null;
  @property({ type: Boolean }) aiSetupRunning = false;
  @property({ type: String }) aiSetupStatus = '';

  @state() private step: ScopeStep = 'classify';
  @state() private config: SetupConfig = { contracts: {}, relations: [], assets: [], actors: [] };
  @state() private search = '';
  @state() private collapsedFolders = new Set<string>();

  // Relate state
  @state() private newRelSource = '';
  @state() private newRelTarget = '';
  @state() private newRelCardinality: '1:1' | '1:N' | 'N:M' = '1:1';
  @state() private newRelType: 'calls' | 'reads' | 'writes' | 'inherits' | 'creates' = 'calls';
  @state() private newRelLabel = '';

  // Configure state
  @state() private selectedConfigContract: string | null = null;
  @state() private scopingMessage = '';
  @state() private showAutoSetup = false;

  connectedCallback() {
    super.connectedCallback();
    this.loadFromStorage();
  }

  private loadFromStorage() {
    try {
      const saved = localStorage.getItem('scope-config');
      if (saved) this.config = JSON.parse(saved);
    } catch { /* ignore */ }
  }

  updated(changed: Map<string, unknown>) {
    if (changed.has('externalConfig') && this.externalConfig) {
      this.config = this.externalConfig;
      this.saveToStorage();
    }
  }

  private dispatchAutoSetup() {
    this.dispatchEvent(new CustomEvent('run-auto-setup', {
      bubbles: true, composed: true,
      detail: { scopingMessage: this.scopingMessage },
    }));
    this.showAutoSetup = false;
  }

  private saveToStorage() {
    try { localStorage.setItem('scope-config', JSON.stringify(this.config)); } catch { /* ignore */ }
    this.dispatchEvent(new CustomEvent('scope-config-changed', {
      detail: { config: this.config },
      bubbles: true, composed: true,
    }));
  }

  private updateConfig(patch: Partial<SetupConfig>) {
    this.config = { ...this.config, ...patch };
    this.saveToStorage();
  }

  // ── Computed ──

  private get pathPrefix(): string {
    return commonPathPrefix(this.scopeContracts.map(c => c.sourceFile));
  }

  /** Contracts eligible for scope config (no libraries — they're inlined) */
  private get scopeContracts(): ContractInfo[] {
    return this.contracts.filter(c => c.kind.toLowerCase() !== 'library');
  }

  private get filteredContracts(): ContractInfo[] {
    const base = this.scopeContracts;
    if (!this.search.trim()) return base;
    const q = this.search.toLowerCase();
    return base.filter(c =>
      c.name.toLowerCase().includes(q) || c.sourceFile.toLowerCase().includes(q));
  }

  private get folderGroups(): { folder: string; contracts: ContractInfo[] }[] {
    const map = new Map<string, ContractInfo[]>();
    for (const c of this.filteredContracts) {
      const folder = topFolder(c.sourceFile, this.pathPrefix);
      if (!map.has(folder)) map.set(folder, []);
      map.get(folder)!.push(c);
    }
    return Array.from(map.entries()).map(([folder, contracts]) => ({ folder, contracts }));
  }

  private get nonDiscardContracts(): ContractInfo[] {
    return this.scopeContracts.filter(c => {
      const cls = this.config.contracts[c.name]?.classification ?? this.defaultClassification(c);
      return cls !== 'discard';
    });
  }

  private get contractNames(): string[] {
    return this.nonDiscardContracts.map(c => c.name);
  }

  private get deploymentInfo(): { sorted: string[]; cycles: string[] } {
    return topoSort(this.contractNames, this.config.relations);
  }

  private get classifiedCount(): number {
    return Object.keys(this.config.contracts).length;
  }

  // ── Render ──

  render() {
    const steps: { key: ScopeStep; label: string }[] = [
      { key: 'classify', label: '1. Classify' },
      { key: 'relate', label: '2. Relate' },
      { key: 'configure', label: '3. Configure' },
      { key: 'export', label: '4. Export' },
    ];

    return html`
      <div class="step-strip">
        ${steps.map(s => html`
          <button class="step-btn ${this.step === s.key ? 'active' : ''}"
            @click=${() => { this.step = s.key; }}>${s.label}</button>
        `)}
        <span class="step-spacer"></span>
        <button class="ai-setup-btn ${this.aiSetupRunning ? 'running' : ''}"
          @click=${() => { if (!this.aiSetupRunning) this.showAutoSetup = !this.showAutoSetup; }}>
          ${this.aiSetupRunning ? 'AI Running...' : this.showAutoSetup ? 'Close AI Setup' : 'AI Auto-Setup'}
        </button>
        <span class="step-summary">${this.classifiedCount}/${this.scopeContracts.length} classified</span>
      </div>
      ${this.aiSetupRunning ? html`
        <div class="ai-progress">
          <div class="ai-spinner"></div>
          <span class="ai-progress-text">${this.aiSetupStatus || 'AI is analyzing contracts...'}</span>
        </div>
      ` : this.aiSetupStatus && this.aiSetupStatus.startsWith('Error') ? html`
        <div class="ai-error">${this.aiSetupStatus}</div>
      ` : nothing}
      ${this.showAutoSetup && !this.aiSetupRunning ? html`
        <div class="ai-setup-panel">
          <label>Describe the audit scope (which contracts to focus on, what to test):</label>
          <textarea placeholder="e.g. Focus on BorrowStrategy and LendingPool. Mock all oracle dependencies. Discard test files."
            .value=${this.scopingMessage}
            @input=${(e: Event) => this.scopingMessage = (e.target as HTMLTextAreaElement).value}
          ></textarea>
          <div class="ai-setup-actions">
            <button class="ai-run-btn"
              ?disabled=${!this.scopingMessage.trim()}
              @click=${this.dispatchAutoSetup}>Run AI Setup</button>
            <button class="ai-cancel-btn" @click=${() => this.showAutoSetup = false}>Cancel</button>
          </div>
        </div>
      ` : nothing}
      <div class="content" style="${this.step === 'configure' ? 'padding:0;overflow:hidden;' : ''}">${''}
        ${this.step === 'classify' ? this.renderClassify()
        : this.step === 'relate' ? this.renderRelate()
        : this.step === 'configure' ? this.renderConfigure()
        : this.renderExport()}
      </div>
    `;
  }

  // ── Step 1: Classify ──

  private renderClassify() {
    const activeCount = this.nonDiscardContracts.length;
    return html`
      <div class="classify-header">
        <span style="color:var(--text-muted)">${activeCount} of ${this.scopeContracts.length} active</span>
        <span class="step-spacer"></span>
        <input type="text" placeholder="Filter contracts..."
          .value=${this.search}
          @input=${(e: InputEvent) => { this.search = (e.target as HTMLInputElement).value; }}
        />
      </div>
      ${this.folderGroups.map(g => this.renderFolderGroup(g))}
    `;
  }

  private renderFolderGroup(g: { folder: string; contracts: ContractInfo[] }) {
    const collapsed = this.collapsedFolders.has(g.folder);
    const activeInFolder = g.contracts.filter(c => {
      const cls = this.config.contracts[c.name]?.classification ?? 'full';
      return cls !== 'discard';
    }).length;

    return html`
      <div class="folder-group">
        <div class="folder-header" @click=${() => this.toggleFolder(g.folder)}>
          <span class="folder-toggle">${collapsed ? '\u25B6' : '\u25BC'}</span>
          <span class="folder-name">${g.folder}/</span>
          <span class="folder-count">${activeInFolder}/${g.contracts.length}</span>
          <div class="folder-btns">
            ${CLASSIFICATIONS.map(cls => html`
              <button class="cls-btn" @click=${(e: Event) => { e.stopPropagation(); this.classifyFolder(g.folder, cls); }}
                style="${this.folderDominant(g.contracts) === cls ? CLASS_COLORS[cls] : ''}"
              >${cls.toUpperCase()}</button>
            `)}
          </div>
        </div>
        ${!collapsed ? g.contracts.map(c => this.renderContractRow(c)) : nothing}
      </div>
    `;
  }

  private renderContractRow(c: ContractInfo) {
    const cls = this.config.contracts[c.name]?.classification ?? this.defaultClassification(c);
    const isDiscard = cls === 'discard';
    const relPath = c.sourceFile.startsWith(this.pathPrefix) ? c.sourceFile.slice(this.pathPrefix.length) : c.sourceFile;
    const isInterface = c.kind.toLowerCase() === 'interface';
    const isLibrary = c.kind.toLowerCase() === 'library';
    const isAbstract = c.isAbstract;
    // Interfaces can only be mock or discard; abstract contracts are always discard
    const allowedCls = isAbstract ? ['discard'] as ContractClassification[]
      : isInterface ? ['mock', 'discard'] as ContractClassification[]
      : CLASSIFICATIONS;

    return html`
      <div class="contract-row ${isDiscard ? 'discard' : ''}">
        <span class="contract-name ${isDiscard ? 'discard' : ''}">${c.name}</span>
        ${isInterface ? html`<span class="kind-badge kind-interface">IFACE</span>` : nothing}
        ${isLibrary ? html`<span class="kind-badge kind-library">LIB</span>` : nothing}
        ${isAbstract ? html`<span class="kind-badge kind-abstract">ABSTRACT</span>` : nothing}
        <span class="contract-file">${relPath}</span>
        <span class="step-spacer"></span>
        <div class="cls-group">
          ${allowedCls.map(cl => html`
            <button class="cls-btn"
              style="${cls === cl ? CLASS_COLORS[cl] : ''}"
              @click=${() => this.setClassification(c.name, cl)}
            >${cl.toUpperCase()}</button>
          `)}
        </div>
      </div>
    `;
  }

  private toggleFolder(folder: string) {
    const next = new Set(this.collapsedFolders);
    if (next.has(folder)) next.delete(folder);
    else next.add(folder);
    this.collapsedFolders = next;
  }

  private folderDominant(contracts: ContractInfo[]): ContractClassification | null {
    const classes = new Set(contracts.map(c => this.config.contracts[c.name]?.classification ?? 'full'));
    return classes.size === 1 ? [...classes][0] : null;
  }

  /** Default classification based on contract kind */
  private defaultClassification(c: ContractInfo): ContractClassification {
    if (c.isAbstract) return 'discard';
    if (c.kind.toLowerCase() === 'interface') return 'discard';
    return 'full';
  }

  /** Allowed classifications for a given contract */
  private allowedClassifications(c: ContractInfo): ContractClassification[] {
    if (c.isAbstract) return ['discard'];
    if (c.kind.toLowerCase() === 'interface') return ['mock', 'discard'];
    return CLASSIFICATIONS;
  }

  private setClassification(name: string, classification: ContractClassification) {
    const existing = this.config.contracts[name] ?? { classification: 'full', constructorArgs: {}, storageSlots: {} };
    this.updateConfig({
      contracts: { ...this.config.contracts, [name]: { ...existing, classification } },
    });
  }

  private classifyFolder(folder: string, cls: ContractClassification) {
    const inFolder = this.scopeContracts.filter(c => topFolder(c.sourceFile, this.pathPrefix) === folder);
    const updated = { ...this.config.contracts };
    for (const c of inFolder) {
      // Respect per-contract restrictions
      const allowed = this.allowedClassifications(c);
      const effectiveCls = allowed.includes(cls) ? cls : allowed[allowed.length - 1];
      const existing = updated[c.name] ?? { classification: 'full', constructorArgs: {}, storageSlots: {} };
      updated[c.name] = { ...existing, classification: effectiveCls };
    }
    this.updateConfig({ contracts: updated });
  }

  // ── Step 2: Relate ──

  private renderRelate() {
    const { sorted, cycles } = this.deploymentInfo;

    return html`
      <div class="relate-layout">
        <div class="relate-left">
          <div class="section-label">Contracts (${this.contractNames.length})</div>
          ${this.nonDiscardContracts.map(c => html`
            <div style="font-size:11px;color:var(--text-secondary);padding:3px 8px;background:var(--bg-tertiary);border-radius:4px;margin-bottom:2px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">${c.name}</div>
          `)}
        </div>
        <div class="relate-right">
          <div class="relate-form">
            <div class="form-field">
              <label>Source</label>
              <select .value=${this.newRelSource} @change=${(e: Event) => { this.newRelSource = (e.target as HTMLSelectElement).value; }}>
                <option value="">--</option>
                ${this.contractNames.map(n => html`<option value=${n}>${n}</option>`)}
              </select>
            </div>
            <span style="color:var(--text-muted);padding-bottom:4px;">\u2192</span>
            <div class="form-field">
              <label>Target</label>
              <select .value=${this.newRelTarget} @change=${(e: Event) => { this.newRelTarget = (e.target as HTMLSelectElement).value; }}>
                <option value="">--</option>
                ${this.contractNames.map(n => html`<option value=${n}>${n}</option>`)}
              </select>
            </div>
            <div class="form-field">
              <label>Cardinality</label>
              <select .value=${this.newRelCardinality} @change=${(e: Event) => { this.newRelCardinality = (e.target as HTMLSelectElement).value as any; }}>
                ${CARDINALITIES.map(c => html`<option value=${c}>${c}</option>`)}
              </select>
            </div>
            <div class="form-field">
              <label>Type</label>
              <select .value=${this.newRelType} @change=${(e: Event) => { this.newRelType = (e.target as HTMLSelectElement).value as any; }}>
                ${RELATION_TYPES.map(t => html`<option value=${t}>${t}</option>`)}
              </select>
            </div>
            <div class="form-field">
              <label>Label</label>
              <input type="text" placeholder="optional" style="width:80px"
                .value=${this.newRelLabel}
                @input=${(e: InputEvent) => { this.newRelLabel = (e.target as HTMLInputElement).value; }}
              />
            </div>
            <button class="add-btn"
              ?disabled=${!this.newRelSource || !this.newRelTarget || this.newRelSource === this.newRelTarget}
              @click=${this.addRelation}
            >Add</button>
          </div>

          <div class="section-label">Relations (${this.config.relations.length})</div>
          ${this.config.relations.length === 0 ? html`<div class="empty">No relations defined</div>` : nothing}
          ${this.config.relations.map(r => html`
            <div class="rel-row">
              <span style="color:var(--text-secondary)">${r.source}</span>
              <span style="color:var(--text-muted)">\u2192</span>
              <span style="color:var(--text-secondary)">${r.target}</span>
              <span class="rel-badge">${r.cardinality}</span>
              <span class="rel-badge">${r.relationType}</span>
              ${r.label ? html`<span style="color:var(--text-muted);font-style:italic">${r.label}</span>` : nothing}
              <span class="rel-remove" @click=${() => this.removeRelation(r.id)}>\u00D7</span>
            </div>
          `)}

          <div style="margin-top:12px;padding-top:8px;border-top:1px solid var(--border)">
            <div class="section-label">Deployment Order (derived)</div>
            ${cycles.length > 0 ? html`<div class="warn-banner">Circular dependency: ${cycles.join(', ')}</div>` : nothing}
            <div class="deploy-order">
              ${sorted.map((name, i) => html`
                <span class="deploy-badge ${cycles.includes(name) ? 'cycle' : ''}">${i + 1}. ${name}</span>
              `)}
            </div>
          </div>
        </div>
      </div>
    `;
  }

  private addRelation() {
    if (!this.newRelSource || !this.newRelTarget || this.newRelSource === this.newRelTarget) return;
    const rel: ContractRelation = {
      id: uid(),
      source: this.newRelSource,
      target: this.newRelTarget,
      cardinality: this.newRelCardinality,
      relationType: this.newRelType,
      ...(this.newRelLabel.trim() ? { label: this.newRelLabel.trim() } : {}),
    };
    this.updateConfig({ relations: [...this.config.relations, rel] });
    this.newRelLabel = '';
  }

  private removeRelation(id: string) {
    this.updateConfig({ relations: this.config.relations.filter(r => r.id !== id) });
  }

  // ── Step 3: Configure ──

  private renderConfigure() {
    const fullMock = this.scopeContracts.filter(c => {
      // Exclude interfaces (only mock-as-interface, not configurable) and abstract
      if (c.isAbstract) return false;
      if (c.kind.toLowerCase() === 'interface') return false;
      const cls = this.config.contracts[c.name]?.classification ?? this.defaultClassification(c);
      return cls === 'full' || cls === 'mock';
    });

    const active = fullMock.find(c => c.name === this.selectedConfigContract);
    const setup: ContractSetup | null = this.selectedConfigContract
      ? (this.config.contracts[this.selectedConfigContract] ?? { classification: 'full', constructorArgs: {}, storageSlots: {} })
      : null;

    return html`
      <div class="config-layout">
        <div class="config-left">
          <div class="section-label" style="padding:4px 0">Contracts (${fullMock.length})</div>
          ${fullMock.map(c => {
            const s = this.config.contracts[c.name];
            const ctorCount = c.functions.find(f => f.isConstructor)?.params.length ?? 0;
            const stateCount = c.stateVars.filter(v => v.mutability === 'mutable').length;
            const total = ctorCount + stateCount;
            const configured = s ? Object.values(s.constructorArgs).filter(Boolean).length + Object.values(s.storageSlots).filter(Boolean).length : 0;
            return html`
              <button class="config-contract-btn ${this.selectedConfigContract === c.name ? 'active' : ''}"
                @click=${() => { this.selectedConfigContract = c.name; }}>
                <span style="flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${c.name}</span>
                ${total > 0 ? html`<span class="config-progress ${configured === total ? 'done' : configured > 0 ? 'partial' : ''}">${configured}/${total}</span>` : nothing}
              </button>
            `;
          })}
        </div>
        <div class="config-right">
          ${!this.selectedConfigContract ? html`<div class="empty" style="text-align:center;padding-top:40px">Select a contract to configure</div>` : nothing}
          ${active && setup ? this.renderContractConfig(active, setup) : nothing}
        </div>
      </div>
    `;
  }

  private renderContractConfig(c: ContractInfo, setup: ContractSetup) {
    const ctor = c.functions.find(f => f.isConstructor);
    const mutableVars = c.stateVars.filter(v => v.mutability === 'mutable');

    return html`
      <div style="font-size:13px;font-weight:600;color:var(--text-primary);margin-bottom:12px;">
        ${c.name}
        <span class="cls-btn" style="${CLASS_COLORS[setup.classification]};margin-left:8px">${setup.classification.toUpperCase()}</span>
      </div>

      ${ctor && ctor.params.length > 0 ? html`
        <div class="param-section">
          <div class="param-section-title">Constructor Parameters</div>
          ${ctor.params.map(p => this.renderParamRow(c.name, p.name, p.typeString, setup.constructorArgs[p.name] ?? null, 'ctor'))}
        </div>
      ` : html`<div class="empty">No constructor parameters</div>`}

      ${mutableVars.length > 0 ? html`
        <div class="param-section" style="border-top:1px solid var(--border);padding-top:12px;">
          <div class="param-section-title">Storage Slots (${mutableVars.length})</div>
          ${mutableVars.map(v => this.renderParamRow(c.name, v.name, v.typeString, setup.storageSlots[v.name] ?? null, 'slot'))}
        </div>
      ` : nothing}

      ${this.renderDictionary()}
    `;
  }

  private renderParamRow(contractName: string, paramName: string, typeStr: string, current: ParamValueSource | null, target: 'ctor' | 'slot') {
    const sourceKind = current?.kind ?? '';

    return html`
      <div class="param-row">
        <span class="param-name">${paramName}</span>
        <span class="param-type">${typeStr}</span>
        <select class="param-source-select"
          .value=${sourceKind}
          @change=${(e: Event) => this.onParamSourceChange(contractName, paramName, (e.target as HTMLSelectElement).value, target)}>
          <option value="">-- not set --</option>
          <option value="concrete">Concrete value</option>
          <option value="asset">Asset</option>
          <option value="actor">Actor</option>
          <option value="contractAddress">Contract address</option>
          <option value="constant">Constant</option>
          <option value="viewFunction">View function</option>
        </select>
        ${current?.kind === 'concrete' ? html`
          <input class="param-value-input" type="text" placeholder="value"
            .value=${current.value}
            @input=${(e: InputEvent) => this.setParamConcrete(contractName, paramName, (e.target as HTMLInputElement).value, target)}
          />
        ` : nothing}
        ${current?.kind === 'asset' ? html`
          <select class="param-source-select" style="max-width:150px"
            .value=${(current as any).assetId ?? ''}
            @change=${(e: Event) => this.setParam(contractName, paramName, { kind: 'asset', assetId: (e.target as HTMLSelectElement).value }, target)}>
            <option value="">--</option>
            <option value="all">Any asset</option>
            ${this.config.assets.map(a => html`<option value=${a.id}>${a.name || a.id}</option>`)}
          </select>
        ` : nothing}
        ${current?.kind === 'actor' ? html`
          <select class="param-source-select" style="max-width:150px"
            .value=${(current as any).actorId ?? ''}
            @change=${(e: Event) => this.setParam(contractName, paramName, { kind: 'actor', actorId: (e.target as HTMLSelectElement).value }, target)}>
            <option value="">--</option>
            <option value="all">Any actor</option>
            ${this.config.actors.map(a => html`<option value=${a.id}>${a.name || a.id}</option>`)}
          </select>
        ` : nothing}
        ${current?.kind === 'contractAddress' ? html`
          <select class="param-source-select" style="max-width:150px"
            .value=${(current as any).contractName ?? ''}
            @change=${(e: Event) => this.setParam(contractName, paramName, { kind: 'contractAddress', contractName: (e.target as HTMLSelectElement).value }, target)}>
            <option value="">--</option>
            ${this.contractNames.map(n => html`<option value=${n}>${n}</option>`)}
          </select>
        ` : nothing}
        ${current?.kind === 'constant' ? html`
          <select class="param-source-select" style="max-width:200px"
            .value=${current ? `${(current as any).contractName}.${(current as any).varName}` : ''}
            @change=${(e: Event) => { const [cn, vn] = (e.target as HTMLSelectElement).value.split('.'); this.setParam(contractName, paramName, { kind: 'constant', contractName: cn, varName: vn }, target); }}>
            <option value="">--</option>
            ${this.getConstants().map(c => html`<option value="${c.contractName}.${c.varName}">${c.contractName}.${c.varName}</option>`)}
          </select>
        ` : nothing}
        ${current?.kind === 'viewFunction' ? html`
          <select class="param-source-select" style="max-width:200px"
            .value=${current ? `${(current as any).contractName}.${(current as any).functionName}` : ''}
            @change=${(e: Event) => { const [cn, fn] = (e.target as HTMLSelectElement).value.split('.'); this.setParam(contractName, paramName, { kind: 'viewFunction', contractName: cn, functionName: fn }, target); }}>
            <option value="">--</option>
            ${this.getViewFunctions().map(vf => html`<option value="${vf.contractName}.${vf.functionName}">${vf.contractName}.${vf.functionName}()</option>`)}
          </select>
        ` : nothing}
      </div>
    `;
  }

  private onParamSourceChange(contractName: string, paramName: string, kind: string, target: 'ctor' | 'slot') {
    if (!kind) {
      this.setParam(contractName, paramName, null, target);
      return;
    }
    const defaults: Record<string, ParamValueSource> = {
      concrete: { kind: 'concrete', value: '' },
      asset: { kind: 'asset', assetId: '' },
      actor: { kind: 'actor', actorId: '' },
      contractAddress: { kind: 'contractAddress', contractName: '' },
      relatedContract: { kind: 'relatedContract' },
      constant: { kind: 'constant', contractName: '', varName: '' },
      viewFunction: { kind: 'viewFunction', contractName: '', functionName: '' },
    };
    this.setParam(contractName, paramName, defaults[kind] ?? null, target);
  }

  private setParam(contractName: string, paramName: string, source: ParamValueSource | null, target: 'ctor' | 'slot') {
    const existing = this.config.contracts[contractName] ?? { classification: 'full' as const, constructorArgs: {}, storageSlots: {} };
    if (target === 'ctor') {
      this.updateConfig({
        contracts: { ...this.config.contracts, [contractName]: { ...existing, constructorArgs: { ...existing.constructorArgs, [paramName]: source } } },
      });
    } else {
      this.updateConfig({
        contracts: { ...this.config.contracts, [contractName]: { ...existing, storageSlots: { ...existing.storageSlots, [paramName]: source } } },
      });
    }
  }

  private setParamConcrete(contractName: string, paramName: string, value: string, target: 'ctor' | 'slot') {
    this.setParam(contractName, paramName, { kind: 'concrete', value }, target);
  }

  private getConstants(): { contractName: string; varName: string }[] {
    const result: { contractName: string; varName: string }[] = [];
    for (const c of this.scopeContracts) {
      for (const v of c.stateVars) {
        if (v.mutability === 'constant' || v.mutability === 'immutable') {
          result.push({ contractName: c.name, varName: v.name });
        }
      }
    }
    return result;
  }

  private getViewFunctions(): { contractName: string; functionName: string }[] {
    const result: { contractName: string; functionName: string }[] = [];
    for (const c of this.scopeContracts) {
      for (const f of c.functions) {
        if ((f.stateMutability === 'view' || f.stateMutability === 'pure') && f.params.length === 0) {
          result.push({ contractName: c.name, functionName: f.name });
        }
      }
    }
    return result;
  }

  // ── Dictionary ──

  private renderDictionary() {
    return html`
      <div class="dict-section">
        <div class="dict-title">Dictionary</div>

        <div style="margin-bottom:12px">
          <div class="section-label">Assets (${this.config.assets.length})</div>
          ${this.config.assets.map(a => html`
            <div class="dict-row">
              <input type="text" placeholder="Name" style="width:100px" .value=${a.name}
                @input=${(e: InputEvent) => this.updateAsset(a.id, { name: (e.target as HTMLInputElement).value })} />
              <input type="number" placeholder="Decimals" style="width:60px" .value=${String(a.decimals)}
                @input=${(e: InputEvent) => this.updateAsset(a.id, { decimals: parseInt((e.target as HTMLInputElement).value) || 0 })} />
              <input type="text" placeholder="Role" style="width:80px" .value=${a.role}
                @input=${(e: InputEvent) => this.updateAsset(a.id, { role: (e.target as HTMLInputElement).value })} />
              <span class="dict-remove" @click=${() => this.removeAsset(a.id)}>\u00D7</span>
            </div>
          `)}
          <button class="add-btn" @click=${this.addAsset}>+ Asset</button>
        </div>

        <div>
          <div class="section-label">Actors (${this.config.actors.length})</div>
          ${this.config.actors.map(a => html`
            <div class="dict-row">
              <input type="text" placeholder="Name" style="width:150px" .value=${a.name}
                @input=${(e: InputEvent) => this.updateActor(a.id, { name: (e.target as HTMLInputElement).value })} />
              <span class="dict-remove" @click=${() => this.removeActor(a.id)}>\u00D7</span>
            </div>
          `)}
          <button class="add-btn" @click=${this.addActor}>+ Actor</button>
        </div>
      </div>
    `;
  }

  private addAsset() {
    this.updateConfig({ assets: [...this.config.assets, { id: uid(), name: '', decimals: 18, role: '' }] });
  }
  private removeAsset(id: string) {
    this.updateConfig({ assets: this.config.assets.filter(a => a.id !== id) });
  }
  private updateAsset(id: string, patch: Partial<AssetEntry>) {
    this.updateConfig({ assets: this.config.assets.map(a => a.id === id ? { ...a, ...patch } : a) });
  }
  private addActor() {
    this.updateConfig({ actors: [...this.config.actors, { id: uid(), name: '' }] });
  }
  private removeActor(id: string) {
    this.updateConfig({ actors: this.config.actors.filter(a => a.id !== id) });
  }
  private updateActor(id: string, patch: Partial<ActorEntry>) {
    this.updateConfig({ actors: this.config.actors.map(a => a.id === id ? { ...a, ...patch } : a) });
  }

  // ── Step 4: Export ──

  private renderExport() {
    const spec = exportSetupConfigSpec(this.config, this.scopeContracts);
    const json = JSON.stringify(spec, null, 2);

    return html`
      <div style="display:flex;flex-direction:column;height:100%;">
        <div class="export-header">
          <div>
            <span style="font-size:13px;font-weight:600;color:var(--text-primary)">setup-config-spec.json</span>
            <span class="export-meta">
              ${Object.keys((spec as any).contracts || {}).length} contracts \u00B7 ${json.length.toLocaleString()} bytes
            </span>
          </div>
          <button class="download-btn" @click=${() => this.downloadSpec(json)}>
            \u2193 Download
          </button>
        </div>
        <pre class="json-preview">${json}</pre>
      </div>
    `;
  }

  private downloadSpec(json: string) {
    const blob = new Blob([json], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = 'setup-config-spec.json';
    a.click();
    URL.revokeObjectURL(url);
  }
}

// ── Topo sort helper ──

function topoSort(
  contractNames: string[],
  relations: ContractRelation[],
): { sorted: string[]; cycles: string[] } {
  const adj = new Map<string, string[]>();
  const inDeg = new Map<string, number>();
  for (const name of contractNames) { adj.set(name, []); inDeg.set(name, 0); }
  for (const rel of relations) {
    if (!adj.has(rel.source) || !adj.has(rel.target)) continue;
    adj.get(rel.source)!.push(rel.target);
    inDeg.set(rel.target, (inDeg.get(rel.target) || 0) + 1);
  }
  const queue: string[] = [];
  for (const [name, deg] of inDeg) { if (deg === 0) queue.push(name); }
  const sorted: string[] = [];
  while (queue.length > 0) {
    queue.sort();
    const node = queue.shift()!;
    sorted.push(node);
    for (const nb of adj.get(node) || []) {
      const nd = (inDeg.get(nb) || 1) - 1;
      inDeg.set(nb, nd);
      if (nd === 0) queue.push(nb);
    }
  }
  const cycles = contractNames.filter(n => !sorted.includes(n));
  return { sorted: [...sorted, ...cycles], cycles };
}
