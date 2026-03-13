/**
 * Solidity compilation with structured diagnostics.
 *
 * Wraps solc-js in an inline worker to return errors/warnings with source locations
 * instead of just abi+bytecode. Used by the fuzz editor for inline error display.
 */

export interface SolcDiagnostic {
  severity: 'error' | 'warning' | 'info';
  message: string;
  formattedMessage: string;
  /** 0-indexed line number in source */
  line: number;
  /** 0-indexed column */
  column: number;
  /** Length of the highlighted span */
  length: number;
  errorCode?: string;
  type?: string;
}

export interface CompileResult {
  success: boolean;
  diagnostics: SolcDiagnostic[];
  abi?: any[];
  bytecode?: string;
  contractName?: string;
}

// ── Inline worker for main-thread usage ──

let workerInstance: Worker | null = null;
let workerRequestId = 0;
const workerPending = new Map<number, { resolve: (v: any) => void; reject: (e: any) => void }>();

function getWorker(): Worker {
  if (workerInstance) return workerInstance;

  const workerCode = `
    let solcCompile = null;
    let loading = null;

    async function loadSolc() {
      if (solcCompile) return;
      if (loading) { await loading; return; }
      loading = (async () => {
        const url = self.location.origin + '/soljson.js';
        self.Module = undefined;
        self.module = { exports: {} };
        importScripts(url);
        const soljson = self.Module;
        if (!soljson || !soljson.cwrap) throw new Error('solc module did not load correctly');
        const compile = soljson.cwrap('solidity_compile', 'string', ['string', 'number', 'number']);
        solcCompile = (input) => compile(input, 0, 0);
      })();
      await loading;
    }

    self.onmessage = async (e) => {
      const { id, source, filename } = e.data;
      try {
        await loadSolc();

        const input = JSON.stringify({
          language: 'Solidity',
          sources: { [filename]: { content: source } },
          settings: {
            outputSelection: { '*': { '*': ['abi', 'evm.bytecode.object'] } },
            optimizer: { enabled: false },
          },
        });

        const outputJson = solcCompile(input);
        const output = JSON.parse(outputJson);
        self.postMessage({ id, output, filename });
      } catch (err) {
        self.postMessage({ id, error: err.message || String(err) });
      }
    };
  `;

  const blob = new Blob([workerCode], { type: 'application/javascript' });
  workerInstance = new Worker(URL.createObjectURL(blob));

  workerInstance.onmessage = (e) => {
    const { id } = e.data;
    if (id == null) return;
    const p = workerPending.get(id);
    if (!p) return;
    workerPending.delete(id);
    if (e.data.error) p.reject(new Error(e.data.error));
    else p.resolve({ output: e.data.output, filename: e.data.filename });
  };

  return workerInstance;
}

function parseDiagnostic(err: any, source: string): SolcDiagnostic {
  let line = 0;
  let column = 0;
  let length = 0;

  // solc returns sourceLocation with start/end byte offsets
  const loc = err.sourceLocation;
  if (loc && loc.start != null) {
    // Convert byte offset to line/column
    const before = source.slice(0, loc.start);
    line = (before.match(/\n/g) || []).length;
    column = loc.start - (before.lastIndexOf('\n') + 1);
    length = Math.max(0, (loc.end ?? loc.start) - loc.start);
  }

  return {
    severity: err.severity === 'error' ? 'error' : err.severity === 'warning' ? 'warning' : 'info',
    message: err.message || '',
    formattedMessage: err.formattedMessage || err.message || '',
    line,
    column,
    length,
    errorCode: err.errorCode,
    type: err.type,
  };
}

/**
 * Compile Solidity source and return structured diagnostics + artifacts.
 */
export async function compileWithDiagnostics(
  source: string,
  filename = 'Harness.sol',
): Promise<CompileResult> {
  const w = getWorker();
  const id = ++workerRequestId;

  const { output } = await new Promise<{ output: any; filename: string }>((resolve, reject) => {
    workerPending.set(id, { resolve, reject });
    w.postMessage({ id, source, filename });
  });

  const diagnostics: SolcDiagnostic[] = (output.errors || []).map((e: any) => parseDiagnostic(e, source));
  const hasErrors = diagnostics.some(d => d.severity === 'error');

  if (hasErrors || !output.contracts?.[filename]) {
    return { success: false, diagnostics };
  }

  const contracts = output.contracts[filename];
  const contractName = Object.keys(contracts).find(n => n.includes('Harness'))
    || Object.keys(contracts)[0];

  if (!contractName) {
    return { success: false, diagnostics };
  }

  const c = contracts[contractName];
  return {
    success: true,
    diagnostics,
    abi: c.abi,
    bytecode: c.evm?.bytecode?.object,
    contractName,
  };
}
