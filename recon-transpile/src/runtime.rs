//! Runtime-driven fuzzing: generic types, dispatch, and shrinking.
//!
//! Instead of generating per-harness Transition enums and match arms,
//! the runtime module provides generic `DynamicTransition` + descriptor
//! metadata. Generated fuzz.rs files only need to declare descriptors
//! and deploy functions — all dispatch/invariant/shrink logic lives here.

use std::collections::{HashMap, HashSet};
use std::fmt;

use alloy_primitives::{Address, I256, U256};
use sol_sym_engine::value::Value;
use sol_sym_engine::Revert;

use crate::world::World;

// ─── Call Trace (thread-local) ─────────────────────────────────

thread_local! {
    static CALL_TRACE: std::cell::RefCell<Vec<TraceEntry>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Stores actual DynamicTransition objects for replay-based post-shrink.
    static TRANSITION_LOG: std::cell::RefCell<Vec<DynamicTransition>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Stores actual parameter names+values logged by native actions via `FuzzRng::log()`.
    /// Cleared before each native action execution, read after for trace formatting.
    static NATIVE_PARAM_LOG: std::cell::RefCell<Vec<(String, String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Push a logged parameter from a native action (called by `FuzzRng::log()`).
pub fn push_native_param(name: String, value: String) {
    NATIVE_PARAM_LOG.with(|log| log.borrow_mut().push((name, value)));
}

/// Clear and return the native param log (called after native action executes).
fn take_native_param_log() -> Vec<(String, String)> {
    NATIVE_PARAM_LOG.with(|log| std::mem::take(&mut *log.borrow_mut()))
}

#[derive(Clone, Debug)]
struct TraceEntry {
    action_name: String,
    caller_label: String,
    args_summary: String,
    time_delta: u32,
    msg_value: U256,
    reverted: Option<String>,
    /// Sub-calls made by native actions (captured via World call logging).
    sub_calls: Vec<crate::world::LoggedCall>,
}

pub fn clear_call_trace() {
    CALL_TRACE.with(|t| t.borrow_mut().clear());
    TRANSITION_LOG.with(|t| t.borrow_mut().clear());
}

fn push_trace_entry(entry: TraceEntry) {
    CALL_TRACE.with(|t| t.borrow_mut().push(entry));
}

fn push_transition(transition: &DynamicTransition) {
    TRANSITION_LOG.with(|t| t.borrow_mut().push(transition.clone()));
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

pub fn fmt_args_from_params(params: &[ParamDescriptor], args: &[Value]) -> String {
    if args.is_empty() {
        return String::new();
    }
    let parts: Vec<String> = params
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

/// Format seconds into a human-readable duration string.
fn format_duration(secs: u64) -> String {
    if secs < 60 {
        format!("{}s", secs)
    } else if secs < 3600 {
        format!("{}m{}s", secs / 60, secs % 60)
    } else if secs < 86400 {
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        format!("{}h{}m", h, m)
    } else {
        let d = secs / 86400;
        let h = (secs % 86400) / 3600;
        format!("{}d{}h", d, h)
    }
}

fn format_failure_report(
    inv_name: &str,
    revert: &sol_sym_engine::errors::Revert,
    trace: &[TraceEntry],
    original_len: usize,
    shrunk_len: usize,
) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "\n[recon] {}(): failed!\u{1F4A5}\n",
        inv_name
    ));
    out.push_str(&format!("[recon] Revert: {}\n", revert));
    out.push_str(&format!(
        "[recon]   Call sequence, shrinking {}/{}:\n",
        shrunk_len, original_len
    ));
    let mut cumulative_secs = 0u64;
    for (i, entry) in trace.iter().enumerate() {
        // Show time travel as a separate line before the call
        if entry.time_delta > 0 {
            cumulative_secs += entry.time_delta as u64;
            out.push_str(&format!(
                "[recon]     \u{23f0} warp +{} (total: {})\n",
                format_duration(entry.time_delta as u64),
                format_duration(cumulative_secs),
            ));
        }
        let call_str = format!("{}({})", entry.action_name, entry.args_summary);
        let mut suffix = format!("from: {}", entry.caller_label);
        if entry.msg_value > U256::ZERO {
            suffix.push_str(&format!(" Value: {}", entry.msg_value));
        }
        let revert_marker = if entry.reverted.is_some() {
            " \u{2190} REVERTED"
        } else {
            ""
        };
        out.push_str(&format!(
            "[recon]     {}. {} {}{}\n",
            i + 1,
            call_str,
            suffix,
            revert_marker,
        ));
        // Show sub-calls made by native actions
        for sc in &entry.sub_calls {
            let target_label = sc.target_name.as_deref().unwrap_or("???");
            let sel_fallback = format!("{:02x}{:02x}{:02x}{:02x}", sc.selector[0], sc.selector[1], sc.selector[2], sc.selector[3]);
            let func_name = sc.func_sig.as_deref()
                .and_then(|s| s.split('(').next())
                .unwrap_or(&sel_fallback);
            let args_str = sc.decoded_args.join(", ");
            let revert_tag = if sc.reverted { " REVERTED" } else { "" };
            let value_tag = if sc.value > U256::ZERO { format!(" value={}", sc.value) } else { String::new() };
            out.push_str(&format!(
                "[recon]        -> {}.{}({}){}{}\n",
                target_label, func_name, args_str, value_tag, revert_tag,
            ));
        }
    }
    out
}

/// Format a final results summary (Echidna-style).
pub fn format_results_summary(config: &HarnessConfig, failed_invariants: &HashSet<String>) -> String {
    let mut out = String::new();
    out.push_str("\n[recon] Test results:\n");
    for inv in &config.invariants {
        if failed_invariants.contains(&inv.name) {
            out.push_str(&format!("[recon]   {}(): failed!\u{1F4A5}\n", inv.name));
        } else {
            out.push_str(&format!("[recon]   {}(): passing\n", inv.name));
        }
    }
    BEST_SCORES.with(|cell| {
        let map = cell.borrow();
        for opt in &config.optimizations {
            if let Some((score, _)) = map.get(&opt.name) {
                out.push_str(&format!("[recon]   {}(): max value: {}\n", opt.name, score));
            }
        }
    });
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

/// Action metadata parsed from a Solidity function signature string.
///
/// Replaces verbose `ActionDescriptor` + `Vec<ParamDescriptor>` declarations.
/// Parses `"supply(uint256,uint256,address)"` into name, selector, param types,
/// and auto-generates `ValueStrategy` for each parameter.
#[derive(Debug, Clone)]
pub struct ActionSpec {
    pub name: String,
    pub signature: String,
    pub selector: [u8; 4],
    pub param_types: Vec<String>,
    pub strategies: Vec<crate::strategies::ValueStrategy>,
    pub is_payable: bool,
}

impl ActionSpec {
    /// Parse a Solidity function signature into an `ActionSpec`.
    ///
    /// ```ignore
    /// let spec = ActionSpec::from_signature("supply(uint256,uint256,address)");
    /// assert_eq!(spec.name, "supply");
    /// assert_eq!(spec.param_types.len(), 3);
    /// ```
    pub fn from_signature(sig: &str) -> Self {
        let paren = sig.find('(').unwrap_or(sig.len());
        let name = sig[..paren].to_string();
        let selector = sol_sym_engine::abi::function_selector(sig);

        let mut param_types = Vec::new();
        if paren < sig.len() {
            let inner = &sig[paren + 1..sig.len() - 1];
            if !inner.is_empty() {
                // Handle nested parens (tuples) by tracking depth
                let mut depth = 0;
                let mut start = 0;
                for (i, c) in inner.char_indices() {
                    match c {
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        ',' if depth == 0 => {
                            param_types.push(inner[start..i].trim().to_string());
                            start = i + 1;
                        }
                        _ => {}
                    }
                }
                param_types.push(inner[start..].trim().to_string());
            }
        }

        let strategies = param_types
            .iter()
            .map(|t| crate::strategies::strategy_for_type(t))
            .collect();

        ActionSpec {
            name,
            signature: sig.to_string(),
            selector,
            param_types,
            strategies,
            is_payable: false,
        }
    }

    /// Mark this action as payable (generates non-zero msg.value).
    pub fn payable(mut self) -> Self {
        self.is_payable = true;
        self
    }

    /// Convert to an `ActionDescriptor` for use with existing runtime dispatch.
    pub fn to_descriptor(&self) -> ActionDescriptor {
        ActionDescriptor {
            name: self.name.clone(),
            selector: self.selector,
            params: self
                .param_types
                .iter()
                .enumerate()
                .map(|(i, t)| ParamDescriptor {
                    name: format!("p{}", i),
                    type_string: t.clone(),
                })
                .collect(),
            is_payable: self.is_payable,
        }
    }
}

impl From<ActionDescriptor> for ActionSpec {
    fn from(d: ActionDescriptor) -> Self {
        let param_types: Vec<String> = d.params.iter().map(|p| p.type_string.clone()).collect();
        let strategies = param_types
            .iter()
            .map(|t| crate::strategies::strategy_for_type(t))
            .collect();
        let sig = format!("{}({})", d.name, param_types.join(","));
        ActionSpec {
            name: d.name,
            signature: sig,
            selector: d.selector,
            param_types,
            strategies,
            is_payable: d.is_payable,
        }
    }
}

/// Metadata describing one invariant to check.
#[derive(Debug, Clone)]
pub struct InvariantDescriptor {
    pub name: String,
    pub selector: [u8; 4],
}

/// Metadata describing an optimization target (fitness function).
/// The harness exposes a view function returning uint256.
/// The fuzzer tries to MAXIMIZE this value across all sequences.
#[derive(Debug, Clone)]
pub struct OptimizationDescriptor {
    pub name: String,
    pub selector: [u8; 4],
}

// ─── Invariant Violation ─────────────────────────────────────────

/// Result of an invariant violation (returned instead of panicking).
pub struct InvariantViolation {
    pub invariant_name: String,
    pub report: String,
    pub regression_code: String,
    pub sol_poc: String,
    pub shrunk_transitions: Vec<DynamicTransition>,
    pub value_flow: String,
    pub causal_chain: String,
}

// ─── DynamicTransition ──────────────────────────────────────────

/// A single fuzzed transition — generic, works for any harness.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DynamicTransition {
    pub action_index: usize,
    pub time_delta_secs: u32,
    /// Independent block delta (not derived from time_delta_secs).
    #[serde(default)]
    pub block_delta: u32,
    pub caller: Address,
    pub msg_value: U256,
    pub args: Vec<Value>,
    /// Actual resolved parameters logged by native actions via `FuzzRng::log()`.
    /// Populated after execution; used for readable repro traces and PoC generation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resolved_args: Vec<(String, String)>,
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

// ─── Runtime Dispatch ───────────────────────────────────────────

/// Outcome of executing a single transition.
#[derive(Clone, Debug)]
pub enum TransitionOutcome {
    /// Call succeeded; `return_data` is the raw ABI-encoded return bytes.
    Success { return_data: Vec<u8> },
    /// Call reverted; `selector` is the first 4 bytes of revert data.
    Reverted { selector: [u8; 4], data: Vec<u8> },
    /// vm.assume(false) was called — transition should be skipped.
    AssumeSkipped,
}

/// Execute a DynamicTransition against a World.
/// Returns a `TransitionOutcome` describing what happened.
/// Dictionary harvesting of return/revert data is left to the caller.
pub fn apply_transition(
    world: &mut World,
    harness_addr: Address,
    actions: &[ActionDescriptor],
    transition: &mut DynamicTransition,
) -> TransitionOutcome {
    let config = get_harness_config();
    apply_transition_inner(world, harness_addr, actions, transition, &config)
}

/// Hot-path variant that takes config directly, avoiding thread-local lookup per call.
pub fn apply_transition_with_config(
    world: &mut World,
    harness_addr: Address,
    actions: &[ActionDescriptor],
    transition: &mut DynamicTransition,
    config: &std::sync::Arc<HarnessConfig>,
) -> TransitionOutcome {
    apply_transition_inner(world, harness_addr, actions, transition, config)
}

fn apply_transition_inner(
    world: &mut World,
    harness_addr: Address,
    actions: &[ActionDescriptor],
    transition: &mut DynamicTransition,
    config: &std::sync::Arc<HarnessConfig>,
) -> TransitionOutcome {

    // Advance time and blocks independently
    if transition.time_delta_secs > 0 {
        let ts = world.timestamp();
        world.warp(ts + U256::from(transition.time_delta_secs));
    }
    if transition.block_delta > 0 {
        let bn = world.block_number();
        world.roll(bn + U256::from(transition.block_delta));
    }

    // Reset assume_failed before the call
    world.ctx.vm_state.assume_failed = false;

    let num_regular = actions.len();
    let is_native = transition.action_index >= num_regular;

    // ── Ctx-based action fast path ──
    // If this action has a ctx_action_fn, it handles its own dispatch, reverts, etc.
    if let Some(Some(ref ctx_fn)) = config.ctx_actions.get(transition.action_index) {
        // Call global before hook (ctx actions still participate in global hooks)
        if let Some(ref hook) = config.native_before_hook {
            hook(world, transition);
        }

        let ctx_result = ctx_fn(world, transition, harness_addr);

        // Write dispatched_args back to transition for regression codegen
        if let Some(args) = ctx_result.dispatched_args {
            transition.args = args;
        }
        // Write resolved_args for trace display
        if !ctx_result.resolved_args.is_empty() {
            transition.resolved_args = ctx_result.resolved_args;
        }

        // Call global after hook
        if let Some(ref hook) = config.native_after_hook {
            hook(world, transition);
        }

        // Check vm.assume(false)
        if world.ctx.vm_state.assume_failed {
            world.ctx.vm_state.assume_failed = false;
            return TransitionOutcome::AssumeSkipped;
        }

        // Harvest dictionary from all sub-call results
        for sub in &ctx_result.sub_calls {
            if sub.success {
                crate::dictionary::harvest_return_data(&sub.data);
            } else {
                crate::dictionary::harvest_revert_data(&sub.data);
            }
        }

        // Also harvest args
        for arg in &transition.args {
            crate::dictionary::harvest_value(arg);
        }

        // Determine action name for trace
        let action_name = if transition.action_index < num_regular {
            actions[transition.action_index].name.clone()
        } else {
            let native_idx = transition.action_index - num_regular;
            config.native_actions.get(native_idx)
                .map(|n| n.name.clone())
                .unwrap_or_else(|| format!("ctx_action[{}]", transition.action_index))
        };

        // Build args summary
        let args_summary = if !transition.resolved_args.is_empty() {
            transition.resolved_args.iter()
                .map(|(k, v)| format!("{}={}", k, v))
                .collect::<Vec<_>>().join(", ")
        } else if transition.action_index < num_regular {
            let action = &actions[transition.action_index];
            fmt_args(action, &transition.args)
        } else {
            String::new()
        };

        // Determine outcome from last sub-call
        let outcome = if let Some(last) = ctx_result.sub_calls.last() {
            if last.success {
                TransitionOutcome::Success { return_data: last.data.clone() }
            } else {
                let data = &last.data;
                let selector = if data.len() >= 4 {
                    [data[0], data[1], data[2], data[3]]
                } else {
                    [0u8; 4]
                };
                TransitionOutcome::Reverted { selector, data: data.clone() }
            }
        } else {
            TransitionOutcome::Success { return_data: vec![] }
        };

        let reverted = matches!(&outcome, TransitionOutcome::Reverted { .. });
        push_trace_entry(TraceEntry {
            action_name,
            caller_label: label_address(&transition.caller, world),
            args_summary,
            time_delta: transition.time_delta_secs,
            msg_value: transition.msg_value,
            reverted: if reverted { Some("reverted".into()) } else { None },
            sub_calls: vec![],
        });
        if !reverted {
            push_transition(transition);
        }

        return outcome;
    }

    // Call before hook if configured
    if let Some(hook_sel) = config.before_hook {
        let target = config.dispatch_target.as_ref().map(|f| f(world)).unwrap_or(harness_addr);
        let _ = world.call(
            transition.caller,
            target,
            hook_sel,
            vec![],
            U256::ZERO,
        );
    }

    // Call native before hook if configured (can mutate transition args)
    if let Some(ref hook) = config.native_before_hook {
        hook(world, transition);
    }


    // Dispatch the action
    let (action_name, result) = if is_native {
        // Native action — run Rust closure
        let native_idx = transition.action_index - num_regular;
        let native = &config.native_actions[native_idx];
        // Clear param log so FuzzRng::log() calls are captured fresh
        take_native_param_log();
        (native.execute)(world, transition);
        // Capture resolved params from FuzzRng::log() onto the transition
        let logged = take_native_param_log();
        if !logged.is_empty() {
            transition.resolved_args = logged;
        }
        (native.name.clone(), Ok(vec![]))
    } else {
        // Regular action — call contract
        let action = &actions[transition.action_index];
        let target = config.dispatch_target.as_ref().map(|f| f(world)).unwrap_or(harness_addr);
        let r = world.call(
            transition.caller,
            target,
            action.selector,
            transition.args.clone(),
            transition.msg_value,
        );
        (action.name.clone(), r)
    };

    // Also harvest the transition's args (they may come from successful sequences)
    for arg in &transition.args {
        crate::dictionary::harvest_value(arg);
    }

    // Call after hook if configured (even on revert)
    if let Some(hook_sel) = config.after_hook {
        let target = config.dispatch_target.as_ref().map(|f| f(world)).unwrap_or(harness_addr);
        let _ = world.call(
            transition.caller,
            target,
            hook_sel,
            vec![],
            U256::ZERO,
        );
    }

    // Call native after hook if configured
    if let Some(ref hook) = config.native_after_hook {
        hook(world, transition);
    }

    // If vm.assume(false) was called, skip this transition (don't record in trace)
    if world.ctx.vm_state.assume_failed {
        world.ctx.vm_state.assume_failed = false;
        return TransitionOutcome::AssumeSkipped;
    }

    // For regular actions, check allowed_reverts and must_succeed
    if !is_native {
        let action = &actions[transition.action_index];
        if let Err(ref revert_err) = result {
            let allowed = config
                .allowed_reverts
                .get(transition.action_index)
                .cloned()
                .unwrap_or_default();
            let revert_data = revert_err.to_bytes();
            if revert_data.len() >= 4 {
                let sel = [revert_data[0], revert_data[1], revert_data[2], revert_data[3]];

                // Always catch assert(false) as a genuine bug, regardless of allowed_reverts.
                // Panic(uint256) selector = 0x4e487b71, assertion failure code = 1
                const PANIC_SEL: [u8; 4] = [0x4e, 0x48, 0x7b, 0x71];
                if sel == PANIC_SEL && revert_data.len() >= 36 {
                    // Decode the uint256 panic code (last byte of the 32-byte word)
                    let panic_code = revert_data[35];
                    if panic_code == 0x01 {
                        push_trace_entry(TraceEntry {
                            action_name: action.name.clone(),
                            caller_label: label_address(&transition.caller, world),
                            args_summary: fmt_args(action, &transition.args),
                            time_delta: transition.time_delta_secs,
                            msg_value: transition.msg_value,
                            reverted: Some(format!("{}", revert_err)),
                            sub_calls: vec![],
                        });
                        push_transition(transition);
                        panic!(
                            "[recon] BUG: assert(false) in {}(): Panic(1) — assertion failure",
                            action.name,
                        );
                    }
                }

                // If allowed_reverts is provided, check against the whitelist
                if !allowed.is_empty() && !allowed.iter().any(|m| m.matches(&revert_data)) {
                    push_trace_entry(TraceEntry {
                        action_name: action.name.clone(),
                        caller_label: label_address(&transition.caller, world),
                        args_summary: fmt_args(action, &transition.args),
                        time_delta: transition.time_delta_secs,
                        msg_value: transition.msg_value,
                        reverted: Some(format!("{}", revert_err)),
                        sub_calls: vec![],
                    });
                    push_transition(transition);
                    panic!(
                        "[recon] Unexpected revert in {}(): selector {:02x}{:02x}{:02x}{:02x} not in allowed list",
                        action.name, sel[0], sel[1], sel[2], sel[3]
                    );
                }
            }

            // Check must_succeed predicates
            if let Some(Some(ref predicate)) = config.must_succeed_predicates.get(transition.action_index) {
                if predicate(world, transition) {
                    push_trace_entry(TraceEntry {
                        action_name: action.name.clone(),
                        caller_label: label_address(&transition.caller, world),
                        args_summary: fmt_args(action, &transition.args),
                        time_delta: transition.time_delta_secs,
                        msg_value: transition.msg_value,
                        reverted: Some(format!("{}", revert_err)),
                        sub_calls: vec![],
                    });
                    push_transition(transition);
                    panic!(
                        "[recon] BUG: {}() reverted but must_succeed predicate returned true: {}",
                        action.name, revert_err,
                    );
                }
            }
        }
    }

    // Build args summary for trace
    let args_summary = if is_native {
        // Use resolved_args (populated from FuzzRng::log()) if available
        if !transition.resolved_args.is_empty() {
            transition.resolved_args.iter().map(|(k, v)| format!("{}={}", k, v)).collect::<Vec<_>>().join(", ")
        } else {
            let native_idx = transition.action_index - num_regular;
            let native = &config.native_actions[native_idx];
            fmt_args_from_params(&native.params, &transition.args)
        }
    } else {
        let action = &actions[transition.action_index];
        fmt_args(action, &transition.args)
    };

    // Record trace
    let reverted = result.is_err();
    push_trace_entry(TraceEntry {
        action_name: action_name,
        caller_label: label_address(&transition.caller, world),
        args_summary,
        time_delta: transition.time_delta_secs,
        msg_value: transition.msg_value,
        reverted: result.as_ref().err().map(|e| format!("{}", e)),
        sub_calls: vec![],
    });
    if !reverted {
        push_transition(transition);
    }

    // Return structured outcome
    match result {
        Ok(data) => TransitionOutcome::Success { return_data: data },
        Err(revert_err) => {
            let bytes = revert_err.to_bytes();
            let selector = if bytes.len() >= 4 {
                [bytes[0], bytes[1], bytes[2], bytes[3]]
            } else {
                [0u8; 4]
            };
            TransitionOutcome::Reverted { selector, data: bytes }
        }
    }
}

/// Check all invariants against the current world state.
/// Returns `Err(InvariantViolation)` on the first failing invariant instead of panicking.
/// Like `check_invariants` but skips invariants already found (avoids re-shrinking).
pub fn check_invariants_filtered(
    world: &mut World,
    harness_addr: Address,
    invariants: &[InvariantDescriptor],
    config: &HarnessConfig,
    skip: &HashSet<String>,
) -> Result<(), InvariantViolation> {
    check_invariants_inner(world, harness_addr, invariants, config, Some(skip))
}

pub fn check_invariants(
    world: &mut World,
    harness_addr: Address,
    invariants: &[InvariantDescriptor],
    config: &HarnessConfig,
) -> Result<(), InvariantViolation> {
    check_invariants_inner(world, harness_addr, invariants, config, None)
}

fn check_invariants_inner(
    world: &mut World,
    harness_addr: Address,
    invariants: &[InvariantDescriptor],
    config: &HarnessConfig,
    skip: Option<&HashSet<String>>,
) -> Result<(), InvariantViolation> {
    for inv in invariants {
        if let Some(skip_set) = skip {
            if skip_set.contains(&inv.name) {
                continue;
            }
        }
        let result = world.call_view(world.deployer, harness_addr, inv.selector, vec![]);
        if let Err(revert) = result {
            // Get the raw transitions for replay-based shrinking
            let transitions = snapshot_transitions();
            let original_len = transitions.len();
            let num_actors = world.actors.len();

            // Run semantic post-shrink: try removing each transition
            let shrunk = semantic_shrink(&transitions, config, num_actors, inv);

            // Build a trace report from the shrunk sequence
            let trace = replay_for_trace(&shrunk, config, num_actors);
            let report = format_failure_report(&inv.name, &revert, &trace, original_len, shrunk.len());

            // Generate value flow report
            let value_flow = crate::regression::generate_value_flow_report(
                &shrunk, config, num_actors,
            );

            // Generate regression test
            let regression_name = format!("regression_{}", inv.name);
            let regression_code = crate::regression::generate_regression_test(
                &shrunk, config, &inv.name, &regression_name,
            );
            eprintln!("\n{}", value_flow);

            // Causal chain analysis
            let causal_chain = if shrunk.len() > 1 {
                let causal = crate::speculative::identify_causal_chain(
                    &shrunk, config, inv, num_actors,
                );
                let causal_report = crate::speculative::format_causal_report(
                    &shrunk, &causal, config,
                );
                eprintln!("{}", causal_report);
                causal_report
            } else {
                String::new()
            };

            // Generate Solidity PoC
            let sol_poc = crate::regression::generate_solidity_poc(
                &shrunk, config, &inv.name,
            );

            eprintln!("[recon] Regression test ({} steps):", shrunk.len());
            eprintln!("{}", regression_code);
            eprintln!("[recon] Solidity PoC (Foundry):");
            eprintln!("{}", sol_poc);

            return Err(InvariantViolation {
                invariant_name: inv.name.clone(),
                report,
                regression_code,
                sol_poc,
                shrunk_transitions: shrunk,
                value_flow,
                causal_chain,
            });
        }
    }

    // Check native Rust invariants
    for native_inv in &config.native_invariants {
        if let Some(skip_set) = skip {
            if skip_set.contains(&native_inv.name) {
                continue;
            }
        }
        if let Err(err_msg) = (native_inv.check)(world) {
            let revert = Revert::error(&err_msg);
            let transitions = snapshot_transitions();
            let original_len = transitions.len();
            let num_actors = world.actors.len();

            // Create a temporary InvariantDescriptor for shrinking (uses a dummy selector)
            let dummy_inv = InvariantDescriptor {
                name: native_inv.name.clone(),
                selector: [0; 4],
            };

            // For native invariants, we do a custom shrink that replays and re-checks
            let shrunk = semantic_shrink_native(&transitions, config, num_actors, &native_inv.check);

            let trace = replay_for_trace(&shrunk, config, num_actors);
            let report = format_failure_report(&native_inv.name, &revert, &trace, original_len, shrunk.len());

            let value_flow = crate::regression::generate_value_flow_report(
                &shrunk, config, num_actors,
            );
            let regression_name = format!("regression_{}", native_inv.name);
            let regression_code = crate::regression::generate_regression_test(
                &shrunk, config, &native_inv.name, &regression_name,
            );
            eprintln!("\n{}", value_flow);

            let causal_chain = if shrunk.len() > 1 {
                let causal = crate::speculative::identify_causal_chain(
                    &shrunk, config, &dummy_inv, num_actors,
                );
                let causal_report = crate::speculative::format_causal_report(
                    &shrunk, &causal, config,
                );
                eprintln!("{}", causal_report);
                causal_report
            } else {
                String::new()
            };

            let sol_poc = crate::regression::generate_solidity_poc(
                &shrunk, config, &native_inv.name,
            );
            eprintln!("[recon] Regression test ({} steps):", shrunk.len());
            eprintln!("{}", regression_code);
            eprintln!("[recon] Solidity PoC (Foundry):");
            eprintln!("{}", sol_poc);

            return Err(InvariantViolation {
                invariant_name: native_inv.name.clone(),
                report,
                regression_code,
                sol_poc,
                shrunk_transitions: shrunk,
                value_flow,
                causal_chain,
            });
        }
    }

    Ok(())
}

// ─── Optimization Mode ──────────────────────────────────────────

thread_local! {
    static BEST_SCORES: std::cell::RefCell<HashMap<String, (U256, Vec<DynamicTransition>)>> =
        std::cell::RefCell::new(HashMap::new());
}

/// Read the current optimization score from the harness.
fn read_optimization_score(
    world: &mut World,
    harness_addr: Address,
    opt: &OptimizationDescriptor,
) -> Option<U256> {
    let result = world.call_view(world.deployer, harness_addr, opt.selector, vec![]);
    match result {
        Ok(bytes) => {
            if bytes.len() >= 32 {
                let start = bytes.len() - 32;
                let mut buf = [0u8; 32];
                buf.copy_from_slice(&bytes[start..start + 32]);
                Some(U256::from_be_bytes(buf))
            } else {
                None
            }
        }
        Err(_) => None,
    }
}

/// Check optimization targets and update best scores.
pub fn check_optimizations(
    world: &mut World,
    harness_addr: Address,
    optimizations: &[OptimizationDescriptor],
) {
    if optimizations.is_empty() {
        return;
    }
    let transitions = snapshot_transitions();
    for opt in optimizations {
        if let Some(score) = read_optimization_score(world, harness_addr, opt) {
            BEST_SCORES.with(|cell| {
                let mut map = cell.borrow_mut();
                let entry = map.entry(opt.name.clone()).or_insert((U256::ZERO, vec![]));
                if score > entry.0 {
                    entry.0 = score;
                    entry.1 = transitions.clone();
                }
            });
        }
    }
}

/// Report optimization results at the end of the test run.
pub fn report_optimization_results(config: &HarnessConfig, num_actors: usize) {
    if config.optimizations.is_empty() {
        return;
    }
    BEST_SCORES.with(|cell| {
        let map = cell.borrow();
        for opt in &config.optimizations {
            if let Some((best_score, best_transitions)) = map.get(&opt.name) {
                let trace = replay_for_trace(best_transitions, config, num_actors);
                eprintln!("\n[recon] OPTIMIZATION: {}()", opt.name);
                eprintln!("[recon] Best score: {}", best_score);
                eprintln!(
                    "[recon] Achieving sequence ({} call{}):",
                    trace.len(),
                    if trace.len() == 1 { "" } else { "s" }
                );
                for (i, entry) in trace.iter().enumerate() {
                    let call_str = format!("{}({})", entry.action_name, entry.args_summary);
                    let mut suffix = format!("caller={}", entry.caller_label);
                    if entry.msg_value > U256::ZERO {
                        suffix.push_str(&format!("  value={}", entry.msg_value));
                    }
                    if entry.time_delta > 0 {
                        suffix.push_str(&format!("  dt={}s", entry.time_delta));
                    }
                    eprintln!("[recon]   {}. {:<40} {}", i + 1, call_str, suffix);
                    for sc in &entry.sub_calls {
                        let target_label = sc.target_name.as_deref().unwrap_or("???");
                        let sel_fallback = format!("{:02x}{:02x}{:02x}{:02x}", sc.selector[0], sc.selector[1], sc.selector[2], sc.selector[3]);
                        let func_name = sc.func_sig.as_deref()
                            .and_then(|s| s.split('(').next())
                            .unwrap_or(&sel_fallback);
                        let args_str = sc.decoded_args.join(", ");
                        let revert_tag = if sc.reverted { " REVERTED" } else { "" };
                        eprintln!("[recon]      -> {}.{}({}){}", target_label, func_name, args_str, revert_tag);
                    }
                }
            }
        }
    });
}

/// Clear best scores (call before test run).
pub fn clear_optimization_scores() {
    BEST_SCORES.with(|cell| cell.borrow_mut().clear());
}

/// Get the best score for a named optimization target.
pub fn get_best_score(name: &str) -> Option<U256> {
    BEST_SCORES.with(|cell| cell.borrow().get(name).map(|(s, _)| *s))
}

/// Get the best score and achieving transitions for a named optimization target.
pub fn get_best_score_and_transitions(name: &str) -> Option<(U256, Vec<DynamicTransition>)> {
    BEST_SCORES.with(|cell| cell.borrow().get(name).cloned())
}

// ─── Replay & Shrink ────────────────────────────────────────────

/// Cached genesis world for shrinking — deploy once, snapshot, revert for each replay.
struct ShrinkGenesis {
    world: World,
    harness_addr: Address,
    snapshot_id: usize,
}

impl ShrinkGenesis {
    fn new(config: &HarnessConfig, num_actors: usize) -> Self {
        let mut world = World::new(num_actors);
        let harness_addr = (config.deploy_fn)(&mut world);
        let snapshot_id = world.snapshot();
        ShrinkGenesis { world, harness_addr, snapshot_id }
    }

    /// Get a fresh world reverted to genesis (no re-deploy).
    fn fresh_world(&mut self) -> (&mut World, Address) {
        self.world.revert_to(self.snapshot_id);
        (&mut self.world, self.harness_addr)
    }
}

/// Replay a sequence of transitions on a fresh world and check if the
/// given invariant still fails.
fn replay_fails_with_genesis(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
    genesis: &mut ShrinkGenesis,
    invariant: &InvariantDescriptor,
) -> bool {
    let (world, harness_addr) = genesis.fresh_world();

    for t in transitions {
        if t.time_delta_secs > 0 {
            let ts = world.timestamp();
            world.warp(ts + U256::from(t.time_delta_secs));
        }
        if t.block_delta > 0 {
            let bn = world.block_number();
            world.roll(bn + U256::from(t.block_delta));
        }

        world.ctx.vm_state.assume_failed = false;
        let num_regular = config.actions.len();
        if t.action_index >= num_regular {
            let native_idx = t.action_index - num_regular;
            if native_idx < config.native_actions.len() {
                (config.native_actions[native_idx].execute)(world, t);
            }
        } else {
            let action = &config.actions[t.action_index];
            let _ = world.call(
                t.caller,
                harness_addr,
                action.selector,
                t.args.clone(),
                t.msg_value,
            );
        }
        if world.ctx.vm_state.assume_failed {
            world.ctx.vm_state.assume_failed = false;
        }
    }

    world
        .call_view(world.deployer, harness_addr, invariant.selector, vec![])
        .is_err()
}

/// Semantic post-shrink with 6-phase delta debugging.
///
/// Phase 0: Noop detection — batch-remove transitions that revert or cause no state change.
/// Phase 1: Delta-debugging binary removal (ddmin) — O(n log n) convergence.
/// Phase 2: Duplicate action collapse — consecutive same-action transitions keep only one.
/// Phase 3: Value simplification — try small constants for each param.
/// Phase 4: Index-adjusted removal — handle sequential ID patterns.
/// Phase 5: Final ddmin pass — value simplification may unlock further removals.
pub fn semantic_shrink(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
    num_actors: usize,
    invariant: &InvariantDescriptor,
) -> Vec<DynamicTransition> {
    let mut best = transitions.to_vec();
    let mut genesis = ShrinkGenesis::new(config, num_actors);

    // Phase 0: Noop detection
    shrink_noops(&mut best, config, &mut genesis, invariant);
    // Phase 1: Delta-debugging binary removal
    shrink_ddmin(&mut best, config, &mut genesis, invariant);
    // Phase 2: Duplicate action collapse
    shrink_duplicate_collapse(&mut best, config, &mut genesis, invariant);
    // Phase 3: Call-to-delay conversion (replace actions with time-only noops)
    shrink_call_to_delay(&mut best, config, &mut genesis, invariant);
    // Phase 4: Value + sender + time/block simplification
    shrink_values(&mut best, config, &mut genesis, invariant);
    // Phase 5: Index-adjusted removal
    shrink_remove_with_adjust(&mut best, config, &mut genesis, invariant);
    // Phase 6: Final ddmin pass (value simplification may unlock further removals)
    shrink_ddmin(&mut best, config, &mut genesis, invariant);

    best
}

/// Semantic shrink for native invariants: try removing each transition one by one.
pub fn semantic_shrink_native(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
    num_actors: usize,
    check: &NativeInvariantFn,
) -> Vec<DynamicTransition> {
    let mut best = transitions.to_vec();
    let mut genesis = ShrinkGenesis::new(config, num_actors);

    // Simple backward removal: try removing each transition from the end
    let mut i = best.len();
    while i > 0 {
        i -= 1;
        let mut candidate = best.clone();
        candidate.remove(i);
        if candidate.is_empty() {
            continue;
        }
        // Replay WITH hooks so ghost state is properly rebuilt
        let (world, harness_addr) = genesis.fresh_world();
        // Reset thread-local state so ghost variables start fresh
        if let Some(ref reset_fn) = config.state_reset_fn {
            reset_fn(world);
        }
        for t in &candidate {
            let mut t_mut = t.clone();
            apply_transition(world, harness_addr, &config.actions, &mut t_mut);
        }
        if (check)(world).is_err() {
            best = candidate;
            // Don't decrement i — next iteration checks same index (now different transition)
        }
    }

    best
}

/// Apply transition without hooks/tracing (for shrinking only).
#[allow(dead_code)]
fn apply_transition_for_shrink(
    world: &mut World,
    harness_addr: Address,
    actions: &[ActionDescriptor],
    transition: &DynamicTransition,
) {
    let config = get_harness_config();
    if transition.time_delta_secs > 0 {
        let ts = world.timestamp();
        world.warp(ts + U256::from(transition.time_delta_secs));
    }
    if transition.block_delta > 0 {
        let bn = world.block_number();
        world.roll(bn + U256::from(transition.block_delta));
    }
    world.ctx.vm_state.assume_failed = false;

    let num_regular = actions.len();
    if transition.action_index >= num_regular {
        // Native action — run via closure
        let native_idx = transition.action_index - num_regular;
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
}

/// Snapshot all handler storage for noop detection.
fn snapshot_all_storage(world: &World) -> HashMap<Address, Option<serde_json::Value>> {
    let reg = world.registry.borrow();
    let mut result = HashMap::new();
    for (addr, handler) in &reg.handlers {
        result.insert(*addr, handler.serialize_storage());
    }
    result
}

/// Phase 0: Detect and batch-remove noop transitions (reverts or no state change).
fn shrink_noops(
    best: &mut Vec<DynamicTransition>,
    config: &HarnessConfig,
    genesis: &mut ShrinkGenesis,
    invariant: &InvariantDescriptor,
) {
    // Use a fresh world from genesis for noop detection (separate from genesis used for replay)
    let (world, harness_addr) = genesis.fresh_world();
    let noop_harness_addr = harness_addr;
    let noop_snap = world.snapshot();
    world.revert_to(noop_snap);
    let mut noop_indices = Vec::new();

    for (i, t) in best.iter().enumerate() {
        if t.time_delta_secs > 0 {
            let ts = world.timestamp();
            world.warp(ts + U256::from(t.time_delta_secs));
        }
        if t.block_delta > 0 {
            let bn = world.block_number();
            world.roll(bn + U256::from(t.block_delta));
        }

        let storage_before = snapshot_all_storage(world);
        world.ctx.vm_state.assume_failed = false;

        let num_regular = config.actions.len();
        let result = if t.action_index >= num_regular {
            let native_idx = t.action_index - num_regular;
            if native_idx < config.native_actions.len() {
                (config.native_actions[native_idx].execute)(world, t);
            }
            Ok(vec![])
        } else {
            let action = &config.actions[t.action_index];
            world.call(
                t.caller,
                noop_harness_addr,
                action.selector,
                t.args.clone(),
                t.msg_value,
            )
        };

        if world.ctx.vm_state.assume_failed {
            world.ctx.vm_state.assume_failed = false;
            noop_indices.push(i);
            continue;
        }

        if result.is_err() {
            noop_indices.push(i);
            continue;
        }

        let storage_after = snapshot_all_storage(world);
        if storage_before == storage_after {
            noop_indices.push(i);
        }
    }

    if noop_indices.is_empty() {
        return;
    }

    let noop_set: HashSet<usize> = noop_indices.iter().copied().collect();
    let candidate: Vec<_> = best
        .iter()
        .enumerate()
        .filter(|(i, _)| !noop_set.contains(i))
        .map(|(_, t)| t.clone())
        .collect();

    if !candidate.is_empty() && replay_fails_with_genesis(&candidate, config, genesis, invariant) {
        *best = candidate;
    }
}

/// Phase 1: Delta-debugging binary removal (ddmin algorithm).
fn shrink_ddmin(
    best: &mut Vec<DynamicTransition>,
    config: &HarnessConfig,
    genesis: &mut ShrinkGenesis,
    invariant: &InvariantDescriptor,
) {
    let mut granularity = 2usize;

    while granularity <= best.len() {
        let chunk_size = best.len() / granularity;
        if chunk_size == 0 {
            break;
        }

        let mut changed = false;
        let mut offset = 0;

        while offset < best.len() {
            let end = (offset + chunk_size).min(best.len());
            let candidate: Vec<_> = best[..offset]
                .iter()
                .chain(best[end..].iter())
                .cloned()
                .collect();

            if !candidate.is_empty() && replay_fails_with_genesis(&candidate, config, genesis, invariant) {
                *best = candidate;
                changed = true;
                granularity = 2.max(granularity - 1);
            } else {
                offset += chunk_size;
            }
        }

        if !changed {
            granularity *= 2;
        }
    }

    // Final single-element sweep
    let mut i = 0;
    while i < best.len() {
        let candidate: Vec<_> = best
            .iter()
            .enumerate()
            .filter(|&(j, _)| j != i)
            .map(|(_, t)| t.clone())
            .collect();

        if !candidate.is_empty() && replay_fails_with_genesis(&candidate, config, genesis, invariant) {
            *best = candidate;
        } else {
            i += 1;
        }
    }
}

/// Phase 2: Collapse consecutive duplicate actions into a single representative.
fn shrink_duplicate_collapse(
    best: &mut Vec<DynamicTransition>,
    config: &HarnessConfig,
    genesis: &mut ShrinkGenesis,
    invariant: &InvariantDescriptor,
) {
    let mut i = 0;
    while i + 1 < best.len() {
        if best[i].action_index == best[i + 1].action_index {
            let candidate: Vec<_> = best
                .iter()
                .enumerate()
                .filter(|&(j, _)| j != i)
                .map(|(_, t)| t.clone())
                .collect();

            if replay_fails_with_genesis(&candidate, config, genesis, invariant) {
                *best = candidate;
            } else {
                let candidate2: Vec<_> = best
                    .iter()
                    .enumerate()
                    .filter(|&(j, _)| j != i + 1)
                    .map(|(_, t)| t.clone())
                    .collect();

                if replay_fails_with_genesis(&candidate2, config, genesis, invariant) {
                    *best = candidate2;
                } else {
                    i += 1;
                }
            }
        } else {
            i += 1;
        }
    }
}

/// Phase 4: Remove transitions with index adjustment for sequential ID patterns.
fn shrink_remove_with_adjust(
    best: &mut Vec<DynamicTransition>,
    config: &HarnessConfig,
    genesis: &mut ShrinkGenesis,
    invariant: &InvariantDescriptor,
) {
    let mut i = 0;
    while i < best.len() {
        let removed_action = best[i].action_index;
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
                if t.action_index != removed_action && t.action_index < config.actions.len() {
                    let action_desc = &config.actions[t.action_index];
                    for (arg_idx, arg) in t.args.iter_mut().enumerate() {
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

        if !adjusted.is_empty() && replay_fails_with_genesis(&adjusted, config, genesis, invariant) {
            *best = adjusted;
        } else {
            i += 1;
        }
    }
}

/// Phase 3: Simplify parameter values, time deltas, and callers.
fn shrink_values(
    best: &mut Vec<DynamicTransition>,
    config: &HarnessConfig,
    genesis: &mut ShrinkGenesis,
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
                if replay_fails_with_genesis(best, config, genesis, invariant) {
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
            if !replay_fails_with_genesis(best, config, genesis, invariant) {
                best[i].time_delta_secs = orig;
            }
        }
        // Simplify caller: try each earlier actor in sorted order (not just actor[0])
        {
            let orig_caller = best[i].caller;
            let mut sorted_actors = config.actors.clone();
            sorted_actors.sort();
            let current_pos = sorted_actors.iter().position(|a| *a == orig_caller);
            if let Some(pos) = current_pos {
                for try_pos in 0..pos {
                    best[i].caller = sorted_actors[try_pos];
                    if replay_fails_with_genesis(best, config, genesis, invariant) {
                        break; // found a simpler caller
                    }
                }
                if !replay_fails_with_genesis(best, config, genesis, invariant) {
                    best[i].caller = orig_caller;
                }
            }
        }

        // Simplify block_delta to 0
        if best[i].block_delta > 0 {
            let orig = best[i].block_delta;
            best[i].block_delta = 0;
            if !replay_fails_with_genesis(best, config, genesis, invariant) {
                best[i].block_delta = orig;
            }
        }
    }
}

/// Call-to-delay conversion: replace actions with noop delays during shrinking.
/// A noop keeps time/block deltas but replaces the action with a skip.
fn shrink_call_to_delay(
    best: &mut Vec<DynamicTransition>,
    config: &HarnessConfig,
    genesis: &mut ShrinkGenesis,
    invariant: &InvariantDescriptor,
) {
    let noop_action_index = usize::MAX;
    let mut probes = 0;

    // Greedy scan: try converting each non-last transition to a noop
    for i in 0..best.len().saturating_sub(1) {
        if probes >= 20 {
            break;
        }
        if best[i].action_index == noop_action_index {
            continue; // already a noop
        }

        let mut candidate = best.clone();
        candidate[i].action_index = noop_action_index;
        candidate[i].args.clear();
        candidate[i].msg_value = U256::ZERO;
        probes += 1;

        if replay_fails_noop_aware(&candidate, config, genesis, invariant) {
            best[i].action_index = noop_action_index;
            best[i].args.clear();
            best[i].msg_value = U256::ZERO;
        }
    }

    // Merge consecutive noops: sum their delays
    let mut i = 0;
    while i + 1 < best.len() {
        if best[i].action_index == noop_action_index
            && best[i + 1].action_index == noop_action_index
        {
            best[i].time_delta_secs = best[i].time_delta_secs.saturating_add(best[i + 1].time_delta_secs);
            best[i].block_delta = best[i].block_delta.saturating_add(best[i + 1].block_delta);
            best.remove(i + 1);
        } else {
            i += 1;
        }
    }

    // Remove zero-delay noops
    best.retain(|t| {
        t.action_index != noop_action_index
            || t.time_delta_secs > 0
            || t.block_delta > 0
    });
}

/// Replay with noop-aware dispatch: noop transitions (action_index == usize::MAX) only advance time.
fn replay_fails_noop_aware(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
    genesis: &mut ShrinkGenesis,
    invariant: &InvariantDescriptor,
) -> bool {
    let (world, harness_addr) = genesis.fresh_world();

    for t in transitions {
        if t.time_delta_secs > 0 {
            let ts = world.timestamp();
            world.warp(ts + U256::from(t.time_delta_secs));
        }
        if t.block_delta > 0 {
            let bn = world.block_number();
            world.roll(bn + U256::from(t.block_delta));
        }

        if t.action_index == usize::MAX {
            continue; // noop — only time/block advance
        }

        world.ctx.vm_state.assume_failed = false;
        let num_regular = config.actions.len();
        if t.action_index >= num_regular {
            let native_idx = t.action_index - num_regular;
            if native_idx < config.native_actions.len() {
                (config.native_actions[native_idx].execute)(world, t);
            }
        } else {
            let action = &config.actions[t.action_index];
            let _ = world.call(
                t.caller,
                harness_addr,
                action.selector,
                t.args.clone(),
                t.msg_value,
            );
        }
        if world.ctx.vm_state.assume_failed {
            world.ctx.vm_state.assume_failed = false;
        }
    }

    world
        .call_view(world.deployer, harness_addr, invariant.selector, vec![])
        .is_err()
}

/// Semantic shrink for assertion-mode failures (panics inside actions).
/// Uses catch_unwind to replay and check if the target action still panics.
pub fn semantic_shrink_assertion(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
    num_actors: usize,
    panicking_action_index: usize,
) -> Vec<DynamicTransition> {
    let mut best = transitions.to_vec();
    let mut genesis = ShrinkGenesis::new(config, num_actors);

    // Simple backward removal: try removing each transition
    let mut i = best.len();
    while i > 0 {
        i -= 1;
        // Don't remove the transition that actually panics (last occurrence of the action)
        if best[i].action_index == panicking_action_index && i == best.len() - 1 {
            continue;
        }
        let mut candidate = best.clone();
        candidate.remove(i);
        if candidate.is_empty() {
            continue;
        }
        if replay_panics(&candidate, config, &mut genesis, panicking_action_index) {
            best = candidate;
        }
    }

    // Value simplification
    for i in 0..best.len() {
        for arg_idx in 0..best[i].args.len() {
            let original = best[i].args[arg_idx].clone();
            let mut found = false;
            for try_val in 0u64..=5 {
                let small = match &original {
                    Value::Uint { bits, .. } => Value::uint(*bits, U256::from(try_val)),
                    Value::Int { bits, .. } => {
                        Value::int(*bits, alloy_primitives::I256::try_from(try_val as i64).unwrap())
                    }
                    _ => break,
                };
                if fmt_value(&small) == fmt_value(&original) {
                    continue;
                }
                best[i].args[arg_idx] = small;
                if replay_panics(&best, config, &mut genesis, panicking_action_index) {
                    found = true;
                    break;
                }
            }
            if !found {
                best[i].args[arg_idx] = original;
            }
        }
        // Simplify time_delta
        if best[i].time_delta_secs > 0 {
            let orig = best[i].time_delta_secs;
            best[i].time_delta_secs = 0;
            if !replay_panics(&best, config, &mut genesis, panicking_action_index) {
                best[i].time_delta_secs = orig;
            }
        }
        // Simplify block_delta
        if best[i].block_delta > 0 {
            let orig = best[i].block_delta;
            best[i].block_delta = 0;
            if !replay_panics(&best, config, &mut genesis, panicking_action_index) {
                best[i].block_delta = orig;
            }
        }
    }

    best
}

/// Replay a sequence and check if any action with the given index panics.
fn replay_panics(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
    genesis: &mut ShrinkGenesis,
    target_action_index: usize,
) -> bool {
    let (world, harness_addr) = genesis.fresh_world();

    for t in transitions {
        if t.time_delta_secs > 0 {
            let ts = world.timestamp();
            world.warp(ts + U256::from(t.time_delta_secs));
        }
        if t.block_delta > 0 {
            let bn = world.block_number();
            world.roll(bn + U256::from(t.block_delta));
        }

        world.ctx.vm_state.assume_failed = false;
        let num_regular = config.actions.len();

        if t.action_index >= num_regular {
            let native_idx = t.action_index - num_regular;
            if native_idx < config.native_actions.len() {
                let world_ptr = world as *mut World;
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let w = unsafe { &mut *world_ptr };
                    (config.native_actions[native_idx].execute)(w, t);
                }));
                if result.is_err() && t.action_index == target_action_index {
                    return true;
                }
            }
        } else {
            let world_ptr = world as *mut World;
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let w = unsafe { &mut *world_ptr };
                let mut t_mut = t.clone();
                apply_transition(w, harness_addr, &config.actions, &mut t_mut);
            }));
            if result.is_err() && t.action_index == target_action_index {
                return true;
            }
        }
        if world.ctx.vm_state.assume_failed {
            world.ctx.vm_state.assume_failed = false;
        }
    }

    false
}

