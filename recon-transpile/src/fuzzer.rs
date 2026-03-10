//! LibAFL-based fuzzing engine for recon.
//!
//! Single entry point: `run_recon_fuzzer()` — uses LibAFL's `Launcher` for multi-core
//! fuzzing with shared corpus via LLMP (shared memory message passing).
//! Uses `IndexesLenTimeMinimizerScheduler`, `StdMutationalStage`,
//! `HitcountsMapObserver`, `TimeObserver`, `CachedOnDiskCorpus`, and `OnDiskCorpus`.

use std::borrow::Cow;
use std::collections::HashSet;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use alloy_primitives::{Address, U256};
use libafl::corpus::{CachedOnDiskCorpus, Corpus, OnDiskCorpus};
use libafl::events::launcher::Launcher;
use libafl::events::EventConfig;
use libafl::executors::{ExitKind, HasObservers};
use libafl::common::HasMetadata;
use libafl::feedbacks::{CrashFeedback, MaxMapFeedback};
use libafl::fuzzer::{Fuzzer, StdFuzzer};
use libafl::inputs::Input;
use libafl::monitors::multi::MultiMonitor;
use libafl::mutators::MutationResult;
use libafl::observers::{CanTrack, HitcountsMapObserver, StdMapObserver, TimeObserver};
use libafl::schedulers::IndexesLenTimeMinimizerScheduler;
use libafl::state::{HasCorpus, HasRand, StdState};
use libafl::Error as LibAflError;
use libafl_bolts::core_affinity::Cores;
use libafl_bolts::rands::{Rand, StdRand};
use libafl_bolts::shmem::{ShMemProvider, StdShMemProvider};
use libafl_bolts::tuples::{tuple_list, RefIndexable};
use libafl_bolts::{HasLen, Named};
use rand::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};
use sol_sym_engine::value::Value;

// ─── FuzzerConfig ────────────────────────────────────────────────

/// All parameters for a fuzzing campaign, bundled into one struct.
pub struct FuzzerConfig {
    pub harness: Arc<HarnessConfig>,
    /// Number of sequences to run (0 = unlimited).
    pub num_sequences: usize,
    /// Sequence length range.
    pub seq_len: Range<usize>,
    /// Base directory for corpus, crashes, stats, and report.
    pub corpus_dir: PathBuf,
    /// Number of parallel fuzzing workers.
    pub num_workers: usize,
    /// Monitor mode.
    pub monitor_mode: MonitorMode,
}

/// How to display fuzzer progress.
pub enum MonitorMode {
    /// MultiMonitor — per-worker stats printed to stderr (default).
    Multi,
    /// TUI dashboard (requires `tui` feature).
    #[cfg(feature = "tui")]
    Tui,
}

// ─── Codegen-instrumented coverage map ───────────────────────────
// Default fallback size when coverage_edge_count is not set.
const DEFAULT_COV_MAP_SIZE: usize = 65536;

use crate::dictionary;
use crate::runtime::PhaseConfig;
use crate::runtime::{
    apply_transition, apply_transition_with_config, check_invariants_filtered, check_optimizations,
    clear_optimization_scores, format_results_summary,
    report_optimization_results, set_harness_config_arc,
    DynamicTransition, HarnessConfig,
};
use crate::strategies::{strategy_for_type, ValueStrategy};
use crate::world::World;

use std::cell::Cell;
use std::collections::HashMap;

// ─── Global stop flag (set by SIGINT handler) ────────────────────

static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);

fn install_signal_handler() {
    use std::sync::Once;
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        STOP_REQUESTED.store(false, Ordering::SeqCst);
        unsafe {
            libc::signal(libc::SIGINT, signal_handler as *const () as libc::sighandler_t);
        }
    });
}

extern "C" fn signal_handler(_sig: libc::c_int) {
    if STOP_REQUESTED.load(Ordering::SeqCst) {
        eprintln!("\n[recon] Force exit.");
        std::process::exit(1);
    }
    STOP_REQUESTED.store(true, Ordering::SeqCst);
    eprintln!("\n[recon] Stopping gracefully... (press Ctrl+C again to force)");
}

#[allow(dead_code)]
fn should_stop() -> bool {
    STOP_REQUESTED.load(Ordering::Relaxed)
}

thread_local! {
    static DICT_INITIALIZED: Cell<bool> = const { Cell::new(false) };
}

#[allow(dead_code)]
fn ensure_dictionary_init(config: &HarnessConfig) {
    DICT_INITIALIZED.with(|init| {
        if !init.get() {
            dictionary::init_dictionary(config);
            init.set(true);
        }
    });
}

// ─── FuzzRng ──────────────────────────────────────────────────────

/// Ergonomic RNG wrapper passed to native action closures in `Suite<S>`.
pub struct FuzzRng<'a> {
    pub(crate) rng: &'a mut rand::rngs::SmallRng,
    pub(crate) actors: &'a [Address],
}

impl<'a> FuzzRng<'a> {
    pub fn actor(&mut self) -> Address {
        if self.actors.is_empty() {
            Address::ZERO
        } else {
            let idx = self.rng.gen_range(0..self.actors.len());
            self.actors[idx]
        }
    }

    pub fn range_u256(&mut self, lo: U256, hi: U256) -> U256 {
        if hi <= lo {
            return lo;
        }
        let span = hi - lo + U256::from(1u64);
        let r: u64 = self.rng.gen();
        lo + (U256::from(r) % span)
    }

    pub fn percent(&mut self, pct: u8) -> bool {
        self.rng.gen_range(0u8..100) < pct
    }

    pub fn gen_range<T, R>(&mut self, range: R) -> T
    where
        T: rand::distributions::uniform::SampleUniform,
        R: rand::distributions::uniform::SampleRange<T>,
    {
        self.rng.gen_range(range)
    }

    /// Log an actual parameter name+value for readable repro traces.
    /// Call this after generating a value so the trace shows real params
    /// instead of the raw entropy seed.
    ///
    /// Example:
    /// ```ignore
    /// let rid = rng.gen_range(0..6);
    /// rng.log("reserveId", rid);
    /// let price = rng.range_u256(lo, hi);
    /// rng.log("price", price);
    /// ```
    pub fn log(&self, name: &str, value: impl std::fmt::Display) {
        crate::runtime::push_native_param(name.to_string(), value.to_string());
    }
}

// ─── Worker Stats ────────────────────────────────────────────────

/// Statistics returned by each worker after fuzzing.
#[derive(Serialize, Deserialize)]
pub struct WorkerStats {
    pub sequences_run: usize,
    pub coverage_bits: usize,
    pub corpus_size: usize,
    /// Per-action (ok_count, revert_count) indexed by action_index.
    pub action_stats: Vec<(u64, u64)>,
    pub failed_invariants: HashSet<String>,
}

// ─── Custom Input Type ──────────────────────────────────────────

/// A sequence of `DynamicTransition`s as a LibAFL `Input`.
#[derive(Clone, Debug)]
pub struct TransitionSequence {
    pub transitions: Vec<DynamicTransition>,
}

impl TransitionSequence {
    pub fn new(transitions: Vec<DynamicTransition>) -> Self {
        Self { transitions }
    }
}

impl std::hash::Hash for TransitionSequence {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.transitions.len().hash(state);
        for t in &self.transitions {
            t.action_index.hash(state);
            t.time_delta_secs.hash(state);
            t.block_delta.hash(state);
            t.caller.hash(state);
            t.msg_value.to_be_bytes::<32>().hash(state);
            t.args.len().hash(state);
        }
    }
}

impl Serialize for TransitionSequence {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let json = serde_json::to_string(&self.transitions)
            .map_err(serde::ser::Error::custom)?;
        serializer.serialize_str(&json)
    }
}

impl<'de> Deserialize<'de> for TransitionSequence {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let json = String::deserialize(deserializer)?;
        let transitions: Vec<DynamicTransition> =
            serde_json::from_str(&json).map_err(serde::de::Error::custom)?;
        Ok(Self { transitions })
    }
}

impl HasLen for TransitionSequence {
    fn len(&self) -> usize {
        self.transitions.len()
    }
}

impl Input for TransitionSequence {
    fn generate_name(&self, id: Option<libafl::corpus::CorpusId>) -> String {
        if let Some(id) = id {
            format!("recon-seq-{}-len{}", id, self.transitions.len())
        } else {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            self.hash(&mut h);
            format!("recon-seq-{:016x}-len{}", h.finish(), self.transitions.len())
        }
    }
}

// ─── Custom Executor ─────────────────────────────────────────────

use libafl::observers::map::ExplicitTracking;

/// The tracked map observer type (with index tracking enabled).
type TrackedMapObs = ExplicitTracking<HitcountsMapObserver<StdMapObserver<'static, u8, false>>, true, false>;

/// Concrete observer tuple type.
type ObsTuple = (TrackedMapObs, (TimeObserver, ()));

// ─── Snapshot Pool (ItyFuzz-style state jumping) ─────────────────

/// Pool of interesting World states stored as snapshot IDs within the executor's World.
/// Each snapshot ID can be used with `World::revert_to()` to restore state.
struct SnapshotPool {
    /// Snapshot IDs (indices into `World.snapshots`) representing interesting states.
    snapshot_ids: Vec<usize>,
    max_size: usize,
}

impl SnapshotPool {
    fn new(max_size: usize) -> Self {
        Self {
            snapshot_ids: Vec::new(),
            max_size,
        }
    }

    /// Save a snapshot. If full, replace a random entry (reservoir sampling).
    fn save<R: Rng>(&mut self, rng: &mut R, snapshot_id: usize) {
        if self.snapshot_ids.len() < self.max_size {
            self.snapshot_ids.push(snapshot_id);
        } else {
            let idx = rng.gen_range(0..self.snapshot_ids.len());
            self.snapshot_ids[idx] = snapshot_id;
        }
    }

