/**
 * Browser-compatible Solidity compiler.
 *
 * When called from a Web Worker (like escalate-worker), loads solc directly
 * via fetch+eval — no sub-worker needed since we're already off the main thread.
 *
 * When called from the main thread, delegates to an inline Worker to avoid
 * the 8MB sync WebAssembly.compile limit.
 */

let solcCompile: ((input: string) => string) | null = null;
let solcLoading: Promise<void> | null = null;

/** Load solc directly in current context (for use in workers). */
async function loadSolcDirect(): Promise<void> {
  if (solcCompile) return;
  if (solcLoading) { await solcLoading; return; }

  solcLoading = (async () => {
    const url = self.location.origin + '/soljson.js';
    const resp = await fetch(url);
    if (!resp.ok) throw new Error('Failed to fetch solc: ' + resp.status);
    const text = await resp.text();

    // Set up the Module object that soljson expects
    (self as any).Module = undefined;
    (self as any).module = { exports: {} };

    // Evaluate the soljson script in the worker's global scope
    // Must use eval() (not new Function) so it can access self/globalThis
    (0, eval)(text);

    const soljson = (self as any).Module;
    if (!soljson || !soljson.cwrap) {
      throw new Error('solc module did not load correctly');
    }

    const compile = soljson.cwrap('solidity_compile', 'string', ['string', 'number', 'number']);
    solcCompile = (input: string) => compile(input, 0, 0);
  })();

  await solcLoading;
}

function compileWithSolc(source: string, contractName: string): { abi: string; bytecode: string } {
  if (!solcCompile) throw new Error('solc not loaded');

  const input = JSON.stringify({
    language: 'Solidity',
    sources: { 'Harness.sol': { content: source } },
    settings: {
      outputSelection: { '*': { '*': ['abi', 'evm.bytecode.object'] } },
      optimizer: { enabled: false },
    },
  });

  const outputJson = solcCompile(input);
  const output = JSON.parse(outputJson);

  if (output.errors && output.errors.some((e: any) => e.severity === 'error')) {
    const errors = output.errors
      .filter((e: any) => e.severity === 'error')
      .map((e: any) => e.formattedMessage)
      .join('\n');
    throw new Error('Compilation failed:\n' + errors);
  }

  const contracts = output.contracts && output.contracts['Harness.sol'];
  if (!contracts) throw new Error('No contracts in compilation output');

  const name = Object.keys(contracts).find(n => n === contractName)
    || Object.keys(contracts).find(n => n.includes('Harness'))
    || Object.keys(contracts)[0];

  if (!name) throw new Error('Contract not found: ' + contractName);

  const c = contracts[name];
  return {
    abi: JSON.stringify(c.abi),
    bytecode: c.evm.bytecode.object,
  };
}

// ── Inline worker for main-thread usage ──

let workerInstance: Worker | null = null;
let workerRequestId = 0;
const workerPending = new Map<number, { resolve: (v: any) => void; reject: (e: any) => void }>();

function getMainThreadWorker(): Worker {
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
      const { id, source, contractName } = e.data;
      try {
        await loadSolc();
        const input = JSON.stringify({
          language: 'Solidity',
          sources: { 'Harness.sol': { content: source } },
          settings: {
            outputSelection: { '*': { '*': ['abi', 'evm.bytecode.object'] } },
            optimizer: { enabled: false },
          },
        });
        const outputJson = solcCompile(input);
        const output = JSON.parse(outputJson);
        if (output.errors && output.errors.some(e => e.severity === 'error')) {
          const errors = output.errors.filter(e => e.severity === 'error').map(e => e.formattedMessage).join('\\n');
          self.postMessage({ id, error: 'Compilation failed:\\n' + errors });
          return;
        }
        const contracts = output.contracts && output.contracts['Harness.sol'];
        if (!contracts) { self.postMessage({ id, error: 'No contracts found' }); return; }
        const name = Object.keys(contracts).find(n => n === contractName)
          || Object.keys(contracts).find(n => n.includes('Harness'))
          || Object.keys(contracts)[0];
        if (!name) { self.postMessage({ id, error: 'Contract not found' }); return; }
        const c = contracts[name];
        self.postMessage({ id, result: { abi: JSON.stringify(c.abi), bytecode: c.evm.bytecode.object } });
      } catch (err) {
        self.postMessage({ id, error: err.message || String(err) });
      }
    };
  `;

  const blob = new Blob([workerCode], { type: 'application/javascript' });
  workerInstance = new Worker(URL.createObjectURL(blob));

  workerInstance.onmessage = (e) => {
    const { id, result, error } = e.data;
    if (id == null) return;
    const p = workerPending.get(id);
    if (!p) return;
    workerPending.delete(id);
    if (error) p.reject(new Error(error));
    else p.resolve(result);
  };

  return workerInstance;
}

function compileViaWorker(source: string, contractName: string): Promise<{ abi: string; bytecode: string }> {
  const w = getMainThreadWorker();
  const id = ++workerRequestId;
  return new Promise((resolve, reject) => {
    workerPending.set(id, { resolve, reject });
    w.postMessage({ id, source, contractName });
  });
}

// ── Public API ──

const isWorkerContext = typeof (self as any).document === 'undefined';

export async function loadSolcBrowser(_version?: string): Promise<void> {
  if (isWorkerContext) {
    await loadSolcDirect();
  }
  // Main thread: lazy-loads on first compile via worker
}

export async function compileSolidity(
  source: string,
  contractName: string,
  _solcVersion?: string,
): Promise<{ abi: string; bytecode: string }> {
  if (isWorkerContext) {
    await loadSolcDirect();
    return compileWithSolc(source, contractName);
  }
  return compileViaWorker(source, contractName);
}
