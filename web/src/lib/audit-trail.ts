/**
 * Audit trail: logs every LLM call with label, prompt, response, and metadata.
 * Stored in memory (not localStorage) — cleared on page refresh.
 */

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
