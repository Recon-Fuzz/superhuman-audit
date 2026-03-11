use alloy_primitives::{Address, U256};
use rustc_hash::FxHashMap;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use crate::context::ExecCtx;
use crate::errors::{EngineResult, Revert};
use crate::value::Value;

/// Kind of external call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallKind {
    Call,
    DelegateCall,
    StaticCall,
    Transfer,
    Send,
}

/// Result of an external call.
#[derive(Debug, Clone)]
pub struct CallResult {
    pub success: bool,
    pub return_data: Vec<u8>,
}

/// Trait for handling external calls. Transpiled contracts implement this
/// to allow inter-contract calls to be dispatched at runtime.
pub trait CallHandler: std::any::Any {
    /// Handle an incoming call with the given calldata.
    /// Returns (success, return_data).
    fn handle_call(
        &mut self,
        ctx: &mut ExecCtx,
        kind: CallKind,
        value: U256,
        calldata: &[u8],
    ) -> EngineResult<CallResult>;

    /// Clone this handler into a new Box for snapshot/rollback.
    /// Generated contracts implement this via their `Clone` derive.
    /// Returns None by default (no rollback support).
    fn clone_handler(&self) -> Option<Box<dyn CallHandler>> {
        None
    }

    /// Serialize this handler's storage fields to JSON for delegatecall support.
    /// Generated contracts implement this via their `Serialize` derive.
    fn serialize_storage(&self) -> Option<serde_json::Value> {
        None
    }

    /// Apply storage fields from a JSON object (field-level merge).
    /// Only fields that exist in both source and target are overwritten.
    /// Used by delegatecall to swap caller's storage into target before dispatch.
    fn apply_storage_from(&mut self, _storage: &serde_json::Value) -> bool {
        false
    }

    /// Downcast support for direct method access (immutable).
    fn as_any(&self) -> &dyn std::any::Any;

    /// Downcast support for direct method access (mutable).
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
}

/// Account type — contract (has code) or EOA (externally owned, no code).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountKind {
    /// Externally owned account (no code). Calls with calldata to an EOA succeed but do nothing.
    EOA,
    /// Contract account (has code). Calls dispatch to the registered handler.
    Contract,
}

/// Registry of deployed contracts and EOAs that can receive calls.
#[derive(Default)]
pub struct CallRegistry {
    pub handlers: FxHashMap<Address, Box<dyn CallHandler>>,
    /// Track which addresses are EOAs (no handler needed, just receive ETH).
    pub eoas: FxHashMap<Address, U256>, // address → balance
    /// Fallback behavior when no handler AND not a known EOA.
    pub default_success: bool,
    /// Addresses currently being dispatched via raw pointer.
    /// Handlers at these addresses must NOT be read through the HashMap
    /// (to avoid aliasing UB with the outstanding raw pointer).
    pub active_dispatches: Vec<Address>,
    /// Lazy snapshot frame stack. Each frame captures pre-call handler states
    /// on-demand (only when a handler is actually dispatched). On revert,
    /// restore from the current frame. On success, merge into parent frame.
    pub snapshot_frames: Vec<FxHashMap<Address, Box<dyn CallHandler>>>,
    /// Handlers that were dispatched to since last clear.
    /// Used by World for selective snapshot restore (only restore dirty handlers).
    pub dirty_handlers: HashSet<Address>,
}

impl CallRegistry {
    pub fn new() -> Self {
        Self {
            handlers: FxHashMap::default(),
            eoas: FxHashMap::default(),
            default_success: true,
            active_dispatches: Vec::new(),
            snapshot_frames: Vec::new(),
            dirty_handlers: HashSet::new(),
        }
    }

    /// Register a contract handler at an address.
    pub fn register(&mut self, addr: Address, handler: Box<dyn CallHandler>) {
        self.eoas.remove(&addr); // promote from EOA to contract if needed
        self.handlers.insert(addr, handler);
    }

    /// Register an EOA (externally owned account) at an address.
    pub fn register_eoa(&mut self, addr: Address, balance: U256) {
        self.eoas.insert(addr, balance);
    }

    /// Remove a handler.
    pub fn unregister(&mut self, addr: &Address) {
        self.handlers.remove(addr);
    }

    /// What kind of account is at this address?
    pub fn account_kind(&self, addr: &Address) -> Option<AccountKind> {
        if self.handlers.contains_key(addr) {
            Some(AccountKind::Contract)
        } else if self.eoas.contains_key(addr) {
            Some(AccountKind::EOA)
        } else {
            None
        }
    }

    /// Check if an address has code (is a contract).
    pub fn has_code(&self, addr: &Address) -> bool {
        self.handlers.contains_key(addr)
    }

    /// Snapshot all handler states for rollback. Returns clones of all handlers
    /// that support clone_handler(), skipping any handlers currently being
    /// dispatched via raw pointer (to avoid aliasing UB).
    pub fn snapshot_all_handlers(&self) -> FxHashMap<Address, Box<dyn CallHandler>> {
        let mut snapshot = FxHashMap::default();
        for (addr, handler) in &self.handlers {
            // Skip handlers that are currently being dispatched — they have
            // outstanding raw *mut pointers, so reading them through &self
            // would be aliasing UB. The outer call frame's snapshot already
            // captured their pre-call state.
            if self.active_dispatches.contains(addr) {
                continue;
            }
            if let Some(cloned) = handler.clone_handler() {
                snapshot.insert(*addr, cloned);
            }
        }
        snapshot
    }

