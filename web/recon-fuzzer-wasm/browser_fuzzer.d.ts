/* tslint:disable */
/* eslint-disable */

export class WasmEvm {
    free(): void;
    [Symbol.dispose](): void;
    assume_rejected(): boolean;
    call(from: string, to: string, calldata: string, value: string): string;
    defaults(): string;
    deploy(deployer: string, bytecode: string): string;
    get_nonce(addr: string): string;
    get_storage(addr: string, slot: string): string;
    constructor();
    reset(): void;
    revert_to(id: number): boolean;
    set_balance(addr: string, balance: string): string;
    set_code(addr: string, code: string): string;
    set_nonce(addr: string, nonce: string): string;
    set_storage(addr: string, slot: string, value: string): string;
    snapshot(): number;
}

/**
 * Worker-side API — each web worker creates one of these.
 * Holds a WorkerEnv with Arc<SharedState> reference + worker-local EVM.
 *
 * SAFETY: We use UnsafeCell to avoid wasm-bindgen's RefCell-like borrow tracking,
 * which races across threads when SharedArrayBuffer is used (borrow flags live in
 * shared WASM linear memory). Each WasmFuzzWorker is exclusively owned by one
 * web worker thread, so &self -> &mut inner is safe.
 */
export class WasmFuzzWorker {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Get this worker's total call count (lifetime, not the sync counter).
     */
    call_count(): number;
    /**
     * Drain event log (coordinator can poll this for worker-specific events).
     */
    drain_events(): string;
    /**
     * Check if the campaign is still running.
     */
    is_running(): boolean;
    /**
     * Create a new worker from exported state.
     * Each worker gets its own EVM instance but shares state through SharedState.
     */
    constructor(state_json: string, worker_id: number, seed: number);
    /**
     * Run N fuzzing iterations. Workers directly read/write shared state.
     */
    run_batch(n: number): void;
    /**
     * Get worker-local status (mainly for debugging).
     */
    status(): string;
}

export class WasmFuzzer {
    free(): void;
    [Symbol.dispose](): void;
    apply_sync(sync_json: string): string;
    deploy(contract_name: string): string;
    deploy_raw(name: string, abi_json: string, bytecode_hex: string): string;
    export_state(): string;
    format_final_results_from_merged(merged_json: string): string;
    get_call_count(): number;
    get_corpus_size(): number;
    get_final_results(): string;
    get_reproducer(test_idx: number): string;
    get_tests(): string;
    import_state(state_json: string, worker_id: number, seed: number): string;
    is_running(): boolean;
    load_artifact(artifact_json: string): string;
    load_artifacts(artifacts_json_array: string): string;
    load_build_info(build_info_json: string): string;
    load_config(yaml_str: string): string;
    constructor(config_json: string);
    run_batch(n: number, worker_id: number): string;
    run_steps(n: number): string;
    set_mode(mode: string): string;
    stop(): void;
}

/**
 * Coordinator-side API for setting up the shared fuzzing campaign.
 * Used on the main thread to deploy contracts, create tests, and initialize SharedState.
 */
export class WasmSharedFuzzer {
    free(): void;
    [Symbol.dispose](): void;
    deploy(contract_name: string): string;
    /**
     * Export EVM state for workers to clone (each worker needs its own EVM).
     * Returns serialized state that workers use to initialize their EVM.
     */
    export_state(): string;
    /**
     * Format final results with traces (coordinator runs this after stopping).
     */
    get_final_results(): string;
    /**
     * Initialize SharedState from current CampaignState.
     * Must be called after deploy + set_mode, before creating workers.
     * Transfers tests, coverage, codehash_map into the global SharedState.
     */
    init_shared_state(): string;
    /**
     * Check if campaign is still running.
     */
    is_running(): boolean;
    load_artifacts(artifacts_json_array: string): string;
    load_build_info(build_info_json: string): string;
    load_config(yaml_str: string): string;
    constructor(config_json: string);
    set_mode(mode: string): string;
    /**
     * Get status from shared state (coordinator reads shared data).
     * Format matches main fuzzer's output::print_status exactly.
     */
    status(): string;
    /**
     * Stop all workers.
     */
    stop(): void;
}

export function wasm_safe_thread_entry_point(work: any): void;

/**
 * Returns the number of pending async tasks.
 *
 * This is exported for use by the worker's JavaScript code to wait for
 * all tasks to complete before closing.
 */
