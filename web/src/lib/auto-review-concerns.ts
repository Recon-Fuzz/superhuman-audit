/**
 * AI review of automated concerns (SecurityFindings + ArithChecks).
 *
 * Groups concerns by contract/function, sends them to the AI with code context,
 * and gets back label assessments + bug reports.
 */
import type { FindingCategory, FindingSeverity } from '../types';
import { getStoredKey, getStoredModel, getStoredConcurrency } from './ai-config';
import { addAuditEntry, extractUsage } from './audit-trail';
import { ALL_LABELS, formatLabelsForPrompt } from './master-bugs';

// ─── Types ──────────────────────────────────────────────────────────────────────

export interface ConcernForReview {
  key: string;
  category: FindingCategory;
  severity: FindingSeverity;
  label: string;
  codeFingerprint: string;
  locations: { contractName: string; functionName: string }[];
  // Extra context
  callKind?: string;
  stateWritesAfter?: string[];
  stateReadsBefore?: string[];
  stateMutations?: string[];
  visibility?: string;
  check?: string;
  opText?: string;
  bound?: string;
}

export interface ConcernReviewResult {
  concernKey: string;
  status: 'safe' | 'issue' | 'not-sure';
  note: string;
  /** Master bug label if the AI maps this concern to one */
  mappedLabel?: string;
  /** Bug report if the AI identifies a real vulnerability */
  bug?: {
    title: string;
    severity: 'critical' | 'high' | 'medium' | 'low';
    description: string;
  };
}

export interface ConcernReviewProgress {
  total: number;
  completed: number;
  current: string;
}

// ─── Prompt builder ─────────────────────────────────────────────────────────────

function buildConcernsBatchPrompt(concerns: ConcernForReview[]): string {
  const concernBlocks = concerns.map((c, i) => {
    let detail = `**Category:** ${c.category}\n**Severity:** ${c.severity}\n**Description:** ${c.label}`;

    if (c.codeFingerprint) detail += `\n**Code Pattern:**\n\`\`\`solidity\n${c.codeFingerprint}\n\`\`\``;

    if (c.category === 'reentrancy') {
      if (c.callKind) detail += `\n**Call Kind:** ${c.callKind}`;
      if (c.stateWritesAfter?.length) detail += `\n**State writes after call:** ${c.stateWritesAfter.join(', ')}`;
      if (c.stateReadsBefore?.length) detail += `\n**Stale reads before call:** ${c.stateReadsBefore.join(', ')}`;
    } else if (c.category === 'access-control') {
      if (c.visibility) detail += `\n**Visibility:** ${c.visibility}`;
      if (c.stateMutations?.length) detail += `\n**State mutations:** ${c.stateMutations.join(', ')}`;
    } else {
      if (c.check) detail += `\n**Check type:** ${c.check}`;
      if (c.opText) detail += `\n**Operation:** ${c.opText}`;
      if (c.bound) detail += `\n**Bound:** ${c.bound}`;
    }

    const locs = c.locations.map(l => `${l.contractName}.${l.functionName}`);
    const uniqueLocs = [...new Set(locs)];
    detail += `\n**Locations:** ${uniqueLocs.join(', ')}`;

    return `### Concern ${i + 1}: ${c.key}\n${detail}`;
  }).join('\n\n---\n\n');

  const labelsSection = formatLabelsForPrompt(ALL_LABELS);

  return `You are reviewing automated static analysis findings from a Solidity smart contract audit tool.

These findings were detected mechanically — some are real issues, some are false positives (e.g., Solidity 0.8+ has built-in overflow checks, some access control is intentional).

## Automated Concerns

${concernBlocks}

## Vulnerability Taxonomy

${labelsSection}

## Instructions

For EACH concern above, provide:

1. **status**: "safe" (false positive or mitigated by language/framework), "issue" (genuine vulnerability worth investigating), or "not-sure" (needs manual review)
2. **note**: Brief reasoning (1-2 sentences) explaining WHY this status
3. **mappedLabel**: If this concern maps to a label from the taxonomy above, provide it. Otherwise omit.
4. **bug**: ONLY if you are confident this is a real vulnerability, provide a bug object.

Return ONLY a raw JSON object (no markdown fences):

{
  "results": [
    {
      "concernKey": "exact key from the concern header",
      "status": "safe",
      "note": "Solidity 0.8+ has built-in overflow protection",
      "mappedLabel": "math.overflow-underflow"
    },
    {
      "concernKey": "acl:external:totalBadDebt",
      "status": "issue",
      "note": "External function can mutate critical state without any access control",
      "mappedLabel": "access-control.missing-auth",
      "bug": {
        "title": "Missing access control on repaidBadDebt()",
        "severity": "high",
        "description": "The function is external and modifies totalBadDebt without any msg.sender check..."
      }
    }
  ]
}

Rules:
- Assess EVERY concern — do not skip any.
- For arithmetic overflow/underflow on Solidity ≥0.8, default to "safe" unless unchecked{} is used.
- For access control: consider that some functions ARE intended to be callable by anyone (e.g., liquidate, harvest).
- Be concise. Focus on whether this specific finding is actionable.
- Only include "bug" for genuine vulnerabilities, not theoretical concerns.`;
}

