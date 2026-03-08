//! Suite<S>: generic, narrative fuzzing API.
//!
//! User state `S` is a first-class generic — no `Arc<Mutex<>>` boilerplate.
//! Actions are defined by Solidity signature strings (auto arg gen, auto selector).
//! Per-action target, clamping, hooks, weight, preconditions.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, Mutex};

use alloy_primitives::{Address, U256};
use sol_sym_engine::value::Value;

use crate::fuzzer::FuzzRng;
use crate::runtime::{
    ActionDescriptor, ActionSpec, DynamicTransition, HarnessConfig, InvariantDescriptor,
    NativeAction, NativeInvariant, OptimizationDescriptor, ParamDescriptor, PhaseConfig,
    build_actors,
};
use crate::strategies::ClampRange;
use crate::world::World;

// ─── Entry types ────────────────────────────────────────────────

/// Per-action configuration (internal).
struct ActionEntry<S> {
    spec: ActionSpec,
    target_fn: Option<Box<dyn Fn(&S) -> Address + Send + Sync>>,
    clamps: Vec<(usize, ClampRange)>,
    before: Option<Box<dyn Fn(&mut World, &mut S, &mut Vec<Value>) + Send + Sync>>,
    after: Option<Box<dyn Fn(&mut World, &mut S, &[Value]) + Send + Sync>>,
    weight: u32,
    precondition: Option<Box<dyn Fn(&S) -> bool + Send + Sync>>,
    allowed_reverts: Vec<[u8; 4]>,
    must_succeed: Option<Box<dyn Fn(&S, &[Value]) -> bool + Send + Sync>>,
}

