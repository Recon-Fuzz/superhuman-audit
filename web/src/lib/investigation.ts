/**
 * Phase 2: Master Bug Investigation.
 *
 * When a label is flagged as "issue" or "not-sure" during Phase 1 review,
 * this module runs a deep investigation using the full master bug report
 * (root cause, variants, vulnerable/fixed code patterns).
 *
 * Produces finding-quality output grounded in real audit data.
 */
import type { FunctionCoverage, SemanticClass } from './coverage-classes';
import type { Annotation, AnnotationStore } from './review-store';
import { getMasterBug, type MasterBug } from './master-bugs';
import { getStoredKey, getStoredModel, getStoredConcurrency } from './ai-config';
import { addAuditEntry, extractUsage } from './audit-trail';

// ─── Types ──────────────────────────────────────────────────────────────────────

export interface InvestigationTarget {
  label: string;
  contractName: string;
  functionName: string;
  /** All classes in this function that flagged this label */
  classes: {
    sc: SemanticClass;
    status: 'issue' | 'not-sure';
    note: string;
  }[];
  gates: string[];
  sourceCode: string;
}

export interface InvestigationResult {
  label: string;
  contractName: string;
  functionName: string;
  applicable: boolean;
  matchedVariants: string[];
  severity: 'critical' | 'high' | 'medium' | 'low';
  confidence: 'high' | 'medium' | 'low';
  evidence: string;
  exploitScenario: string;
  mitigationsPresent: string;
  recommendation: string;
  classNote: string;
}

export interface InvestigationProgress {
  total: number;
  completed: number;
  current: string;
}

// ─── Persistence ─────────────────────────────────────────────────────────────────

const INVESTIGATION_RESULTS_KEY = 'solc-investigation-results';

export function loadInvestigationResults(): Map<string, InvestigationResult> {
  try {
    const raw = localStorage.getItem(INVESTIGATION_RESULTS_KEY);
    if (!raw) return new Map();
    const arr: [string, InvestigationResult][] = JSON.parse(raw);
    return new Map(arr);
  } catch {
    return new Map();
  }
}

export function saveInvestigationResults(results: Map<string, InvestigationResult>): void {
  try {
    localStorage.setItem(INVESTIGATION_RESULTS_KEY, JSON.stringify([...results.entries()]));
  } catch (e) {
    console.warn('Failed to save investigation results:', e);
  }
}

// ─── Prompt builder ─────────────────────────────────────────────────────────────

