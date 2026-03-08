//! Invariant mining — re-exports from recon-transpile with additional World-aware API.

use recon_transpile::world::World;
use alloy_primitives::Address;
use std::collections::HashMap;

// Re-export core types from recon-transpile
pub use recon_transpile::mining::{MinedInvariant, InvariantKind, MiningEngine};

/// Extension trait for MiningEngine adding World-aware observation.
pub trait MiningEngineExt {
    fn observe(&mut self, world: &World, contracts: &HashMap<String, Address>);
}

impl MiningEngineExt for MiningEngine {
    /// Observe the current world state (take a snapshot).
    fn observe(&mut self, world: &World, contracts: &HashMap<String, Address>) {
        let mut snapshot = HashMap::new();
        for (name, addr) in contracts {
            let reg = world.registry.borrow();
            if let Some(handler) = reg.handlers.get(addr) {
                if let Some(storage) = handler.serialize_storage() {
                    snapshot.insert(name.clone(), storage);
                }
            }
        }
        self.observe_raw(&snapshot);
    }
}
