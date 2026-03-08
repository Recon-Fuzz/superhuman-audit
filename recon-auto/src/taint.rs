use alloy_primitives::Address;
use recon_transpile::world::World;
use std::collections::{HashMap, HashSet};

/// Tracks which fields were modified by which actors.
#[derive(Debug, Clone)]
pub struct TaintInfo {
    pub field: String,
    pub contract: String,
    pub modified_by: HashSet<Address>,
}

/// Field-level taint tracking engine.
///
/// Works at the World.call() boundary by diffing state before/after calls.
pub struct TaintEngine {
    pre_state: HashMap<Address, serde_json::Value>,
    /// (contract_address, field_name) → set of callers who modified it
    pub field_taints: HashMap<(Address, String), HashSet<Address>>,
}

impl TaintEngine {
    pub fn new() -> Self {
        TaintEngine {
            pre_state: HashMap::new(),
            field_taints: HashMap::new(),
        }
    }

    /// Snapshot all contract states before a call.
    pub fn before_call(&mut self, world: &World, contracts: &HashMap<String, Address>) {
        self.pre_state.clear();
        let reg = world.registry.borrow();
        for (_name, addr) in contracts {
            if let Some(handler) = reg.handlers.get(addr) {
                if let Some(storage) = handler.serialize_storage() {
                    self.pre_state.insert(*addr, storage);
                }
            }
        }
    }

    /// Diff states after a call — which fields changed?
    pub fn after_call(
        &mut self,
        world: &World,
        contracts: &HashMap<String, Address>,
        caller: Address,
    ) {
        let reg = world.registry.borrow();
        for (_name, addr) in contracts {
            let pre = match self.pre_state.get(addr) {
                Some(v) => v,
                None => continue,
            };

            let post = match reg.handlers.get(addr) {
                Some(h) => match h.serialize_storage() {
                    Some(v) => v,
                    None => continue,
                },
                None => continue,
            };

            // Diff fields
            if let (serde_json::Value::Object(pre_fields), serde_json::Value::Object(post_fields)) =
                (pre, &post)
            {
                for (field, post_val) in post_fields {
                    let changed = match pre_fields.get(field) {
                        Some(pre_val) => pre_val != post_val,
                        None => true, // new field
                    };

                    if changed {
                        self.field_taints
                            .entry((*addr, field.clone()))
                            .or_default()
                            .insert(caller);
                    }
                }
            }
        }
    }

    /// Get all tainted fields as a flat list.
    pub fn tainted_fields(&self) -> Vec<TaintInfo> {
        let mut result = Vec::new();
        for ((addr, field), callers) in &self.field_taints {
            result.push(TaintInfo {
                field: field.clone(),
                contract: format!("{:?}", addr),
                modified_by: callers.clone(),
            });
        }
        result
    }

    /// Check if a field was modified by multiple different actors.
    pub fn cross_actor_taints(&self, actors: &[Address]) -> Vec<TaintInfo> {
        self.tainted_fields()
            .into_iter()
            .filter(|t| {
                let actor_count = t.modified_by.iter().filter(|a| actors.contains(a)).count();
                actor_count > 1
            })
            .collect()
    }
}

impl Default for TaintEngine {
    fn default() -> Self {
        Self::new()
    }
}
