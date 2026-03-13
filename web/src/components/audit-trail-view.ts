import { LitElement, html, css, nothing } from 'lit';
import { customElement, state } from 'lit/decorators.js';
import { getAuditEntries, clearAuditTrail, getAuditTotals } from '../lib/audit-trail';
import type { AuditEntry } from '../lib/audit-trail';

@customElement('audit-trail-view')
export class AuditTrailView extends LitElement {
  static styles = css`
    :host { display: block; overflow-y: auto; padding: 20px 32px; }

    .header {
      display: flex; align-items: center; gap: 12px; margin-bottom: 16px;
    }
    h2 { font-size: 16px; color: var(--text-primary); margin: 0; }
    .count { font-size: 12px; color: var(--text-muted); }
    .spacer { flex: 1; }
    .clear-btn {
      font-size: 11px; padding: 3px 10px; border-radius: 4px;
      border: 1px solid var(--border); background: transparent;
      color: var(--text-muted); cursor: pointer; font-family: var(--font-sans);
    }
    .clear-btn:hover { border-color: #f85149; color: #f85149; }

    .empty { color: var(--text-muted); font-size: 13px; padding: 40px 0; }

    .entry {
      border: 1px solid var(--border); border-radius: 6px;
      margin-bottom: 12px; overflow: hidden;
    }
    .entry-header {
      display: flex; align-items: center; gap: 8px;
      padding: 8px 14px; background: var(--bg-secondary);
      cursor: pointer; user-select: none;
    }
    .entry-header:hover { background: var(--bg-tertiary); }
    .expand-icon { font-size: 10px; color: var(--text-muted); width: 12px; }
    .label-badge {
      font-size: 10px; padding: 1px 6px; border-radius: 3px;
      font-weight: 600;
    }
    .label-review { background: rgba(122,162,247,0.15); color: var(--accent); }
    .label-setup { background: rgba(158,206,106,0.15); color: var(--green); }
    .label-other { background: rgba(255,255,255,0.08); color: var(--text-muted); }
    .entry-context {
      font-size: 12px; color: var(--text-secondary);
      font-family: var(--font-mono, monospace);
      flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    }
    .entry-meta {
      font-size: 10px; color: var(--text-muted); white-space: nowrap;
      display: flex; gap: 8px; align-items: center;
    }
    .entry-error { color: #f85149; }
    .entry-duration { color: var(--text-muted); }
    .entry-model { color: var(--text-muted); }

    .entry-body {
      border-top: 1px solid var(--border);
    }
    .section-label {
      font-size: 10px; font-weight: 600; color: var(--text-muted);
      padding: 8px 14px 4px; text-transform: uppercase; letter-spacing: 0.5px;
    }
    .section-content {
      padding: 4px 14px 12px;
      font-size: 11px; line-height: 1.5;
      font-family: var(--font-mono, monospace);
      color: var(--text-secondary);
      white-space: pre-wrap; word-break: break-word;
      max-height: 400px; overflow-y: auto;
      background: var(--bg-primary);
    }
    .section-content.error-text { color: #f85149; }

    .totals-bar {
      display: flex; gap: 16px; padding: 8px 14px; margin-bottom: 12px;
      background: var(--bg-secondary); border: 1px solid var(--border); border-radius: 6px;
      font-size: 11px; color: var(--text-muted);
    }
    .totals-bar .total-label { color: var(--text-secondary); font-weight: 600; }
    .totals-bar .total-cost { color: #e0af68; font-weight: 600; }

    .entry-tokens { font-size: 10px; color: var(--text-muted); }
    .entry-cache { font-size: 10px; color: #9ece6a; }
    .entry-cost { font-size: 10px; color: #e0af68; font-weight: 600; }

    .section-toggle {
      display: flex; gap: 4px; padding: 4px 14px 8px;
    }
    .toggle-btn {
      font-size: 10px; padding: 2px 8px; border-radius: 3px;
      border: 1px solid var(--border); background: transparent;
      color: var(--text-muted); cursor: pointer; font-family: var(--font-sans);
    }
    .toggle-btn.active { border-color: var(--accent); color: var(--accent); }
    .toggle-btn:hover { border-color: var(--text-secondary); color: var(--text-secondary); }
  `;

  @state() private entries: AuditEntry[] = [];
  @state() private expandedIds = new Set<number>();
  @state() private visibleSection = new Map<number, 'prompt' | 'response'>(); // default: prompt

