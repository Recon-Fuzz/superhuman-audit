/**
 * Shared AI configuration: API key + model selection.
 * Persisted in localStorage, used by all AI features (auto-review, auto-setup).
 */

export const AI_KEY_STORAGE = "recon-openrouter-key";
export const AI_MODEL_STORAGE = "recon-ai-model";

export interface AIModel {
  label: string;
  value: string;
  provider: string;
}

export const AI_MODELS: AIModel[] = [
  { label: "Gemini 3 Flash",    value: "google/gemini-3-flash-preview",     provider: "Google" },
  { label: "Gemini 2.5 Flash",  value: "google/gemini-2.5-flash",           provider: "Google" },
  { label: "Claude Sonnet 4.6", value: "anthropic/claude-sonnet-4.6",       provider: "Anthropic" },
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