    /// Pick a random snapshot ID. Returns None if pool is empty.
    fn pick<R: Rng>(&self, rng: &mut R) -> Option<usize> {
        if self.snapshot_ids.is_empty() {
            None
        } else {
            let idx = rng.gen_range(0..self.snapshot_ids.len());
            Some(self.snapshot_ids[idx])
        }
    }
}

// ─── Test State Machine (matches EVM recon-fuzzer) ───────────────

/// Per-invariant test state: Open → Large → Solved.
#[derive(Clone, Debug)]
#[allow(dead_code)]
enum TestState {
    /// Not yet found a violation.
    Open,
    /// Found unshrunk violation, currently shrinking.
    Large(()),
    /// Shrinking complete, saved artifacts.
    Solved,
}

/// A LibAFL Executor that runs `TransitionSequence` against a recon `World`.
///
/// Coverage is provided by codegen-instrumented edge tracking via `ctx.coverage_hit()`.
/// The coverage map is populated by transpiled code at every branch point.
///
/// Invariant dedup across forked workers uses file-based coordination:
/// each worker atomically creates `crashes/.invariant_<name>.lock` before shrinking.
pub struct ReconExecutor {
    world: World,
    harness_addr: Address,
    config: Arc<HarnessConfig>,
    genesis_snapshot: Option<usize>,
    observers: ObsTuple,
    crash_dir: Option<PathBuf>,
    /// Per-action (ok_count, revert_count) — accumulated across all sequences.
    pub action_stats: Vec<(u64, u64)>,
    /// Invariant names that have failed during this worker's run.
    pub failed_invariants: HashSet<String>,
    /// Coverage map pointer + length, wired to ExecCtx before each execution.
    cov_map_ptr: *mut u8,
    cov_map_len: usize,
    /// Snapshot pool for ItyFuzz-style state jumping.
    snapshot_pool: SnapshotPool,
    /// Coverage bits from previous execution (for detecting new coverage).
    prev_coverage_bits: usize,
    /// RNG for snapshot decisions.
    snapshot_rng: rand::rngs::SmallRng,
    /// Per-invariant test state machine (Open → Large → Solved).
    test_states: HashMap<String, TestState>,
    /// Execution counter for throughput measurement.
    exec_count: u64,
    /// Start time for throughput measurement.
    exec_start: std::time::Instant,
}

// SAFETY: ReconExecutor is only used within a single thread.
unsafe impl Send for ReconExecutor {}

/// Count non-zero bytes in a coverage map.
fn count_coverage_edges(map: &[u8]) -> usize {
    map.iter().filter(|&&b| b != 0).count()
}

/// Allocate a coverage map of the given size, leaked to `'static` for LibAFL observers.
/// Returns (mutable slice, raw pointer, length).
fn alloc_coverage_map(size: usize) -> &'static mut [u8] {
    let v = vec![0u8; size];
    Box::leak(v.into_boxed_slice())
}

impl ReconExecutor {
    pub fn new(
        config: Arc<HarnessConfig>,
        observers: ObsTuple,
        crash_dir: Option<PathBuf>,
    ) -> Self {
        let total_actions = config.actions.len() + config.native_actions.len();
        let mut world = World::new(config.actors.len());
        let harness_addr = (config.deploy_fn)(&mut world);
        let genesis_snapshot = if config.state_reset_fn.is_some() {
            Some(world.snapshot())
        } else {
            None
        };
        Self {
            world,
            harness_addr,
            config,
            genesis_snapshot,
            observers,
            crash_dir,
            action_stats: vec![(0, 0); total_actions],
            failed_invariants: HashSet::new(),
            cov_map_ptr: std::ptr::null_mut(),
            cov_map_len: 0,
            snapshot_pool: SnapshotPool::new(64),
            prev_coverage_bits: 0,
            snapshot_rng: rand::rngs::SmallRng::seed_from_u64(0xdead_beef),
            test_states: HashMap::new(),
            exec_count: 0,
            exec_start: std::time::Instant::now(),
        }
    }



    /// Read which invariants have already been claimed by any worker (file-based).
    fn file_claimed_invariants(&self) -> HashSet<String> {
        let mut claimed = HashSet::new();
        if let Some(ref crash_dir) = self.crash_dir {
            if let Ok(entries) = std::fs::read_dir(crash_dir) {
                for entry in entries.flatten() {
                    let name = entry.file_name();
                    let name = name.to_string_lossy();
                    if let Some(inv_name) = name.strip_prefix(".invariant_").and_then(|s| s.strip_suffix(".lock")) {
                        claimed.insert(inv_name.to_string());
                    }
                }
            }
        }
        claimed
    }

