/**
 * Audit trail: logs every LLM call with label, prompt, response, and metadata.
 * Stored in memory (not localStorage) — cleared on page refresh.
 */

export interface UsageInfo {
  promptTokens: number;
  completionTokens: number;
  totalTokens: number;
  /** Tokens served from prompt cache (subset of promptTokens) */
  cacheReadTokens?: number;
  /** Tokens written to prompt cache */
  cacheWriteTokens?: number;
  /** Cost in USD — computed from model pricing × token counts */
  cost?: number;
}

export interface AuditEntry {
  id: number;
  timestamp: number;
  label: string;           // e.g. "AI Review", "Scope Setup"
  model: string;
  prompt: string;
  response: string;
  durationMs: number;
  error?: string;
  /** Extra context like contract/function/class name */
  context?: string;
  /** Token usage and cost */
  usage?: UsageInfo;
}

let _entries: AuditEntry[] = [];
let _nextId = 1;

export function addAuditEntry(entry: Omit<AuditEntry, 'id'>): AuditEntry {
  const full: AuditEntry = { ...entry, id: _nextId++ };
  _entries.push(full);

  // If we have tokens but no cost, try to compute it asynchronously
  if (full.usage && full.usage.cost == null && full.usage.totalTokens > 0) {
    getModelPricing(full.model).then(pricing => {
      if (pricing && full.usage) {
        full.usage.cost =
          full.usage.promptTokens * pricing.prompt +
          full.usage.completionTokens * pricing.completion;
        window.dispatchEvent(new Event('audit-trail-updated'));
      }
    });
  }

  window.dispatchEvent(new Event('audit-trail-updated'));
  return full;
}

export function getAuditEntries(): AuditEntry[] {
  return _entries;
}

export function clearAuditTrail(): void {
  _entries = [];
  _nextId = 1;
  window.dispatchEvent(new Event('audit-trail-updated'));
}

/** Extract usage info from an OpenRouter response JSON. */
export function extractUsage(data: any): UsageInfo | undefined {
  const u = data?.usage;
  if (!u) return undefined;
  const info: UsageInfo = {
    promptTokens: u.prompt_tokens || 0,
    completionTokens: u.completion_tokens || 0,
    totalTokens: u.total_tokens || (u.prompt_tokens || 0) + (u.completion_tokens || 0),
  };
  // OpenRouter returns cache stats in prompt_tokens_details or cache_read_input_tokens
  const details = u.prompt_tokens_details;
  if (details?.cached_tokens) info.cacheReadTokens = details.cached_tokens;
  if (u.cache_read_input_tokens) info.cacheReadTokens = u.cache_read_input_tokens;
  if (u.cache_creation_input_tokens) info.cacheWriteTokens = u.cache_creation_input_tokens;
  return info;
}

/** Get aggregate totals across all entries. */
export function getAuditTotals(): { totalCalls: number; totalTokens: number; totalCost: number; totalDurationMs: number } {
  let totalTokens = 0, totalCost = 0, totalDurationMs = 0;
  for (const e of _entries) {
    if (e.usage) {
      totalTokens += e.usage.totalTokens;
      if (e.usage.cost != null) totalCost += e.usage.cost;
    }
    totalDurationMs += e.durationMs;
  }
  return { totalCalls: _entries.length, totalTokens, totalCost, totalDurationMs };
}

// ─── Model pricing cache ────────────────────────────────────────────────────────

interface ModelPricing {
  prompt: number;     // cost per token
  completion: number; // cost per token
}

/** Cache: model id → pricing. Fetched once from OpenRouter. */
const _pricingCache = new Map<string, ModelPricing>();
let _pricingFetchPromise: Promise<void> | null = null;

async function fetchAllPricing(): Promise<void> {
  if (_pricingCache.size > 0) return;
  try {
    const res = await fetch('https://openrouter.ai/api/v1/models');
    if (!res.ok) return;
    const data = await res.json();
    for (const m of data.data || []) {
      if (m.id && m.pricing) {
        _pricingCache.set(m.id, {
          prompt: parseFloat(m.pricing.prompt) || 0,
          completion: parseFloat(m.pricing.completion) || 0,
        });
      }
    }
  } catch {
    // Silently fail — cost just won't show
  }
}

async function getModelPricing(modelId: string): Promise<ModelPricing | null> {
  if (_pricingCache.has(modelId)) return _pricingCache.get(modelId)!;
  // Deduplicate concurrent fetches
  if (!_pricingFetchPromise) {
    _pricingFetchPromise = fetchAllPricing();
  }
  await _pricingFetchPromise;
  return _pricingCache.get(modelId) || null;
}
