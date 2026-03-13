/**
 * Fuzz runner worker — takes user-edited Solidity source, compiles, deploys,
 * and fuzzes indefinitely until stopped. Sends status updates every batch.
 *
 * Messages IN:
 *   { type: 'start', source: string, contractName: string }
 *   { type: 'stop' }
 *
 * Messages OUT:
 *   { type: 'compiling' }
 *   { type: 'compile-error', errors: string[] }
 *   { type: 'deploying' }
 *   { type: 'deploy-error', error: string }
 *   { type: 'running' }
 *   { type: 'status', data: FuzzStatus }
 *   { type: 'stopped', data: FuzzStatus }
 *   { type: 'error', error: string }
 */

import { compileSolidity, loadSolcBrowser } from './solc-browser';

interface FuzzStatus {
  callCount: number;
  coveragePoints: number;
  corpusSize: number;
  maxValue: string;
  hasLoss: boolean;
  tests: any[];
  events: string[];
  running: boolean;
  elapsed: number;
}

let fuzzerInstance: any = null;
let running = false;

function compareBigIntStr(a: string, b: string): number {
  try {
    const ba = BigInt(a);
    const bb = BigInt(b);
    return ba > bb ? 1 : ba < bb ? -1 : 0;
  } catch {
    return 0;
  }
}

async function loadFuzzer(): Promise<any> {
  const mod = await import('recon-fuzzer-wasm');
  await mod.default();
  return mod;
}

async function start(source: string, contractName: string) {
  running = true;
  const t0 = performance.now();

  // Phase 1: Compile
  self.postMessage({ type: 'compiling' });
  try {
    await loadSolcBrowser();
  } catch (err: any) {
    self.postMessage({ type: 'error', error: `Failed to load solc: ${err.message}` });
    running = false;
    return;
  }

  let abi: string;
  let bytecode: string;
  try {
    const result = await compileSolidity(source, contractName);
    abi = result.abi;
    bytecode = result.bytecode;
  } catch (err: any) {
    self.postMessage({ type: 'compile-error', errors: [err.message] });
    running = false;
    return;
  }

  // Phase 2: Deploy
  self.postMessage({ type: 'deploying' });
  let fuzzerMod: any;
  try {
    fuzzerMod = await loadFuzzer();
  } catch (err: any) {
    self.postMessage({ type: 'error', error: `Failed to load fuzzer: ${err.message}` });
    running = false;
    return;
  }

  try {
    // Must provide ALL EConfig fields or serde falls back to default (test_limit: 50000)
    const config = JSON.stringify({
      seed: 0,
      seq_len: 1,
      test_limit: 9007199254740991, // Number.MAX_SAFE_INTEGER — effectively unlimited
      shrink_limit: 1000,
      max_value: '0xffffffffffffffffffffffffffffffff',
      max_time_delay: 604800,
      max_block_delay: 60480,
    });
    fuzzerInstance = new fuzzerMod.WasmFuzzer(config);

    const deployResult = JSON.parse(fuzzerInstance.deploy_raw(contractName, abi, bytecode));
    if (!deployResult.success) {
      throw new Error(`Deploy failed: ${deployResult.error ?? JSON.stringify(deployResult)}`);
    }

    const modeResult = JSON.parse(fuzzerInstance.set_mode('optimization'));
    if (!modeResult.success) {
      throw new Error(`Set mode failed: ${JSON.stringify(modeResult)}`);
    }
  } catch (err: any) {
    self.postMessage({ type: 'deploy-error', error: err.message });
    running = false;
    return;
  }

  // Phase 3: Fuzz indefinitely
  self.postMessage({ type: 'running' });

  const BATCH_SIZE = 5000;
  let maxValue = '0';
  const I256_MIN = '-57896044618658097711785492504343953926634992332820282019728792003956564819968';

  while (running && fuzzerInstance.is_running()) {
    const statusJson = fuzzerInstance.run_steps(BATCH_SIZE);
    const status = JSON.parse(statusJson);

    // Track max optimization value
    for (const test of (status.tests ?? [])) {
      if (test.name?.includes('echidna_') && test.value != null) {
        const val = test.value.toString();
        if (compareBigIntStr(val, maxValue) > 0) {
          maxValue = val;
        }
      }
    }

    const hasLoss = maxValue !== '0' && maxValue !== I256_MIN;

    const fuzzStatus: FuzzStatus = {
      callCount: status.call_count ?? 0,
      coveragePoints: status.coverage_points ?? 0,
      corpusSize: status.corpus_size ?? 0,
      maxValue,
      hasLoss,
      tests: status.tests ?? [],
      events: status.events ?? [],
      running: true,
      elapsed: performance.now() - t0,
    };

    self.postMessage({ type: 'status', data: fuzzStatus });

    // Yield to message loop so 'stop' messages can be processed
    await new Promise(r => setTimeout(r, 0));
  }

  // Send final status
  const hasLoss = maxValue !== '0' && maxValue !== I256_MIN;
  const finalStatus: FuzzStatus = {
    callCount: fuzzerInstance.get_call_count(),
    coveragePoints: 0,
    corpusSize: fuzzerInstance.get_corpus_size(),
    maxValue,
    hasLoss,
    tests: [],
    events: [],
    running: false,
    elapsed: performance.now() - t0,
  };

  try { fuzzerInstance.stop(); } catch {}
  try { fuzzerInstance.free(); } catch {}
  fuzzerInstance = null;

  self.postMessage({ type: 'stopped', data: finalStatus });
  running = false;
}

self.onmessage = (e: MessageEvent) => {
  const { type } = e.data;
  if (type === 'start') {
    start(e.data.source, e.data.contractName);
  } else if (type === 'stop') {
    running = false;
  }
};