    /// Atomically try to claim an invariant for shrinking. Returns true if we got it.
    fn try_claim_invariant(&self, inv_name: &str) -> bool {
        if let Some(ref crash_dir) = self.crash_dir {
            let lock_path = crash_dir.join(format!(".invariant_{}.lock", inv_name));
            // O_CREAT | O_EXCL = atomic create-if-not-exists
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&lock_path)
            {
                Ok(_) => true,
                Err(_) => false,
            }
        } else {
            true // no crash dir = always claim
        }
    }

    fn execute_sequence(&mut self, input: &TransitionSequence) -> ExitKind {
        self.exec_count += 1;
        if self.exec_count % 100 == 0 {
            let elapsed = self.exec_start.elapsed().as_secs_f64();
            let rate = self.exec_count as f64 / elapsed.max(0.001);
            eprintln!("[recon] {} sequences executed ({:.0} seq/sec, {:.1}s elapsed)",
                self.exec_count, rate, elapsed);
        }

        // Decide: start from genesis (70%) or a saved interesting snapshot (30%)
        let picked_snapshot = if !self.snapshot_pool.snapshot_ids.is_empty()
            && self.snapshot_rng.gen_range(0u32..100) < 30
        {
            self.snapshot_pool.pick(&mut self.snapshot_rng.clone())
        } else {
            None
        };

        if let Some(snap_id) = picked_snapshot {
            self.world.revert_to(snap_id);
            // Reset thread-local state so ghost variables don't leak across sequences
            if let Some(ref reset_fn) = self.config.state_reset_fn {
                reset_fn(&self.world);
            }
        } else if let Some(snap_id) = self.genesis_snapshot {
            self.world.revert_to(snap_id);
            if let Some(ref reset_fn) = self.config.state_reset_fn {
                reset_fn(&self.world);
            }
        } else {
            self.world = World::new(self.config.actors.len());
            self.harness_addr = (self.config.deploy_fn)(&mut self.world);
        }
        crate::runtime::clear_call_trace();

        // Wire coverage map into ExecCtx
        self.world.ctx.cov_map = self.cov_map_ptr;
        self.world.ctx.cov_map_len = self.cov_map_len;

        // Pre-allocate scratch transition to avoid cloning in the hot loop.
        // Only used when before hooks need to mutate args.
        let has_hooks = self.config.native_before_hook.is_some()
            || self.config.before_hook.is_some()
            || self.config.ctx_actions.iter().any(|a| a.is_some());
        let mut scratch = DynamicTransition {
            action_index: 0,
            time_delta_secs: 0,
            block_delta: 0,
            caller: Address::ZERO,
            msg_value: U256::ZERO,
            args: Vec::new(),
            resolved_args: Vec::new(),
        };

        for t in &input.transitions {
            // Only clone args when hooks might mutate them; otherwise borrow directly.
            let t_mut: &mut DynamicTransition = if has_hooks {
                scratch.action_index = t.action_index;
                scratch.time_delta_secs = t.time_delta_secs;
                scratch.block_delta = t.block_delta;
                scratch.caller = t.caller;
                scratch.msg_value = t.msg_value;
                scratch.args.clone_from(&t.args);
                scratch.resolved_args.clear();
                &mut scratch
            } else {
                // SAFETY: apply_transition only writes to resolved_args on the transition
                // when no hooks are present, and we discard the scratch anyway.
                scratch.action_index = t.action_index;
                scratch.time_delta_secs = t.time_delta_secs;
                scratch.block_delta = t.block_delta;
                scratch.caller = t.caller;
                scratch.msg_value = t.msg_value;
                scratch.args.clear();
                scratch.args.extend_from_slice(&t.args);
                scratch.resolved_args.clear();
                &mut scratch
            };

            // catch_unwind: assertion mode — panic!() inside ctx actions (e.g. invariant-as-action
            // triggering assert!(false)) is caught here and turned into ExitKind::Crash.
            let world_ptr = &mut self.world as *mut World;
            let t_mut_ptr = t_mut as *mut DynamicTransition;
            let config_ref = &self.config;
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let world = unsafe { &mut *world_ptr };
                let t_mut = unsafe { &mut *t_mut_ptr };
                apply_transition_with_config(
                    world,
                    self.harness_addr,
                    &config_ref.actions,
                    t_mut,
                    config_ref,
                )
            }));

            let outcome = match result {
                Ok(outcome) => outcome,
                Err(panic_info) => {
                    // Assertion mode: panic inside action = crash objective.
                    // Extract invariant name for dedup (matches EVM recon-fuzzer's test state machine).
                    let msg = if let Some(s) = panic_info.downcast_ref::<String>() {
                        s.clone()
                    } else if let Some(s) = panic_info.downcast_ref::<&str>() {
                        s.to_string()
                    } else {
                        "assertion failure".to_string()
                    };

                    // Derive invariant name from the action that panicked
                    let inv_name = {
                        let action_name = build_action_name_for_index(&self.config, scratch.action_index);
                        action_name
                    };

                    // Test state machine: Open → Large → Solved
                    let state = self.test_states.entry(inv_name.clone()).or_insert(TestState::Open);
                    match state {
                        TestState::Large(_) | TestState::Solved => {
                            // Already found — skip (dedup)
                            return ExitKind::Crash;
                        }
                        TestState::Open => {
                            // First time finding this assertion
                            if !self.try_claim_invariant(&inv_name) {
                                self.failed_invariants.insert(inv_name.clone());
                                *self.test_states.get_mut(&inv_name).unwrap() = TestState::Solved;
                                return ExitKind::Crash;
                            }

                            self.failed_invariants.insert(inv_name.clone());
                            eprintln!("[recon] Assertion failure in '{}': {} (seq len={})",
                                inv_name, msg, input.transitions.len());

                            // Save unshrunk crash artifacts immediately (fast)
                            if let Some(ref crash_dir) = self.crash_dir {
                                let unshrunk_dir = crash_dir.join("unshrunk");
                                let _ = std::fs::create_dir_all(&unshrunk_dir);
                                save_assertion_crash(&unshrunk_dir, &inv_name, &msg, &input.transitions, &self.config);
                            }

                            // Defer shrinking: only shrink short sequences (≤30 transitions)
                            // to avoid blocking the hot path for long sequences.
                            if input.transitions.len() <= 30 {
                                let shrunk = crate::runtime::semantic_shrink_assertion(
                                    &input.transitions,
                                    &self.config,
                                    self.config.actors.len(),
                                    scratch.action_index,
                                );
                                if let Some(ref crash_dir) = self.crash_dir {
                                    save_assertion_crash(crash_dir, &inv_name, &msg, &shrunk, &self.config);
                                }
                                eprintln!("[recon] Shrunk {} from {} to {} transitions",
                                    inv_name, input.transitions.len(), shrunk.len());
                            }

                            *self.test_states.get_mut(&inv_name).unwrap() = TestState::Solved;
                            return ExitKind::Crash;
                        }
                    }
                }
            };

            let ok = matches!(outcome, crate::runtime::TransitionOutcome::Success { .. });

            // Track per-action stats
            if scratch.action_index < self.action_stats.len() {
                if ok {
                    self.action_stats[scratch.action_index].0 += 1;
                } else {
                    self.action_stats[scratch.action_index].1 += 1;
                }
            }

            match outcome {
                crate::runtime::TransitionOutcome::Success { ref return_data } => {
                    dictionary::harvest_return_data(return_data);
                }
                crate::runtime::TransitionOutcome::Reverted {
                    selector: _,
                    ref data,
                } => {
                    dictionary::harvest_revert_data(data);
                }
                crate::runtime::TransitionOutcome::AssumeSkipped => {}
            }
        }

        // Harvest storage + events
        harvest_storage(&self.world);
        dictionary::harvest_events(&self.world.ctx.events);

        // Check invariants (property mode) — after full sequence.
        // Assertion mode (Panic(1) inside actions) is already caught inline by CallResult::allow().
        {
            let skip = self.file_claimed_invariants();

            // Check selector-based invariants (transpiled Solidity)
            let failing_name = self.config.invariants.iter().find_map(|inv| {
                if !skip.contains(&inv.name)
                    && self.world
                        .call_view(self.world.deployer, self.harness_addr, inv.selector, vec![])
                        .is_err()
                {
                    Some(inv.name.clone())
                } else {
                    None
                }
            });

            // Check native Rust invariants (.check() API)
            let failing_name = failing_name.or_else(|| {
                self.config.native_invariants.iter().find_map(|ni| {
                    if !skip.contains(&ni.name) {
                        if let Err(_) = (ni.check)(&mut self.world) {
                            Some(ni.name.clone())
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                })
            });

            if let Some(inv_name) = failing_name {
                let already_claimed = !self.try_claim_invariant(&inv_name);
                if already_claimed {
                    self.failed_invariants.insert(inv_name);
                    return ExitKind::Crash;
                }
                // Run expensive shrink+report (only one worker per invariant)
                if let Err(violation) = check_invariants_filtered(
                    &mut self.world,
                    self.harness_addr,
                    &self.config.invariants,
                    &self.config,
                    &skip,
                ) {
                    self.failed_invariants.insert(violation.invariant_name.clone());
                    if let Some(ref crash_dir) = self.crash_dir {
                        crate::corpus::save_crash_artifacts(
                            crash_dir,
                            &violation,
                            &violation.shrunk_transitions,
                            &self.config,
                        );
                    }
                    eprintln!("{}", violation.report);
                    return ExitKind::Crash;
                }
            }
        }

        check_optimizations(&mut self.world, self.harness_addr, &self.config.optimizations);

        // Save snapshot if we discovered new coverage
        let current_bits = unsafe {
            count_coverage_edges(core::slice::from_raw_parts(self.cov_map_ptr, self.cov_map_len))
        };
        if current_bits > self.prev_coverage_bits {
            let snap_id = self.world.snapshot();
            let mut rng = self.snapshot_rng.clone();
            self.snapshot_pool.save(&mut rng, snap_id);
            self.prev_coverage_bits = current_bits;

            // Dictionary learning: record all args from the coverage-causing sequence
            for t in &input.transitions {
                for arg in &t.args {
                    dictionary::harvest_value(arg);
                }
            }
        }

        ExitKind::Ok
    }
}

impl<EM, S, Z> libafl::executors::Executor<EM, TransitionSequence, S, Z> for ReconExecutor {
    fn run_target(
        &mut self,
        _fuzzer: &mut Z,
        _state: &mut S,
        _mgr: &mut EM,
        input: &TransitionSequence,
    ) -> Result<ExitKind, LibAflError> {
        Ok(self.execute_sequence(input))
    }
}

impl HasObservers for ReconExecutor {
    type Observers = ObsTuple;

    fn observers(&self) -> RefIndexable<&Self::Observers, Self::Observers> {
        RefIndexable::from(&self.observers)
    }

    fn observers_mut(&mut self) -> RefIndexable<&mut Self::Observers, Self::Observers> {
        RefIndexable::from(&mut self.observers)
    }
}

// ─── Custom Mutator ──────────────────────────────────────────────

/// Structure-aware mutator wrapping `mutate_transitions`.
pub struct ReconMutator {
    config: Arc<HarnessConfig>,
    seq_len: Range<usize>,
}

impl ReconMutator {
    pub fn new(config: Arc<HarnessConfig>, seq_len: Range<usize>) -> Self {
        Self { config, seq_len }
    }
}

impl Named for ReconMutator {
    fn name(&self) -> &Cow<'static, str> {
        static NAME: Cow<'static, str> = Cow::Borrowed("ReconMutator");
        &NAME
    }
}

impl<S> libafl::mutators::Mutator<TransitionSequence, S> for ReconMutator
where
    S: HasRand + HasCorpus<TransitionSequence>,
{
    fn mutate(
        &mut self,
        state: &mut S,
        input: &mut TransitionSequence,
    ) -> Result<MutationResult, LibAflError> {
        let seed = state.rand_mut().next();
        let mut rng = rand::rngs::SmallRng::seed_from_u64(seed);

        if input.transitions.is_empty() {
            let len = rng.gen_range(self.seq_len.clone());
            input.transitions = (0..len)
                .map(|_| random_transition(&mut rng, &self.config))
                .collect();
            return Ok(MutationResult::Mutated);
        }

        // 25% chance to grab a donor from the corpus for splice/crossover
        let donor = if rng.gen_range(0u32..100) < 25 {
            pick_random_corpus_entry(state)
        } else {
            None
        };

        input.transitions =
            mutate_transitions(&mut rng, &input.transitions, &self.config, donor.as_deref());
        Ok(MutationResult::Mutated)
    }

    fn post_exec(
        &mut self,
        _state: &mut S,
        _new_corpus_id: Option<libafl::corpus::CorpusId>,
    ) -> Result<(), LibAflError> {
        Ok(())
    }
}

/// Pick a random corpus entry's transitions as a donor for splice/crossover.
fn pick_random_corpus_entry<S>(state: &mut S) -> Option<Vec<DynamicTransition>>
where
    S: HasCorpus<TransitionSequence> + HasRand,
{
    let count = state.corpus().count();
    if count == 0 {
        return None;
    }
    let target = state.rand_mut().next() as usize % count;
    let corpus = state.corpus();
    let mut current = corpus.first();
    for _ in 0..target {
        if let Some(id) = current {
            current = corpus.next(id);
        } else {
            break;
        }
    }
    if let Some(id) = current {
        if let Ok(testcase) = corpus.get(id) {
            let tc = testcase.borrow();
            if let Some(input) = tc.input() {
                return Some(input.transitions.clone());
            }
        }
    }
    None
}

// ─── Custom Generator ────────────────────────────────────────────

/// Generates random `TransitionSequence` inputs for initial corpus seeding.
pub struct ReconGenerator {
    config: Arc<HarnessConfig>,
    seq_len: Range<usize>,
}

impl ReconGenerator {
    pub fn new(config: Arc<HarnessConfig>, seq_len: Range<usize>) -> Self {
        Self { config, seq_len }
    }
}

impl<S: HasRand> libafl::generators::Generator<TransitionSequence, S> for ReconGenerator {
    fn generate(&mut self, state: &mut S) -> Result<TransitionSequence, LibAflError> {
        let seed = state.rand_mut().next();
        let mut rng = rand::rngs::SmallRng::seed_from_u64(seed);
        let len = rng.gen_range(self.seq_len.clone());
        let transitions = (0..len)
            .map(|_| random_transition(&mut rng, &self.config))
            .collect();
        Ok(TransitionSequence::new(transitions))
    }
}

// ─── Main Entry Point ────────────────────────────────────────────

