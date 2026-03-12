/**
 * Resolve SetupConfig parameter values into initial bounds for the WASM analyzer.
 *
 * Each bound is { nodeId, min, max, kind, paramIndex? } which maps to
 * VarRef::StateVar or VarRef::Parameter in the Rust feasibility checker.
 */

import type {
  ContractInfo, SetupConfig, ParamValueSource, ContractSetup,
} from '../types';

export interface InitialBound {
  nodeId: number;
  min: string;
  max: string;
  kind: 'stateVar' | 'parameter';
  paramIndex?: number;
}

// Solidity type ranges
const UINT_MAX: Record<number, string> = {};
const INT_MIN: Record<number, string> = {};
const INT_MAX: Record<number, string> = {};

for (let bits = 8; bits <= 256; bits += 8) {
  UINT_MAX[bits] = (BigInt(1) << BigInt(bits)).toString();
  INT_MAX[bits] = ((BigInt(1) << BigInt(bits - 1)) - BigInt(1)).toString();
  INT_MIN[bits] = (-(BigInt(1) << BigInt(bits - 1))).toString();
}

const ADDRESS_MAX = (BigInt(1) << BigInt(160)).toString();
const BOOL_MAX = '1';

function typeRange(typeStr: string): { min: string; max: string } | null {
  const t = typeStr.trim();

  if (t === 'bool') return { min: '0', max: BOOL_MAX };
  if (t === 'address' || t === 'address payable') return { min: '0', max: ADDRESS_MAX };

  // uintN
  const uintMatch = t.match(/^uint(\d+)?$/);
  if (uintMatch) {
    const bits = uintMatch[1] ? parseInt(uintMatch[1]) : 256;
    return { min: '0', max: UINT_MAX[bits] ?? UINT_MAX[256] };
  }

  // intN
  const intMatch = t.match(/^int(\d+)?$/);
  if (intMatch) {
    const bits = intMatch[1] ? parseInt(intMatch[1]) : 256;
    return { min: INT_MIN[bits] ?? INT_MIN[256], max: INT_MAX[bits] ?? INT_MAX[256] };
  }

  // bytes1..bytes32 — treat as uint of that size
  const bytesMatch = t.match(/^bytes(\d+)$/);
  if (bytesMatch) {
    const bits = parseInt(bytesMatch[1]) * 8;
    return { min: '0', max: UINT_MAX[bits] ?? UINT_MAX[256] };
  }

  return null;
}

/**
 * Resolve a ParamValueSource to a numeric range { min, max }.
 * Returns null if the source type can't be resolved to a numeric range.
 */
function resolveSourceBounds(
  source: ParamValueSource | null,
  typeStr: string,
): { min: string; max: string } | null {
  if (!source) {
    // No config → use full type range
    return typeRange(typeStr);
  }

  switch (source.kind) {
    case 'concrete': {
      if (source.minValue != null || source.maxValue != null) {
        // Range bounds specified
        const fallback = typeRange(typeStr);
        return {
          min: source.minValue ?? fallback?.min ?? '0',
          max: source.maxValue ?? fallback?.max ?? '0',
        };
      }
      // Exact value — point range
      const v = source.value;
      if (v && /^-?\d+$/.test(v)) {
        return { min: v, max: v };
      }
      // Non-numeric concrete (e.g. address literal) → use type range
      return typeRange(typeStr);
    }

    case 'asset':
    case 'actor':
    case 'contractAddress':
    case 'relatedContract':
      // These are addresses — non-zero for actors, full range for others
      if (source.kind === 'actor') {
        return { min: '1', max: ADDRESS_MAX }; // non-zero address
      }
      return { min: '0', max: ADDRESS_MAX };

    case 'constant':
    case 'viewFunction':
      // Can't resolve statically — use full type range
      return typeRange(typeStr);
  }
}

/**
 * Build initialBounds array for a contract based on its SetupConfig.
 * Returns bounds for constructor params + mutable state vars that have config entries.
 */
export function resolveContractBounds(
  contract: ContractInfo,
  config: SetupConfig,
): InitialBound[] {
  const setup: ContractSetup | undefined = config.contracts[contract.name];
  const bounds: InitialBound[] = [];

  // 1. Constructor parameters
  const ctor = contract.functions.find(f => f.isConstructor);
  if (ctor) {
    for (let i = 0; i < ctor.params.length; i++) {
      const param = ctor.params[i];
      const source = setup?.constructorArgs?.[param.name] ?? null;
      const range = resolveSourceBounds(source, param.typeString);
      if (range) {
        bounds.push({
          nodeId: ctor.id,
          min: range.min,
          max: range.max,
          kind: 'parameter',
          paramIndex: i,
        });
      }
    }
  }

  // 2. Mutable state variables
  for (const v of contract.stateVars) {
    if (v.mutability !== 'mutable') continue;
    const source = setup?.storageSlots?.[v.name] ?? null;
    const range = resolveSourceBounds(source, v.typeString);
    if (range) {
      bounds.push({
        nodeId: v.id,
        min: range.min,
        max: range.max,
        kind: 'stateVar',
      });
    }
  }

  return bounds;
}
