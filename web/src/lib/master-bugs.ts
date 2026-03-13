/**
 * Master bug taxonomy: 51 labels organized into 12 categories.
 * Used for structured label-based AI review (Phase 1) and deep investigation (Phase 2).
 *
 * Data sourced from solodit-db — synthesized from ~50k real audit findings.
 */

import labelsData from '../data/master-bug-labels.json';
import masterBugsData from '../data/master-bugs-full.json';

// ─── Types ──────────────────────────────────────────────────────────────────────

export interface LabelEntry {
  label: string;           // e.g. "math.precision-loss"
  title: string;           // e.g. "Precision Loss from Integer Division"
  category: string;        // e.g. "math"
  severity_typical: string; // "CRITICAL" | "HIGH" | "MEDIUM" | "LOW"
  total_findings: number;
  variant_count: number;
}

export interface BugVariant {
  name: string;
  description: string;
  defi_context: string;
  severity: string;
  example_title: string;
}

export interface MasterBug {
  label: string;
  title: string;
  severity_typical: string;
  total_findings: number;
  summary: string;
  root_cause: string;
  variants: BugVariant[];
  impact: string;
  mitigation: string;
  code_patterns: {
    vulnerable: string;
    fixed: string;
  };
  related_labels: string[];
}

// ─── Categories ─────────────────────────────────────────────────────────────────

export const CATEGORIES = [
  'access-control', 'validation', 'math', 'state', 'reentrancy',
  'token', 'oracle', 'timing', 'dos', 'logic', 'upgrade', 'crosschain',
] as const;

export type Category = typeof CATEGORIES[number];

// ─── Data Access ────────────────────────────────────────────────────────────────

/** All 51 labels, compact form. */
export const ALL_LABELS: LabelEntry[] = labelsData as LabelEntry[];

/** Label → LabelEntry lookup. */
const _labelMap = new Map<string, LabelEntry>();
for (const l of ALL_LABELS) _labelMap.set(l.label, l);

/** Labels grouped by category. */
const _byCategory = new Map<string, LabelEntry[]>();
for (const l of ALL_LABELS) {
  const list = _byCategory.get(l.category) || [];
  list.push(l);
  _byCategory.set(l.category, list);
}

export function getLabelEntry(label: string): LabelEntry | undefined {
  return _labelMap.get(label);
}

export function getLabelsByCategory(category: string): LabelEntry[] {
  return _byCategory.get(category) || [];
}

export function getAllCategories(): string[] {
  return [..._byCategory.keys()];
}

/** Get full master bug data for a label (Phase 2). */
export function getMasterBug(label: string): MasterBug | undefined {
  return (masterBugsData as Record<string, MasterBug>)[label];
}

// ─── Label Selection for Review Prompts ─────────────────────────────────────────

/**
 * Select candidate labels for a coverage class review, based on code features.
 * Returns all 51 labels for now — can be narrowed with shape-based filtering later.
 */
export function selectCandidateLabels(_codeFeatures?: {
  hasDivision?: boolean;
  hasExternalCall?: boolean;
  hasStateWrite?: boolean;
  hasLoop?: boolean;
  hasTransfer?: boolean;
}): LabelEntry[] {
  // For now, return all labels. The AI will assess which are relevant.
  // Future: use shapes.json signals to pre-filter.
  return ALL_LABELS;
}

/**
 * Format labels for inclusion in a review prompt.
 * Groups by category for readability.
 */
export function formatLabelsForPrompt(labels: LabelEntry[]): string {
  const grouped = new Map<string, LabelEntry[]>();
  for (const l of labels) {
    const list = grouped.get(l.category) || [];
    list.push(l);
    grouped.set(l.category, list);
  }

  const sections: string[] = [];
  for (const [cat, entries] of grouped) {
    const lines = entries.map(e =>
      `  - \`${e.label}\` — ${e.title} [${e.severity_typical}]`
    );
    sections.push(`**${cat}:**\n${lines.join('\n')}`);
  }
  return sections.join('\n\n');
}
