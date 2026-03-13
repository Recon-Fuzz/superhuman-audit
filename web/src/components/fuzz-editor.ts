/**
 * Fuzz Editor — interactive Solidity harness editor with compiler feedback.
 *
 * Shows the concern context, generated harness, lets the user edit it,
 * compiles on save (Cmd+S / Ctrl+S) or button press, and shows inline
 * compiler errors/warnings with line numbers.
 *
 * Phase 2 will add: run fuzzer, show results in real time.
 */
import { LitElement, html, css, nothing } from 'lit';
import { customElement, property, state } from 'lit/decorators.js';
import { compileWithDiagnostics, type CompileResult, type SolcDiagnostic } from '../lib/solc-diagnostics';
import { generateHarness, type TruncationKind, type HarnessInput, type GeneratedHarness } from '../lib/harness-gen';
import { escalateConcern, type EscalationResult } from '../lib/escalate';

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

    /* ── Toolbar ── */
    .toolbar {
      display: flex;
      align-items: center;
      gap: 8px;
      padding: 8px 12px;
      background: var(--bg-secondary);
      border-bottom: 1px solid var(--border);
      flex-shrink: 0;
    }
    .toolbar-title {
      font-size: 12px;
      font-weight: 600;
      color: var(--text-primary);
      flex: 1;
      overflow: hidden;
      text-overflow: ellipsis;
      white-space: nowrap;
    }
    .toolbar-btn {
      font-size: 11px;
      padding: 4px 12px;
      border-radius: 4px;
      border: 1px solid var(--border);
      background: var(--bg-tertiary);
      color: var(--text-secondary);
      cursor: pointer;
      font-family: var(--font-sans);
      font-weight: 500;
      transition: all 0.15s;
    }
    .toolbar-btn:hover {
      border-color: var(--accent);
      color: var(--accent);
    }
    .toolbar-btn.primary {
      background: var(--accent);
      border-color: var(--accent);
      color: #fff;
    }
    .toolbar-btn.primary:hover {
      background: var(--accent-hover);
    }
    .toolbar-btn:disabled {
      opacity: 0.4;
      cursor: not-allowed;
    }
    .toolbar-btn.running {
      border-color: var(--yellow);
      color: var(--yellow);
      animation: pulse 1.5s infinite;
    }
    @keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.5; } }

    .compile-status {
      font-size: 10px;
      padding: 2px 8px;
      border-radius: 3px;
      font-weight: 600;
      text-transform: uppercase;
    }
    .compile-status.ok {
      background: rgba(74, 222, 128, 0.15);
      color: var(--green);
    }
    .compile-status.error {
      background: rgba(248, 113, 113, 0.15);
      color: var(--red);
    }
    .compile-status.compiling {
      background: rgba(251, 191, 36, 0.15);
      color: var(--yellow);
    }
    .compile-status.idle {
      background: var(--bg-tertiary);
      color: var(--text-muted);
    }

    /* ── Editor area ── */
    .editor-wrapper {
      flex: 1;
      display: flex;
      overflow: hidden;
    }

    /* Line numbers gutter */
    .gutter {
      width: 44px;
      flex-shrink: 0;
      background: var(--bg-secondary);
      border-right: 1px solid var(--border);
      overflow: hidden;
      user-select: none;
      padding-top: 8px;
    }
    .line-num {
      display: block;
      height: 19px;
      line-height: 19px;
      padding-right: 8px;
      text-align: right;
      font-family: var(--font-mono, monospace);
      font-size: 11px;
      color: var(--text-muted);
    }
    .line-num.error {
      color: var(--red);
      font-weight: 700;
      background: rgba(248, 113, 113, 0.1);
    }
    .line-num.warning {
      color: var(--yellow);
      background: rgba(251, 191, 36, 0.05);
    }

    /* Textarea */
    .code-area {
      flex: 1;
      display: flex;
      flex-direction: column;
      overflow: hidden;
    }
    textarea {
      flex: 1;
      background: var(--bg-primary);
      color: var(--text-primary);
      font-family: var(--font-mono, monospace);
      font-size: 12px;
      line-height: 19px;
      padding: 8px 12px;
      border: none;
      outline: none;
      resize: none;
      tab-size: 4;
      white-space: pre;
      overflow-x: auto;
      overflow-y: auto;
    }
    textarea::selection {
      background: rgba(108, 92, 231, 0.3);
    }

    /* ── Diagnostics panel ── */
    .diagnostics {
      flex-shrink: 0;
      max-height: 200px;
      overflow-y: auto;
      border-top: 1px solid var(--border);
      background: var(--bg-secondary);
    }
    .diagnostics-header {
      display: flex;
      align-items: center;
      gap: 6px;
      padding: 6px 12px;
      font-size: 11px;
      font-weight: 600;
      color: var(--text-muted);
      text-transform: uppercase;
      letter-spacing: 0.5px;
      border-bottom: 1px solid var(--border);
      cursor: pointer;
    }
    .diagnostics-header:hover {
      color: var(--text-secondary);
    }
    .diag-count {
      font-size: 10px;
      padding: 1px 6px;
      border-radius: 8px;
      font-weight: 700;
    }
    .diag-count.errors {
      background: rgba(248, 113, 113, 0.2);
      color: var(--red);
    }
    .diag-count.warnings {
      background: rgba(251, 191, 36, 0.15);
      color: var(--yellow);
    }

    .diag-item {
      padding: 4px 12px;
      font-size: 11px;
      font-family: var(--font-mono, monospace);
      line-height: 1.4;
      border-bottom: 1px solid var(--border);
      cursor: pointer;
    }
    .diag-item:hover {
      background: var(--bg-tertiary);
    }
    .diag-item.error {
      color: var(--red);
    }
    .diag-item.warning {
      color: var(--yellow);
    }
    .diag-loc {
      color: var(--text-muted);
      margin-right: 6px;
    }
    .diag-msg {
      color: inherit;
    }

    /* ── Fuzz results ── */
    .fuzz-panel {
      flex-shrink: 0;
      border-top: 1px solid var(--border);
      background: var(--bg-secondary);
      padding: 10px 12px;
    }
    .fuzz-progress {
      font-size: 11px;
      color: var(--yellow);
      font-family: var(--font-mono, monospace);
    }
    .fuzz-result {
      font-size: 12px;
      padding: 8px 12px;
      border-radius: 4px;
      margin-top: 6px;
    }
    .fuzz-result.has-loss {
      background: rgba(248, 81, 73, 0.1);
      border: 1px solid rgba(248, 81, 73, 0.3);
      color: var(--red);
    }
    .fuzz-result.no-loss {
      background: rgba(74, 222, 128, 0.1);
      border: 1px solid rgba(74, 222, 128, 0.3);
      color: var(--green);
    }
    .fuzz-result .max-loss {
      font-size: 18px;
      font-weight: 700;
      font-family: var(--font-mono, monospace);
    }

    /* ── Close button ── */
    .close-btn {
      font-size: 16px;
      width: 24px;
      height: 24px;
      display: flex;
      align-items: center;
      justify-content: center;
      border: none;
      background: transparent;
      color: var(--text-muted);
      cursor: pointer;
      border-radius: 3px;
      padding: 0;
    }
    .close-btn:hover {
      background: var(--bg-tertiary);
      color: var(--text-primary);
    }

    /* ── Concern context ── */
    .concern-bar {
      display: flex;
      align-items: center;
      gap: 8px;
      padding: 6px 12px;
      background: var(--bg-tertiary);
      border-bottom: 1px solid var(--border);
      font-size: 11px;
      flex-shrink: 0;
    }
    .concern-label {
      color: var(--text-secondary);
    }
    .concern-category {
      font-size: 9px;
      font-weight: 700;
      padding: 1px 5px;
      border-radius: 3px;
      text-transform: uppercase;
      background: var(--bg-secondary);
      color: var(--text-muted);
      font-family: var(--font-mono, monospace);
    }
    .concern-severity {
      font-size: 9px;
      font-weight: 700;
      padding: 1px 5px;
      border-radius: 3px;
      text-transform: uppercase;
    }
    .sev-Critical { background: #f85149; color: #fff; }
    .sev-High { background: #da3633; color: #fff; }
    .sev-Medium { background: #d29922; color: #fff; }
    .sev-Low { background: #388bfd; color: #fff; }

    .shortcut-hint {
      font-size: 10px;
      color: var(--text-muted);
      margin-left: auto;
    }
  `;

  /** Concern metadata for context display */
  @property({ type: String }) concernLabel = '';
  @property({ type: String }) concernCategory = '';
  @property({ type: String }) concernSeverity = '';
  @property({ type: String }) concernCheck = '';
  @property({ type: String }) concernOpText = '';
  @property({ type: String }) concernBound = '';

  /** Initial harness source (generated) */
  @property({ type: String }) initialSource = '';

  @state() private source = '';
  @state() private compileStatus: 'idle' | 'compiling' | 'ok' | 'error' = 'idle';
  @state() private diagnostics: SolcDiagnostic[] = [];
  @state() private errorLines = new Set<number>();
  @state() private warningLines = new Set<number>();
  @state() private showDiagnostics = true;
  @state() private lineCount = 1;
  @state() private lastCompileResult: CompileResult | null = null;

  // Fuzzer state
  @state() private fuzzRunning = false;
  @state() private fuzzProgress = '';
  @state() private fuzzResult: EscalationResult | null = null;

  private compileTimer: ReturnType<typeof setTimeout> | null = null;
  private textareaEl: HTMLTextAreaElement | null = null;
  private gutterEl: HTMLElement | null = null;

  connectedCallback() {
    super.connectedCallback();
    this.source = this.initialSource;
    this.lineCount = (this.source.match(/\n/g) || []).length + 1;
  }

  updated(changed: Map<string, unknown>) {
    if (changed.has('initialSource') && this.initialSource && !this.source) {
      this.source = this.initialSource;
      this.lineCount = (this.source.match(/\n/g) || []).length + 1;
    }
  }

  firstUpdated() {
    this.textareaEl = this.renderRoot.querySelector('textarea');
    this.gutterEl = this.renderRoot.querySelector('.gutter');

    // Sync scroll between gutter and textarea
    this.textareaEl?.addEventListener('scroll', () => {
      if (this.gutterEl && this.textareaEl) {
        this.gutterEl.scrollTop = this.textareaEl.scrollTop;
      }
    });

    // Auto-compile on load
    if (this.source) {
      this.compile();
    }
  }

  render() {
    const errorCount = this.diagnostics.filter(d => d.severity === 'error').length;
    const warningCount = this.diagnostics.filter(d => d.severity === 'warning').length;

    return html`
      <!-- Concern context bar -->
      ${this.concernLabel ? html`
        <div class="concern-bar">
          <span class="concern-severity sev-${this.concernSeverity}">${this.concernSeverity}</span>
          <span class="concern-category">${this.concernCategory}</span>
          <span class="concern-label">${this.concernLabel}</span>
        </div>
      ` : nothing}

      <!-- Toolbar -->
      <div class="toolbar">
        <span class="toolbar-title">Fuzz Harness Editor</span>

        <span class="compile-status ${this.compileStatus}">
          ${this.compileStatus === 'compiling' ? 'Compiling...'
            : this.compileStatus === 'ok' ? 'Compiled'
            : this.compileStatus === 'error' ? `${errorCount} Error${errorCount !== 1 ? 's' : ''}`
            : 'Not compiled'}
        </span>

        <button class="toolbar-btn" @click=${this.compile}
          ?disabled=${this.compileStatus === 'compiling'}>
          Compile
        </button>

        <button class="toolbar-btn primary ${this.fuzzRunning ? 'running' : ''}"
          @click=${this.runFuzz}
          ?disabled=${this.compileStatus !== 'ok' || this.fuzzRunning}>
          ${this.fuzzRunning ? 'Fuzzing...' : 'Run Fuzz'}
        </button>

        <span class="shortcut-hint">${navigator.platform.includes('Mac') ? 'Cmd' : 'Ctrl'}+S to compile</span>

        <button class="close-btn" @click=${this.onClose} title="Close editor">x</button>
      </div>

      <!-- Editor -->
      <div class="editor-wrapper">
        <div class="gutter">
          ${Array.from({ length: this.lineCount }, (_, i) => {
            const lineClass = this.errorLines.has(i) ? 'error' : this.warningLines.has(i) ? 'warning' : '';
            return html`<span class="line-num ${lineClass}">${i + 1}</span>`;
          })}
        </div>
        <div class="code-area">
          <textarea
            .value=${this.source}
            @input=${this.onInput}
            @keydown=${this.onKeyDown}
            spellcheck="false"
            autocomplete="off"
            autocorrect="off"
            autocapitalize="off"
          ></textarea>
        </div>
      </div>

      <!-- Diagnostics panel -->
      ${this.diagnostics.length > 0 ? html`
        <div class="diagnostics">
          <div class="diagnostics-header" @click=${() => { this.showDiagnostics = !this.showDiagnostics; }}>
            Problems
            ${errorCount > 0 ? html`<span class="diag-count errors">${errorCount}</span>` : nothing}
            ${warningCount > 0 ? html`<span class="diag-count warnings">${warningCount}</span>` : nothing}
          </div>
          ${this.showDiagnostics ? this.diagnostics.map(d => html`
            <div class="diag-item ${d.severity}" @click=${() => this.goToLine(d.line)}>
              <span class="diag-loc">Ln ${d.line + 1}, Col ${d.column + 1}</span>
              <span class="diag-msg">${d.message}</span>
            </div>
          `) : nothing}
        </div>
      ` : nothing}

      <!-- Fuzz results -->
      ${this.fuzzRunning ? html`
        <div class="fuzz-panel">
          <div class="fuzz-progress">${this.fuzzProgress || 'Starting fuzzer...'}</div>
        </div>
      ` : nothing}
      ${this.fuzzResult && !this.fuzzRunning ? html`
        <div class="fuzz-panel">
          <div class="fuzz-result ${this.fuzzResult.hasLoss ? 'has-loss' : 'no-loss'}">
            ${this.fuzzResult.hasLoss ? html`
              <div>Worst-case precision loss:</div>
              <div class="max-loss">${this.fuzzResult.maxLoss}</div>
              <div style="font-size:11px;margin-top:2px;opacity:0.8;">
                ${this.fuzzResult.iterations.toLocaleString()} iterations
              </div>
            ` : html`
              <div>No precision loss detected (${this.fuzzResult.iterations.toLocaleString()} iterations)</div>
            `}
          </div>
        </div>
      ` : nothing}
    `;
  }

  // ─── Event handlers ──────────────────────────────────────────

  private onInput(e: Event) {
    const ta = e.target as HTMLTextAreaElement;
    this.source = ta.value;
    this.lineCount = (this.source.match(/\n/g) || []).length + 1;

    // Reset compile status on edit
    if (this.compileStatus !== 'compiling') {
      this.compileStatus = 'idle';
    }

    // Debounce auto-compile (1.5s after last keystroke)
    if (this.compileTimer) clearTimeout(this.compileTimer);
    this.compileTimer = setTimeout(() => this.compile(), 1500);
  }

  private onKeyDown(e: KeyboardEvent) {
    // Cmd+S / Ctrl+S → compile
    if (e.key === 's' && (e.metaKey || e.ctrlKey)) {
      e.preventDefault();
      this.compile();
      return;
    }

    // Tab → insert 4 spaces
    if (e.key === 'Tab') {
      e.preventDefault();
      const ta = e.target as HTMLTextAreaElement;
      const start = ta.selectionStart;
      const end = ta.selectionEnd;

      if (e.shiftKey) {
        // Dedent: remove up to 4 leading spaces on current line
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
        // Indent: insert 4 spaces
        this.source = this.source.slice(0, start) + '    ' + this.source.slice(end);
        ta.value = this.source;
        ta.selectionStart = ta.selectionEnd = start + 4;
        this.lineCount = (this.source.match(/\n/g) || []).length + 1;
      }
    }
  }

  private onClose() {
    this.dispatchEvent(new CustomEvent('close-editor', { bubbles: true, composed: true }));
  }

  // ─── Compilation ─────────────────────────────────────────────

  private async compile() {
    if (this.compileTimer) {
      clearTimeout(this.compileTimer);
      this.compileTimer = null;
    }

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
        severity: 'error',
        message: err.message || 'Compilation failed',
        formattedMessage: err.message || 'Compilation failed',
        line: 0,
        column: 0,
        length: 0,
      }];
      this.errorLines = new Set([0]);
    }
  }

  // ─── Fuzzing ─────────────────────────────────────────────────

  private async runFuzz() {
    if (this.fuzzRunning || this.compileStatus !== 'ok') return;

    this.fuzzRunning = true;
    this.fuzzResult = null;
    this.fuzzProgress = 'Starting fuzzer...';

    // Build a HarnessInput from the concern metadata
    const input: HarnessInput = {
      kind: (this.concernCheck || 'DivisionTruncation') as TruncationKind,
      opText: this.concernOpText || undefined,
      bound: this.concernBound || undefined,
      index: 0,
    };

    try {
      // Use the escalation engine which handles the full pipeline
      // (compile + deploy + fuzz in a worker)
      // But since the user may have edited the source, we need a custom path.
      // For now, re-use escalateConcern which generates its own harness.
      // TODO: Use the user-edited source directly once we wire up custom compilation in the worker.
      const result = await escalateConcern(input, 50000, (msg) => {
        this.fuzzProgress = msg;
      });
      this.fuzzResult = result;
    } catch (err: any) {
      this.fuzzResult = {
        kind: input.kind,
        description: '',
        fnName: '',
        maxLoss: '0',
        hasLoss: false,
        iterations: 0,
        summary: `Fuzzing failed: ${err.message}`,
        harnessSource: this.source,
        error: err.message,
      };
    } finally {
      this.fuzzRunning = false;
      this.fuzzProgress = '';
    }
  }

  // ─── Navigation ──────────────────────────────────────────────

  private goToLine(line: number) {
    if (!this.textareaEl) return;
    const lines = this.source.split('\n');
    let pos = 0;
    for (let i = 0; i < Math.min(line, lines.length); i++) {
      pos += lines[i].length + 1;
    }
    this.textareaEl.focus();
    this.textareaEl.selectionStart = pos;
    this.textareaEl.selectionEnd = pos + (lines[line]?.length || 0);
  }

  // ─── Public API ──────────────────────────────────────────────

  /** Set new source programmatically (e.g., from harness generation). */
  public setSource(source: string) {
    this.source = source;
    this.lineCount = (source.match(/\n/g) || []).length + 1;
    this.compileStatus = 'idle';
    this.diagnostics = [];
    this.errorLines = new Set();
    this.warningLines = new Set();
    this.fuzzResult = null;
    // Auto-compile
    this.compile();
  }
}
