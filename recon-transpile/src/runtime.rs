//! Runtime-driven fuzzing: generic types, strategies, and dispatch.
//!
//! Instead of generating per-harness Transition enums and match arms,
//! the runtime module provides generic `DynamicTransition` + descriptor
//! metadata. Generated fuzz.rs files only need to declare descriptors
//! and deploy functions — all strategy/dispatch/invariant logic lives here.

use std::collections::{HashMap, HashSet};
use std::fmt;

use alloy_primitives::{Address, I256, U256};
use proptest::prelude::*;
use proptest_state_machine::{ReferenceStateMachine, StateMachineTest};
use sol_sym_engine::value::Value;

use crate::strategies::{strategy_for_type, ValueStrategy};
use crate::world::World;

// ─── Call Trace (thread-local) ─────────────────────────────────

thread_local! {
    static CALL_TRACE: std::cell::RefCell<Vec<TraceEntry>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Stores actual DynamicTransition objects for replay-based post-shrink.
    static TRANSITION_LOG: std::cell::RefCell<Vec<DynamicTransition>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[derive(Clone, Debug)]
struct TraceEntry {
    action_name: String,
    caller_label: String,
    args_summary: String,
    time_delta: u32,
    msg_value: U256,
    reverted: Option<String>,
}

fn clear_call_trace() {
    CALL_TRACE.with(|t| t.borrow_mut().clear());
    TRANSITION_LOG.with(|t| t.borrow_mut().clear());
}

fn push_trace_entry(entry: TraceEntry) {
    CALL_TRACE.with(|t| t.borrow_mut().push(entry));
}

fn push_transition(transition: &DynamicTransition) {
    TRANSITION_LOG.with(|t| t.borrow_mut().push(transition.clone()));
}

fn _snapshot_call_trace() -> Vec<TraceEntry> {
    CALL_TRACE.with(|t| t.borrow().clone())
}

fn snapshot_transitions() -> Vec<DynamicTransition> {
    TRANSITION_LOG.with(|t| t.borrow().clone())
}

// ─── Formatting Helpers ────────────────────────────────────────

fn label_address(addr: &Address, world: &World) -> String {
    if let Some(name) = world.address_names.get(addr) {
        return name.clone();
    }
    if addr == &world.deployer {
        return "deployer".into();
    }
    for (i, a) in world.actors.iter().enumerate() {
        if a == addr {
            return format!("actor[{}]", i);
        }
    }
    format!("{:.8}", addr)
}

fn fmt_value(v: &Value) -> String {
    match v {
        Value::Uint { val, .. } => format!("{}", val),
        Value::Int { val, .. } => format!("{}", val),
        Value::Bool(b) => format!("{}", b),
        Value::Address(a) => format!("{:.8}", a),
        Value::String(s) => format!("\"{}\"", s),
        Value::Bytes(b) => format!("0x{}", alloy_primitives::hex::encode(b)),
        Value::FixedBytes { val, size } => {
            format!("0x{}", alloy_primitives::hex::encode(&val[..(*size as usize)]))
        }
        Value::Enum(e) => format!("{}", e),
        Value::Array(arr) => {
            let items: Vec<String> = arr.iter().map(fmt_value).collect();
            format!("[{}]", items.join(", "))
        }
        Value::Tuple(items) => {
            let parts: Vec<String> = items.iter().map(fmt_value).collect();
            format!("({})", parts.join(", "))
        }
        Value::Struct(fields) => {
            let parts: Vec<String> = fields
                .iter()
                .map(|(k, v)| format!("{}: {}", k, fmt_value(v)))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
        Value::Mapping(_) => "<mapping>".into(),
        Value::Function(_) => "<function>".into(),
        Value::Default => "default".into(),
    }
}

fn fmt_args(action: &ActionDescriptor, args: &[Value]) -> String {
    if args.is_empty() {
        return String::new();
    }
    let parts: Vec<String> = action
        .params
        .iter()
        .zip(args.iter())
        .map(|(p, v)| {
            if p.name.is_empty() {
                fmt_value(v)
            } else {
                format!("{}: {}", p.name, fmt_value(v))
            }
        })
        .collect();
    parts.join(", ")
}

fn format_failure_report(
    inv_name: &str,
    revert: &sol_sym_engine::errors::Revert,
    trace: &[TraceEntry],
) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "\n[recon] INVARIANT VIOLATED: {}()\n",
        inv_name
    ));
    out.push_str(&format!("[recon] Revert: {}\n", revert));
    out.push_str("[recon]\n");
    out.push_str(&format!(
        "[recon] Minimal failing sequence ({} call{}):\n",
        trace.len(),
        if trace.len() == 1 { "" } else { "s" }
    ));
    for (i, entry) in trace.iter().enumerate() {
        let call_str = format!("{}({})", entry.action_name, entry.args_summary);
        let mut suffix = format!("caller={}", entry.caller_label);
        if entry.msg_value > U256::ZERO {
            suffix.push_str(&format!("  value={}", entry.msg_value));
        }
        if entry.time_delta > 0 {
            suffix.push_str(&format!("  dt={}s", entry.time_delta));
        }
        let revert_marker = if entry.reverted.is_some() {
            "  \u{2190} REVERTED"
        } else {
            ""
        };
        out.push_str(&format!(
            "[recon]   {}. {:<40} {}{}\n",
            i + 1,
            call_str,
            suffix,
            revert_marker,
        ));
    }
    out
}