export function wasm_safe_thread_pending_tasks(): number;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly __wbg_wasmevm_free: (a: number, b: number) => void;
    readonly __wbg_wasmfuzzer_free: (a: number, b: number) => void;
    readonly __wbg_wasmfuzzworker_free: (a: number, b: number) => void;
    readonly __wbg_wasmsharedfuzzer_free: (a: number, b: number) => void;
    readonly wasmevm_assume_rejected: (a: number) => number;
    readonly wasmevm_call: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number) => [number, number];
    readonly wasmevm_defaults: (a: number) => [number, number];
    readonly wasmevm_deploy: (a: number, b: number, c: number, d: number, e: number) => [number, number];
    readonly wasmevm_get_nonce: (a: number, b: number, c: number) => [number, number];
    readonly wasmevm_get_storage: (a: number, b: number, c: number, d: number, e: number) => [number, number];
    readonly wasmevm_new: () => number;
    readonly wasmevm_reset: (a: number) => void;
    readonly wasmevm_revert_to: (a: number, b: number) => number;
    readonly wasmevm_set_balance: (a: number, b: number, c: number, d: number, e: number) => [number, number];
    readonly wasmevm_set_code: (a: number, b: number, c: number, d: number, e: number) => [number, number];
    readonly wasmevm_set_nonce: (a: number, b: number, c: number, d: number, e: number) => [number, number];
    readonly wasmevm_set_storage: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number];
    readonly wasmevm_snapshot: (a: number) => number;
    readonly wasmfuzzer_apply_sync: (a: number, b: number, c: number) => [number, number];
    readonly wasmfuzzer_deploy: (a: number, b: number, c: number) => [number, number];
    readonly wasmfuzzer_deploy_raw: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number];
    readonly wasmfuzzer_export_state: (a: number) => [number, number];
    readonly wasmfuzzer_format_final_results_from_merged: (a: number, b: number, c: number) => [number, number];
    readonly wasmfuzzer_get_call_count: (a: number) => number;
    readonly wasmfuzzer_get_corpus_size: (a: number) => number;
    readonly wasmfuzzer_get_final_results: (a: number) => [number, number];
    readonly wasmfuzzer_get_reproducer: (a: number, b: number) => [number, number];
    readonly wasmfuzzer_get_tests: (a: number) => [number, number];
    readonly wasmfuzzer_import_state: (a: number, b: number, c: number, d: number, e: number) => [number, number];
    readonly wasmfuzzer_is_running: (a: number) => number;
    readonly wasmfuzzer_load_artifact: (a: number, b: number, c: number) => [number, number];
    readonly wasmfuzzer_load_artifacts: (a: number, b: number, c: number) => [number, number];
    readonly wasmfuzzer_load_build_info: (a: number, b: number, c: number) => [number, number];
    readonly wasmfuzzer_load_config: (a: number, b: number, c: number) => [number, number];
    readonly wasmfuzzer_new: (a: number, b: number) => number;
    readonly wasmfuzzer_run_batch: (a: number, b: number, c: number) => [number, number];
    readonly wasmfuzzer_run_steps: (a: number, b: number) => [number, number];
    readonly wasmfuzzer_set_mode: (a: number, b: number, c: number) => [number, number];
    readonly wasmfuzzer_stop: (a: number) => void;
    readonly wasmfuzzworker_call_count: (a: number) => number;
    readonly wasmfuzzworker_drain_events: (a: number) => [number, number];
    readonly wasmfuzzworker_is_running: (a: number) => number;
    readonly wasmfuzzworker_new: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly wasmfuzzworker_run_batch: (a: number, b: number) => void;
    readonly wasmfuzzworker_status: (a: number) => [number, number];
    readonly wasmsharedfuzzer_deploy: (a: number, b: number, c: number) => [number, number];
    readonly wasmsharedfuzzer_export_state: (a: number) => [number, number];
    readonly wasmsharedfuzzer_get_final_results: (a: number) => [number, number];
    readonly wasmsharedfuzzer_init_shared_state: (a: number) => [number, number];
    readonly wasmsharedfuzzer_is_running: (a: number) => number;
    readonly wasmsharedfuzzer_load_artifacts: (a: number, b: number, c: number) => [number, number];
    readonly wasmsharedfuzzer_load_build_info: (a: number, b: number, c: number) => [number, number];
    readonly wasmsharedfuzzer_load_config: (a: number, b: number, c: number) => [number, number];
    readonly wasmsharedfuzzer_new: (a: number, b: number) => number;
    readonly wasmsharedfuzzer_set_mode: (a: number, b: number, c: number) => [number, number];
    readonly wasmsharedfuzzer_status: (a: number) => [number, number];
    readonly wasmsharedfuzzer_stop: (a: number) => void;
    readonly wasm_safe_thread_entry_point: (a: any) => void;
    readonly wasm_safe_thread_pending_tasks: () => number;
    readonly memory: WebAssembly.Memory;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_thread_destroy: (a?: number, b?: number, c?: number) => void;
    readonly __wbindgen_start: (a: number) => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput, memory?: WebAssembly.Memory, thread_stack_size?: number }} module - Passing `SyncInitInput` directly is deprecated.
 * @param {WebAssembly.Memory} memory - Deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput, memory?: WebAssembly.Memory, thread_stack_size?: number } | SyncInitInput, memory?: WebAssembly.Memory): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput>, memory?: WebAssembly.Memory, thread_stack_size?: number }} module_or_path - Passing `InitInput` directly is deprecated.
 * @param {WebAssembly.Memory} memory - Deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput>, memory?: WebAssembly.Memory, thread_stack_size?: number } | InitInput | Promise<InitInput>, memory?: WebAssembly.Memory): Promise<InitOutput>;