/// Replay transitions on a fresh world and collect trace entries for reporting.
fn replay_for_trace(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
    num_actors: usize,
) -> Vec<TraceEntry> {
    let mut world = World::new(num_actors);
    let harness_addr = (config.deploy_fn)(&mut world);
    // Register all known function selectors for decoded call traces
    for action in &config.actions {
        world.register_selector(action.selector, &action.name);
    }
    for inv in &config.invariants {
        world.register_selector(inv.selector, &inv.name);
    }
    let mut trace = Vec::new();
    for t in transitions {
        if t.time_delta_secs > 0 {
            let ts = world.timestamp();
            world.warp(ts + U256::from(t.time_delta_secs));
        }
        if t.block_delta > 0 {
            let bn = world.block_number();
            world.roll(bn + U256::from(t.block_delta));
        }

        world.ctx.vm_state.assume_failed = false;
        let num_regular = config.actions.len();

        if t.action_index >= num_regular {
            // Native action
            let native_idx = t.action_index - num_regular;
            if native_idx < config.native_actions.len() {
                let native = &config.native_actions[native_idx];
                take_native_param_log(); // clear before execution
                crate::world::enable_call_logging();
                (native.execute)(&mut world, t);
                let sub_calls = crate::world::disable_call_logging();
                if world.ctx.vm_state.assume_failed {
                    world.ctx.vm_state.assume_failed = false;
                    continue;
                }
                let logged = take_native_param_log();
                let args_summary = if !logged.is_empty() {
                    logged.iter().map(|(k, v)| format!("{}={}", k, v)).collect::<Vec<_>>().join(", ")
                } else {
                    fmt_args_from_params(&native.params, &t.args)
                };
                trace.push(TraceEntry {
                    action_name: native.name.clone(),
                    caller_label: label_address(&t.caller, &world),
                    args_summary,
                    time_delta: t.time_delta_secs,
                    msg_value: t.msg_value,
                    reverted: None,
                    sub_calls,
                });
            }
        } else {
            let action = &config.actions[t.action_index];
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
                sub_calls: vec![],
            });
        }
    }

    trace
}

