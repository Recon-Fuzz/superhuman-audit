use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use alloy_primitives::{keccak256, Address, U256};
use sol_sym_engine::calls::{CallHandler, CallKind, CallRegistry, CallResult};
use sol_sym_engine::context::ExecCtx;
use sol_sym_engine::errors::{EngineResult, Revert};
use sol_sym_engine::value::Value;
use sol_sym_engine::vm_handler::{VmHandler, HEVM_ADDRESS};

use crate::snapshot::{Snapshot, SnapshotId, Snapshotable};

// ─── Call Logging (thread-local) ─────────────────────────────────
// When enabled, World.call() / World.call_raw() record each mutable call.
// Used during replay_for_trace() to capture actual calls made by native actions.

/// A logged mutable call made to World during native action execution.
#[derive(Debug, Clone)]
pub struct LoggedCall {
    pub caller: Address,
    pub target: Address,
    pub selector: [u8; 4],
    pub value: U256,
    pub reverted: bool,
    /// Contract name (from address_names).
    pub target_name: Option<String>,
    /// Full function signature (e.g. "supply(uint256,uint256,address)").
    pub func_sig: Option<String>,
    /// Decoded arguments (name or index → display string).
    pub decoded_args: Vec<String>,
}

thread_local! {
    static CALL_LOGGING_ENABLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static CALL_LOG: std::cell::RefCell<Vec<LoggedCall>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Enable call logging. Clears any previous log.
pub fn enable_call_logging() {
    CALL_LOG.with(|log| log.borrow_mut().clear());
    CALL_LOGGING_ENABLED.with(|e| e.set(true));
}

/// Disable call logging and return the logged calls.
pub fn disable_call_logging() -> Vec<LoggedCall> {
    CALL_LOGGING_ENABLED.with(|e| e.set(false));
    CALL_LOG.with(|log| std::mem::take(&mut *log.borrow_mut()))
}

fn is_call_logging_enabled() -> bool {
    CALL_LOGGING_ENABLED.with(|e| e.get())
}

fn push_logged_call(entry: LoggedCall) {
    CALL_LOG.with(|log| log.borrow_mut().push(entry));
}

/// Parse parameter types from a function signature like "supply(uint256,uint256,address)".
fn parse_param_types(sig: &str) -> Vec<String> {
    let Some(start) = sig.find('(') else { return vec![] };
    let Some(end) = sig.rfind(')') else { return vec![] };
    let inner = &sig[start + 1..end];
    if inner.is_empty() {
        return vec![];
    }
    // Handle nested tuples by tracking parens depth
    let mut types = Vec::new();
    let mut depth = 0;
    let mut current = String::new();
    for ch in inner.chars() {
        match ch {
            '(' => { depth += 1; current.push(ch); }
            ')' => { depth -= 1; current.push(ch); }
            ',' if depth == 0 => {
                types.push(current.trim().to_string());
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    if !current.trim().is_empty() {
        types.push(current.trim().to_string());
    }
    types
}

/// Decode ABI-encoded calldata args into human-readable strings.
fn decode_calldata_args(calldata: &[u8], func_sig: Option<&str>) -> Vec<String> {
    if calldata.len() <= 4 {
        return vec![];
    }
    let args_data = &calldata[4..];
    let param_types = func_sig.map(|s| parse_param_types(s)).unwrap_or_default();
    let num_words = args_data.len() / 32;
    let mut decoded = Vec::new();

    for i in 0..num_words {
        let start = i * 32;
        let end = (start + 32).min(args_data.len());
        if end - start < 32 {
            break;
        }
        let word = &args_data[start..end];
        let ty = param_types.get(i).map(|s| s.as_str());
        let formatted = match ty {
            Some("address") => {
                // Address is in the last 20 bytes
                let addr = Address::from_slice(&word[12..32]);
                format!("{:?}", addr)
            }
            Some("bool") => {
                if word[31] == 0 { "false".to_string() } else { "true".to_string() }
            }
            Some(t) if t.starts_with("int") && !t.starts_with("int2") => {
                // Signed integers — show as i128 if fits
                let val = U256::from_be_slice(word);
                if val.bit(255) {
                    // Negative: two's complement
                    let neg = (!val).wrapping_add(U256::from(1));
                    format!("-{}", neg)
                } else {
                    format!("{}", val)
                }
            }
            Some(t) if t.starts_with('(') => {
                // Tuple — just show as hex for now
                format!("0x{}", word.iter().map(|b| format!("{:02x}", b)).collect::<String>())
            }
            _ => {
                // Default: uint256 or unknown — show as decimal if small, hex if large
                let val = U256::from_be_slice(word);
                if val < U256::from(1_000_000u64) {
                    format!("{}", val)
                } else {
                    format!("{}", val)
                }
            }
        };
        decoded.push(formatted);
    }
    decoded
}

/// Expectation that the next call must revert.
#[derive(Debug, Clone)]
pub struct ExpectRevert {
    /// Optional expected revert selector or message.
    pub selector: Option<[u8; 4]>,
}

/// Expectation for event emission.
#[derive(Debug, Clone)]
pub struct ExpectEmit {
    pub check_topic1: bool,
    pub check_topic2: bool,
    pub check_topic3: bool,
    pub check_data: bool,
    /// Expected event (set by the next emit in the test).
    pub expected: Option<sol_sym_engine::context::EmittedEvent>,
}

/// High-level EVM world wrapping ExecCtx + CallRegistry.
pub struct World {
    pub ctx: ExecCtx,
    pub registry: Rc<RefCell<CallRegistry>>,
    pub deployer: Address,
    pub actors: Vec<Address>,
    pub labels: HashMap<Address, String>,
    pub expect_revert: Option<ExpectRevert>,
    pub expect_emit: Vec<ExpectEmit>,
    pub snapshots: Vec<Snapshot>,
    pub nonce: u64,
    /// Addresses of deployed contracts, keyed by name.
    pub deployed: HashMap<String, Address>,
    /// Reverse map: address -> contract name.
    pub address_names: HashMap<Address, String>,
    /// Selector -> function signature (e.g. [0x12,0x34,..] -> "supply(uint256,uint256,address)").
    pub selector_names: HashMap<[u8; 4], String>,
    /// Snapshotable handler addresses (for state save/restore).
    snapshotable_addrs: Vec<Address>,
    /// Handlers that were dispatched to (and may have mutated) since last revert.
    /// Used for selective restore: only clone back handlers that were actually called.
    dirty_handlers: HashSet<Address>,
}

impl World {
    /// Create a new World with `num_actors` rotating caller addresses.
    pub fn new(num_actors: usize) -> Self {
        let deployer = Address::from([0xDE; 20]);
        let mut actors = Vec::with_capacity(num_actors);
        for i in 0..num_actors {
            let mut bytes = [0u8; 20];
            bytes[0] = 0xAC;
            // Use last 8 bytes for the index
            let idx_bytes = (i as u64).to_be_bytes();
            bytes[12..20].copy_from_slice(&idx_bytes);
            actors.push(Address::from(bytes));
        }

        let registry = Rc::new(RefCell::new(CallRegistry::new()));
        // Register the VM cheatcode handler at the standard Hevm address.
        registry
            .borrow_mut()
            .register(HEVM_ADDRESS, Box::new(VmHandler));
        let mut ctx = ExecCtx::checked();
        ctx.call_registry = Some(registry.clone());
        ctx.msg.sender = deployer;
        ctx.tx.origin = deployer;
        // Give deployer some ETH
        ctx.set_balance(
            deployer,
            U256::from(1_000_000u64) * U256::from(10u64).pow(U256::from(18)),
        );
        // Give actors some ETH
        for actor in &actors {
            ctx.set_balance(
                *actor,
                U256::from(10_000u64) * U256::from(10u64).pow(U256::from(18)),
            );
        }

        World {
            ctx,
            registry,
            deployer,
            actors,
            labels: HashMap::new(),
            expect_revert: None,
            expect_emit: Vec::new(),
            snapshots: Vec::new(),
            nonce: 0,
            deployed: HashMap::new(),
            address_names: HashMap::new(),
            selector_names: HashMap::new(),
            snapshotable_addrs: Vec::new(),
            dirty_handlers: HashSet::new(),
        }
    }

    /// Register a function selector with its human-readable signature.
    pub fn register_selector(&mut self, selector: [u8; 4], sig: impl Into<String>) {
        self.selector_names.insert(selector, sig.into());
    }

    /// Get all known addresses (deployer + actors + deployed contracts).
    pub fn all_addresses(&self) -> Vec<Address> {
        let mut addrs = vec![self.deployer];
        addrs.extend_from_slice(&self.actors);
        addrs.extend(self.deployed.values());
        addrs.push(Address::ZERO);
        addrs
    }

    /// Deterministic address from deployer + nonce (CREATE-like).
    fn next_deploy_address(&mut self) -> Address {
        let nonce = self.nonce;
        self.nonce += 1;
        sol_sym_engine::yul_ops::create_address(self.deployer, nonce)
    }

    /// Deploy a contract handler and return its address (low-level).
    pub fn deploy_handler(
        &mut self,
        name: &str,
        handler: Box<dyn CallHandler>,
        constructor_args: Vec<Value>,
    ) -> EngineResult<Address> {
        let addr = self.next_deploy_address();

        // Register in call registry
        self.registry.borrow_mut().register(addr, handler);

        // Mark as having code
        self.ctx.deploy_code(addr, vec![0xFF]); // placeholder bytecode

        // Track deployment
        self.deployed.insert(name.to_string(), addr);
        self.address_names.insert(addr, name.to_string());
        self.labels.insert(addr, name.to_string());

        // Call constructor if there are args (selector 0x00000000 = constructor)
        if !constructor_args.is_empty() {
            let calldata = sol_sym_engine::abi::abi_encode(&constructor_args);
            self.call_raw(self.deployer, addr, calldata, U256::ZERO)?;
        }

        Ok(addr)
    }

    /// Deploy a contract that supports snapshot/restore.
    pub fn deploy_snapshotable(
        &mut self,
        name: &str,
        handler: Box<dyn Snapshotable>,
        constructor_args: Vec<Value>,
    ) -> EngineResult<Address> {
        let addr = self.next_deploy_address();

        self.snapshotable_addrs.push(addr);
        self.registry.borrow_mut().register(addr, handler);

        self.ctx.deploy_code(addr, vec![0xFF]);
        self.deployed.insert(name.to_string(), addr);
        self.address_names.insert(addr, name.to_string());
        self.labels.insert(addr, name.to_string());

        if !constructor_args.is_empty() {
            let calldata = sol_sym_engine::abi::abi_encode(&constructor_args);
            self.call_raw(self.deployer, addr, calldata, U256::ZERO)?;
        }

        Ok(addr)
    }

    /// Compute a CREATE2 address per EIP-1014.
    fn create2_address(deployer: Address, salt: U256, name: &str) -> Address {
        let init_code = name.as_bytes();
        let code_hash = keccak256(init_code);
        let mut buf = Vec::with_capacity(1 + 20 + 32 + 32);
        buf.push(0xff);
        buf.extend_from_slice(deployer.as_slice());
        buf.extend_from_slice(&salt.to_be_bytes::<32>());
        buf.extend_from_slice(code_hash.as_slice());
        let hash = keccak256(&buf);
        Address::from_slice(&hash[12..])
    }

    /// Deploy a contract handler at a CREATE2-derived address.
    pub fn deploy_handler_create2(
        &mut self,
        salt: U256,
        deployer: Address,
        name: &str,
        handler: Box<dyn CallHandler>,
        constructor_args: Vec<Value>,
    ) -> EngineResult<Address> {
        let addr = Self::create2_address(deployer, salt, name);

        self.registry.borrow_mut().register(addr, handler);
        self.ctx.deploy_code(addr, vec![0xFF]);
        self.deployed.insert(name.to_string(), addr);
        self.address_names.insert(addr, name.to_string());
        self.labels.insert(addr, name.to_string());

        if !constructor_args.is_empty() {
            let calldata = sol_sym_engine::abi::abi_encode(&constructor_args);
            self.call_raw(deployer, addr, calldata, U256::ZERO)?;
        }

        Ok(addr)
    }

    /// Deploy a snapshotable contract handler at a CREATE2-derived address.
    pub fn deploy_snapshotable_create2(
        &mut self,
        salt: U256,
        deployer: Address,
        name: &str,
        handler: Box<dyn Snapshotable>,
        constructor_args: Vec<Value>,
    ) -> EngineResult<Address> {
        let addr = Self::create2_address(deployer, salt, name);

        self.snapshotable_addrs.push(addr);
        self.registry.borrow_mut().register(addr, handler);
        self.ctx.deploy_code(addr, vec![0xFF]);
        self.deployed.insert(name.to_string(), addr);
        self.address_names.insert(addr, name.to_string());
        self.labels.insert(addr, name.to_string());

        if !constructor_args.is_empty() {
            let calldata = sol_sym_engine::abi::abi_encode(&constructor_args);
            self.call_raw(deployer, addr, calldata, U256::ZERO)?;
        }

        Ok(addr)
    }

    /// Call a contract function by selector and args.
    pub fn call(
        &mut self,
        from: Address,
        to: Address,
        selector: [u8; 4],
        args: Vec<Value>,
        value: U256,
    ) -> EngineResult<Vec<u8>> {
        let mut calldata = selector.to_vec();
        calldata.extend(sol_sym_engine::abi::abi_encode(&args));
        self.call_raw(from, to, calldata, value)
    }

    /// Fast view call — no snapshots, no rollback, no value transfer.
    /// Use for read-only queries (getters, view functions) where you know
    /// the call won't revert or modify state in ways you need to undo.
    /// ~20x faster than `call()` because it skips cloning all handlers.
    pub fn call_view(
        &mut self,
        from: Address,
        to: Address,
        selector: [u8; 4],
        args: Vec<Value>,
    ) -> EngineResult<Vec<u8>> {
        let mut calldata = selector.to_vec();
        calldata.extend(sol_sym_engine::abi::abi_encode(&args));

        // Save and set msg context
        let saved_sender = self.ctx.msg.sender;
        let saved_value = self.ctx.msg.value;
        let saved_this = self.ctx.this;
        let saved_data = std::mem::take(&mut self.ctx.msg.data);
        let saved_sig = self.ctx.msg.sig;

        self.ctx.msg.sender = from;
        self.ctx.msg.value = U256::ZERO;
        self.ctx.this = to;
        self.ctx.msg.data = calldata.clone();
        if calldata.len() >= 4 {
            self.ctx.msg.sig.copy_from_slice(&calldata[..4]);
        }

        // Snapshot before dispatch so any handler mutations are rolled back
        // (view/pure calls must not persist state changes — EVM staticcall semantics).
        let snap_id = self.snapshot();

        // Mark the target handler as dirty so revert_to will restore it.
        self.dirty_handlers.insert(to);

        // Use raw pointer so nested calls can borrow the registry.
        let handler_ptr: Option<*mut dyn CallHandler> = {
            let mut reg = self.registry.borrow_mut();
            if let Some(h) = reg.handlers.get_mut(&to) {
                Some(&mut **h as *mut dyn CallHandler)
            } else {
                None
            }
        }; // borrow dropped

        let result = if let Some(ptr) = handler_ptr {
            let handler = unsafe { &mut *ptr };
            handler.handle_call(&mut self.ctx, sol_sym_engine::calls::CallKind::Call, U256::ZERO, &calldata)
        } else {
            Ok(sol_sym_engine::calls::CallResult {
                success: true,
                return_data: vec![],
            })
        };

        // Rollback all handler state, then restore the msg context
        self.revert_to(snap_id);
        self.ctx.msg.sender = saved_sender;
        self.ctx.msg.value = saved_value;
        self.ctx.this = saved_this;
        self.ctx.msg.data = saved_data;
        self.ctx.msg.sig = saved_sig;

        match result {
            Ok(r) => Ok(r.return_data),
            Err(e) => Err(e),
        }
    }

    /// Low-level call with raw calldata.
    pub fn call_raw(
        &mut self,
        from: Address,
        to: Address,
        calldata: Vec<u8>,
        value: U256,
    ) -> EngineResult<Vec<u8>> {
        // EIP-1153: clear transient storage at start of each top-level transaction
        // Also reset EVM memory — it's per-transaction, not persistent across calls.
        // Without this, memory grows unboundedly and clone_for_rollback becomes O(n).
        if self.ctx.call_stack.is_empty() {
            self.ctx.clear_transient_storage();
            self.ctx.mem = sol_sym_engine::memory::Memory::new();
        }

        // Apply prank from VM state
        let effective_sender = if let Some(ref prank) = self.ctx.vm_state.prank {
            let sender = prank.sender;
            if !prank.persistent {
                self.ctx.vm_state.prank = None;
            }
            sender
        } else {
            from
        };

        // Save and set msg context
        let saved_sender = self.ctx.msg.sender;
        let saved_value = self.ctx.msg.value;
        let saved_this = self.ctx.this;
        let saved_data = std::mem::take(&mut self.ctx.msg.data);
        let saved_sig = self.ctx.msg.sig;

        self.ctx.msg.sender = effective_sender;
        self.ctx.msg.value = value;
        self.ctx.this = to;
        self.ctx.msg.data = calldata.clone();
        if calldata.len() >= 4 {
            self.ctx.msg.sig.copy_from_slice(&calldata[..4]);
        } else {
            self.ctx.msg.sig = [0u8; 4];
        }

        // Snapshot ctx BEFORE value transfer so rollback undoes the transfer too.
        let pre_transfer_ctx_snapshot = self.ctx.clone_for_rollback();

        // Transfer value if non-zero
        if value > U256::ZERO {
            match self.ctx.transfer_balance(effective_sender, to, value) {
                Ok(true) => {} // success
                _ => {
                    // Restore context
                    self.ctx.msg.sender = saved_sender;
                    self.ctx.msg.value = saved_value;
                    self.ctx.this = saved_this;
                    self.ctx.msg.data = saved_data;
                    self.ctx.msg.sig = saved_sig;
                    return Err(Revert::error("insufficient balance for value transfer"));
                }
            }
        }

        // Push a lazy snapshot frame — only handlers actually dispatched
        // will be cloned, not all ~22 deployed contracts.
        self.registry.borrow_mut().push_snapshot_frame();
        // Eagerly snapshot the target (it's guaranteed to be called).
        self.registry.borrow_mut().ensure_handler_snapshotted(&to);

        // Track this handler as dirty for selective snapshot restore.
        self.dirty_handlers.insert(to);

        // Mark target as actively dispatched to prevent nested calls'
        // ensure_handler_snapshotted from reading it (would alias with raw pointer).
        self.registry.borrow_mut().active_dispatches.push(to);

        // Use the pre-transfer ctx snapshot so rollback undoes ETH transfers too.
        let ctx_snapshot = pre_transfer_ctx_snapshot;

        // Dispatch through registry using raw pointer access.
        // Handler stays in the registry so nested/re-entrant calls see latest state.
        // Safety: calls are sequential; outer call is suspended during nested calls.
        let handler_ptr: Option<*mut dyn CallHandler> = {
            let mut reg = self.registry.borrow_mut();
            if let Some(h) = reg.handlers.get_mut(&to) {
                Some(&mut **h as *mut dyn CallHandler)
            } else {
                None
            }
        }; // borrow dropped

        let result = if let Some(ptr) = handler_ptr {
            let handler = unsafe { &mut *ptr };
            handler.handle_call(&mut self.ctx, CallKind::Call, value, &calldata)
        } else if self.registry.borrow().eoas.contains_key(&to) {
            Ok(CallResult {
                success: true,
                return_data: vec![],
            })
        } else {
            Ok(CallResult {
                success: self.registry.borrow().default_success,
                return_data: vec![],
            })
        };

        // Unmark active dispatch
        self.registry
            .borrow_mut()
            .active_dispatches
            .retain(|a| *a != to);

        // Log the call if call logging is enabled (for native action trace capture)
        if is_call_logging_enabled() {
            let selector = if calldata.len() >= 4 {
                [calldata[0], calldata[1], calldata[2], calldata[3]]
            } else {
                [0u8; 4]
            };
            let reverted = matches!(&result, Err(_) | Ok(CallResult { success: false, .. }));
            let target_name = self.address_names.get(&to).cloned();
            let func_sig = self.selector_names.get(&selector).cloned();
            // Decode args using the function signature's param types
            let decoded_args = decode_calldata_args(&calldata, func_sig.as_deref());
            push_logged_call(LoggedCall {
                caller: effective_sender,
                target: to,
                selector,
                value,
                reverted,
                target_name,
                func_sig,
                decoded_args,
            });
        }

        // Rollback on revert: restore all handler states and ctx
        let needs_rollback = match &result {
            Err(_) => true,
            Ok(r) if !r.success => true,
            _ => false,
        };

        if needs_rollback {
            // Restore all lazily-captured handler states from this frame
            let frame = self.registry.borrow_mut().pop_snapshot_frame();
            if let Some(frame) = frame {
                if !frame.is_empty() {
                    self.registry.borrow_mut().restore_all_handlers(frame);
                }
            }
            self.ctx.restore_from_rollback(ctx_snapshot);
        } else {
            // Success: discard the frame (no parent to commit to)
            self.registry.borrow_mut().pop_snapshot_frame();
        }

        // Restore context
        self.ctx.msg.sender = saved_sender;
        self.ctx.msg.value = saved_value;
        self.ctx.this = saved_this;
        self.ctx.msg.data = saved_data;
        self.ctx.msg.sig = saved_sig;

        // Handle expect_revert
        if let Some(expect) = self.expect_revert.take() {
            match &result {
                Err(revert_err) => {
                    // Expected revert — check selector match if specified
                    if let Some(expected_sel) = expect.selector {
                        let revert_data = revert_err.to_bytes();
                        if revert_data.len() >= 4 && revert_data[..4] != expected_sel {
                            return Err(Revert::error(format!(
                                "revert selector mismatch: expected {:02x}{:02x}{:02x}{:02x}, got {:02x}{:02x}{:02x}{:02x}",
                                expected_sel[0], expected_sel[1], expected_sel[2], expected_sel[3],
                                revert_data[0], revert_data[1], revert_data[2], revert_data[3],
                            )));
                        }
                    }
                    return Ok(vec![]);
                }
                Ok(call_result) if !call_result.success => {
                    return Ok(vec![]);
                }
                Ok(_) => {
                    return Err(Revert::error("expected revert but call succeeded"));
                }
            }
        }

        // Handle expect_emit — validate emitted events against expectations
        if !self.expect_emit.is_empty() {
            let emitted = &self.ctx.events;
            let expectations = std::mem::take(&mut self.expect_emit);
            for expect in &expectations {
                if let Some(ref expected) = expect.expected {
                    let found = emitted.iter().any(|e| {
                        let t1_ok = !expect.check_topic1
                            || e.topics.first() == expected.topics.first();
                        let t2_ok = !expect.check_topic2
                            || e.topics.get(1) == expected.topics.get(1);
                        let t3_ok = !expect.check_topic3
                            || e.topics.get(2) == expected.topics.get(2);
                        let data_ok = !expect.check_data || e.data == expected.data;
                        t1_ok && t2_ok && t3_ok && data_ok
                    });
                    if !found {
                        return Err(Revert::error("expected emit not found"));
                    }
                }
            }
        }

        // Update returndata
        match result {
            Ok(call_result) => {
                self.ctx.returndata = call_result.return_data.clone();
                if call_result.success {
                    Ok(call_result.return_data)
                } else {
                    Err(Revert::error("call failed"))
                }
            }
            Err(e) => Err(e),
        }
    }

    /// Save full state snapshot. Returns snapshot ID.
    pub fn snapshot(&mut self) -> SnapshotId {
        let id = self.snapshots.len();

        // Clone ALL registered handlers for full state restore on revert.
        let mut handler_snapshots = HashMap::new();
        {
            let reg = self.registry.borrow();
            for (addr, handler) in &reg.handlers {
                if let Some(cloned) = handler.clone_handler() {
                    handler_snapshots.insert(*addr, cloned);
                }
            }
        }

        let snap = Snapshot {
            ctx: self.ctx.clone(),
            handler_snapshots,
        };
        self.snapshots.push(snap);
        id
    }

    /// Revert to a previous snapshot (keeps the snapshot for re-use).
    /// Only restores handlers that were actually called (dirty) since last revert,
    /// saving ~70-80% of clone cost for complex protocols.
    pub fn revert_to(&mut self, id: SnapshotId) {
        if let Some(snap) = self.snapshots.get(id) {
            // Restore ExecCtx but keep our call_registry reference
            let registry = self.ctx.call_registry.clone();
            self.ctx = snap.ctx.clone();
            self.ctx.call_registry = registry;

            // Collect dirty handlers from both World-level tracking and registry-level
            // tracking (captures internal contract-to-contract calls via external_call).
            let reg_dirty: HashSet<Address> = self.registry.borrow().dirty_handlers.clone();
            let all_dirty: HashSet<Address> = self.dirty_handlers.union(&reg_dirty).copied().collect();

            // Only restore handlers that were actually dispatched to (dirty).
            // For Aave with 17+ handlers where only ~3-5 are called per sequence,
            // this saves ~70% of the clone cost.
            if !all_dirty.is_empty() {
                let mut reg = self.registry.borrow_mut();
                for addr in &all_dirty {
                    if let Some(snap_handler) = snap.handler_snapshots.get(addr) {
                        if let Some(cloned) = snap_handler.clone_handler() {
                            reg.handlers.insert(*addr, cloned);
                        }
                    }
                }
                reg.dirty_handlers.clear();
            }
            self.dirty_handlers.clear();
        }
    }

    /// Get balance of an address.
    pub fn balance_of(&self, addr: Address) -> U256 {
        self.ctx.get_balance(addr)
    }

    /// Get current block number.
    pub fn block_number(&self) -> U256 {
        self.ctx.block.number
    }

    /// Get current timestamp.
    pub fn timestamp(&self) -> U256 {
        self.ctx.block.timestamp
    }

    /// Call a contract handler directly with a specific sender and target address.
    /// Saves/restores `msg.sender` and `this` automatically.
    ///
    /// ```ignore
    /// w.call_as::<InvestmentVault, _>(owner, vault_addr, |vault, ctx| {
    ///     vault.reallocate(ctx, alloc).unwrap();
    /// });
    /// ```
    pub fn call_as<T: 'static, R>(
        &mut self,
        sender: Address,
        target: Address,
        f: impl FnOnce(&mut T, &mut ExecCtx) -> R,
    ) -> R {
        let saved_sender = self.ctx.msg.sender;
        let saved_this = self.ctx.this;
        self.ctx.msg.sender = sender;
        self.ctx.this = target;
        let mut handler = self.registry.borrow_mut().handlers.remove(&target)
            .expect("call_as: no handler at target address");
        let contract = handler.as_any_mut().downcast_mut::<T>()
            .expect("call_as: handler type mismatch");
        let result = f(contract, &mut self.ctx);
        self.registry.borrow_mut().handlers.insert(target, handler);
        self.ctx.msg.sender = saved_sender;
        self.ctx.this = saved_this;
        result
    }

    /// Execute a closure with `sender` as the pranked msg.sender.
    /// Restores the previous prank state after the closure returns.
    pub fn as_sender<F, R>(&mut self, sender: Address, f: F) -> R
    where
        F: FnOnce(&mut World) -> R,
    {
        let prev = self.ctx.vm_state.prank.take();
        self.ctx.vm_state.prank = Some(sol_sym_engine::context::PrankInfo {
            sender,
            persistent: true,
        });
        let result = f(self);
        self.ctx.vm_state.prank = prev;
        result
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use sol_sym_engine::calls::MockCallHandler;

    #[test]
    fn test_world_creation() {
        let world = World::new(3);
        assert_eq!(world.actors.len(), 3);
        assert!(world.ctx.get_balance(world.deployer) > U256::ZERO);
        for actor in &world.actors {
            assert!(world.ctx.get_balance(*actor) > U256::ZERO);
        }
    }

    #[test]
    fn test_deploy() {
        let mut world = World::new(2);
        let mock = MockCallHandler::new();
        let addr = world.deploy_handler("TestContract", Box::new(mock), vec![]).unwrap();
        assert_ne!(addr, Address::ZERO);
        assert_eq!(world.deployed.get("TestContract"), Some(&addr));
    }

    #[test]
    fn test_deterministic_deploy() {
        let mut world1 = World::new(1);
        let mock1 = MockCallHandler::new();
        let addr1 = world1.deploy_handler("A", Box::new(mock1), vec![]).unwrap();

        let mut world2 = World::new(1);
        let mock2 = MockCallHandler::new();
        let addr2 = world2.deploy_handler("A", Box::new(mock2), vec![]).unwrap();

        assert_eq!(addr1, addr2);
    }

    #[test]
    fn test_call_mock() {
        let mut world = World::new(1);
        let mut mock = MockCallHandler::new();
        let mut ret = vec![0u8; 32];
        ret[31] = 1; // true
        mock.on_selector([0xa9, 0x05, 0x9c, 0xbb], ret.clone());
        let addr = world.deploy_handler("Token", Box::new(mock), vec![]).unwrap();

        let result = world.call(
            world.deployer,
            addr,
            [0xa9, 0x05, 0x9c, 0xbb],
            vec![],
            U256::ZERO,
        );
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), ret);
    }

    #[test]
    fn test_snapshot_revert() {
        let mut world = World::new(1);
        let initial_balance = world.balance_of(world.deployer);
        let snap = world.snapshot();

        // Change state
        let target = Address::from([0x99; 20]);
        world.ctx.set_balance(target, U256::from(12345));

        // Revert
        world.revert_to(snap);
        assert_eq!(world.ctx.get_balance(target), U256::ZERO);
        assert_eq!(world.balance_of(world.deployer), initial_balance);
    }

    #[test]
    fn test_call_view_no_state_change() {
        let mut world = World::new(1);
        let mock = MockCallHandler::new();
        let addr = world.deploy_handler("Token", Box::new(mock), vec![]).unwrap();

        let initial_balance = world.balance_of(world.deployer);
        let _ = world.call_view(world.deployer, addr, [0x00; 4], vec![]);
        assert_eq!(world.balance_of(world.deployer), initial_balance);
    }

    #[test]
    fn test_expect_revert() {
        let mut world = World::new(1);
        let mut mock = MockCallHandler::new();
        mock.will_revert();
        let addr = world.deploy_handler("Reverter", Box::new(mock), vec![]).unwrap();

        world.expect_revert = Some(ExpectRevert { selector: None });
        let result = world.call(world.deployer, addr, [0x01; 4], vec![], U256::ZERO);
        // Should succeed because we expected a revert
        assert!(result.is_ok());
    }

    #[test]
    fn test_all_addresses() {
        let mut world = World::new(2);
        let mock = MockCallHandler::new();
        let addr = world.deploy_handler("Token", Box::new(mock), vec![]).unwrap();

        let addrs = world.all_addresses();
        assert!(addrs.contains(&world.deployer));
        assert!(addrs.contains(&world.actors[0]));
        assert!(addrs.contains(&world.actors[1]));
        assert!(addrs.contains(&addr));
        assert!(addrs.contains(&Address::ZERO));
    }
}
