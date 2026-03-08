use crate::modes::AuditCheck;
use crate::properties::PropertySuite;
use alloy_primitives::U256;

/// Vault / ERC4626 property checks.
pub struct VaultProperties {
    pub vault_contract: String,
    pub token_contract: String,
}

impl VaultProperties {
    pub fn new(vault: &str, token: &str) -> Self {
        VaultProperties {
            vault_contract: vault.to_string(),
            token_contract: token.to_string(),
        }
    }
}

impl PropertySuite for VaultProperties {
    fn checks(&self) -> Vec<AuditCheck> {
        let vault = self.vault_contract.clone();
        let token = self.token_contract.clone();

        vec![
            // Vault solvency: token balance of vault >= totalAssets reported
            AuditCheck::Property {
                name: "vault_solvency".to_string(),
                check: Box::new(move |world, contracts| {
                    let vault_addr = contracts.get(&vault)
                        .ok_or("vault contract not found")?;
                    let token_addr = contracts.get(&token)
                        .ok_or("token contract not found")?;

                    let reg = world.registry.borrow();

                    // Get token balance of vault from token's balances mapping
                    let token_handler = reg.handlers.get(token_addr)
                        .ok_or("token handler not found")?;
                    let token_storage = token_handler.serialize_storage()
                        .ok_or("cannot serialize token storage")?;

                    let vault_key = format!("{:?}", vault_addr).to_lowercase();
                    let vault_token_balance = get_mapping_value(&token_storage, "balances", &vault_key)
                        .or_else(|| get_mapping_value(&token_storage, "_balances", &vault_key))
                        .unwrap_or(U256::ZERO);

                    // Get vault's totalAssets field
                    let vault_handler = reg.handlers.get(vault_addr)
                        .ok_or("vault handler not found")?;
                    let vault_storage = vault_handler.serialize_storage()
                        .ok_or("cannot serialize vault storage")?;

                    let total_assets = extract_uint(&vault_storage, "totalAssets")
                        .or_else(|| extract_uint(&vault_storage, "_totalAssets"))
                        .or_else(|| extract_uint(&vault_storage, "total_assets"))
                        .unwrap_or(U256::ZERO);

                    if vault_token_balance < total_assets {
                        Err(format!(
                            "Vault insolvent: token balance ({}) < totalAssets ({})",
                            vault_token_balance, total_assets
                        ))
                    } else {
                        Ok(())
                    }
                }),
            },
        ]
    }
}

fn extract_uint(storage: &serde_json::Value, field: &str) -> Option<U256> {
    let val = storage.get(field)?;
    match val {
        serde_json::Value::String(s) => s.parse::<u128>().ok().map(U256::from),
        serde_json::Value::Number(n) => n.as_u64().map(U256::from),
        _ => None,
    }
}

fn get_mapping_value(storage: &serde_json::Value, mapping: &str, key: &str) -> Option<U256> {
    let m = storage.get(mapping)?;
    let val = m.get(key)?;
    match val {
        serde_json::Value::String(s) => s.parse::<u128>().ok().map(U256::from),
        serde_json::Value::Number(n) => n.as_u64().map(U256::from),
        _ => None,
    }
}
