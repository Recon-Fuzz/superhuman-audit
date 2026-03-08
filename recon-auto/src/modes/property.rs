use crate::modes::AuditCheck;
use crate::report::Finding;
use recon_transpile::world::World;
use recon_transpile::runtime::DynamicTransition;
use alloy_primitives::Address;
use std::collections::HashMap;

/// Run all property checks against the current world state.
/// Returns findings for any violated properties.
pub fn check_properties(
    checks: &[AuditCheck],
    world: &World,
    contracts: &HashMap<String, Address>,
    sequence: &[DynamicTransition],
    step: usize,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    for check in checks {
        if let AuditCheck::Property { name, check: f } = check {
            if let Err(msg) = f(world, contracts) {
                findings.push(Finding {
                    check_name: name.clone(),
                    kind: crate::report::FindingKind::PropertyViolation,
                    message: msg,
                    sequence: sequence.to_vec(),
                    step,
                });
            }
        }
    }
    findings
}
