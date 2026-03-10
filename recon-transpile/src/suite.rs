//! Suite<S>: generic, narrative fuzzing API.
//!
//! User state `S` is a first-class generic — no `Arc<Mutex<>>` boilerplate.
//! Actions are defined by Solidity signature strings (auto arg gen, auto selector).
//! Per-action target, clamping, hooks, weight, preconditions.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use alloy_primitives::{Address, U256};
use sol_sym_engine::value::Value;

use crate::fuzzer::FuzzRng;
use crate::runtime::{
    ActionDescriptor, ActionSpec, DynamicTransition, HarnessConfig, InvariantDescriptor,
    NativeAction, NativeInvariant, OptimizationDescriptor, ParamDescriptor, PhaseConfig,
    build_actors,
};

// ─── Thread-local state for Suite<S> ──────────────────────────
// Each worker thread gets its own state instance — zero contention.
thread_local! {
    static SUITE_STATE: RefCell<Option<Box<dyn std::any::Any>>> = const { RefCell::new(None) };
}

fn set_suite_state<S: 'static>(s: S) {
    SUITE_STATE.with(|ws| {
        *ws.borrow_mut() = Some(Box::new(s));
    });
}

fn with_state<S: 'static, R>(f: impl FnOnce(&S) -> R) -> R {
    SUITE_STATE.with(|ws| {
        let guard = ws.borrow();
        let s = guard.as_ref().expect("suite state not initialized")
            .downcast_ref::<S>().expect("suite state type mismatch");
        f(s)
    })
}

fn with_state_mut<S: 'static, R>(f: impl FnOnce(&mut S) -> R) -> R {
    SUITE_STATE.with(|ws| {
        let mut guard = ws.borrow_mut();
        let s = guard.as_mut().expect("suite state not initialized")
            .downcast_mut::<S>().expect("suite state type mismatch");
        f(s)
    })
}
use crate::strategies::ClampRange;
use crate::world::World;

// ─── Revert matching ────────────────────────────────────────────

/// Matcher for allowed reverts.
#[derive(Clone, Debug)]
pub enum RevertMatcher {
    /// Match by 4-byte selector only (e.g. custom errors).
    Selector([u8; 4]),
    /// Match `Error(string)` reverts.
    /// `None` = match any Error(string), `Some(msg)` = match only if decoded string equals msg.
    ErrorString(Option<String>),
}

impl From<[u8; 4]> for RevertMatcher {
    fn from(sel: [u8; 4]) -> Self {
        RevertMatcher::Selector(sel)
    }
}

impl From<&[u8; 4]> for RevertMatcher {
    fn from(sel: &[u8; 4]) -> Self {
        RevertMatcher::Selector(*sel)
    }
}

impl RevertMatcher {
    /// The `Error(string)` selector: `0x08c379a0`.
    pub const ERROR_STRING_SEL: [u8; 4] = [0x08, 0xc3, 0x79, 0xa0];

    /// Check if this matcher matches the given revert data.
    pub fn matches(&self, revert_data: &[u8]) -> bool {
        match self {
            RevertMatcher::Selector(sel) => {
                revert_data.len() >= 4 && revert_data[..4] == sel[..]
            }
            RevertMatcher::ErrorString(expected_msg) => {
                if revert_data.len() < 4 || revert_data[..4] != Self::ERROR_STRING_SEL {
                    return false;
                }
                match expected_msg {
                    None => true, // match any Error(string)
                    Some(msg) => {
                        // Decode the string from ABI-encoded Error(string) data
                        if let Some(decoded) = Self::decode_error_string(&revert_data[4..]) {
                            decoded == *msg
                        } else {
                            false
                        }
                    }
                }
            }
        }
    }

    /// Decode ABI-encoded string from Error(string) data (after selector).
    fn decode_error_string(data: &[u8]) -> Option<String> {
        // ABI: offset (32 bytes) + length (32 bytes) + string data
        if data.len() < 64 {
            return None;
        }
        let len = u32::from_be_bytes([data[60], data[61], data[62], data[63]]) as usize;
        if data.len() < 64 + len {
            return None;
        }
        String::from_utf8(data[64..64 + len].to_vec()).ok()
    }
}

// ─── Entry types ────────────────────────────────────────────────

/// Per-action configuration (internal).
struct ActionEntry<S> {
    spec: ActionSpec,
    target_fn: Option<Box<dyn Fn(&S) -> Address + Send + Sync>>,
    clamps: Vec<(usize, ClampRange)>,
    before: Option<Box<dyn Fn(&mut World, &mut S, &mut DynamicTransition) + Send + Sync>>,
    after: Option<Box<dyn Fn(&mut World, &mut S, &[Value]) + Send + Sync>>,
    weight: u32,
    precondition: Option<Box<dyn Fn(&S) -> bool + Send + Sync>>,
    allowed_reverts: Vec<RevertMatcher>,
    must_succeed: Option<Box<dyn Fn(&S, &[Value]) -> bool + Send + Sync>>,
}

