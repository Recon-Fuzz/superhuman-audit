/**
 * Annotation types and helpers for coverage class review.
 * Ported from cc-web/lib/review-store.ts.
 */

export type ReviewStatus = 'safe' | 'issue' | 'not-sure' | null;

// --- Concern colors (CSS custom property based, not Tailwind) ---

export interface ConcernColorSet {
  text: string;
  bg: string;
  border: string;
}

export const CONCERN_PALETTE: Record<string, ConcernColorSet> = {
  red:    { text: '#f85149', bg: 'rgba(248,81,73,0.12)',  border: 'rgba(248,81,73,0.3)'  },
  amber:  { text: '#d29922', bg: 'rgba(210,153,34,0.12)', border: 'rgba(210,153,34,0.3)' },
  rose:   { text: '#f472b6', bg: 'rgba(244,114,182,0.12)',border: 'rgba(244,114,182,0.3)'},
  orange: { text: '#fb923c', bg: 'rgba(251,146,60,0.12)', border: 'rgba(251,146,60,0.3)' },
  violet: { text: '#a78bfa', bg: 'rgba(167,139,250,0.12)',border: 'rgba(167,139,250,0.3)'},
  sky:    { text: '#38bdf8', bg: 'rgba(56,189,248,0.12)', border: 'rgba(56,189,248,0.3)' },
  teal:   { text: '#2dd4bf', bg: 'rgba(45,212,191,0.12)', border: 'rgba(45,212,191,0.3)' },
  zinc:   { text: '#a1a1aa', bg: 'rgba(161,161,170,0.08)',border: 'rgba(161,161,170,0.2)'},
};

export type ConcernColor = keyof typeof CONCERN_PALETTE;

export const CONCERN_COLOR_KEYS = Object.keys(CONCERN_PALETTE) as ConcernColor[];

export const DEFAULT_CONCERN_COLORS: Record<string, ConcernColor> = {
  overflow: 'red',
  truncation: 'amber',
  reentrancy: 'rose',
  precision: 'amber',
  'access-control': 'orange',
  'unchecked-return': 'violet',
  underflow: 'red',
  'division-by-zero': 'red',
  downcast: 'amber',
};

// --- Per-concern annotation ---

export interface ConcernAnnotation {
  status: ReviewStatus;
  note: string;
  color?: ConcernColor;
}

// --- Class-level annotation ---

export interface Annotation {
  status: ReviewStatus;
  flags: { fv: boolean; fuzz: boolean; ut: boolean };
  note: string;
  dismissedConcerns?: string[];
  addedConcerns?: string[];
  concernAnnotations: Record<string, ConcernAnnotation>;
  statusOverride?: boolean;
}

// Key format: "ContractName.functionName.className"
export type AnnotationStore = Record<string, Annotation>;

// --- Helpers ---

export function emptyAnnotation(): Annotation {
  return {
    status: null,
    flags: { fv: false, fuzz: false, ut: false },
    note: '',
    concernAnnotations: {},
  };
}

export function getActiveConcerns(
  concerns: string[],
  ann: Annotation | undefined,
): string[] {
  const dismissed = new Set(ann?.dismissedConcerns || []);
  const active: string[] = [];
  for (const c of concerns) {
    if (!dismissed.has(c)) active.push(c);
  }
  for (const c of ann?.addedConcerns || []) {
    active.push(c);
  }
  return active;
}

export function getConcernColor(
  label: string,
  ann: Annotation | undefined,
  isCustom: boolean,
): ConcernColor {
  const override = ann?.concernAnnotations?.[label]?.color;
  if (override) return override;
  if (DEFAULT_CONCERN_COLORS[label]) return DEFAULT_CONCERN_COLORS[label];
  // Prefix match for labels like "reentrancy: writes X after call"
  const prefix = label.split(':')[0].trim();
  if (prefix !== label && DEFAULT_CONCERN_COLORS[prefix]) return DEFAULT_CONCERN_COLORS[prefix];
  return isCustom ? 'sky' : 'zinc';
}

/**
 * Aggregate class status from concern annotations (worst wins).
 * issue > not-sure > safe > null
 */
export function aggregateStatus(
  ann: Annotation | undefined,
  activeConcerns: string[],
): ReviewStatus {
  if (!ann) return null;
  if (ann.statusOverride) return ann.status;

  const ca = ann.concernAnnotations;
  if (!ca || activeConcerns.length === 0) {
    if (ann.status) return ann.status;
    if (ann.note) return 'safe';
    return null;
  }

  const hasAnyConcernAnnotation = activeConcerns.some(c => ca[c]?.status != null);
  if (!hasAnyConcernAnnotation) return ann.status;

  let worst: ReviewStatus = null;
  for (const c of activeConcerns) {
    const s = ca[c]?.status ?? null;
    if (s === 'issue') return 'issue';
    if (s === 'not-sure') worst = 'not-sure';
    else if (s === 'safe' && worst === null) worst = 'safe';
  }

  const allReviewed = activeConcerns.every(c => ca[c]?.status != null);
  if (!allReviewed && worst === 'safe') return null;

  return worst;
}

// --- LocalStorage persistence ---

const STORAGE_KEY = 'solc-audit-annotations';

export function loadAnnotations(): AnnotationStore {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    return raw ? JSON.parse(raw) : {};
  } catch {
    return {};
  }
}

export function saveAnnotations(store: AnnotationStore): void {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(store));
  } catch (e) {
    console.warn('Failed to save annotations:', e);
  }
}