function buildInvestigationPrompt(target: InvestigationTarget, masterBug: MasterBug): string {
  const variantsList = masterBug.variants.map((v, i) =>
    `${i + 1}. **${v.name}** [${v.severity}]: ${v.description}`
  ).join('\n');

  const classesSection = target.classes.map(c =>
    `### ${c.sc.name} (${c.status})\n**Conditions:** ${c.sc.conditions}\n**Result:** ${c.sc.result}\n**Review note:** ${c.note}\n\`\`\`solidity\n${c.sc.code}\n\`\`\``
  ).join('\n\n');

  return `You are conducting a deep investigation of a specific vulnerability pattern against a Solidity function.

## Master Bug Report: ${masterBug.label}
**Title:** ${masterBug.title}
**Typical Severity:** ${masterBug.severity_typical}
**Based on:** ${masterBug.total_findings} real audit findings

### Root Cause
${masterBug.root_cause}

### Known Variants
${variantsList}

### Impact
${masterBug.impact}

### Vulnerable Code Pattern
\`\`\`solidity
${masterBug.code_patterns.vulnerable}
\`\`\`

### Fixed Code Pattern
\`\`\`solidity
${masterBug.code_patterns.fixed}
\`\`\`

### Mitigation Guidance
${masterBug.mitigation}

---

## Code Under Investigation

**Function:** ${target.contractName}.${target.functionName}
**Gates:** ${target.gates.length > 0 ? target.gates.join(', ') : '(none)'}

${classesSection}

---

## Instructions

A Phase 1 review flagged \`${target.label}\` on this function. Conduct a rigorous investigation:

1. **Compare the code against each variant** listed above. Which variants could apply?
2. **Identify the specific lines/constructs** that match the vulnerable pattern, or explain why they don't.
3. **Check for existing mitigations** — does the code already implement the fix pattern or an equivalent?
4. **Construct a concrete exploit scenario** if applicable, or explain why the code is safe.
5. **Assess severity** for THIS specific code (may differ from the master bug's typical severity).

Return ONLY a raw JSON object (no markdown fences, no text outside JSON):

{
  "applicable": true | false,
  "matchedVariants": ["Variant Name 1"],
  "severity": "critical | high | medium | low",
  "confidence": "high | medium | low",
  "evidence": "Specific code references showing the vulnerable pattern. Quote exact variable names and operations.",
  "exploitScenario": "Step-by-step exploitation or empty string if not applicable",
  "mitigationsPresent": "What existing guards/checks/patterns protect against this, if any",
  "recommendation": "Concrete fix steps, referencing the fixed code pattern above",
  "classNote": "1-2 sentence summary of the investigation finding"
}

Rules:
- Be rigorous. Many Phase 1 flags are false positives — confirm or deny with evidence.
- Reference SPECIFIC code from the function, not generic patterns.
- If the vulnerable pattern is present but mitigated, mark applicable=false and explain the mitigation.
- severity and confidence should reflect THIS code, not the master bug's typical severity.
- matchedVariants should use exact variant names from the master bug report.`;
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

function parseResult(raw: any, target: InvestigationTarget): InvestigationResult {
  const validSev = ['critical', 'high', 'medium', 'low'] as const;
  const validConf = ['high', 'medium', 'low'] as const;
  return {
    label: target.label,
    contractName: target.contractName,
    functionName: target.functionName,
    applicable: !!raw.applicable,
    matchedVariants: Array.isArray(raw.matchedVariants) ? raw.matchedVariants : [],
    severity: validSev.includes(raw.severity) ? raw.severity : 'medium',
    confidence: validConf.includes(raw.confidence) ? raw.confidence : 'medium',
    evidence: typeof raw.evidence === 'string' ? raw.evidence : '',
    exploitScenario: typeof raw.exploitScenario === 'string' ? raw.exploitScenario : '',
    mitigationsPresent: typeof raw.mitigationsPresent === 'string' ? raw.mitigationsPresent : '',
    recommendation: typeof raw.recommendation === 'string' ? raw.recommendation : '',
    classNote: typeof raw.classNote === 'string' ? raw.classNote : '',
  };
}

// ─── Single investigation call ──────────────────────────────────────────────────

export async function investigateLabel(
  target: InvestigationTarget,
  signal?: AbortSignal,
): Promise<InvestigationResult> {
  const apiKey = getStoredKey();
  if (!apiKey) throw new Error('No API key configured.');
  const model = getStoredModel();

  const masterBug = getMasterBug(target.label);
  if (!masterBug) throw new Error(`No master bug data for label: ${target.label}`);

  const prompt = buildInvestigationPrompt(target, masterBug);
  const context = `Investigation: ${target.contractName}.${target.functionName} × ${target.label}`;
  const t0 = performance.now();

  let responseText = '';
  try {
    const res = await fetch('https://openrouter.ai/api/v1/chat/completions', {
      method: 'POST',
      headers: {
        Authorization: `Bearer ${apiKey}`,
        'Content-Type': 'application/json',
        'HTTP-Referer': 'https://recon.tools',
        'X-Title': 'RECON Investigation',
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
      addAuditEntry({ timestamp: Date.now(), label: 'Investigation', model, prompt, response: '', durationMs: performance.now() - t0, error: err, context });
      throw new Error(err);
    }

    const data = await res.json();
    const usage = extractUsage(data);
    responseText = data.choices?.[0]?.message?.content || '';
    if (!responseText) {
      const err = 'AI returned an empty response.';
      addAuditEntry({ timestamp: Date.now(), label: 'Investigation', model, prompt, response: '', durationMs: performance.now() - t0, error: err, context, usage });
      throw new Error(err);
    }

    addAuditEntry({ timestamp: Date.now(), label: 'Investigation', model, prompt, response: responseText, durationMs: performance.now() - t0, context, usage });

    const parsed = extractJSON(responseText);
    return parseResult(parsed, target);
  } catch (err: any) {
    if (err.name === 'AbortError') throw err;
    if (!responseText && !err.message.startsWith('OpenRouter')) {
      addAuditEntry({ timestamp: Date.now(), label: 'Investigation', model, prompt, response: '', durationMs: performance.now() - t0, error: err.message, context });
    }
    throw err;
  }
}

// ─── Build targets from annotations ─────────────────────────────────────────────

/**
 * Scan annotations for flagged labels and build investigation targets.
 * Groups by (contractName, functionName, label).
 */
export function buildInvestigationTargets(
  coverageMap: Map<string, FunctionCoverage[]>,
  annotations: AnnotationStore,
): InvestigationTarget[] {
  const targetMap = new Map<string, InvestigationTarget>();

  for (const [_contractKey, funcs] of coverageMap) {
    for (const fc of funcs) {
      for (const sc of fc.semanticClasses) {
        const key = `${fc.contractName}.${fc.functionName}.${sc.name}`;
        const ann = annotations[key];
        if (!ann?.concernAnnotations) continue;

        for (const [label, ca] of Object.entries(ann.concernAnnotations)) {
          if (ca.status !== 'issue' && ca.status !== 'not-sure') continue;
          // Only investigate taxonomy labels (contain a dot)
          if (!label.includes('.')) continue;
          // Skip if no master bug data
          if (!getMasterBug(label)) continue;

          const targetKey = `${fc.contractName}.${fc.functionName}.${label}`;
          let target = targetMap.get(targetKey);
          if (!target) {
            target = {
              label,
              contractName: fc.contractName,
              functionName: fc.functionName,
              classes: [],
              gates: fc.gates,
              sourceCode: fc.sourceCode,
            };
            targetMap.set(targetKey, target);
          }
          target.classes.push({
            sc,
            status: ca.status as 'issue' | 'not-sure',
            note: ca.note || '',
          });
        }
      }
    }
  }

  return [...targetMap.values()];
}

// ─── Orchestrator ───────────────────────────────────────────────────────────────

export async function runAllInvestigations(
  targets: InvestigationTarget[],
  onProgress: (progress: InvestigationProgress) => void,
  onResult: (result: InvestigationResult) => void,
  signal?: AbortSignal,
  onError?: (target: InvestigationTarget, error: string) => void,
): Promise<void> {
  const concurrency = getStoredConcurrency();
  let completed = 0;
  let idx = 0;

  onProgress({ total: targets.length, completed: 0, current: '' });

  async function worker() {
    while (idx < targets.length) {
      if (signal?.aborted) return;
      const i = idx++;
      const target = targets[i];
      const current = `${target.functionName} × ${target.label}`;
      onProgress({ total: targets.length, completed, current });

      try {
        const result = await investigateLabel(target, signal);
        onResult(result);
      } catch (err: any) {
        if (err.name === 'AbortError') return;
        console.warn(`Investigation failed for ${current}:`, err.message);
        onError?.(target, err.message);
      }

      completed++;
    }
  }

  const workers = Array.from(
    { length: Math.min(concurrency, targets.length) },
    () => worker(),
  );
  await Promise.all(workers);

  onProgress({ total: targets.length, completed: targets.length, current: '' });
}
