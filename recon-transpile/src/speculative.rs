//! Speculative branching: causal chain analysis.
//!
//! After finding a minimal failing sequence, for each step:
//! clone world before that step, skip it, continue remaining steps.
//! If invariant still fails → step is NOT causal.
//! Report only causal steps.

use alloy_primitives::U256;

use crate::runtime::{DynamicTransition, HarnessConfig, InvariantDescriptor};
use crate::world::World;

/// Identify the causal chain in a minimal failing sequence.
///
/// Returns indices of transitions that are essential for the invariant violation.
/// A transition is "causal" if skipping it prevents the invariant from failing.
pub fn identify_causal_chain(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
    invariant: &InvariantDescriptor,
    num_actors: usize,
) -> Vec<usize> {
    let mut causal = Vec::new();

    for skip_idx in 0..transitions.len() {
        // Build sequence without this transition
        let without: Vec<&DynamicTransition> = transitions
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != skip_idx)
            .map(|(_, t)| t)
            .collect();

        // Replay without this transition
        let still_fails = replay_subset_fails(&without, config, invariant, num_actors);

        if !still_fails {
            // Skipping this transition prevented the failure → it's causal
            causal.push(skip_idx);
        }
    }

    causal
}

/// Replay a subset of transitions and check if the invariant fails.
fn replay_subset_fails(
    transitions: &[&DynamicTransition],
    config: &HarnessConfig,
    invariant: &InvariantDescriptor,
    num_actors: usize,
) -> bool {
    let mut world = World::new(num_actors);
    let harness_addr = (config.deploy_fn)(&mut world);

    for t in transitions {
        if t.time_delta_secs > 0 {
            let ts = world.timestamp();
            world.warp(ts + U256::from(t.time_delta_secs));
            let bn = world.block_number();
            world.roll(bn + U256::from(t.time_delta_secs / 12 + 1));
        }

        let action = &config.actions[t.action_index];
        world.ctx.vm_state.assume_failed = false;
        let _ = world.call(
            t.caller,
            harness_addr,
            action.selector,
            t.args.clone(),
            t.msg_value,
        );
        if world.ctx.vm_state.assume_failed {
            world.ctx.vm_state.assume_failed = false;
        }
    }

    world
        .call_view(world.deployer, harness_addr, invariant.selector, vec![])
        .is_err()
}

/// Format a causal chain report with stars marking essential steps.
pub fn format_causal_report(
    transitions: &[DynamicTransition],
    causal_indices: &[usize],
    config: &HarnessConfig,
) -> String {
    let mut out = String::new();
    out.push_str("[recon] Causal chain analysis:\n");
    out.push_str(&format!(
        "[recon] {} of {} transitions are causal (essential for the bug):\n",
        causal_indices.len(),
        transitions.len(),
    ));

    for (i, t) in transitions.iter().enumerate() {
        let action = &config.actions[t.action_index];
        let is_causal = causal_indices.contains(&i);
        let marker = if is_causal { "\u{2605}" } else { " " };
        out.push_str(&format!(
            "[recon]   {} {}. {}()\n",
            marker,
            i + 1,
            action.name,
        ));
    }

    out
}
