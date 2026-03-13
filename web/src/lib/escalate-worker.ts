/**
 * Web Worker that runs the escalation pipeline off the main thread.
 * Handles: harness generation → solc compile → fuzzer WASM → report results.
 */

import { generateHarness, type HarnessInput } from './harness-gen';
import { compileSolidity } from './solc-browser';

let fuzzerModule: any = null;

async function loadFuzzer(): Promise<any> {
  if (fuzzerModule) return fuzzerModule;
  const mod = await import('recon-fuzzer-wasm');
  await mod.default();
  fuzzerModule = mod;
  return fuzzerModule;
}

function compareBigIntStr(a: string, b: string): number {
  try {
    const ba = BigInt(a);
    const bb = BigInt(b);
    return ba > bb ? 1 : ba < bb ? -1 : 0;
  } catch {
    return 0;
  }
}

async function runEscalation(id: number, input: HarnessInput, iterations: number) {
  const progress = (msg: string) => self.postMessage({ id, type: 'progress', msg });
  const harness = generateHarness(input);
  const fnName = harness.optimizeFnNames[0] ?? 'unknown';

  try {
    progress('Compiling harness...');
    const { abi, bytecode } = await compileSolidity(harness.source, harness.contractName);

    progress('Loading fuzzer...');
    const fuzzerMod = await loadFuzzer();

    progress('Deploying harness...');
    // Must provide ALL EConfig fields or serde falls back to default (test_limit: 50000)
    const config = JSON.stringify({
      seed: 0,
      seq_len: 1,
      test_limit: iterations,
      shrink_limit: 1000,
      max_value: '0xffffffffffffffffffffffffffffffff',
      max_time_delay: 604800,
      max_block_delay: 60480,
    });
    const fuzzer = new fuzzerMod.WasmFuzzer(config);

    const deployResult = JSON.parse(fuzzer.deploy_raw(harness.contractName, abi, bytecode));
    if (!deployResult.success) {
      throw new Error(`Deploy failed: ${deployResult.error ?? JSON.stringify(deployResult)}`);
    }

    const modeResult = JSON.parse(fuzzer.set_mode('optimization'));
    if (!modeResult.success) {
      throw new Error(`Set mode failed: ${JSON.stringify(modeResult)}`);
    }

    progress(`Fuzzing (0/${iterations})...`);
    const batchSize = 5000;
    let totalCalls = 0;
    let maxValue = '0';

    while (fuzzer.is_running() && totalCalls < iterations) {
      const n = Math.min(batchSize, iterations - totalCalls);
      const statusJson = fuzzer.run_steps(n);
      const status = JSON.parse(statusJson);
      totalCalls = status.call_count ?? totalCalls + n;

      for (const test of (status.tests ?? [])) {
        if (test.name?.includes('echidna_') && test.value != null) {
          const val = test.value.toString();
          if (compareBigIntStr(val, maxValue) > 0) {
            maxValue = val;
          }
        }
      }

      progress(`Fuzzing (${totalCalls}/${iterations})... max loss: ${maxValue}`);
    }

    fuzzer.stop();

    const I256_MIN = '-57896044618658097711785492504343953926634992332820282019728792003956564819968';
    const hasLoss = maxValue !== '0' && maxValue !== I256_MIN;
    const summary = hasLoss
      ? `Max precision loss: ${maxValue} (${totalCalls} iterations)`
      : `No precision loss detected (${totalCalls} iterations)`;

    fuzzer.free();

    self.postMessage({
      id,
      type: 'result',
      result: {
        kind: input.kind,
        description: harness.description,
        fnName,
        maxLoss: maxValue,
        hasLoss,
        iterations: totalCalls,
        summary,
        harnessSource: harness.source,
      },
    });
  } catch (err: any) {
    self.postMessage({
      id,
      type: 'result',
      result: {
        kind: input.kind,
        description: harness.description,
        fnName,
        maxLoss: '0',
        hasLoss: false,
        iterations: 0,
        summary: `Escalation failed: ${err.message}`,
        harnessSource: harness.source,
        error: err.message,
      },
    });
  }
}

self.onmessage = (e: MessageEvent) => {
  const { id, input, iterations } = e.data;
  runEscalation(id, input, iterations);
};
