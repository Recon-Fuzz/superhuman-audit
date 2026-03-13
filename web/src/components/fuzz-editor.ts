/**
 * Fuzz Editor — interactive Solidity harness editor with compiler feedback
 * and live fuzzing with real-time stats and line coverage.
 */
import { LitElement, html, css, nothing } from 'lit';
import { customElement, property, state } from 'lit/decorators.js';
import { compileWithDiagnostics, type CompileResult, type SolcDiagnostic } from '../lib/solc-diagnostics';

interface FuzzStatus {
  callCount: number;
  coveragePoints: number;
  corpusSize: number;
  maxValue: string;
  hasLoss: boolean;
  tests: any[];
  events: string[];
  running: boolean;
  elapsed: number;
}

@customElement('fuzz-editor')
export class FuzzEditor extends LitElement {
  static styles = css`
    :host {
      display: flex;
      flex-direction: column;
      height: 100%;
      background: var(--bg-primary);
      color: var(--text-primary);
    }

    /* ── Concern bar ── */
    .concern-bar {
      display: flex; align-items: center; gap: 8px;
      padding: 6px 12px; background: var(--bg-tertiary);
      border-bottom: 1px solid var(--border);
      font-size: 11px; flex-shrink: 0;
    }
    .concern-label { color: var(--text-secondary); }
    .concern-category {
      font-size: 9px; font-weight: 700; padding: 1px 5px; border-radius: 3px;
      text-transform: uppercase; background: var(--bg-secondary);
      color: var(--text-muted); font-family: var(--font-mono, monospace);
    }
    .concern-severity {
      font-size: 9px; font-weight: 700; padding: 1px 5px; border-radius: 3px;
      text-transform: uppercase;
    }
    .sev-Critical { background: #f85149; color: #fff; }
    .sev-High { background: #da3633; color: #fff; }
    .sev-Medium { background: #d29922; color: #fff; }
    .sev-Low { background: #388bfd; color: #fff; }

    /* ── Toolbar ── */
    .toolbar {
      display: flex; align-items: center; gap: 8px;
      padding: 8px 12px; background: var(--bg-secondary);
      border-bottom: 1px solid var(--border); flex-shrink: 0;
    }
    .toolbar-title {
      font-size: 12px; font-weight: 600; color: var(--text-primary);
      flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    }
    .toolbar-btn {
      font-size: 11px; padding: 4px 12px; border-radius: 4px;
      border: 1px solid var(--border); background: var(--bg-tertiary);
      color: var(--text-secondary); cursor: pointer;
      font-family: var(--font-sans); font-weight: 500; transition: all 0.15s;
    }
    .toolbar-btn:hover { border-color: var(--accent); color: var(--accent); }
    .toolbar-btn.primary { background: var(--accent); border-color: var(--accent); color: #fff; }
    .toolbar-btn.primary:hover { background: var(--accent-hover); }
    .toolbar-btn.stop { background: var(--red); border-color: var(--red); color: #fff; }
    .toolbar-btn.stop:hover { opacity: 0.9; }
    .toolbar-btn:disabled { opacity: 0.4; cursor: not-allowed; }

    .compile-status {
      font-size: 10px; padding: 2px 8px; border-radius: 3px;
      font-weight: 600; text-transform: uppercase;
    }
    .compile-status.ok { background: rgba(74,222,128,0.15); color: var(--green); }
    .compile-status.error { background: rgba(248,113,113,0.15); color: var(--red); }
    .compile-status.compiling { background: rgba(251,191,36,0.15); color: var(--yellow); }
    .compile-status.idle { background: var(--bg-tertiary); color: var(--text-muted); }

    .shortcut-hint { font-size: 10px; color: var(--text-muted); }

    .close-btn {
      font-size: 16px; width: 24px; height: 24px;
      display: flex; align-items: center; justify-content: center;
      border: none; background: transparent; color: var(--text-muted);
      cursor: pointer; border-radius: 3px; padding: 0;
    }
    .close-btn:hover { background: var(--bg-tertiary); color: var(--text-primary); }

    /* ── Editor ── */
    .editor-wrapper { flex: 1; display: flex; overflow: hidden; min-height: 0; }

    .gutter {
      width: 44px; flex-shrink: 0; background: var(--bg-secondary);
      border-right: 1px solid var(--border); overflow: hidden;
      user-select: none; padding-top: 8px;
    }
    .line-num {
      display: block; height: 19px; line-height: 19px;
      padding-right: 8px; text-align: right;
      font-family: var(--font-mono, monospace); font-size: 11px;
      color: var(--text-muted);
    }
    .line-num.error { color: var(--red); font-weight: 700; background: rgba(248,113,113,0.1); }
    .line-num.warning { color: var(--yellow); background: rgba(251,191,36,0.05); }
    .line-num.covered { background: rgba(74,222,128,0.12); color: var(--green); }
    .line-num.uncovered { background: rgba(248,113,113,0.06); color: var(--text-muted); }

    textarea {
      flex: 1; background: var(--bg-primary); color: var(--text-primary);
      font-family: var(--font-mono, monospace); font-size: 12px;
      line-height: 19px; padding: 8px 12px; border: none; outline: none;
      resize: none; tab-size: 4; white-space: pre; overflow: auto;
    }
    textarea::selection { background: rgba(108,92,231,0.3); }

    /* ── Status panel ── */
    .status-panel {
      flex-shrink: 0; border-top: 1px solid var(--border);
      background: var(--bg-secondary);
    }
    .status-phase-bar {
      display: flex; align-items: center; gap: 8px;
      padding: 6px 12px; font-size: 12px;
      border-bottom: 1px solid var(--border);
    }
    .phase-dot {
      width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0;
    }
    .phase-dot.compiling { background: var(--yellow); animation: blink 1s infinite; }
    .phase-dot.deploying { background: var(--cyan); animation: blink 1s infinite; }
    .phase-dot.running { background: var(--green); animation: blink 1.5s infinite; }
    .phase-dot.stopped { background: var(--text-muted); }
    .phase-dot.error { background: var(--red); }
    .phase-dot.idle { background: var(--text-muted); opacity: 0.3; }
    @keyframes blink { 0%, 100% { opacity: 1; } 50% { opacity: 0.3; } }

    .phase-text { color: var(--text-primary); font-weight: 500; }
    .phase-detail { color: var(--text-muted); font-size: 11px; margin-left: auto; }

    .stats-grid {
      display: grid; grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
      gap: 0; padding: 0;
    }
    .stat-cell {
      padding: 6px 12px;
      border-right: 1px solid var(--border);
      border-bottom: 1px solid var(--border);
    }
    .stat-cell:last-child { border-right: none; }
    .stat-cell-label {
      font-size: 9px; font-weight: 600; color: var(--text-muted);
      text-transform: uppercase; letter-spacing: 0.5px;
    }
    .stat-cell-value {
      font-size: 14px; font-weight: 700;
      font-family: var(--font-mono, monospace);
      color: var(--text-primary); margin-top: 1px;
    }
    .stat-cell-value.loss { color: var(--red); }
    .stat-cell-value.green { color: var(--green); }
    .stat-cell-value.muted { color: var(--text-muted); }

    .best-result {
      padding: 8px 12px;
      display: flex; align-items: center; gap: 10px;
    }
    .best-result.has-loss { background: rgba(248,81,73,0.06); }
    .best-result.no-loss { background: rgba(74,222,128,0.04); }
    .best-result-label {
      font-size: 10px; font-weight: 600; color: var(--text-muted);
      text-transform: uppercase; letter-spacing: 0.5px;
    }
    .best-result-value {
      font-size: 18px; font-weight: 700;
      font-family: var(--font-mono, monospace);
    }
    .best-result-value.red { color: var(--red); }
    .best-result-value.green { color: var(--green); }

    .status-error {
      padding: 6px 12px; font-size: 11px; color: var(--red);
      background: rgba(248,113,113,0.06);
    }

    /* ── Diagnostics ── */
    .diagnostics {
      flex-shrink: 0; max-height: 150px; overflow-y: auto;
      border-top: 1px solid var(--border); background: var(--bg-secondary);
    }
    .diagnostics-header {
      display: flex; align-items: center; gap: 6px;
      padding: 5px 12px; font-size: 11px; font-weight: 600;
      color: var(--text-muted); text-transform: uppercase;
      letter-spacing: 0.5px; border-bottom: 1px solid var(--border);
      cursor: pointer;
    }
    .diagnostics-header:hover { color: var(--text-secondary); }
    .diag-count {
      font-size: 10px; padding: 1px 6px; border-radius: 8px; font-weight: 700;
    }
    .diag-count.errors { background: rgba(248,113,113,0.2); color: var(--red); }
    .diag-count.warnings { background: rgba(251,191,36,0.15); color: var(--yellow); }
    .diag-item {
      padding: 3px 12px; font-size: 11px;
      font-family: var(--font-mono, monospace);
      line-height: 1.4; border-bottom: 1px solid var(--border);
      cursor: pointer;
    }
    .diag-item:hover { background: var(--bg-tertiary); }
    .diag-item.error { color: var(--red); }
    .diag-item.warning { color: var(--yellow); }
    .diag-loc { color: var(--text-muted); margin-right: 6px; }

    /* (loss display is now part of status panel) */
  `;

