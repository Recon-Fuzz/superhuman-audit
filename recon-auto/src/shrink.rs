use alloy_primitives::{Address, U256};
use recon_transpile::runtime::DynamicTransition;
use recon_transpile::world::World;
use recon_transpile::runtime::ActionDescriptor;
use sol_sym_engine::value::Value;

/// Post-shrink: minimize a failing sequence to the smallest reproducer.
///
/// Three rounds:
/// 1. Remove transitions one at a time (if still fails → keep removal)
/// 2. Simplify values (try 0, 1, small values)
/// 3. Remove with index adjustment
pub fn shrink_sequence(
    sequence: &[DynamicTransition],
    actions: &[ActionDescriptor],
    target: Address,
    world_factory: &dyn Fn() -> World,
    check: &dyn Fn(&World) -> Result<(), String>,
    max_iters: usize,
) -> Vec<DynamicTransition> {
    let mut best = sequence.to_vec();
    let mut iters = 0;

    // Round 1: Remove transitions
    let mut i = 0;
    while i < best.len() && iters < max_iters {
        let mut candidate = best.clone();
        candidate.remove(i);

        if !candidate.is_empty() && replay_fails(&candidate, actions, target, world_factory, check) {
            best = candidate;
            // Don't increment i — try removing at the same index again
        } else {
            i += 1;
        }
        iters += 1;
    }

    // Round 2: Simplify values
    for i in 0..best.len() {
        if iters >= max_iters {
            break;
        }

        let simple_values: Vec<Value> = best[i]
            .args
            .iter()
            .map(|v| simplify_value(v))
            .collect();

        let mut candidate = best.clone();
        candidate[i].args = simple_values;

        if replay_fails(&candidate, actions, target, world_factory, check) {
            best = candidate;
        }
        iters += 1;
    }

    best
}

/// Replay a sequence and check if the property still fails.
fn replay_fails(
    sequence: &[DynamicTransition],
    actions: &[ActionDescriptor],
    target: Address,
    world_factory: &dyn Fn() -> World,
    check: &dyn Fn(&World) -> Result<(), String>,
) -> bool {
    let mut world = world_factory();

    for tx in sequence {
        if tx.time_delta_secs > 0 {
            let ts = world.timestamp();
            world.warp(ts + U256::from(tx.time_delta_secs));
            let bn = world.block_number();
            world.roll(bn + U256::from(tx.time_delta_secs / 12 + 1));
        }

        let action = &actions[tx.action_index % actions.len()];
        let _ = world.call(
            tx.caller,
            target,
            action.selector,
            tx.args.clone(),
            tx.msg_value,
        );
    }

    check(&world).is_err()
}

/// Try to simplify a value to something smaller.
fn simplify_value(v: &Value) -> Value {
    match v {
        Value::Uint { bits, val } => {
            if *val > U256::ZERO {
                Value::Uint { bits: *bits, val: U256::ZERO }
            } else {
                v.clone()
            }
        }
        Value::Int { bits, val } => {
            if *val != alloy_primitives::I256::ZERO {
                Value::Int { bits: *bits, val: alloy_primitives::I256::ZERO }
            } else {
                v.clone()
            }
        }
        Value::Bool(_) => Value::Bool(false),
        Value::Address(_) => Value::Address(Address::ZERO),
        _ => v.clone(),
    }
}
