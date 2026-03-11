use alloy_primitives::{Address, U256};
use rustc_hash::FxHashMap;
use std::collections::HashSet;
use std::cell::RefCell;
use std::rc::Rc;
use crate::value::Value;
use crate::calls::CallRegistry;
use crate::memory::Memory;
use crate::storage_oracle::KeccakLog;

/// Arithmetic overflow mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArithMode {
    /// Solidity >= 0.8.0 default: revert on overflow.
    Checked,
    /// `unchecked { }` blocks or Solidity < 0.8.0: wrapping.
    Unchecked,
}

/// Message context (msg.*).
#[derive(Debug, Clone)]
pub struct MsgCtx {
    pub sender: Address,
    pub value: U256,
    pub data: Vec<u8>,
    pub sig: [u8; 4],
}

impl Default for MsgCtx {
    fn default() -> Self {
        Self {
            sender: Address::ZERO,
            value: U256::ZERO,
            data: Vec::new(),
            sig: [0u8; 4],
        }
    }
}

/// Block context (block.*).
#[derive(Debug, Clone)]
pub struct BlockCtx {
    pub timestamp: U256,
    pub number: U256,
    pub coinbase: Address,
    pub chainid: U256,
    pub basefee: U256,
    pub gaslimit: U256,
    pub prevrandao: U256,
    /// EIP-4844 blob base fee.
    pub blobbasefee: U256,
}

impl Default for BlockCtx {
    fn default() -> Self {
        Self {
            timestamp: U256::from(1_700_000_000u64),
            number: U256::from(18_000_000u64),
            coinbase: Address::ZERO,
            chainid: U256::from(1),
            basefee: U256::from(30_000_000_000u64), // 30 gwei
            gaslimit: U256::from(30_000_000u64),
            prevrandao: U256::ZERO,
            blobbasefee: U256::from(1u64),
        }
    }
}

/// Transaction context (tx.*).
#[derive(Debug, Clone)]
pub struct TxCtx {
    pub origin: Address,
    pub gasprice: U256,
}

impl Default for TxCtx {
    fn default() -> Self {
        Self {
            origin: Address::ZERO,
            gasprice: U256::from(30_000_000_000u64),
        }
    }
}

/// Call frame in the call stack.
#[derive(Debug, Clone)]
pub struct CallFrame {
    pub caller: Address,
    pub address: Address,
    pub value: U256,
}

/// Emitted event log.
#[derive(Debug, Clone)]
pub struct EmittedEvent {
    pub address: Address,
    pub topics: Vec<[u8; 32]>,
    pub data: Vec<u8>,
}

/// Per-contract storage.
#[derive(Debug, Clone, Default)]
pub struct ContractStorage {
    pub slots: FxHashMap<U256, U256>,
}

/// Foundry-compatible VM cheatcode state, accessible from inside transpiled code.
#[derive(Debug, Clone, Default)]
pub struct VmState {
    /// Active prank (overrides msg.sender).
    pub prank: Option<PrankInfo>,
    /// Set to true by vm.assume(false) — signals caller to skip this transition.
    pub assume_failed: bool,
}

/// Prank info: override msg.sender for one or all subsequent calls.
#[derive(Debug, Clone)]
pub struct PrankInfo {
    pub sender: Address,
    /// If true, prank persists across calls until stopPrank().
    pub persistent: bool,
}

/// RAII guard that restores `ArithMode` on drop.
/// Ensures the arith mode is restored even on early return/break/continue/`?`.
///
/// Uses a raw pointer to the `arith_mode` field so the caller can continue
/// using `ctx` normally while the guard is alive.
///
/// # Safety
/// The `arith_mode` field must remain valid for the lifetime of this guard.
/// This is guaranteed when `ctx` is a `&mut ExecCtx` parameter that outlives
/// the guard's scope.
pub struct ArithGuard {
    arith_mode_ptr: *mut ArithMode,
    saved: ArithMode,
}

