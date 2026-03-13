/**
 * Layer 2 Investigation: Similar Bugs per Coverage Class.
 *
 * After Layer 1 (master bug pattern check) completes, Layer 2 queries the
 * similar-bugs vector API for each coverage class in the investigation target,
 * then has an LLM validate whether each match is a real vulnerability.
 */
import type { FunctionCoverage, SemanticClass } from './coverage-classes';
import type { AnnotationStore } from './review-store';
import type { SimilarBugResult } from './similar-bugs';
import type { FindingReport } from './finding-from-bug';
import type { InvestigationTarget } from './investigation';
import { buildClassQuery, fetchSimilarBugs, hasSimilarBugsConfig } from './similar-bugs';
import { generateFindingForFunction } from './finding-from-bug';
import { getStoredConcurrency } from './ai-config';

// ─── Types ──────────────────────────────────────────────────────────────────────

export interface Layer2ClassResult {
  className: string;
  bugs: Layer2BugMatch[];
  error?: string;
}

export interface Layer2BugMatch {
  bug: SimilarBugResult;
  report: FindingReport;
}

export interface Layer2Result {
  /** Key: targetKey (contractName.functionName.label) */
  classes: Layer2ClassResult[];
}

export interface Layer2Progress {
  totalClasses: number;
  completedClasses: number;
  currentClass: string;
  currentPhase: 'fetching' | 'validating';
}

// ─── Persistence ────────────────────────────────────────────────────────────────

const LAYER2_KEY = 'solc-investigation-layer2';

export function loadLayer2Results(): Map<string, Layer2Result> {
  try {
    const raw = localStorage.getItem(LAYER2_KEY);
    if (!raw) return new Map();
    const arr: [string, Layer2Result][] = JSON.parse(raw);
    return new Map(arr);
  } catch {
    return new Map();
  }
}

export function saveLayer2Results(results: Map<string, Layer2Result>): void {
  try {
    localStorage.setItem(LAYER2_KEY, JSON.stringify([...results.entries()]));
  } catch (e) {
    console.warn('Failed to save Layer 2 results:', e);
  }
}

// ─── Score threshold ────────────────────────────────────────────────────────────

const MIN_SIMILARITY_SCORE = 0.35;
const MAX_BUGS_PER_CLASS = 5;

// ─── Single class investigation ─────────────────────────────────────────────────

/**
 * For a single coverage class: fetch similar bugs, then validate top matches with LLM.
 */
export async function investigateClassLayer2(
  fc: FunctionCoverage,
  sc: SemanticClass,
  annotations: AnnotationStore,
  signal?: AbortSignal,
): Promise<Layer2ClassResult> {
  const result: Layer2ClassResult = { className: sc.name, bugs: [] };

  if (!hasSimilarBugsConfig()) {
    result.error = 'Similar bugs API not configured';
    return result;
  }

  // 1. Build query and fetch similar bugs
  const query = buildClassQuery(fc, sc, annotations);
  console.log(`[Layer2] Query for ${fc.contractName}.${fc.functionName}.${sc.name}:`, query.slice(0, 200));

  let bugs: SimilarBugResult[];
  try {
    bugs = await fetchSimilarBugs(query, 10, signal);
  } catch (err: any) {
    if (err.name === 'AbortError') throw err;
    result.error = `Fetch failed: ${err.message}`;
    return result;
  }

  // 2. Filter by score threshold and cap
  const topBugs = bugs
    .filter(b => b.similarity_score >= MIN_SIMILARITY_SCORE)
    .slice(0, MAX_BUGS_PER_CLASS);

  if (topBugs.length === 0) return result;

  // 3. Validate each bug with LLM
  for (const bug of topBugs) {
    if (signal?.aborted) throw new DOMException('Aborted', 'AbortError');

    try {
      const report = await generateFindingForFunction(bug, fc, annotations, signal);
      result.bugs.push({ bug, report });
    } catch (err: any) {
      if (err.name === 'AbortError') throw err;
      console.warn(`[Layer2] Validation failed for "${bug.title}":`, err.message);
      // Skip this bug but continue with others
    }
  }

  return result;
}

// ─── Run Layer 2 for an investigation target ────────────────────────────────────

export async function runLayer2ForTarget(
  target: InvestigationTarget,
  fc: FunctionCoverage,
  annotations: AnnotationStore,
  onProgress?: (progress: Layer2Progress) => void,
  signal?: AbortSignal,
): Promise<Layer2Result> {
  const classes = target.classes;
  const totalClasses = classes.length;
  const classResults: Layer2ClassResult[] = [];
  const concurrency = getStoredConcurrency();
  let completed = 0;
  let idx = 0;

  onProgress?.({ totalClasses, completedClasses: 0, currentClass: '', currentPhase: 'fetching' });

  async function worker() {
    while (idx < classes.length) {
      if (signal?.aborted) return;
      const i = idx++;
      const sc = classes[i].sc;
      onProgress?.({
        totalClasses,
        completedClasses: completed,
        currentClass: sc.name,
        currentPhase: 'fetching',
      });

      const result = await investigateClassLayer2(fc, sc, annotations, signal);
      classResults[i] = result;
      completed++;
      onProgress?.({
        totalClasses,
        completedClasses: completed,
        currentClass: sc.name,
        currentPhase: 'validating',
      });
    }
  }

  const workers = Array.from(
    { length: Math.min(concurrency, totalClasses) },
    () => worker(),
  );
  await Promise.all(workers);

  onProgress?.({ totalClasses, completedClasses: totalClasses, currentClass: '', currentPhase: 'validating' });

  return { classes: classResults.filter(Boolean) };
}
