//! Invariant mining from observed state snapshots.
//!
//! Analyzes sequences of state snapshots to discover candidate invariants:
//! constant fields, monotonic fields, and cross-contract field equality.

use std::collections::HashMap;

/// A mined invariant candidate.
#[derive(Debug, Clone)]
pub struct MinedInvariant {
    pub kind: InvariantKind,
    pub description: String,
    pub confidence: f64,
    pub rust_code: String,
}

/// Kind of mined invariant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvariantKind {
    /// A field only increases (or only decreases) over time.
    Monotonic { contract: String, field: String },
    /// A field stays constant.
    Constant { contract: String, field: String },
    /// Two fields across contracts maintain equality.
    FieldEquality {
        contract_a: String,
        field_a: String,
        contract_b: String,
        field_b: String,
    },
    /// Sum of fields is conserved.
    SumConservation { fields: Vec<(String, String)> },
}

/// Engine for mining invariants from observed state.
pub struct MiningEngine {
    snapshots: Vec<HashMap<String, serde_json::Value>>,
}

impl MiningEngine {
    pub fn new() -> Self {
        MiningEngine {
            snapshots: Vec::new(),
        }
    }

    /// Observe a pre-built snapshot (e.g., from Suite::explore()).
    pub fn observe_raw(&mut self, snapshot: &HashMap<String, serde_json::Value>) {
        self.snapshots.push(snapshot.clone());
    }

    /// Number of snapshots collected.
    pub fn snapshot_count(&self) -> usize {
        self.snapshots.len()
    }

    /// Mine invariants from collected snapshots.
    pub fn mine(&self) -> Vec<MinedInvariant> {
        if self.snapshots.len() < 2 {
            return Vec::new();
        }

        let mut invariants = Vec::new();

        let first = &self.snapshots[0];
        for (contract, storage) in first {
            if let serde_json::Value::Object(fields) = storage {
                for (field, initial_value) in fields {
                    self.check_field_patterns(contract, field, initial_value, &mut invariants);
                }
            }
        }

        self.check_cross_contract_equality(&mut invariants);

        invariants
    }

    fn check_field_patterns(
        &self,
        contract: &str,
        field: &str,
        _initial: &serde_json::Value,
        invariants: &mut Vec<MinedInvariant>,
    ) {
        let values: Vec<Option<&serde_json::Value>> = self
            .snapshots
            .iter()
            .map(|s| s.get(contract).and_then(|v| v.get(field)))
            .collect();

        if values.iter().any(|v| v.is_none()) {
            return;
        }
        let values: Vec<&serde_json::Value> = values.into_iter().flatten().collect();

        // Check: Constant
        if values.windows(2).all(|w| w[0] == w[1]) {
            invariants.push(MinedInvariant {
                kind: InvariantKind::Constant {
                    contract: contract.to_string(),
                    field: field.to_string(),
                },
                description: format!("{}.{} is constant (= {:?})", contract, field, values[0]),
                confidence: 1.0,
                rust_code: format!(
                    "// {contract}.{field} is constant\n\
                     assert_eq!(world.get_field(\"{contract}\", \"{field}\"), initial_{field});",
                ),
            });
            return;
        }

        // Check: Monotonically increasing/decreasing (for numeric fields)
        if let Some(nums) = extract_numbers(&values) {
            if nums.windows(2).all(|w| w[1] >= w[0]) {
                invariants.push(MinedInvariant {
                    kind: InvariantKind::Monotonic {
                        contract: contract.to_string(),
                        field: field.to_string(),
                    },
                    description: format!(
                        "{}.{} is monotonically non-decreasing",
                        contract, field
                    ),
                    confidence: 0.8,
                    rust_code: format!(
                        "// {contract}.{field} only increases\n\
                         assert!(current_{field} >= previous_{field});",
                    ),
                });
            } else if nums.windows(2).all(|w| w[1] <= w[0]) {
                invariants.push(MinedInvariant {
                    kind: InvariantKind::Monotonic {
                        contract: contract.to_string(),
                        field: field.to_string(),
                    },
                    description: format!(
                        "{}.{} is monotonically non-increasing",
                        contract, field
                    ),
                    confidence: 0.8,
                    rust_code: format!(
                        "// {contract}.{field} only decreases\n\
                         assert!(current_{field} <= previous_{field});",
                    ),
                });
            }
        }
    }

