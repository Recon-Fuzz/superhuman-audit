/**
 * Shared AI configuration: API key + model selection.
 * Persisted in localStorage, used by all AI features (auto-review, auto-setup).
 */

export const AI_KEY_STORAGE = "recon-openrouter-key";
export const AI_MODEL_STORAGE = "recon-ai-model";
export const AI_CONCURRENCY_STORAGE = "recon-ai-concurrency";
export const DEFAULT_CONCURRENCY = 4;

export interface AIModel {
  label: string;
  value: string;
  provider: string;
}

export const AI_MODELS: AIModel[] = [
  { label: "Gemini 3 Flash",    value: "google/gemini-3-flash-preview",     provider: "Google" },
  { label: "Claude Sonnet 4.6", value: "anthropic/claude-sonnet-4.6",       provider: "Anthropic" },
  { label: "Claude Opus 4.6",   value: "anthropic/claude-opus-4.6",         provider: "Anthropic" },
];

export const DEFAULT_MODEL = AI_MODELS[0].value;

export function getStoredKey(): string {
  try { return localStorage.getItem(AI_KEY_STORAGE) || (import.meta.env.VITE_OPENROUTER_KEY ?? ''); } catch { return ''; }
}

export function setStoredKey(key: string): void {
  try { localStorage.setItem(AI_KEY_STORAGE, key); } catch {}
}

export function getStoredModel(): string {
  try { return localStorage.getItem(AI_MODEL_STORAGE) || DEFAULT_MODEL; } catch { return DEFAULT_MODEL; }
}

export function setStoredModel(model: string): void {
  try { localStorage.setItem(AI_MODEL_STORAGE, model); } catch {}
}

export function getStoredConcurrency(): number {
  try {
    const v = localStorage.getItem(AI_CONCURRENCY_STORAGE);
    if (v) { const n = parseInt(v, 10); if (n >= 1 && n <= 16) return n; }
  } catch {}
  return DEFAULT_CONCURRENCY;
}

export function setStoredConcurrency(n: number): void {
  try { localStorage.setItem(AI_CONCURRENCY_STORAGE, String(Math.max(1, Math.min(16, n)))); } catch {}
}
