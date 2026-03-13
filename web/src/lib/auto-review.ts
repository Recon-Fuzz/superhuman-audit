/**
 * AI auto-review: visits each coverage class individually, assesses concern labels,
 * and provides reasoning. Calls OpenRouter directly from the client.
 *
 * Ported from cc-web/lib/auto-review.ts.
 */
import type { FunctionCoverage, SemanticClass } from './coverage-classes';
import type { Annotation, ConcernAnnotation, ReviewStatus } from './review-store';
import type { StateVarAccess } from '../types';
import { addAuditEntry, extractUsage } from './audit-trail';
import { ALL_LABELS, formatLabelsForPrompt } from './master-bugs';

// ─── Types ──────────────────────────────────────────────────────────────────────

export interface StorageInfo {
  /** Mutable state variables for the contract */
  vars: { name: string; typeString: string }[];
  /** Storage var names this function reads */
  reads: string[];
  /** Storage var names this function writes */
  writes: string[];
}

export interface ClassReviewInput {
  semanticClass: SemanticClass;
  functionName: string;
  contractName: string;
  gates: string[];
  setupConfigSpec: object;
  storageInfo: StorageInfo | null;
}

export interface ConcernResult {
  label: string;
  status: "safe" | "issue" | "not-sure";
  note: string;
}

export interface BugResult {
  title: string;
  severity: "critical" | "high" | "medium" | "low";
  description: string;
  kind?: "valid-bug" | "verify-via-traversal";
  invariant?: { description: string; assert: string };
}

export interface ClassReviewOutput {
  concerns: ConcernResult[];
  classNote: string;
  bugs: BugResult[];
}

export interface ReviewProgress {
  total: number;
  completed: number;
  current: string;
}

// ─── Prompt builder ─────────────────────────────────────────────────────────────