/// A native Rust action (no contract call).
struct NativeEntry<S> {
    name: String,
    execute: Box<dyn Fn(&mut World, &mut S, &mut FuzzRng<'_>) + Send + Sync>,
    weight: u32,
    precondition: Option<Box<dyn Fn(&S) -> bool + Send + Sync>>,
}

/// A ctx-based action — standalone function handling its full lifecycle.
struct CtxActionEntry<S> {
    name: String,
    spec: Option<ActionSpec>,
    execute: Box<dyn Fn(&mut crate::ctx::Ctx<'_, S>) + Send + Sync>,
    weight: u32,
    target_fn: Option<Box<dyn Fn(&S) -> Address + Send + Sync>>,
}

/// An invariant — either a selector-based or native Rust check.
enum InvariantEntry<S> {
    Selector {
        name: String,
        selector: [u8; 4],
    },
    Native {
        name: String,
        check: Box<dyn Fn(&mut World, &S) -> Result<(), String> + Send + Sync>,
    },
}

/// Multi-phase campaign configuration.
#[derive(Debug, Clone)]
pub struct Phase {
    pub name: String,
    pub action_names: Vec<String>,
    pub min_steps: usize,
    pub max_steps: usize,
}

// ─── Suite<S> ───────────────────────────────────────────────────

/// Generic, narrative fuzzing suite.
///
/// `S` is user-defined state that persists across a single fuzz sequence.
/// The setup function returns `(Address, S)` — the harness contract address
/// and the initial state.
///
/// ```ignore
/// Suite::new(|w| {
///     let addr = deploy(w);
///     (addr, MyState { ... })
/// })
/// .action("supply(uint256,uint256,address)")
///     .target(|s| s.spoke)
///     .clamp(0, 0u64..=5u64)
/// .action("borrow(uint256,uint256,address)")
///     .target(|s| s.spoke)
/// .native("setPrice", |w, s, rng| { ... })
/// .check("solvency", |w, s| { Ok(()) })
/// .num_cases(1000)
/// .run();
/// ```
pub struct Suite<S> {
    setup_fn: Box<dyn Fn(&mut World) -> (Address, S) + Send + Sync>,
    /// Optional lightweight init function: given a world where contracts are already
    /// deployed, re-create just the state S. Used for snapshot/restore optimization
    /// to avoid re-deploying contracts each sequence.
    init_state_fn: Option<Box<dyn Fn(&World) -> S + Send + Sync>>,
    actions: Vec<ActionEntry<S>>,
    native_actions: Vec<NativeEntry<S>>,
    ctx_actions: Vec<CtxActionEntry<S>>,
    invariants: Vec<InvariantEntry<S>>,
    optimizations: Vec<OptimizationDescriptor>,
    global_before: Option<Box<dyn Fn(&mut World, &mut S, &DynamicTransition) + Send + Sync>>,
    global_after: Option<Box<dyn Fn(&mut World, &mut S, &DynamicTransition) + Send + Sync>>,
    actors: usize,
    cases: usize,
    seq_len: Range<usize>,
    phases: Option<Vec<Phase>>,
    dispatch_target: Option<Box<dyn Fn(&S) -> Address + Send + Sync>>,
    seed_constants: Vec<(String, Value)>,
    workers: usize,
    /// Total codegen-instrumented coverage edges. Set via `.coverage_edges(N)`.
    coverage_edge_count: usize,
}

impl<S: Send + Sync + 'static> Suite<S> {
    /// Create a new Suite with a setup function that returns `(harness_addr, state)`.
    pub fn new<F>(setup: F) -> Self
    where
        F: Fn(&mut World) -> (Address, S) + Send + Sync + 'static,
    {
        Suite {
            setup_fn: Box::new(setup),
            init_state_fn: None,
            actions: Vec::new(),
            native_actions: Vec::new(),
            ctx_actions: Vec::new(),
            invariants: Vec::new(),
            optimizations: Vec::new(),
            global_before: None,
            global_after: None,
            actors: 3,
            cases: 256,
            seq_len: 1..200,
            phases: None,
            dispatch_target: None,
            seed_constants: Vec::new(),
            workers: 4,
            coverage_edge_count: 0,
        }
    }

    /// Set the number of parallel fuzzing workers (default: 4).
    /// Uses LibAFL Launcher with fork+LLMP for shared corpus across workers.
    pub fn workers(mut self, n: usize) -> Self {
        self.workers = n.max(1);
        self
    }

    /// Set the exact number of codegen-instrumented coverage edges.
    /// Use `<crate>::__COVERAGE_EDGE_COUNT` from the transpiled crate.
    /// When set, the fuzzer allocates a coverage map of exactly this size
    /// instead of the default 65536 bytes.
    pub fn coverage_edges(mut self, count: usize) -> Self {
        self.coverage_edge_count = count;
        self
    }

    /// Add a domain-specific constant for dictionary seeding.
    pub fn seed_constant(mut self, type_key: &str, value: Value) -> Self {
        self.seed_constants.push((type_key.to_string(), value));
        self
    }

    /// Start defining an action from a Solidity signature. Returns `ActionBuilder`.
    pub fn action(self, sig: &str) -> ActionBuilder<S> {
        let spec = ActionSpec::from_signature(sig);
        ActionBuilder {
            suite: self,
            entry: ActionEntry {
                spec,
                target_fn: None,
                clamps: Vec::new(),
                before: None,
                after: None,
                weight: 1,
                precondition: None,
                allowed_reverts: Vec::new(),
                must_succeed: None,
            },
        }
    }