  @property({ type: String }) concernLabel = '';
  @property({ type: String }) concernCategory = '';
  @property({ type: String }) concernSeverity = '';
  @property({ type: String }) concernCheck = '';
  @property({ type: String }) concernOpText = '';
  @property({ type: String }) concernBound = '';
  @property({ type: String }) initialSource = '';

  @state() private source = '';
  @state() private compileStatus: 'idle' | 'compiling' | 'ok' | 'error' = 'idle';
  @state() private diagnostics: SolcDiagnostic[] = [];
  @state() private errorLines = new Set<number>();
  @state() private warningLines = new Set<number>();
  @state() private coveredLines = new Set<number>();
  @state() private executableLines = new Set<number>();
  @state() private showDiagnostics = true;
  @state() private lineCount = 1;
  @state() private lastCompileResult: CompileResult | null = null;

  // Fuzz state
  @state() private fuzzPhase: 'idle' | 'compiling' | 'deploying' | 'running' | 'stopped' | 'error' = 'idle';
  @state() private fuzzStatus: FuzzStatus | null = null;
  @state() private fuzzError = '';
  @state() private compiledContractName = '';

  private compileTimer: ReturnType<typeof setTimeout> | null = null;
  private textareaEl: HTMLTextAreaElement | null = null;
  private gutterEl: HTMLElement | null = null;
  private fuzzWorker: Worker | null = null;

