/**
 * Multi-turn agent validation: the AI has tools to investigate callees, callers,
 * storage siblings, etc. before making a confirm/reject decision.
 *
 * Uses OpenRouter's OpenAI-compatible tool-calling format.
 */
import type { StoredBug } from '../components/findings-view';
import type { ContractInfo, AnalysisResult, SetupConfig, CallGraphData, StateVarAccess } from '../types';
import type { FunctionCoverage } from './coverage-classes';
import { getStoredKey, getStoredModel, getStoredConcurrency } from './ai-config';
import { addAuditEntry, extractUsage } from './audit-trail';
import { fetchSimilarBugs, hasSimilarBugsConfig } from './similar-bugs';
import * as api from '../api';

// ─── Types ──────────────────────────────────────────────────────────────────────

export interface ValidationStep {
  type: 'tool_call' | 'tool_result' | 'thinking' | 'decision';
  toolName?: string;
  toolArgs?: Record<string, any>;
  result?: string;
  timestamp: number;
}

export interface ValidationResult {
  validated: boolean | null;   // null = undecided (budget exhausted)
  confidence: 'high' | 'medium' | 'low';
  analysis: string;
  scenario: string;
  recommendation: string;
  validatedAt: number;
  steps: ValidationStep[];
}

export interface ValidationProgress {
  total: number;
  completed: number;
  current: string;
}

export interface ToolContext {
  contracts: ContractInfo[];
  coverageMap: Map<string, FunctionCoverage[]>;
  setupConfig: SetupConfig;
  allFindings: StoredBug[];
  // Lazily cached
  _callGraph?: CallGraphData;
  _stateVarAccess?: StateVarAccess[];
}

// ─── System Prompt ──────────────────────────────────────────────────────────────

const VALIDATION_SYSTEM_PROMPT = `You are a senior smart contract security researcher performing RIGOROUS VALIDATION of a suspected vulnerability.

You have tools to investigate the codebase. Use them to gather evidence before deciding.

## PROTOCOL
1. READ THE CODE — Use get_function_code to read the function under review
2. CHECK CALLEES — Use get_callees to see what internal functions are called
3. READ RELATED CODE — Use get_function_code or read_contract for any function you need to verify
4. CHECK STORAGE — Use get_storage_siblings to see who else modifies the same state
5. CHECK CALLERS — Use get_callers to understand how this function is invoked
6. REVIEW SEMANTIC CLASSES — Use get_semantic_classes for analyzed execution paths
7. SEARCH PRECEDENT — Use query_similar_bugs for known vulnerability patterns
8. DECIDE — Call confirm_issue or reject_issue with your analysis

## DECISION CRITERIA
CONFIRM only if: code matches description, concrete scenario exists, no existing check prevents it
REJECT if: code doesn't match, access control prevents it, existing check handles it, impossible preconditions

You MUST call confirm_issue or reject_issue when you have enough evidence. Do not stop without a decision.`;

// ─── Tool Definitions (OpenAI format) ───────────────────────────────────────────

