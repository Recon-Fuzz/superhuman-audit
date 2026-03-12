/**
 * Groups execution paths into coverage classes (semantic classes).
 *
 * Two paths belong to the same class if they execute the same code
 * (same non-condition statements). The differentiating factor between
 * classes is which conditions (branches) are taken.
 */

import type { FunctionAnalysis, PathInfo, StatementInfo, ArithCheck, SecurityFinding, SourceWithMapping } from '../types';
import * as api from '../api';
import type { FunctionRef } from '../api';

export interface InlineAnnotation {
  line: number;
  check: string;
  severity: string;
  opText?: string;
  bound: string;
}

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
  /** Filtered Solidity source for this class (only lines touched by this path group) */
  code: string;
  /** Inline annotations (arith checks mapped to filtered source line numbers) */
  inlineAnnotations: InlineAnnotation[];
  /** Path indices in the original array */
  pathIndices: number[];
}

export interface FunctionCoverage {
  contractName: string;
  functionName: string;
  functionId: number;
  /** Full function source code */
  sourceCode: string;
  totalPaths: number;
  uniqueClasses: number;
  /** Conditions shared across ALL classes (preconditions/gates) */
  gates: string[];
  /** Internal/library function references found in the code */
  functionRefs: FunctionRef[];
  semanticClasses: SemanticClass[];
}

/**
 * Build coverage classes for a single function from its detailed path data.
 *
 * Algorithm (matches cc-web/expander):
 * 1. For each feasible path, compute its filtered Solidity source using sourceNodeIds
 * 2. Use the filtered source as the fingerprint — same code = same class
 * 3. Group paths by fingerprint, extract differentiating conditions
 */
