import { LitElement, html, css, nothing } from 'lit';
import { customElement, state } from 'lit/decorators.js';
import {
  AI_MODELS,
  getStoredKey,
  setStoredKey,
  getStoredModel,
  setStoredModel,
  getStoredConcurrency,
  setStoredConcurrency,
} from '../lib/ai-config';
import {
  getSimilarBugsConfig,
  setSimilarBugsConfig,
} from '../lib/similar-bugs';

@customElement('ai-settings')
export class AISettings extends LitElement {
  static styles = css`
    :host { position: relative; display: inline-block; }

    .trigger {
      font-size: 11px; padding: 3px 10px;
      background: transparent; border: 1px solid var(--border);
      border-radius: 4px; color: var(--text-muted); cursor: pointer;
      font-family: var(--font-sans); transition: all 0.15s;
      display: flex; align-items: center; gap: 4px;
    }
    .trigger:hover { border-color: var(--text-secondary); color: var(--text-secondary); }
    .trigger.configured { border-color: var(--green); color: var(--green); }

    .dropdown {
      position: absolute; top: calc(100% + 4px); right: 0;
      width: 320px; background: var(--bg-primary);
      border: 1px solid var(--border); border-radius: 6px;
      box-shadow: 0 8px 24px rgba(0,0,0,0.3);
      z-index: 1000; padding: 14px;
    }

    .dropdown-title {
      font-size: 13px; font-weight: 600; color: var(--text-primary);
      margin-bottom: 12px;
    }

    label {
      display: block; font-size: 11px; font-weight: 500;
      color: var(--text-muted); margin-bottom: 4px;
    }

    input[type="password"], input[type="text"], input[type="number"] {
      width: 100%; box-sizing: border-box;
      font-size: 12px; padding: 6px 8px;
      background: var(--bg-secondary); border: 1px solid var(--border);
      border-radius: 4px; color: var(--text-secondary);
      font-family: var(--font-mono, monospace); outline: none;
      margin-bottom: 10px;
    }
    input:focus { border-color: var(--accent); }

    select {
      width: 100%; box-sizing: border-box;
      font-size: 12px; padding: 6px 8px;
      background: var(--bg-secondary); border: 1px solid var(--border);
      border-radius: 4px; color: var(--text-secondary);
      font-family: var(--font-sans); outline: none;
      margin-bottom: 10px;
      cursor: pointer;
    }
    select:focus { border-color: var(--accent); }

    .save-btn {
      width: 100%; padding: 6px; font-size: 12px;
      background: var(--accent); color: #fff; border: none;
      border-radius: 4px; cursor: pointer; font-family: var(--font-sans);
      font-weight: 500;
    }
    .save-btn:hover { opacity: 0.9; }
    .save-btn:disabled { opacity: 0.5; cursor: default; }

    .hint {
      font-size: 10px; color: var(--text-muted); margin-top: 8px;
      line-height: 1.4;
    }
    .hint a { color: var(--accent); }

    .section-divider {
      border: none; border-top: 1px solid var(--border);
      margin: 12px 0;
    }
    .section-title {
      font-size: 11px; font-weight: 600; color: var(--text-muted);
      margin-bottom: 8px;
    }
  `;

  @state() private open = false;
  @state() private key = '';
  @state() private model = '';
  @state() private concurrency = 4;
  @state() private bugsUrl = '';
  @state() private bugsUser = '';
  @state() private bugsPass = '';

  connectedCallback() {
    super.connectedCallback();
    this.key = getStoredKey();
    this.model = getStoredModel();
    this.concurrency = getStoredConcurrency();
    const bugsConfig = getSimilarBugsConfig();
    this.bugsUrl = bugsConfig.url;
    this.bugsUser = bugsConfig.user;
    this.bugsPass = bugsConfig.pass;
    this._clickOutside = (e: MouseEvent) => {
      if (this.open) {
        const path = e.composedPath();
        if (!path.includes(this)) {
          this.open = false;
        }
      }
    };
    document.addEventListener('click', this._clickOutside);
  }

  disconnectedCallback() {
    super.disconnectedCallback();
    if (this._clickOutside) document.removeEventListener('click', this._clickOutside);
  }
  private _clickOutside: ((e: MouseEvent) => void) | null = null;

  get hasKey(): boolean { return this.key.length > 0; }

  render() {
    const configured = this.hasKey;
    const modelLabel = AI_MODELS.find(m => m.value === this.model)?.label || 'Select model';

    return html`
      <button class="trigger ${configured ? 'configured' : ''}"
        @click=${() => { this.open = !this.open; }}>
        ${configured ? `AI: ${modelLabel}` : 'Configure AI'}
      </button>
      ${this.open ? html`
        <div class="dropdown">
          <div class="dropdown-title">AI Configuration</div>

          <label>OpenRouter API Key</label>
          <input type="password" placeholder="sk-or-..."
            .value=${this.key}
            @input=${(e: Event) => this.key = (e.target as HTMLInputElement).value}
          />

          <label>Model</label>
          <select .value=${this.model}
            @change=${(e: Event) => this.model = (e.target as HTMLSelectElement).value}>
            ${AI_MODELS.map(m => html`
              <option value=${m.value} ?selected=${m.value === this.model}>
                ${m.label} (${m.provider})
              </option>
            `)}
          </select>

          <label>Concurrency (parallel LLM calls)</label>
          <input type="number" min="1" max="16" style="font-family:var(--font-sans);"
            .value=${String(this.concurrency)}
            @input=${(e: Event) => {
              const n = parseInt((e.target as HTMLInputElement).value, 10);
              if (n >= 1 && n <= 16) this.concurrency = n;
            }}
          />

          <hr class="section-divider" />
          <div class="section-title">Similar Bugs API (optional)</div>

          <label>Endpoint URL</label>
          <input type="text" placeholder="https://..."
            .value=${this.bugsUrl}
            @input=${(e: Event) => this.bugsUrl = (e.target as HTMLInputElement).value}
          />

          <label>Username</label>
          <input type="text" placeholder="username"
            .value=${this.bugsUser}
            @input=${(e: Event) => this.bugsUser = (e.target as HTMLInputElement).value}
          />

          <label>Password</label>
          <input type="password" placeholder="password"
            .value=${this.bugsPass}
            @input=${(e: Event) => this.bugsPass = (e.target as HTMLInputElement).value}
          />

          <button class="save-btn" @click=${this.save}
            ?disabled=${!this.key.trim()}>
            Save
          </button>

          <div class="hint">
            Get an API key at <a href="https://openrouter.ai/keys" target="_blank">openrouter.ai/keys</a>.
            Key is stored locally in your browser.
          </div>
        </div>
      ` : nothing}
    `;
  }

  private save() {
    setStoredKey(this.key.trim());
    setStoredModel(this.model);
    setStoredConcurrency(this.concurrency);
    setSimilarBugsConfig(this.bugsUrl.trim(), this.bugsUser.trim(), this.bugsPass.trim());
    this.open = false;
    this.dispatchEvent(new CustomEvent('ai-config-changed', {
      bubbles: true, composed: true,
    }));
  }
}