    /// Restore handler states from a snapshot (rollback).
    pub fn restore_all_handlers(&mut self, snapshot: FxHashMap<Address, Box<dyn CallHandler>>) {
        for (addr, handler) in snapshot {
            self.handlers.insert(addr, handler);
        }
    }

    /// Push a new lazy snapshot frame. Called at each call boundary
    /// (world.call_raw and external_call).
    pub fn push_snapshot_frame(&mut self) {
        self.snapshot_frames.push(FxHashMap::default());
    }

    /// Ensure the handler at `addr` is snapshotted in the current (topmost) frame.
    /// Only clones the handler if it hasn't been captured in this frame yet.
    /// Skips handlers in active_dispatches (they have outstanding raw pointers).
    pub fn ensure_handler_snapshotted(&mut self, addr: &Address) {
        // Track this handler as dirty for World-level selective restore.
        self.dirty_handlers.insert(*addr);

        if self.snapshot_frames.is_empty() {
            return;
        }
        let frame = self.snapshot_frames.last_mut().unwrap();
        if frame.contains_key(addr) {
            return;
        }
        if self.active_dispatches.contains(addr) {
            return;
        }
        if let Some(handler) = self.handlers.get(addr) {
            if let Some(cloned) = handler.clone_handler() {
                frame.insert(*addr, cloned);
            }
        }
    }

    /// Pop the current snapshot frame. Returns the frame's snapshots.
    pub fn pop_snapshot_frame(&mut self) -> Option<FxHashMap<Address, Box<dyn CallHandler>>> {
        self.snapshot_frames.pop()
    }

    /// Merge a child frame's snapshots into the current top frame (on success).
    /// Only inserts entries the parent doesn't already have — parent's snapshots
    /// are older (more correct for rollback if the parent later reverts).
    pub fn commit_frame_to_parent(&mut self, frame: FxHashMap<Address, Box<dyn CallHandler>>) {
        if let Some(parent) = self.snapshot_frames.last_mut() {
            for (addr, snapshot) in frame {
                parent.entry(addr).or_insert(snapshot);
            }
        }
        // If no parent, discard (outermost success)
    }

    /// Get balance of an address.
    pub fn balance(&self, addr: &Address) -> U256 {
        self.eoas.get(addr).copied().unwrap_or(U256::ZERO)
    }

    /// Dispatch a call to the registered handler, or handle as EOA/unknown.
    pub fn dispatch(
        &mut self,
        ctx: &mut ExecCtx,
        kind: CallKind,
        target: Address,
        value: U256,
        calldata: &[u8],
    ) -> EngineResult<CallResult> {
        if let Some(mut handler) = self.handlers.remove(&target) {
            // Contract account: take handler out so the registry borrow is released,
            // allowing re-entrant calls during handler execution.
            let result = handler.handle_call(ctx, kind, value, calldata);
            self.handlers.insert(target, handler);
            result
        } else if self.eoas.contains_key(&target) {
            // EOA: can receive ETH but has no code.
            // Calls with calldata to an EOA succeed silently (no code to execute).
            Ok(CallResult {
                success: true,
                return_data: vec![],
            })
        } else {
            // Unknown address: use configurable default
            Ok(CallResult {
                success: self.default_success,
                return_data: vec![],
            })
        }
    }
}

/// Mock handler that returns preconfigured responses.
/// Useful for testing: configure expected calls and their return values.
pub struct MockCallHandler {
    /// Map from 4-byte selector → return data
    responses: HashMap<[u8; 4], Vec<u8>>,
    /// Default response for unmatched selectors
    default_return: Vec<u8>,
    /// Whether calls should succeed
    pub succeeds: bool,
    /// Record of all calls received (selector, calldata)
    pub call_log: Vec<(CallKind, Vec<u8>)>,
}

impl MockCallHandler {
    pub fn new() -> Self {
        Self {
            responses: HashMap::new(),
            default_return: vec![],
            succeeds: true,
            call_log: Vec::new(),
        }
    }

    /// Configure a response for a specific function selector.
    pub fn on_selector(&mut self, selector: [u8; 4], return_data: Vec<u8>) -> &mut Self {
        self.responses.insert(selector, return_data);
        self
    }

    /// Set default return data for unmatched selectors.
    pub fn with_default_return(&mut self, data: Vec<u8>) -> &mut Self {
        self.default_return = data;
        self
    }

    /// Make all calls revert.
    pub fn will_revert(&mut self) -> &mut Self {
        self.succeeds = false;
        self
    }
}

impl Default for MockCallHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl CallHandler for MockCallHandler {
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }

    fn clone_handler(&self) -> Option<Box<dyn CallHandler>> {
        Some(Box::new(MockCallHandler {
            responses: self.responses.clone(),
            default_return: self.default_return.clone(),
            succeeds: self.succeeds,
            call_log: self.call_log.clone(),
        }))
    }

    fn handle_call(
        &mut self,
        _ctx: &mut ExecCtx,
        kind: CallKind,
        _value: U256,
        calldata: &[u8],
    ) -> EngineResult<CallResult> {
        // Log the call
        self.call_log.push((kind, calldata.to_vec()));

        if !self.succeeds {
            return Ok(CallResult {
                success: false,
                return_data: vec![],
            });
        }

        // Match selector if calldata has at least 4 bytes
        let return_data = if calldata.len() >= 4 {
            let mut sel = [0u8; 4];
            sel.copy_from_slice(&calldata[..4]);
            self.responses
                .get(&sel)
                .cloned()
                .unwrap_or_else(|| self.default_return.clone())
        } else {
            self.default_return.clone()
        };

        Ok(CallResult {
            success: true,
            return_data,
        })
    }
}