    /// Add a ctx-based action. If `name` contains `(`, it's treated as a sig-based action
    /// (fuzzer generates args from the signature). Otherwise, it's a non-sig action
    /// (fuzzer provides a single entropy value used to seed the RNG).
    ///
    /// The function body handles the full lifecycle: arg clamping, dispatch, post-checks.
    pub fn add<F>(mut self, name: &str, f: F) -> Self
    where
        F: Fn(&mut crate::ctx::Ctx<'_, S>) + Send + Sync + 'static,
    {
        let spec = if name.contains('(') { Some(ActionSpec::from_signature(name)) } else { None };
        self.ctx_actions.push(CtxActionEntry {
            name: name.to_string(),
            spec,
            execute: Box::new(f),
            weight: 1,
            target_fn: None,
        });
        self
    }

    /// Compose the suite by applying a registration function.
    /// Enables multi-file module composition:
    /// ```ignore
    /// suite.with(targets::spoke::register)
    ///      .with(targets::hub::register)
    /// ```
    pub fn with<F>(self, f: F) -> Self
    where
        F: FnOnce(Self) -> Self,
    {
        f(self)
    }

    /// Add a native Rust action (no contract call, gets `&mut World, &mut S, &mut FuzzRng`).
    pub fn native<F>(mut self, name: &str, f: F) -> Self
    where
        F: Fn(&mut World, &mut S, &mut FuzzRng<'_>) + Send + Sync + 'static,
    {
        self.native_actions.push(NativeEntry {
            name: name.to_string(),
            execute: Box::new(f),
            weight: 1,
            precondition: None,
        });
        self
    }

    /// Add a selector-based invariant.
    pub fn invariant(mut self, name: &str, selector: [u8; 4]) -> Self {
        self.invariants.push(InvariantEntry::Selector {
            name: name.to_string(),
            selector,
        });
        self
    }

    /// Add a native Rust invariant check. Return `Err(message)` on violation.
    pub fn check<F>(mut self, name: &str, f: F) -> Self
    where
        F: Fn(&mut World, &S) -> Result<(), String> + Send + Sync + 'static,
    {
        self.invariants.push(InvariantEntry::Native {
            name: name.to_string(),
            check: Box::new(f),
        });
        self
    }

    /// Add an optimization target.
    pub fn optimization(mut self, name: &str, selector: [u8; 4]) -> Self {
        self.optimizations.push(OptimizationDescriptor {
            name: name.to_string(),
            selector,
        });
        self
    }

    /// Set number of actor addresses.
    /// Set a lightweight state initializer for snapshot/restore optimization.
    /// Instead of re-deploying all contracts each sequence, the fuzzer deploys once,
    /// snapshots, and calls this function to re-create just the state S after reverting.
    pub fn init_state<F>(mut self, f: F) -> Self
    where
        F: Fn(&World) -> S + Send + Sync + 'static,
    {
        self.init_state_fn = Some(Box::new(f));
        self
    }

    pub fn num_actors(mut self, n: usize) -> Self {
        self.actors = n;
        self
    }

    /// Set number of random sequences to run.
    pub fn num_cases(mut self, n: usize) -> Self {
        self.cases = n;
        self
    }

    /// Set sequence length range.
    pub fn sequence_length(mut self, range: Range<usize>) -> Self {
        self.seq_len = range;
        self
    }

    /// Set a global before-each-action hook.
    pub fn before_each<F>(mut self, f: F) -> Self
    where
        F: Fn(&mut World, &mut S, &DynamicTransition) + Send + Sync + 'static,
    {
        self.global_before = Some(Box::new(f));
        self
    }

    /// Set a global after-each-action hook.
    pub fn after_each<F>(mut self, f: F) -> Self
    where
        F: Fn(&mut World, &mut S, &DynamicTransition) + Send + Sync + 'static,
    {
        self.global_after = Some(Box::new(f));
        self
    }

    /// Set multi-phase campaign configuration.
    pub fn with_phases(mut self, phases: Vec<Phase>) -> Self {
        self.phases = Some(phases);
        self
    }

    /// Set a global dispatch target resolver (used when per-action target is not set).
    pub fn dispatch_target<F>(mut self, f: F) -> Self
    where
        F: Fn(&S) -> Address + Send + Sync + 'static,
    {
        self.dispatch_target = Some(Box::new(f));
        self
    }

    /// Run the fuzzing suite. Consumes self.
    pub fn run(self) {
        let corpus_dir = std::env::var("RECON_CORPUS_DIR")
            .ok()
            .map(std::path::PathBuf::from);

        let cases = std::env::var("RECON_BENCH_CASES")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(self.cases);
        let seq_len_max = std::env::var("RECON_BENCH_SEQ_LEN_MAX")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(self.seq_len.end);
        let seq_len = self.seq_len.start..seq_len_max;

        let num_workers = std::env::var("RECON_WORKERS")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(self.workers);

        let (config, _num_actors) = self.into_harness_config();
        let config = Arc::new(config);

        crate::fuzzer::run_recon_fuzzer(
            &config, cases, seq_len, corpus_dir.as_deref(), num_workers,
        );
    }

    /// Explore state space without invariant checking.
    pub fn explore(
        &self,
        num_sequences: usize,
        seq_len: usize,
    ) -> Vec<Vec<HashMap<String, serde_json::Value>>> {
        let action_descriptors: Vec<ActionDescriptor> = self
            .actions
            .iter()
            .map(|a| a.spec.to_descriptor())
            .collect();

        let actors = build_actors(self.actors);

        let tmp_config = HarnessConfig {
            actions: action_descriptors.clone(),
            invariants: vec![],
            optimizations: vec![],
            actors: actors.clone(),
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
            preconditions: vec![], seed_constants: vec![], state_reset_fn: None,
            coverage_edge_count: 0,
            ctx_actions: vec![],
        };

        use rand::SeedableRng;
        let mut rng = rand::rngs::SmallRng::from_entropy();
        let mut all_snapshots = Vec::with_capacity(num_sequences);

        for _ in 0..num_sequences {
            let mut world = World::new(self.actors);
            let (harness_addr, _state) = (self.setup_fn)(&mut world);
            let mut seq_snapshots = Vec::with_capacity(seq_len);

            for _ in 0..seq_len {
                let transition = crate::fuzzer::random_transition(&mut rng, &tmp_config);
                apply_transition_simple(&mut world, harness_addr, &action_descriptors, &transition);

                let snapshot = snapshot_all_handlers(&world);
                if !snapshot.is_empty() {
                    seq_snapshots.push(snapshot);
                }
            }

            all_snapshots.push(seq_snapshots);
        }

        all_snapshots
    }

    /// Convert Suite<S> into a shareable config + number of actors.
    ///
    /// Use this when you need to build the config ahead of time
    /// (e.g., for a standalone binary with CLI args).
    pub fn into_config(self) -> (Arc<HarnessConfig>, usize) {
        let (config, n) = self.into_harness_config();
        (Arc::new(config), n)
    }

    /// Convert Suite<S> into HarnessConfig using thread-local state.
    /// Each worker thread gets its own state instance — zero contention.
    fn into_harness_config(self) -> (HarnessConfig, usize) {
        let num_actors = self.actors;

        // Build action descriptors (mutable — ctx sig-based actions append here)
        let mut action_descriptors: Vec<ActionDescriptor> = self
            .actions
            .iter()
            .map(|a| a.spec.to_descriptor())
            .collect();

        // Per-action allowed_reverts (mutable — ctx actions append empty vecs)
        let mut allowed_reverts: Vec<Vec<RevertMatcher>> = self
            .actions
            .iter()
            .map(|a| a.allowed_reverts.clone())
            .collect();

        // Phases
        let phase_configs = self.phases.as_ref().map(|phases| {
            phases
                .iter()
                .map(|p| {
                    let action_indices: Vec<usize> = p
                        .action_names
                        .iter()
                        .filter_map(|name| {
                            action_descriptors
                                .iter()
                                .position(|a| a.name == *name)
                        })
                        .collect();
                    PhaseConfig {
                        name: p.name.clone(),
                        action_indices,
                        min_steps: p.min_steps,
                        max_steps: p.max_steps,
                    }
                })
                .collect()
        });

        // ── Setup function ──
        // State is stored in thread-local SUITE_STATE — each worker thread
        // gets its own instance, eliminating all mutex contention.
        let setup_fn = self.setup_fn;
        let deploy_fn: Box<dyn Fn(&mut World) -> Address + Send + Sync> =
            Box::new(move |world: &mut World| {
                let (addr, s) = setup_fn(world);
                set_suite_state(s);
                addr
            });

        // ── State reset function (for snapshot/restore optimization) ──
        let state_reset_fn: Option<Box<dyn Fn(&World) + Send + Sync>> =
            if let Some(init_fn) = self.init_state_fn {
                Some(Box::new(move |world: &World| {
                    let s = init_fn(world);
                    set_suite_state(s);
                }))
            } else {
                None
            };

        // ── Selector-based invariants ──
        let mut selector_invariants = Vec::new();
        let mut native_invariants = Vec::new();

        for inv in self.invariants {
            match inv {
                InvariantEntry::Selector { name, selector } => {
                    selector_invariants.push(InvariantDescriptor { name, selector });
                }
                InvariantEntry::Native { name, check } => {
                    native_invariants.push(NativeInvariant {
                        name,
                        check: Box::new(move |world: &mut World| {
                            with_state(|s: &S| check(world, s))
                        }),
                    });
                }
            }
        }

        // ── Per-action clamps + per-action target + before/after hooks ──
        let action_entries = self.actions;
        let native_entries = self.native_actions;
        let global_before = self.global_before;
        let global_after = self.global_after;
        let dispatch_target_fn = self.dispatch_target;

        // Build clamps map
        let action_clamps: Arc<Vec<Vec<(usize, ClampRange)>>> = Arc::new(
            action_entries
                .iter()
                .map(|a| a.clamps.clone())
                .collect(),
        );

        // Build per-action before/after + target tables
        struct ActionHooks<S> {
            before: Option<Box<dyn Fn(&mut World, &mut S, &mut DynamicTransition) + Send + Sync>>,
            after: Option<Box<dyn Fn(&mut World, &mut S, &[Value]) + Send + Sync>>,
            weight: u32,
            precondition: Option<Box<dyn Fn(&S) -> bool + Send + Sync>>,
            must_succeed: Option<Box<dyn Fn(&S, &[Value]) -> bool + Send + Sync>>,
        }

        let hooks: Arc<Vec<ActionHooks<S>>> = Arc::new(
            action_entries
                .into_iter()
                .map(|a| ActionHooks {
                    before: a.before,
                    after: a.after,
                    weight: a.weight,
                    precondition: a.precondition,
                    must_succeed: a.must_succeed,
                })
                .collect(),
        );

        // ── must_succeed predicates (indexed by action index) ──
        let hooks_for_must_succeed = hooks.clone();
        let mut must_succeed_predicates: Vec<Option<crate::runtime::MustSucceedPredicate>> = (0..hooks_for_must_succeed.len())
            .map(|i| {
                if hooks_for_must_succeed[i].must_succeed.is_some() {
                    let hk = hooks.clone();
                    let pred: crate::runtime::MustSucceedPredicate = Box::new(move |_world, transition| {
                        with_state(|s: &S| {
                            if let Some(ref f) = hk[i].must_succeed {
                                f(s, &transition.args)
                            } else {
                                false
                            }
                        })
                    });
                    Some(pred)
                } else {
                    None
                }
            })
            .collect();

        // ── Native before hook: applies clamps + per-action before + global before ──
        let clamps_for_before = action_clamps.clone();
        let hooks_for_before = hooks.clone();
        let native_before_hook: Option<crate::runtime::NativeBeforeHookFn> = {
            let has_clamps = clamps_for_before.iter().any(|c| !c.is_empty());
            let has_per_action_before = hooks_for_before.iter().any(|h| h.before.is_some());
            let has_global_before = global_before.is_some();

            if has_clamps || has_per_action_before || has_global_before {
                let global_before = global_before;
                Some(Box::new(move |world: &mut World, transition: &mut DynamicTransition| {
                    let num_regular = clamps_for_before.len();
                    let is_native = transition.action_index >= num_regular;

                    if !is_native && transition.action_index < num_regular {
                        // Per-action before hook (clamps args, sets onBehalfOf, etc.)
                        if let Some(ref f) = hooks_for_before[transition.action_index].before {
                            with_state_mut(|s: &mut S| f(world, s, transition));
                        }
                    }

                    // Call global before hook
                    if let Some(ref f) = global_before {
                        with_state_mut(|s: &mut S| f(world, s, transition));
                    }
                }))
            } else {
                None
            }
        };

        // ── Native after hook: per-action after + global after ──
        let hooks_for_after = hooks.clone();
        let native_after_hook: Option<crate::runtime::NativeHookFn> = {
            let has_per_action_after = hooks_for_after.iter().any(|h| h.after.is_some());
            let has_global_after = global_after.is_some();

            if has_per_action_after || has_global_after {
                let global_after = global_after;
                Some(Box::new(move |world: &mut World, transition: &DynamicTransition| {
                    let num_regular = hooks_for_after.len();

                    // Per-action after hook
                    if transition.action_index < num_regular {
                        if let Some(ref f) = hooks_for_after[transition.action_index].after {
                            with_state_mut(|s: &mut S| f(world, s, &transition.args));
                        }
                    }

                    // Global after hook
                    if let Some(ref f) = global_after {
                        with_state_mut(|s: &mut S| f(world, s, transition));
                    }
                }))
            } else {
                None
            }
        };

        // ── Dispatch target ──
        // Wrap dispatch_target_fn in Arc for sharing between ctx actions and HarnessConfig.
        // (This is consumed later; ctx actions also get a clone.)
        let dispatch_target_arc: Option<Arc<dyn Fn(&S) -> Address + Send + Sync>> =
            dispatch_target_fn.map(|f| -> Arc<dyn Fn(&S) -> Address + Send + Sync> {
                Arc::from(f)
            });

        let dispatch_target: Option<crate::runtime::DispatchTargetFn> = {
            if let Some(ref arc) = dispatch_target_arc {
                let arc2 = arc.clone();
                Some(Arc::new(move |_world: &World| {
                    with_state(|s: &S| arc2(s))
                }))
            } else {
                None
            }
        };

        // ── Capture native weights/preconditions before consuming native_entries ──
        let native_weights: Vec<u32> = native_entries.iter().map(|ne| ne.weight).collect();
        let mut native_entries = native_entries;
        let native_preconditions: Vec<Option<Box<dyn Fn(&S) -> bool + Send + Sync>>> = native_entries
            .iter_mut()
            .map(|ne| ne.precondition.take())
            .collect();

        // ── Native actions ──
        let mut native_action_entries: Vec<NativeAction> = native_entries
            .into_iter()
            .map(|ne| {
                let execute = ne.execute;
                NativeAction {
                    name: ne.name,
                    params: vec![
                        ParamDescriptor {
                            name: "entropy".into(),
                            type_string: "uint256".into(),
                        },
                    ],
                    execute: Box::new(move |world: &mut World, transition: &DynamicTransition| {
                        use rand::SeedableRng;
                        let seed = transition.args.first()
                            .map(|v| {
                                let u = v.to_u256();
                                u.as_limbs()[0]
                            })
                            .unwrap_or(0);
                        let mut rng = rand::rngs::SmallRng::seed_from_u64(seed);
                        let actors = world.actors.clone();
                        let mut fuzz_rng = FuzzRng {
                            rng: &mut rng,
                            actors: &actors,
                        };
                        with_state_mut(|s: &mut S| execute(world, s, &mut fuzz_rng));
                    }),
                }
            })
            .collect();

        // ── Ctx-based actions ──
        // Sig-based → appended to action_descriptors (and allowed_reverts, must_succeed_predicates)
        // Non-sig → appended to native_action_entries
        let ctx_entries = self.ctx_actions;
        let num_legacy_regular = action_descriptors.len();
        let num_legacy_native = native_action_entries.len();

        // Pre-fill ctx_action_fns with None for legacy regular actions
        let mut ctx_action_fns: Vec<Option<crate::runtime::CtxActionFn>> =
            (0..num_legacy_regular).map(|_| None).collect();

        let mut weights_from_ctx_sig: Vec<u32> = Vec::new();
        let mut weights_from_ctx_native: Vec<u32> = Vec::new();

        for ce in ctx_entries {
            if let Some(spec) = ce.spec {
                // Sig-based ctx action → regular ActionDescriptor slot
                action_descriptors.push(spec.to_descriptor());
                allowed_reverts.push(vec![]); // user handles in function body
                must_succeed_predicates.push(None);

                let execute = Arc::new(ce.execute);
                let ce_target_fn: Option<Arc<dyn Fn(&S) -> Address + Send + Sync>> =
                    ce.target_fn.map(|f| -> Arc<dyn Fn(&S) -> Address + Send + Sync> { Arc::from(f) });
                let dispatch_arc = dispatch_target_arc.clone();
                let selector = spec.selector;

                let ctx_fn: crate::runtime::CtxActionFn = Box::new(move |world: &mut World, transition: &mut DynamicTransition, harness_addr: Address| {
                    use rand::SeedableRng;
                    let seed = transition.args.first()
                        .map(|v| v.to_u256().as_limbs()[0])
                        .unwrap_or(0);
                    let rng = rand::rngs::SmallRng::seed_from_u64(seed);

                    let target = with_state(|s: &S| {
                        if let Some(ref tf) = ce_target_fn {
                            tf(s)
                        } else if let Some(ref df) = dispatch_arc {
                            df(s)
                        } else {
                            harness_addr
                        }
                    });

                    let execute = execute.clone();
                    with_state_mut(|s: &mut S| {
                        let mut ctx = crate::ctx::Ctx::new_sig(
                            world, s, rng, transition.caller, transition.msg_value,
                            target, selector, transition.args.clone(),
                        );
                        execute(&mut ctx);
                        crate::runtime::CtxActionResult {
                            sub_calls: std::mem::take(&mut ctx.call_results),
                            dispatched_args: ctx.dispatched_args.take(),
                            resolved_args: std::mem::take(&mut ctx.resolved_args),
                        }
                    })
                });
                ctx_action_fns.push(Some(ctx_fn));
                weights_from_ctx_sig.push(ce.weight);
            } else {
                // Non-sig ctx action → NativeAction slot
                let execute = Arc::new(ce.execute);
                native_action_entries.push(NativeAction {
                    name: ce.name.clone(),
                    params: vec![
                        ParamDescriptor {
                            name: "entropy".into(),
                            type_string: "uint256".into(),
                        },
                    ],
                    execute: Box::new(move |world: &mut World, transition: &DynamicTransition| {
                        use rand::SeedableRng;
                        let seed = transition.args.first()
                            .map(|v| v.to_u256().as_limbs()[0])
                            .unwrap_or(0);
                        let rng = rand::rngs::SmallRng::seed_from_u64(seed);

                        let execute = execute.clone();
                        with_state_mut(|s: &mut S| {
                            let mut ctx = crate::ctx::Ctx::new_native(
                                world, s, rng, transition.caller,
                            );
                            execute(&mut ctx);
                            for (name, value) in ctx.resolved_args {
                                crate::runtime::push_native_param(name, value);
                            }
                        });
                    }),
                });
                weights_from_ctx_native.push(ce.weight);
            }
        }

        // Fill ctx_action_fns with None for all native actions (legacy + ctx non-sig)
        let total_native = num_legacy_native + weights_from_ctx_native.len();
        for _ in 0..total_native {
            ctx_action_fns.push(None);
        }

        // ── Build weights vector (regular actions + native actions) ──
        let mut weights: Vec<u32> = (0..hooks.len())
            .map(|i| hooks[i].weight)
            .collect();
        // Ctx sig-based action weights
        weights.extend_from_slice(&weights_from_ctx_sig);
        // Legacy native weights
        weights.extend_from_slice(&native_weights);
        // Ctx non-sig action weights
        weights.extend_from_slice(&weights_from_ctx_native);

        // ── Build preconditions vector ──
        let num_regular = hooks.len();
        let mut preconditions: Vec<Option<Box<dyn Fn(&World) -> bool + Send + Sync>>> =
            Vec::with_capacity(num_regular + native_preconditions.len());

        // Regular action preconditions
        let hooks_for_precond = hooks.clone();
        for i in 0..num_regular {
            if hooks_for_precond[i].precondition.is_some() {
                let hk = hooks_for_precond.clone();
                preconditions.push(Some(Box::new(move |_world: &World| {
                    with_state(|s: &S| hk[i].precondition.as_ref().unwrap()(s))
                })));
            } else {
                preconditions.push(None);
            }
        }
        // Ctx sig-based action preconditions (None — no preconditions for ctx actions)
        for _ in 0..weights_from_ctx_sig.len() {
            preconditions.push(None);
        }
        // Native action preconditions (legacy)
        for pred in native_preconditions {
            if let Some(p) = pred {
                preconditions.push(Some(Box::new(move |_world: &World| {
                    with_state(|s: &S| p(s))
                })));
            } else {
                preconditions.push(None);
            }
        }
        // Ctx non-sig action preconditions (None)
        for _ in 0..weights_from_ctx_native.len() {
            preconditions.push(None);
        }

        let config = HarnessConfig {
            actions: action_descriptors,
            invariants: selector_invariants,
            optimizations: self.optimizations,
            actors: build_actors(num_actors),
            deploy_fn,
            before_hook: None,
            after_hook: None,
            phases: phase_configs,
            allowed_reverts,
            must_succeed_predicates,
            native_invariants,
            native_before_hook,
            native_after_hook,
            native_actions: native_action_entries,
            dispatch_target,
            weights,
            preconditions,
            seed_constants: self.seed_constants,
            state_reset_fn,
            coverage_edge_count: self.coverage_edge_count,
            ctx_actions: ctx_action_fns,
        };

        (config, num_actors)
    }
}

// ─── ActionBuilder<S> ───────────────────────────────────────────

/// Fluent builder for configuring a single action within a `Suite<S>`.
///
/// Chain calls configure the action; terminating with `.action()`, `.native()`,
/// `.check()`, `.invariant()`, or `.run()` finalizes it.
pub struct ActionBuilder<S> {
    suite: Suite<S>,
    entry: ActionEntry<S>,
}

impl<S: Send + Sync + 'static> ActionBuilder<S> {
    /// Set a per-action target address resolver.
    pub fn target<F>(mut self, f: F) -> Self
    where
        F: Fn(&S) -> Address + Send + Sync + 'static,
    {
        self.entry.target_fn = Some(Box::new(f));
        self
    }

    /// Clamp parameter at `idx` to the given range.
    pub fn clamp(mut self, idx: usize, range: impl Into<ClampRange>) -> Self {
        self.entry.clamps.push((idx, range.into()));
        self
    }

    /// Set a before-action hook for this action.
    /// Receives `&mut DynamicTransition` — mutate `t.args` for clamping, access `t.caller`, etc.
    pub fn before<F>(mut self, f: F) -> Self
    where
        F: Fn(&mut World, &mut S, &mut DynamicTransition) + Send + Sync + 'static,
    {
        self.entry.before = Some(Box::new(f));
        self
    }

    /// Set an after-action hook for this action.
    pub fn after<F>(mut self, f: F) -> Self
    where
        F: Fn(&mut World, &mut S, &[Value]) + Send + Sync + 'static,
    {
        self.entry.after = Some(Box::new(f));
        self
    }

    /// Set the action's weight (higher = more likely to be chosen).
    pub fn weight(mut self, w: u32) -> Self {
        self.entry.weight = w;
        self
    }

    /// Set a precondition — action is skipped when `pred` returns `false`.
    pub fn when<F>(mut self, pred: F) -> Self
    where
        F: Fn(&S) -> bool + Send + Sync + 'static,
    {
        self.entry.precondition = Some(Box::new(pred));
        self
    }

    /// Mark this action as payable.
    pub fn payable(mut self) -> Self {
        self.entry.spec.is_payable = true;
        self
    }

    /// Set allowed revert matchers for this action.
    ///
    /// Accepts anything convertible to `RevertMatcher`:
    /// - `[u8; 4]` selectors (custom errors)
    /// - `RevertMatcher::ErrorString(None)` (any Error(string))
    /// - `RevertMatcher::ErrorString(Some("msg"))` (specific Error(string))
    pub fn allowed_reverts<I, M>(mut self, matchers: I) -> Self
    where
        I: IntoIterator<Item = M>,
        M: Into<RevertMatcher>,
    {
        self.entry.allowed_reverts = matchers.into_iter().map(Into::into).collect();
        self
    }

    /// Set a must_succeed predicate — revert when this returns `true` is a bug.
    pub fn must_succeed_when<F>(mut self, pred: F) -> Self
    where
        F: Fn(&S, &[Value]) -> bool + Send + Sync + 'static,
    {
        self.entry.must_succeed = Some(Box::new(pred));
        self
    }

    // ── Chaining terminals (finalize current action, start next) ──

    fn finalize(mut self) -> Suite<S> {
        self.suite.actions.push(self.entry);
        self.suite
    }

    /// Finalize current action and start defining the next.
    pub fn action(self, sig: &str) -> ActionBuilder<S> {
        self.finalize().action(sig)
    }

    /// Finalize current action and add a native action.
    pub fn native<F>(self, name: &str, f: F) -> Suite<S>
    where
        F: Fn(&mut World, &mut S, &mut FuzzRng<'_>) + Send + Sync + 'static,
    {
        self.finalize().native(name, f)
    }

    /// Finalize current action and add a native invariant check.
    pub fn check<F>(self, name: &str, f: F) -> Suite<S>
    where
        F: Fn(&mut World, &S) -> Result<(), String> + Send + Sync + 'static,
    {
        self.finalize().check(name, f)
    }

    /// Finalize current action and add a selector-based invariant.
    pub fn invariant(self, name: &str, selector: [u8; 4]) -> Suite<S> {
        self.finalize().invariant(name, selector)
    }

    /// Finalize current action and add an optimization target.
    pub fn optimization(self, name: &str, selector: [u8; 4]) -> Suite<S> {
        self.finalize().optimization(name, selector)
    }

    /// Finalize current action and set global before-each hook.
    pub fn before_each<F>(self, f: F) -> Suite<S>
    where
        F: Fn(&mut World, &mut S, &DynamicTransition) + Send + Sync + 'static,
    {
        self.finalize().before_each(f)
    }

    /// Finalize current action and set global after-each hook.
    pub fn after_each<F>(self, f: F) -> Suite<S>
    where
        F: Fn(&mut World, &mut S, &DynamicTransition) + Send + Sync + 'static,
    {
        self.finalize().after_each(f)
    }

    /// Finalize current action and set global dispatch target.
    pub fn dispatch_target<F>(self, f: F) -> Suite<S>
    where
        F: Fn(&S) -> Address + Send + Sync + 'static,
    {
        self.finalize().dispatch_target(f)
    }

    /// Finalize current action and set number of actors.
    pub fn num_actors(self, n: usize) -> Suite<S> {
        self.finalize().num_actors(n)
    }

    /// Finalize current action and set number of cases.
    pub fn num_cases(self, n: usize) -> Suite<S> {
        self.finalize().num_cases(n)
    }

    /// Finalize current action and set sequence length.
    pub fn sequence_length(self, range: Range<usize>) -> Suite<S> {
        self.finalize().sequence_length(range)
    }

    /// Finalize current action and run the suite.
    pub fn run(self) {
        self.finalize().run()
    }
}

// ─── Internal Helpers ───────────────────────────────────────────

/// Apply a transition without hooks (for explore mode).
fn apply_transition_simple(
    world: &mut World,
    harness_addr: Address,
    actions: &[ActionDescriptor],
    transition: &DynamicTransition,
) {
    if transition.time_delta_secs > 0 {
        let ts = world.timestamp();
        world.warp(ts + U256::from(transition.time_delta_secs));
    }
    if transition.block_delta > 0 {
        let bn = world.block_number();
        world.roll(bn + U256::from(transition.block_delta));
    }

    world.ctx.vm_state.assume_failed = false;

    if transition.action_index >= actions.len() {
        let config = crate::runtime::get_harness_config();
        let native_idx = transition.action_index - actions.len();
        if native_idx < config.native_actions.len() {
            (config.native_actions[native_idx].execute)(world, transition);
        }
    } else {
        let action = &actions[transition.action_index];
        let _ = world.call(
            transition.caller,
            harness_addr,
            action.selector,
            transition.args.clone(),
            transition.msg_value,
        );
    }

    if world.ctx.vm_state.assume_failed {
        world.ctx.vm_state.assume_failed = false;
    }
}

/// Snapshot all handler storage as a map of contract name -> serialized storage.
fn snapshot_all_handlers(world: &World) -> HashMap<String, serde_json::Value> {
    let mut result = HashMap::new();
    let reg = world.registry.borrow();
    for (name, addr) in &world.deployed {
        if let Some(handler) = reg.handlers.get(addr) {
            if let Some(storage) = handler.serialize_storage() {
                result.insert(name.clone(), storage);
            }
        }
    }
    result
}

// ─── Tests ──────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_action_spec_from_signature() {
        let spec = ActionSpec::from_signature("supply(uint256,uint256,address)");
        assert_eq!(spec.name, "supply");
        assert_eq!(spec.param_types, vec!["uint256", "uint256", "address"]);
        assert_eq!(spec.selector, sol_sym_engine::abi::function_selector("supply(uint256,uint256,address)"));
    }

