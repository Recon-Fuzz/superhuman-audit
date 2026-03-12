/**
 * Similar bugs: query builders + vector-search API call.
 * Ported from cc-web/lib/similar-bugs.ts, adapted for direct client-side calls.
 */
import type { FunctionCoverage, SemanticClass } from './coverage-classes';
import type { AnnotationStore } from './review-store';
import { addAuditEntry } from './audit-trail';

// ─── Types ──────────────────────────────────────────────────────────────────────

export interface SimilarBugResult {
  id: string;
  title: string;
  severity: string;
  similarity_score: number;
  description: string;
  metadata: {
    category?: string;
    subcategory?: string;
    protocol?: string;
    firm?: string;
  };
}

// ─── Config (localStorage) ──────────────────────────────────────────────────────

const BUGS_URL_KEY = 'recon-similar-bugs-url';
const BUGS_USER_KEY = 'recon-similar-bugs-user';
const BUGS_PASS_KEY = 'recon-similar-bugs-pass';

export function getSimilarBugsConfig(): { url: string; user: string; pass: string } {
  try {
    return {
      url: localStorage.getItem(BUGS_URL_KEY) || (import.meta.env.VITE_SIMILAR_BUGS_URL ?? ''),
      user: localStorage.getItem(BUGS_USER_KEY) || (import.meta.env.VITE_SIMILAR_BUGS_USER ?? ''),
      pass: localStorage.getItem(BUGS_PASS_KEY) || (import.meta.env.VITE_SIMILAR_BUGS_PASS ?? ''),
    };
  } catch { return { url: '', user: '', pass: '' }; }
}

export function setSimilarBugsConfig(url: string, user: string, pass: string): void {
  try {
    localStorage.setItem(BUGS_URL_KEY, url);
    localStorage.setItem(BUGS_USER_KEY, user);
    localStorage.setItem(BUGS_PASS_KEY, pass);
  } catch {}
}

export function hasSimilarBugsConfig(): boolean {
  const c = getSimilarBugsConfig();
  return c.url.length > 0 && c.user.length > 0 && c.pass.length > 0;
}

// ─── Query builders ─────────────────────────────────────────────────────────────

const MAX_QUERY_LENGTH = 2000;

/** Build a text query from a FunctionCoverage for similarity search. */
export function buildFunctionQuery(fc: FunctionCoverage): string {
  const parts: string[] = [];
  parts.push(`${fc.contractName}.${fc.functionName}`);
  if (fc.gates.length > 0) parts.push(`Gates: ${fc.gates.join(", ")}`);
  for (const sc of fc.semanticClasses) {
    if (sc.concerns.length > 0) parts.push(sc.concerns.join(", "));
    if (sc.code) parts.push(sc.code);
  }
  const full = parts.join("\n");
  return full.length > MAX_QUERY_LENGTH ? full.slice(0, MAX_QUERY_LENGTH) : full;
}

/** Build a text query from a single semantic class. */
export function buildClassQuery(fc: FunctionCoverage, sc: SemanticClass, annotations: AnnotationStore): string {
  const parts: string[] = [];
  parts.push(`${fc.contractName}.${fc.functionName} / ${sc.name}`);
  if (fc.gates.length > 0) parts.push(`Gates: ${fc.gates.join(", ")}`);
  if (sc.conditions) parts.push(`Conditions: ${sc.conditions}`);
  if (sc.result) parts.push(`Result: ${sc.result}`);
  if (sc.concerns.length > 0) parts.push(`Concerns: ${sc.concerns.join(", ")}`);

  const key = `${fc.contractName}.${fc.functionName}.${sc.name}`;
  const ann = annotations[key];
  if (ann) {
    if (ann.status) parts.push(`Status: ${ann.status}`);
    if (ann.note) parts.push(`Note: ${ann.note}`);
    for (const [concern, ca] of Object.entries(ann.concernAnnotations || {})) {
      if (ca.status || ca.note) {
        parts.push(`  ${concern}: ${ca.status || ""} ${ca.note || ""}`.trim());
      }
    }
  }

  if (sc.code) parts.push(`\`\`\`solidity\n${sc.code}\n\`\`\``);

  const full = parts.join("\n");
  return full.length > MAX_QUERY_LENGTH ? full.slice(0, MAX_QUERY_LENGTH) : full;
}

// ─── Fetch ──────────────────────────────────────────────────────────────────────

export async function fetchSimilarBugs(
  text: string,
  topK = 15,
  signal?: AbortSignal,
): Promise<SimilarBugResult[]> {
  const config = getSimilarBugsConfig();
  if (!config.url || !config.user || !config.pass) {
    throw new Error('Similar bugs API not configured. Open AI Settings to set URL, username, and password.');
  }

  const auth = btoa(`${config.user}:${config.pass}`);
  const t0 = performance.now();

  // In dev, Vite proxies /api/similar-bugs to the real endpoint
  const fetchUrl = '/api/similar-bugs';

  const res = await fetch(fetchUrl, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      Authorization: `Basic ${auth}`,
    },
    body: JSON.stringify({ text, top_k: topK }),
    signal,
  });

  const durationMs = performance.now() - t0;

  if (!res.ok) {
    const errText = await res.text().catch(() => '');
    const err = `Similar bugs API ${res.status}: ${errText.slice(0, 400)}`;
    addAuditEntry({ timestamp: Date.now(), label: 'Similar Bugs', model: 'vector-search', prompt: text, response: '', durationMs, error: err });
    throw new Error(err);
  }

  const data = await res.json();
  const results: SimilarBugResult[] = data.results ?? [];

  addAuditEntry({
    timestamp: Date.now(),
    label: 'Similar Bugs',
    model: 'vector-search',
    prompt: text,
    response: JSON.stringify(results.map(r => ({ title: r.title, score: r.similarity_score, severity: r.severity })), null, 1),
    durationMs,
  });

  return results;
}