// ─── Descriptor Types ───────────────────────────────────────────

/// Metadata describing one callable action function.
#[derive(Debug, Clone)]
pub struct ActionDescriptor {
    pub name: String,
    pub selector: [u8; 4],
    pub params: Vec<ParamDescriptor>,
    pub is_payable: bool,
}

/// Metadata for a single parameter.
#[derive(Debug, Clone)]
pub struct ParamDescriptor {
    pub name: String,
    pub type_string: String,
}

/// Metadata describing one invariant to check.
#[derive(Debug, Clone)]
pub struct InvariantDescriptor {
    pub name: String,
    pub selector: [u8; 4],
}

// ─── DynamicTransition ──────────────────────────────────────────

/// A single fuzzed transition — generic, works for any harness.
#[derive(Debug, Clone)]
pub struct DynamicTransition {
    pub action_index: usize,
    pub time_delta_secs: u32,
    pub caller: Address,
    pub msg_value: U256,
    pub args: Vec<Value>,
}

impl fmt::Display for DynamicTransition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Try to resolve action name from thread-local config
        let action_name = HARNESS_CONFIG
            .with(|cell| {
                cell.borrow()
                    .as_ref()
                    .and_then(|cfg| cfg.actions.get(self.action_index))
                    .map(|a| {
                        let args_str = fmt_args(a, &self.args);
                        format!("{}({})", a.name, args_str)
                    })
            })
            .unwrap_or_else(|| format!("action[{}]({:?})", self.action_index, self.args));

        write!(f, "{}", action_name)?;
        write!(f, "  caller={:.8}", self.caller)?;
        if self.msg_value > U256::ZERO {
            write!(f, "  value={}", self.msg_value)?;
        }
        if self.time_delta_secs > 0 {
            write!(f, "  dt={}s", self.time_delta_secs)?;
        }
        Ok(())
    }
}

// ─── Runtime Value Strategy ─────────────────────────────────────

/// Build a `BoxedStrategy<Value>` from a Solidity type string at runtime.
/// This is the runtime equivalent of `strategy_to_code()` — instead of
/// emitting code strings, it returns actual proptest strategies.
pub fn value_strategy_for_type(
    type_string: &str,
    address_pool: &[Address],
) -> BoxedStrategy<Value> {
    let strat = strategy_for_type(type_string);
    value_strategy_from_descriptor(&strat, address_pool)
}

