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

    /* ── Live stats bar ── */
    .stats-bar {
      display: flex; align-items: center; gap: 16px;
      padding: 6px 12px; background: var(--bg-secondary);
      border-top: 1px solid var(--border); flex-shrink: 0;
      font-size: 11px; font-family: var(--font-mono, monospace);
      overflow-x: auto;
    }
    .stat-item { display: flex; align-items: center; gap: 4px; white-space: nowrap; }
    .stat-label { color: var(--text-muted); }
    .stat-value { color: var(--text-primary); font-weight: 600; }
    .stat-value.loss { color: var(--red); }
    .stat-value.green { color: var(--green); }
    .stat-value.yellow { color: var(--yellow); }

    .fuzz-phase {
      font-size: 10px; padding: 2px 8px; border-radius: 3px;
      font-weight: 600; text-transform: uppercase;
    }
    .fuzz-phase.compiling { background: rgba(251,191,36,0.15); color: var(--yellow); }
    .fuzz-phase.deploying { background: rgba(103,232,249,0.15); color: var(--cyan); }
    .fuzz-phase.running { background: rgba(74,222,128,0.15); color: var(--green); animation: pulse 2s infinite; }
    .fuzz-phase.stopped { background: var(--bg-tertiary); color: var(--text-muted); }
    .fuzz-phase.error { background: rgba(248,113,113,0.15); color: var(--red); }
    @keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.7; } }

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

    /* ── Max loss display ── */
    .loss-display {
      padding: 8px 12px; flex-shrink: 0;
      border-top: 1px solid var(--border);
      font-family: var(--font-mono, monospace);
    }
    .loss-display.has-loss {
      background: rgba(248,81,73,0.08); border-top-color: rgba(248,81,73,0.3);
    }
    .loss-display.no-loss {
      background: rgba(74,222,128,0.05); border-top-color: rgba(74,222,128,0.2);
    }
    .loss-label { font-size: 10px; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.5px; }
    .loss-value { font-size: 20px; font-weight: 700; margin-top: 2px; }
    .loss-value.red { color: var(--red); }
    .loss-value.green { color: var(--green); }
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
        <span class="compile-status ${this.compileStatus}">
          ${this.compileStatus === 'compiling' ? 'Compiling...'
            : this.compileStatus === 'ok' ? 'Compiled'
            : this.compileStatus === 'error' ? `${errorCount} Error${errorCount !== 1 ? 's' : ''}`
            : 'Not compiled'}
        </span>
        <button class="toolbar-btn" @click=${this.compile}
          ?disabled=${this.compileStatus === 'compiling'}>Compile</button>

        ${isFuzzing ? html`
          <button class="toolbar-btn stop" @click=${this.stopFuzz}>Stop</button>
        ` : html`
          <button class="toolbar-btn primary" @click=${this.startFuzz}
            ?disabled=${this.compileStatus !== 'ok'}>
            Run Fuzz
          </button>
        `}

        <span class="shortcut-hint">${navigator.platform.includes('Mac') ? '⌘' : 'Ctrl'}+S compile · ${navigator.platform.includes('Mac') ? '⌘' : 'Ctrl'}+Enter fuzz</span>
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

      ${s && s.hasLoss ? html`
        <div class="loss-display has-loss">
          <div class="loss-label">Worst-case precision loss</div>
          <div class="loss-value red">${s.maxValue}</div>
        </div>
      ` : s && this.fuzzPhase === 'stopped' && !s.hasLoss ? html`
        <div class="loss-display no-loss">
          <div class="loss-label">No precision loss detected</div>
          <div class="loss-value green">${s.callCount.toLocaleString()} iterations</div>
        </div>
      ` : nothing}

      ${isFuzzing || (s && this.fuzzPhase !== 'idle') ? html`
        <div class="stats-bar">
          <span class="fuzz-phase ${this.fuzzPhase}">
            ${this.fuzzPhase === 'compiling' ? 'Compiling'
              : this.fuzzPhase === 'deploying' ? 'Deploying'
              : this.fuzzPhase === 'running' ? 'Fuzzing'
              : this.fuzzPhase === 'stopped' ? 'Stopped'
              : this.fuzzPhase === 'error' ? 'Error'
              : ''}
          </span>
          ${s ? html`
            <span class="stat-item">
              <span class="stat-label">calls</span>
              <span class="stat-value">${s.callCount.toLocaleString()}</span>
            </span>
            <span class="stat-item">
              <span class="stat-label">cov</span>
              <span class="stat-value green">${s.coveragePoints}</span>
            </span>
            <span class="stat-item">
              <span class="stat-label">corpus</span>
              <span class="stat-value">${s.corpusSize}</span>
            </span>
            <span class="stat-item">
              <span class="stat-label">max</span>
              <span class="stat-value ${s.hasLoss ? 'loss' : ''}">${s.maxValue}</span>
            </span>
            <span class="stat-item">
              <span class="stat-label">time</span>
              <span class="stat-value">${this.formatElapsed(s.elapsed)}</span>
            </span>
          ` : nothing}
          ${this.fuzzError ? html`
            <span class="stat-value loss" style="margin-left:auto;">${this.fuzzError}</span>
          ` : nothing}
        </div>
      ` : nothing}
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
      this.compile();
      return;
    }
    if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) {
      e.preventDefault();
      if (this.compileStatus === 'ok') this.startFuzz();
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

  private startFuzz() {
    if (this.fuzzWorker) this.stopFuzz();
    if (this.compileStatus !== 'ok') return;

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