  private _handler: (() => void) | null = null;

  connectedCallback() {
    super.connectedCallback();
    this.entries = getAuditEntries();
    this._handler = () => { this.entries = [...getAuditEntries()]; };
    window.addEventListener('audit-trail-updated', this._handler);
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    if (this._handler) window.removeEventListener('audit-trail-updated', this._handler);
  }

  render() {
    if (this.entries.length === 0) {
      return html`
        <div class="header">
          <h2>Audit Trail</h2>
        </div>
        <div class="empty">
          No LLM calls yet. Run AI Review or Scope Setup to see the audit trail.
        </div>
      `;
    }

    // Show newest first
    const reversed = [...this.entries].reverse();
    const totals = getAuditTotals();

    return html`
      <div class="header">
        <h2>Audit Trail</h2>
        <span class="count">${this.entries.length} calls</span>
        <div class="spacer"></div>
        <button class="clear-btn" @click=${this._clear}>Clear</button>
      </div>
      <div class="totals-bar">
        <span><span class="total-label">Tokens:</span> ${totals.totalTokens.toLocaleString()}</span>
        ${totals.totalCost > 0 ? html`<span><span class="total-label">Cost:</span> <span class="total-cost">$${totals.totalCost.toFixed(4)}</span></span>` : nothing}
        <span><span class="total-label">Time:</span> ${(totals.totalDurationMs / 1000).toFixed(1)}s</span>
      </div>
      ${reversed.map(e => this._renderEntry(e))}
    `;
  }

  private _renderEntry(e: AuditEntry) {
    const expanded = this.expandedIds.has(e.id);
    const section = this.visibleSection.get(e.id) || 'prompt';
    const labelClass = e.label === 'AI Review' ? 'label-review'
      : e.label === 'Scope Setup' ? 'label-setup' : 'label-other';
    const time = new Date(e.timestamp).toLocaleTimeString();
    const duration = e.durationMs < 1000
      ? `${Math.round(e.durationMs)}ms`
      : `${(e.durationMs / 1000).toFixed(1)}s`;

    return html`
      <div class="entry">
        <div class="entry-header" @click=${() => this._toggle(e.id)}>
          <span class="expand-icon">${expanded ? '\u25BC' : '\u25B6'}</span>
          <span class="label-badge ${labelClass}">${e.label}</span>
          <span class="entry-context">${e.context || ''}</span>
          <div class="entry-meta">
            ${e.error ? html`<span class="entry-error">error</span>` : nothing}
            ${e.usage ? html`<span class="entry-tokens">${e.usage.totalTokens.toLocaleString()} tok</span>` : nothing}
            ${e.usage?.cacheReadTokens ? html`<span class="entry-cache">${e.usage.cacheReadTokens.toLocaleString()} cached</span>` : nothing}
            ${e.usage?.cost ? html`<span class="entry-cost">$${e.usage.cost.toFixed(4)}</span>` : nothing}
            <span class="entry-duration">${duration}</span>
            <span class="entry-model">${e.model.split('/').pop()}</span>
            <span>${time}</span>
          </div>
        </div>
        ${expanded ? html`
          <div class="entry-body">
            <div class="section-toggle">
              <button class="toggle-btn ${section === 'prompt' ? 'active' : ''}"
                @click=${() => this._setSection(e.id, 'prompt')}>Prompt</button>
              <button class="toggle-btn ${section === 'response' ? 'active' : ''}"
                @click=${() => this._setSection(e.id, 'response')}>Response</button>
            </div>
            ${section === 'prompt' ? html`
              <div class="section-content">${e.prompt}</div>
            ` : html`
              ${e.error ? html`
                <div class="section-label">Error</div>
                <div class="section-content error-text">${e.error}</div>
              ` : nothing}
              <div class="section-content">${e.response || '(empty)'}</div>
            `}
          </div>
        ` : nothing}
      </div>
    `;
  }

  private _toggle(id: number) {
    const next = new Set(this.expandedIds);
    if (next.has(id)) next.delete(id); else next.add(id);
    this.expandedIds = next;
  }

  private _setSection(id: number, section: 'prompt' | 'response') {
    const next = new Map(this.visibleSection);
    next.set(id, section);
    this.visibleSection = next;
  }

  private _clear() {
    clearAuditTrail();
  }
}