fn value_strategy_from_descriptor(
    strat: &ValueStrategy,
    address_pool: &[Address],
) -> BoxedStrategy<Value> {
    match strat {
        ValueStrategy::Address => {
            let pool = address_pool.to_vec();
            prop::sample::select(pool)
                .prop_map(Value::Address)
                .boxed()
        }
        ValueStrategy::Uint { bits } => {
            let bits = *bits;
            if bits <= 64 {
                let max: u64 = if bits == 64 {
                    u64::MAX
                } else {
                    (1u64 << bits) - 1
                };
                prop_oneof![
                    1 => Just(Value::uint(bits, U256::ZERO)),
                    1 => Just(Value::uint(bits, U256::from(1u64))),
                    1 => Just(Value::uint(bits, U256::from(max))),
                    7 => (0u64..=max).prop_map(move |v| Value::uint(bits, U256::from(v))),
                ]
                .boxed()
            } else {
                // Use numeric-level strategies for better shrinking.
                // u64 range covers most meaningful values and shrinks properly
                // toward 0. Full-range u256 only used sparingly.
                prop_oneof![
                    1 => Just(Value::uint(bits, U256::ZERO)),
                    1 => Just(Value::uint(bits, U256::from(1u64))),
                    6 => (0u64..=u64::MAX).prop_map(move |v| Value::uint(bits, U256::from(v))),
                    2 => prop::array::uniform32(prop::num::u8::ANY)
                        .prop_map(move |bytes| Value::uint(bits, U256::from_be_bytes(bytes))),
                ]
                .boxed()
            }
        }
        ValueStrategy::Int { bits } => {
            let bits = *bits;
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
                prop_oneof![
                    1 => Just(Value::int(bits, I256::ZERO)),
                    1 => Just(Value::int(bits, I256::try_from(1i64).unwrap())),
                    1 => Just(Value::int(bits, I256::try_from(-1i64).unwrap())),
                    7 => (min..=max).prop_map(move |v| Value::int(bits, I256::try_from(v).unwrap())),
                ]
                .boxed()
            } else {
                // Use i64 range for most values (good shrinking), full range sparingly
                prop_oneof![
                    1 => Just(Value::int(bits, I256::ZERO)),
                    1 => Just(Value::int(bits, I256::try_from(1i64).unwrap())),
                    1 => Just(Value::int(bits, I256::try_from(-1i64).unwrap())),
                    5 => (i64::MIN..=i64::MAX).prop_map(move |v| Value::int(bits, I256::try_from(v).unwrap())),
                    2 => prop::array::uniform32(prop::num::u8::ANY)
                        .prop_map(move |bytes| Value::int(bits, I256::from_raw(U256::from_be_bytes(bytes)))),
                ]
                .boxed()
            }
        }
        ValueStrategy::Bool => prop::bool::ANY.prop_map(Value::Bool).boxed(),
        ValueStrategy::Bytes => {
            prop::collection::vec(prop::num::u8::ANY, 0..100)
                .prop_map(Value::Bytes)
                .boxed()
        }
        ValueStrategy::FixedBytes { size } => {
            let size = *size;
            prop::array::uniform32(prop::num::u8::ANY)
                .prop_map(move |bytes| Value::FixedBytes { size, val: bytes })
                .boxed()
        }
        ValueStrategy::StringVal => {
            "[a-zA-Z0-9]{0,32}"
                .prop_map(Value::String)
                .boxed()
        }
        ValueStrategy::Array { element } => {
            let pool = address_pool.to_vec();
            let elem = element.clone();
            prop::collection::vec(
                prop::strategy::LazyJust::new(move || {
                    value_strategy_from_descriptor(&elem, &pool)
                })
                .prop_flat_map(|s| s),
                0..10,
            )
            .prop_map(Value::Array)
            .boxed()
        }
        ValueStrategy::FixedArray { element, size } => {
            let pool = address_pool.to_vec();
            let elem = element.clone();
            let sz = *size;
            prop::collection::vec(
                prop::strategy::LazyJust::new(move || {
                    value_strategy_from_descriptor(&elem, &pool)
                })
                .prop_flat_map(|s| s),
                sz..=sz,
            )
            .prop_map(Value::Array)
            .boxed()
        }
        ValueStrategy::Enum { variant_count } => {
            let count = *variant_count;
            (0u8..count).prop_map(Value::Enum).boxed()
        }
        ValueStrategy::Struct { fields } => {
            if fields.is_empty() {
                return Just(Value::Struct(indexmap::IndexMap::new())).boxed();
            }
            // For struct, we build strategies for each field
            let pool = address_pool.to_vec();
            let field_specs: Vec<(String, ValueStrategy)> = fields.clone();
            let pool2 = pool.clone();
            prop::strategy::LazyJust::new(move || {
                let strats: Vec<(String, BoxedStrategy<Value>)> = field_specs
                    .iter()
                    .map(|(name, vs)| {
                        (name.clone(), value_strategy_from_descriptor(vs, &pool2))
                    })
                    .collect();
                // Build a vec of (name, value) strategies
                let name_strats: Vec<BoxedStrategy<(String, Value)>> = strats
                    .into_iter()
                    .map(|(name, s)| s.prop_map(move |v| (name.clone(), v)).boxed())
                    .collect();
                name_strats
                    .into_iter()
                    .collect::<Vec<_>>()
            })
            .prop_flat_map(|strats| {
                strats
                    .into_iter()
                    .fold(
                        Just(indexmap::IndexMap::new()).boxed(),
                        |acc, field_strat| {
                            (acc, field_strat)
                                .prop_map(|(mut map, (name, val))| {
                                    map.insert(name, val);
                                    map
                                })
                                .boxed()
                        },
                    )
            })
            .prop_map(Value::Struct)
            .boxed()
        }
        ValueStrategy::Tuple { elements } => {
            if elements.is_empty() {
                return Just(Value::Tuple(vec![])).boxed();
            }
            let pool = address_pool.to_vec();
            let elems = elements.clone();
            prop::strategy::LazyJust::new(move || {
                let strats: Vec<BoxedStrategy<Value>> = elems
                    .iter()
                    .map(|e| value_strategy_from_descriptor(e, &pool))
                    .collect();
                strats
            })
            .prop_flat_map(|strats| {
                strats
                    .into_iter()
                    .fold(Just(vec![]).boxed(), |acc, elem_strat| {
                        (acc, elem_strat)
                            .prop_map(|(mut v, val)| {
                                v.push(val);
                                v
                            })
                            .boxed()
                    })
            })
            .prop_map(Value::Tuple)
            .boxed()
        }
    }
}

// ─── Time Delta Strategy ────────────────────────────────────────

fn time_delta_strategy() -> BoxedStrategy<u32> {
    prop_oneof![
        3 => Just(0u32),
        2 => 1u32..3600,
        2 => 3600u32..86400,
        2 => 86400u32..604800,
        1 => 604800u32..2592000,
    ]
    .boxed()
}

