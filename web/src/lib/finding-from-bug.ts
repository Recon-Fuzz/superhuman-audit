/**
 * AI-powered finding generation: takes a similar-bug match and function code context,
 * asks an LLM whether the vulnerability applies, returns a structured report.
 *
 * Ported from cc-web/lib/finding-from-bug.ts.
 */
import type { FunctionCoverage } from './coverage-classes';
import type { AnnotationStore } from './review-store';
import type { SimilarBugResult } from './similar-bugs';
import { getStoredKey, getStoredModel } from './ai-config';
import { addAuditEntry, extractUsage } from './audit-trail';

// ─── Types ──────────────────────────────────────────────────────────────────────

export interface FindingReport {
  applicable: boolean;
  title: string;
  severity: 'critical' | 'high' | 'medium' | 'low';
  confidence: 'high' | 'medium' | 'low';
  summary: string;
  analysis: string;
  recommendation: string;
}

// ─── Prompt builder ─────────────────────────────────────────────────────────────

function buildFindingPrompt(
  bug: SimilarBugResult,
  fc: FunctionCoverage,
  annotations: AnnotationStore,
): string {
  const classBlocks: string[] = [];
  for (const sc of fc.semanticClasses) {
    const key = `${fc.contractName}.${fc.functionName}.${sc.name}`;
    const ann = annotations[key];
    let block = `### ${sc.name}\n**Conditions:** ${sc.conditions}\n**Result:** ${sc.result}\n`;
    if (sc.concerns.length > 0) block += `**Concerns:** ${sc.concerns.join(', ')}\n`;
    if (ann?.note) block += `**Reviewer note:** ${ann.note}\n`;
    if (ann?.status) block += `**Review status:** ${ann.status}\n`;
    block += `\`\`\`solidity\n${sc.code}\n\`\`\``;
    classBlocks.push(block);
  }

  return `You are a smart-contract security researcher. A vector-similarity search matched the following known vulnerability to a function under review. Your job is to carefully analyze whether this vulnerability pattern is actually applicable to the code below.

## Known Vulnerability
**Title:** ${bug.title}
**Severity:** ${bug.severity}
**Category:** ${bug.metadata?.category || 'N/A'}${bug.metadata?.subcategory ? ` / ${bug.metadata.subcategory}` : ''}
**Protocol:** ${bug.metadata?.protocol || 'N/A'}
**Auditing Firm:** ${bug.metadata?.firm || 'N/A'}

**Description:**
${bug.description}

---

## Code Under Review

**Function:** ${fc.contractName}.${fc.functionName}
**Gates:** ${fc.gates.length > 0 ? fc.gates.join(', ') : '(none)'}

${classBlocks.join('\n\n')}

---

## Instructions

1. Determine whether the known vulnerability pattern is **applicable** to this specific code.
2. If applicable, explain exactly how the code is vulnerable and what conditions trigger it.
3. If NOT applicable, explain why the code is safe from this specific pattern.
4. Provide a concrete recommendation.

Return ONLY a raw JSON object (no markdown fences, no text outside JSON):

{
  "applicable": true | false,
  "title": "Finding title — tailored to this specific code, not the original bug",
  "severity": "critical | high | medium | low",
  "confidence": "high | medium | low",
  "summary": "One paragraph executive summary",
  "analysis": "Detailed technical analysis. Reference specific code constructs, variables, and conditions. Explain the attack vector or why it does not apply.",
  "recommendation": "Concrete fix or mitigation steps, or why no action is needed"
}

Rules:
- Be rigorous. Do NOT blindly confirm similarity — many matches are false positives.
- The severity should reflect THIS code, not the original bug's severity.
- If the code has mitigations (guards, checks, safe patterns), acknowledge them.
- "confidence" reflects how certain you are about your assessment.`;
}

// ─── Response parsing ───────────────────────────────────────────────────────────

function extractJSON(text: string): any {
  const cleaned = text.trim();
  try { return JSON.parse(cleaned); } catch {}
  const fenceMatch = cleaned.match(/\`\`\`(?:json)?\s*([\s\S]*?)\`\`\`/);
  if (fenceMatch) {
    try { return JSON.parse(fenceMatch[1].trim()); } catch {}
  }
  const objMatch = cleaned.match(/\{[\s\S]*\}/);
  if (objMatch) {
    try { return JSON.parse(objMatch[0]); } catch {}
  }
  throw new Error(`Could not parse AI response as JSON. Response starts: ${text.slice(0, 300)}`);
}

function parseFindingReport(raw: any): FindingReport {
  const validSev = ['critical', 'high', 'medium', 'low'];
  const validConf = ['high', 'medium', 'low'];
  return {
    applicable: !!raw.applicable,
    title: typeof raw.title === 'string' ? raw.title : 'Untitled Finding',
    severity: validSev.includes(raw.severity) ? raw.severity : 'medium',
    confidence: validConf.includes(raw.confidence) ? raw.confidence : 'medium',
    summary: typeof raw.summary === 'string' ? raw.summary : '',
    analysis: typeof raw.analysis === 'string' ? raw.analysis : '',
    recommendation: typeof raw.recommendation === 'string' ? raw.recommendation : '',
  };
}

// ─── Public API ─────────────────────────────────────────────────────────────────

/** Generate a finding report for a similar bug against a single function. */
export async function generateFindingForFunction(
  bug: SimilarBugResult,
  fc: FunctionCoverage,
  annotations: AnnotationStore,
  signal?: AbortSignal,
): Promise<FindingReport> {
  const apiKey = getStoredKey();
  if (!apiKey) throw new Error('No API key set. Configure AI settings first.');
  const model = getStoredModel();
  const prompt = buildFindingPrompt(bug, fc, annotations);
  const context = `${fc.contractName}.${fc.functionName} vs "${bug.title}"`;
  const t0 = performance.now();

  const res = await fetch('https://openrouter.ai/api/v1/chat/completions', {
    method: 'POST',
    headers: {
      Authorization: `Bearer ${apiKey}`,
      'Content-Type': 'application/json',
      'HTTP-Referer': 'https://recon.tools',
      'X-Title': 'RECON Finding Generator',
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
    addAuditEntry({ timestamp: Date.now(), label: 'Validate Bug', model, prompt, response: '', durationMs: performance.now() - t0, error: err, context });
    throw new Error(err);
  }

  const data = await res.json();
  const usage = extractUsage(data);
  const content = data.choices?.[0]?.message?.content || '';

  addAuditEntry({ timestamp: Date.now(), label: 'Validate Bug', model, prompt, response: content, durationMs: performance.now() - t0, context, usage });

  if (!content) throw new Error('AI returned an empty response.');
  return parseFindingReport(extractJSON(content));
}