impl ArithGuard {
    /// Save the current arith_mode and set it to the given `mode`.
    ///
    /// # Safety
    /// Caller must ensure the `arith_mode` reference remains valid for the
    /// lifetime of the returned guard.
    pub unsafe fn enter(arith_mode: &mut ArithMode, mode: ArithMode) -> Self {
        let saved = *arith_mode;
        let ptr = arith_mode as *mut ArithMode;
        *arith_mode = mode;
        Self { arith_mode_ptr: ptr, saved }
    }

    /// Save the current arith_mode and set it to `Unchecked`.
    ///
    /// # Safety
    /// Caller must ensure the `arith_mode` reference remains valid for the
    /// lifetime of the returned guard.
    pub unsafe fn enter_unchecked(arith_mode: &mut ArithMode) -> Self {
        Self::enter(arith_mode, ArithMode::Unchecked)
    }

    /// Save the current arith_mode and set it to `Checked`.
    /// Used at function entry to enforce lexical scoping of arithmetic mode.
    ///
    /// # Safety
    /// Caller must ensure the `arith_mode` reference remains valid for the
    /// lifetime of the returned guard.
    pub unsafe fn enter_checked(arith_mode: &mut ArithMode) -> Self {
        Self::enter(arith_mode, ArithMode::Checked)
    }
}

impl Drop for ArithGuard {
    fn drop(&mut self) {
        // Safety: guaranteed by caller of enter_unchecked.
        unsafe { *self.arith_mode_ptr = self.saved; }
    }
}

/// Main execution context for transpiled programs.
/// Lightweight snapshot of ExecCtx mutable state for call-level rollback.
/// Uses Rc-wrapped fields for O(1) clone of rarely-mutated data.
pub struct CtxRollbackSnapshot {
    pub storage: Rc<FxHashMap<Address, ContractStorage>>,
    pub balances: FxHashMap<Address, U256>,
    pub code: Rc<FxHashMap<Address, Vec<u8>>>,
    pub nonces: FxHashMap<Address, u64>,
    pub destroyed: HashSet<Address>,
    pub transient_storage: FxHashMap<(Address, U256), U256>,
    pub events_len: usize,
    pub vm_state: VmState,
    pub keccak_log: Option<KeccakLog>,
    pub mem: Memory,
    pub arith_mode: ArithMode,
}

pub struct ExecCtx {
    pub arith_mode: ArithMode,
    pub msg: MsgCtx,
    pub block: BlockCtx,
    pub tx: TxCtx,
    pub this: Address,
    /// Per-contract storage. Rc-wrapped for O(1) snapshot cloning;
    /// mutations go through Rc::make_mut (COW semantics).
    pub storage: Rc<FxHashMap<Address, ContractStorage>>,
    pub returndata: Vec<u8>,
    pub events: Vec<EmittedEvent>,
    pub call_stack: Vec<CallFrame>,
    /// Ether balances per address.
    pub balances: FxHashMap<Address, U256>,
    /// Deployed bytecode per address (for extcodesize/extcodehash/codesize/codecopy).
    /// Rc-wrapped: code rarely changes after deployment, so snapshots are O(1).
    pub code: Rc<FxHashMap<Address, Vec<u8>>>,
    /// Nonce per address (for CREATE address derivation).
    pub nonces: FxHashMap<Address, u64>,
    /// Addresses that have been self-destructed.
    pub destroyed: HashSet<Address>,
    /// Remaining gas (decremented by gas-consuming ops if desired).
    pub gas_remaining: u64,
    /// Transient storage (EIP-1153): per-address, keyed by slot, cleared per transaction.
    pub transient_storage: FxHashMap<(Address, U256), U256>,
    /// Optional call registry for cross-contract dispatch.
    pub call_registry: Option<Rc<RefCell<CallRegistry>>>,
    /// Foundry-compatible VM cheatcode state (prank, assume, etc.).
    pub vm_state: VmState,
    /// Keccak256 log for assembly materialize/reconcile (only active during assembly blocks).
    pub keccak_log: Option<KeccakLog>,
    /// Shared EVM memory, persistent across function calls within a transaction.
    pub mem: Memory,
    /// Runtime storage slot tracking for storage references passed to library functions.
    /// Stack-based: callers push (param_name, slot) before library calls, pop after.
    /// Used by `.slot` suffix resolution in assembly blocks.
    pub storage_ref_slots: Vec<(&'static str, U256)>,
    /// When true, state-modifying operations (sstore, log, create, selfdestruct)
    /// revert. Set during STATICCALL execution.
    pub read_only: bool,
    /// When true, event emission is skipped (no encoding, no storage).
    /// Used during fuzzing for performance; disabled during replay/tracing.
    pub events_disabled: bool,
    /// Coverage map pointer for codegen-instrumented edge coverage.
    /// Points to an external u8 array owned by the fuzzer executor.
    /// Null when coverage tracking is disabled (default).
    pub cov_map: *mut u8,
    /// Length of the coverage map array.
    pub cov_map_len: usize,
}

impl std::fmt::Debug for ExecCtx {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExecCtx")
            .field("arith_mode", &self.arith_mode)
            .field("this", &self.this)
            .field("gas_remaining", &self.gas_remaining)
            .field("call_registry", &self.call_registry.as_ref().map(|_| "CallRegistry(...)"))
            .finish_non_exhaustive()
    }
}