fn msg_value_strategy(is_payable: bool) -> BoxedStrategy<U256> {
    if is_payable {
        prop_oneof![
            2 => Just(U256::ZERO),
            3 => (1u64..10_000_000_000_000_000_000u64).prop_map(U256::from),
        ]
        .boxed()
    } else {
        Just(U256::ZERO).boxed()
    }
}

// ─── Dynamic Transition Strategy ────────────────────────────────

/// Build a `BoxedStrategy<DynamicTransition>` from action descriptors.
pub fn dynamic_transition_strategy(
    actions: &[ActionDescriptor],
    actors: &[Address],
    address_pool: &[Address],
) -> BoxedStrategy<DynamicTransition> {
    assert!(!actions.is_empty(), "at least one action required");
    assert!(!actors.is_empty(), "at least one actor required");

    let branches: Vec<BoxedStrategy<DynamicTransition>> = actions
        .iter()
        .enumerate()
        .map(|(idx, action)| {
            let actor_pool = actors.to_vec();
            let addr_pool = address_pool.to_vec();
            let is_payable = action.is_payable;

            // Build param strategies
            let param_types: Vec<String> = action
                .params
                .iter()
                .map(|p| p.type_string.clone())
                .collect();

            let addr_pool2 = addr_pool.clone();
            (
                time_delta_strategy(),
                msg_value_strategy(is_payable),
                prop::sample::select(actor_pool),
                // Generate args as a Vec<Value>
                prop::strategy::LazyJust::new(move || {
                    let strats: Vec<BoxedStrategy<Value>> = param_types
                        .iter()
                        .map(|ts| value_strategy_for_type(ts, &addr_pool2))
                        .collect();
                    strats
                })
                .prop_flat_map(|strats| {
                    strats
                        .into_iter()
                        .fold(Just(vec![]).boxed(), |acc, s| {
                            (acc, s)
                                .prop_map(|(mut v, val)| {
                                    v.push(val);
                                    v
                                })
                                .boxed()
                        })
                }),
            )
                .prop_map(move |(time_delta_secs, msg_value, caller, args)| {
                    DynamicTransition {
                        action_index: idx,
                        time_delta_secs,
                        caller,
                        msg_value,
                        args,
                    }
                })
                .boxed()
        })
        .collect();

    proptest::strategy::Union::new(branches).boxed()
}

// ─── Runtime Dispatch ───────────────────────────────────────────

/// Execute a DynamicTransition against a World.
pub fn apply_transition(
    world: &mut World,
    harness_addr: Address,
    actions: &[ActionDescriptor],
    transition: &DynamicTransition,
) {
    // Advance time
    if transition.time_delta_secs > 0 {
        let ts = world.timestamp();
        world.warp(ts + U256::from(transition.time_delta_secs));
        let bn = world.block_number();
        world.roll(bn + U256::from(transition.time_delta_secs / 12 + 1));
    }

    let action = &actions[transition.action_index];

    // Reset assume_failed before the call
    world.ctx.vm_state.assume_failed = false;

    // Call the action function
    let result = world.call(
        transition.caller,
        harness_addr,
        action.selector,
        transition.args.clone(),
        transition.msg_value,
    );

    // If vm.assume(false) was called, skip this transition (don't record in trace)
    if world.ctx.vm_state.assume_failed {
        world.ctx.vm_state.assume_failed = false;
        return;
    }

    // Only record non-reverted transitions (reverted calls don't change state
    // and are pure noise for shrinking)
    let reverted = result.is_err();
    push_trace_entry(TraceEntry {
        action_name: action.name.clone(),
        caller_label: label_address(&transition.caller, world),
        args_summary: fmt_args(action, &transition.args),
        time_delta: transition.time_delta_secs,
        msg_value: transition.msg_value,
        reverted: result.as_ref().err().map(|e| format!("{}", e)),
    });
    if !reverted {
        push_transition(transition);
    }
}

/// Check all invariants against the current world state.
pub fn check_invariants(
    world: &mut World,
    harness_addr: Address,
    invariants: &[InvariantDescriptor],
) {
    let config = get_harness_config();
    for inv in invariants {
        let result = world.call_view(world.deployer, harness_addr, inv.selector, vec![]);
        if let Err(revert) = result {
            // Get the raw transitions for replay-based shrinking
            let transitions = snapshot_transitions();
            let num_actors = world.actors.len();

            // Run semantic post-shrink: try removing each transition
            let shrunk = semantic_shrink(&transitions, &config, num_actors, inv);

            // Build a trace report from the shrunk sequence
            let trace = replay_for_trace(&shrunk, &config, num_actors);
            let report = format_failure_report(&inv.name, &revert, &trace);
            panic!("{}", report);
        }
    }
}

/// Replay a sequence of transitions on a fresh world and check if the
/// given invariant still fails.
fn replay_fails(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
    num_actors: usize,
    invariant: &InvariantDescriptor,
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

    // Check if this specific invariant fails
    world
        .call_view(world.deployer, harness_addr, invariant.selector, vec![])
        .is_err()
}