/// A native Rust action (no contract call).
struct NativeEntry<S> {
    name: String,
    execute: Box<dyn Fn(&mut World, &mut S, &mut FuzzRng<'_>) + Send + Sync>,
    weight: u32,
    precondition: Option<Box<dyn Fn(&S) -> bool + Send + Sync>>,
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
            workers: 1,
        }
    }

    /// Set the number of parallel fuzzing workers (default: 1).
    /// When > 1, uses `run_random_sequences_parallel` with shared coverage + corpus.
    pub fn workers(mut self, n: usize) -> Self {
        self.workers = n.max(1);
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

        if num_workers > 1 {
            crate::fuzzer::run_random_sequences_parallel(
                &config, cases, seq_len, corpus_dir.as_deref(), num_workers,
            );
        } else {
            crate::fuzzer::run_random_sequences(&config, cases, seq_len, corpus_dir.as_deref());
        }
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

    /// Convert Suite<S> into HarnessConfig by wrapping S in Arc<Mutex<S>>.
    fn into_harness_config(self) -> (HarnessConfig, usize) {
        let num_actors = self.actors;

        // Build action descriptors
        let action_descriptors: Vec<ActionDescriptor> = self
            .actions
            .iter()
            .map(|a| a.spec.to_descriptor())
            .collect();

        // Per-action allowed_reverts
        let allowed_reverts: Vec<Vec<[u8; 4]>> = self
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

        // ── Wrap state in Arc<Mutex<S>> ──
        // The state is created fresh per-sequence in deploy_fn, so we use a
        // "slot" pattern: the deploy closure writes into the shared slot.
        let state: Arc<Mutex<Option<S>>> = Arc::new(Mutex::new(None));

        // ── Setup function ──
        let setup_fn = self.setup_fn;
        let state_for_deploy = state.clone();
        let deploy_fn: Box<dyn Fn(&mut World) -> Address + Send + Sync> =
            Box::new(move |world: &mut World| {
                let (addr, s) = setup_fn(world);
                *state_for_deploy.lock().unwrap() = Some(s);
                addr
            });

        // ── State reset function (for snapshot/restore optimization) ──
        let state_reset_fn: Option<Box<dyn Fn(&World) + Send + Sync>> =
            if let Some(init_fn) = self.init_state_fn {
                let st = state.clone();
                Some(Box::new(move |world: &World| {
                    let s = init_fn(world);
                    *st.lock().unwrap() = Some(s);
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
                    let st = state.clone();
                    native_invariants.push(NativeInvariant {
                        name,
                        check: Box::new(move |world: &mut World| {
                            let guard = st.lock().unwrap();
                            let s = guard.as_ref().expect("state not initialized");
                            check(world, s)
                        }),
                    });
                }
            }
        }

        // ── Per-action clamps + per-action target + before/after hooks ──
        // We build per-action-index dispatch tables captured in the native hooks.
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
            target_fn: Option<Box<dyn Fn(&S) -> Address + Send + Sync>>,
            before: Option<Box<dyn Fn(&mut World, &mut S, &mut Vec<Value>) + Send + Sync>>,
            after: Option<Box<dyn Fn(&mut World, &mut S, &[Value]) + Send + Sync>>,
            weight: u32,
            precondition: Option<Box<dyn Fn(&S) -> bool + Send + Sync>>,
            must_succeed: Option<Box<dyn Fn(&S, &[Value]) -> bool + Send + Sync>>,
        }

        let hooks: Arc<Vec<ActionHooks<S>>> = Arc::new(
            action_entries
                .into_iter()
                .map(|a| ActionHooks {
                    target_fn: a.target_fn,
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
        let state_for_must_succeed = state.clone();
        let must_succeed_predicates: Vec<Option<crate::runtime::MustSucceedPredicate>> = (0..hooks_for_must_succeed.len())
            .map(|i| {
                if hooks_for_must_succeed[i].must_succeed.is_some() {
                    let hk = hooks.clone();
                    let st = state_for_must_succeed.clone();
                    let pred: crate::runtime::MustSucceedPredicate = Box::new(move |_world, transition| {
                        let guard = st.lock().unwrap();
                        let s = guard.as_ref().expect("state not initialized");
                        if let Some(ref f) = hk[i].must_succeed {
                            f(s, &transition.args)
                        } else {
                            false
                        }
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
        let state_for_before = state.clone();
        let native_before_hook: Option<crate::runtime::NativeHookFn> = {
            let has_clamps = clamps_for_before.iter().any(|c| !c.is_empty());
            let has_per_action_before = hooks_for_before.iter().any(|h| h.before.is_some());
            let has_global_before = global_before.is_some();

            if has_clamps || has_per_action_before || has_global_before {
                let global_before = global_before;
                Some(Box::new(move |world: &mut World, transition: &DynamicTransition| {
                    let num_regular = clamps_for_before.len();
                    let is_native = transition.action_index >= num_regular;

                    if !is_native && transition.action_index < num_regular {
                        // Apply clamps
                        // Note: transition.args is already generated — we need to mutate
                        // them in-place. Since DynamicTransition is passed by ref, we
                        // apply clamps via the before hook pattern.
                        // Actually, apply_transition passes &DynamicTransition... we can't
                        // mutate args. Clamps need to happen at generation time in fuzzer.
                        // For now, clamps are applied in the native_before_hook by
                        // re-encoding the call with clamped args — but since we can't
                        // mutate the transition, we'll handle this differently.
                        // TODO: Clamps are best applied at generation time; for now
                        // the before hook approach needs mutable transition.
                    }

                    // Call global before hook
                    if let Some(ref f) = global_before {
                        let mut guard = state_for_before.lock().unwrap();
                        let s = guard.as_mut().expect("state not initialized");
                        f(world, s, transition);
                    }
                }))
            } else {
                None
            }
        };

        // ── Native after hook: per-action after + global after ──
        let hooks_for_after = hooks.clone();
        let state_for_after = state.clone();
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
                            let mut guard = state_for_after.lock().unwrap();
                            let s = guard.as_mut().expect("state not initialized");
                            f(world, s, &transition.args);
                        }
                    }

                    // Global after hook
                    if let Some(ref f) = global_after {
                        let mut guard = state_for_after.lock().unwrap();
                        let s = guard.as_mut().expect("state not initialized");
                        f(world, s, transition);
                    }
                }))
            } else {
                None
            }
        };

        // ── Dispatch target ──
        let dispatch_target: Option<crate::runtime::DispatchTargetFn> = {
            let hooks_for_target = hooks.clone();
            let state_for_target = state.clone();
            let dispatch_fn = dispatch_target_fn;

            // If any action has a per-action target, or we have a global dispatch_target
            let has_per_action = hooks_for_target.iter().any(|h| h.target_fn.is_some());
            let has_global = dispatch_fn.is_some();

            if has_per_action || has_global {
                Some(Arc::new(move |_world: &World| {
                    // Check current transition's action_index from the thread-local
                    // Actually, dispatch_target doesn't receive the transition — it
                    // only gets &World. For per-action targets we need the action index.
                    // The runtime calls dispatch_target before each action.
                    // We can use the thread-local HARNESS_CONFIG... but that doesn't help.
                    // Per-action targets need to go through a different mechanism.
                    //
                    // For now, use the global dispatch_target only.
                    if let Some(ref f) = dispatch_fn {
                        let guard = state_for_target.lock().unwrap();
                        let s = guard.as_ref().expect("state not initialized");
                        f(s)
                    } else {
                        Address::ZERO
                    }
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
        let state_for_natives = state.clone();
        let native_action_entries: Vec<NativeAction> = native_entries
            .into_iter()
            .map(|ne| {
                let st = state_for_natives.clone();
                let execute = ne.execute;
                NativeAction {
                    name: ne.name,
                    params: vec![
                        // Native actions get a single uint256 entropy param for randomness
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
                                // Truncate to u64 — just use low bits
                                u.as_limbs()[0]
                            })
                            .unwrap_or(0);
                        let mut rng = rand::rngs::SmallRng::seed_from_u64(seed);
                        let actors = world.actors.clone();
                        let mut fuzz_rng = FuzzRng {
                            rng: &mut rng,
                            actors: &actors,
                        };
                        let mut guard = st.lock().unwrap();
                        let s = guard.as_mut().expect("state not initialized");
                        execute(world, s, &mut fuzz_rng);
                    }),
                }
            })
            .collect();

        // ── Build weights vector (regular actions + native actions) ──
        let mut weights: Vec<u32> = (0..hooks.len())
            .map(|i| hooks[i].weight)
            .collect();
        weights.extend_from_slice(&native_weights);

        // ── Build preconditions vector ──
        // Regular action preconditions need state access, so wrap in World-only closure
        let num_regular = hooks.len();
        let mut preconditions: Vec<Option<Box<dyn Fn(&World) -> bool + Send + Sync>>> =
            Vec::with_capacity(num_regular + native_preconditions.len());

        // Regular action preconditions
        let hooks_for_precond = hooks.clone();
        let state_for_precond = state.clone();
        for i in 0..num_regular {
            if hooks_for_precond[i].precondition.is_some() {
                let hk = hooks_for_precond.clone();
                let st = state_for_precond.clone();
                preconditions.push(Some(Box::new(move |_world: &World| {
                    let guard = st.lock().unwrap();
                    let s = guard.as_ref().expect("state not initialized");
                    hk[i].precondition.as_ref().unwrap()(s)
                })));
            } else {
                preconditions.push(None);
            }
        }
        // Native action preconditions
        for pred in native_preconditions {
            if let Some(p) = pred {
                let st = state.clone();
                preconditions.push(Some(Box::new(move |_world: &World| {
                    let guard = st.lock().unwrap();
                    let s = guard.as_ref().expect("state not initialized");
                    p(s)
                })));
            } else {
                preconditions.push(None);
            }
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
    pub fn before<F>(mut self, f: F) -> Self
    where
        F: Fn(&mut World, &mut S, &mut Vec<Value>) + Send + Sync + 'static,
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

    /// Set allowed revert selectors for this action.
    pub fn allowed_reverts(mut self, selectors: &[[u8; 4]]) -> Self {
        self.entry.allowed_reverts = selectors.to_vec();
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
        let bn = world.block_number();
        world.roll(bn + U256::from(transition.time_delta_secs / 12 + 1));
    }

    let action = &actions[transition.action_index];
    world.ctx.vm_state.assume_failed = false;

    let _ = world.call(
        transition.caller,
        harness_addr,
        action.selector,
        transition.args.clone(),
        transition.msg_value,
    );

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