// ─── Phase Configuration ────────────────────────────────────────

/// Phase configuration for multi-phase campaigns.
#[derive(Debug, Clone)]
pub struct PhaseConfig {
    pub name: String,
    /// Indices into HarnessConfig.actions
    pub action_indices: Vec<usize>,
    pub min_steps: usize,
    pub max_steps: usize,
}

/// Predicate type for must_succeed_when checks.
pub type MustSucceedPredicate = Box<dyn Fn(&World, &DynamicTransition) -> bool + Send + Sync>;

/// Native Rust invariant — a closure that checks world state directly.
/// Return `Ok(())` if passing, `Err(message)` if violated.
pub type NativeInvariantFn = Box<dyn Fn(&mut World) -> Result<(), String> + Send + Sync>;

/// A native Rust invariant descriptor.
pub struct NativeInvariant {
    pub name: String,
    pub check: NativeInvariantFn,
}

/// Native Rust hook — a closure called after each action with full World access.
pub type NativeHookFn = Box<dyn Fn(&mut World, &DynamicTransition) + Send + Sync>;

/// Native before-action hook — takes `&mut DynamicTransition` so per-action hooks can mutate args.
pub type NativeBeforeHookFn = Box<dyn Fn(&mut World, &mut DynamicTransition) + Send + Sync>;