impl Clone for ExecCtx {
    fn clone(&self) -> Self {
        Self {
            arith_mode: self.arith_mode,
            msg: self.msg.clone(),
            block: self.block.clone(),
            tx: self.tx.clone(),
            this: self.this,
            storage: self.storage.clone(), // O(1) Rc bump
            returndata: self.returndata.clone(),
            events: self.events.clone(),
            call_stack: self.call_stack.clone(),
            balances: self.balances.clone(),
            code: self.code.clone(), // O(1) Rc bump
            nonces: self.nonces.clone(),
            destroyed: self.destroyed.clone(),
            gas_remaining: self.gas_remaining,
            transient_storage: self.transient_storage.clone(),
            call_registry: self.call_registry.clone(),
            vm_state: self.vm_state.clone(),
            keccak_log: self.keccak_log.clone(),
            mem: self.mem.clone(),
            storage_ref_slots: self.storage_ref_slots.clone(),
            read_only: self.read_only,
            events_disabled: self.events_disabled,
            cov_map: self.cov_map,
            cov_map_len: self.cov_map_len,
        }
    }
}

impl ExecCtx {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn checked() -> Self {
        Self {
            arith_mode: ArithMode::Checked,
            ..Default::default()
        }
    }

    pub fn unchecked() -> Self {
        Self {
            arith_mode: ArithMode::Unchecked,
            ..Default::default()
        }
    }

    /// Create a lightweight snapshot of mutable state for rollback.
    /// Does NOT clone call_registry (shared Rc).
    pub fn clone_for_rollback(&self) -> CtxRollbackSnapshot {
        CtxRollbackSnapshot {
            storage: self.storage.clone(),
            balances: self.balances.clone(),
            code: self.code.clone(),
            nonces: self.nonces.clone(),
            destroyed: self.destroyed.clone(),
            transient_storage: self.transient_storage.clone(),
            events_len: self.events.len(),
            vm_state: self.vm_state.clone(),
            keccak_log: self.keccak_log.clone(),
            mem: self.mem.clone(),
            arith_mode: self.arith_mode,
        }
    }

    /// Restore mutable state from a rollback snapshot.
    /// Preserves msg context, call_stack, call_registry, etc.
    pub fn restore_from_rollback(&mut self, snap: CtxRollbackSnapshot) {
        self.storage = snap.storage; // O(1) Rc swap
        self.balances = snap.balances;
        self.code = snap.code; // O(1) Rc swap
        self.nonces = snap.nonces;
        self.destroyed = snap.destroyed;
        self.transient_storage = snap.transient_storage;
        self.vm_state = snap.vm_state;
        self.keccak_log = snap.keccak_log;
        self.mem = snap.mem;
        self.arith_mode = snap.arith_mode;
        // Truncate events to pre-call length (revert discards emitted events)
        self.events.truncate(snap.events_len);
    }

