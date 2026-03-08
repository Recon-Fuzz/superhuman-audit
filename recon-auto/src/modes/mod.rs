pub mod property;
pub mod assertion;
pub mod optimization;

use alloy_primitives::I256;
use recon_transpile::world::World;
use std::collections::HashMap;
use alloy_primitives::Address;

/// Direction for optimization mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptDirection {
    Maximize,
    Minimize,
}

/// An audit check — one of three test modes.
pub enum AuditCheck {
    /// Property mode: boolean invariant checked after every transition.
    /// Fuzzer tries to find a tx sequence that makes it return Err.
    Property {
        name: String,
        check: Box<dyn Fn(&World, &HashMap<String, Address>) -> Result<(), String> + Send + Sync>,
    },

    /// Assertion mode: detect reverts/panics + additional assertions.
    Assertion {
        name: String,
        check: Box<dyn Fn(&World, &HashMap<String, Address>) -> Result<(), String> + Send + Sync>,
    },

    /// Optimization mode: maximize or minimize a numeric metric.
    Optimization {
        name: String,
        metric: Box<dyn Fn(&World, &HashMap<String, Address>) -> I256 + Send + Sync>,
        direction: OptDirection,
    },
}

impl AuditCheck {
    pub fn name(&self) -> &str {
        match self {
            AuditCheck::Property { name, .. } => name,
            AuditCheck::Assertion { name, .. } => name,
            AuditCheck::Optimization { name, .. } => name,
        }
    }

    pub fn is_property(&self) -> bool {
        matches!(self, AuditCheck::Property { .. })
    }

    pub fn is_assertion(&self) -> bool {
        matches!(self, AuditCheck::Assertion { .. })
    }

    pub fn is_optimization(&self) -> bool {
        matches!(self, AuditCheck::Optimization { .. })
    }
}
