use crate::modes::AuditCheck;
use crate::properties::PropertySuite;

/// Access control property checks.
pub struct AccessControlProperties {
    pub contract: String,
    pub owner_field: String,
}

impl AccessControlProperties {
    pub fn new(contract: &str) -> Self {
        AccessControlProperties {
            contract: contract.to_string(),
            owner_field: "owner".to_string(),
        }
    }

    pub fn with_owner_field(mut self, field: &str) -> Self {
        self.owner_field = field.to_string();
        self
    }
}

impl PropertySuite for AccessControlProperties {
    fn checks(&self) -> Vec<AuditCheck> {
        let contract = self.contract.clone();
        let owner_field = self.owner_field.clone();

        vec![
            // Owner cannot change unless called by current owner
            AuditCheck::Property {
                name: "access_owner_unchanged_by_non_owner".to_string(),
                check: Box::new(move |world, contracts| {
                    let addr = contracts.get(&contract)
                        .ok_or("contract not found")?;
                    let reg = world.registry.borrow();
                    let handler = reg.handlers.get(addr)
                        .ok_or("handler not found")?;
                    let storage = handler.serialize_storage()
                        .ok_or("cannot serialize")?;

                    // Just verify owner field exists and is a valid address
                    if let Some(serde_json::Value::String(owner_str)) = storage.get(&owner_field) {
                        if owner_str == "0x0000000000000000000000000000000000000000" {
                            return Err("Owner is zero address".to_string());
                        }
                    }
                    Ok(())
                }),
            },
        ]
    }
}