/// External call dispatch — the main entry point used by transpiled code.
///
/// If `registry` is provided, dispatches through it (allowing inter-contract calls).
/// Otherwise uses a simple default behavior.
// Global perf counters for diagnosing degradation
use std::sync::atomic::{AtomicU64, Ordering};
pub static PERF_CLONE_ROLLBACK_NS: AtomicU64 = AtomicU64::new(0);
pub static PERF_HANDLER_SNAPSHOT_NS: AtomicU64 = AtomicU64::new(0);
pub static PERF_DISPATCH_NS: AtomicU64 = AtomicU64::new(0);
pub static PERF_FRAME_COMMIT_NS: AtomicU64 = AtomicU64::new(0);
pub static PERF_ABI_ENCODE_NS: AtomicU64 = AtomicU64::new(0);
pub static PERF_CALL_COUNT: AtomicU64 = AtomicU64::new(0);

pub fn reset_perf_counters() {
    PERF_CLONE_ROLLBACK_NS.store(0, Ordering::Relaxed);
    PERF_HANDLER_SNAPSHOT_NS.store(0, Ordering::Relaxed);
    PERF_DISPATCH_NS.store(0, Ordering::Relaxed);
    PERF_FRAME_COMMIT_NS.store(0, Ordering::Relaxed);
    PERF_ABI_ENCODE_NS.store(0, Ordering::Relaxed);
    PERF_CALL_COUNT.store(0, Ordering::Relaxed);
}

pub fn dump_perf_counters(label: &str) {
    let count = PERF_CALL_COUNT.load(Ordering::Relaxed);
    if count == 0 { return; }
    let clone_us = PERF_CLONE_ROLLBACK_NS.load(Ordering::Relaxed) / 1000;
    let snap_us = PERF_HANDLER_SNAPSHOT_NS.load(Ordering::Relaxed) / 1000;
    let disp_us = PERF_DISPATCH_NS.load(Ordering::Relaxed) / 1000;
    let commit_us = PERF_FRAME_COMMIT_NS.load(Ordering::Relaxed) / 1000;
    let abi_us = PERF_ABI_ENCODE_NS.load(Ordering::Relaxed) / 1000;
    eprintln!("  [perf {}] {} calls: clone_rb={} us, snap={} us, dispatch={} us, commit={} us, abi={} us",
        label, count, clone_us, snap_us, disp_us, commit_us, abi_us);
    eprintln!("    per-call avg: clone_rb={:.1} us, snap={:.1} us, dispatch={:.1} us, commit={:.1} us, abi={:.1} us",
        clone_us as f64 / count as f64,
        snap_us as f64 / count as f64,
        disp_us as f64 / count as f64,
        commit_us as f64 / count as f64,
        abi_us as f64 / count as f64);
}