/// Semantic post-shrink inspired by Echidna/recon-transpile shrinking.
///
/// Strategy:
/// 1. Remove transitions via re-execution (validation-based, no param adjustment)
/// 2. Convert transitions to no-ops: replace call with "do nothing" version
/// 3. Simplify parameter values to small constants
/// 4. Remove again (param simplification may unlock new deletions)
fn semantic_shrink(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
    num_actors: usize,
    invariant: &InvariantDescriptor,
) -> Vec<DynamicTransition> {
    let mut best = transitions.to_vec();

    // Round 1: Remove transitions (single sweep)
    shrink_remove(&mut best, config, num_actors, invariant);

    // Round 2: Simplify values
    shrink_values(&mut best, config, num_actors, invariant);

    // Round 3: Remove with index adjustment — when removing a transition of
    // action type A, decrement small uint args in other action types that
    // reference sequential indices (like txId after removing a propose).
    shrink_remove_with_adjust(&mut best, config, num_actors, invariant);

    best
}

/// Try removing each transition. Single forward sweep.
fn shrink_remove(
    best: &mut Vec<DynamicTransition>,
    config: &HarnessConfig,
    num_actors: usize,
    invariant: &InvariantDescriptor,
) {
    let mut i = 0;
    while i < best.len() {
        let candidate: Vec<_> = best
            .iter()
            .enumerate()
            .filter(|&(j, _)| j != i)
            .map(|(_, t)| t.clone())
            .collect();

        if replay_fails(&candidate, config, num_actors, invariant) {
            *best = candidate;
        } else {
            i += 1;
        }
    }
}

/// Remove transitions with index adjustment: when removing a transition of
/// action type A at position i, decrement all small uint args (< 1000) in
/// subsequent transitions of OTHER action types that are >= the count of
/// same-action-type transitions before i. This handles the common pattern
/// where action A creates sequential IDs and action B references them.
fn shrink_remove_with_adjust(
    best: &mut Vec<DynamicTransition>,
    config: &HarnessConfig,
    num_actors: usize,
    invariant: &InvariantDescriptor,
) {
    let mut i = 0;
    while i < best.len() {
        let removed_action = best[i].action_index;
        // Count same-action-type transitions before position i
        let seq_index = best[..i]
            .iter()
            .filter(|t| t.action_index == removed_action)
            .count();

        let adjusted: Vec<_> = best
            .iter()
            .enumerate()
            .filter(|&(j, _)| j != i)
            .map(|(_, t)| {
                let mut t = t.clone();
                if t.action_index != removed_action {
                    let action_desc = &config.actions[t.action_index];
                    for (arg_idx, arg) in t.args.iter_mut().enumerate() {
                        // Only adjust args that look like IDs (single-param actions
                        // or params with id/index-like names)
                        let param_name = action_desc
                            .params
                            .get(arg_idx)
                            .map(|p| p.name.as_str())
                            .unwrap_or("");
                        let is_id_like = action_desc.params.len() == 1
                            || param_name.contains("Id")
                            || param_name.contains("id")
                            || param_name.contains("index")
                            || param_name.contains("Index");
                        if !is_id_like {
                            continue;
                        }
                        if let Value::Uint { bits, val } = arg {
                            if *val >= U256::from(seq_index)
                                && *val > U256::ZERO
                                && *val < U256::from(1000u64)
                            {
                                *arg = Value::uint(*bits, *val - U256::from(1u64));
                            }
                        }
                    }
                }
                t
            })
            .collect();

        if replay_fails(&adjusted, config, num_actors, invariant) {
            *best = adjusted;
            // Don't increment — next element shifted down
        } else {
            i += 1;
        }
    }
}

/// Simplify parameter values, time deltas, and callers.
fn shrink_values(
    best: &mut Vec<DynamicTransition>,
    config: &HarnessConfig,
    num_actors: usize,
    invariant: &InvariantDescriptor,
) {
    for i in 0..best.len() {
        // Simplify each argument to smallest working value
        for arg_idx in 0..best[i].args.len() {
            let original = best[i].args[arg_idx].clone();
            let mut found = false;
            for try_val in 0u64..=10 {
                let small = match &original {
                    Value::Uint { bits, .. } => Value::uint(*bits, U256::from(try_val)),
                    Value::Int { bits, .. } => {
                        Value::int(*bits, I256::try_from(try_val as i64).unwrap())
                    }
                    _ => break,
                };
                if fmt_value(&small) == fmt_value(&original) {
                    continue;
                }
                best[i].args[arg_idx] = small;
                if replay_fails(best, config, num_actors, invariant) {
                    found = true;
                    break;
                }
            }
            if !found {
                best[i].args[arg_idx] = original;
            }
        }
        // Simplify time_delta to 0
        if best[i].time_delta_secs > 0 {
            let orig = best[i].time_delta_secs;
            best[i].time_delta_secs = 0;
            if !replay_fails(best, config, num_actors, invariant) {
                best[i].time_delta_secs = orig;
            }
        }
        // Simplify caller to actor[0]
        if best[i].caller != config.actors[0] {
            let orig = best[i].caller;
            best[i].caller = config.actors[0];
            if !replay_fails(best, config, num_actors, invariant) {
                best[i].caller = orig;
            }
        }
    }
}