/// Backward-compatible entry point. Prefer `run_recon_fuzzer_with_config` for new code.
pub fn run_recon_fuzzer(
    config: &Arc<HarnessConfig>,
    num_sequences: usize,
    seq_len: Range<usize>,
    corpus_dir: Option<&Path>,
    num_workers: usize,
) {
    let fuzzer_config = FuzzerConfig {
        harness: config.clone(),
        num_sequences,
        seq_len,
        corpus_dir: corpus_dir
            .map(|d| d.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("./recon-corpus")),
        num_workers,
        monitor_mode: MonitorMode::Multi,
    };
    run_recon_fuzzer_with_config(&fuzzer_config);
}

/// Run the recon fuzzer using LibAFL's `Launcher` for multi-core fuzzing.
///
/// Uses `fork()` + LLMP shared memory to automatically share corpus entries
/// across all workers. Each forked child gets COW isolation so `Rc<RefCell<>>`
/// in `World` is safe without `Send`/`Sync`.
pub fn run_recon_fuzzer_with_config(fuzzer_config: &FuzzerConfig) {
    let config = &fuzzer_config.harness;
    let num_sequences = fuzzer_config.num_sequences;
    let seq_len = fuzzer_config.seq_len.clone();
    let num_workers = fuzzer_config.num_workers;

    install_signal_handler();
    set_harness_config_arc(config.clone());
    dictionary::init_dictionary(config);
    clear_optimization_scores();

    let base_dir = &fuzzer_config.corpus_dir;
    let campaign_name = base_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("recon-fuzz")
        .to_string();

    let crash_dir = base_dir.join("crashes");
    let corpus_subdir = base_dir.join("corpus");
    let stats_dir = base_dir.join("stats");
    let _ = std::fs::create_dir_all(&crash_dir);
    let _ = std::fs::create_dir_all(&corpus_subdir);
    let _ = std::fs::create_dir_all(&stats_dir);

    // Clean stale stats from previous run
    if let Ok(entries) = std::fs::read_dir(&stats_dir) {
        for entry in entries.flatten() {
            let _ = std::fs::remove_file(entry.path());
        }
    }

    let bench_start = std::time::Instant::now();
    let workers = num_workers.max(1);
    let seqs_per_worker = if num_sequences == 0 { 0 } else { num_sequences / workers };

    eprintln!(
        "[recon] Launching {} workers via fork+LLMP ({} sequences each, shared corpus)",
        workers,
        if seqs_per_worker == 0 { "unlimited".to_string() } else { seqs_per_worker.to_string() }
    );

    // Capture values for the closure (will be forked via COW)
    let config_clone = config.clone();
    let seq_len_clone = seq_len.clone();
    let corpus_dir_clone = corpus_subdir.clone();
    let crash_dir_clone = crash_dir.clone();
    let stats_dir_clone = stats_dir.clone();
    let mut run_client = |_state: Option<StdState<_, _, _, _>>,
                          mut mgr: _,
                          client_desc: libafl::events::ClientDescription|
     -> Result<(), LibAflError> {
        let worker_id = client_desc.id();

        // Re-init thread-local state in forked child
        set_harness_config_arc(config_clone.clone());
        dictionary::init_dictionary(&config_clone);

        // ── Coverage map ──
        let cov_map_size = if config_clone.coverage_edge_count > 0 {
            config_clone.coverage_edge_count
        } else {
            DEFAULT_COV_MAP_SIZE
        };
        let cov_map = alloc_coverage_map(cov_map_size);
        let cov_map_ptr = cov_map.as_mut_ptr();
        let cov_map_len = cov_map.len();
        let edges_observer = unsafe {
            HitcountsMapObserver::new(StdMapObserver::new("edges", cov_map))
                .track_indices()
        };
        let time_observer = TimeObserver::new("time");

        let mut feedback = MaxMapFeedback::new(&edges_observer);
        let mut objective = CrashFeedback::new();

        // Shared corpus directory — LLMP deduplicates across workers
        let mut state = StdState::new(
            StdRand::new(),
            CachedOnDiskCorpus::<TransitionSequence>::new(&corpus_dir_clone, 1024)
                .expect("create cached corpus"),
            OnDiskCorpus::new(&crash_dir_clone).expect("create crash corpus"),
            &mut feedback,
            &mut objective,
        )
        .expect("create fuzzer state");

        let tokens = dictionary::to_libafl_tokens();
        state.add_metadata(tokens);

        let scheduler = IndexesLenTimeMinimizerScheduler::new(
            &edges_observer,
            libafl::schedulers::QueueScheduler::new(),
        );

        let mut fuzzer = StdFuzzer::new(scheduler, feedback, objective);

        let obs_tuple = tuple_list!(edges_observer, time_observer);
        let mut executor = ReconExecutor::new(
            config_clone.clone(),
            obs_tuple,
            Some(crash_dir_clone.clone()),
        );
        executor.cov_map_ptr = cov_map_ptr;
        executor.cov_map_len = cov_map_len;

        let mutator = libafl::mutators::scheduled::HavocScheduledMutator::new(tuple_list!(
            ReconMutator::new(config_clone.clone(), seq_len_clone.clone())
        ));
        let mut stages = tuple_list!(
            libafl::stages::mutational::StdMutationalStage::transforming_with_max_iterations(
                mutator,
                std::num::NonZero::new(1).unwrap(),
            )
        );

        // Seed initial corpus
        let mut generator = ReconGenerator::new(config_clone.clone(), seq_len_clone.clone());
        state
            .generate_initial_inputs(&mut fuzzer, &mut executor, &mut generator, &mut mgr, 16)
            .expect("generate initial corpus");

        eprintln!(
            "[recon] [W{}] Starting LibAFL fuzzer (16 seeds, {} edges, {})",
            worker_id,
            cov_map_len,
            if seqs_per_worker == 0 { "unlimited".to_string() } else { format!("{} sequences", seqs_per_worker) }
        );

        // Fuzz
        let fuzz_result = if seqs_per_worker == 0 {
            fuzzer.fuzz_loop(&mut stages, &mut executor, &mut state, &mut mgr)
        } else {
            fuzzer.fuzz_loop_for(&mut stages, &mut executor, &mut state, &mut mgr, seqs_per_worker as u64)
                .map(|_| ())
        };

        // Collect & write stats
        let coverage_bits = unsafe {
            count_coverage_edges(core::slice::from_raw_parts(cov_map_ptr, cov_map_len))
        };
        let corpus_size = state.corpus().count();
        let stats = WorkerStats {
            sequences_run: seqs_per_worker,
            coverage_bits,
            corpus_size,
            action_stats: executor.action_stats.clone(),
            failed_invariants: executor.failed_invariants.clone(),
        };
        let stats_path = stats_dir_clone.join(format!("worker-{}.json", worker_id));
        if let Ok(json) = serde_json::to_string(&stats) {
            let _ = std::fs::write(&stats_path, json);
        }

        match fuzz_result {
            Ok(_) => Ok(()),
            Err(LibAflError::ShuttingDown) => Ok(()),
            Err(e) => {
                eprintln!("[recon] Worker {} error: {:?}", worker_id, e);
                Err(e)
            }
        }
    };

    let cores = Cores::from((0..workers).collect::<Vec<usize>>());
    let mon = MultiMonitor::new(move |s| {
        let elapsed_total = bench_start.elapsed();
        let mins = elapsed_total.as_secs() / 60;
        let secs = elapsed_total.as_secs() % 60;
        eprintln!("[recon] [{:02}:{:02}] {}", mins, secs, s);
    });

    let shmem_provider = StdShMemProvider::new().expect("init shared memory provider");

    let result = Launcher::builder()
        .shmem_provider(shmem_provider)
        .configuration(EventConfig::from_name("recon"))
        .monitor(mon)
        .run_client(&mut run_client)
        .cores(&cores)
        .broker_port(1337_u16)
        .build()
        .launch();

    match result {
        Ok(()) => {}
        Err(LibAflError::ShuttingDown) => {
            eprintln!("[recon] Launcher finished (all workers done).");
        }
        Err(e) => {
            eprintln!("[recon] Launcher error: {:?}", e);
        }
    }

    // Aggregate stats from worker files
    let elapsed = bench_start.elapsed();
    let (agg_coverage_bits, agg_corpus_size, agg_action_stats, agg_failed_invariants) =
        aggregate_stats_from_files(&stats_dir, config.actions.len() + config.native_actions.len());

    let rate = num_sequences as f64 / elapsed.as_secs_f64().max(0.001);

    report_optimization_results(config, config.actors.len());
    let summary = format_results_summary(config, &agg_failed_invariants);
    eprintln!("{}", summary);

    let mut report = crate::report::FuzzReport::new(&campaign_name);
    report.finalize(
        elapsed.as_secs_f64(),
        num_sequences,
        num_sequences,
        rate,
        dictionary::dictionary_len(),
        agg_coverage_bits,
        agg_corpus_size,
        workers,
        config,
        &agg_failed_invariants,
    );

    let action_names = build_action_names(config);
    report.set_action_stats(&action_names, &agg_action_stats);
    report.write_html(&base_dir.join("report.html"));
}

// ─── Crash Replay ────────────────────────────────────────────────

/// Callback to decode a 4-byte revert selector into a human-readable error name.
pub type ErrorDecoder = Box<dyn Fn(&[u8; 4]) -> Option<String>>;

/// Replay a crash artifact (JSON file containing `Vec<DynamicTransition>`)
/// against a freshly deployed world.
///
/// Returns a human-readable report on success, or an error message.
pub fn replay_crash(
    config: &Arc<HarnessConfig>,
    crash_path: &Path,
    verbose: bool,
) -> Result<String, String> {
    replay_crash_with_decoder(config, crash_path, verbose, None)
}

