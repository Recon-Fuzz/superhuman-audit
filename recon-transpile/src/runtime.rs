//! Runtime-driven fuzzing: generic types, dispatch, and shrinking.
//!
//! Provides generic `DynamicTransition` + descriptor metadata.
//! All dispatch/invariant/shrink logic lives here.

use std::collections::{HashMap, HashSet};
use std::fmt;

use alloy_primitives::{Address, I256, U256};
use sol_sym_engine::value::Value;
use sol_sym_engine::Revert;

use crate::ctx::RevertMatcher;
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
        "\n[recon] {}(): failed!\n",
        inv_name
    ));
    out.push_str(&format!("[recon] Revert: {}\n", revert));
    out.push_str(&format!(
        "[recon]   Call sequence, shrinking {}/{}:\n",
        shrunk_len, original_len
    ));
    let mut cumulative_secs = 0u64;
    for (i, entry) in trace.iter().enumerate() {
        if entry.time_delta > 0 {
            cumulative_secs += entry.time_delta as u64;
            out.push_str(&format!(
                "[recon]     warp +{} (total: {})\n",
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
            " <- REVERTED"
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
            out.push_str(&format!("[recon]   {}(): failed!\n", inv.name));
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
    pub fn from_signature(sig: &str) -> Self {
        let paren = sig.find('(').unwrap_or(sig.len());
        let name = sig[..paren].to_string();
        let selector = sol_sym_engine::abi::function_selector(sig);

        let mut param_types = Vec::new();
        if paren < sig.len() {
            let inner = &sig[paren + 1..sig.len() - 1];
            if !inner.is_empty() {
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

    /// Convert to an `ActionDescriptor`.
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
    pub shrunk_transitions: Vec<DynamicTransition>,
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
    /// Actual resolved parameters logged by native actions.
    /// Populated after execution; used for readable repro traces.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resolved_args: Vec<(String, String)>,
}

impl fmt::Display for DynamicTransition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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
    if let Some(Some(ref ctx_fn)) = config.ctx_actions.get(transition.action_index) {
        if let Some(ref hook) = config.native_before_hook {
            hook(world, transition);
        }

        let ctx_result = ctx_fn(world, transition, harness_addr);

        if let Some(args) = ctx_result.dispatched_args {
            transition.args = args;
        }
        if !ctx_result.resolved_args.is_empty() {
            transition.resolved_args = ctx_result.resolved_args;
        }

        if let Some(ref hook) = config.native_after_hook {
            hook(world, transition);
        }

        if world.ctx.vm_state.assume_failed {
            world.ctx.vm_state.assume_failed = false;
            return TransitionOutcome::AssumeSkipped;
        }

        let action_name = if transition.action_index < num_regular {
            actions[transition.action_index].name.clone()
        } else {
            let native_idx = transition.action_index - num_regular;
            config.native_actions.get(native_idx)
                .map(|n| n.name.clone())
                .unwrap_or_else(|| format!("ctx_action[{}]", transition.action_index))
        };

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

    // Call native before hook if configured
    if let Some(ref hook) = config.native_before_hook {
        hook(world, transition);
    }

    // Dispatch the action
    let (action_name, result) = if is_native {
        let native_idx = transition.action_index - num_regular;
        let native = &config.native_actions[native_idx];
        take_native_param_log();
        (native.execute)(world, transition);
        let logged = take_native_param_log();
        if !logged.is_empty() {
            transition.resolved_args = logged;
        }
        (native.name.clone(), Ok(vec![]))
    } else {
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

    // Call after hook if configured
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

    // If vm.assume(false) was called, skip this transition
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

                const PANIC_SEL: [u8; 4] = [0x4e, 0x48, 0x7b, 0x71];
                if sel == PANIC_SEL && revert_data.len() >= 36 {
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
                            "[recon] BUG: assert(false) in {}(): Panic(1) -- assertion failure",
                            action.name,
                        );
                    }
                }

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

    let reverted = result.is_err();
    push_trace_entry(TraceEntry {
        action_name,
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
pub fn check_invariants(
    world: &mut World,
    harness_addr: Address,
    invariants: &[InvariantDescriptor],
    config: &HarnessConfig,
) -> Result<(), InvariantViolation> {
    check_invariants_inner(world, harness_addr, invariants, config, None)
}

/// Like `check_invariants` but skips invariants already found.
pub fn check_invariants_filtered(
    world: &mut World,
    harness_addr: Address,
    invariants: &[InvariantDescriptor],
    config: &HarnessConfig,
    skip: &HashSet<String>,
) -> Result<(), InvariantViolation> {
    check_invariants_inner(world, harness_addr, invariants, config, Some(skip))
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
            let transitions = snapshot_transitions();
            let original_len = transitions.len();
            let num_actors = world.actors.len();

            let shrunk = semantic_shrink(&transitions, config, num_actors, inv);
            let trace = replay_for_trace(&shrunk, config, num_actors);
            let report = format_failure_report(&inv.name, &revert, &trace, original_len, shrunk.len());

            eprintln!("{}", report);

            return Err(InvariantViolation {
                invariant_name: inv.name.clone(),
                report,
                shrunk_transitions: shrunk,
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

            let shrunk = semantic_shrink_native(&transitions, config, num_actors, &native_inv.check);
            let trace = replay_for_trace(&shrunk, config, num_actors);
            let report = format_failure_report(&native_inv.name, &revert, &trace, original_len, shrunk.len());

            eprintln!("{}", report);

            return Err(InvariantViolation {
                invariant_name: native_inv.name.clone(),
                report,
                shrunk_transitions: shrunk,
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

pub fn clear_optimization_scores() {
    BEST_SCORES.with(|cell| cell.borrow_mut().clear());
}

pub fn get_best_score(name: &str) -> Option<U256> {
    BEST_SCORES.with(|cell| cell.borrow().get(name).map(|(s, _)| *s))
}

pub fn get_best_score_and_transitions(name: &str) -> Option<(U256, Vec<DynamicTransition>)> {
    BEST_SCORES.with(|cell| cell.borrow().get(name).cloned())
}

// ─── Replay & Shrink ────────────────────────────────────────────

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

    fn fresh_world(&mut self) -> (&mut World, Address) {
        self.world.revert_to(self.snapshot_id);
        (&mut self.world, self.harness_addr)
    }
}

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

/// Semantic post-shrink with 7-phase delta debugging.
pub fn semantic_shrink(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
    num_actors: usize,
    invariant: &InvariantDescriptor,
) -> Vec<DynamicTransition> {
    let mut best = transitions.to_vec();
    let mut genesis = ShrinkGenesis::new(config, num_actors);

    shrink_noops(&mut best, config, &mut genesis, invariant);
    shrink_ddmin(&mut best, config, &mut genesis, invariant);
    shrink_duplicate_collapse(&mut best, config, &mut genesis, invariant);
    shrink_call_to_delay(&mut best, config, &mut genesis, invariant);
    shrink_values(&mut best, config, &mut genesis, invariant);
    shrink_remove_with_adjust(&mut best, config, &mut genesis, invariant);
    shrink_ddmin(&mut best, config, &mut genesis, invariant);

    best
}

/// Semantic shrink for native invariants.
pub fn semantic_shrink_native(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
    num_actors: usize,
    check: &NativeInvariantFn,
) -> Vec<DynamicTransition> {
    let mut best = transitions.to_vec();
    let mut genesis = ShrinkGenesis::new(config, num_actors);

    let mut i = best.len();
    while i > 0 {
        i -= 1;
        let mut candidate = best.clone();
        candidate.remove(i);
        if candidate.is_empty() {
            continue;
        }
        let (world, harness_addr) = genesis.fresh_world();
        if let Some(ref reset_fn) = config.state_reset_fn {
            reset_fn(world);
        }
        for t in &candidate {
            let mut t_mut = t.clone();
            apply_transition(world, harness_addr, &config.actions, &mut t_mut);
        }
        if (check)(world).is_err() {
            best = candidate;
        }
    }

    best
}

fn snapshot_all_storage(world: &World) -> HashMap<Address, Option<serde_json::Value>> {
    let reg = world.registry.borrow();
    let mut result = HashMap::new();
    for (addr, handler) in &reg.handlers {
        result.insert(*addr, handler.serialize_storage());
    }
    result
}

fn shrink_noops(
    best: &mut Vec<DynamicTransition>,
    config: &HarnessConfig,
    genesis: &mut ShrinkGenesis,
    invariant: &InvariantDescriptor,
) {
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
            world.call(t.caller, noop_harness_addr, action.selector, t.args.clone(), t.msg_value)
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

fn shrink_ddmin(
    best: &mut Vec<DynamicTransition>,
    config: &HarnessConfig,
    genesis: &mut ShrinkGenesis,
    invariant: &InvariantDescriptor,
) {
    let mut granularity = 2usize;
    while granularity <= best.len() {
        let chunk_size = best.len() / granularity;
        if chunk_size == 0 { break; }
        let mut changed = false;
        let mut offset = 0;
        while offset < best.len() {
            let end = (offset + chunk_size).min(best.len());
            let candidate: Vec<_> = best[..offset].iter()
                .chain(best[end..].iter()).cloned().collect();
            if !candidate.is_empty() && replay_fails_with_genesis(&candidate, config, genesis, invariant) {
                *best = candidate;
                changed = true;
                granularity = 2.max(granularity - 1);
            } else {
                offset += chunk_size;
            }
        }
        if !changed { granularity *= 2; }
    }

    let mut i = 0;
    while i < best.len() {
        let candidate: Vec<_> = best.iter().enumerate()
            .filter(|&(j, _)| j != i).map(|(_, t)| t.clone()).collect();
        if !candidate.is_empty() && replay_fails_with_genesis(&candidate, config, genesis, invariant) {
            *best = candidate;
        } else {
            i += 1;
        }
    }
}

fn shrink_duplicate_collapse(
    best: &mut Vec<DynamicTransition>,
    config: &HarnessConfig,
    genesis: &mut ShrinkGenesis,
    invariant: &InvariantDescriptor,
) {
    let mut i = 0;
    while i + 1 < best.len() {
        if best[i].action_index == best[i + 1].action_index {
            let candidate: Vec<_> = best.iter().enumerate()
                .filter(|&(j, _)| j != i).map(|(_, t)| t.clone()).collect();
            if replay_fails_with_genesis(&candidate, config, genesis, invariant) {
                *best = candidate;
            } else {
                let candidate2: Vec<_> = best.iter().enumerate()
                    .filter(|&(j, _)| j != i + 1).map(|(_, t)| t.clone()).collect();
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

fn shrink_remove_with_adjust(
    best: &mut Vec<DynamicTransition>,
    config: &HarnessConfig,
    genesis: &mut ShrinkGenesis,
    invariant: &InvariantDescriptor,
) {
    let mut i = 0;
    while i < best.len() {
        let removed_action = best[i].action_index;
        let seq_index = best[..i].iter().filter(|t| t.action_index == removed_action).count();

        let adjusted: Vec<_> = best.iter().enumerate()
            .filter(|&(j, _)| j != i)
            .map(|(_, t)| {
                let mut t = t.clone();
                if t.action_index != removed_action && t.action_index < config.actions.len() {
                    let action_desc = &config.actions[t.action_index];
                    for (arg_idx, arg) in t.args.iter_mut().enumerate() {
                        let param_name = action_desc.params.get(arg_idx)
                            .map(|p| p.name.as_str()).unwrap_or("");
                        let is_id_like = action_desc.params.len() == 1
                            || param_name.contains("Id") || param_name.contains("id")
                            || param_name.contains("index") || param_name.contains("Index");
                        if !is_id_like { continue; }
                        if let Value::Uint { bits, val } = arg {
                            if *val >= U256::from(seq_index) && *val > U256::ZERO && *val < U256::from(1000u64) {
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

fn shrink_values(
    best: &mut Vec<DynamicTransition>,
    config: &HarnessConfig,
    genesis: &mut ShrinkGenesis,
    invariant: &InvariantDescriptor,
) {
    for i in 0..best.len() {
        for arg_idx in 0..best[i].args.len() {
            let original = best[i].args[arg_idx].clone();
            let mut found = false;
            for try_val in 0u64..=10 {
                let small = match &original {
                    Value::Uint { bits, .. } => Value::uint(*bits, U256::from(try_val)),
                    Value::Int { bits, .. } => Value::int(*bits, I256::try_from(try_val as i64).unwrap()),
                    _ => break,
                };
                if fmt_value(&small) == fmt_value(&original) { continue; }
                best[i].args[arg_idx] = small;
                if replay_fails_with_genesis(best, config, genesis, invariant) {
                    found = true;
                    break;
                }
            }
            if !found { best[i].args[arg_idx] = original; }
        }
        if best[i].time_delta_secs > 0 {
            let orig = best[i].time_delta_secs;
            best[i].time_delta_secs = 0;
            if !replay_fails_with_genesis(best, config, genesis, invariant) {
                best[i].time_delta_secs = orig;
            }
        }
        {
            let orig_caller = best[i].caller;
            let mut sorted_actors = config.actors.clone();
            sorted_actors.sort();
            let current_pos = sorted_actors.iter().position(|a| *a == orig_caller);
            if let Some(pos) = current_pos {
                for try_pos in 0..pos {
                    best[i].caller = sorted_actors[try_pos];
                    if replay_fails_with_genesis(best, config, genesis, invariant) { break; }
                }
                if !replay_fails_with_genesis(best, config, genesis, invariant) {
                    best[i].caller = orig_caller;
                }
            }
        }
        if best[i].block_delta > 0 {
            let orig = best[i].block_delta;
            best[i].block_delta = 0;
            if !replay_fails_with_genesis(best, config, genesis, invariant) {
                best[i].block_delta = orig;
            }
        }
    }
}

fn shrink_call_to_delay(
    best: &mut Vec<DynamicTransition>,
    config: &HarnessConfig,
    genesis: &mut ShrinkGenesis,
    invariant: &InvariantDescriptor,
) {
    let noop_action_index = usize::MAX;
    let mut probes = 0;

    for i in 0..best.len().saturating_sub(1) {
        if probes >= 20 { break; }
        if best[i].action_index == noop_action_index { continue; }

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

    let mut i = 0;
    while i + 1 < best.len() {
        if best[i].action_index == noop_action_index && best[i + 1].action_index == noop_action_index {
            best[i].time_delta_secs = best[i].time_delta_secs.saturating_add(best[i + 1].time_delta_secs);
            best[i].block_delta = best[i].block_delta.saturating_add(best[i + 1].block_delta);
            best.remove(i + 1);
        } else {
            i += 1;
        }
    }

    best.retain(|t| t.action_index != noop_action_index || t.time_delta_secs > 0 || t.block_delta > 0);
}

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
        if t.action_index == usize::MAX { continue; }

        world.ctx.vm_state.assume_failed = false;
        let num_regular = config.actions.len();
        if t.action_index >= num_regular {
            let native_idx = t.action_index - num_regular;
            if native_idx < config.native_actions.len() {
                (config.native_actions[native_idx].execute)(world, t);
            }
        } else {
            let action = &config.actions[t.action_index];
            let _ = world.call(t.caller, harness_addr, action.selector, t.args.clone(), t.msg_value);
        }
        if world.ctx.vm_state.assume_failed {
            world.ctx.vm_state.assume_failed = false;
        }
    }

    world.call_view(world.deployer, harness_addr, invariant.selector, vec![]).is_err()
}

/// Quick Phase-0-only shrink: remove transitions that revert or cause no state change.
pub fn quick_shrink_noops(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
    num_actors: usize,
) -> Vec<DynamicTransition> {
    if transitions.is_empty() {
        return Vec::new();
    }
    let mut genesis = ShrinkGenesis::new(config, num_actors);
    let (world, harness_addr) = genesis.fresh_world();
    let mut noop_indices = Vec::new();

    for (i, t) in transitions.iter().enumerate() {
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
                let world_ptr = world as *mut World;
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let w = unsafe { &mut *world_ptr };
                    (config.native_actions[native_idx].execute)(w, t);
                }));
            }
            Ok(vec![])
        } else {
            let action = &config.actions[t.action_index];
            world.call(t.caller, harness_addr, action.selector, t.args.clone(), t.msg_value)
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
        return transitions.to_vec();
    }

    let noop_set: HashSet<usize> = noop_indices.iter().copied().collect();
    transitions.iter().enumerate()
        .filter(|(i, _)| !noop_set.contains(i))
        .map(|(_, t)| t.clone())
        .collect()
}

/// Semantic shrink for assertion-mode failures (panics inside actions).
pub fn semantic_shrink_assertion(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
    num_actors: usize,
    panicking_action_index: usize,
) -> Vec<DynamicTransition> {
    let mut best = transitions.to_vec();
    let mut genesis = ShrinkGenesis::new(config, num_actors);
    let original_len = best.len();

    let check = |seq: &[DynamicTransition], gen: &mut ShrinkGenesis| -> bool {
        replay_panics(seq, config, gen, panicking_action_index)
    };

    // Phase 0: Bulk-remove reverted/noop transitions.
    {
        let (world, harness_addr) = genesis.fresh_world();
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
                    let world_ptr = world as *mut World;
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let w = unsafe { &mut *world_ptr };
                        (config.native_actions[native_idx].execute)(w, t);
                    }));
                }
                Ok(vec![])
            } else {
                let action = &config.actions[t.action_index];
                world.call(t.caller, harness_addr, action.selector, t.args.clone(), t.msg_value)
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

        if !noop_indices.is_empty() {
            let noop_set: HashSet<usize> = noop_indices.iter().copied().collect();
            let candidate: Vec<_> = best.iter().enumerate()
                .filter(|(i, _)| !noop_set.contains(i))
                .map(|(_, t)| t.clone()).collect();
            if !candidate.is_empty() && check(&candidate, &mut genesis) {
                eprintln!("[recon]   phase0: removed {} noop/reverted transitions ({} -> {})",
                    noop_indices.len(), best.len(), candidate.len());
                best = candidate;
            }
        }
    }

    // Phase 1: Delta-debugging binary removal (ddmin)
    let before = best.len();
    {
        let mut granularity = 2usize;
        while granularity <= best.len() {
            let chunk_size = best.len() / granularity;
            if chunk_size == 0 { break; }
            let mut changed = false;
            let mut offset = 0;
            while offset < best.len() {
                let end = (offset + chunk_size).min(best.len());
                let candidate: Vec<_> = best[..offset].iter()
                    .chain(best[end..].iter()).cloned().collect();
                if !candidate.is_empty() && check(&candidate, &mut genesis) {
                    best = candidate;
                    changed = true;
                    granularity = 2.max(granularity - 1);
                } else {
                    offset += chunk_size;
                }
            }
            if !changed { granularity *= 2; }
        }
        let mut i = 0;
        while i < best.len() {
            if best[i].action_index == panicking_action_index && i == best.len() - 1 {
                i += 1; continue;
            }
            let candidate: Vec<_> = best.iter().enumerate()
                .filter(|&(j, _)| j != i).map(|(_, t)| t.clone()).collect();
            if !candidate.is_empty() && check(&candidate, &mut genesis) {
                best = candidate;
            } else {
                i += 1;
            }
        }
    }
    if best.len() < before {
        eprintln!("[recon]   phase1: ddmin {} -> {} transitions", before, best.len());
    }

    // Phase 2: Duplicate action collapse
    {
        let mut i = 0;
        while i + 1 < best.len() {
            if best[i].action_index == best[i + 1].action_index {
                let c1: Vec<_> = best.iter().enumerate()
                    .filter(|&(j, _)| j != i).map(|(_, t)| t.clone()).collect();
                if check(&c1, &mut genesis) {
                    best = c1;
                } else {
                    let c2: Vec<_> = best.iter().enumerate()
                        .filter(|&(j, _)| j != i + 1).map(|(_, t)| t.clone()).collect();
                    if check(&c2, &mut genesis) {
                        best = c2;
                    } else {
                        i += 1;
                    }
                }
            } else {
                i += 1;
            }
        }
    }

    // Phase 3: Value, time, caller, arg simplification
    for i in 0..best.len() {
        for arg_idx in 0..best[i].args.len() {
            let original = best[i].args[arg_idx].clone();
            let mut found = false;
            for try_val in 0u64..=10 {
                let small = match &original {
                    Value::Uint { bits, .. } => Value::uint(*bits, U256::from(try_val)),
                    Value::Int { bits, .. } => Value::int(*bits, I256::try_from(try_val as i64).unwrap()),
                    _ => break,
                };
                if fmt_value(&small) == fmt_value(&original) { continue; }
                best[i].args[arg_idx] = small;
                if check(&best, &mut genesis) {
                    found = true;
                    break;
                }
            }
            if !found { best[i].args[arg_idx] = original; }
        }
        if best[i].time_delta_secs > 0 {
            let orig = best[i].time_delta_secs;
            best[i].time_delta_secs = 0;
            if !check(&best, &mut genesis) { best[i].time_delta_secs = orig; }
        }
        {
            let orig_caller = best[i].caller;
            let mut sorted_actors = config.actors.clone();
            sorted_actors.sort();
            if let Some(pos) = sorted_actors.iter().position(|a| *a == orig_caller) {
                for try_pos in 0..pos {
                    best[i].caller = sorted_actors[try_pos];
                    if check(&best, &mut genesis) { break; }
                }
                if !check(&best, &mut genesis) { best[i].caller = orig_caller; }
            }
        }
        if best[i].block_delta > 0 {
            let orig = best[i].block_delta;
            best[i].block_delta = 0;
            if !check(&best, &mut genesis) { best[i].block_delta = orig; }
        }
    }

    // Phase 4: Final ddmin pass
    let before_final = best.len();
    {
        let mut i = 0;
        while i < best.len() {
            if best[i].action_index == panicking_action_index && i == best.len() - 1 {
                i += 1; continue;
            }
            let candidate: Vec<_> = best.iter().enumerate()
                .filter(|&(j, _)| j != i).map(|(_, t)| t.clone()).collect();
            if !candidate.is_empty() && check(&candidate, &mut genesis) {
                best = candidate;
            } else {
                i += 1;
            }
        }
    }
    if best.len() < before_final {
        eprintln!("[recon]   phase4: final removal {} -> {} transitions", before_final, best.len());
    }

    eprintln!("[recon] Assertion shrink: {} -> {} transitions", original_len, best.len());
    best
}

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

fn replay_for_trace(
    transitions: &[DynamicTransition],
    config: &HarnessConfig,
    num_actors: usize,
) -> Vec<TraceEntry> {
    let mut world = World::new(num_actors);
    let harness_addr = (config.deploy_fn)(&mut world);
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
            let native_idx = t.action_index - num_regular;
            if native_idx < config.native_actions.len() {
                let native = &config.native_actions[native_idx];
                take_native_param_log();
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
            let result = world.call(t.caller, harness_addr, action.selector, t.args.clone(), t.msg_value);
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

#[derive(Debug, Clone)]
pub struct PhaseConfig {
    pub name: String,
    pub action_indices: Vec<usize>,
    pub min_steps: usize,
    pub max_steps: usize,
}

pub type MustSucceedPredicate = Box<dyn Fn(&World, &DynamicTransition) -> bool + Send + Sync>;
pub type NativeInvariantFn = Box<dyn Fn(&mut World) -> Result<(), String> + Send + Sync>;

pub struct NativeInvariant {
    pub name: String,
    pub check: NativeInvariantFn,
}

pub type NativeHookFn = Box<dyn Fn(&mut World, &DynamicTransition) + Send + Sync>;
pub type NativeBeforeHookFn = Box<dyn Fn(&mut World, &mut DynamicTransition) + Send + Sync>;
pub type NativeActionFn = Box<dyn Fn(&mut World, &DynamicTransition) + Send + Sync>;

pub struct NativeAction {
    pub name: String,
    pub params: Vec<ParamDescriptor>,
    pub execute: NativeActionFn,
}

pub type DispatchTargetFn = std::sync::Arc<dyn Fn(&World) -> Address + Send + Sync>;

pub struct CtxActionResult {
    pub sub_calls: Vec<crate::ctx::SubCallResult>,
    pub dispatched_args: Option<Vec<Value>>,
    pub resolved_args: Vec<(String, String)>,
}

pub type CtxActionFn = Box<dyn Fn(&mut World, &mut DynamicTransition, Address) -> CtxActionResult + Send + Sync>;

/// Configuration bundle for the harness.
pub struct HarnessConfig {
    pub actions: Vec<ActionDescriptor>,
    pub invariants: Vec<InvariantDescriptor>,
    pub optimizations: Vec<OptimizationDescriptor>,
    pub actors: Vec<Address>,
    pub deploy_fn: Box<dyn Fn(&mut World) -> Address + Send + Sync>,
    pub before_hook: Option<[u8; 4]>,
    pub after_hook: Option<[u8; 4]>,
    pub phases: Option<Vec<PhaseConfig>>,
    pub allowed_reverts: Vec<Vec<RevertMatcher>>,
    pub must_succeed_predicates: Vec<Option<MustSucceedPredicate>>,
    pub native_invariants: Vec<NativeInvariant>,
    pub native_before_hook: Option<NativeBeforeHookFn>,
    pub native_after_hook: Option<NativeHookFn>,
    pub native_actions: Vec<NativeAction>,
    pub dispatch_target: Option<DispatchTargetFn>,
    pub weights: Vec<u32>,
    pub preconditions: Vec<Option<Box<dyn Fn(&World) -> bool + Send + Sync>>>,
    pub seed_constants: Vec<(String, Value)>,
    pub state_reset_fn: Option<Box<dyn Fn(&World) + Send + Sync>>,
    pub coverage_edge_count: usize,
    pub ctx_actions: Vec<Option<CtxActionFn>>,
}

// Thread-local storage for harness config.
std::thread_local! {
    pub static HARNESS_CONFIG: std::cell::RefCell<Option<std::sync::Arc<HarnessConfig>>> =
        const { std::cell::RefCell::new(None) };
}

pub fn set_harness_config(config: HarnessConfig) {
    let arc = std::sync::Arc::new(config);
    HARNESS_CONFIG.with(|cell| {
        *cell.borrow_mut() = Some(arc);
    });
}

pub fn set_harness_config_arc(arc: std::sync::Arc<HarnessConfig>) {
    HARNESS_CONFIG.with(|cell| {
        *cell.borrow_mut() = Some(arc);
    });
}

pub fn get_harness_config() -> std::sync::Arc<HarnessConfig> {
    HARNESS_CONFIG.with(|cell| {
        cell.borrow()
            .as_ref()
            .expect("harness config not set -- call set_harness_config() before running tests")
            .clone()
    })
}

// ─── Helper: Build actors list ──────────────────────────────────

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

        let mut t = DynamicTransition {
            action_index: 0,
            time_delta_secs: 3600,
            block_delta: 301,
            caller: world.actors[0],
            msg_value: U256::ZERO,
            args: vec![],
            resolved_args: vec![],
        };

        apply_transition(&mut world, harness_addr, &actions, &mut t);

        assert_eq!(world.timestamp(), initial_ts + U256::from(3600u32));
        assert_eq!(world.block_number(), initial_bn + U256::from(301u32));
    }
}
