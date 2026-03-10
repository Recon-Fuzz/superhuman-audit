//! Differential fuzzing: run the same transition sequence against two World instances
//! and report divergences in return values or final state.

use alloy_primitives::{Address, U256};
use crate::runtime::{ActionDescriptor, HarnessConfig, build_actors, set_harness_config};
use crate::world::World;

/// What to do when a divergence is detected.
#[derive(Debug, Clone, Copy)]
pub enum DivergenceAction {
    /// Panic immediately with a diff report.
    Panic,
    /// Log and continue.
    Log,
}

/// Differential fuzzing suite: same actions applied to two Worlds.
pub struct DiffSuite {
    pub setup_a: Box<dyn Fn(&mut World) -> Address + Send + Sync>,
    pub setup_b: Box<dyn Fn(&mut World) -> Address + Send + Sync>,
    pub actions: Vec<ActionDescriptor>,
    pub on_divergence: DivergenceAction,
    pub actors: usize,
    pub cases: usize,
    pub seq_len: std::ops::Range<usize>,
}

impl DiffSuite {
    pub fn new<FA, FB>(setup_a: FA, setup_b: FB) -> Self
    where
        FA: Fn(&mut World) -> Address + Send + Sync + 'static,
        FB: Fn(&mut World) -> Address + Send + Sync + 'static,
    {
        DiffSuite {
            setup_a: Box::new(setup_a),
            setup_b: Box::new(setup_b),
            actions: Vec::new(),
            on_divergence: DivergenceAction::Panic,
            actors: 3,
            cases: 256,
            seq_len: 1..100,
        }
    }

    pub fn actions(mut self, actions: Vec<ActionDescriptor>) -> Self {
        self.actions = actions;
        self
    }

    pub fn on_divergence(mut self, action: DivergenceAction) -> Self {
        self.on_divergence = action;
        self
    }

    pub fn num_actors(mut self, n: usize) -> Self {
        self.actors = n;
        self
    }

    pub fn num_cases(mut self, n: usize) -> Self {
        self.cases = n;
        self
    }

    /// Run the differential fuzzing suite.
    pub fn run(self) {
        use rand::{Rng, SeedableRng};

        assert!(!self.actions.is_empty(), "DiffSuite needs at least one action");

        let actors = build_actors(self.actors);
        let num_actors = self.actors;

        // Build config for random generation
        let config = HarnessConfig {
            actions: self.actions.clone(),
            invariants: vec![],
            optimizations: vec![],
            actors: actors.clone(),
            deploy_fn: Box::new(|_| Address::ZERO), // not used directly
            before_hook: None,
            after_hook: None,
            phases: None,
            allowed_reverts: vec![],
            must_succeed_predicates: vec![],
            native_invariants: vec![],
            native_before_hook: None,
            native_after_hook: None,
            native_actions: vec![],
            dispatch_target: None, weights: vec![], preconditions: vec![], seed_constants: vec![], state_reset_fn: None, coverage_edge_count: 0, ctx_actions: vec![],
        };

        set_harness_config(HarnessConfig {
            actions: self.actions.clone(),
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
            dispatch_target: None, weights: vec![], preconditions: vec![], seed_constants: vec![], state_reset_fn: None, coverage_edge_count: 0, ctx_actions: vec![],
        });

        let actions = self.actions;
        let setup_a = self.setup_a;
        let setup_b = self.setup_b;
        let on_divergence = self.on_divergence;

        let mut rng = rand::rngs::SmallRng::from_entropy();

        for case_idx in 0..self.cases {
            let seq_len = rng.gen_range(self.seq_len.clone());
            let transitions = crate::fuzzer::generate_random_sequence(&mut rng, &config, seq_len);

            // Setup World A
            let mut world_a = World::new(num_actors);
            let addr_a = (setup_a)(&mut world_a);

            // Setup World B
            let mut world_b = World::new(num_actors);
            let addr_b = (setup_b)(&mut world_b);

            // Apply same transitions to both
            for t in &transitions {
                if t.time_delta_secs > 0 {
                    let ts_a = world_a.timestamp();
                    world_a.warp(ts_a + U256::from(t.time_delta_secs));

                    let ts_b = world_b.timestamp();
                    world_b.warp(ts_b + U256::from(t.time_delta_secs));
                }
                if t.block_delta > 0 {
                    let bn_a = world_a.block_number();
                    world_a.roll(bn_a + U256::from(t.block_delta));

                    let bn_b = world_b.block_number();
                    world_b.roll(bn_b + U256::from(t.block_delta));
                }

                // Skip native actions in differential mode
                if t.action_index >= actions.len() {
                    let config = crate::runtime::get_harness_config();
                    let native_idx = t.action_index - actions.len();
                    if native_idx < config.native_actions.len() {
                        (config.native_actions[native_idx].execute)(&mut world_a, t);
                        (config.native_actions[native_idx].execute)(&mut world_b, t);
                    }
                    continue;
                }
                let action = &actions[t.action_index];
                let result_a = world_a.call(
                    t.caller, addr_a, action.selector,
                    t.args.clone(), t.msg_value,
                );
                let result_b = world_b.call(
                    t.caller, addr_b, action.selector,
                    t.args.clone(), t.msg_value,
                );

                // Compare results
                let a_ok = result_a.is_ok();
                let b_ok = result_b.is_ok();
                if a_ok != b_ok {
                    let msg = format!(
                        "Divergence in {}() at case {}: A={}, B={}",
                        action.name,
                        case_idx,
                        if a_ok { "success" } else { "revert" },
                        if b_ok { "success" } else { "revert" },
                    );
                    match on_divergence {
                        DivergenceAction::Panic => panic!("[recon-diff] {}", msg),
                        DivergenceAction::Log => eprintln!("[recon-diff] {}", msg),
                    }
                }

                if let (Ok(ref data_a), Ok(ref data_b)) = (&result_a, &result_b) {
                    if data_a != data_b {
                        let msg = format!(
                            "Divergence in {}() return data at case {}: A={} bytes, B={} bytes",
                            action.name, case_idx, data_a.len(), data_b.len(),
                        );
                        match on_divergence {
                            DivergenceAction::Panic => panic!("[recon-diff] {}", msg),
                            DivergenceAction::Log => eprintln!("[recon-diff] {}", msg),
                        }
                    }
                }
            }
        }
    }
}