// ─── Response parsing ───────────────────────────────────────────────────────────

function extractJSON(text: string): any {
  const cleaned = text.trim();
  try { return JSON.parse(cleaned); } catch {}
  const fenceMatch = cleaned.match(/```(?:json)?\s*([\s\S]*?)```/);
  if (fenceMatch) {
    try { return JSON.parse(fenceMatch[1].trim()); } catch {}
  }
  const objMatch = cleaned.match(/\{[\s\S]*\}/);
  if (objMatch) {
    try { return JSON.parse(objMatch[0]); } catch {}
  }
  throw new Error(`Could not parse AI response as JSON. Response starts: ${text.slice(0, 300)}`);
}

function parseResults(raw: any): ConcernReviewResult[] {
  const results: ConcernReviewResult[] = [];
  for (const r of raw.results || []) {
    if (!r.concernKey) continue;
    // Strip brackets the AI may have copied from the prompt header
    const cleanKey = String(r.concernKey).replace(/^\[|\]$/g, '');
    const status = ['safe', 'issue', 'not-sure'].includes(r.status) ? r.status : 'not-sure';
    const result: ConcernReviewResult = {
      concernKey: cleanKey,
      status,
      note: typeof r.note === 'string' ? r.note : '',
    };
    if (r.mappedLabel && typeof r.mappedLabel === 'string') {
      result.mappedLabel = r.mappedLabel;
    }
    if (r.bug && typeof r.bug === 'object' && r.bug.title) {
      result.bug = {
        title: r.bug.title,
        severity: ['critical', 'high', 'medium', 'low'].includes(r.bug.severity) ? r.bug.severity : 'medium',
        description: typeof r.bug.description === 'string' ? r.bug.description : '',
      };
    }
    results.push(result);
  }
  return results;
}

// ─── API call ───────────────────────────────────────────────────────────────────