export function buildClassReviewPrompt(input: ClassReviewInput): string {
  const sc = input.semanticClass;

  // Deployment context — compact, truncated
  const MAX_SPEC = 4000;
  let specStr = JSON.stringify(input.setupConfigSpec, null, 1);
  if (specStr.length > MAX_SPEC) {
    specStr = specStr.slice(0, MAX_SPEC) + "\n... (truncated)";
  }

  // Storage info
  let storageSection = "(no storage data available)";
  if (input.storageInfo) {
    const varLines =
      input.storageInfo.vars.length > 0
        ? input.storageInfo.vars.map(v => `  - ${v.name}: ${v.typeString}`).join("\n")
        : "  (none)";
    const reads =
      input.storageInfo.reads.length > 0
        ? input.storageInfo.reads.join(", ")
        : "(none)";
    const writes =
      input.storageInfo.writes.length > 0
        ? input.storageInfo.writes.join(", ")
        : "(none)";
    storageSection = `**Mutable Storage Variables:**\n${varLines}\n\n**This function reads:** ${reads}\n**This function writes:** ${writes}`;
  }

  // Existing concerns — may be old free-form or new taxonomy labels
  const concernsList =
    sc.concerns.length > 0
      ? sc.concerns.map((c) => `  - ${c}`).join("\n")
      : "  (none)";

  // Vulnerability taxonomy labels
  const labelsSection = formatLabelsForPrompt(ALL_LABELS);

  return `You are reviewing a single semantic coverage class from a Solidity smart contract audit.

## Deployment Context
\`\`\`json
${specStr}
\`\`\`

## Contract Storage
${storageSection}

## Function
**Name:** ${input.contractName}.${input.functionName}
**Gates:** ${input.gates.length > 0 ? input.gates.join(", ") : "(none)"}

## Semantic Class: ${sc.name}
**Paths:** ${sc.pathCount}
**Result:** ${sc.result}
**Conditions:** ${sc.conditions}

**Important context:** The code below is a FLATTENED view of a single execution path.
All branch decisions (if/else) have already been resolved — only the taken branch's
code appears. If you see a variable assigned multiple times, each assignment comes
from a DIFFERENT branch of an if/else chain (the untaken branch was removed).
Do NOT flag sequential assignments to the same variable as "shadowing" or "overwrite"
bugs — they represent mutually exclusive branches that were linearized.

**Note:** Condition labels use raw variable names from the source code. A struct field
may temporarily hold intermediate values (e.g., an address nonce) before being assigned
its final value. Interpret conditions in context of the code flow.

**Existing Concerns:**
${concernsList}

**Code:**
\`\`\`solidity
${sc.code}
\`\`\`

## Vulnerability Taxonomy

Below are the 51 known vulnerability labels from real smart contract audits. Use ONLY these labels for your concerns. Each label maps to a well-documented vulnerability pattern.

${labelsSection}

## Instructions

1. **Assess each existing concern** listed above. For each, determine:
   - \`status\`: "safe" (this concern does not apply here), "issue" (this is a real edge case / problem), or "not-sure" (needs further investigation)
   - \`note\`: Brief reasoning (1-2 sentences max)

2. **Flag additional vulnerability labels** from the taxonomy above that are relevant to THIS code path. Only add labels where the code genuinely exhibits the pattern or a plausible variant of it. Do NOT add labels speculatively.

3. **Write a brief class-level note** summarizing the key observation about this class (1-2 sentences).

4. **If you discover an actual vulnerability or bug** (not just a concern label), report it separately in the "bugs" array. Bugs are confirmed or highly-likely issues that could lead to loss of funds, broken invariants, DoS, or other exploitable behavior. Most classes will have no bugs — only report genuine vulnerabilities.

5. **Classify each bug** as one of:
   - \`"valid-bug"\`: concrete, clear evidence of a vulnerability visible in THIS code
   - \`"verify-via-traversal"\`: an omission (missing check/guard/validation) that might be enforced by a caller upstream. Use this when the function itself lacks a check but a caller could be performing it.

6. **For \`verify-via-traversal\` bugs**, include an \`invariant\` object:
   - \`description\`: human-readable statement of what must hold (e.g., "Caller must verify that amount > 0 before calling withdraw")
   - \`assert\`: a Solidity-style assertion that, when broken, confirms the bug (e.g., "assert(amount > 0)")

Return ONLY a raw JSON object (no markdown fences, no text outside JSON):

{
  "concerns": [
    { "label": "math.precision-loss", "status": "issue", "note": "reason" },
    { "label": "validation.missing-check", "status": "safe", "note": "reason" }
  ],
  "classNote": "Brief summary of this class",
  "bugs": [
    {
      "title": "Short descriptive title",
      "severity": "critical | high | medium | low",
      "description": "Detailed description of the vulnerability.",
      "kind": "valid-bug | verify-via-traversal",
      "invariant": { "description": "Human-readable invariant", "assert": "assert(...)" }
    }
  ]
}

Rules:
- Include ALL existing concerns in your response, using their EXACT original label (e.g. "overflow", "truncation") with your assessment.
- ALSO add new concerns using labels from the taxonomy above. These are ADDITIONAL entries, not replacements for existing ones.
- Every concern entry needs a meaningful note explaining your reasoning.
- Be concise. Focus on what matters for THIS specific execution path.
- Do not flag theoretical issues that cannot happen given the conditions shown.
- The "bugs" array should be empty unless you find a genuine vulnerability.`;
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

function parseClassReviewOutput(raw: any): ClassReviewOutput {
  const concerns: ConcernResult[] = [];
  for (const c of raw.concerns || []) {
    if (!c.label || typeof c.label !== "string") continue;
    const status =
      c.status === "safe" || c.status === "issue" || c.status === "not-sure"
        ? c.status : "not-sure";
    concerns.push({
      label: c.label.toLowerCase().trim(),
      status,
      note: typeof c.note === "string" ? c.note : "",
    });
  }

  const bugs: BugResult[] = [];
  for (const b of raw.bugs || []) {
    if (!b.title || typeof b.title !== "string") continue;
    const severity =
      b.severity === "critical" || b.severity === "high" || b.severity === "medium" || b.severity === "low"
        ? b.severity : "medium";
    const kind = b.kind === "verify-via-traversal" ? "verify-via-traversal" as const : "valid-bug" as const;
    const invariant = kind === "verify-via-traversal" && b.invariant &&
      typeof b.invariant.description === "string" && typeof b.invariant.assert === "string"
        ? { description: b.invariant.description, assert: b.invariant.assert }
        : undefined;
    bugs.push({
      title: b.title,
      severity,
      description: typeof b.description === "string" ? b.description : "",
      kind,
      ...(invariant ? { invariant } : {}),
    });
  }

  return {
    concerns,
    classNote: typeof raw.classNote === "string" ? raw.classNote : "",
    bugs,
  };
}

// ─── OpenRouter caller ──────────────────────────────────────────────────────────

export async function reviewSingleClass(
  input: ClassReviewInput,
  apiKey: string,
  model: string,
  signal?: AbortSignal
): Promise<ClassReviewOutput> {
  const prompt = buildClassReviewPrompt(input);
  const context = `${input.contractName}.${input.functionName}.${input.semanticClass.name}`;
  const t0 = performance.now();

  let responseText = '';
  try {
    const res = await fetch("https://openrouter.ai/api/v1/chat/completions", {
      method: "POST",
      headers: {
        Authorization: `Bearer ${apiKey}`,
        "Content-Type": "application/json",
        "HTTP-Referer": "https://recon.tools",
        "X-Title": "RECON Auto-Review",
      },
      body: JSON.stringify({
        model,
        messages: [{ role: "user", content: prompt }],
        temperature: 0.1,
      }),
      signal,
    });

    if (!res.ok) {
      const body = await res.text();
      const err = `OpenRouter ${res.status}: ${body.slice(0, 400)}`;
      addAuditEntry({ timestamp: Date.now(), label: 'AI Review', model, prompt, response: '', durationMs: performance.now() - t0, error: err, context });
      throw new Error(err);
    }

    const data = await res.json();
    const usage = extractUsage(data);
    responseText = data.choices?.[0]?.message?.content || '';
    if (!responseText) {
      const err = 'AI returned an empty response.';
      addAuditEntry({ timestamp: Date.now(), label: 'AI Review', model, prompt, response: '', durationMs: performance.now() - t0, error: err, context, usage });
      throw new Error(err);
    }

    addAuditEntry({ timestamp: Date.now(), label: 'AI Review', model, prompt, response: responseText, durationMs: performance.now() - t0, context, usage });

    const parsed = extractJSON(responseText);
    return parseClassReviewOutput(parsed);
  } catch (err: any) {
    if (err.name === 'AbortError') throw err;
    // If not already logged (re-thrown from above), log now
    if (!responseText && !err.message.startsWith('OpenRouter')) {
      addAuditEntry({ timestamp: Date.now(), label: 'AI Review', model, prompt, response: '', durationMs: performance.now() - t0, error: err.message, context });
    }
    throw err;
  }
}

// ─── Annotation mapper ──────────────────────────────────────────────────────────

export function mapResultToAnnotation(
  result: ClassReviewOutput,
  existingConcerns: string[],
  existingAnnotation: Annotation | undefined
): Partial<Annotation> {
  const existingSet = new Set(existingConcerns);
  const prevAdded = new Set(existingAnnotation?.addedConcerns || []);

  const concernAnnotations: Record<string, ConcernAnnotation> = {
    ...(existingAnnotation?.concernAnnotations || {}),
  };

  const newAddedConcerns: string[] = [...(existingAnnotation?.addedConcerns || [])];

  for (const c of result.concerns) {
    const existing = concernAnnotations[c.label] || { status: null, note: "" };
    concernAnnotations[c.label] = {
      ...existing,
      status: c.status as ReviewStatus,
      note: c.note,
    };

    if (!existingSet.has(c.label) && !prevAdded.has(c.label)) {
      newAddedConcerns.push(c.label);
    }
  }

  const allSafe =
    result.concerns.length === 0 ||
    result.concerns.every((c) => c.status === "safe");

  return {
    note: result.classNote || existingAnnotation?.note || "",
    addedConcerns: newAddedConcerns,
    concernAnnotations,
    ...(allSafe ? { status: "safe" as ReviewStatus } : {}),
  };
}

// ─── Skip check ─────────────────────────────────────────────────────────────────

export function isClassReviewed(ann: Annotation | undefined): boolean {
  if (!ann) return false;
  if (ann.note && ann.note.length > 0) return true;
  const ca = ann.concernAnnotations;
  if (ca && Object.keys(ca).length > 0) {
    return Object.values(ca).some((c) => c.status !== null);
  }
  return false;
}

// ─── Sequential orchestrator ────────────────────────────────────────────────────

/** Build StorageInfo for a given function from the contract's StateVarAccess data. */
export function buildStorageInfo(
  stateVarAnalysis: StateVarAccess[],
  functionName: string,
): StorageInfo {
  const vars: { name: string; typeString: string }[] = [];
  const reads: string[] = [];
  const writes: string[] = [];

  for (const v of stateVarAnalysis) {
    vars.push({ name: v.varName, typeString: v.typeString });
    if (v.readers.some(r => r.funcName === functionName)) {
      reads.push(v.varName);
    }
    if (v.writers.some(w => w.funcName === functionName)) {
      writes.push(v.varName);
    }
  }

  return { vars, reads, writes };
}

export async function reviewAllClasses(
  coverageMap: Map<string, FunctionCoverage[]>,
  apiKey: string,
  model: string,
  setupConfigSpec: object,
  stateVarMap: Map<string, StateVarAccess[]>,
  onProgress: (progress: ReviewProgress) => void,
  onClassResult: (contractKey: string, fc: FunctionCoverage, sc: SemanticClass, result: ClassReviewOutput) => void,
  signal?: AbortSignal,
  existingAnnotations?: Record<string, Annotation>,
  concurrency = 4,
): Promise<void> {
  // Build work items
  interface WorkItem {
    contractKey: string;
    fc: FunctionCoverage;
    sc: SemanticClass;
    input: ClassReviewInput;
  }

  const items: WorkItem[] = [];
  let skipped = 0;

  for (const [contractKey, funcs] of coverageMap) {
    const stateVars = stateVarMap.get(contractKey) || [];
    for (const fc of funcs) {
      const storageInfo = stateVars.length > 0
        ? buildStorageInfo(stateVars, fc.functionName)
        : null;

      for (const sc of fc.semanticClasses) {
        if (existingAnnotations) {
          const key = `${fc.contractName}.${fc.functionName}.${sc.name}`;
          if (isClassReviewed(existingAnnotations[key])) {
            skipped++;
            continue;
          }
        }
        items.push({
          contractKey,
          fc,
          sc,
          input: {
            semanticClass: sc,
            functionName: fc.functionName,
            contractName: fc.contractName || contractKey,
            gates: fc.gates,
            setupConfigSpec,
            storageInfo,
          },
        });
      }
    }
  }

  const total = items.length + skipped;
  let completed = skipped;
  onProgress({ total, completed, current: '' });

  // Concurrent pool
  let idx = 0;

  async function worker() {
    while (idx < items.length) {
      if (signal?.aborted) return;
      const i = idx++;
      const item = items[i];
      onProgress({ total, completed, current: `${item.fc.functionName}.${item.sc.name}` });

      try {
        const result = await reviewSingleClass(item.input, apiKey, model, signal);
        onClassResult(item.contractKey, item.fc, item.sc, result);
      } catch (err: any) {
        if (err.name === 'AbortError') return;
        console.warn(`Auto-review failed for ${item.sc.name}:`, err.message);
      }

      completed++;
    }
  }

  const workers = Array.from({ length: Math.min(concurrency, items.length) }, () => worker());
  await Promise.all(workers);

  onProgress({ total, completed: total, current: '' });
}