    pub fn emit(&mut self, topics: Vec<[u8; 32]>, data: Vec<u8>) -> crate::errors::EngineResult<()> {
        if self.read_only {
            return Err(crate::errors::Revert::error("state modification in STATICCALL context"));
        }
        if self.events_disabled {
            return Ok(());
        }
        self.events.push(EmittedEvent {
            address: self.this,
            topics,
            data,
        });
        Ok(())
    }

    /// Get storage for the current contract (self.this).
    pub fn sload(&self, slot: U256) -> U256 {
        self.storage
            .get(&self.this)
            .and_then(|s| s.slots.get(&slot))
            .copied()
            .unwrap_or(U256::ZERO)
    }

    /// Set storage for the current contract.
    /// Returns error if in read-only mode (STATICCALL context), matching EVM behavior.
    pub fn sstore(&mut self, slot: U256, value: U256) -> crate::errors::EngineResult<()> {
        if self.read_only {
            return Err(crate::errors::Revert::error("state modification in STATICCALL context"));
        }
        Rc::make_mut(&mut self.storage)
            .entry(self.this)
            .or_default()
            .slots
            .insert(slot, value);
        Ok(())
    }

    /// Get balance of an address.
    pub fn get_balance(&self, addr: Address) -> U256 {
        self.balances.get(&addr).copied().unwrap_or(U256::ZERO)
    }

    /// Set balance of an address.
    pub fn set_balance(&mut self, addr: Address, val: U256) {
        self.balances.insert(addr, val);
    }

    /// Transfer ether from one address to another.
    /// Returns Err if in STATICCALL context, false if insufficient balance.
    pub fn transfer_balance(&mut self, from: Address, to: Address, amount: U256) -> crate::errors::EngineResult<bool> {
        if self.read_only {
            return Err(crate::errors::Revert::error("state modification in STATICCALL context"));
        }
        let from_bal = self.get_balance(from);
        if from_bal < amount {
            return Ok(false);
        }
        self.set_balance(from, from_bal - amount);
        let to_bal = self.get_balance(to);
        self.set_balance(to, to_bal + amount);
        Ok(true)
    }

    /// Register deployed bytecode for an address (makes it a "contract").
    pub fn deploy_code(&mut self, addr: Address, bytecode: Vec<u8>) {
        Rc::make_mut(&mut self.code).insert(addr, bytecode);
    }

    /// Get code size for an address (0 = EOA or non-existent).
    pub fn code_size(&self, addr: Address) -> usize {
        self.code.get(&addr).map(|c| c.len()).unwrap_or(0)
    }

    /// Get code bytes for an address.
    pub fn code_bytes(&self, addr: Address) -> &[u8] {
        self.code.get(&addr).map(|c| c.as_slice()).unwrap_or(&[])
    }

    /// Get and increment nonce for an address (used by CREATE).
    pub fn get_and_increment_nonce(&mut self, addr: Address) -> u64 {
        let nonce = self.nonces.entry(addr).or_insert(1); // accounts start at nonce 1
        let current = *nonce;
        *nonce += 1;
        current
    }

    /// Load from transient storage (EIP-1153) for the current contract.
    pub fn tload(&self, slot: U256) -> U256 {
        self.transient_storage
            .get(&(self.this, slot))
            .copied()
            .unwrap_or(U256::ZERO)
    }

    /// Store to transient storage (EIP-1153) for the current contract.
    pub fn tstore(&mut self, slot: U256, value: U256) -> crate::errors::EngineResult<()> {
        if self.read_only {
            return Err(crate::errors::Revert::error("state modification in STATICCALL context"));
        }
        self.transient_storage.insert((self.this, slot), value);
        Ok(())
    }

    /// Clear all transient storage (EIP-1153: cleared per transaction).
    pub fn clear_transient_storage(&mut self) {
        self.transient_storage.clear();
    }

    /// Send ETH to `target` via external call (triggers receive/fallback).
    /// Convenience wrapper around `calls::transfer`.
    pub fn transfer(&mut self, target: Address, amount: U256) -> crate::errors::EngineResult<()> {
        crate::calls::transfer(self, target, amount)
    }