  connectedCallback() {
    super.connectedCallback();
    this.source = this.initialSource;
    this.lineCount = (this.source.match(/\n/g) || []).length + 1;
    this.computeExecutableLines();
  }

  updated(changed: Map<string, unknown>) {
    if (changed.has('initialSource') && this.initialSource && !this.source) {
      this.source = this.initialSource;
      this.lineCount = (this.source.match(/\n/g) || []).length + 1;
      this.computeExecutableLines();
    }
  }

  firstUpdated() {
    this.textareaEl = this.renderRoot.querySelector('textarea');
    this.gutterEl = this.renderRoot.querySelector('.gutter');

    this.textareaEl?.addEventListener('scroll', () => {
      if (this.gutterEl && this.textareaEl) {
        this.gutterEl.scrollTop = this.textareaEl.scrollTop;
      }
    });

    if (this.source) this.compile();
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    this.stopFuzz();
    if (this.compileTimer) clearTimeout(this.compileTimer);
  }

  render() {
    const errorCount = this.diagnostics.filter(d => d.severity === 'error').length;
    const warningCount = this.diagnostics.filter(d => d.severity === 'warning').length;
    const isFuzzing = this.fuzzPhase === 'running' || this.fuzzPhase === 'compiling' || this.fuzzPhase === 'deploying';
    const s = this.fuzzStatus;

    return html`
      ${this.concernLabel ? html`
        <div class="concern-bar">
          <span class="concern-severity sev-${this.concernSeverity}">${this.concernSeverity}</span>
          <span class="concern-category">${this.concernCategory}</span>
          <span class="concern-label">${this.concernLabel}</span>
        </div>
      ` : nothing}

      <div class="toolbar">
        <span class="toolbar-title">Fuzz Harness Editor</span>

        ${errorCount > 0 && !isFuzzing ? html`
          <span class="compile-status error">${errorCount} Error${errorCount !== 1 ? 's' : ''}</span>
        ` : nothing}

        ${isFuzzing ? html`
          <button class="toolbar-btn stop" @click=${this.stopFuzz}>Stop</button>
        ` : html`
          <button class="toolbar-btn primary" @click=${this.startFuzz}>
            Run Fuzz
          </button>
        `}

        <span class="shortcut-hint">${navigator.platform.includes('Mac') ? '⌘' : 'Ctrl'}+Enter</span>
        <button class="close-btn" @click=${this.onClose} title="Close editor">x</button>
      </div>

      <div class="editor-wrapper">
        <div class="gutter">
          ${Array.from({ length: this.lineCount }, (_, i) => {
            const cls = this.errorLines.has(i) ? 'error'
              : this.warningLines.has(i) ? 'warning'
              : this.coveredLines.has(i) ? 'covered'
              : (this.fuzzPhase === 'running' && this.executableLines.has(i)) ? 'uncovered'
              : '';
            return html`<span class="line-num ${cls}">${i + 1}</span>`;
          })}
        </div>
        <div style="flex:1;display:flex;flex-direction:column;overflow:hidden;">
          <textarea
            .value=${this.source}
            @input=${this.onInput}
            @keydown=${this.onKeyDown}
            spellcheck="false" autocomplete="off" autocorrect="off" autocapitalize="off"
          ></textarea>
        </div>
      </div>

      ${this.diagnostics.length > 0 ? html`
        <div class="diagnostics">
          <div class="diagnostics-header" @click=${() => { this.showDiagnostics = !this.showDiagnostics; }}>
            Problems
            ${errorCount > 0 ? html`<span class="diag-count errors">${errorCount}</span>` : nothing}
            ${warningCount > 0 ? html`<span class="diag-count warnings">${warningCount}</span>` : nothing}
          </div>
          ${this.showDiagnostics ? this.diagnostics.map(d => html`
            <div class="diag-item ${d.severity}" @click=${() => this.goToLine(d.line)}>
              <span class="diag-loc">Ln ${d.line + 1}</span>
              ${d.message}
            </div>
          `) : nothing}
        </div>
      ` : nothing}

      ${this.renderStatusPanel(isFuzzing, s)}
    `;
  }

