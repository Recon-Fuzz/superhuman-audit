use crate::config::AuditConfig;
use crate::modes::AuditCheck;
use crate::report::AuditReport;
use crate::worker;

use alloy_primitives::Address;
use recon_transpile::runtime::{ActionDescriptor, ParamDescriptor};
use recon_transpile::world::World;
use sol_sym_engine::calls::CallHandler;
use sol_sym_engine::value::Value;
use std::collections::HashMap;

/// Main audit harness — deploys contracts, configures checks, runs fuzzing.
pub struct AuditHarness {
    pub world: World,
    pub contracts: HashMap<String, Address>,
    pub actors: Vec<Address>,
    pub deployer: Address,
    pub actions: Vec<ActionDescriptor>,
    pub checks: Vec<AuditCheck>,
    pub config: AuditConfig,
}

impl AuditHarness {
    /// Create a new harness with the given config.
    pub fn new(config: AuditConfig) -> Self {
        let world = World::new(config.actors);
        let deployer = world.deployer;
        let actors = world.actors.clone();

        AuditHarness {
            world,
            contracts: HashMap::new(),
            actors,
            deployer,
            actions: Vec::new(),
            checks: Vec::new(),
            config,
        }
    }

    /// Deploy a contract handler and register it by name.
    /// Returns the assigned address.
    pub fn deploy<T: CallHandler + Default + 'static>(
        &mut self,
        name: &str,
        args: Vec<Value>,
    ) -> Address {
        let handler = T::default();
        let addr = self.world.deploy_handler(name, Box::new(handler), args)
            .expect("deploy failed");
        self.contracts.insert(name.to_string(), addr);
        addr
    }

    /// Deploy a contract handler with a pre-constructed instance.
    pub fn deploy_with<T: CallHandler + 'static>(
        &mut self,
        name: &str,
        handler: T,
    ) -> Address {
        let addr = self.world.deploy_handler(name, Box::new(handler), Vec::new())
            .expect("deploy failed");
        self.contracts.insert(name.to_string(), addr);
        addr
    }

    /// Add a manually-specified action (function to fuzz).
    pub fn add_action(
        &mut self,
        _target: Address,
        sig: &str,
        param_types: &[&str],
        payable: bool,
    ) {
        let selector = compute_selector(sig);
        let params: Vec<ParamDescriptor> = param_types
            .iter()
            .enumerate()
            .map(|(i, ty)| ParamDescriptor {
                name: format!("arg{}", i),
                type_string: ty.to_string(),
            })
            .collect();

        self.actions.push(ActionDescriptor {
            name: sig.to_string(),
            selector,
            params,
            is_payable: payable,
        });
    }

    /// Add an audit check (property, assertion, or optimization).
    pub fn add_check(&mut self, check: AuditCheck) {
        self.checks.push(check);
    }

    /// Add a property check with a closure.
    pub fn add_property<F>(&mut self, name: &str, check: F)
    where
        F: Fn(&World, &HashMap<String, Address>) -> Result<(), String> + Send + Sync + 'static,
    {
        self.checks.push(AuditCheck::Property {
            name: name.to_string(),
            check: Box::new(check),
        });
    }

    /// Add an assertion check with a closure.
    pub fn add_assertion<F>(&mut self, name: &str, check: F)
    where
        F: Fn(&World, &HashMap<String, Address>) -> Result<(), String> + Send + Sync + 'static,
    {
        self.checks.push(AuditCheck::Assertion {
            name: name.to_string(),
            check: Box::new(check),
        });
    }

    /// Run the full audit campaign.
    pub fn run(self) -> AuditReport {
        worker::run_campaign(self)
    }

    /// Get a contract address by name.
    pub fn contract(&self, name: &str) -> Option<Address> {
        self.contracts.get(name).copied()
    }

    /// Get a reference to the world state.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Get a mutable reference to the world state.
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }
}

/// Compute 4-byte function selector from signature string.
fn compute_selector(sig: &str) -> [u8; 4] {
    use alloy_primitives::keccak256;
    let hash = keccak256(sig.as_bytes());
    let mut sel = [0u8; 4];
    sel.copy_from_slice(&hash[..4]);
    sel
}