    #[test]
    fn test_action_spec_no_params() {
        let spec = ActionSpec::from_signature("pause()");
        assert_eq!(spec.name, "pause");
        assert!(spec.param_types.is_empty());
    }

    #[test]
    fn test_action_spec_tuple_params() {
        let spec = ActionSpec::from_signature("updateConfig((uint128,uint64,uint16))");
        assert_eq!(spec.name, "updateConfig");
        assert_eq!(spec.param_types, vec!["(uint128,uint64,uint16)"]);
    }

    #[test]
    fn test_suite_builder_smoke() {
        let suite = Suite::new(|_w| (Address::ZERO, ()))
            .action("foo(uint256)")
                .clamp(0, 0u64..=100u64)
            .action("bar(address)")
            .check("always_ok", |_w, _s| Ok(()))
            .num_actors(2)
            .num_cases(1)
            .sequence_length(1..5);

        assert_eq!(suite.actions.len(), 2);
        assert_eq!(suite.actors, 2);
        assert_eq!(suite.cases, 1);
    }

    #[test]
    fn test_clamp_range() {
        use crate::strategies::clamp_value;
        let mut val = Value::uint(256u16, U256::from(999u64));
        clamp_value(&mut val, &ClampRange::U256Range(U256::from(0u64), U256::from(5u64)));
        assert!(val.to_u256() <= U256::from(5u64));
    }
}