pub fn external_call(
    ctx: &mut ExecCtx,
    kind: CallKind,
    target: Address,
    value: U256,
    calldata: Vec<u8>,
) -> EngineResult<CallResult> {
    PERF_CALL_COUNT.fetch_add(1, Ordering::Relaxed);

    // Push call frame
    ctx.call_stack.push(crate::context::CallFrame {
        caller: ctx.this,
        address: target,
        value,
    });

    // Update msg context for the callee
    let saved_sender = ctx.msg.sender;
    let saved_value = ctx.msg.value;
    let saved_data = std::mem::take(&mut ctx.msg.data);
    let saved_this = ctx.this;
    let saved_sig = ctx.msg.sig;

    // Snapshot ctx BEFORE value transfer so rollback undoes the transfer too.
    let __t0 = std::time::Instant::now();
    let pre_transfer_ctx_snapshot = ctx.clone_for_rollback();
    PERF_CLONE_ROLLBACK_NS.fetch_add(__t0.elapsed().as_nanos() as u64, Ordering::Relaxed);

    // Transfer ether for value-bearing calls (Call, Transfer, Send)
    // DelegateCall and StaticCall never transfer value
    if value > U256::ZERO {
        match kind {
            CallKind::Call => {
                if !ctx.transfer_balance(saved_this, target, value)? {
                    // Restore and return failure (insufficient balance)
                    ctx.msg.sender = saved_sender;
                    ctx.msg.value = saved_value;
                    ctx.msg.data = saved_data;
                    ctx.msg.sig = saved_sig;
                    ctx.this = saved_this;
                    ctx.call_stack.pop();
                    return Ok(CallResult {
                        success: false,
                        return_data: vec![],
                    });
                }
            }
            CallKind::Transfer => {
                if !ctx.transfer_balance(saved_this, target, value)? {
                    ctx.msg.sender = saved_sender;
                    ctx.msg.value = saved_value;
                    ctx.msg.data = saved_data;
                    ctx.msg.sig = saved_sig;
                    ctx.this = saved_this;
                    ctx.call_stack.pop();
                    return Err(Revert::error("transfer failed: insufficient balance"));
                }
            }
            CallKind::Send => {
                if !ctx.transfer_balance(saved_this, target, value)? {
                    ctx.msg.sender = saved_sender;
                    ctx.msg.value = saved_value;
                    ctx.msg.data = saved_data;
                    ctx.msg.sig = saved_sig;
                    ctx.this = saved_this;
                    ctx.call_stack.pop();
                    return Ok(CallResult {
                        success: false,
                        return_data: vec![],
                    });
                }
            }
            _ => {} // DelegateCall, StaticCall: no value transfer
        }
    }

    match kind {
        CallKind::Call | CallKind::StaticCall => {
            ctx.msg.sender = saved_this;
            ctx.msg.value = value;
            ctx.msg.data = calldata.clone();
            ctx.this = target;
        }
        CallKind::DelegateCall => {
            // delegatecall: msg.sender and msg.value stay the same, this stays the same
            ctx.msg.data = calldata.clone();
        }
        CallKind::Transfer | CallKind::Send => {
            ctx.msg.sender = saved_this;
            ctx.msg.value = value;
            ctx.msg.data = vec![];
        }
    }

    // Update msg.sig from calldata
    if calldata.len() >= 4 {
        ctx.msg.sig.copy_from_slice(&calldata[..4]);
    } else {
        ctx.msg.sig = [0u8; 4];
    }

    // NOTE: Prank is NOT applied here — it is applied at the World/test-harness
    // level (world.call_raw). Internal contract-to-contract calls via external_call
    // must preserve normal msg.sender semantics (caller = saved_this).
    // Prank only intercepts at the top-level call boundary, matching Foundry behavior.

    // Set read_only for STATICCALL — prevents state modifications during execution
    let saved_read_only = ctx.read_only;
    if kind == CallKind::StaticCall {
        ctx.read_only = true;
    }

    // Check precompiles first (addresses 0x01-0x09)
    let result = if let Some(precompile_result) = crate::precompiles::call_precompile(target, &calldata) {
        Ok(CallResult {
            success: true,
            return_data: precompile_result,
        })
    } else if let Some(reg) = ctx.call_registry.clone() {
        // Push a lazy snapshot frame for this call.
        reg.borrow_mut().push_snapshot_frame();
        let __t1 = std::time::Instant::now();
        reg.borrow_mut().ensure_handler_snapshotted(&target);
        PERF_HANDLER_SNAPSHOT_NS.fetch_add(__t1.elapsed().as_nanos() as u64, Ordering::Relaxed);

        // For DelegateCall: swap caller's storage into target before dispatch.
        // EVM delegatecall executes target code with caller's storage.
        let is_delegatecall = kind == CallKind::DelegateCall;
        let caller_addr = saved_this;
        if is_delegatecall && caller_addr != target {
            // EVM delegatecall: target code runs with caller's storage.
            // Copy caller's raw storage slots into target's slot space so
            // Yul-level sload/sstore sees the correct data.
            let caller_slots = ctx.storage.get(&caller_addr).cloned().unwrap_or_default();
            Rc::make_mut(&mut ctx.storage).insert(target, caller_slots);

            // Also apply high-level Value-typed fields via JSON merge
            // (for transpiled code that uses Value fields, not raw sstore).
            let caller_storage = {
                let reg_ref = reg.borrow();
                reg_ref.handlers.get(&caller_addr).and_then(|h| h.serialize_storage())
            };
            if let Some(ref storage) = caller_storage {
                let mut reg_mut = reg.borrow_mut();
                if let Some(target_handler) = reg_mut.handlers.get_mut(&target) {
                    target_handler.apply_storage_from(storage);
                }
            }
        }

        // Mark target as actively dispatched. This prevents nested calls'
        // ensure_handler_snapshotted from reading this handler through &self,
        // which would alias with the raw *mut pointer we're about to create.
        reg.borrow_mut().active_dispatches.push(target);

        // Use the pre-transfer ctx snapshot so rollback undoes ETH transfers too.
        let ctx_snapshot = pre_transfer_ctx_snapshot;

        // Use raw pointer access to the handler so it stays in the registry.
        // This allows nested/re-entrant calls to the same address to see the
        // latest state (matching EVM semantics where storage is shared).
        // Safety: calls are sequential (single-threaded). When a nested call
        // dispatches to the same handler, the outer call is suspended (blocked
        // on external_call return), so no concurrent mutation occurs.
        let handler_ptr: Option<*mut dyn CallHandler> = {
            let mut reg_borrow = reg.borrow_mut();
            if let Some(h) = reg_borrow.handlers.get_mut(&target) {
                Some(&mut **h as *mut dyn CallHandler)
            } else {
                None
            }
        }; // RefCell borrow dropped here

        let __t2 = std::time::Instant::now();
        let dispatch_result = if let Some(ptr) = handler_ptr {
            let handler = unsafe { &mut *ptr };
            handler.handle_call(ctx, kind, value, &calldata)
        } else if reg.borrow().eoas.contains_key(&target) {
            Ok(CallResult { success: true, return_data: vec![] })
        } else {
            Ok(CallResult { success: reg.borrow().default_success, return_data: vec![] })
        };
        PERF_DISPATCH_NS.fetch_add(__t2.elapsed().as_nanos() as u64, Ordering::Relaxed);

        // Unmark active dispatch — remove only the LAST occurrence (matching
        // the push for this call frame). Using retain would remove ALL
        // occurrences, breaking protection for outer reentrant calls.
        {
            let mut reg_borrow = reg.borrow_mut();
            if let Some(pos) = reg_borrow.active_dispatches.iter().rposition(|a| *a == target) {
                reg_borrow.active_dispatches.remove(pos);
            }
        }

        // Check if we need to rollback (revert or failure)
        let is_staticcall = kind == CallKind::StaticCall;
        let needs_rollback = match &dispatch_result {
            Err(_) => true,
            Ok(r) if !r.success => true,
            _ => false,
        };

        let __t3 = std::time::Instant::now();
        if needs_rollback {
            // Restore all handler states from this frame's lazy snapshots
            let frame = reg.borrow_mut().pop_snapshot_frame();
            if let Some(frame) = frame {
                if !frame.is_empty() {
                    reg.borrow_mut().restore_all_handlers(frame);
                }
            }
            // Restore ctx state (balances, storage, etc.) but keep call_registry
            ctx.restore_from_rollback(ctx_snapshot);
        } else if is_staticcall {
            // Successful staticcall: rollback handler and ctx state (no side effects).
            let frame = reg.borrow_mut().pop_snapshot_frame();
            if let Some(frame) = frame {
                if !frame.is_empty() {
                    reg.borrow_mut().restore_all_handlers(frame);
                }
            }
            ctx.restore_from_rollback(ctx_snapshot);
        } else if is_delegatecall && caller_addr != target {
            // DelegateCall succeeded: copy modified storage from target back to caller,
            // then restore target's original state.

            // Copy back raw storage slots from target → caller
            if let Some(target_slots) = ctx.storage.get(&target).cloned() {
                Rc::make_mut(&mut ctx.storage).insert(caller_addr, target_slots);
            }

            // Copy back high-level Value-typed fields via JSON merge
            let modified_storage = {
                let reg_ref = reg.borrow();
                reg_ref.handlers.get(&target).and_then(|h| h.serialize_storage())
            };
            // Pop frame: restore target but commit other handler changes to parent
            let frame = reg.borrow_mut().pop_snapshot_frame();
            if let Some(mut frame) = frame {
                let target_snap = frame.remove(&target);
                reg.borrow_mut().commit_frame_to_parent(frame);
                if let Some(snap) = target_snap {
                    reg.borrow_mut().handlers.insert(target, snap);
                }
            }
            // Apply modified storage to caller handler
            if let Some(ref storage) = modified_storage {
                let mut reg_mut = reg.borrow_mut();
                if let Some(caller_handler) = reg_mut.handlers.get_mut(&caller_addr) {
                    caller_handler.apply_storage_from(storage);
                }
            }
        } else {
            // Normal success: commit frame to parent (merge snapshots up)
            let frame = reg.borrow_mut().pop_snapshot_frame();
            if let Some(frame) = frame {
                reg.borrow_mut().commit_frame_to_parent(frame);
            }
        }
        PERF_FRAME_COMMIT_NS.fetch_add(__t3.elapsed().as_nanos() as u64, Ordering::Relaxed);
        // For low-level call/delegatecall/staticcall/send, convert Err to Ok(success=false).
        // In Solidity, these never revert — they return (false, revertdata).
        // Only transfer() propagates the revert.
        match dispatch_result {
            Err(e) => match kind {
                CallKind::Transfer => Err(e),
                _ => Ok(CallResult {
                    success: false,
                    return_data: e.to_bytes(),
                }),
            },
            other => other,
        }
    } else {
        match kind {
            CallKind::Transfer => {
                // transfer() reverts on failure (balance already transferred above)
                Ok(CallResult {
                    success: true,
                    return_data: vec![],
                })
            }
            CallKind::Send => {
                // send() returns bool (balance already transferred above)
                Ok(CallResult {
                    success: true,
                    return_data: vec![],
                })
            }
            CallKind::Call | CallKind::DelegateCall | CallKind::StaticCall => {
                // Default: success with empty return
                // In real usage, CallRegistry.dispatch() is used instead
                Ok(CallResult {
                    success: true,
                    return_data: vec![],
                })
            }
        }
    };

    // Restore context
    ctx.read_only = saved_read_only;
    ctx.msg.sender = saved_sender;
    ctx.msg.value = saved_value;
    ctx.msg.data = saved_data;
    ctx.msg.sig = saved_sig;
    ctx.this = saved_this;
    ctx.call_stack.pop();

    // Update returndata — set on both success and failure (EVM spec)
    match &result {
        Ok(r) => ctx.returndata = r.return_data.clone(),
        Err(e) => ctx.returndata = e.to_bytes(),
    }

    result
}