    /// Mark an address as self-destructed: transfer balance to beneficiary.
    pub fn self_destruct(&mut self, addr: Address, beneficiary: Address) -> crate::errors::EngineResult<()> {
        if self.read_only {
            return Err(crate::errors::Revert::error("state modification in STATICCALL context"));
        }
        let bal = self.get_balance(addr);
        if !bal.is_zero() {
            let ben_bal = self.get_balance(beneficiary);
            self.set_balance(beneficiary, ben_bal + bal);
            self.set_balance(addr, U256::ZERO);
        }
        self.destroyed.insert(addr);
        Ok(())
    }
}

impl Default for ExecCtx {
    fn default() -> Self {
        Self {
            arith_mode: ArithMode::Checked,
            msg: MsgCtx::default(),
            block: BlockCtx::default(),
            tx: TxCtx::default(),
            this: Address::ZERO,
            storage: Rc::new(FxHashMap::default()),
            returndata: Vec::new(),
            events: Vec::new(),
            call_stack: Vec::new(),
            balances: FxHashMap::default(),
            code: Rc::new(FxHashMap::default()),
            nonces: FxHashMap::default(),
            destroyed: HashSet::new(),
            gas_remaining: 30_000_000,
            transient_storage: FxHashMap::default(),
            call_registry: None,
            vm_state: VmState::default(),
            keccak_log: None,
            mem: Memory::new(),
            storage_ref_slots: Vec::new(),
            read_only: false,
            events_disabled: false,
            cov_map: std::ptr::null_mut(),
            cov_map_len: 0,
        }
    }
}

// SAFETY: ExecCtx is only used single-threaded in the fuzzer executor.
// The raw pointer to the coverage map is set once before each execution and
// only written to via saturating_add (no tearing on u8).
unsafe impl Send for ExecCtx {}

impl ExecCtx {
    /// Record a coverage hit for the given edge ID.
    /// No-op when coverage tracking is disabled (cov_map is null).
    #[inline(always)]
    pub fn coverage_hit(&self, edge_id: usize) {
        if !self.cov_map.is_null() && self.cov_map_len > 0 {
            let idx = edge_id % self.cov_map_len;
            unsafe {
                let p = self.cov_map.add(idx);
                *p = (*p).saturating_add(1);
            }
        }
    }
}

/// Helper: get current Value for msg.sender, msg.value, etc.
impl ExecCtx {
    pub fn msg_sender(&self) -> Value {
        Value::Address(self.msg.sender)
    }

    pub fn msg_value(&self) -> Value {
        Value::Uint {
            bits: 256,
            val: self.msg.value,
        }
    }

    /// Resolve a storage reference slot by name, falling back to the given value's U256 representation.
    pub fn resolve_storage_ref(&self, name: &str, fallback: &Value) -> U256 {
        self.storage_ref_slots.iter().rev()
            .find(|(n, _)| *n == name)
            .map(|(_, s)| *s)
            .unwrap_or_else(|| fallback.to_u256())
    }

    /// Resolve a storage reference slot by name, falling back to U256::ZERO.
    pub fn resolve_storage_ref_or_zero(&self, name: &str) -> U256 {
        self.storage_ref_slots.iter().rev()
            .find(|(n, _)| *n == name)
            .map(|(_, s)| *s)
            .unwrap_or(U256::ZERO)
    }

    pub fn block_timestamp(&self) -> Value {
        Value::Uint {
            bits: 256,
            val: self.block.timestamp,
        }
    }

    pub fn block_number(&self) -> Value {
        Value::Uint {
            bits: 256,
            val: self.block.number,
        }
    }

    pub fn block_chainid(&self) -> Value {
        Value::Uint {
            bits: 256,
            val: self.block.chainid,
        }
    }

    pub fn tx_origin(&self) -> Value {
        Value::Address(self.tx.origin)
    }

    pub fn balance_of(&self, addr: &Address) -> U256 {
        self.get_balance(*addr)
    }
}