  private renderStatusPanel(isFuzzing: boolean, s: FuzzStatus | null) {
    const phase = this.fuzzPhase;
    if (phase === 'idle' && !s) return nothing;

    const phaseText = phase === 'compiling' ? 'Compiling harness...'
      : phase === 'deploying' ? 'Deploying contracts...'
      : phase === 'running' ? `Fuzzing — ${s ? s.callCount.toLocaleString() : '0'} calls`
      : phase === 'stopped' ? `Stopped — ${s ? s.callCount.toLocaleString() : '0'} calls total`
      : phase === 'error' ? 'Error'
      : '';

    const phaseDetail = phase === 'compiling' ? 'Loading solc & compiling Solidity'
      : phase === 'deploying' ? 'Deploying to in-browser EVM'
      : phase === 'running' && s ? `${this.formatElapsed(s.elapsed)} elapsed`
      : phase === 'stopped' && s ? `${this.formatElapsed(s.elapsed)} total`
      : '';

    return html`
      <div class="status-panel">
        <!-- Phase indicator -->
        <div class="status-phase-bar">
          <span class="phase-dot ${phase}"></span>
          <span class="phase-text">${phaseText}</span>
          ${phaseDetail ? html`<span class="phase-detail">${phaseDetail}</span>` : nothing}
        </div>

        ${this.fuzzError ? html`
          <div class="status-error">${this.fuzzError}</div>
        ` : nothing}

        <!-- Best result (always visible once fuzzing started) -->
        ${s ? html`
          <div class="best-result ${s.hasLoss ? 'has-loss' : 'no-loss'}">
            <span class="best-result-label">${s.hasLoss ? 'Max loss found' : 'Best result'}</span>
            <span class="best-result-value ${s.hasLoss ? 'red' : 'green'}">
              ${s.hasLoss ? s.maxValue : 'No loss detected'}
            </span>
          </div>
        ` : nothing}

        <!-- Stats grid -->
        ${s ? html`
          <div class="stats-grid">
            <div class="stat-cell">
              <div class="stat-cell-label">Calls</div>
              <div class="stat-cell-value">${s.callCount.toLocaleString()}</div>
            </div>
            <div class="stat-cell">
              <div class="stat-cell-label">Coverage</div>
              <div class="stat-cell-value green">${s.coveragePoints}</div>
            </div>
            <div class="stat-cell">
              <div class="stat-cell-label">Corpus</div>
              <div class="stat-cell-value">${s.corpusSize}</div>
            </div>
            <div class="stat-cell">
              <div class="stat-cell-label">Max Value</div>
              <div class="stat-cell-value ${s.hasLoss ? 'loss' : 'muted'}">${s.maxValue}</div>
            </div>
            <div class="stat-cell">
              <div class="stat-cell-label">Time</div>
              <div class="stat-cell-value">${this.formatElapsed(s.elapsed)}</div>
            </div>
          </div>
        ` : nothing}
      </div>
    `;
  }

  // ─── Input ──────────────────────────────────────────────────