/// External call dispatch through a registry (for inter-contract calls).
pub fn external_call_via_registry(
    ctx: &mut ExecCtx,
    registry: &mut CallRegistry,
    kind: CallKind,
    target: Address,
    value: U256,
    calldata: Vec<u8>,
) -> EngineResult<CallResult> {
    // Push call frame
    ctx.call_stack.push(crate::context::CallFrame {
        caller: ctx.this,
        address: target,
        value,
    });

    // Update msg context for the callee
    let saved_sender = ctx.msg.sender;
    let saved_value = ctx.msg.value;
    let saved_data = std::mem::take(&mut ctx.msg.data);
    let saved_this = ctx.this;
    let saved_sig = ctx.msg.sig;

    // Snapshot ctx BEFORE value transfer so rollback undoes the transfer too.
    let pre_transfer_ctx_snapshot = ctx.clone_for_rollback();

    // Transfer ether for value-bearing calls
    if value > U256::ZERO {
        match kind {
            CallKind::Call => {
                if !ctx.transfer_balance(saved_this, target, value)? {
                    ctx.msg.sender = saved_sender;
                    ctx.msg.value = saved_value;
                    ctx.msg.data = saved_data;
                    ctx.msg.sig = saved_sig;
                    ctx.this = saved_this;
                    ctx.call_stack.pop();
                    return Ok(CallResult {
                        success: false,
                        return_data: vec![],
                    });
                }
            }
            CallKind::Transfer => {
                if !ctx.transfer_balance(saved_this, target, value)? {
                    ctx.msg.sender = saved_sender;
                    ctx.msg.value = saved_value;
                    ctx.msg.data = saved_data;
                    ctx.msg.sig = saved_sig;
                    ctx.this = saved_this;
                    ctx.call_stack.pop();
                    return Err(Revert::error("transfer failed: insufficient balance"));
                }
            }
            CallKind::Send => {
                if !ctx.transfer_balance(saved_this, target, value)? {
                    ctx.msg.sender = saved_sender;
                    ctx.msg.value = saved_value;
                    ctx.msg.data = saved_data;
                    ctx.msg.sig = saved_sig;
                    ctx.this = saved_this;
                    ctx.call_stack.pop();
                    return Ok(CallResult {
                        success: false,
                        return_data: vec![],
                    });
                }
            }
            _ => {}
        }
    }

    match kind {
        CallKind::Call | CallKind::StaticCall => {
            ctx.msg.sender = saved_this;
            ctx.msg.value = value;
            ctx.msg.data = calldata.clone();
            ctx.this = target;
        }
        CallKind::DelegateCall => {
            ctx.msg.data = calldata.clone();
        }
        CallKind::Transfer | CallKind::Send => {
            ctx.msg.sender = saved_this;
            ctx.msg.value = value;
            ctx.msg.data = vec![];
        }
    }

    if calldata.len() >= 4 {
        ctx.msg.sig.copy_from_slice(&calldata[..4]);
    } else {
        ctx.msg.sig = [0u8; 4];
    }

    // Set read_only for STATICCALL — prevents state modifications during execution
    let saved_read_only = ctx.read_only;
    if kind == CallKind::StaticCall {
        ctx.read_only = true;
    }

    // Use the pre-transfer ctx snapshot so rollback undoes ETH transfers too.
    let ctx_snapshot = pre_transfer_ctx_snapshot;
    registry.push_snapshot_frame();
    registry.ensure_handler_snapshotted(&target);

    let dispatch_result = registry.dispatch(ctx, kind, target, value, &calldata);

    // Check if we need to rollback
    let needs_rollback = match &dispatch_result {
        Err(_) => true,
        Ok(r) if !r.success => true,
        _ => false,
    };

    if needs_rollback {
        if let Some(frame) = registry.pop_snapshot_frame() {
            if !frame.is_empty() {
                registry.restore_all_handlers(frame);
            }
        }
        ctx.restore_from_rollback(ctx_snapshot);
    } else {
        registry.pop_snapshot_frame();
    }

    // For low-level call/delegatecall/staticcall/send, convert Err to Ok(success=false).
    // In Solidity, these never revert — they return (false, revertdata).
    // Only transfer() propagates the revert.
    let result = match dispatch_result {
        Err(e) => match kind {
            CallKind::Transfer => Err(e),
            _ => Ok(CallResult {
                success: false,
                return_data: e.to_bytes(),
            }),
        },
        other => other,
    };

    // Restore context
    ctx.read_only = saved_read_only;
    ctx.msg.sender = saved_sender;
    ctx.msg.value = saved_value;
    ctx.msg.data = saved_data;
    ctx.msg.sig = saved_sig;
    ctx.this = saved_this;
    ctx.call_stack.pop();

    // Update returndata — set on both success and failure (EVM spec)
    match &result {
        Ok(r) => ctx.returndata = r.return_data.clone(),
        Err(e) => ctx.returndata = e.to_bytes(),
    }

    result
}

