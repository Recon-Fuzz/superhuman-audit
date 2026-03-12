import { LitElement, html, css, nothing } from 'lit';
import { customElement, property, state } from 'lit/decorators.js';
import {
  type AnnotationStore,
  type ConcernAnnotation,
  type ReviewStatus,
  CONCERN_PALETTE,
  getConcernColor,
  loadAnnotations,
} from '../lib/review-store';
import type { FunctionCoverage } from '../lib/coverage-classes';

interface ConcernEntry {
  concern: string;
  classes: {
    key: string;           // "ContractName.funcName.className"
    contract: string;
    func: string;
    className: string;
    status: ReviewStatus;
    note: string;
    /** Concrete contracts that use this (when contract is abstract/library) */
    concreteUsages: { contract: string; func: string }[];
  }[];
}

@customElement('manual-concerns-view')
export class ManualConcernsView extends LitElement {
  static styles = css`
    :host { display: block; overflow-y: auto; padding: 20px 32px; }

    h2 { font-size: 16px; color: var(--text-primary); margin: 0 0 16px; }
    .empty { color: var(--text-muted); font-size: 13px; padding: 40px 0; }

    .concern-group {
      margin-bottom: 20px;
      border: 1px solid var(--border);
      border-radius: 6px;
      overflow: hidden;
    }
    .concern-header {
      display: flex; align-items: center; gap: 8px;
      padding: 10px 14px;
      background: var(--bg-secondary);
      font-size: 13px; font-weight: 600;
      color: var(--text-primary);
    }
    .concern-dot {
      width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0;
    }
    .concern-count {
      font-weight: 400; font-size: 11px; color: var(--text-muted);
    }
    .class-row {
      display: flex; align-items: center; gap: 10px;
      padding: 8px 14px 8px 30px;
      border-top: 1px solid var(--border);
      font-size: 12px; color: var(--text-secondary);
    }
    .class-row.clickable { cursor: pointer; transition: background 0.1s; }
    .class-row.clickable:hover { background: var(--bg-tertiary); }
    .class-key { flex: 1; font-family: var(--font-mono, monospace); }
    .status-badge {
      font-size: 10px; padding: 1px 6px; border-radius: 3px;
      font-weight: 600;
    }
    .status-issue { background: rgba(248,81,73,0.15); color: #f85149; }
    .status-not-sure { background: rgba(210,153,34,0.15); color: #d29922; }
    .status-safe { background: rgba(158,206,106,0.15); color: #9ece6a; }
    .class-note {
      font-size: 11px; color: var(--text-muted); font-style: italic;
      max-width: 300px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    }
    .usage-links {
      padding: 4px 14px 8px 44px;
      border-top: 1px dashed var(--border);
      font-size: 11px; color: var(--text-muted);
      display: flex; flex-wrap: wrap; gap: 4px 12px; align-items: center;
    }
    .usage-label { font-size: 10px; color: var(--text-muted); margin-right: 2px; }
    .usage-link {
      color: var(--accent); cursor: pointer;
      font-family: var(--font-mono, monospace);
      text-decoration: underline; text-decoration-style: dotted;
      text-underline-offset: 2px;
    }
    .usage-link:hover { text-decoration-style: solid; }
  `;

  @property({ type: Object }) coverageMap: Map<string, FunctionCoverage[]> = new Map();
  @state() private annotations: AnnotationStore = {};

  connectedCallback() {
    super.connectedCallback();
    this.annotations = loadAnnotations();
    // Refresh when storage changes (e.g. from coverage-view)
    this._storageHandler = () => { this.annotations = loadAnnotations(); };
    window.addEventListener('storage', this._storageHandler);
    window.addEventListener('annotations-updated', this._storageHandler);
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    if (this._storageHandler) {
      window.removeEventListener('storage', this._storageHandler);
      window.removeEventListener('annotations-updated', this._storageHandler);
    }
  }
  private _storageHandler: (() => void) | null = null;