  private onInput(e: Event) {
    const ta = e.target as HTMLTextAreaElement;
    this.source = ta.value;
    this.lineCount = (this.source.match(/\n/g) || []).length + 1;
    this.computeExecutableLines();

    if (this.compileStatus !== 'compiling') this.compileStatus = 'idle';
    if (this.compileTimer) clearTimeout(this.compileTimer);
    this.compileTimer = setTimeout(() => this.compile(), 1500);
  }

  private onKeyDown(e: KeyboardEvent) {
    if (e.key === 's' && (e.metaKey || e.ctrlKey)) {
      e.preventDefault();
      this.compile(); // background compile for diagnostics
      return;
    }
    if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) {
      e.preventDefault();
      this.startFuzz();
      return;
    }
    if (e.key === 'Tab') {
      e.preventDefault();
      const ta = e.target as HTMLTextAreaElement;
      const start = ta.selectionStart;
      const end = ta.selectionEnd;
      if (e.shiftKey) {
        const before = this.source.slice(0, start);
        const lineStart = before.lastIndexOf('\n') + 1;
        const linePrefix = this.source.slice(lineStart, start);
        const spacesToRemove = Math.min(4, linePrefix.length - linePrefix.trimStart().length);
        if (spacesToRemove > 0) {
          this.source = this.source.slice(0, lineStart) + this.source.slice(lineStart + spacesToRemove);
          ta.value = this.source;
          ta.selectionStart = ta.selectionEnd = start - spacesToRemove;
          this.lineCount = (this.source.match(/\n/g) || []).length + 1;
        }
      } else {
        this.source = this.source.slice(0, start) + '    ' + this.source.slice(end);
        ta.value = this.source;
        ta.selectionStart = ta.selectionEnd = start + 4;
        this.lineCount = (this.source.match(/\n/g) || []).length + 1;
      }
    }
  }

  private onClose() {
    this.stopFuzz();
    this.dispatchEvent(new CustomEvent('close-editor', { bubbles: true, composed: true }));
  }

  // ─── Compilation ────────────────────────────────────────────

  private async compile() {
    if (this.compileTimer) { clearTimeout(this.compileTimer); this.compileTimer = null; }
    if (!this.source.trim()) {
      this.compileStatus = 'idle';
      this.diagnostics = [];
      this.errorLines = new Set();
      this.warningLines = new Set();
      return;
    }

    this.compileStatus = 'compiling';
    try {
      const result = await compileWithDiagnostics(this.source);
      this.lastCompileResult = result;
      this.diagnostics = result.diagnostics;
      this.compiledContractName = result.contractName || '';

      const errLines = new Set<number>();
      const warnLines = new Set<number>();
      for (const d of result.diagnostics) {
        if (d.severity === 'error') errLines.add(d.line);
        else if (d.severity === 'warning') warnLines.add(d.line);
      }
      this.errorLines = errLines;
      this.warningLines = warnLines;
      this.compileStatus = result.success ? 'ok' : 'error';
    } catch (err: any) {
      this.compileStatus = 'error';
      this.diagnostics = [{
        severity: 'error', message: err.message || 'Compilation failed',
        formattedMessage: err.message, line: 0, column: 0, length: 0,
      }];
      this.errorLines = new Set([0]);
    }
  }

  // ─── Fuzzing ────────────────────────────────────────────────

  private async startFuzz() {
    if (this.fuzzWorker) this.stopFuzz();

    // Always compile first to validate and get contract name
    await this.compile();
    if (this.compileStatus !== 'ok') {
      this.fuzzPhase = 'error';
      this.fuzzError = 'Fix compilation errors first';
      return;
    }

    this.fuzzPhase = 'compiling';
    this.fuzzStatus = null;
    this.fuzzError = '';
    this.coveredLines = new Set();

    this.fuzzWorker = new Worker(
      new URL('../lib/fuzz-runner-worker.ts', import.meta.url),
      { type: 'module' },
    );

    this.fuzzWorker.onmessage = (e) => {
      const msg = e.data;
      switch (msg.type) {
        case 'compiling':
          this.fuzzPhase = 'compiling';
          break;
        case 'compile-error':
          this.fuzzPhase = 'error';
          this.fuzzError = (msg.errors || ['Compilation failed']).join('; ');
          break;
        case 'deploying':
          this.fuzzPhase = 'deploying';
          break;
        case 'deploy-error':
          this.fuzzPhase = 'error';
          this.fuzzError = msg.error;
          break;
        case 'running':
          this.fuzzPhase = 'running';
          break;
        case 'status':
          this.fuzzStatus = msg.data;
          this.updateCoverageLines(msg.data);
          break;
        case 'stopped':
          this.fuzzPhase = 'stopped';
          if (msg.data) this.fuzzStatus = msg.data;
          break;
        case 'error':
          this.fuzzPhase = 'error';
          this.fuzzError = msg.error;
          break;
      }
    };

    this.fuzzWorker.onerror = (e) => {
      this.fuzzPhase = 'error';
      this.fuzzError = e.message || 'Worker error';
    };

    this.fuzzWorker.postMessage({
      type: 'start',
      source: this.source,
      contractName: this.compiledContractName || 'PrecisionHarness_0',
    });
  }

  private stopFuzz() {
    if (this.fuzzWorker) {
      this.fuzzWorker.postMessage({ type: 'stop' });
      // Give it a moment to stop gracefully, then terminate
      setTimeout(() => {
        this.fuzzWorker?.terminate();
        this.fuzzWorker = null;
      }, 500);
    }
    if (this.fuzzPhase === 'running' || this.fuzzPhase === 'compiling' || this.fuzzPhase === 'deploying') {
      this.fuzzPhase = 'stopped';
    }
  }

  // ─── Coverage ───────────────────────────────────────────────

  /** Compute which source lines are "executable" (not comments/blanks/braces-only). */
  private computeExecutableLines() {
    const lines = this.source.split('\n');
    const exec = new Set<number>();
    for (let i = 0; i < lines.length; i++) {
      const trimmed = lines[i].trim();
      if (!trimmed) continue;
      if (trimmed.startsWith('//')) continue;
      if (trimmed.startsWith('/*') || trimmed.startsWith('*')) continue;
      if (trimmed === '{' || trimmed === '}') continue;
      if (trimmed.startsWith('pragma ')) continue;
      if (trimmed.startsWith('// SPDX')) continue;
      // Contract/function declarations are structural, not executable per se
      if (trimmed.startsWith('contract ') || trimmed.startsWith('function ')) continue;
      exec.add(i);
    }
    this.executableLines = exec;
  }

  /**
   * Update covered lines based on fuzzer coverage.
   *
   * Since the fuzzer reports coverage_points (PC count) but not per-line data,
   * we approximate: once coverage exceeds a threshold, mark executable lines
   * as covered progressively based on coverage growth.
   */
  private updateCoverageLines(status: FuzzStatus) {
    if (status.coveragePoints === 0) return;

    const exec = this.executableLines;
    const covered = new Set(this.coveredLines);
    const execArr = [...exec].sort((a, b) => a - b);

    // Progressive coverage: as coveragePoints grows, more lines are marked covered
    // For a small harness (<30 lines), even a few coverage points mean most code is hit
    const totalExec = execArr.length;
    if (totalExec === 0) return;

    // Simple heuristic: coverage_points / 3 gives rough fraction of code hit
    // For tiny harnesses this quickly reaches 100%
    const fractionCovered = Math.min(1, status.coveragePoints / Math.max(3, totalExec));
    const linesToCover = Math.ceil(fractionCovered * totalExec);

    for (let i = 0; i < Math.min(linesToCover, execArr.length); i++) {
      covered.add(execArr[i]);
    }

    this.coveredLines = covered;
  }

  // ─── Helpers ────────────────────────────────────────────────

  private goToLine(line: number) {
    if (!this.textareaEl) return;
    const lines = this.source.split('\n');
    let pos = 0;
    for (let i = 0; i < Math.min(line, lines.length); i++) pos += lines[i].length + 1;
    this.textareaEl.focus();
    this.textareaEl.selectionStart = pos;
    this.textareaEl.selectionEnd = pos + (lines[line]?.length || 0);
  }

  private formatElapsed(ms: number): string {
    const s = Math.floor(ms / 1000);
    if (s < 60) return `${s}s`;
    const m = Math.floor(s / 60);
    return `${m}m${s % 60}s`;
  }

  /** Set new source programmatically. */
  public setSource(source: string) {
    this.source = source;
    this.lineCount = (source.match(/\n/g) || []).length + 1;
    this.compileStatus = 'idle';
    this.diagnostics = [];
    this.errorLines = new Set();
    this.warningLines = new Set();
    this.coveredLines = new Set();
    this.fuzzStatus = null;
    this.fuzzPhase = 'idle';
    this.computeExecutableLines();
    this.compile();
  }
}
