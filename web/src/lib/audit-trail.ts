/**
 * Audit trail: logs every LLM call with label, prompt, response, and metadata.
 * Stored in memory (not localStorage) — cleared on page refresh.
 */

export interface UsageInfo {
  promptTokens: number;
  completionTokens: number;
  totalTokens: number;
  /** Cost in USD (from OpenRouter's response) */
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
  return {
    promptTokens: u.prompt_tokens || 0,
    completionTokens: u.completion_tokens || 0,
    totalTokens: u.total_tokens || (u.prompt_tokens || 0) + (u.completion_tokens || 0),
    // OpenRouter includes cost in some responses
    cost: typeof data.usage?.total_cost === 'number' ? data.usage.total_cost : undefined,
  };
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
