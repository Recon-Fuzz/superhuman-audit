pub mod erc20;
pub mod vault;
pub mod access;
pub mod arithmetic;

use crate::modes::AuditCheck;
use recon_transpile::world::World;

/// Trait for pre-built property suites.
pub trait PropertySuite: Send + Sync {
    /// Generate property checks for this suite.
    fn checks(&self) -> Vec<AuditCheck>;

    /// Optional setup (deploy mocks, mint tokens, etc.)
    fn setup(&self, _world: &mut World) {}
}