/// Replay transitions on a fresh world and collect trace entries for reporting.
fn replay_for_trace(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
    num_actors: usize,
) -> Vec<TraceEntry> {
    let mut world = World::new(num_actors);
    let harness_addr = (config.deploy_fn)(&mut world);
    let mut trace = Vec::new();

    for t in transitions {
        if t.time_delta_secs > 0 {
            let ts = world.timestamp();
            world.warp(ts + U256::from(t.time_delta_secs));
            let bn = world.block_number();
            world.roll(bn + U256::from(t.time_delta_secs / 12 + 1));
        }

        let action = &config.actions[t.action_index];
        world.ctx.vm_state.assume_failed = false;
        let result = world.call(
            t.caller,
            harness_addr,
            action.selector,
            t.args.clone(),
            t.msg_value,
        );

        if world.ctx.vm_state.assume_failed {
            world.ctx.vm_state.assume_failed = false;
            continue;
        }

        trace.push(TraceEntry {
            action_name: action.name.clone(),
            caller_label: label_address(&t.caller, &world),
            args_summary: fmt_args(action, &t.args),
            time_delta: t.time_delta_secs,
            msg_value: t.msg_value,
            reverted: result.as_ref().err().map(|e| format!("{}", e)),
        });
    }

    trace
}

// ─── DynamicRefState ────────────────────────────────────────────

/// Reference state for runtime-driven fuzzing with precondition support.
#[derive(Debug, Clone)]
pub struct DynamicRefState {
    pub step_count: usize,
    pub actors: Vec<Address>,
    /// Track which actors have deposited (for withdraw preconditions etc.)
    pub has_balance: HashSet<Address>,
    /// Track per-action invocation counts.
    pub action_counts: HashMap<String, usize>,
}

impl DynamicRefState {
    pub fn new(actors: Vec<Address>) -> Self {
        Self {
            step_count: 0,
            actors,
            has_balance: HashSet::new(),
            action_counts: HashMap::new(),
        }
    }
}

// ─── Generic State Machine ──────────────────────────────────────

/// Configuration bundle for the generic state machine.
/// This must be set before the test runs (via `set_harness_config`).
pub struct HarnessConfig {
    pub actions: Vec<ActionDescriptor>,
    pub invariants: Vec<InvariantDescriptor>,
    pub actors: Vec<Address>,
    pub deploy_fn: Box<dyn Fn(&mut World) -> Address + Send + Sync>,
}

// Thread-local storage for harness config (proptest runs single-threaded).
// We use this to pass config into ReferenceStateMachine/StateMachineTest impls
// which have no way to receive constructor parameters.
std::thread_local! {
    static HARNESS_CONFIG: std::cell::RefCell<Option<std::sync::Arc<HarnessConfig>>> =
        const { std::cell::RefCell::new(None) };
}

/// Set the harness configuration for the current test.
pub fn set_harness_config(config: HarnessConfig) {
    let arc = std::sync::Arc::new(config);
    HARNESS_CONFIG.with(|cell| {
        *cell.borrow_mut() = Some(arc);
    });
}

fn get_harness_config() -> std::sync::Arc<HarnessConfig> {
    HARNESS_CONFIG.with(|cell| {
        cell.borrow()
            .as_ref()
            .expect("harness config not set — call set_harness_config() before running tests")
            .clone()
    })
}

// ─── ReferenceStateMachine impl ─────────────────────────────────

impl ReferenceStateMachine for DynamicRefState {
    type State = DynamicRefState;
    type Transition = DynamicTransition;

    fn init_state() -> BoxedStrategy<Self::State> {
        let config = get_harness_config();
        Just(DynamicRefState::new(config.actors.clone())).boxed()
    }

    fn transitions(state: &Self::State) -> BoxedStrategy<Self::Transition> {
        let config = get_harness_config();
        let address_pool = state.actors.clone();
        dynamic_transition_strategy(&config.actions, &state.actors, &address_pool)
    }

    fn apply(mut state: Self::State, transition: &Self::Transition) -> Self::State {
        let config = get_harness_config();
        let action_name = &config.actions[transition.action_index].name;

        // Track action counts
        *state
            .action_counts
            .entry(action_name.clone())
            .or_insert(0) += 1;

        // Generic balance tracking via naming conventions
        let name_lower = action_name.to_lowercase();
        if name_lower.contains("deposit")
            || name_lower.contains("stake")
            || name_lower.contains("supply")
        {
            state.has_balance.insert(transition.caller);
        }

        state.step_count += 1;
        state
    }

    fn preconditions(state: &Self::State, transition: &Self::Transition) -> bool {
        let config = get_harness_config();
        let action_name = &config.actions[transition.action_index].name;
        let name_lower = action_name.to_lowercase();

        // Precondition: withdraw/unstake/redeem requires prior deposit by caller
        if name_lower.contains("withdraw")
            || name_lower.contains("unstake")
            || name_lower.contains("redeem")
        {
            if !state.has_balance.contains(&transition.caller) {
                return false;
            }
        }

        true
    }
}