  /**
   * Find all concrete contracts that have a given abstract/library contract's function as a dependency.
   */
  private findConcreteUsages(depContract: string, funcName: string): { contract: string; func: string }[] {
    const results: { contract: string; func: string }[] = [];
    const seen = new Set<string>();
    for (const [mapKey, coverages] of this.coverageMap) {
      for (const fc of coverages) {
        if (fc.contractName === depContract && fc.contractName !== mapKey) {
          if (fc.functionName === funcName) {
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

  private get concernEntries(): ConcernEntry[] {
    const map = new Map<string, ConcernEntry['classes']>();

    for (const [key, ann] of Object.entries(this.annotations)) {
      const added = ann.addedConcerns || [];
      if (added.length === 0) continue;

      const parts = key.split('.');
      const contract = parts[0] || '';
      const func = parts[1] || '';
      const className = parts.slice(2).join('.') || '';

      // Check if this contract is directly in the coverage map
      const isDirect = this.coverageMap.has(contract);
      const concreteUsages = isDirect ? [] : this.findConcreteUsages(contract, func);

      for (const concern of added) {
        if (!map.has(concern)) map.set(concern, []);
        const ca = ann.concernAnnotations?.[concern];
        map.get(concern)!.push({
          key,
          contract,
          func,
          className,
          status: ca?.status ?? null,
          note: ca?.note ?? '',
          concreteUsages,
        });
      }
    }

    // Sort concerns alphabetically, then classes within each
    return [...map.entries()]
      .sort((a, b) => a[0].localeCompare(b[0]))
      .map(([concern, classes]) => ({
        concern,
        classes: classes.sort((a, b) => a.key.localeCompare(b.key)),
      }));
  }

  render() {
    const entries = this.concernEntries;

    if (entries.length === 0) {
      return html`
        <h2>Manual Concerns</h2>
        <div class="empty">
          No manual concerns yet. Add concerns from the Coverage Classes tab using "+ Add concern" on any class.
        </div>
      `;
    }

    return html`
      <h2>Manual Concerns</h2>
      ${entries.map(e => this.renderConcernGroup(e))}
    `;
  }

  private renderConcernGroup(entry: ConcernEntry) {
    // Determine worst status across all classes
    const statuses = entry.classes.map(c => c.status);
    const hasIssue = statuses.includes('issue');
    const hasUnsure = statuses.includes('not-sure');
    const dotColor = hasIssue ? '#f85149' : hasUnsure ? '#d29922' : 'var(--text-muted)';

    return html`
      <div class="concern-group">
        <div class="concern-header">
          <span class="concern-dot" style="background:${dotColor}"></span>
          ${entry.concern}
          <span class="concern-count">${entry.classes.length} ${entry.classes.length === 1 ? 'class' : 'classes'}</span>
        </div>
        ${entry.classes.map(c => this.renderClassRow(c))}
      </div>
    `;
  }

  private renderClassRow(c: ConcernEntry['classes'][0]) {
    const hasUsages = c.concreteUsages.length > 0;
    const isDirect = !hasUsages && this.coverageMap.has(c.contract);

    return html`
      <div class="class-row ${isDirect ? 'clickable' : ''}"
        @click=${isDirect ? () => this.navigateToClass(c) : nothing}>
        <span class="class-key">${c.contract}.${c.func}.${c.className}</span>
        ${c.status ? html`<span class="status-badge status-${c.status}">${c.status}</span>` : nothing}
        ${c.note ? html`<span class="class-note">${c.note}</span>` : nothing}
      </div>
      ${hasUsages ? html`
        <div class="usage-links">
          <span class="usage-label">Used in:</span>
          ${c.concreteUsages.map(u => html`
            <a class="usage-link" @click=${() => this.navigateToConcrete(u)}>${u.contract}</a>
          `)}
        </div>
      ` : nothing}
    `;
  }

  private navigateToClass(c: { contract: string; func: string }) {
    this.dispatchEvent(new CustomEvent('navigate-to-classes', {
      bubbles: true, composed: true,
      detail: { contractName: c.contract, functionName: c.func },
    }));
  }

  private navigateToConcrete(u: { contract: string; func: string }) {
    this.dispatchEvent(new CustomEvent('navigate-to-classes', {
      bubbles: true, composed: true,
      detail: { contractName: u.contract, functionName: u.func },
    }));
  }
}