const TOOL_DEFINITIONS = [
  {
    type: 'function' as const,
    function: {
      name: 'get_function_code',
      description: 'Get the source code of a specific function. Use offset/length to read a portion of large functions.',
      parameters: {
        type: 'object',
        properties: {
          contractName: { type: 'string', description: 'Name of the contract' },
          functionName: { type: 'string', description: 'Name of the function' },
          offset: { type: 'number', description: 'Optional 0-based line number to start from' },
          length: { type: 'number', description: 'Optional number of lines to return' },
        },
        required: ['contractName', 'functionName'],
      },
    },
  },
  {
    type: 'function' as const,
    function: {
      name: 'get_callees',
      description: 'Get the list of internal/library functions called by a given function, with their source code.',
      parameters: {
        type: 'object',
        properties: {
          contractName: { type: 'string', description: 'Name of the contract' },
          functionName: { type: 'string', description: 'Name of the function' },
        },
        required: ['contractName', 'functionName'],
      },
    },
  },
  {
    type: 'function' as const,
    function: {
      name: 'get_callers',
      description: 'Get functions that call the specified function, with their source code.',
      parameters: {
        type: 'object',
        properties: {
          contractName: { type: 'string', description: 'Name of the contract' },
          functionName: { type: 'string', description: 'Name of the function' },
        },
        required: ['contractName', 'functionName'],
      },
    },
  },
  {
    type: 'function' as const,
    function: {
      name: 'get_storage_siblings',
      description: 'Get all functions that read or write a given storage variable.',
      parameters: {
        type: 'object',
        properties: {
          varName: { type: 'string', description: 'Name of the storage variable' },
        },
        required: ['varName'],
      },
    },
  },
  {
    type: 'function' as const,
    function: {
      name: 'get_semantic_classes',
      description: 'Get the coverage/semantic classes (execution path groups) for a function, including conditions and concerns.',
      parameters: {
        type: 'object',
        properties: {
          contractName: { type: 'string', description: 'Name of the contract' },
          functionName: { type: 'string', description: 'Name of the function' },
        },
        required: ['contractName', 'functionName'],
      },
    },
  },
  {
    type: 'function' as const,
    function: {
      name: 'get_deployment_context',
      description: 'Get the deployment context: actors, assets, contract classifications.',
      parameters: { type: 'object', properties: {} },
    },
  },
  {
    type: 'function' as const,
    function: {
      name: 'query_similar_bugs',
      description: 'Search historical vulnerability database for similar bugs. Returns top 5 matches.',
      parameters: {
        type: 'object',
        properties: {
          query: { type: 'string', description: 'Free-text query describing the vulnerability pattern to search for' },
        },
        required: ['query'],
      },
    },
  },
  {
    type: 'function' as const,
    function: {
      name: 'read_contract',
      description: 'Read full source code of a contract. Use offset/length to read a portion of large contracts.',
      parameters: {
        type: 'object',
        properties: {
          contractName: { type: 'string', description: 'Name of the contract' },
          offset: { type: 'number', description: 'Optional 0-based line number to start from' },
          length: { type: 'number', description: 'Optional number of lines to return' },
        },
        required: ['contractName'],
      },
    },
  },
  {
    type: 'function' as const,
    function: {
      name: 'confirm_issue',
      description: 'CONFIRM the finding as a real vulnerability. Call this when you have enough evidence that the issue is valid.',
      parameters: {
        type: 'object',
        properties: {
          analysis: { type: 'string', description: 'Detailed analysis explaining why the issue is confirmed. Reference specific code.' },
          scenario: { type: 'string', description: 'Concrete step-by-step attack/failure scenario.' },
          recommendation: { type: 'string', description: 'Specific fix or mitigation.' },
          confidence: { type: 'string', enum: ['high', 'medium', 'low'], description: 'Confidence level in the decision.' },
        },
        required: ['analysis', 'scenario', 'recommendation', 'confidence'],
      },
    },
  },
  {
    type: 'function' as const,
    function: {
      name: 'reject_issue',
      description: 'REJECT the finding as not a real vulnerability. Call this when you have enough evidence that the issue is invalid.',
      parameters: {
        type: 'object',
        properties: {
          analysis: { type: 'string', description: 'Detailed analysis explaining why the issue is rejected. Reference specific code.' },
          recommendation: { type: 'string', description: 'Why it is safe, or minor suggestions.' },
          confidence: { type: 'string', enum: ['high', 'medium', 'low'], description: 'Confidence level in the decision.' },
        },
        required: ['analysis', 'recommendation', 'confidence'],
      },
    },
  },
];

// ─── Tool Execution ─────────────────────────────────────────────────────────────

function sliceSource(source: string, offset?: number, length?: number): string {
  if (offset == null && length == null) return source;
  const lines = source.split('\n');
  const start = offset ?? 0;
  const end = length != null ? start + length : lines.length;
  return lines.slice(start, end)
    .map((line, i) => `${start + i}: ${line}`)
    .join('\n');
}