    fn check_cross_contract_equality(&self, invariants: &mut Vec<MinedInvariant>) {
        if self.snapshots.is_empty() {
            return;
        }

        let first = &self.snapshots[0];
        let contracts: Vec<(&String, &serde_json::Value)> = first.iter().collect();

        for i in 0..contracts.len() {
            for j in (i + 1)..contracts.len() {
                let (name_a, storage_a) = contracts[i];
                let (name_b, storage_b) = contracts[j];

                if let (
                    serde_json::Value::Object(fields_a),
                    serde_json::Value::Object(fields_b),
                ) = (storage_a, storage_b)
                {
                    for (field_a, _) in fields_a {
                        for (field_b, _) in fields_b {
                            let always_equal = self.snapshots.iter().all(|s| {
                                let va = s.get(name_a).and_then(|v| v.get(field_a));
                                let vb = s.get(name_b).and_then(|v| v.get(field_b));
                                match (va, vb) {
                                    (Some(a), Some(b)) => a == b,
                                    _ => false,
                                }
                            });

                            if always_equal {
                                invariants.push(MinedInvariant {
                                    kind: InvariantKind::FieldEquality {
                                        contract_a: name_a.clone(),
                                        field_a: field_a.clone(),
                                        contract_b: name_b.clone(),
                                        field_b: field_b.clone(),
                                    },
                                    description: format!(
                                        "{}.{} == {}.{} (always equal)",
                                        name_a, field_a, name_b, field_b
                                    ),
                                    confidence: 0.9,
                                    rust_code: format!(
                                        "// {name_a}.{field_a} == {name_b}.{field_b}\n\
                                         assert_eq!({name_a}_{field_a}, {name_b}_{field_b});",
                                    ),
                                });
                            }
                        }
                    }
                }
            }
        }
    }
}

impl Default for MiningEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Try to extract numeric values from JSON values.
fn extract_numbers(values: &[&serde_json::Value]) -> Option<Vec<i128>> {
    values
        .iter()
        .map(|v| match v {
            serde_json::Value::Number(n) => n.as_i64().map(|x| x as i128),
            serde_json::Value::String(s) => s.parse::<i128>().ok(),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mine_constant_field() {
        let mut engine = MiningEngine::new();
        let mut snap = HashMap::new();
        snap.insert(
            "Token".to_string(),
            serde_json::json!({"decimals": 18, "name": "WETH"}),
        );
        engine.observe_raw(&snap);
        engine.observe_raw(&snap);
        engine.observe_raw(&snap);

        let invariants = engine.mine();
        assert!(invariants.iter().any(|i| matches!(
            &i.kind,
            InvariantKind::Constant { field, .. } if field == "decimals"
        )));
    }

    #[test]
    fn test_mine_monotonic_field() {
        let mut engine = MiningEngine::new();
        for i in 0..5 {
            let mut snap = HashMap::new();
            snap.insert(
                "Vault".to_string(),
                serde_json::json!({"totalDeposits": i * 100}),
            );
            engine.observe_raw(&snap);
        }

        let invariants = engine.mine();
        assert!(invariants.iter().any(|i| matches!(
            &i.kind,
            InvariantKind::Monotonic { field, .. } if field == "totalDeposits"
        )));
    }

    #[test]
    fn test_mine_needs_at_least_two_snapshots() {
        let mut engine = MiningEngine::new();
        engine.observe_raw(&HashMap::new());
        assert!(engine.mine().is_empty());
    }
}