// ─── System Under Test ──────────────────────────────────────────

/// Generic system-under-test wrapper for runtime-driven fuzzing.
pub struct DynamicSut {
    pub world: std::cell::UnsafeCell<World>,
    pub harness_addr: Address,
}

// SAFETY: We only use UnsafeCell for interior mutability in check_invariants
// which uses snapshot/revert (no actual state change). Single-threaded proptest.
unsafe impl Sync for DynamicSut {}

impl StateMachineTest for DynamicSut {
    type SystemUnderTest = DynamicSut;
    type Reference = DynamicRefState;

    fn init_test(ref_state: &DynamicRefState) -> Self::SystemUnderTest {
        clear_call_trace();
        let config = get_harness_config();
        let mut world = World::new(ref_state.actors.len());
        let harness_addr = (config.deploy_fn)(&mut world);
        DynamicSut {
            world: std::cell::UnsafeCell::new(world),
            harness_addr,
        }
    }

    fn apply(mut state: DynamicSut, _ref: &DynamicRefState, transition: DynamicTransition) -> DynamicSut {
        let config = get_harness_config();
        let world = state.world.get_mut();
        apply_transition(world, state.harness_addr, &config.actions, &transition);
        state
    }

    fn check_invariants(state: &DynamicSut, _ref: &DynamicRefState) {
        let config = get_harness_config();
        // SAFETY: call_view uses snapshot/revert, leaving state unchanged.
        let world = unsafe { &mut *state.world.get() };
        check_invariants(world, state.harness_addr, &config.invariants);
    }
}

// ─── Helper: Build actors list ──────────────────────────────────

/// Build the standard actor address list (matching World::new).
pub fn build_actors(num_actors: usize) -> Vec<Address> {
    let mut actors = Vec::with_capacity(num_actors);
    for i in 0..num_actors {
        let mut bytes = [0u8; 20];
        bytes[0] = 0xAC;
        let idx_bytes = (i as u64).to_be_bytes();
        bytes[12..20].copy_from_slice(&idx_bytes);
        actors.push(Address::from(bytes));
    }
    actors
}

#[cfg(test)]
mod tests {
    use super::*;
    use sol_sym_engine::abi;

    #[test]
    fn test_build_actors() {
        let actors = build_actors(3);
        assert_eq!(actors.len(), 3);
        assert_eq!(actors[0].0[0], 0xAC);
        assert_eq!(actors[1].0[19], 1);
        assert_eq!(actors[2].0[19], 2);
    }

    #[test]
    fn test_value_strategy_uint256() {
        let pool = build_actors(2);
        let strat = value_strategy_for_type("uint256", &pool);
        // Just verify it generates values without panicking
        let mut runner = proptest::test_runner::TestRunner::default();
        for _ in 0..10 {
            let val = strat.new_tree(&mut runner).unwrap().current();
            match val {
                Value::Uint { .. } => {}
                other => panic!("expected Uint, got {:?}", other),
            }
        }
    }

    #[test]
    fn test_value_strategy_address() {
        let pool = build_actors(3);
        let strat = value_strategy_for_type("address", &pool);
        let mut runner = proptest::test_runner::TestRunner::default();
        for _ in 0..10 {
            let val = strat.new_tree(&mut runner).unwrap().current();
            match val {
                Value::Address(addr) => {
                    assert!(pool.contains(&addr));
                }
                other => panic!("expected Address, got {:?}", other),
            }
        }
    }

    #[test]
    fn test_value_strategy_bool() {
        let pool = build_actors(1);
        let strat = value_strategy_for_type("bool", &pool);
        let mut runner = proptest::test_runner::TestRunner::default();
        let val = strat.new_tree(&mut runner).unwrap().current();
        assert!(matches!(val, Value::Bool(_)));
    }

    #[test]
    fn test_value_strategy_int128() {
        let pool = build_actors(1);
        let strat = value_strategy_for_type("int128", &pool);
        let mut runner = proptest::test_runner::TestRunner::default();
        for _ in 0..10 {
            let val = strat.new_tree(&mut runner).unwrap().current();
            assert!(matches!(val, Value::Int { .. }));
        }
    }

    #[test]
    fn test_value_strategy_bytes32() {
        let pool = build_actors(1);
        let strat = value_strategy_for_type("bytes32", &pool);
        let mut runner = proptest::test_runner::TestRunner::default();
        let val = strat.new_tree(&mut runner).unwrap().current();
        assert!(matches!(val, Value::FixedBytes { size: 32, .. }));
    }

    #[test]
    fn test_value_strategy_string() {
        let pool = build_actors(1);
        let strat = value_strategy_for_type("string", &pool);
        let mut runner = proptest::test_runner::TestRunner::default();
        let val = strat.new_tree(&mut runner).unwrap().current();
        assert!(matches!(val, Value::String(_)));
    }

