//! Ergonomic DSL for typed contract interactions.
//!
//! Provides `CallBuilder` for fluent contract calls, `DeployBuilder` for deployment,
//! and `ContractApi` trait linking typed proxies to their handlers.

use alloy_primitives::{Address, U256};
use sol_sym_engine::abi;
use sol_sym_engine::calls::CallHandler;
use sol_sym_engine::context::ExecCtx;
use sol_sym_engine::errors::EngineResult;
use sol_sym_engine::value::{FromReturnData, Value};
// Re-export for generated code
pub use sol_sym_engine::value::IntoValue;

use crate::world::World;

// Re-export the proc macro
pub use rt_macros::rt_contract;

/// Trait linking a typed API proxy to its CallHandler implementation.
pub trait ContractApi: Sized {
    type Handler: CallHandler + 'static;

    /// Create a proxy pointing at the given address.
    fn at(addr: Address) -> Self;

    /// Get the address this proxy points to.
    fn address(&self) -> Address;
}

/// Fluent builder for contract calls.
pub struct CallBuilder {
    pub to: Address,
    pub signature: String,
    pub args: Vec<Value>,
    pub from: Option<Address>,
    pub value: U256,
}

impl CallBuilder {
    /// Create a new call builder for the given target and function signature.
    pub fn new(to: Address, signature: &str) -> Self {
        Self {
            to,
            signature: signature.to_string(),
            args: vec![],
            from: None,
            value: U256::ZERO,
        }
    }

    /// Set the call arguments.
    pub fn args(mut self, args: Vec<Value>) -> Self {
        self.args = args;
        self
    }

    /// Set the caller address (applies prank for this call).
    pub fn from(mut self, sender: Address) -> Self {
        self.from = Some(sender);
        self
    }

    /// Set the ETH value to send with the call.
    pub fn value(mut self, value: U256) -> Self {
        self.value = value;
        self
    }

    /// Execute the call, returning raw bytes.
    pub fn send_raw(&self, world: &mut World) -> EngineResult<Vec<u8>> {
        let selector = abi::function_selector(&self.signature);
        let from = self.from.unwrap_or(world.deployer);
        world.call(from, self.to, selector, self.args.clone(), self.value)
    }

    /// Execute the call, decoding the return into type `T`.
    pub fn send<T: FromReturnData>(&self, world: &mut World) -> EngineResult<T> {
        let data = self.send_raw(world)?;
        Ok(T::from_return_data(&data))
    }

    /// Convenience: send and decode as U256.
    pub fn send_u256(&self, world: &mut World) -> EngineResult<U256> {
        self.send::<U256>(world)
    }

    /// Convenience: send and decode as Address.
    pub fn send_addr(&self, world: &mut World) -> EngineResult<Address> {
        self.send::<Address>(world)
    }

    /// Convenience: send and decode as bool.
    pub fn send_bool(&self, world: &mut World) -> EngineResult<bool> {
        self.send::<bool>(world)
    }

    /// Execute a read-only view call, returning raw bytes.
    pub fn view_raw(&self, world: &mut World) -> EngineResult<Vec<u8>> {
        let selector = abi::function_selector(&self.signature);
        let from = self.from.unwrap_or(world.deployer);
        world.call_view(from, self.to, selector, self.args.clone())
    }

    /// Execute a read-only view call, decoding the return into type `T`.
    pub fn view<T: FromReturnData>(&self, world: &mut World) -> EngineResult<T> {
        let data = self.view_raw(world)?;
        Ok(T::from_return_data(&data))
    }

    /// Convenience: view and decode as U256.
    pub fn view_u256(&self, world: &mut World) -> EngineResult<U256> {
        self.view::<U256>(world)
    }

    /// Convenience: view and decode as Address.
    pub fn view_addr(&self, world: &mut World) -> EngineResult<Address> {
        self.view::<Address>(world)
    }

    /// Convenience: view and decode as bool.
    pub fn view_bool(&self, world: &mut World) -> EngineResult<bool> {
        self.view::<bool>(world)
    }
}

/// Fluent builder for contract deployment.
pub struct DeployBuilder<H, A>
where
    H: CallHandler + 'static,
    A: ContractApi<Handler = H>,
{
    name: String,
    handler: H,
    from: Option<Address>,
    init_fn: Option<Box<dyn FnOnce(&mut H, &mut ExecCtx) -> EngineResult<()>>>,
    _phantom: std::marker::PhantomData<A>,
}

impl<H, A> DeployBuilder<H, A>
where
    H: CallHandler + 'static,
    A: ContractApi<Handler = H>,
{
    /// Set the deployer address.
    pub fn from(mut self, sender: Address) -> Self {
        self.from = Some(sender);
        self
    }

    /// Set an initializer (constructor) that runs after deployment.
    pub fn init<F>(mut self, f: F) -> Self
    where
        F: FnOnce(&mut H, &mut ExecCtx) -> EngineResult<()> + 'static,
    {
        self.init_fn = Some(Box::new(f));
        self
    }

    /// Deploy the contract and return a typed API proxy.
    pub fn exec(self, world: &mut World) -> A {
        let deployer = self.from.unwrap_or(world.deployer);
        let addr = world.deploy(&self.name, Box::new(self.handler), vec![]);

        // Run constructor if provided
        if let Some(init_fn) = self.init_fn {
            // Get mutable access to the deployed handler
            let mut reg = world.registry.borrow_mut();
            if let Some(handler_box) = reg.handlers.get_mut(&addr) {
                if let Some(handler) = handler_box.as_any_mut().downcast_mut::<H>() {
                    // Set up ctx for constructor call
                    world.ctx.msg.sender = deployer;
                    world.ctx.this = addr;
                    let _ = init_fn(handler, &mut world.ctx);
                }
            }
        }

        A::at(addr)
    }
}

/// Entry point: create a deploy builder for a typed contract API.
///
/// ```ignore
/// let usdc = deploy::<USDCApi>("USDC", USDC::new())
///     .from(owner)
///     .init(|c, ctx| c.__constructor(ctx, val_str("USDC"), val_str("USDC"), val_u8(6)))
///     .exec(&mut world);
/// ```
pub fn deploy<A>(name: &str, handler: A::Handler) -> DeployBuilder<A::Handler, A>
where
    A: ContractApi,
    A::Handler: CallHandler + 'static,
{
    DeployBuilder {
        name: name.to_string(),
        handler,
        from: None,
        init_fn: None,
        _phantom: std::marker::PhantomData,
    }
}