/// Replay a crash artifact with an optional project-specific error decoder.
pub fn replay_crash_with_decoder(
    config: &Arc<HarnessConfig>,
    crash_path: &Path,
    verbose: bool,
    error_decoder: Option<ErrorDecoder>,
) -> Result<String, String> {
    set_harness_config_arc(config.clone());
    dictionary::init_dictionary(config);

    let json = std::fs::read_to_string(crash_path)
        .map_err(|e| format!("Failed to read crash file: {}", e))?;
    let transitions: Vec<DynamicTransition> = serde_json::from_str(&json)
        .map_err(|e| format!("Failed to parse crash JSON: {}", e))?;

    let mut world = World::new(config.actors.len());
    let harness_addr = (config.deploy_fn)(&mut world);

    let mut report = String::new();
    report.push_str(&format!(
        "Replaying {} transitions from {}\n",
        transitions.len(),
        crash_path.display()
    ));
    report.push_str(&format!("{}\n", "─".repeat(60)));

    for (i, t) in transitions.iter().enumerate() {
        let mut t_mut = t.clone();
        let action_name = if t.action_index < config.actions.len() {
            &config.actions[t.action_index].name
        } else {
            let native_idx = t.action_index - config.actions.len();
            if native_idx < config.native_actions.len() {
                &config.native_actions[native_idx].name
            } else {
                "unknown"
            }
        };

        let outcome = apply_transition(
            &mut world,
            harness_addr,
            &config.actions,
            &mut t_mut,
        );

        let status = match &outcome {
            crate::runtime::TransitionOutcome::Success { .. } => "OK".to_string(),
            crate::runtime::TransitionOutcome::Reverted { selector, data } => {
                let sel_hex = format!("0x{:02x}{:02x}{:02x}{:02x}", selector[0], selector[1], selector[2], selector[3]);
                let name = error_decoder
                    .as_ref()
                    .and_then(|dec| dec(selector))
                    .unwrap_or_else(|| {
                        // Try to decode Error(string) automatically
                        if *selector == [0x08, 0xc3, 0x79, 0xa0] && data.len() >= 68 {
                            let len = u32::from_be_bytes([data[64], data[65], data[66], data[67]]) as usize;
                            if data.len() >= 68 + len {
                                if let Ok(msg) = String::from_utf8(data[68..68 + len].to_vec()) {
                                    return format!("Error(\"{}\")", msg);
                                }
                            }
                        }
                        sel_hex.clone()
                    });
                format!("REVERT({})", name)
            }
            crate::runtime::TransitionOutcome::AssumeSkipped => "SKIPPED".to_string(),
        };

        if verbose {
            report.push_str(&format!(
                "[{:3}] {} caller={} dt={}s → {}\n",
                i, action_name, t.caller, t.time_delta_secs, status
            ));
            if verbose {
                for (j, arg) in t.args.iter().enumerate() {
                    report.push_str(&format!("       arg[{}] = {:?}\n", j, arg));
                }
            }
        } else {
            report.push_str(&format!("[{:3}] {} → {}\n", i, action_name, status));
        }
    }

    report.push_str(&format!("{}\n", "─".repeat(60)));

    // Check invariants
    let mut violations = Vec::new();
    for inv in &config.invariants {
        let result = world.call_view(
            world.deployer,
            harness_addr,
            inv.selector,
            vec![],
        );
        if result.is_err() {
            violations.push(inv.name.clone());
        }
    }
    for ni in &config.native_invariants {
        if let Err(msg) = (ni.check)(&mut world) {
            violations.push(format!("{}: {}", ni.name, msg));
        }
    }

    if violations.is_empty() {
        report.push_str("All invariants PASS (crash may no longer reproduce)\n");
    } else {
        report.push_str(&format!("VIOLATIONS ({}):\n", violations.len()));
        for v in &violations {
            report.push_str(&format!("  - {}\n", v));
        }
    }

    Ok(report)
}

/// Get the action name for a given action_index.
fn build_action_name_for_index(config: &HarnessConfig, action_index: usize) -> String {
    if action_index < config.actions.len() {
        config.actions[action_index].name.clone()
    } else {
        let native_idx = action_index - config.actions.len();
        if native_idx < config.native_actions.len() {
            config.native_actions[native_idx].name.clone()
        } else {
            format!("action_{}", action_index)
        }
    }
}

/// Save crash artifacts for an assertion-mode failure (panic inside a ctx action).
/// Saves: JSON transitions (for replay), and a minimal report file.
fn save_assertion_crash(
    crash_dir: &Path,
    inv_name: &str,
    msg: &str,
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
) {
    let _ = std::fs::create_dir_all(crash_dir);

    // Hash based on transitions JSON for unique naming
    let json = serde_json::to_vec(transitions).unwrap_or_default();
    let hash = alloy_primitives::keccak256(&json);
    let hash_hex = format!("{:x}", hash);
    let short_hash = &hash_hex[..16.min(hash_hex.len())];

    // Save transitions as JSON for replay
    let json_path = crash_dir.join(format!("crash-{}.json", short_hash));
    if let Ok(json_pretty) = serde_json::to_string_pretty(transitions) {
        let _ = std::fs::write(&json_path, json_pretty);
    }

    // Save report file
    let report_path = crash_dir.join(format!("crash-{}.report.txt", short_hash));
    let action_names = build_action_names(config);
    let mut report = String::new();
    report.push_str(&format!("Assertion failure: {}\n", inv_name));
    report.push_str(&format!("Message: {}\n", msg));
    report.push_str(&format!("Sequence length: {} transitions\n\n", transitions.len()));
    for (i, t) in transitions.iter().enumerate() {
        let name = if t.action_index < action_names.len() {
            &action_names[t.action_index]
        } else {
            "unknown"
        };
        report.push_str(&format!("[{:3}] {} caller={} dt={}s\n", i, name, t.caller, t.time_delta_secs));
    }
    let _ = std::fs::write(&report_path, report);

    eprintln!("[recon] Assertion crash artifacts saved:");
    eprintln!("[recon]   {}", json_path.display());
    eprintln!("[recon]   {}", report_path.display());
}

/// Aggregate worker stats from JSON files written by forked children.
pub fn aggregate_stats_from_files(
    stats_dir: &Path,
    total_actions: usize,
) -> (usize, usize, Vec<(u64, u64)>, HashSet<String>) {
    let mut agg_coverage_bits = 0usize;
    let mut agg_corpus_size = 0usize;
    let mut agg_action_stats = vec![(0u64, 0u64); total_actions];
    let mut agg_failed_invariants = HashSet::new();

    if let Ok(entries) = std::fs::read_dir(stats_dir) {
        for entry in entries.flatten() {
            if let Ok(data) = std::fs::read_to_string(entry.path()) {
                if let Ok(ws) = serde_json::from_str::<WorkerStats>(&data) {
                    agg_coverage_bits = agg_coverage_bits.max(ws.coverage_bits);
                    agg_corpus_size += ws.corpus_size;
                    for (i, &(ok, rev)) in ws.action_stats.iter().enumerate() {
                        if i < agg_action_stats.len() {
                            agg_action_stats[i].0 += ok;
                            agg_action_stats[i].1 += rev;
                        }
                    }
                    agg_failed_invariants.extend(ws.failed_invariants);
                }
            }
        }
    }

    (agg_coverage_bits, agg_corpus_size, agg_action_stats, agg_failed_invariants)
}

/// Build a vector of action names (regular + native) matching action_index ordering.
fn build_action_names(config: &HarnessConfig) -> Vec<String> {
    let mut names: Vec<String> = config.actions.iter().map(|a| a.name.clone()).collect();
    names.extend(config.native_actions.iter().map(|a| a.name.clone()));
    names
}


// ─── Mutation Helpers ────────────────────────────────────────────