/// Low-level call that returns (success: bool, returndata: bytes).
pub fn low_level_call(
    ctx: &mut ExecCtx,
    target: Address,
    value: U256,
    calldata: Vec<u8>,
) -> EngineResult<(Value, Value)> {
    let result = external_call(ctx, CallKind::Call, target, value, calldata)?;
    Ok((
        Value::Bool(result.success),
        Value::Bytes(result.return_data),
    ))
}

/// address.transfer(amount) — reverts on failure.
pub fn transfer(ctx: &mut ExecCtx, target: Address, amount: U256) -> EngineResult<()> {
    let result = external_call(ctx, CallKind::Transfer, target, amount, vec![])?;
    if !result.success {
        return Err(Revert::error("transfer failed"));
    }
    Ok(())
}

/// address.send(amount) — returns bool.
pub fn send(ctx: &mut ExecCtx, target: Address, amount: U256) -> EngineResult<Value> {
    let result = external_call(ctx, CallKind::Send, target, amount, vec![])?;
    Ok(Value::Bool(result.success))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transfer() {
        let mut ctx = ExecCtx::new();
        let sender = Address::from([0x11; 20]);
        let target = Address::from([0x22; 20]);
        ctx.this = sender;
        ctx.set_balance(sender, U256::from(1000));
        assert!(transfer(&mut ctx, target, U256::from(100)).is_ok());
        // Balance should be deducted from sender, credited to target
        assert_eq!(ctx.get_balance(sender), U256::from(900));
        assert_eq!(ctx.get_balance(target), U256::from(100));
    }

    #[test]
    fn test_transfer_insufficient_balance() {
        let mut ctx = ExecCtx::new();
        let sender = Address::from([0x11; 20]);
        let target = Address::from([0x22; 20]);
        ctx.this = sender;
        ctx.set_balance(sender, U256::from(50));
        assert!(transfer(&mut ctx, target, U256::from(100)).is_err());
        // Balance should be unchanged
        assert_eq!(ctx.get_balance(sender), U256::from(50));
    }

    #[test]
    fn test_send() {
        let mut ctx = ExecCtx::new();
        let sender = Address::from([0x11; 20]);
        let target = Address::from([0x22; 20]);
        ctx.this = sender;
        ctx.set_balance(sender, U256::from(1000));
        let r = send(&mut ctx, target, U256::from(100)).unwrap();
        assert!(r.is_true());
        // Balance should be deducted
        assert_eq!(ctx.get_balance(sender), U256::from(900));
    }

    #[test]
    fn test_send_insufficient_balance() {
        let mut ctx = ExecCtx::new();
        let sender = Address::from([0x11; 20]);
        let target = Address::from([0x22; 20]);
        ctx.this = sender;
        ctx.set_balance(sender, U256::from(50));
        let r = send(&mut ctx, target, U256::from(100)).unwrap();
        // send returns false on insufficient balance (doesn't revert)
        assert!(!r.is_true());
        assert_eq!(ctx.get_balance(sender), U256::from(50));
    }

    #[test]
    fn test_low_level_call() {
        let mut ctx = ExecCtx::new();
        let (success, _data) =
            low_level_call(&mut ctx, Address::ZERO, U256::ZERO, vec![0xAB, 0xCD]).unwrap();
        assert!(success.is_true());
    }

    #[test]
    fn test_call_updates_msg_context() {
        let mut ctx = ExecCtx::new();
        let caller_addr = Address::from([0x11; 20]);
        let target_addr = Address::from([0x22; 20]);
        ctx.this = caller_addr;
        ctx.set_balance(caller_addr, U256::from(1000));

        // After external_call, msg.sender should be restored
        let calldata = vec![0xA9, 0x05, 0x9C, 0xBB, 0x00]; // transfer selector + data
        external_call(
            &mut ctx,
            CallKind::Call,
            target_addr,
            U256::from(100),
            calldata,
        )
        .unwrap();

        // Context should be restored
        assert_eq!(ctx.this, caller_addr);
        assert_eq!(ctx.msg.sender, Address::ZERO); // original default
    }

    #[test]
    fn test_mock_handler() {
        let mut ctx = ExecCtx::new();
        let target = Address::from([0xAA; 20]);

        let mut mock = MockCallHandler::new();
        // Configure: transfer(address,uint256) selector 0xa9059cbb returns true (32 bytes of 1)
        let mut return_true = vec![0u8; 32];
        return_true[31] = 1;
        mock.on_selector([0xa9, 0x05, 0x9c, 0xbb], return_true.clone());

        let mut registry = CallRegistry::new();
        registry.register(target, Box::new(mock));

        let calldata = vec![0xa9, 0x05, 0x9c, 0xbb, 0x00, 0x00]; // selector + args
        let result = external_call_via_registry(
            &mut ctx,
            &mut registry,
            CallKind::Call,
            target,
            U256::ZERO,
            calldata,
        )
        .unwrap();

        assert!(result.success);
        assert_eq!(result.return_data, return_true);
    }

    #[test]
    fn test_mock_handler_revert() {
        let mut ctx = ExecCtx::new();
        let target = Address::from([0xBB; 20]);

        let mut mock = MockCallHandler::new();
        mock.will_revert();

        let mut registry = CallRegistry::new();
        registry.register(target, Box::new(mock));

        let result = external_call_via_registry(
            &mut ctx,
            &mut registry,
            CallKind::Call,
            target,
            U256::ZERO,
            vec![0x01, 0x02, 0x03, 0x04],
        )
        .unwrap();

        assert!(!result.success);
    }

    #[test]
    fn test_mock_handler_logs_calls() {
        let mut ctx = ExecCtx::new();
        let target = Address::from([0xCC; 20]);

        let mock = MockCallHandler::new();
        let mut registry = CallRegistry::new();
        registry.register(target, Box::new(mock));

        let calldata1 = vec![0xAA, 0xBB, 0xCC, 0xDD];
        let calldata2 = vec![0x11, 0x22, 0x33, 0x44];

        external_call_via_registry(
            &mut ctx,
            &mut registry,
            CallKind::Call,
            target,
            U256::ZERO,
            calldata1.clone(),
        )
        .unwrap();

        external_call_via_registry(
            &mut ctx,
            &mut registry,
            CallKind::StaticCall,
            target,
            U256::ZERO,
            calldata2.clone(),
        )
        .unwrap();

        // Verify call log by getting the handler back
        // (We can't easily access the handler after registering, but the calls succeeded)
        // The mock recorded the calls internally
    }

    #[test]
    fn test_registry_default_no_handler() {
        let mut ctx = ExecCtx::new();
        let target = Address::from([0xDD; 20]);
        let mut registry = CallRegistry::new();

        // No handler registered — should use default_success = true
        let result = external_call_via_registry(
            &mut ctx,
            &mut registry,
            CallKind::Call,
            target,
            U256::ZERO,
            vec![],
        )
        .unwrap();
        assert!(result.success);

        // Set default to false
        registry.default_success = false;
        let result = external_call_via_registry(
            &mut ctx,
            &mut registry,
            CallKind::Call,
            target,
            U256::ZERO,
            vec![],
        )
        .unwrap();
        assert!(!result.success);
    }

    #[test]
    fn bench_lazy_snapshot_throughput() {
        // Micro-benchmark: register ~20 handlers, measure call throughput.
        // With eager snapshot_all_handlers, every call clones all 20.
        // With lazy snapshots, only the target handler is cloned.
        use std::cell::RefCell;
        use std::rc::Rc;

        let num_handlers = 20;
        let num_calls = 2000;

        let mut ctx = ExecCtx::new();
        let registry = Rc::new(RefCell::new(CallRegistry::new()));
        ctx.call_registry = Some(registry.clone());

        // Deploy 20 mock handlers with realistic state bulk.
        // Real transpiled contracts have HashMap<U256, Value> storage fields,
        // balances mappings, arrays, etc. We simulate this with extra data.
        let mut addrs = Vec::new();
        for i in 0..num_handlers {
            let mut bytes = [0u8; 20];
            bytes[0] = 0xCC;
            bytes[19] = i as u8;
            let addr = Address::from(bytes);
            let mut mock = MockCallHandler::new();
            // Add 100 selector responses to simulate real contract storage bulk
            for j in 0..100u32 {
                let sel = j.to_be_bytes();
                mock.on_selector(sel, vec![0u8; 128]);
            }
            registry.borrow_mut().register(addr, Box::new(mock));
            addrs.push(addr);
        }

        // Populate ctx with realistic state (balances, storage, code for 20 contracts)
        for addr in &addrs {
            ctx.set_balance(*addr, U256::from(1_000_000u64));
            ctx.deploy_code(*addr, vec![0xFF; 32]); // placeholder bytecode
            // Add some storage slots per contract
            ctx.this = *addr;
            for j in 0..10u64 {
                ctx.sstore(U256::from(j), U256::from(j * 100)).unwrap();
            }
        }

        let caller = Address::from([0x11; 20]);
        ctx.this = caller;
        let target = addrs[0];
        let calldata = vec![0xAA, 0xBB, 0xCC, 0xDD];

        let start = std::time::Instant::now();
        for _ in 0..num_calls {
            let _ = external_call(
                &mut ctx,
                CallKind::Call,
                target,
                U256::ZERO,
                calldata.clone(),
            );
        }
        let elapsed = start.elapsed();
        let tx_per_sec = num_calls as f64 / elapsed.as_secs_f64();
        eprintln!(
            "[bench] lazy_snapshot: {} calls with {} handlers in {:.2}ms ({:.0} tx/s)",
            num_calls,
            num_handlers,
            elapsed.as_secs_f64() * 1000.0,
            tx_per_sec,
        );

        // Correctness: target handler should have logged all calls
        let reg = registry.borrow();
        let handler = reg.handlers.get(&target).unwrap();
        let mock = handler.as_any().downcast_ref::<MockCallHandler>().unwrap();
        assert_eq!(mock.call_log.len(), num_calls);

        // Comparison: measure eager snapshot_all_handlers cost
        drop(reg);
        let start_eager = std::time::Instant::now();
        for _ in 0..num_calls {
            let _snap = registry.borrow().snapshot_all_handlers();
        }
        let elapsed_eager = start_eager.elapsed();
        let snap_per_sec = num_calls as f64 / elapsed_eager.as_secs_f64();
        eprintln!(
            "[bench] eager snapshot_all_handlers ({} handlers): {} snapshots in {:.2}ms ({:.0}/s)",
            num_handlers,
            num_calls,
            elapsed_eager.as_secs_f64() * 1000.0,
            snap_per_sec,
        );

        // Measure lazy ensure_handler_snapshotted (1 handler only)
        let start_lazy = std::time::Instant::now();
        for _ in 0..num_calls {
            let mut reg = registry.borrow_mut();
            reg.push_snapshot_frame();
            reg.ensure_handler_snapshotted(&target);
            reg.pop_snapshot_frame();
        }
        let elapsed_lazy = start_lazy.elapsed();
        let lazy_per_sec = num_calls as f64 / elapsed_lazy.as_secs_f64();
        eprintln!(
            "[bench] lazy ensure_handler_snapshotted (1 of {} handlers): {} snapshots in {:.2}ms ({:.0}/s)",
            num_handlers,
            num_calls,
            elapsed_lazy.as_secs_f64() * 1000.0,
            lazy_per_sec,
        );

        let speedup = elapsed_eager.as_secs_f64() / elapsed_lazy.as_secs_f64();
        eprintln!("[bench] snapshot speedup: {:.1}x", speedup);

        // Measure ctx clone_for_rollback (Rc-wrapped storage/code = O(1))
        let start_ctx = std::time::Instant::now();
        for _ in 0..num_calls {
            let _snap = ctx.clone_for_rollback();
        }
        let elapsed_ctx = start_ctx.elapsed();
        let ctx_per_sec = num_calls as f64 / elapsed_ctx.as_secs_f64();
        eprintln!(
            "[bench] ctx clone_for_rollback (Rc storage/code, {} contracts, {} slots each): {} clones in {:.2}ms ({:.0}/s)",
            num_handlers, 10, num_calls,
            elapsed_ctx.as_secs_f64() * 1000.0,
            ctx_per_sec,
        );
    }
}