/// Native Rust action — a closure executed instead of a contract call.
/// Used for meta-actions like switchSpoke/setPrice that modify shared state.
pub type NativeActionFn = Box<dyn Fn(&mut World, &DynamicTransition) + Send + Sync>;

/// A native action descriptor — participates in random sequence generation
/// but executes a Rust closure instead of calling a contract selector.
pub struct NativeAction {
    pub name: String,
    pub params: Vec<ParamDescriptor>,
    pub execute: NativeActionFn,
}

/// Dynamic target resolver — called before each regular (non-native) action
/// to determine which contract address to dispatch to.
pub type DispatchTargetFn = std::sync::Arc<dyn Fn(&World) -> Address + Send + Sync>;

/// Result returned by a ctx-based action function.
pub struct CtxActionResult {
    pub sub_calls: Vec<crate::ctx::SubCallResult>,
    pub dispatched_args: Option<Vec<Value>>,
    pub resolved_args: Vec<(String, String)>,
}

/// A ctx-based action function. Takes world, transition (for args/caller), and executes
/// the full action lifecycle (clamping, dispatch, post-assertions).
pub type CtxActionFn = Box<dyn Fn(&mut World, &mut DynamicTransition, Address) -> CtxActionResult + Send + Sync>;

/// Configuration bundle for the harness.
pub struct HarnessConfig {
    pub actions: Vec<ActionDescriptor>,
    pub invariants: Vec<InvariantDescriptor>,
    pub optimizations: Vec<OptimizationDescriptor>,
    pub actors: Vec<Address>,
    pub deploy_fn: Box<dyn Fn(&mut World) -> Address + Send + Sync>,
    /// Before-action hook selector (called before each action).
    pub before_hook: Option<[u8; 4]>,
    /// After-action hook selector (called after each action, even on revert).
    pub after_hook: Option<[u8; 4]>,
    /// Multi-phase campaign configuration.
    pub phases: Option<Vec<PhaseConfig>>,
    /// Per-action allowed revert matchers (indexed by action index).
    pub allowed_reverts: Vec<Vec<crate::suite::RevertMatcher>>,
    /// Per-action must_succeed predicates (indexed by action index).
    pub must_succeed_predicates: Vec<Option<MustSucceedPredicate>>,
    /// Native Rust invariants (closures with direct World access).
    pub native_invariants: Vec<NativeInvariant>,
    /// Native before-action hook (called before each action with full World access).
    /// Takes `&mut DynamicTransition` so per-action hooks can mutate args (clamping, etc.).
    pub native_before_hook: Option<NativeBeforeHookFn>,
    /// Native after-action hook (called after each action with full World access).
    pub native_after_hook: Option<NativeHookFn>,
    /// Native actions — Rust closures that participate in random sequence generation.
    /// Indexed after regular actions: index = actions.len() + i maps to native_actions[i].
    pub native_actions: Vec<NativeAction>,
    /// Dynamic target resolver — overrides harness_addr for regular action dispatch.
    pub dispatch_target: Option<DispatchTargetFn>,
    /// Per-action weights for weighted random selection.
    /// Index covers both regular actions (0..actions.len()) and native actions (actions.len()..).
    /// Empty = uniform selection (default).
    pub weights: Vec<u32>,
    /// Per-action preconditions. When set, the predicate is checked before selecting the action.
    /// If it returns false, the action is skipped and another is chosen.
    /// Index covers both regular actions and native actions.
    pub preconditions: Vec<Option<Box<dyn Fn(&World) -> bool + Send + Sync>>>,
    /// Domain-specific constants to seed into the dictionary.
    /// Tuples of (type_key, value) — e.g., ("uint256", Value::uint(256, 1e18)).
    pub seed_constants: Vec<(String, Value)>,
    /// Reset user state to genesis. Called after World::revert_to() to reset
    /// the Suite<S> state without re-deploying contracts.
    pub state_reset_fn: Option<Box<dyn Fn(&World) + Send + Sync>>,
    /// Total number of codegen-instrumented coverage edges in the transpiled code.
    /// When > 0, the fuzzer allocates a coverage map of exactly this size.
    /// When 0, falls back to a default 65536-byte map.
    pub coverage_edge_count: usize,
    /// Ctx-based actions indexed by action_index. `Some(fn)` for ctx-based, `None` for legacy.
    /// Covers both regular actions (0..actions.len()) and native actions (actions.len()..).
    pub ctx_actions: Vec<Option<CtxActionFn>>,
}