/// Mutate a sequence of transitions (structure-aware).
///
/// `donor`: optional transitions from another corpus entry, used for splice/crossover.
pub fn mutate_transitions<R: Rng>(
    rng: &mut R,
    seq: &[DynamicTransition],
    config: &HarnessConfig,
    donor: Option<&[DynamicTransition]>,
) -> Vec<DynamicTransition> {
    let mut seq = seq.to_vec();
    if seq.is_empty() {
        return vec![random_transition(rng, config)];
    }

    let op = rng.gen_range(0u32..100);
    match op {
        // Insert action (15%)
        0..=14 => {
            if seq.len() < 100 {
                let pos = rng.gen_range(0..=seq.len());
                let t = random_transition(rng, config);
                seq.insert(pos, t);
            }
        }
        // Delete action (10%)
        15..=24 => {
            if seq.len() > 1 {
                let pos = rng.gen_range(0..seq.len());
                seq.remove(pos);
            }
        }
        // Swap actions (8%)
        25..=32 => {
            if seq.len() > 1 {
                let a = rng.gen_range(0..seq.len());
                let b = rng.gen_range(0..seq.len());
                seq.swap(a, b);
            }
        }
        // Mutate arg — delta mutation (20%)
        // Matches EVM recon-fuzzer: mutate a single arg of a random transition
        33..=52 => {
            let idx = rng.gen_range(0..seq.len());
            if !seq[idx].args.is_empty() {
                let arg_idx = rng.gen_range(0..seq[idx].args.len());
                seq[idx].args[arg_idx] = mutate_value(rng, &seq[idx].args[arg_idx], &config.actors);
            }
        }
        // Change caller (8%)
        53..=60 => {
            let idx = rng.gen_range(0..seq.len());
            let caller_idx = rng.gen_range(0..config.actors.len());
            seq[idx].caller = config.actors[caller_idx];
        }
        // Mutate time delta — 6 strategies matching EVM recon-fuzzer (8%)
        61..=68 => {
            let idx = rng.gen_range(0..seq.len());
            seq[idx].time_delta_secs = mutate_time_delta(rng, seq[idx].time_delta_secs);
        }
        // Duplicate a transition (6%)
        69..=74 => {
            if seq.len() < 100 {
                let src = rng.gen_range(0..seq.len());
                let pos = rng.gen_range(0..=seq.len());
                let t = seq[src].clone();
                seq.insert(pos, t);
            }
        }
        // Splice: prefix from seq + suffix from donor (10%)
        75..=84 => {
            if let Some(donor) = donor {
                if !donor.is_empty() {
                    let min_len = seq.len().min(donor.len());
                    let split = rng.gen_range(1..=min_len);
                    let mut spliced = seq[..split].to_vec();
                    if split < donor.len() {
                        spliced.extend_from_slice(&donor[split..]);
                    }
                    seq = spliced;
                }
            } else {
                // Fallback: insert random action
                if seq.len() < 100 {
                    let pos = rng.gen_range(0..=seq.len());
                    seq.insert(pos, random_transition(rng, config));
                }
            }
        }
        // Crossover: interleave chunks from seq and donor (10%)
        85..=94 => {
            if let Some(donor) = donor {
                if !donor.is_empty() {
                    let mut result = Vec::new();
                    let chunk_size = rng.gen_range(1..=3);
                    let mut si = 0;
                    let mut di = 0;
                    let mut from_seq = true;
                    while si < seq.len() || di < donor.len() {
                        if from_seq && si < seq.len() {
                            let end = (si + chunk_size).min(seq.len());
                            result.extend_from_slice(&seq[si..end]);
                            si = end;
                        } else if di < donor.len() {
                            let end = (di + chunk_size).min(donor.len());
                            result.extend_from_slice(&donor[di..end]);
                            di = end;
                        } else {
                            break;
                        }
                        from_seq = !from_seq;
                    }
                    if result.len() > 100 {
                        result.truncate(100);
                    }
                    seq = result;
                }
            } else {
                // Fallback: delta-mutate a random arg
                let idx = rng.gen_range(0..seq.len());
                if !seq[idx].args.is_empty() {
                    let arg_idx = rng.gen_range(0..seq[idx].args.len());
                    seq[idx].args[arg_idx] = mutate_value(rng, &seq[idx].args[arg_idx], &config.actors);
                }
            }
        }
        // Per-transition mutation — matches EVM recon-fuzzer mutate_tx (3%)
        // Apply multiple small mutations to a single transition (10% chance each component)
        95..=97 => {
            let idx = rng.gen_range(0..seq.len());
            // 10% chance: mutate time delta
            if rng.gen_range(0u32..10) == 0 {
                seq[idx].time_delta_secs = mutate_time_delta(rng, seq[idx].time_delta_secs);
            }
            // 10% chance: mutate block delta
            if rng.gen_range(0u32..10) == 0 {
                seq[idx].block_delta = mutate_block_delta(rng, seq[idx].block_delta);
            }
            // 10% chance: change caller
            if rng.gen_range(0u32..10) == 0 && !config.actors.is_empty() {
                seq[idx].caller = config.actors[rng.gen_range(0..config.actors.len())];
            }
            // 10% chance: mutate msg.value
            if rng.gen_range(0u32..10) == 0 {
                seq[idx].msg_value = mutate_msg_value(rng, seq[idx].msg_value);
            }
            // 9% chance: mutate a single arg (matches Echidna oftenUsually)
            if rng.gen_range(0u32..11) == 0 && !seq[idx].args.is_empty() {
                let arg_idx = rng.gen_range(0..seq[idx].args.len());
                seq[idx].args[arg_idx] = mutate_value(rng, &seq[idx].args[arg_idx], &config.actors);
            }
        }
        // Prefix trim: keep a random prefix (2%)
        _ => {
            if seq.len() > 1 {
                let keep = rng.gen_range(1..seq.len());
                seq.truncate(keep);
            }
        }
    }

    seq
}

/// Harvest non-zero storage slot values into the dictionary.
fn harvest_storage(world: &World) {
    for (_addr, contract_storage) in world.ctx.storage.iter() {
        for (_slot, value) in &contract_storage.slots {
            if *value != U256::ZERO && *value != U256::from(1u64) {
                dictionary::add_to_dictionary("uint256", Value::uint(256, *value));
            }
        }
    }
}

/// Pick an action index using weighted selection + preconditions.
fn pick_action<R: Rng>(rng: &mut R, config: &HarnessConfig, total_actions: usize) -> usize {
    let use_weights = !config.weights.is_empty() && config.weights.len() == total_actions;

    for _ in 0..10 {
        let idx = if use_weights {
            weighted_pick(rng, &config.weights)
        } else {
            rng.gen_range(0..total_actions)
        };
        return idx;
    }

    rng.gen_range(0..total_actions)
}

/// Weighted random pick: returns index proportional to weight.
fn weighted_pick<R: Rng>(rng: &mut R, weights: &[u32]) -> usize {
    let total: u64 = weights.iter().map(|&w| w as u64).sum();
    if total == 0 {
        return rng.gen_range(0..weights.len());
    }
    let mut r = rng.gen_range(0..total);
    for (i, &w) in weights.iter().enumerate() {
        if r < w as u64 {
            return i;
        }
        r -= w as u64;
    }
    weights.len() - 1
}

/// Generate a random DynamicTransition.
pub fn random_transition<R: Rng>(rng: &mut R, config: &HarnessConfig) -> DynamicTransition {
    let total_actions = config.actions.len() + config.native_actions.len();
    let action_index = pick_action(rng, config, total_actions);
    let caller_index = rng.gen_range(0..config.actors.len());
    let caller = config.actors[caller_index];
    let time_delta_secs = random_time_delta(rng);
    let block_delta = random_block_delta(rng);

    let is_native = action_index >= config.actions.len();

    let (params, is_payable) = if is_native {
        let native_idx = action_index - config.actions.len();
        (&config.native_actions[native_idx].params, false)
    } else {
        (&config.actions[action_index].params, config.actions[action_index].is_payable)
    };

    let msg_value = if is_payable {
        let gwei = rng.gen_range(0u64..10_000_000_000u64);
        U256::from(gwei) * U256::from(1_000_000_000u64)
    } else {
        U256::ZERO
    };

    let args: Vec<Value> = params
        .iter()
        .map(|p| {
            let strat = strategy_for_type(&p.type_string);
            random_value(rng, &strat, &config.actors)
        })
        .collect();

    DynamicTransition {
        action_index,
        time_delta_secs,
        block_delta,
        caller,
        msg_value,
        args,
        resolved_args: vec![],
    }
}

/// Generate a random transition restricted to a specific set of action indices.
pub fn random_transition_from_set<R: Rng>(
    rng: &mut R,
    config: &HarnessConfig,
    action_indices: &[usize],
) -> DynamicTransition {
    let action_index = action_indices[rng.gen_range(0..action_indices.len())];
    let caller_index = rng.gen_range(0..config.actors.len());
    let caller = config.actors[caller_index];
    let time_delta_secs = random_time_delta(rng);
    let block_delta = random_block_delta(rng);

    let total_regular = config.actions.len();
    let is_native = action_index >= total_regular;

    let (params, is_payable) = if is_native {
        let native_idx = action_index - total_regular;
        (&config.native_actions[native_idx].params, false)
    } else {
        (&config.actions[action_index].params, config.actions[action_index].is_payable)
    };

    let msg_value = if is_payable {
        let gwei = rng.gen_range(0u64..10_000_000_000u64);
        U256::from(gwei) * U256::from(1_000_000_000u64)
    } else {
        U256::ZERO
    };

    let args: Vec<Value> = params
        .iter()
        .map(|p| {
            let strat = strategy_for_type(&p.type_string);
            random_value(rng, &strat, &config.actors)
        })
        .collect();

    DynamicTransition {
        action_index,
        time_delta_secs,
        block_delta,
        caller,
        msg_value,
        args,
        resolved_args: vec![],
    }
}

/// Generate a phased sequence.
pub fn generate_phased_sequence<R: Rng>(
    rng: &mut R,
    config: &HarnessConfig,
    phases: &[PhaseConfig],
) -> Vec<DynamicTransition> {
    let mut transitions = Vec::new();
    for phase in phases {
        if phase.action_indices.is_empty() {
            continue;
        }
        let len = rng.gen_range(phase.min_steps..=phase.max_steps);
        for _ in 0..len {
            transitions.push(random_transition_from_set(rng, config, &phase.action_indices));
        }
    }
    transitions
}

/// Generate a random time delta with weighted distribution.
/// Ranges match EVM recon-fuzzer: up to ~73 years (2.3B seconds) for interest accrual bugs.
fn random_time_delta<R: Rng>(rng: &mut R) -> u32 {
    let bucket = rng.gen_range(0u32..12);
    match bucket {
        0..=2 => 0,                                        // 25% zero
        3..=4 => rng.gen_range(1..3600),                   // 17% seconds..1h
        5..=6 => rng.gen_range(3600..86400),               // 17% 1h..1d
        7 => rng.gen_range(86400..604800),                 // 8%  1d..1w
        8 => rng.gen_range(604800..2_592_000),             // 8%  1w..30d
        9 => rng.gen_range(2_592_000..31_536_000),         // 8%  30d..1y
        10 => rng.gen_range(31_536_000..315_360_000),      // 8%  1y..10y
        _ => rng.gen_range(315_360_000..2_000_000_000),    // 8%  10y..~63y
    }
}

// ─── AFL++ Interesting Values (from EVM recon-fuzzer) ────────────

