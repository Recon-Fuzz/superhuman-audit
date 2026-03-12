import { LitElement, html, css, nothing } from 'lit';
import { customElement, property, state } from 'lit/decorators.js';
import type { BugResult } from '../lib/auto-review';

export interface StoredBug extends BugResult {
  id: string;
  contractName: string;
  functionName: string;
  className: string;
  dismissed: boolean;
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
  `;

  @state() private findings: StoredBug[] = [];
  @state() private expanded = new Set<string>();
  @state() private filter: string | null = null;
  @state() private showDismissed = false;

  connectedCallback() {
    super.connectedCallback();
    this.findings = loadFindings();
    this._storageHandler = () => { this.findings = loadFindings(); };
    window.addEventListener('storage', this._storageHandler);
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    if (this._storageHandler) window.removeEventListener('storage', this._storageHandler);
  }
  private _storageHandler: (() => void) | null = null;

  /** Called externally to add new bugs from auto-review */
  addBugs(bugs: StoredBug[]) {
    const existing = new Set(this.findings.map(f => f.id));
    const newBugs = bugs.filter(b => !existing.has(b.id));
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
        </div>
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

    return html`
      <div class="finding-card ${f.dismissed ? 'dismissed' : ''}">
        <div class="finding-header" @click=${() => this.toggleExpand(f.id)}>
          <span class="sev-badge" style="background:${c.bg};color:${c.text}">${f.severity}</span>
          <span class="finding-title">${f.title}</span>
          ${f.kind === 'verify-via-traversal' ? html`
            <span class="kind-badge">needs verification</span>
          ` : nothing}
          <span class="finding-location">${f.contractName}.${f.functionName}</span>
        </div>
        ${isExpanded ? html`
          <div class="finding-body">
            <div class="finding-desc">${f.description}</div>
            ${f.invariant ? html`
              <div class="finding-invariant-label">Invariant to verify:</div>
              <div class="finding-invariant">
                ${f.invariant.description}
                <br/><code>${f.invariant.assert}</code>
              </div>
            ` : nothing}
            <div class="finding-actions">
              <button class="action-btn navigate"
                @click=${() => this.navigateToClass(f)}>Go to class</button>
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

  private navigateToClass(f: StoredBug) {
    this.dispatchEvent(new CustomEvent('navigate-to-classes', {
      bubbles: true, composed: true,
      detail: { contractName: f.contractName, functionName: f.functionName },
    }));
  }
}