async function executeToolCall(name: string, args: any, ctx: ToolContext): Promise<string> {
  switch (name) {
    case 'get_function_code': {
      const contract = ctx.contracts.find(c => c.name === args.contractName);
      if (!contract) return `Contract "${args.contractName}" not found. Available: ${ctx.contracts.map(c => c.name).join(', ')}`;
      const func = contract.functions.find(f =>
        f.name === args.functionName || (f.isConstructor && args.functionName === 'constructor')
      );
      if (!func) return `Function "${args.functionName}" not found in ${args.contractName}. Available: ${contract.functions.map(f => f.name).join(', ')}`;
      try {
        const source = await api.writeNode(func.id);
        return sliceSource(source, args.offset, args.length);
      } catch {
        return `Could not load source for ${args.contractName}.${args.functionName}`;
      }
    }

    case 'get_callees': {
      const contract = ctx.contracts.find(c => c.name === args.contractName);
      if (!contract) return `Contract "${args.contractName}" not found.`;
      const func = contract.functions.find(f =>
        f.name === args.functionName || (f.isConstructor && args.functionName === 'constructor')
      );
      if (!func) return `Function "${args.functionName}" not found in ${args.contractName}.`;
      try {
        const refs = await api.getFunctionRefs(func.id);
        if (refs.length === 0) return `No internal callees found for ${args.functionName}.`;
        const parts: string[] = [];
        for (const ref of refs) {
          try {
            const code = await api.writeNode(ref.targetId);
            parts.push(`--- ${ref.name} ---\n${code}`);
          } catch {
            parts.push(`--- ${ref.name} --- (source unavailable)`);
          }
        }
        return parts.join('\n\n');
      } catch {
        return `Could not resolve callees for ${args.contractName}.${args.functionName}`;
      }
    }

    case 'get_callers': {
      const contract = ctx.contracts.find(c => c.name === args.contractName);
      if (!contract) return `Contract "${args.contractName}" not found.`;
      const func = contract.functions.find(f =>
        f.name === args.functionName || (f.isConstructor && args.functionName === 'constructor')
      );
      if (!func) return `Function "${args.functionName}" not found in ${args.contractName}.`;
      try {
        if (!ctx._callGraph) ctx._callGraph = await api.getCallGraph();
        const callerIds = new Set<number>();
        for (const edge of ctx._callGraph.edges) {
          if (edge.to === func.id) callerIds.add(edge.from);
        }
        if (callerIds.size === 0) return `No callers found for ${args.functionName}.`;
        const parts: string[] = [];
        for (const callerId of callerIds) {
          const node = ctx._callGraph.nodes.find(n => n.id === callerId);
          try {
            const code = await api.writeNode(callerId);
            parts.push(`--- ${node?.contractName ?? '?'}.${node?.name ?? '?'} ---\n${code}`);
          } catch {
            parts.push(`--- ${node?.name ?? callerId} --- (source unavailable)`);
          }
        }
        return parts.join('\n\n');
      } catch {
        return `Could not resolve callers for ${args.contractName}.${args.functionName}`;
      }
    }

    case 'get_storage_siblings': {
      try {
        if (!ctx._stateVarAccess) ctx._stateVarAccess = await api.getStateVarAccess();
        const matches = ctx._stateVarAccess.filter(v => v.varName === args.varName);
        if (matches.length === 0) return `Storage variable "${args.varName}" not found.`;
        const parts: string[] = [];
        for (const v of matches) {
          parts.push(`## ${v.contractName}.${v.varName} (${v.typeString})`);
          if (v.readers.length > 0) parts.push(`Readers: ${v.readers.map(r => `${r.contractName ?? '?'}.${r.funcName}`).join(', ')}`);
          if (v.writers.length > 0) parts.push(`Writers: ${v.writers.map(w => `${w.contractName ?? '?'}.${w.funcName}`).join(', ')}`);
        }
        return parts.join('\n');
      } catch {
        return `Could not resolve storage access for "${args.varName}"`;
      }
    }

    case 'get_semantic_classes': {
      const key = `${args.contractName}.${args.functionName}`;
      // coverageMap keys might be just functionName or contractName.functionName
      let coverages = ctx.coverageMap.get(args.contractName);
      if (!coverages) {
        // Try to find by iterating
        for (const [, fcs] of ctx.coverageMap) {
          const match = fcs.find(fc => fc.contractName === args.contractName && fc.functionName === args.functionName);
          if (match) { coverages = [match]; break; }
        }
      }
      if (!coverages) return `No coverage data found for ${key}.`;
      const fc = coverages.find(f => f.functionName === args.functionName);
      if (!fc) return `No coverage data for function ${args.functionName} in ${args.contractName}.`;
      const parts: string[] = [`Function: ${fc.contractName}.${fc.functionName}`, `Total paths: ${fc.totalPaths}`, `Unique classes: ${fc.uniqueClasses}`];
      if (fc.gates.length > 0) parts.push(`\nGates (shared preconditions):\n${fc.gates.join('\n')}`);
      for (const sc of fc.semanticClasses) {
        parts.push(`\n--- Class: ${sc.name} (${sc.result}, ${sc.pathCount} paths) ---`);
        if (sc.conditions) parts.push(`Conditions: ${sc.conditions}`);
        if (sc.concerns.length > 0) parts.push(`Concerns: ${sc.concerns.join(', ')}`);
        if (sc.code) parts.push(`Code:\n${sc.code}`);
      }
      return parts.join('\n');
    }

    case 'get_deployment_context': {
      const cfg = ctx.setupConfig;
      const parts: string[] = [];
      if (cfg.actors.length > 0) parts.push(`Actors: ${cfg.actors.map(a => a.name).join(', ')}`);
      if (cfg.assets.length > 0) parts.push(`Assets: ${cfg.assets.map(a => `${a.name} (${a.role}, ${a.decimals} decimals)`).join(', ')}`);
      const contractEntries = Object.entries(cfg.contracts);
      if (contractEntries.length > 0) {
        parts.push('\nContract Classifications:');
        for (const [name, setup] of contractEntries) {
          parts.push(`  ${name}: ${setup.classification}`);
        }
      }
      if (cfg.relations.length > 0) {
        parts.push('\nRelations:');
        for (const r of cfg.relations) {
          parts.push(`  ${r.source} --${r.relationType}--> ${r.target} (${r.cardinality})`);
        }
      }
      return parts.length > 0 ? parts.join('\n') : 'No deployment context configured.';
    }

    case 'query_similar_bugs': {
      if (!hasSimilarBugsConfig()) return 'Similar bugs API not configured.';
      try {
        const results = await fetchSimilarBugs(args.query, 5);
        if (results.length === 0) return 'No similar bugs found.';
        return results.map((r, i) =>
          `${i + 1}. [${r.severity}] ${r.title} (score: ${r.similarity_score.toFixed(2)})\n   ${r.description.slice(0, 300)}`
        ).join('\n\n');
      } catch (err: any) {
        return `Similar bugs query failed: ${err.message}`;
      }
    }

    case 'read_contract': {
      const contract = ctx.contracts.find(c => c.name === args.contractName);
      if (!contract) return `Contract "${args.contractName}" not found. Available: ${ctx.contracts.map(c => c.name).join(', ')}`;
      try {
        const source = await api.writeNode(contract.id);
        return sliceSource(source, args.offset, args.length);
      } catch {
        return `Could not load source for ${args.contractName}`;
      }
    }

    default:
      return `Unknown tool: ${name}`;
  }
}