async function reviewConcernBatch(
  concerns: ConcernForReview[],
  signal?: AbortSignal,
): Promise<ConcernReviewResult[]> {
  const apiKey = getStoredKey();
  if (!apiKey) throw new Error('No API key configured.');
  const model = getStoredModel();
  const prompt = buildConcernsBatchPrompt(concerns);
  const context = `Concern Review (${concerns.length} concerns)`;
  const t0 = performance.now();

  let responseText = '';
  try {
    const res = await fetch('https://openrouter.ai/api/v1/chat/completions', {
      method: 'POST',
      headers: {
        Authorization: `Bearer ${apiKey}`,
        'Content-Type': 'application/json',
        'HTTP-Referer': 'https://recon.tools',
        'X-Title': 'RECON Concern Review',
      },
      body: JSON.stringify({
        model,
        messages: [{ role: 'user', content: prompt }],
        temperature: 0.1,
      }),
      signal,
    });

    if (!res.ok) {
      const body = await res.text();
      const err = `OpenRouter ${res.status}: ${body.slice(0, 400)}`;
      addAuditEntry({ timestamp: Date.now(), label: 'Concern Review', model, prompt, response: '', durationMs: performance.now() - t0, error: err, context });
      throw new Error(err);
    }

    const data = await res.json();
    const usage = extractUsage(data);
    responseText = data.choices?.[0]?.message?.content || '';
    if (!responseText) {
      const err = 'AI returned an empty response.';
      addAuditEntry({ timestamp: Date.now(), label: 'Concern Review', model, prompt, response: '', durationMs: performance.now() - t0, error: err, context, usage });
      throw new Error(err);
    }

    addAuditEntry({ timestamp: Date.now(), label: 'Concern Review', model, prompt, response: responseText, durationMs: performance.now() - t0, context, usage });
    return parseResults(extractJSON(responseText));
  } catch (err: any) {
    if (err.name === 'AbortError') throw err;
    if (!responseText && !err.message.startsWith('OpenRouter')) {
      addAuditEntry({ timestamp: Date.now(), label: 'Concern Review', model, prompt, response: '', durationMs: performance.now() - t0, error: err.message, context });
    }
    throw err;
  }
}

// ─── Persistence ─────────────────────────────────────────────────────────────────

const CONCERN_RESULTS_KEY = 'solc-concern-review-results';

export function loadConcernReviewResults(): Map<string, ConcernReviewResult> {
  try {
    const raw = localStorage.getItem(CONCERN_RESULTS_KEY);
    if (!raw) return new Map();
    const arr: [string, ConcernReviewResult][] = JSON.parse(raw);
    return new Map(arr);
  } catch {
    return new Map();
  }
}

export function saveConcernReviewResults(results: Map<string, ConcernReviewResult>): void {
  try {
    localStorage.setItem(CONCERN_RESULTS_KEY, JSON.stringify([...results.entries()]));
  } catch (e) {
    console.warn('Failed to save concern review results:', e);
  }
}

// ─── Orchestrator ───────────────────────────────────────────────────────────────

const BATCH_SIZE = 15; // concerns per LLM call

export async function reviewAllConcerns(
  concerns: ConcernForReview[],
  onProgress: (progress: ConcernReviewProgress) => void,
  onBatchResult: (results: ConcernReviewResult[]) => void,
  signal?: AbortSignal,
): Promise<void> {
  // Split into batches
  const batches: ConcernForReview[][] = [];
  for (let i = 0; i < concerns.length; i += BATCH_SIZE) {
    batches.push(concerns.slice(i, i + BATCH_SIZE));
  }

  const concurrency = getStoredConcurrency();
  let completed = 0;
  let idx = 0;

  onProgress({ total: concerns.length, completed: 0, current: '' });

  async function worker() {
    while (idx < batches.length) {
      if (signal?.aborted) return;
      const i = idx++;
      const batch = batches[i];
      const batchLabel = `batch ${i + 1}/${batches.length}`;
      onProgress({ total: concerns.length, completed, current: batchLabel });

      try {
        const results = await reviewConcernBatch(batch, signal);
        onBatchResult(results);
      } catch (err: any) {
        if (err.name === 'AbortError') return;
        console.warn(`Concern review failed for ${batchLabel}:`, err.message);
      }

      completed += batch.length;
    }
  }

  const workers = Array.from(
    { length: Math.min(concurrency, batches.length) },
    () => worker(),
  );
  await Promise.all(workers);

  onProgress({ total: concerns.length, completed: concerns.length, current: '' });
}
