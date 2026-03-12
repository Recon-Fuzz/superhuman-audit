/**
 * Groups execution paths into coverage classes (semantic classes).
 *
 * Two paths belong to the same class if they execute the same code
 * (same non-condition statements). The differentiating factor between
 * classes is which conditions (branches) are taken.
 */

import type { FunctionAnalysis, PathInfo, StatementInfo, ArithCheck } from '../types';
import * as api from '../api';

export interface SemanticClass {
  /** Unique name: functionName_N */
  name: string;
  /** Number of paths in this group */
  pathCount: number;
  /** Conditions that differentiate this class (assert/assertNot statements) */
  conditions: string;
  /** Concerns auto-derived from arithChecks */
  concerns: string[];
  /** Whether the class returns or reverts */
  result: 'success' | 'failure';
  /** The code statements (non-condition) */
  code: string;
  /** Path indices in the original array */
  pathIndices: number[];
}

export interface FunctionCoverage {
  contractName: string;
  functionName: string;
  functionId: number;
  /** Function source code */
  sourceCode: string;
  totalPaths: number;
  uniqueClasses: number;
  /** Conditions shared across ALL classes (preconditions/gates) */
  gates: string[];
  semanticClasses: SemanticClass[];
}

/**
 * Build coverage classes for a single function from its detailed path data.
 */
export function buildCoverageClasses(
  func: FunctionAnalysis,
  detailedPaths: PathInfo[],
  sourceCode: string,
): FunctionCoverage {
  const feasiblePaths = detailedPaths.filter(p => p.feasible);
  const groups = groupPathsByCode(feasiblePaths);

  const allConditionSets = groups.map(g => g.conditions);
  const gates = findGates(allConditionSets);
  const gateSet = new Set(gates);

  const classes: SemanticClass[] = groups.map((g, i) => {
    const diffConditions = g.conditions.filter(c => !gateSet.has(c));

    return {
      name: `${func.functionName}_${i}`,
      pathCount: g.paths.length,
      conditions: diffConditions.join(' \u2227 '),  // ∧
      concerns: deriveConcerns(g.paths),
      result: g.exit === 'return' ? 'success' : 'failure',
      code: g.codeText,
      pathIndices: g.paths.map(p => p.index),
    };
  });

  return {
    contractName: func.contractName ?? '',
    functionName: func.functionName,
    functionId: func.functionId,
    sourceCode,
    totalPaths: feasiblePaths.length,
    uniqueClasses: classes.length,
    gates,
    semanticClasses: classes,
  };
}

/**
 * Build coverage classes for all functions in a contract.
 * Fetches detailed path data and source per function via WASM API.
 */
export async function buildContractCoverageClasses(
  contractName: string,
  functions: FunctionAnalysis[],
  onProgress?: (msg: string) => void,
): Promise<FunctionCoverage[]> {
  const coverages: FunctionCoverage[] = [];

  for (const func of functions) {
    if (func.paths.length === 0) continue;
    onProgress?.(`Loading ${func.functionName}...`);

    // Fetch detailed paths + source in parallel
    const [detailedPaths, mapping] = await Promise.all([
      api.getPathDetail(func.functionId),
      api.writeNodeWithMapping(func.functionId),
    ]);

    coverages.push(buildCoverageClasses(func, detailedPaths, mapping.source));
  }

  return coverages;
}

// ── Internal helpers ──

interface PathGroup {
  codeFingerprint: string;
  codeText: string;
  conditions: string[];
  exit: 'return' | 'revert' | 'truncated';
  paths: PathInfo[];
}

function groupPathsByCode(paths: PathInfo[]): PathGroup[] {
  const groups = new Map<string, PathGroup>();

  for (const path of paths) {
    const { codeStatements, conditionStatements } = separateStatements(path.statements);
    const fingerprint = codeStatements.join('\n') + '||' + path.exit;

    const existing = groups.get(fingerprint);
    if (existing) {
      existing.paths.push(path);
      // Merge conditions: keep intersection (conditions common to all paths in group)
      const condSet = new Set(conditionStatements);
      existing.conditions = existing.conditions.filter(c => condSet.has(c));
    } else {
      groups.set(fingerprint, {
        codeFingerprint: fingerprint,
        codeText: codeStatements.join('\n'),
        conditions: [...conditionStatements],
        exit: path.exit,
        paths: [path],
      });
    }
  }

  // Sort: success classes first, then by path count desc
  return [...groups.values()].sort((a, b) => {
    if (a.exit === 'return' && b.exit !== 'return') return -1;
    if (a.exit !== 'return' && b.exit === 'return') return 1;
    return b.paths.length - a.paths.length;
  });
}

/**
 * Separate path statements into code (assignments, calls, etc.)
 * and conditions (assert/assertNot branches).
 */
function separateStatements(
  stmts: (string | StatementInfo)[],
): { codeStatements: string[]; conditionStatements: string[] } {
  const code: string[] = [];
  const conditions: string[] = [];

  for (const s of stmts) {
    if (typeof s === 'string') {
      // Raw string: heuristic — starts with ✅/❌ or "assume" → condition
      if (s.startsWith('\u2705') || s.startsWith('\u274C') || s.toLowerCase().startsWith('assume')) {
        conditions.push(s);
      } else {
        code.push(s);
      }
    } else {
      const si = s as StatementInfo;
      if (si.type === 'assert' || si.type === 'assertNot') {
        const prefix = si.type === 'assert' ? '\u2705' : '\u274C';
        conditions.push(`${prefix} ${si.text}`);
      } else if (si.type === 'checked') {
        // Checked operations are conditions about arith safety
        conditions.push(`\u2705 ${si.text}`);
      } else {
        code.push(si.text);
      }
    }
  }

  return { codeStatements: code, conditionStatements: conditions };
}

/**
 * Find gates: conditions that appear in ALL groups.
 */
function findGates(allConditionSets: string[][]): string[] {
  if (allConditionSets.length === 0) return [];
  if (allConditionSets.length === 1) return []; // No differentiation needed

  const first = new Set(allConditionSets[0]);
  const gates: string[] = [];
  for (const cond of first) {
    if (allConditionSets.every(set => set.includes(cond))) {
      gates.push(cond);
    }
  }
  return gates;
}

/**
 * Derive concern labels from arith checks across all paths in a group.
 */
function deriveConcerns(paths: PathInfo[]): string[] {
  const concerns = new Set<string>();
  for (const p of paths) {
    for (const ac of p.arithChecks) {
      const label = arithCheckToConcern(ac);
      if (label) concerns.add(label);
    }
  }
  return [...concerns];
}

function arithCheckToConcern(ac: ArithCheck): string | null {
  switch (ac.check) {
    case 'Overflow':
    case 'ExpOverflow':
      return 'overflow';
    case 'Underflow':
      return 'underflow';
    case 'DivByZero':
      return 'division-by-zero';
    case 'DivisionTruncation':
    case 'RightShiftTruncation':
    case 'MulAfterDiv':
      return 'truncation';
    case 'DowncastTruncation':
      return 'downcast';
    case 'UncheckedReturn':
      return 'unchecked-return';
    default:
      return ac.check.toLowerCase();
  }
}