/// Interesting U256 values for mutation — AFL++ style + Ethereum specific.
fn interesting_u256() -> &'static [U256] {
    use std::sync::LazyLock;
    static VALS: LazyLock<Vec<U256>> = LazyLock::new(|| {
        vec![
            U256::ZERO,
            U256::from(1u64),
            U256::from(2u64),
            U256::MAX,
            U256::MAX - U256::from(1u64),
            // Powers of 2
            U256::from(1u64) << 8,
            U256::from(1u64) << 16,
            U256::from(1u64) << 32,
            U256::from(1u64) << 64,
            U256::from(1u64) << 128,
            U256::from(1u64) << 255,
            // Powers of 2 minus 1
            (U256::from(1u64) << 8) - U256::from(1u64),
            (U256::from(1u64) << 16) - U256::from(1u64),
            (U256::from(1u64) << 32) - U256::from(1u64),
            (U256::from(1u64) << 64) - U256::from(1u64),
            (U256::from(1u64) << 128) - U256::from(1u64),
            // Ethereum specific
            U256::from(1_000_000_000u64),                   // 1 gwei
            U256::from(1_000_000_000_000_000_000u128),      // 1 ether
            U256::from(1_000_000_000_000_000_000_000u128),  // 1000 ether
            // Percentages (basis points)
            U256::from(100u64),   // 1%
            U256::from(1000u64),  // 10%
            U256::from(5000u64),  // 50%
            U256::from(10000u64), // 100%
            // Time values
            U256::from(60u64),       // 1 minute
            U256::from(3600u64),     // 1 hour
            U256::from(86400u64),    // 1 day
            U256::from(604800u64),   // 1 week
            U256::from(2592000u64),  // 30 days
            U256::from(31536000u64), // 1 year
            // DeFi-specific
            U256::from(1_000_000u64),        // USDC/USDT 1.0
            U256::from(100_000_000u64),      // WBTC 1.0
        ]
    });
    &VALS
}

// ─── Delta Mutation for Value (matches EVM recon-fuzzer) ─────────

/// Mutate a U256 value with delta mutation (matches Echidna/recon-fuzzer).
/// Delta is random in [0, x], then add or subtract.
fn mutate_u256<R: Rng>(rng: &mut R, x: U256) -> U256 {
    // 20% chance: use an interesting value
    if rng.gen_range(0u32..5) == 0 {
        let vals = interesting_u256();
        return vals[rng.gen_range(0..vals.len())];
    }

    // 80% chance: delta mutation
    let delta = if x.is_zero() {
        U256::from(rng.gen::<u64>())
    } else if x == U256::MAX {
        let bytes: [u8; 32] = rng.gen();
        U256::from_be_bytes(bytes)
    } else {
        let bytes: [u8; 32] = rng.gen();
        U256::from_be_bytes(bytes) % (x + U256::from(1u64))
    };

    if rng.gen() {
        x.saturating_add(delta)
    } else {
        x.saturating_sub(delta)
    }
}

/// Mutate a Value in-place (AFL++ style: delta mutation + interesting values).
/// Matches the EVM recon-fuzzer's `mutate_abi_value` / `Mutable` trait approach.
fn mutate_value<R: Rng>(rng: &mut R, val: &Value, actors: &[Address]) -> Value {
    match val {
        Value::Uint { bits, val: v } => {
            // 10% chance of actual mutation (matches Echidna)
            if rng.gen_range(0u32..10) == 0 {
                let mutated = mutate_u256(rng, *v);
                let bits = *bits;
                if bits >= 256 {
                    Value::uint(bits, mutated)
                } else {
                    let max = (U256::from(1u64) << bits) - U256::from(1u64);
                    Value::uint(bits, mutated % (max + U256::from(1u64)))
                }
            } else {
                val.clone()
            }
        }
        Value::Int { bits, val: v } => {
            if rng.gen_range(0u32..10) == 0 {
                let abs_x = v.unsigned_abs();
                let delta = if abs_x.is_zero() {
                    U256::ZERO
                } else {
                    let bytes: [u8; 32] = rng.gen();
                    U256::from_be_bytes(bytes) % (abs_x + U256::from(1u64))
                };
                let delta_i = alloy_primitives::I256::from_raw(delta);
                let mutated = if rng.gen() {
                    v.saturating_add(delta_i)
                } else {
                    v.saturating_sub(delta_i)
                };
                Value::int(*bits, mutated)
            } else {
                val.clone()
            }
        }
        Value::Bool(_) => Value::Bool(rng.gen()),
        Value::Address(_) => {
            if !actors.is_empty() {
                Value::Address(actors[rng.gen_range(0..actors.len())])
            } else {
                val.clone()
            }
        }
        Value::Tuple(elements) => {
            // Mutate exactly one element (matches Echidna mutateAbiCall)
            if elements.is_empty() {
                return val.clone();
            }
            let mut new = elements.clone();
            let idx = rng.gen_range(0..new.len());
            new[idx] = mutate_value(rng, &new[idx], actors);
            Value::Tuple(new)
        }
        Value::Struct(fields) => {
            if fields.is_empty() {
                return val.clone();
            }
            let mut new = fields.clone();
            let idx = rng.gen_range(0..new.len());
            let key = *new.get_index(idx).unwrap().0;
            let old = new.get(key).unwrap().clone();
            new.insert(key, mutate_value(rng, &old, actors));
            Value::Struct(new)
        }
        Value::Array(elements) => {
            if elements.is_empty() {
                return val.clone();
            }
            let mut new = elements.clone();
            let idx = rng.gen_range(0..new.len());
            new[idx] = mutate_value(rng, &new[idx], actors);
            Value::Array(new)
        }
        Value::Bytes(b) => {
            if rng.gen_range(0u32..10) == 0 {
                Value::Bytes(mutate_bytes(rng, b, None))
            } else {
                val.clone()
            }
        }
        Value::String(s) => {
            if rng.gen_range(0u32..10) == 0 {
                let bytes = s.as_bytes().to_vec();
                let mutated = mutate_bytes(rng, &bytes, None);
                Value::String(String::from_utf8_lossy(&mutated).into_owned())
            } else {
                val.clone()
            }
        }
        Value::FixedBytes { size, val: v } => {
            if rng.gen_range(0u32..10) == 0 {
                let mutated = mutate_bytes(rng, &v[..*size as usize], Some(*size as usize));
                let mut new_val = [0u8; 32];
                let len = mutated.len().min(32);
                new_val[..len].copy_from_slice(&mutated[..len]);
                Value::FixedBytes { size: *size, val: new_val }
            } else {
                val.clone()
            }
        }
        // For other types (Enum, etc.), keep as-is
        _ => val.clone(),
    }
}

/// Mutate a byte sequence (matches EVM recon-fuzzer's `mutate_ll` logic).
/// 1/31 no-op, 10/31 expand (duplicate random element), 10/31 delete, 10/31 swap.
/// If `target_len` is set (for FixedBytes), pad/truncate to that size with random bytes.
fn mutate_bytes<R: Rng>(rng: &mut R, data: &[u8], target_len: Option<usize>) -> Vec<u8> {
    let mut result = data.to_vec();
    if result.is_empty() {
        // Start with a random byte
        result.push(rng.gen());
    } else {
        let op = rng.gen_range(0u32..31);
        match op {
            0 => {} // no-op (1/31)
            1..=10 => {
                // Expand: duplicate a random element at a random position
                if result.len() < 1024 {
                    let src = rng.gen_range(0..result.len());
                    let byte = result[src];
                    let pos = rng.gen_range(0..=result.len());
                    result.insert(pos, byte);
                }
            }
            11..=20 => {
                // Delete: remove a random element
                if result.len() > 1 {
                    let pos = rng.gen_range(0..result.len());
                    result.remove(pos);
                }
            }
            _ => {
                // Swap: swap two random bytes
                if result.len() > 1 {
                    let a = rng.gen_range(0..result.len());
                    let b = rng.gen_range(0..result.len());
                    result.swap(a, b);
                }
                // Also flip a random bit
                let pos = rng.gen_range(0..result.len());
                let bit = rng.gen_range(0u8..8);
                result[pos] ^= 1 << bit;
            }
        }
    }

    // For FixedBytes: pad/truncate to target length
    if let Some(target) = target_len {
        result.resize(target, rng.gen());
    }

    result
}

/// Mutate a time delta using 6 strategies (matches EVM recon-fuzzer mutate_delay_component).
fn mutate_time_delta<R: Rng>(rng: &mut R, current: u32) -> u32 {
    let strategy = rng.gen_range(0u32..6);
    match strategy {
        0 => 0,                                                        // zero
        1 => current.saturating_add(rng.gen_range(1..86400)),          // +small (up to 1 day)
        2 => current.saturating_sub(rng.gen_range(1..86400).min(current)), // -small
        3 => rng.gen_range(0..86400),                                  // random day range
        4 => current.saturating_mul(2).min(2_000_000_000),            // double
        _ => random_time_delta(rng),                                   // completely new
    }
}

/// Mutate a block delta using 6 strategies (block-appropriate ranges).
fn mutate_block_delta<R: Rng>(rng: &mut R, current: u32) -> u32 {
    let strategy = rng.gen_range(0u32..6);
    match strategy {
        0 => 0,                                                        // zero
        1 => current.saturating_add(rng.gen_range(1..1000)),           // +small blocks
        2 => current.saturating_sub(rng.gen_range(1..1000).min(current)), // -small blocks
        3 => rng.gen_range(0..1000),                                   // random block range
        4 => current.saturating_mul(2).min(100_000),                   // double
        _ => random_block_delta(rng),                                  // completely new
    }
}

