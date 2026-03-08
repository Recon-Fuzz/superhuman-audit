use crate::modes::AuditCheck;
use crate::report::Finding;
use recon_transpile::world::World;
use recon_transpile::runtime::DynamicTransition;
use alloy_primitives::Address;
use std::collections::HashMap;

/// Run all assertion checks against the current world state.
/// Unlike property mode, assertion failures are logged but don't stop fuzzing.
pub fn check_assertions(
    checks: &[AuditCheck],
    world: &World,
    contracts: &HashMap<String, Address>,
    sequence: &[DynamicTransition],
    step: usize,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    for check in checks {
        if let AuditCheck::Assertion { name, check: f } = check {
            if let Err(msg) = f(world, contracts) {
                findings.push(Finding {
                    check_name: name.clone(),
                    kind: crate::report::FindingKind::AssertionFailure,
                    message: msg,
                    sequence: sequence.to_vec(),
                    step,
                });
            }
        }
    }
    findings
}
