use crate::modes::AuditCheck;
use crate::properties::PropertySuite;
use alloy_primitives::U256;

/// ERC20 property checks via direct struct access.
pub struct ERC20Properties {
    pub token_contract: String,
}

impl ERC20Properties {
    pub fn new(token_contract: &str) -> Self {
        ERC20Properties {
            token_contract: token_contract.to_string(),
        }
    }
}

impl PropertySuite for ERC20Properties {
    fn checks(&self) -> Vec<AuditCheck> {
        let contract = self.token_contract.clone();
        let contract2 = self.token_contract.clone();

        vec![
            // Property 1: Sum of all balances <= totalSupply
            AuditCheck::Property {
                name: "erc20_balance_sum_lte_supply".to_string(),
                check: Box::new(move |world, contracts| {
                    let addr = contracts.get(&contract)
                        .ok_or("token contract not found")?;
                    let reg = world.registry.borrow();
                    let handler = reg.handlers.get(addr)
                        .ok_or("handler not found")?;
                    let storage = handler.serialize_storage()
                        .ok_or("cannot serialize storage")?;

                    let total_supply = extract_uint(&storage, "totalSupply")
                        .or_else(|| extract_uint(&storage, "_totalSupply"))
                        .or_else(|| extract_uint(&storage, "total_supply"))
                        .unwrap_or(U256::ZERO);

                    let balance_sum = sum_mapping_values(&storage, "balances")
                        .or_else(|| sum_mapping_values(&storage, "_balances"))
                        .unwrap_or(U256::ZERO);

                    if balance_sum > total_supply {
                        Err(format!(
                            "Sum of balances ({}) > totalSupply ({})",
                            balance_sum, total_supply
                        ))
                    } else {
                        Ok(())
                    }
                }),
            },

            // Property 2: No individual balance exceeds totalSupply
            AuditCheck::Property {
                name: "erc20_no_balance_exceeds_supply".to_string(),
                check: Box::new(move |world, contracts| {
                    let addr = contracts.get(&contract2)
                        .ok_or("token contract not found")?;
                    let reg = world.registry.borrow();
                    let handler = reg.handlers.get(addr)
                        .ok_or("handler not found")?;
                    let storage = handler.serialize_storage()
                        .ok_or("cannot serialize storage")?;

                    let total_supply = extract_uint(&storage, "totalSupply")
                        .or_else(|| extract_uint(&storage, "_totalSupply"))
                        .or_else(|| extract_uint(&storage, "total_supply"))
                        .unwrap_or(U256::ZERO);

                    let balances = get_mapping_entries(&storage, "balances")
                        .or_else(|| get_mapping_entries(&storage, "_balances"))
                        .unwrap_or_default();

                    for (key, val) in &balances {
                        if *val > total_supply {
                            return Err(format!(
                                "Balance of {} ({}) > totalSupply ({})",
                                key, val, total_supply
                            ));
                        }
                    }
                    Ok(())
                }),
            },
        ]
    }
}

/// Extract a uint256 field from serialized storage JSON.
fn extract_uint(storage: &serde_json::Value, field: &str) -> Option<U256> {
    let val = storage.get(field)?;
    match val {
        serde_json::Value::String(s) => {
            if let Ok(n) = s.parse::<u128>() {
                Some(U256::from(n))
            } else {
                None
            }
        }
        serde_json::Value::Number(n) => {
            n.as_u64().map(U256::from)
        }
        _ => None,
    }
}

/// Sum all values in a mapping field.
fn sum_mapping_values(storage: &serde_json::Value, field: &str) -> Option<U256> {
    let mapping = storage.get(field)?;
    if let serde_json::Value::Object(entries) = mapping {
        let mut sum = U256::ZERO;
        for (_key, val) in entries {
            if let Some(n) = json_to_u256(val) {
                sum = sum.wrapping_add(n);
            }
        }
        Some(sum)
    } else {
        None
    }
}

/// Get all entries from a mapping field.
fn get_mapping_entries(storage: &serde_json::Value, field: &str) -> Option<Vec<(String, U256)>> {
    let mapping = storage.get(field)?;
    if let serde_json::Value::Object(entries) = mapping {
        let mut result = Vec::new();
        for (key, val) in entries {
            if let Some(n) = json_to_u256(val) {
                result.push((key.clone(), n));
            }
        }
        Some(result)
    } else {
        None
    }
}

fn json_to_u256(val: &serde_json::Value) -> Option<U256> {
    match val {
        serde_json::Value::String(s) => s.parse::<u128>().ok().map(U256::from),
        serde_json::Value::Number(n) => n.as_u64().map(U256::from),
        _ => None,
    }
}
