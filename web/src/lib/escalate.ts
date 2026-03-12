/**
 * Auto-escalation engine — delegates all heavy work to a Web Worker
 * so the main thread stays responsive during compilation and fuzzing.
 */

import type { HarnessInput } from './harness-gen';

export interface EscalationResult {
  kind: string;
  description: string;
  fnName: string;
  maxLoss: string;
  hasLoss: boolean;
  iterations: number;
  summary: string;
  harnessSource: string;
  error?: string;
}

export type EscalationProgress = (msg: string) => void;

let worker: Worker | null = null;
let nextId = 0;
const pending = new Map<number, {
  resolve: (r: EscalationResult) => void;
  onProgress?: EscalationProgress;
}>();

function getWorker(): Worker {
  if (worker) return worker;
  worker = new Worker(
    new URL('./escalate-worker.ts', import.meta.url),
    { type: 'module' },
  );
  worker.onmessage = (e) => {
    const { id, type, msg, result } = e.data;
    const p = pending.get(id);
    if (!p) return;
    if (type === 'progress') {
      p.onProgress?.(msg);
    } else if (type === 'result') {
      pending.delete(id);
      p.resolve(result);
    }
  };
  return worker;
}

/**
 * Escalate a single truncation concern off the main thread.
 */
export function escalateConcern(
  input: HarnessInput,
  iterations: number = 50000,
  onProgress?: EscalationProgress,
): Promise<EscalationResult> {
  const w = getWorker();
  const id = ++nextId;

  return new Promise((resolve) => {
    pending.set(id, { resolve, onProgress });
    w.postMessage({ id, input, iterations });
  });
}

/**
 * Escalate multiple concerns in sequence.
 */
export async function escalateAll(
  inputs: HarnessInput[],
  iterations: number = 50000,
  onProgress?: (concernIdx: number, msg: string) => void,
): Promise<EscalationResult[]> {
  const results: EscalationResult[] = [];
  for (let i = 0; i < inputs.length; i++) {
    const result = await escalateConcern(
      inputs[i],
      iterations,
      (msg) => onProgress?.(i, msg),
    );
    results.push(result);
  }
  return results;
}
