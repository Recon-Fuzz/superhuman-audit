/**
 * Validates individual findings by asking an LLM to rigorously prove or disprove
 * each issue with concrete scenarios and code verification.
 *
 * Modeled after recon-auditor's validation phase.
 */
import type { StoredBug } from '../components/findings-view';
import { getStoredKey, getStoredModel, getStoredConcurrency } from './ai-config';
import { addAuditEntry, extractUsage } from './audit-trail';

// ─── Types ──────────────────────────────────────────────────────────────────────

export interface ValidationResult {
  validated: boolean;
  confidence: 'high' | 'medium' | 'low';
  analysis: string;
  scenario: string;    // concrete attack/failure scenario if validated, or empty
  recommendation: string;
  validatedAt: number;
}

export interface ValidationProgress {
  total: number;
  completed: number;
  current: string;
}

// ─── Prompt ─────────────────────────────────────────────────────────────────────

function buildValidationPrompt(
  finding: StoredBug,
  otherFindings: StoredBug[],
  codeContext: string,
): string {
  const relatedFindings = otherFindings
    .filter(f => !f.dismissed && f.id !== finding.id && (
      f.contractName === finding.contractName || f.functionName === finding.functionName
    ))
    .slice(0, 5)
    .map(f => `- [${f.severity}] ${f.title} in ${f.contractName}.${f.functionName}`)
    .join('\n');

  return `You are a senior smart contract security researcher performing RIGOROUS VALIDATION of a suspected vulnerability.

Your job is to either CONFIRM or REJECT this finding based on concrete evidence.

## VALIDATION PROTOCOL

1. **READ THE CODE** — Verify that the described behavior matches actual code, line by line.
2. **CHECK FULL CONTEXT** — Consider access control, who can trigger this, what other functions touch the same state.
3. **CONSTRUCT CONCRETE SCENARIO** — If the bug is real, provide a step-by-step attack/failure sequence:
   Step 1: Actor X calls function A with params ...
   Step 2: State Y becomes ...
   Step 3: Actor Z calls function B ...
   Result: ...
4. **CHECK DEFENSES** — Look for existing checks, modifiers, invariants that prevent exploitation.

## DECISION CRITERIA

**CONFIRM** if:
- Code actually behaves as described in the finding
- A concrete exploitation/failure scenario exists
- No existing check or invariant prevents it
- The scenario is reachable from external entry points

**REJECT** if:
- Described behavior doesn't match actual code
- Access control prevents the attack sequence
- An existing check or invariant handles the case
- Scenario requires impossible preconditions
- Issue is purely theoretical with no practical impact

## FINDING UNDER REVIEW

**Title:** ${finding.title}
**Severity:** ${finding.severity}
**Location:** ${finding.contractName}.${finding.functionName}
**Description:**
${finding.description}

${finding.invariant ? `**Invariant to verify:**
${finding.invariant.description}
\`${finding.invariant.assert}\`` : ''}

## CODE CONTEXT

\`\`\`solidity
${codeContext}
\`\`\`

${relatedFindings ? `## OTHER FINDINGS IN SAME AREA
${relatedFindings}` : ''}

## RESPONSE FORMAT

Respond with ONLY a JSON object:
\`\`\`json
{
  "validated": true/false,
  "confidence": "high" | "medium" | "low",
  "analysis": "Detailed analysis explaining your decision. Reference specific code lines.",
  "scenario": "If validated: concrete step-by-step scenario. If rejected: empty string.",
  "recommendation": "Specific fix or mitigation if validated. Why it's safe if rejected."
}
\`\`\``;
}

// ─── Response Parsing ───────────────────────────────────────────────────────────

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
  throw new Error(`Could not parse validation response as JSON. Response starts: ${text.slice(0, 300)}`);
}

function parseValidationResult(raw: any): ValidationResult {
  const validated = typeof raw.validated === 'boolean' ? raw.validated : false;
  const confidence = ['high', 'medium', 'low'].includes(raw.confidence) ? raw.confidence : 'low';
  return {
    validated,
    confidence,
    analysis: typeof raw.analysis === 'string' ? raw.analysis : '',
    scenario: typeof raw.scenario === 'string' ? raw.scenario : '',
    recommendation: typeof raw.recommendation === 'string' ? raw.recommendation : '',
    validatedAt: Date.now(),
  };
}

// ─── LLM Caller ─────────────────────────────────────────────────────────────────

export async function validateSingleFinding(
  finding: StoredBug,
  otherFindings: StoredBug[],
  codeContext: string,
  apiKey: string,
  model: string,
  signal?: AbortSignal,
): Promise<ValidationResult> {
  const prompt = buildValidationPrompt(finding, otherFindings, codeContext);
  const context = `Validate: ${finding.contractName}.${finding.functionName} — ${finding.title}`;
  const t0 = performance.now();

  let responseText = '';
  try {
    const res = await fetch('https://openrouter.ai/api/v1/chat/completions', {
      method: 'POST',
      headers: {
        Authorization: `Bearer ${apiKey}`,
        'Content-Type': 'application/json',
        'HTTP-Referer': 'https://recon.tools',
        'X-Title': 'RECON Validate Finding',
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
      addAuditEntry({ timestamp: Date.now(), label: 'Validate Finding', model, prompt, response: '', durationMs: performance.now() - t0, error: err, context });
      throw new Error(err);
    }

    const data = await res.json();
    const usage = extractUsage(data);
    responseText = data.choices?.[0]?.message?.content || '';
    if (!responseText) {
      const err = 'AI returned an empty response.';
      addAuditEntry({ timestamp: Date.now(), label: 'Validate Finding', model, prompt, response: '', durationMs: performance.now() - t0, error: err, context, usage });
      throw new Error(err);
    }

    addAuditEntry({ timestamp: Date.now(), label: 'Validate Finding', model, prompt, response: responseText, durationMs: performance.now() - t0, context, usage });

    const parsed = extractJSON(responseText);
    return parseValidationResult(parsed);
  } catch (err: any) {
    if (err.name === 'AbortError') throw err;
    if (!responseText && !err.message.startsWith('OpenRouter')) {
      addAuditEntry({ timestamp: Date.now(), label: 'Validate Finding', model, prompt, response: '', durationMs: performance.now() - t0, error: err.message, context });
    }
    throw err;
  }
}

// ─── Batch validation ───────────────────────────────────────────────────────────

export async function validateAllFindings(
  findings: StoredBug[],
  getCodeContext: (f: StoredBug) => Promise<string>,
  onProgress: (progress: ValidationProgress) => void,
  onResult: (finding: StoredBug, result: ValidationResult) => void,
  signal?: AbortSignal,
): Promise<void> {
  const apiKey = getStoredKey();
  const model = getStoredModel();
  const concurrency = getStoredConcurrency();
  if (!apiKey) throw new Error('No API key configured');

  const active = findings.filter(f => !f.dismissed);
  const total = active.length;
  let completed = 0;
  let idx = 0;

  async function worker() {
    while (idx < active.length) {
      if (signal?.aborted) return;
      const i = idx++;
      const finding = active[i];
      onProgress({ total, completed, current: finding.title.slice(0, 60) });

      try {
        const code = await getCodeContext(finding);
        const result = await validateSingleFinding(finding, findings, code, apiKey, model, signal);
        onResult(finding, result);
      } catch (err: any) {
        if (err.name === 'AbortError') return;
        console.warn(`Validation failed for "${finding.title}":`, err.message);
      }

      completed++;
    }
  }

  const workers = Array.from({ length: Math.min(concurrency, active.length) }, () => worker());
  await Promise.all(workers);

  onProgress({ total, completed: total, current: '' });
}