// ─── Agent Loop ─────────────────────────────────────────────────────────────────

const MAX_STEPS = 50;

function buildUserPrompt(finding: StoredBug, otherFindings: StoredBug[]): string {
  const relatedFindings = otherFindings
    .filter(f => !f.dismissed && f.id !== finding.id && (
      f.contractName === finding.contractName || f.functionName === finding.functionName
    ))
    .slice(0, 5)
    .map(f => `- [${f.severity}] ${f.title} in ${f.contractName}.${f.functionName}`)
    .join('\n');

  return `## FINDING UNDER REVIEW

**Title:** ${finding.title}
**Severity:** ${finding.severity}
**Location:** ${finding.contractName}.${finding.functionName}
**Description:**
${finding.description}

${finding.invariant ? `**Invariant to verify:**
${finding.invariant.description}
\`${finding.invariant.assert}\`` : ''}

${relatedFindings ? `## OTHER FINDINGS IN SAME AREA
${relatedFindings}` : ''}

Begin your investigation. Start by reading the function code, then check callees, callers, and storage as needed.`;
}

/** Format the full conversation as a readable transcript for the audit trail. */
function formatConversationForAudit(messages: any[]): { prompt: string; response: string } {
  const promptParts: string[] = [];
  const responseParts: string[] = [];

  for (const msg of messages) {
    if (msg.role === 'system') {
      promptParts.push(`[System]\n${msg.content}`);
    } else if (msg.role === 'user') {
      promptParts.push(`[User]\n${msg.content}`);
    } else if (msg.role === 'assistant') {
      const parts: string[] = [];
      if (msg.content) parts.push(msg.content);
      if (msg.tool_calls) {
        for (const tc of msg.tool_calls) {
          let argsStr: string;
          try {
            const parsed = typeof tc.function.arguments === 'string' ? JSON.parse(tc.function.arguments) : tc.function.arguments;
            argsStr = JSON.stringify(parsed, null, 2);
          } catch {
            argsStr = tc.function.arguments;
          }
          parts.push(`[Tool Call] ${tc.function.name}\n${argsStr}`);
        }
      }
      responseParts.push(`[Assistant]\n${parts.join('\n')}`);
    } else if (msg.role === 'tool') {
      // Tool results are context the AI received — show in prompt side
      promptParts.push(`[Tool Result: ${msg.tool_call_id}]\n${msg.content}`);
    }
  }

  return {
    prompt: promptParts.join('\n\n---\n\n'),
    response: responseParts.join('\n\n---\n\n'),
  };
}

export async function runValidationAgent(
  finding: StoredBug,
  ctx: ToolContext,
  onStep: (step: ValidationStep) => void,
  apiKey: string,
  model: string,
  signal?: AbortSignal,
): Promise<ValidationResult> {
  const steps: ValidationStep[] = [];
  const messages: any[] = [
    { role: 'system', content: VALIDATION_SYSTEM_PROMPT },
    { role: 'user', content: buildUserPrompt(finding, ctx.allFindings) },
  ];

  const auditContext = `Validate Agent: ${finding.contractName}.${finding.functionName} — ${finding.title}`;
  let stepCount = 0;
  const agentStart = performance.now();
  // Accumulate usage across all LLM calls
  let totalUsage: { promptTokens: number; completionTokens: number; totalTokens: number; cacheReadTokens?: number; cacheWriteTokens?: number } = { promptTokens: 0, completionTokens: 0, totalTokens: 0 };

  function emitAudit(decision: string, error?: string) {
    const { prompt, response } = formatConversationForAudit(messages);
    addAuditEntry({
      timestamp: Date.now(),
      label: 'Validate Agent',
      model,
      prompt,
      response: `[${decision}] (${stepCount} steps)\n\n${response}`,
      durationMs: performance.now() - agentStart,
      context: auditContext,
      error,
      usage: totalUsage.totalTokens > 0 ? totalUsage : undefined,
    });
  }

  while (stepCount < MAX_STEPS) {
    if (signal?.aborted) throw new DOMException('Aborted', 'AbortError');

    let data: any;
    try {
      const res = await fetch('https://openrouter.ai/api/v1/chat/completions', {
        method: 'POST',
        headers: {
          Authorization: `Bearer ${apiKey}`,
          'Content-Type': 'application/json',
          'HTTP-Referer': 'https://recon.tools',
          'X-Title': 'RECON Validate Agent',
        },
        body: JSON.stringify({
          model,
          messages,
          tools: TOOL_DEFINITIONS,
          temperature: 0.1,
          // Enable prompt caching — system prompt, tool defs, and earlier
          // conversation turns form a stable prefix that gets cached at ~10%
          // of normal input cost on Anthropic models.
          cache_control: { type: 'ephemeral' },
        }),
        signal,
      });

      if (!res.ok) {
        const body = await res.text();
        const err = `OpenRouter ${res.status}: ${body.slice(0, 400)}`;
        emitAudit('ERROR', err);
        throw new Error(err);
      }

      data = await res.json();
    } catch (err: any) {
      if (err.name === 'AbortError') throw err;
      throw err;
    }

    const usage = extractUsage(data);
    if (usage) {
      totalUsage.promptTokens += usage.promptTokens;
      totalUsage.completionTokens += usage.completionTokens;
      totalUsage.totalTokens += usage.totalTokens;
      if (usage.cacheReadTokens) totalUsage.cacheReadTokens = (totalUsage.cacheReadTokens || 0) + usage.cacheReadTokens;
      if (usage.cacheWriteTokens) totalUsage.cacheWriteTokens = (totalUsage.cacheWriteTokens || 0) + usage.cacheWriteTokens;
    }

    const choice = data.choices?.[0];
    const msg = choice?.message;
    if (!msg) throw new Error('No message in response');

    // Add assistant message to conversation
    messages.push(msg);

    // If there's text content (thinking/reasoning), emit it
    if (msg.content) {
      const thinkStep: ValidationStep = { type: 'thinking', result: msg.content, timestamp: Date.now() };
      steps.push(thinkStep);
      onStep(thinkStep);
    }

    // Check for tool calls
    const toolCalls = msg.tool_calls;
    if (!toolCalls || toolCalls.length === 0) {
      // Text-only response fallback: try to extract a decision
      const result = parseFallbackTextResponse(msg.content || '', steps);
      emitAudit(result.validated === true ? 'CONFIRMED (fallback)' : result.validated === false ? 'REJECTED (fallback)' : 'UNDECIDED (fallback)');
      return result;
    }

    // Process each tool call
    for (const tc of toolCalls) {
      stepCount++;
      const fnName = tc.function.name;
      let fnArgs: any;
      try {
        fnArgs = typeof tc.function.arguments === 'string' ? JSON.parse(tc.function.arguments) : tc.function.arguments;
      } catch {
        fnArgs = {};
      }

      // Emit tool_call step
      const callStep: ValidationStep = { type: 'tool_call', toolName: fnName, toolArgs: fnArgs, timestamp: Date.now() };
      steps.push(callStep);
      onStep(callStep);

      // Check for decision tools
      if (fnName === 'confirm_issue') {
        const decisionStep: ValidationStep = { type: 'decision', toolName: 'confirm_issue', result: fnArgs.analysis, timestamp: Date.now() };
        steps.push(decisionStep);
        onStep(decisionStep);
        messages.push({ role: 'tool', tool_call_id: tc.id, content: 'Decision recorded: issue confirmed.' });
        emitAudit('CONFIRMED');
        return {
          validated: true,
          confidence: (['high', 'medium', 'low'].includes(fnArgs.confidence) ? fnArgs.confidence : 'medium') as 'high' | 'medium' | 'low',
          analysis: fnArgs.analysis || '',
          scenario: fnArgs.scenario || '',
          recommendation: fnArgs.recommendation || '',
          validatedAt: Date.now(),
          steps,
        };
      }

      if (fnName === 'reject_issue') {
        const decisionStep: ValidationStep = { type: 'decision', toolName: 'reject_issue', result: fnArgs.analysis, timestamp: Date.now() };
        steps.push(decisionStep);
        onStep(decisionStep);
        messages.push({ role: 'tool', tool_call_id: tc.id, content: 'Decision recorded: issue rejected.' });
        emitAudit('REJECTED');
        return {
          validated: false,
          confidence: (['high', 'medium', 'low'].includes(fnArgs.confidence) ? fnArgs.confidence : 'medium') as 'high' | 'medium' | 'low',
          analysis: fnArgs.analysis || '',
          scenario: '',
          recommendation: fnArgs.recommendation || '',
          validatedAt: Date.now(),
          steps,
        };
      }

      // Execute investigative tool
      const result = await executeToolCall(fnName, fnArgs, ctx);

      // Emit tool_result step
      const resultStep: ValidationStep = { type: 'tool_result', toolName: fnName, result, timestamp: Date.now() };
      steps.push(resultStep);
      onStep(resultStep);

      // Add tool result to messages
      messages.push({ role: 'tool', tool_call_id: tc.id, content: result });
    }
  }

  // Budget exhausted — undecided
  const undecidedStep: ValidationStep = { type: 'decision', toolName: 'undecided', result: 'Step budget exhausted without decision', timestamp: Date.now() };
  steps.push(undecidedStep);
  onStep(undecidedStep);
  emitAudit('UNDECIDED (budget exhausted)');

  return {
    validated: null,
    confidence: 'low',
    analysis: 'Validation agent exhausted its step budget without reaching a decision.',
    scenario: '',
    recommendation: 'Manual review recommended.',
    validatedAt: Date.now(),
    steps,
  };
}

/** Fallback: if the model responds with text instead of a tool call, try to extract a decision. */
function parseFallbackTextResponse(text: string, steps: ValidationStep[]): ValidationResult {
  const lower = text.toLowerCase();
  const confirmed = lower.includes('confirm') && !lower.includes('cannot confirm');
  const rejected = lower.includes('reject') || lower.includes('not a real') || lower.includes('not applicable');

  return {
    validated: confirmed ? true : rejected ? false : null,
    confidence: 'low',
    analysis: text,
    scenario: '',
    recommendation: '',
    validatedAt: Date.now(),
    steps,
  };
}

// ─── Batch validation ───────────────────────────────────────────────────────────

export async function validateAllFindings(
  findings: StoredBug[],
  ctx: ToolContext,
  onProgress: (progress: ValidationProgress) => void,
  onResult: (finding: StoredBug, result: ValidationResult) => void,
  onStep?: (findingId: string, step: ValidationStep) => void,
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
        const result = await runValidationAgent(
          finding, ctx,
          (step) => onStep?.(finding.id, step),
          apiKey, model, signal,
        );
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