    #[test]
    fn test_value_strategy_dynamic_array() {
        let pool = build_actors(2);
        let strat = value_strategy_for_type("uint256[]", &pool);
        let mut runner = proptest::test_runner::TestRunner::default();
        let val = strat.new_tree(&mut runner).unwrap().current();
        assert!(matches!(val, Value::Array(_)));
    }

    #[test]
    fn test_dynamic_transition_strategy() {
        let actions = vec![
            ActionDescriptor {
                name: "doDeposit".into(),
                selector: abi::function_selector("doDeposit()"),
                params: vec![],
                is_payable: true,
            },
            ActionDescriptor {
                name: "doWithdraw".into(),
                selector: abi::function_selector("doWithdraw()"),
                params: vec![],
                is_payable: false,
            },
        ];
        let actors = build_actors(3);
        let addr_pool = actors.clone();

        let strat = dynamic_transition_strategy(&actions, &actors, &addr_pool);
        let mut runner = proptest::test_runner::TestRunner::default();
        for _ in 0..20 {
            let t = strat.new_tree(&mut runner).unwrap().current();
            assert!(t.action_index < 2);
            assert!(actors.contains(&t.caller));
            if t.action_index == 1 {
                // doWithdraw is not payable
                assert_eq!(t.msg_value, U256::ZERO);
            }
        }
    }

    #[test]
    fn test_dynamic_transition_strategy_with_params() {
        let actions = vec![ActionDescriptor {
            name: "doTransfer".into(),
            selector: abi::function_selector("doTransfer(address,uint256)"),
            params: vec![
                ParamDescriptor {
                    name: "to".into(),
                    type_string: "address".into(),
                },
                ParamDescriptor {
                    name: "amount".into(),
                    type_string: "uint256".into(),
                },
            ],
            is_payable: false,
        }];
        let actors = build_actors(2);
        let strat = dynamic_transition_strategy(&actions, &actors, &actors);
        let mut runner = proptest::test_runner::TestRunner::default();
        let t = strat.new_tree(&mut runner).unwrap().current();
        assert_eq!(t.action_index, 0);
        assert_eq!(t.args.len(), 2);
        assert!(matches!(t.args[0], Value::Address(_)));
        assert!(matches!(t.args[1], Value::Uint { .. }));
    }

    #[test]
    fn test_dynamic_ref_state_preconditions() {
        let actors = build_actors(2);
        let mut state = DynamicRefState::new(actors.clone());

        let actions = vec![
            ActionDescriptor {
                name: "doDeposit".into(),
                selector: [0; 4],
                params: vec![],
                is_payable: true,
            },
            ActionDescriptor {
                name: "doWithdraw".into(),
                selector: [0; 4],
                params: vec![],
                is_payable: false,
            },
        ];

        // Set up config for precondition checking
        set_harness_config(HarnessConfig {
            actions: actions.clone(),
            invariants: vec![],
            actors: actors.clone(),
            deploy_fn: Box::new(|_| Address::ZERO),
        });

        // Withdraw should fail precondition (no deposit yet)
        let withdraw = DynamicTransition {
            action_index: 1,
            time_delta_secs: 0,
            caller: actors[0],
            msg_value: U256::ZERO,
            args: vec![],
        };
        assert!(!DynamicRefState::preconditions(&state, &withdraw));

        // After deposit, apply updates state
        let deposit = DynamicTransition {
            action_index: 0,
            time_delta_secs: 0,
            caller: actors[0],
            msg_value: U256::from(1000u64),
            args: vec![],
        };
        state = DynamicRefState::apply(state, &deposit);
        assert!(state.has_balance.contains(&actors[0]));
        assert_eq!(state.step_count, 1);

        // Now withdraw should pass precondition
        assert!(DynamicRefState::preconditions(&state, &withdraw));

        // But not for actor[1] who hasn't deposited
        let withdraw_1 = DynamicTransition {
            action_index: 1,
            time_delta_secs: 0,
            caller: actors[1],
            msg_value: U256::ZERO,
            args: vec![],
        };
        assert!(!DynamicRefState::preconditions(&state, &withdraw_1));
    }

    #[test]
    fn test_apply_transition_time_advance() {
        let mut world = World::new(2);
        let harness_addr = Address::from([0x42; 20]);
        let actions = vec![ActionDescriptor {
            name: "doSomething".into(),
            selector: [0; 4],
            params: vec![],
            is_payable: false,
        }];

        let initial_ts = world.timestamp();
        let initial_bn = world.block_number();

        let t = DynamicTransition {
            action_index: 0,
            time_delta_secs: 3600,
            caller: world.actors[0],
            msg_value: U256::ZERO,
            args: vec![],
        };

        apply_transition(&mut world, harness_addr, &actions, &t);

        assert_eq!(
            world.timestamp(),
            initial_ts + U256::from(3600u32)
        );
        assert_eq!(
            world.block_number(),
            initial_bn + U256::from(3600u32 / 12 + 1)
        );
    }
}
