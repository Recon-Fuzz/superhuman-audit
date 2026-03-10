use std::collections::HashMap;

use alloy_primitives::Address;
use sol_sym_engine::context::ExecCtx;
use sol_sym_engine::calls::CallHandler;

/// Trait for contract handlers that support snapshot/restore.
/// Transpiled contracts implement this to allow full state save/restore.
pub trait Snapshotable: CallHandler {
    /// Serialize handler state to bytes.
    fn snapshot_state(&self) -> Vec<u8>;
    /// Restore handler state from bytes.
    fn restore_state(&mut self, data: &[u8]);
}

/// Opaque snapshot ID.
pub type SnapshotId = usize;

/// A full snapshot of the World state.
pub struct Snapshot {
    /// Cloned execution context (storage, balances, events, etc.)
    pub ctx: ExecCtx,
    /// Cloned handler states for ALL registered handlers.
    pub handler_snapshots: HashMap<Address, Box<dyn CallHandler>>,
}