/// Generate a random block delta with weighted distribution.
fn random_block_delta<R: Rng>(rng: &mut R) -> u32 {
    let bucket = rng.gen_range(0u32..10);
    match bucket {
        0..=2 => 0,                               // 30% zero
        3..=4 => rng.gen_range(1..300),            // 20% 1..~1h of blocks
        5..=6 => rng.gen_range(300..7200),         // 20% ~1h..~1d
        7 => rng.gen_range(7200..50400),           // 10% ~1d..~1w
        8 => rng.gen_range(50400..216000),         // 10% ~1w..~30d
        _ => rng.gen_range(216000..2_600_000),     // 10% ~30d..~1y
    }
}

/// Mutate msg.value with 8 strategies (matches EVM recon-fuzzer).
fn mutate_msg_value<R: Rng>(rng: &mut R, value: U256) -> U256 {
    let strategy = rng.gen_range(0u32..8);
    let one_eth = U256::from(1_000_000_000_000_000_000u128);
    match strategy {
        0 => U256::ZERO,                                                    // zero
        1 => U256::from(1u64),                                              // 1 wei
        2 => one_eth,                                                       // 1 ETH
        3 => value.saturating_add(U256::from(rng.gen_range(1u64..1000))),   // +small
        4 => value.saturating_sub(U256::from(rng.gen_range(1u64..1000))),   // -small
        5 => {                                                              // ±ETH amounts
            let eth = U256::from(rng.gen_range(1u64..10)) * one_eth;
            if rng.gen() { value.saturating_add(eth) } else { value.saturating_sub(eth) }
        }
        6 => {                                                              // random
            let bytes: [u8; 32] = rng.gen();
            U256::from_be_bytes(bytes)
        }
        _ => value / U256::from(2u64),                                      // halve
    }
}

/// Map a ValueStrategy to its dictionary type key.
fn strat_to_type_key(strat: &ValueStrategy) -> String {
    match strat {
        ValueStrategy::Uint { bits } => format!("uint{}", bits),
        ValueStrategy::Int { bits } => format!("int{}", bits),
        ValueStrategy::Address => "address".into(),
        ValueStrategy::Bool => "bool".into(),
        ValueStrategy::Bytes => "bytes".into(),
        ValueStrategy::FixedBytes { size } => format!("bytes{}", size),
        ValueStrategy::StringVal => "string".into(),
        ValueStrategy::Enum { .. } => "uint8".into(),
        ValueStrategy::Struct { fields } => {
            let field_types: Vec<String> = fields.iter().map(|(_, s)| strat_to_type_key(s)).collect();
            format!("struct({})", field_types.join(","))
        }
        ValueStrategy::Tuple { elements } => {
            let elem_types: Vec<String> = elements.iter().map(|s| strat_to_type_key(s)).collect();
            format!("tuple({})", elem_types.join(","))
        }
        ValueStrategy::Array { element, .. } => format!("array({})", strat_to_type_key(element)),
        ValueStrategy::FixedArray { element, size, .. } => format!("array{}({})", size, strat_to_type_key(element)),
    }
}

/// Generate a random value for a given strategy.
pub fn random_value<R: Rng>(rng: &mut R, strat: &ValueStrategy, actors: &[Address]) -> Value {
    // 91% chance to use dictionary value (matches EVM recon-fuzzer's oftenUsually pattern)
    let type_key = strat_to_type_key(strat);
    if !type_key.is_empty() && rng.gen_range(0u32..100) < 91 {
        if let Some(val) = crate::dictionary::pick_from_dictionary(rng, &type_key) {
            return val;
        }
    }

    match strat {
        ValueStrategy::Bool => Value::Bool(rng.gen()),
        ValueStrategy::Uint { bits } => {
            let bits = *bits;
            let edge = rng.gen_range(0u32..10);
            match edge {
                0 => Value::uint(bits, U256::ZERO),
                1 => Value::uint(bits, U256::from(1u64)),
                2 => {
                    let max = if bits >= 256 {
                        U256::MAX
                    } else {
                        (U256::from(1u64) << bits) - U256::from(1u64)
                    };
                    Value::uint(bits, max)
                }
                _ => {
                    if bits <= 64 {
                        let max: u64 = if bits == 64 {
                            u64::MAX
                        } else {
                            (1u64 << bits) - 1
                        };
                        Value::uint(bits, U256::from(rng.gen_range(0..=max)))
                    } else {
                        if rng.gen_range(0u32..5) == 0 {
                            let bytes: [u8; 32] = rng.gen();
                            Value::uint(bits, U256::from_be_bytes(bytes))
                        } else {
                            Value::uint(bits, U256::from(rng.gen::<u64>()))
                        }
                    }
                }
            }
        }
        ValueStrategy::Int { bits } => {
            let bits = *bits;
            let edge = rng.gen_range(0u32..10);
            match edge {
                0 => Value::int(bits, alloy_primitives::I256::ZERO),
                1 => Value::int(bits, alloy_primitives::I256::try_from(1i64).unwrap()),
                2 => Value::int(bits, alloy_primitives::I256::try_from(-1i64).unwrap()),
                _ => {
                    if bits <= 64 {
                        let max: i64 = if bits == 64 {
                            i64::MAX
                        } else {
                            (1i64 << (bits - 1)) - 1
                        };
                        let min: i64 = if bits == 64 {
                            i64::MIN
                        } else {
                            -(1i64 << (bits - 1))
                        };
                        let v = rng.gen_range(min..=max);
                        Value::int(bits, alloy_primitives::I256::try_from(v).unwrap())
                    } else {
                        let bytes: [u8; 32] = rng.gen();
                        Value::int(
                            bits,
                            alloy_primitives::I256::from_raw(U256::from_be_bytes(bytes)),
                        )
                    }
                }
            }
        }
        ValueStrategy::Address => {
            if actors.is_empty() {
                Value::Address(Address::ZERO)
            } else {
                let idx = rng.gen_range(0..actors.len());
                Value::Address(actors[idx])
            }
        }
        ValueStrategy::FixedBytes { size } => {
            let mut val = [0u8; 32];
            for i in 0..*size as usize {
                val[i] = rng.gen();
            }
            Value::FixedBytes { size: *size, val }
        }
        ValueStrategy::Bytes => Value::Bytes(vec![]),
        ValueStrategy::StringVal => Value::String(String::new()),
        ValueStrategy::Enum { variant_count } => {
            let v = rng.gen_range(0..*variant_count);
            Value::Enum(v)
        }
        ValueStrategy::Array { .. } | ValueStrategy::FixedArray { .. } => Value::Array(vec![]),
        ValueStrategy::Struct { fields } => {
            let mut map = indexmap::IndexMap::new();
            for (name, fs) in fields {
                let key: &'static str = Box::leak(name.clone().into_boxed_str());
                map.insert(key, random_value(rng, fs, actors));
            }
            Value::Struct(map)
        }
        ValueStrategy::Tuple { elements } => {
            Value::Tuple(elements.iter().map(|e| random_value(rng, e, actors)).collect())
        }
    }
}

/// Generate a random sequence and return it (for explore mode).
pub fn generate_random_sequence<R: Rng>(
    rng: &mut R,
    config: &HarnessConfig,
    len: usize,
) -> Vec<DynamicTransition> {
    (0..len).map(|_| random_transition(rng, config)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{ActionDescriptor, ParamDescriptor, build_actors};

    fn test_config() -> HarnessConfig {
        let actors = build_actors(3);
        HarnessConfig {
            actions: vec![
                ActionDescriptor {
                    name: "deposit".into(),
                    selector: [0x01, 0x02, 0x03, 0x04],
                    params: vec![ParamDescriptor {
                        name: "amount".into(),
                        type_string: "uint256".into(),
                    }],
                    is_payable: true,
                },
                ActionDescriptor {
                    name: "withdraw".into(),
                    selector: [0x05, 0x06, 0x07, 0x08],
                    params: vec![],
                    is_payable: false,
                },
            ],
            invariants: vec![],
            optimizations: vec![],
            actors,
            deploy_fn: Box::new(|_| Address::ZERO),
            before_hook: None,
            after_hook: None,
            phases: None,
            allowed_reverts: vec![],
            must_succeed_predicates: vec![],
            native_invariants: vec![],
            native_before_hook: None,
            native_after_hook: None,
            native_actions: vec![],
            dispatch_target: None,
            weights: vec![],
            preconditions: vec![],
            seed_constants: vec![],
            state_reset_fn: None,
            coverage_edge_count: 0, ctx_actions: vec![],
        }
    }

    #[test]
    fn test_random_transition() {
        use rand::SeedableRng;
        let mut rng = rand::rngs::SmallRng::seed_from_u64(42);
        let config = test_config();

        for _ in 0..100 {
            let t = random_transition(&mut rng, &config);
            assert!(t.action_index < config.actions.len());
            assert!(config.actors.contains(&t.caller));
            if t.action_index == 1 {
                assert_eq!(t.msg_value, U256::ZERO);
            }
        }
    }

    #[test]
    fn test_mutate_transitions() {
        use rand::SeedableRng;
        let mut rng = rand::rngs::SmallRng::seed_from_u64(42);
        let config = test_config();

        let seq = generate_random_sequence(&mut rng, &config, 5);
        let mutated = mutate_transitions(&mut rng, &seq, &config, None);
        assert!(!mutated.is_empty());
    }

    #[test]
    fn test_transition_sequence_serde() {
        use rand::SeedableRng;
        let mut rng = rand::rngs::SmallRng::seed_from_u64(42);
        let config = test_config();

        let seq = generate_random_sequence(&mut rng, &config, 3);
        let input = TransitionSequence::new(seq);

        let json = serde_json::to_string(&input).unwrap();
        let decoded: TransitionSequence = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.transitions.len(), input.transitions.len());
    }

}
