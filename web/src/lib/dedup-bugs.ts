/**
 * Bug report deduplication: two-pass approach.
 *   1. Cheap text similarity (cosine on TF-weighted word tokens) to find candidate groups
 *   2. LLM confirmation + merge for each group
 *   3. LLM title scan for missed duplicates → LLM merge round 2
 *
 * Ported from cc-web/lib/dedup-bugs.ts, adapted for StoredBug.
 */
import type { StoredBug } from '../components/findings-view';
import { getStoredKey, getStoredModel } from './ai-config';
import { addAuditEntry, extractUsage } from './audit-trail';

// ─── Text similarity ────────────────────────────────────────────────────────────

/** Split camelCase / PascalCase / snake_case into individual words */
function splitCompound(word: string): string[] {
  return word
    .replace(/([a-z])([A-Z])/g, '$1 $2')
    .replace(/([A-Z]+)([A-Z][a-z])/g, '$1 $2')
    .replace(/_/g, ' ')
    .toLowerCase()
    .split(/\s+/)
    .filter((w) => w.length > 1);
}

/** Tokenise text into lowercase word tokens, splitting compounds */
function tokenize(text: string): string[] {
  const raw = text.replace(/[*`#\[\]()>]/g, ' ').replace(/[^a-zA-Z0-9_\s]/g, ' ');
  const words = raw.split(/\s+/).filter((w) => w.length > 1);
  const tokens: string[] = [];
  for (const w of words) {
    tokens.push(...splitCompound(w));
  }
  return tokens;
}

/** Convert token list to frequency map */
function tokenFreq(tokens: string[]): Map<string, number> {
  const freq = new Map<string, number>();
  for (const t of tokens) {
    freq.set(t, (freq.get(t) || 0) + 1);
  }
  return freq;
}

/** Cosine similarity between two frequency maps (TF-weighted) */
function cosineSimilarity(a: Map<string, number>, b: Map<string, number>): number {
  let dot = 0, normA = 0, normB = 0;
  for (const [word, freqA] of a) {
    normA += freqA * freqA;
    const freqB = b.get(word) || 0;
    dot += freqA * freqB;
  }
  for (const [, freqB] of b) {
    normB += freqB * freqB;
  }
  const denom = Math.sqrt(normA) * Math.sqrt(normB);
  return denom === 0 ? 0 : dot / denom;
}

/** Check if two bugs share a function location */
function sameLocation(a: StoredBug, b: StoredBug): boolean {
  return a.contractName === b.contractName && a.functionName === b.functionName;
}

/** Combined text from a bug for comparison (title weighted 2x) */
function bugText(bug: StoredBug): string {
  return `${bug.title} ${bug.title} ${bug.description}`;
}

/** Compute similarity score between two bugs (0–1) */
function bugSimilarity(
  a: StoredBug, b: StoredBug,
  freqA: Map<string, number>, freqB: Map<string, number>,
): number {
  const textSim = cosineSimilarity(freqA, freqB);
  const locationBoost = sameLocation(a, b) ? 0.1 : 0;
  return Math.min(textSim + locationBoost, 1.0);
}

// ─── Candidate grouping ─────────────────────────────────────────────────────────

const SIMILARITY_THRESHOLD = 0.45;

export interface DedupCandidate {
  bugs: StoredBug[];
  similarity: number;
}

/**
 * Find groups of candidate duplicates using cosine similarity on TF-weighted tokens.
 * Uses union-find to cluster bugs where any pair exceeds the threshold.
 */
export function findDuplicateCandidates(bugs: StoredBug[]): DedupCandidate[] {
  const active = bugs.filter((b) => !b.dismissed);
  if (active.length < 2) return [];

  const freqs = active.map((b) => tokenFreq(tokenize(bugText(b))));

  // Union-find
  const parent = active.map((_, i) => i);
  const rank = active.map(() => 0);
  function find(i: number): number {
    while (parent[i] !== i) {
      parent[i] = parent[parent[i]];
      i = parent[i];
    }
    return i;
  }
  function union(a: number, b: number) {
    const ra = find(a), rb = find(b);
    if (ra === rb) return;
    if (rank[ra] < rank[rb]) parent[ra] = rb;
    else if (rank[ra] > rank[rb]) parent[rb] = ra;
    else { parent[rb] = ra; rank[ra]++; }
  }

  // Pairwise similarity
  const pairSim: Record<string, number> = {};
  for (let i = 0; i < active.length; i++) {
    for (let j = i + 1; j < active.length; j++) {
      const sim = bugSimilarity(active[i], active[j], freqs[i], freqs[j]);
      if (sim >= SIMILARITY_THRESHOLD) {
        union(i, j);
        const key = `${Math.min(i, j)}-${Math.max(i, j)}`;
        pairSim[key] = sim;
      }
    }
  }

  // Collect groups
  const groups: Record<number, number[]> = {};
  for (let i = 0; i < active.length; i++) {
    const root = find(i);
    if (!groups[root]) groups[root] = [];
    groups[root].push(i);
  }

  const candidates: DedupCandidate[] = [];
  for (const indices of Object.values(groups)) {
    if (indices.length < 2) continue;
    let maxSim = 0;
    for (let a = 0; a < indices.length; a++) {
      for (let b = a + 1; b < indices.length; b++) {
        const key = `${Math.min(indices[a], indices[b])}-${Math.max(indices[a], indices[b])}`;
        if (pairSim[key] > maxSim) maxSim = pairSim[key];
      }
    }
    candidates.push({ bugs: indices.map((i) => active[i]), similarity: maxSim });
  }

  return candidates.sort((a, b) => b.similarity - a.similarity);
}

// ─── LLM deduplication ──────────────────────────────────────────────────────────

interface LLMDedupResult {
  groups: {
    mergedTitle: string;
    mergedSeverity: 'critical' | 'high' | 'medium' | 'low';
    mergedDescription: string;
    bugIds: string[];
  }[];
  unique: string[];
}

function buildDedupPrompt(candidates: DedupCandidate[]): string {
  const bugsSection = candidates
    .flatMap((c) => c.bugs)
    .map((b) =>
      `### Bug ID: ${b.id}
**Title:** ${b.title}
**Severity:** ${b.severity}
**Location:** ${b.contractName}.${b.functionName} / ${b.className}
**Description:**
${b.description.slice(0, 1000)}`)
    .join('\n\n');

  return `You are deduplicating vulnerability/bug reports from a smart contract audit.

Below are bug reports that have been flagged as potential duplicates based on text similarity.
Your job is to:

1. **Identify true duplicates** — reports describing the SAME root-cause vulnerability, even if found in different functions or worded differently.
2. **Merge duplicates** — produce one consolidated title, the highest severity among the group, and a merged description that combines the best insights from all reports.
3. **Keep unique reports** — reports that describe genuinely different issues should NOT be merged.

## Bug Reports

${bugsSection}

## Instructions

Return ONLY a raw JSON object (no markdown fences):

{
  "groups": [
    {
      "mergedTitle": "Consolidated title for the issue",
      "mergedSeverity": "critical | high | medium | low",
      "mergedDescription": "Merged description combining insights from all duplicates",
      "bugIds": ["id1", "id2"]
    }
  ],
  "unique": ["id3", "id4"]
}

Rules:
- Every bug ID from the input MUST appear in exactly one group or in "unique".
- Only merge bugs that describe the SAME root vulnerability. Different bugs in the same contract are NOT duplicates.
- When merging, pick the highest severity among the group.
- The merged description should be comprehensive — combine analysis, recommendations, and context from all reports.
- If ALL bugs are unique, return empty groups and all IDs in unique.`;
}

function extractJSON(text: string): any {
  const cleaned = text.trim();
  try { return JSON.parse(cleaned); } catch {}
  const fence = cleaned.match(/```(?:json)?\s*([\s\S]*?)```/);
  if (fence) { try { return JSON.parse(fence[1].trim()); } catch {} }
  const obj = cleaned.match(/\{[\s\S]*\}/);
  if (obj) { try { return JSON.parse(obj[0]); } catch {} }
  throw new Error('Could not parse LLM dedup response as JSON');
}

async function llmDedup(
  candidates: DedupCandidate[],
  signal?: AbortSignal,
): Promise<LLMDedupResult> {
  const apiKey = getStoredKey();
  if (!apiKey) throw new Error('No API key set');
  const model = getStoredModel();
  const prompt = buildDedupPrompt(candidates);
  const context = `Dedup merge (${candidates.reduce((s, c) => s + c.bugs.length, 0)} bugs)`;
  const t0 = performance.now();

  const res = await fetch('https://openrouter.ai/api/v1/chat/completions', {
    method: 'POST',
    headers: {
      Authorization: `Bearer ${apiKey}`,
      'Content-Type': 'application/json',
      'HTTP-Referer': 'https://recon.tools',
      'X-Title': 'RECON Dedup',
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
    addAuditEntry({ timestamp: Date.now(), label: 'Dedup Merge', model, prompt, response: '', durationMs: performance.now() - t0, error: err, context });
    throw new Error(err);
  }

  const data = await res.json();
  const usage = extractUsage(data);
  const content = data.choices?.[0]?.message?.content || '';
  addAuditEntry({ timestamp: Date.now(), label: 'Dedup Merge', model, prompt, response: content, durationMs: performance.now() - t0, context, usage });

  if (!content) throw new Error('LLM returned empty response for dedup');
  return extractJSON(content) as LLMDedupResult;
}

// ─── LLM title scan (round 2) ────────────────────────────────────────────────────

interface TitleScanResult {
  groups: string[][];
}

function buildTitleScanPrompt(bugs: StoredBug[]): string {
  const listing = bugs
    .map((b) => `- ID: ${b.id} | Severity: ${b.severity} | Location: ${b.contractName}.${b.functionName} | Title: ${b.title}`)
    .join('\n');

  return `You are reviewing vulnerability findings from a smart contract audit for duplicates.

A first pass already merged obvious text-similar duplicates. Now review ALL remaining finding titles below and identify any that describe the SAME root-cause vulnerability despite different wording.

## Findings

${listing}

## Instructions

Group any findings that are likely duplicates (same root cause, even if different wording or location).
Do NOT group findings that are merely in the same category — only group true duplicates.

Return ONLY a raw JSON object (no markdown fences):

{
  "groups": [
    ["id1", "id2"],
    ["id3", "id4", "id5"]
  ]
}

If there are NO duplicates, return: { "groups": [] }

Rules:
- Only group findings with the same root-cause vulnerability.
- "Reentrancy in X" and "Reentrancy in Y" are NOT duplicates unless they share the same root cause.
- Be conservative — when in doubt, do NOT group.`;
}

async function llmTitleScan(
  bugs: StoredBug[],
  signal?: AbortSignal,
): Promise<TitleScanResult> {
  const apiKey = getStoredKey();
  if (!apiKey) throw new Error('No API key set');
  const model = getStoredModel();
  const prompt = buildTitleScanPrompt(bugs);
  const context = `Dedup title scan (${bugs.length} bugs)`;
  const t0 = performance.now();

  const res = await fetch('https://openrouter.ai/api/v1/chat/completions', {
    method: 'POST',
    headers: {
      Authorization: `Bearer ${apiKey}`,
      'Content-Type': 'application/json',
      'HTTP-Referer': 'https://recon.tools',
      'X-Title': 'RECON Dedup Scan',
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
    addAuditEntry({ timestamp: Date.now(), label: 'Dedup Scan', model, prompt, response: '', durationMs: performance.now() - t0, error: err, context });
    throw new Error(err);
  }

  const data = await res.json();
  const usage = extractUsage(data);
  const content = data.choices?.[0]?.message?.content || '';
  addAuditEntry({ timestamp: Date.now(), label: 'Dedup Scan', model, prompt, response: content, durationMs: performance.now() - t0, context, usage });

  if (!content) throw new Error('LLM returned empty response for title scan');
  const parsed = extractJSON(content);
  return {
    groups: (parsed.groups || []).filter((g: any) => Array.isArray(g) && g.length >= 2),
  };
}

// ─── Merge helper ────────────────────────────────────────────────────────────────

/** Apply LLM merge results to a bug list. Returns [updatedBugs, mergedCount]. */
function applyMerges(
  bugs: StoredBug[],
  result: LLMDedupResult,
): [StoredBug[], number] {
  const bugMap = new Map(bugs.map((b) => [b.id, b]));
  const removedIds = new Set<string>();

  for (const group of result.groups) {
    if (group.bugIds.length < 2) continue;

    // Keep the first bug, update it with merged info
    const primaryId = group.bugIds[0];
    const primary = bugMap.get(primaryId);
    if (!primary) continue;

    // Collect all unique locations
    const locations: string[] = [];
    for (const id of group.bugIds) {
      const b = bugMap.get(id);
      if (!b) continue;
      const loc = `${b.contractName}.${b.functionName}`;
      if (!locations.includes(loc)) locations.push(loc);
    }

    primary.title = group.mergedTitle;
    primary.severity = group.mergedSeverity;
    primary.description = group.mergedDescription;
    if (locations.length > 1) {
      (primary as any).mergedLocations = locations;
    }

    for (let i = 1; i < group.bugIds.length; i++) {
      removedIds.add(group.bugIds[i]);
    }
  }

  return [bugs.filter((b) => !removedIds.has(b.id)), removedIds.size];
}

// ─── Orchestrator ────────────────────────────────────────────────────────────────

export interface DedupProgress {
  phase: 'similarity' | 'llm-merge' | 'llm-scan' | 'llm-merge-2' | 'done';
  candidateGroups: number;
  candidateBugs: number;
  detail?: string;
}

/**
 * Run full deduplication pipeline (3 passes):
 *   1. Text similarity → candidate groups
 *   2. LLM confirms + merges those groups
 *   3. LLM scans all remaining titles → flags more groups → LLM merges those
 */
export async function deduplicateBugs(
  bugs: StoredBug[],
  onProgress?: (progress: DedupProgress) => void,
  signal?: AbortSignal,
): Promise<StoredBug[]> {
  let currentBugs = [...bugs];
  let totalMerged = 0;

  // ── Round 1: Text similarity + LLM merge ───────────────────────────────
  onProgress?.({ phase: 'similarity', candidateGroups: 0, candidateBugs: 0 });
  const candidates = findDuplicateCandidates(currentBugs);

  if (candidates.length > 0) {
    const totalCandidateBugs = candidates.reduce((s, c) => s + c.bugs.length, 0);
    onProgress?.({
      phase: 'llm-merge',
      candidateGroups: candidates.length,
      candidateBugs: totalCandidateBugs,
      detail: `Round 1: ${candidates.length} groups from text similarity`,
    });

    const result = await llmDedup(candidates, signal);
    const [merged, count] = applyMerges(currentBugs, result);
    currentBugs = merged;
    totalMerged += count;
  }

  if (signal?.aborted) return currentBugs;

  // ── Round 2: LLM title scan + LLM merge ────────────────────────────────
  const activeBugs = currentBugs.filter((b) => !b.dismissed);
  if (activeBugs.length >= 2) {
    onProgress?.({
      phase: 'llm-scan',
      candidateGroups: 0,
      candidateBugs: activeBugs.length,
      detail: `Round 2: LLM scanning ${activeBugs.length} titles`,
    });

    const scanResult = await llmTitleScan(activeBugs, signal);

    if (scanResult.groups.length > 0 && !signal?.aborted) {
      const bugMap = new Map(currentBugs.map((b) => [b.id, b]));
      const round2Candidates: DedupCandidate[] = scanResult.groups
        .map((ids) => ({
          bugs: ids.map((id) => bugMap.get(id)).filter(Boolean) as StoredBug[],
          similarity: 0,
        }))
        .filter((c) => c.bugs.length >= 2);

      if (round2Candidates.length > 0) {
        const r2Bugs = round2Candidates.reduce((s, c) => s + c.bugs.length, 0);
        onProgress?.({
          phase: 'llm-merge-2',
          candidateGroups: round2Candidates.length,
          candidateBugs: r2Bugs,
          detail: `Round 2: LLM merging ${round2Candidates.length} groups`,
        });

        const result2 = await llmDedup(round2Candidates, signal);
        const [merged2, count2] = applyMerges(currentBugs, result2);
        currentBugs = merged2;
        totalMerged += count2;
      }
    }
  }

  onProgress?.({
    phase: 'done',
    candidateGroups: candidates.length,
    candidateBugs: totalMerged,
    detail: totalMerged > 0 ? `Merged ${totalMerged} duplicates` : 'No duplicates found',
  });

  return currentBugs;
}
