use crate::modes::AuditCheck;
use crate::properties::PropertySuite;

/// Arithmetic edge case property checks.
pub struct ArithmeticProperties {
    pub contract: String,
}

impl ArithmeticProperties {
    pub fn new(contract: &str) -> Self {
        ArithmeticProperties {
            contract: contract.to_string(),
        }
    }
}

impl PropertySuite for ArithmeticProperties {
    fn checks(&self) -> Vec<AuditCheck> {
        let contract = self.contract.clone();

        vec![
            // Check that no numeric field has wrapped around to a very large value
            // (heuristic: uint256 field > 2^200 might indicate overflow)
            AuditCheck::Property {
                name: "arithmetic_no_suspicious_overflow".to_string(),
                check: Box::new(move |world, contracts| {
                    let addr = contracts.get(&contract)
                        .ok_or("contract not found")?;
                    let reg = world.registry.borrow();
                    let handler = reg.handlers.get(addr)
                        .ok_or("handler not found")?;
                    let storage = handler.serialize_storage()
                        .ok_or("cannot serialize")?;

                    if let serde_json::Value::Object(fields) = &storage {
                        for (field, val) in fields {
                            if let serde_json::Value::String(s) = val {
                                // Check for suspiciously large values
                                if s.len() > 60 {
                                    return Err(format!(
                                        "Suspicious large value in {}: {} (possible overflow)",
                                        field, &s[..20]
                                    ));
                                }
                            }
                        }
                    }
                    Ok(())
                }),
            },
        ]
    }
}