export function buildCoverageClasses(
  func: FunctionAnalysis,
  detailedPaths: PathInfo[],
  mapping: SourceWithMapping,
): FunctionCoverage {
  const sourceCode = mapping.source;
  const sourceLines = sourceCode.split('\n');
  const nodeToLines = buildNodeToLinesMap(mapping.lineMap);

  const feasiblePaths = detailedPaths.filter(p => p.feasible);

  // Step 1: Compute filtered source per path, then group by filtered source
  const groups = groupPathsByFilteredSource(feasiblePaths, sourceLines, nodeToLines);

  // Step 2: Find gates (conditions shared across ALL classes)
  const allConditionSets = groups.map(g => g.conditions);
  const gates = findGates(allConditionSets);
  const gateSet = new Set(gates);

  // Step 3: Build semantic classes
  const classes: SemanticClass[] = groups.map((g, i) => {
    const diffConditions = g.conditions.filter(c => !gateSet.has(c));

    // Compute inline annotations: map arithCheck opNodes → filtered source lines
    const filteredCodeLines = g.filteredSource.split('\n');
    const inlineAnnotations = buildInlineAnnotations(g.paths, nodeToLines, g.originalToFiltered, filteredCodeLines);

    return {
      name: `${func.functionName}_${i}`,
      pathCount: g.paths.length,
      conditions: diffConditions.join(' \u2227 '),  // ∧
      concerns: deriveConcerns(g.paths, func.findings),
      result: g.exit === 'return' ? 'success' : 'failure',
      code: g.filteredSource,
      inlineAnnotations,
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
    functionRefs: [], // populated async in buildContractCoverageClasses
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

    const [detailedPaths, mapping, functionRefs] = await Promise.all([
      api.getPathDetail(func.functionId),
      api.writeNodeWithMapping(func.functionId),
      api.getFunctionRefs(func.functionId),
    ]);

    const coverage = buildCoverageClasses(func, detailedPaths, mapping);
    coverage.functionRefs = functionRefs;
    coverages.push(coverage);
  }

  return coverages;
}

// ── Source filtering ──

/**
 * Build a map from AST nodeId → set of 1-based source line numbers.
 * lineMap entries are [line, col, nodeId].
 */
function buildNodeToLinesMap(lineMap: [number, number, number][]): Map<number, Set<number>> {
  const map = new Map<number, Set<number>>();
  for (const [line, _col, nodeId] of lineMap) {
    if (!map.has(nodeId)) map.set(nodeId, new Set());
    map.get(nodeId)!.add(line);
  }
  return map;
}

/**
 * Collect all sourceNodeIds from statements across all paths in a group.
 */
function collectNodeIds(paths: PathInfo[]): Set<number> {
  const ids = new Set<number>();
  for (const path of paths) {
    for (const stmt of path.statements) {
      if (typeof stmt !== 'string') {
        const si = stmt as StatementInfo;
        if (si.sourceNodeId != null) {
          ids.add(si.sourceNodeId);
        }
      }
    }
    // Also include arithCheck opNodes — they reference source nodes too
    for (const ac of path.arithChecks) {
      if (ac.opNode != null) {
        ids.add(ac.opNode);
      }
    }
  }
  return ids;
}

interface FilterResult {
  code: string;
  /** Maps original 1-based line number → filtered 1-based line number */
  originalToFiltered: Map<number, number>;
}

/**
 * Remove all blank/whitespace-only lines from output, remapping line numbers.
 */
function stripBlankLines(
  lines: string[],
  originalToFiltered: Map<number, number>,
): FilterResult {
  const out: string[] = [];
  const remap = new Map<number, number>();
  for (let j = 0; j < lines.length; j++) {
    if (lines[j].trim().length === 0) continue;
    out.push(lines[j]);
    for (const [orig, filt] of originalToFiltered) {
      if (filt === j + 1) remap.set(orig, out.length);
    }
  }
  return { code: out.join('\n'), originalToFiltered: remap };
}

/**
 * Filter source code to only lines referenced by the given nodeIds.
 * Always includes the function signature (first line) and closing brace (last line).
 * Preserves original indentation. Returns line mapping for annotation placement.
 */
function filterSourceByNodes(
  sourceLines: string[],
  nodeToLines: Map<number, Set<number>>,
  nodeIds: Set<number>,
): FilterResult {
  if (nodeIds.size === 0 || sourceLines.length === 0) {
    const map = new Map<number, number>();
    for (let i = 1; i <= sourceLines.length; i++) map.set(i, i);
    return stripBlankLines(sourceLines, map);
  }

  // Collect all relevant 1-based line numbers
  const relevantLines = new Set<number>();
  for (const nodeId of nodeIds) {
    const lines = nodeToLines.get(nodeId);
    if (lines) {
      for (const l of lines) relevantLines.add(l);
    }
  }

  if (relevantLines.size === 0) {
    const map = new Map<number, number>();
    for (let i = 1; i <= sourceLines.length; i++) map.set(i, i);
    return stripBlankLines(sourceLines, map);
  }

  // Always include first line (function signature) and last line (closing brace)
  relevantLines.add(1);
  relevantLines.add(sourceLines.length);

  // Build filtered output, inserting "..." for skipped sections
  const result: string[] = [];
  const originalToFiltered = new Map<number, number>();
  let lastIncluded = 0;

  for (let i = 1; i <= sourceLines.length; i++) {
    if (relevantLines.has(i)) {
      if (lastIncluded > 0 && i - lastIncluded > 1) {
        const indent = sourceLines[i - 1].match(/^(\s*)/)?.[1] ?? '    ';
        result.push(`${indent}// ...`);
      }
      result.push(sourceLines[i - 1]);
      originalToFiltered.set(i, result.length); // 1-based filtered line number
      lastIncluded = i;
    }
  }

  return stripBlankLines(result, originalToFiltered);
}

// ── Internal helpers ──

interface SourceGroup {
  /** The filtered Solidity source (= the fingerprint) */
  filteredSource: string;
  /** Maps original line → filtered line for annotation placement */
  originalToFiltered: Map<number, number>;
  /** Conditions shared across all paths in this group */
  conditions: string[];
  exit: 'return' | 'revert' | 'truncated';
  paths: PathInfo[];
}

/**
 * Group paths by their filtered Solidity source code.
 * Same filtered source = same semantic class, regardless of branch conditions.
 */
function groupPathsByFilteredSource(
  paths: PathInfo[],
  sourceLines: string[],
  nodeToLines: Map<number, Set<number>>,
): SourceGroup[] {
  const groups = new Map<string, SourceGroup>();

  for (const path of paths) {
    // Compute filtered source for this single path
    const nodeIds = collectNodeIds([path]);
    const { code: filteredSource, originalToFiltered } = filterSourceByNodes(sourceLines, nodeToLines, nodeIds);

    // Use filtered source + exit as the fingerprint
    const fingerprint = filteredSource + '\n||' + path.exit;

    // Extract conditions from this path
    const { conditionStatements } = separateStatements(path.statements);

    const existing = groups.get(fingerprint);
    if (existing) {
      existing.paths.push(path);
      // Keep only conditions common to all paths in the group (intersection)
      const condSet = new Set(conditionStatements);
      existing.conditions = existing.conditions.filter(c => condSet.has(c));
    } else {
      groups.set(fingerprint, {
        filteredSource,
        originalToFiltered,
        conditions: [...conditionStatements],
        exit: path.exit,
        paths: [path],
      });
    }
  }

  // Sort: success first, then by path count desc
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
 * Map arithChecks to filtered source line numbers for inline display.
 *
 * Two strategies:
 * 1. Try nodeToLines mapping (opNode → original line → filtered line)
 * 2. Fallback: text-match opText/bound against filtered code lines
 */
function buildInlineAnnotations(
  paths: PathInfo[],
  nodeToLines: Map<number, Set<number>>,
  originalToFiltered: Map<number, number>,
  filteredCodeLines?: string[],
): InlineAnnotation[] {
  const seen = new Set<string>();
  const annotations: InlineAnnotation[] = [];

  // Collect unique arith checks across all paths
  const checks: ArithCheck[] = [];
  const checkKeys = new Set<string>();
  for (const path of paths) {
    for (const ac of path.arithChecks) {
      const k = `${ac.opNode}:${ac.check}:${ac.bound}`;
      if (!checkKeys.has(k)) {
        checkKeys.add(k);
        checks.push(ac);
      }
    }
  }

  for (const ac of checks) {
    let placed = false;

    // Strategy 1: nodeToLines mapping
    const origLines = nodeToLines.get(ac.opNode);
    if (origLines) {
      for (const origLine of origLines) {
        const filteredLine = originalToFiltered.get(origLine);
        if (filteredLine != null) {
          const dedupKey = `${filteredLine}:${ac.check}`;
          if (!seen.has(dedupKey)) {
            seen.add(dedupKey);
            annotations.push({
              line: filteredLine,
              check: ac.check,
              severity: ac.severity,
              opText: ac.opText,
              bound: ac.bound,
            });
          }
          placed = true;
        }
      }
    }

    // Strategy 2: text match against filtered code lines
    if (!placed && filteredCodeLines) {
      // Try to find a line containing the opText or key parts of bound
      const searchTerms = [ac.opText, ac.bound].filter(Boolean) as string[];
      for (const term of searchTerms) {
        // Extract the core expression (strip type annotations like "uint256")
        const core = term.replace(/\b(u?int\d*|bool|address|bytes\d*)\b\s*/g, '').trim();
        if (core.length < 3) continue;

        for (let i = 0; i < filteredCodeLines.length; i++) {
          if (filteredCodeLines[i].includes(core) || filteredCodeLines[i].includes(term)) {
            const line = i + 1;
            const dedupKey = `${line}:${ac.check}`;
            if (!seen.has(dedupKey)) {
              seen.add(dedupKey);
              annotations.push({
                line,
                check: ac.check,
                severity: ac.severity,
                opText: ac.opText,
                bound: ac.bound,
              });
            }
            placed = true;
            break;
          }
        }
        if (placed) break;
      }
    }
  }

  return annotations.sort((a, b) => a.line - b.line);
}

/**
 * Derive concern labels from arith checks + security findings.
 * SecurityFindings are function-level and apply to all classes.
 */
function deriveConcerns(paths: PathInfo[], findings: SecurityFinding[] = []): string[] {
  const concerns = new Set<string>();

  // ArithCheck-derived concerns (per-path)
  for (const p of paths) {
    for (const ac of p.arithChecks) {
      const label = arithCheckToConcern(ac);
      if (label) concerns.add(label);
    }
  }

  // SecurityFinding-derived concerns (function-level)
  for (const f of findings) {
    const label = securityFindingToConcern(f);
    if (label) concerns.add(label);
  }

  return [...concerns];
}

function securityFindingToConcern(f: SecurityFinding): string | null {
  switch (f.category) {
    case 'reentrancy': {
      const writes = (f.stateWritesAfter ?? []).map(w => w.varName);
      const reads = (f.stateReadsBefore ?? []).map(r => r.varName);
      const parts: string[] = [];
      if (writes.length) parts.push(`writes ${writes.join(', ')} after ${f.callKind ?? 'external call'}`);
      if (reads.length) parts.push(`stale read of ${reads.join(', ')}`);
      return `reentrancy: ${parts.join('; ') || f.callKind || 'external call'}`;
    }
    case 'access-control': {
      const muts = (f.stateMutations ?? []).join(', ');
      return `access-control: ${f.visibility ?? 'public'} mutates ${muts || 'state'} without sender check`;
    }
    case 'unchecked-return':
      return 'unchecked-return';
    case 'arithmetic':
    case 'precision':
      // These overlap with ArithCheck-derived concerns; skip to avoid duplicates
      return null;
    default:
      return null;
  }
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
