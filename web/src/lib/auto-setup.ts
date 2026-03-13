/**
 * AI auto-setup: uses contract info + source code to suggest a SetupConfig.
 * Client-side version — gets source from WASM instead of filesystem.
 *
 * Ported from cc-web/lib/auto-setup.ts.
 */
import type {
  ContractInfo, SetupConfig, ContractSetup, ContractRelation,
  ParamValueSource, AssetEntry, ActorEntry,
} from '../types';
import { addAuditEntry, extractUsage } from './audit-trail';

// ─── Types ──────────────────────────────────────────────────────────────────────

export interface AutoSetupParams {
  contracts: ContractInfo[];
  sources: Record<string, string>; // contractName → solidity source
  scopingMessage: string;
  apiKey: string;
  model: string;
}

// ─── Prompt builder ────────────────────────────────────────────────────────────

function buildPrompt(
  scopingMessage: string,
  contracts: ContractInfo[],
  sources: Record<string, string>,
): string {
  const MAX_SOURCE = 20_000;

  const allNames = contracts.map(c => c.name);

  const contractsSection = contracts
    .map((c) => {
      const src = sources[c.name] || "(source not available)";
      const truncSrc = src.length > MAX_SOURCE
        ? src.slice(0, MAX_SOURCE) + "\n// ... (truncated)"
        : src;

      const stateVars = c.stateVars.length > 0
        ? c.stateVars.map(v => `  - ${v.name}: ${v.typeString} [${v.mutability}]`).join("\n")
        : "  (none)";

      const funcs = c.functions.length > 0
        ? c.functions.map(f => `  - ${f.name}(${f.params.map(p => p.typeString).join(', ')}) ${f.visibility} ${f.stateMutability}`).join("\n")
        : "  (none)";

      return `### ${c.name}
**Kind:** ${c.kind}${c.isAbstract ? ' (abstract)' : ''}
**File:** ${c.sourceFile}
**Base contracts:** ${c.baseContracts.length > 0 ? c.baseContracts.join(', ') : '(none)'}

**State Variables:**
${stateVars}

**Functions:**
${funcs}

**Source:**
\`\`\`solidity
${truncSrc}
\`\`\``;
    })
    .join("\n\n---\n\n");

  return `You are analyzing a Solidity protocol to generate an invariant testing setup configuration.

## Auditor Context
${scopingMessage}

## All Contract Names (for contractAddress references)
${allNames.join(", ")}

## Contracts
${contractsSection}

## Instructions

Return ONLY a raw JSON object (no markdown fences, no text outside the JSON) with this exact structure:

{
  "reasoning": "brief explanation of key classification and relation decisions",
  "assets": [
    { "name": "token", "decimals": 18, "role": "description of this asset's role" }
  ],
  "actors": [
    { "name": "owner" }
  ],
  "contracts": {
    "ContractName": {
      "classification": "full | mock | absorb | discard",
      "constructorArgs": {
        "_paramName": <ParamValueSource or null>
      },
      "storageSlots": {
        "slotName": <ParamValueSource or null>
      }
    }
  },
  "relations": [
    {
      "source": "ContractA",
      "target": "ContractB",
      "cardinality": "1:1 | 1:N | N:M",
      "relationType": "calls | reads | writes | inherits | creates",
      "label": "optional short label"
    }
  ]
}

ParamValueSource is exactly one of:
- { "kind": "contractAddress", "contractName": "ExactNameFromList" }
- { "kind": "asset", "assetName": "nameYouDefinedAbove" }
- { "kind": "actor", "actorName": "nameYouDefinedAbove" }
- { "kind": "concrete", "value": "123", "minValue": "0", "maxValue": "1000000" }
- null

Classification guide:
- "full"    — core protocol contracts under test. ONLY contracts explicitly named or clearly implied by the Auditor Context should be "full".
- "mock"    — simplified stand-ins that a "full" contract depends on (mock tokens, oracles, registries).
- "absorb"  — interfaces or abstract bases whose logic we inline into the harness
- "discard" — everything else: test harnesses, test helpers, scripts, deployment utilities

Classification rules:
1. The Auditor Context is the PRIMARY driver. If it says "exclusively enable X", then ONLY X should be "full".
2. Test contracts, *Test, *test → "discard" unless explicitly named.
3. Mock*, *Mock → "mock".
4. Contracts in lib/ or node_modules/ → "discard" unless direct dependencies of "full" → "absorb".
5. When in doubt, prefer "discard" over "full".
6. Direct dependencies of "full" contracts → "mock".

General rules:
- Configure EVERY constructor parameter and EVERY mutable storage slot. Never leave any null.
- For numeric concrete values, include "minValue" and "maxValue" with realistic bounds.
- Only reference asset/actor names you defined.
- Only use contractNames from the "All Contract Names" list.
- Infer relations from constructor params and storage patterns.`;
}

// ─── Response parsing ──────────────────────────────────────────────────────────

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