// Thread-local storage for harness config.
std::thread_local! {
    pub static HARNESS_CONFIG: std::cell::RefCell<Option<std::sync::Arc<HarnessConfig>>> =
        const { std::cell::RefCell::new(None) };
}

/// Set the harness configuration for the current test.
pub fn set_harness_config(config: HarnessConfig) {
    let arc = std::sync::Arc::new(config);
    HARNESS_CONFIG.with(|cell| {
        *cell.borrow_mut() = Some(arc);
    });
}

/// Set the harness configuration from an existing Arc (avoids cloning closures).
pub fn set_harness_config_arc(arc: std::sync::Arc<HarnessConfig>) {
    HARNESS_CONFIG.with(|cell| {
        *cell.borrow_mut() = Some(arc);
    });
}

pub fn get_harness_config() -> std::sync::Arc<HarnessConfig> {
    HARNESS_CONFIG.with(|cell| {
        cell.borrow()
            .as_ref()
            .expect("harness config not set — call set_harness_config() before running tests")
            .clone()
    })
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
    #[test]
    fn test_build_actors() {
        let actors = build_actors(3);
        assert_eq!(actors.len(), 3);
        assert_eq!(actors[0].0[0], 0xAC);
        assert_eq!(actors[1].0[19], 1);
        assert_eq!(actors[2].0[19], 2);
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

        set_harness_config(HarnessConfig {
            actions: actions.clone(),
            invariants: vec![],
            optimizations: vec![],
            actors: build_actors(2),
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
            preconditions: vec![], seed_constants: vec![],
            state_reset_fn: None,
            coverage_edge_count: 0, ctx_actions: vec![],
        });

        let initial_ts = world.timestamp();
        let initial_bn = world.block_number();

        let t = DynamicTransition {
            action_index: 0,
            time_delta_secs: 3600,
            block_delta: 301,
            caller: world.actors[0],
            msg_value: U256::ZERO,
            args: vec![],
            resolved_args: vec![],
        };

        let mut t = t;
        apply_transition(&mut world, harness_addr, &actions, &mut t);

        assert_eq!(
            world.timestamp(),
            initial_ts + U256::from(3600u32)
        );
        assert_eq!(
            world.block_number(),
            initial_bn + U256::from(301u32)
        );
    }
}
