use crate::modes::{AuditCheck, OptDirection};
use recon_transpile::world::World;
use recon_transpile::runtime::DynamicTransition;
use alloy_primitives::{Address, I256};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Tracks the best optimization result found so far.
#[derive(Debug, Clone)]
pub struct OptBest {
    pub name: String,
    pub value: I256,
    pub direction: OptDirection,
    pub sequence: Vec<DynamicTransition>,
}

/// Thread-safe tracker for optimization results across workers.
#[derive(Clone)]
pub struct OptTracker {
    pub results: Arc<Mutex<HashMap<String, OptBest>>>,
}

impl OptTracker {
    pub fn new() -> Self {
        OptTracker {
            results: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Update the best result if the new value is better.
    pub fn update(&self, name: &str, value: I256, direction: OptDirection, sequence: &[DynamicTransition]) {
        let mut results = self.results.lock().unwrap();
        let is_better = match results.get(name) {
            None => true,
            Some(best) => match direction {
                OptDirection::Maximize => value > best.value,
                OptDirection::Minimize => value < best.value,
            },
        };
        if is_better {
            results.insert(name.to_string(), OptBest {
                name: name.to_string(),
                value,
                direction,
                sequence: sequence.to_vec(),
            });
        }
    }

    /// Get all optimization results.
    pub fn results(&self) -> HashMap<String, OptBest> {
        self.results.lock().unwrap().clone()
    }
}

/// Evaluate all optimization checks against the current world state.
pub fn evaluate_optimizations(
    checks: &[AuditCheck],
    world: &World,
    contracts: &HashMap<String, Address>,
    sequence: &[DynamicTransition],
    tracker: &OptTracker,
) {
    for check in checks {
        if let AuditCheck::Optimization { name, metric, direction } = check {
            let value = metric(world, contracts);
            tracker.update(name, value, *direction, sequence);
        }
    }
}