let _uid = 1;
function uid() { return `ai_${Date.now()}_${_uid++}`; }

function convertSource(
  src: any,
  assetNameToId: Record<string, string>,
  actorNameToId: Record<string, string>
): ParamValueSource | null {
  if (!src) return null;
  if (src.kind === "contractAddress" && src.contractName)
    return { kind: "contractAddress", contractName: src.contractName };
  if (src.kind === "asset" && src.assetName) {
    const assetId = assetNameToId[src.assetName];
    return assetId ? { kind: "asset", assetId } : null;
  }
  if (src.kind === "actor" && src.actorName) {
    const actorId = actorNameToId[src.actorName];
    return actorId ? { kind: "actor", actorId } : null;
  }
  if (src.kind === "concrete" && src.value !== undefined)
    return {
      kind: "concrete",
      value: String(src.value),
      ...(src.minValue !== undefined ? { minValue: String(src.minValue) } : {}),
      ...(src.maxValue !== undefined ? { maxValue: String(src.maxValue) } : {}),
    };
  return null;
}

function convertToSetupConfig(ai: any): SetupConfig {
  const assetNameToId: Record<string, string> = {};
  const assets: AssetEntry[] = (ai.assets || []).map((a: any) => {
    const id = uid();
    assetNameToId[a.name] = id;
    return { id, name: a.name || "", decimals: a.decimals ?? 18, role: a.role || "" };
  });

  const actorNameToId: Record<string, string> = {};
  const actors: ActorEntry[] = (ai.actors || []).map((a: any) => {
    const id = uid();
    actorNameToId[a.name] = id;
    return { id, name: a.name || "" };
  });

  const contracts: Record<string, ContractSetup> = {};
  for (const [name, cfg] of Object.entries<any>(ai.contracts || {})) {
    const constructorArgs: Record<string, ParamValueSource | null> = {};
    for (const [k, v] of Object.entries<any>(cfg.constructorArgs || {}))
      constructorArgs[k] = convertSource(v, assetNameToId, actorNameToId);

    const storageSlots: Record<string, ParamValueSource | null> = {};
    for (const [k, v] of Object.entries<any>(cfg.storageSlots || {}))
      storageSlots[k] = convertSource(v, assetNameToId, actorNameToId);

    contracts[name] = {
      classification: cfg.classification || "full",
      constructorArgs,
      storageSlots,
    };
  }

  const relations: ContractRelation[] = (ai.relations || []).map((r: any) => ({
    id: uid(),
    source: r.source,
    target: r.target,
    cardinality: r.cardinality || "1:1",
    relationType: r.relationType || "calls",
    ...(r.label ? { label: r.label } : {}),
  }));

  return { contracts, relations, assets, actors };
}

// ─── Main entry point ──────────────────────────────────────────────────────────

export async function runAutoSetup(
  params: AutoSetupParams,
  signal?: AbortSignal,
): Promise<{ config: SetupConfig; reasoning: string }> {
  const prompt = buildPrompt(params.scopingMessage, params.contracts, params.sources);
  const t0 = performance.now();

  let responseText = '';
  try {
    const res = await fetch("https://openrouter.ai/api/v1/chat/completions", {
      method: "POST",
      headers: {
        Authorization: `Bearer ${params.apiKey}`,
        "Content-Type": "application/json",
        "HTTP-Referer": "https://recon.tools",
        "X-Title": "RECON Setup Assistant",
      },
      body: JSON.stringify({
        model: params.model,
        messages: [{ role: "user", content: prompt }],
        temperature: 0.1,
      }),
      signal,
    });

    if (!res.ok) {
      const body = await res.text();
      const err = `OpenRouter ${res.status}: ${body.slice(0, 400)}`;
      addAuditEntry({ timestamp: Date.now(), label: 'Scope Setup', model: params.model, prompt, response: '', durationMs: performance.now() - t0, error: err });
      throw new Error(err);
    }

    const data = await res.json();
    const usage = extractUsage(data);
    responseText = data.choices?.[0]?.message?.content || '';
    if (!responseText) {
      const err = 'AI returned an empty response.';
      addAuditEntry({ timestamp: Date.now(), label: 'Scope Setup', model: params.model, prompt, response: '', durationMs: performance.now() - t0, error: err, usage });
      throw new Error(err);
    }

    addAuditEntry({ timestamp: Date.now(), label: 'Scope Setup', model: params.model, prompt, response: responseText, durationMs: performance.now() - t0, usage });

    const ai = extractJSON(responseText);
    const config = convertToSetupConfig(ai);
    return { config, reasoning: ai.reasoning || "" };
  } catch (err: any) {
    if (err.name === 'AbortError') throw err;
    if (!responseText && !err.message.startsWith('OpenRouter')) {
      addAuditEntry({ timestamp: Date.now(), label: 'Scope Setup', model: params.model, prompt, response: '', durationMs: performance.now() - t0, error: err.message });
    }
    throw err;
  }
}
