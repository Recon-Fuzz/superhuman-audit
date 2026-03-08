//! Ergonomic DSL for typed contract interactions.
//!
//! Provides `CallBuilder` for fluent contract calls, `DeployBuilder` for deployment,
//! and `ContractApi` trait linking typed proxies to their handlers.

use std::marker::PhantomData;

use alloy_primitives::{Address, U256};
use sol_sym_engine::abi;
use sol_sym_engine::calls::{self, CallHandler, CallKind};
use sol_sym_engine::context::ExecCtx;
use sol_sym_engine::errors::{EngineResult, Revert};
use sol_sym_engine::value::{AbiReturn, Value};
// Re-export for generated code
pub use sol_sym_engine::value::IntoValue;
pub use sol_sym_engine::value::AbiReturn as AbiReturnTrait;
pub use sol_sym_engine::vm_handler::{make_addr, sign, sign_with_addr, Signer, addr_from_pk, register_key, lookup_key};

use crate::world::World;

// Re-export the proc macro
pub use rt_macros::rt_contract;

/// Construct a `Value::Struct` from key-value pairs.
///
/// Values are automatically converted via `IntoValue`.
///
/// ```ignore
/// let info = val_struct! {
///     "rateMin" => parse_dec("0.02e18"),
///     "rateMax" => parse_dec("0.40e18"),
///     "beneficiary" => owner_addr,
/// };
/// ```
#[macro_export]
macro_rules! val_struct {
    ($($key:expr => $val:expr),* $(,)?) => {{
        let mut m = indexmap::IndexMap::new();
        $(
            m.insert($key.into(), sol_sym_engine::value::IntoValue::into_value($val));
        )*
        sol_sym_engine::value::Value::Struct(m)
    }};
}

/// Invariant check helper — returns `Err(message)` if condition is false.
///
/// ```ignore
/// ensure!(balance >= amount, "insufficient balance: {} < {}", balance, amount);
/// ```
#[macro_export]
macro_rules! ensure {
    ($cond:expr, $($arg:tt)*) => {
        if !($cond) { return Err(format!($($arg)*)); }
    };
}

/// Create multiple named actor addresses in one statement.
///
/// ```ignore
/// actors!(attacker, owner, user0, user1);
/// // Expands to:
/// // let (attacker, _) = make_addr("attacker");
/// // let (owner, _) = make_addr("owner");
/// // ...
/// ```
#[macro_export]
macro_rules! actors {
    ($($name:ident),+ $(,)?) => {
        $(
            let ($name, _) = $crate::dsl::make_addr(stringify!($name));
        )+
    };
}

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
    /// Advance `block.timestamp` by this many seconds before the call.
    pub delay_secs: Option<U256>,
    /// Set `block.number` to this value before the call.
    pub block_number: Option<U256>,
    /// Pre-encoded calldata — bypasses signature+args encoding when set.
    raw_calldata: Option<Vec<u8>>,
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
            delay_secs: None,
            block_number: None,
            raw_calldata: None,
        }
    }

    /// Create a call builder with pre-encoded calldata (bypasses signature+args encoding).
    ///
    /// ```ignore
    /// let data = abi::abi_encode_with_signature("registerPool(address,address[])", &[pool, tokens]);
    /// CallBuilder::raw(target, data).from(owner).send_raw(&mut w)?;
    /// ```
    pub fn raw(to: Address, calldata: Vec<u8>) -> Self {
        Self {
            to,
            signature: String::new(),
            args: vec![],
            from: None,
            value: U256::ZERO,
            delay_secs: None,
            block_number: None,
            raw_calldata: Some(calldata),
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

    /// Alias for `from()` — sets caller address. Useful inside `#[rt_contract]` methods
    /// to prank calls: `USDCApi::at(token).approve(spender, amt).sender(who).call(ctx)?`
    pub fn sender(self, sender: Address) -> Self {
        self.from(sender)
    }

    /// Advance `block.timestamp` by `secs` seconds before this call.
    /// `USDCApi::at(token).transfer(to, amt).delay(U256::from(3600)).call(ctx)?`
    pub fn delay(mut self, secs: U256) -> Self {
        self.delay_secs = Some(secs);
        self
    }

    /// Set `block.number` to `number` before this call.
    /// `USDCApi::at(token).transfer(to, amt).roll(U256::from(100)).call(ctx)?`
    pub fn roll(mut self, number: U256) -> Self {
        self.block_number = Some(number);
        self
    }

    /// Set the ETH value to send with the call.
    pub fn value(mut self, value: U256) -> Self {
        self.value = value;
        self
    }

    /// Apply delay/roll to block context before a call.
    fn apply_block_overrides(&self, ctx: &mut ExecCtx) {
        if let Some(secs) = self.delay_secs {
            ctx.block.timestamp = ctx.block.timestamp.wrapping_add(secs);
        }
        if let Some(num) = self.block_number {
            ctx.block.number = num;
        }
    }

    /// Execute the call, returning raw bytes.
    pub fn send_raw(&self, world: &mut World) -> EngineResult<Vec<u8>> {
        self.apply_block_overrides(&mut world.ctx);
        let from = self.from.unwrap_or(world.deployer);
        if let Some(ref data) = self.raw_calldata {
            world.call_raw(from, self.to, data.clone(), self.value)
        } else {
            let selector = abi::function_selector(&self.signature);
            world.call(from, self.to, selector, self.args.clone(), self.value)
        }
    }

    /// Execute a read-only view call, returning raw bytes.
    pub fn view_raw(&self, world: &mut World) -> EngineResult<Vec<u8>> {
        self.apply_block_overrides(&mut world.ctx);
        let from = self.from.unwrap_or(world.deployer);
        if let Some(ref data) = self.raw_calldata {
            let snap_id = world.snapshot();
            let result = world.call_raw(from, self.to, data.clone(), U256::ZERO);
            world.revert_to(snap_id);
            result
        } else {
            let selector = abi::function_selector(&self.signature);
            world.call_view(from, self.to, selector, self.args.clone())
        }
    }

    // ── ExecCtx-based calls (for use inside `#[rt_contract]` methods) ──

    /// Build the encoded calldata for this call.
    fn build_calldata(&self) -> Vec<u8> {
        if let Some(ref data) = self.raw_calldata {
            return data.clone();
        }
        let selector = abi::function_selector(&self.signature);
        abi::abi_encode_with_selector(selector, &self.args)
    }

    /// Execute the call via `ExecCtx` (for use inside `#[rt_contract]` methods).
    /// Applies prank if `.sender(who)` / `.from(who)` was set.
    /// Returns raw bytes on success, propagates revert on failure.
    pub fn call_raw(&self, ctx: &mut ExecCtx) -> EngineResult<Vec<u8>> {
        self.apply_block_overrides(ctx);
        let calldata = self.build_calldata();

        // Apply prank if sender is set
        let saved_prank = if let Some(sender) = self.from {
            let prev = ctx.vm_state.prank.take();
            ctx.vm_state.prank = Some(sol_sym_engine::context::PrankInfo {
                sender,
                persistent: false,
            });
            Some(prev)
        } else {
            None
        };

        let result = calls::external_call(ctx, CallKind::Call, self.to, self.value, calldata);

        // Restore prank state
        if let Some(prev) = saved_prank {
            ctx.vm_state.prank = prev;
        }

        match result {
            Ok(cr) if cr.success => Ok(cr.return_data),
            Ok(cr) => Err(Revert::raw(cr.return_data)),
            Err(e) => Err(e),
        }
    }

    /// Fire-and-forget: execute the call and discard the result.
    /// Silently ignores reverts — useful when you don't care about success.
    pub fn fire(&self, world: &mut World) {
        let _ = self.send_raw(world);
    }

    /// Try-call via `ExecCtx`: returns `Ok(Some(data))` on success, `Ok(None)` on revert.
    /// Never propagates reverts — useful for best-effort calls.
    ///
    /// ```ignore
    /// if let Some(data) = USDCApi::at(token).approve(spender, amt).call_try(ctx)? {
    ///     // success
    /// }
    /// ```
    pub fn call_try(&self, ctx: &mut ExecCtx) -> EngineResult<Option<Vec<u8>>> {
        self.apply_block_overrides(ctx);
        let calldata = self.build_calldata();

        let saved_prank = if let Some(sender) = self.from {
            let prev = ctx.vm_state.prank.take();
            ctx.vm_state.prank = Some(sol_sym_engine::context::PrankInfo {
                sender,
                persistent: false,
            });
            Some(prev)
        } else {
            None
        };

        let result = calls::external_call(ctx, CallKind::Call, self.to, self.value, calldata);

        if let Some(prev) = saved_prank {
            ctx.vm_state.prank = prev;
        }

        match result {
            Ok(cr) if cr.success => Ok(Some(cr.return_data)),
            Ok(_) => Ok(None),
            Err(_) => Ok(None),
        }
    }

}

/// Argument trait for `raw_call` — allows calling with or without value.
pub trait RawCallArgs {
    fn into_parts(self) -> (U256, Vec<u8>);
}

/// `target.raw_call(ctx, calldata)` — no value
impl RawCallArgs for Vec<u8> {
    fn into_parts(self) -> (U256, Vec<u8>) { (U256::ZERO, self) }
}

/// `target.raw_call(ctx, (value, calldata))` — with value
impl RawCallArgs for (U256, Vec<u8>) {
    fn into_parts(self) -> (U256, Vec<u8>) { self }
}

/// Extension trait on `Address` for low-level calls matching Solidity's `address.call()`.
pub trait AddressExt {
    /// Low-level call: returns `(success, returndata)` — never reverts.
    /// On revert, returndata contains the encoded revert reason.
    ///
    /// ```ignore
    /// // Solidity: (bool ok, bytes memory ret) = target.call(data);
    /// let (ok, ret) = target.raw_call(ctx, data)?;
    ///
    /// // Solidity: (bool ok, bytes memory ret) = target.call{value: 1 ether}(data);
    /// let (ok, ret) = target.raw_call(ctx, (amount, data))?;
    /// ```
    fn raw_call(&self, ctx: &mut ExecCtx, args: impl RawCallArgs) -> EngineResult<(bool, Vec<u8>)>;

    /// Sign a 32-byte digest using the private key registered for this address.
    /// The address must have been created via `make_addr()`.
    /// Returns `(v, r, s)`.
    fn sign(&self, digest: [u8; 32]) -> (u8, U256, U256);
}

impl AddressExt for Address {
    fn raw_call(&self, ctx: &mut ExecCtx, args: impl RawCallArgs) -> EngineResult<(bool, Vec<u8>)> {
        let (value, calldata) = args.into_parts();
        let result = calls::external_call(ctx, CallKind::Call, *self, value, calldata);
        match result {
            Ok(cr) if cr.success => Ok((true, cr.return_data)),
            Ok(cr) => Ok((false, cr.return_data)),
            Err(e) => Ok((false, e.to_bytes())),
        }
    }

    fn sign(&self, digest: [u8; 32]) -> (u8, U256, U256) {
        sign_with_addr(*self, digest)
    }
}

/// Typed wrapper around `CallBuilder` that carries the return type `T`.
///
/// Proxy methods return `TypedCallBuilder<T>` so call sites don't need turbofish:
/// ```ignore
/// let bal = USDCApi::at(token).balance_of(addr).call(ctx)?;     // inside #[rt_contract]
/// let bal = USDCApi::at(token).balance_of(addr).send(&mut w)?;  // outside (World)
/// let bal = USDCApi::at(token).balance_of(addr).view(&mut w)?;  // read-only (World)
/// ```
pub struct TypedCallBuilder<T: AbiReturn> {
    pub inner: CallBuilder,
    /// Optional ABI type override for decoding. When set, these types are used
    /// instead of `T::abi_types()` for `abi_decode`. This is needed when the Rust
    /// return type's default ABI types don't match the actual Solidity return encoding
    /// (e.g., fixed arrays T[N], struct arrays, etc.).
    abi_type_override: Option<Vec<abi::AbiType>>,
    _phantom: PhantomData<T>,
}

impl<T: AbiReturn> TypedCallBuilder<T> {
    /// Wrap a `CallBuilder` with a known return type.
    pub fn new(inner: CallBuilder) -> Self {
        Self {
            inner,
            abi_type_override: None,
            _phantom: PhantomData,
        }
    }

    /// Wrap a `CallBuilder` with explicit ABI types for decoding.
    /// Use when the Rust type's default `abi_types()` doesn't match the Solidity encoding.
    pub fn with_abi_types(inner: CallBuilder, types: Vec<abi::AbiType>) -> Self {
        Self {
            inner,
            abi_type_override: Some(types),
            _phantom: PhantomData,
        }
    }

    /// Decode raw ABI bytes using either the override types or T's defaults.
    fn decode_data(&self, data: &[u8]) -> EngineResult<T> {
        if let Some(ref types) = self.abi_type_override {
            if types.is_empty() {
                return Ok(T::from_abi_values(&[]));
            }
            let values = abi::abi_decode(data, types)?;
            Ok(T::from_abi_values(&values))
        } else {
            T::decode_return(data)
        }
    }

    // ── Builder methods (forward to inner, return Self) ──

    pub fn from(mut self, sender: Address) -> Self {
        self.inner = self.inner.from(sender);
        self
    }

    pub fn sender(self, sender: Address) -> Self {
        self.from(sender)
    }

    pub fn value(mut self, value: U256) -> Self {
        self.inner = self.inner.value(value);
        self
    }

    pub fn args(mut self, args: Vec<Value>) -> Self {
        self.inner = self.inner.args(args);
        self
    }

    pub fn delay(mut self, secs: U256) -> Self {
        self.inner = self.inner.delay(secs);
        self
    }

    pub fn roll(mut self, number: U256) -> Self {
        self.inner = self.inner.roll(number);
        self
    }

    // ── Terminal methods (typed, ABI-decoded) ──

    /// Execute via `ExecCtx`, ABI-decoding return into `T`.
    pub fn call(&self, ctx: &mut ExecCtx) -> EngineResult<T> {
        let data = self.inner.call_raw(ctx)?;
        self.decode_data(&data)
    }

    /// Execute via `World`, ABI-decoding return into `T`.
    pub fn send(&self, world: &mut World) -> EngineResult<T> {
        let data = self.inner.send_raw(world)?;
        self.decode_data(&data)
    }

    /// Read-only view call via `World`, ABI-decoding return into `T`.
    pub fn view(&self, world: &mut World) -> EngineResult<T> {
        let data = self.inner.view_raw(world)?;
        self.decode_data(&data)
    }

    /// Fire-and-forget: execute the call and discard the result.
    pub fn fire(&self, world: &mut World) {
        let _ = self.inner.send_raw(world);
    }

    /// Try-call with ABI-decoded result: `Ok(Some(T))` on success, `Ok(None)` on revert.
    pub fn call_try(&self, ctx: &mut ExecCtx) -> EngineResult<Option<T>> {
        match self.inner.call_try(ctx)? {
            Some(data) => Ok(Some(self.decode_data(&data)?)),
            None => Ok(None),
        }
    }

    // ── Raw / low-level escape hatches ──

    pub fn call_raw(&self, ctx: &mut ExecCtx) -> EngineResult<Vec<u8>> {
        self.inner.call_raw(ctx)
    }

    pub fn send_raw(&self, world: &mut World) -> EngineResult<Vec<u8>> {
        self.inner.send_raw(world)
    }

    pub fn view_raw(&self, world: &mut World) -> EngineResult<Vec<u8>> {
        self.inner.view_raw(world)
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
    pub fn exec(self, world: &mut World) -> EngineResult<A> {
        let deployer = self.from.unwrap_or(world.deployer);
        let addr = world.deploy_handler(&self.name, Box::new(self.handler), vec![])?;

        // Run constructor if provided
        if let Some(init_fn) = self.init_fn {
            // Get raw pointer to handler then drop the borrow — allows the
            // constructor to make external calls (which re-borrow the registry).
            let handler_ptr: Option<*mut H> = {
                let mut reg = world.registry.borrow_mut();
                reg.handlers.get_mut(&addr).and_then(|h| {
                    h.as_any_mut().downcast_mut::<H>().map(|h| h as *mut H)
                })
            }; // borrow dropped here

            if let Some(ptr) = handler_ptr {
                let saved_sender = world.ctx.msg.sender;
                let saved_this = world.ctx.this;
                world.ctx.msg.sender = deployer;
                world.ctx.this = addr;
                // Safety: sequential single-threaded access, registry borrow is dropped.
                let handler = unsafe { &mut *ptr };
                init_fn(handler, &mut world.ctx).map_err(|e| {
                    // Restore context even on constructor failure
                    world.ctx.msg.sender = saved_sender;
                    world.ctx.this = saved_this;
                    e
                })?;
                world.ctx.msg.sender = saved_sender;
                world.ctx.this = saved_this;
            }
        }

        Ok(A::at(addr))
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

// ── Constructable + deploy: unified deploy API for World and ExecCtx ──

/// Trait for contract handlers that have a constructor callable with `Vec<Value>` args.
///
/// Transpiled contracts auto-generate this. For `#[rt_contract]` handlers,
/// implement manually.
pub trait Constructable: CallHandler + Default + Sized {
    /// Run the constructor with the given args. Called with `ctx.this` set to the
    /// new contract's address and `ctx.msg.sender` set to the deployer.
    fn construct(&mut self, ctx: &mut ExecCtx, args: Vec<Value>) -> EngineResult<()>;
}

/// Trait abstracting deploy targets (`World` for test setup, `ExecCtx` for from-contract).
pub trait DeployTarget {
    /// Allocate an address, register the handler, run the constructor, return the address.
    fn execute_deploy<H, A>(
        &mut self,
        args: Vec<Value>,
        from: Option<Address>,
        name: Option<String>,
    ) -> EngineResult<A>
    where
        H: Constructable + 'static,
        A: ContractApi<Handler = H>;

    /// Deploy using CREATE2 address derivation (salt-based deterministic address).
    fn execute_deploy_create2<H, A>(
        &mut self,
        args: Vec<Value>,
        from: Option<Address>,
        name: Option<String>,
        salt: U256,
    ) -> EngineResult<A>
    where
        H: Constructable + 'static,
        A: ContractApi<Handler = H>;
}

impl DeployTarget for World {
    fn execute_deploy<H, A>(
        &mut self,
        args: Vec<Value>,
        from: Option<Address>,
        name: Option<String>,
    ) -> EngineResult<A>
    where
        H: Constructable + 'static,
        A: ContractApi<Handler = H>,
    {
        let deployer = from.unwrap_or(self.deployer);
        let handler = H::default();
        let label = name.unwrap_or_else(|| std::any::type_name::<A>().rsplit("::").next().unwrap_or("Contract").to_string());
        let addr = self.deploy_handler(&label, Box::new(handler), vec![])?;

        // Run constructor via raw pointer (same pattern as DeployBuilder::exec)
        let handler_ptr: Option<*mut H> = {
            let mut reg = self.registry.borrow_mut();
            reg.handlers.get_mut(&addr).and_then(|h| {
                h.as_any_mut().downcast_mut::<H>().map(|h| h as *mut H)
            })
        };

        if let Some(ptr) = handler_ptr {
            let saved_sender = self.ctx.msg.sender;
            let saved_this = self.ctx.this;
            self.ctx.msg.sender = deployer;
            self.ctx.this = addr;
            let handler = unsafe { &mut *ptr };
            handler.construct(&mut self.ctx, args).map_err(|e| {
                // Restore context even on constructor failure
                self.ctx.msg.sender = saved_sender;
                self.ctx.this = saved_this;
                e
            })?;
            self.ctx.msg.sender = saved_sender;
            self.ctx.this = saved_this;
        }

        Ok(A::at(addr))
    }

    fn execute_deploy_create2<H, A>(
        &mut self,
        args: Vec<Value>,
        from: Option<Address>,
        name: Option<String>,
        salt: U256,
    ) -> EngineResult<A>
    where
        H: Constructable + 'static,
        A: ContractApi<Handler = H>,
    {
        let deployer = from.unwrap_or(self.deployer);
        let handler = H::default();
        let label = name.unwrap_or_else(|| std::any::type_name::<A>().rsplit("::").next().unwrap_or("Contract").to_string());
        let addr = self.deploy_handler_create2(salt, deployer, &label, Box::new(handler), vec![])?;

        // Run constructor via raw pointer
        let handler_ptr: Option<*mut H> = {
            let mut reg = self.registry.borrow_mut();
            reg.handlers.get_mut(&addr).and_then(|h| {
                h.as_any_mut().downcast_mut::<H>().map(|h| h as *mut H)
            })
        };

        if let Some(ptr) = handler_ptr {
            let saved_sender = self.ctx.msg.sender;
            let saved_this = self.ctx.this;
            self.ctx.msg.sender = deployer;
            self.ctx.this = addr;
            let handler = unsafe { &mut *ptr };
            handler.construct(&mut self.ctx, args).map_err(|e| {
                // Restore context even on constructor failure
                self.ctx.msg.sender = saved_sender;
                self.ctx.this = saved_this;
                e
            })?;
            self.ctx.msg.sender = saved_sender;
            self.ctx.this = saved_this;
        }

        Ok(A::at(addr))
    }
}

impl DeployTarget for ExecCtx {
    fn execute_deploy<H, A>(
        &mut self,
        args: Vec<Value>,
        from: Option<Address>,
        _name: Option<String>,
    ) -> EngineResult<A>
    where
        H: Constructable + 'static,
        A: ContractApi<Handler = H>,
    {
        let deployer = from.unwrap_or(self.this);

        // CREATE-style address: keccak256(rlp([deployer, nonce]))
        let nonce = self.get_and_increment_nonce(deployer);
        let addr = sol_sym_engine::yul_ops::create_address(deployer, nonce);

        // Deploy code + register handler
        self.deploy_code(addr, vec![0xFF]);
        let handler = H::default();
        if let Some(ref registry) = self.call_registry {
            registry.borrow_mut().register(addr, Box::new(handler));
        }

        // Run constructor via raw pointer
        if let Some(ref registry) = self.call_registry {
            let handler_ptr: Option<*mut H> = {
                let mut reg = registry.borrow_mut();
                reg.handlers.get_mut(&addr).and_then(|h| {
                    h.as_any_mut().downcast_mut::<H>().map(|h| h as *mut H)
                })
            };

            if let Some(ptr) = handler_ptr {
                let saved_sender = self.msg.sender;
                let saved_this = self.this;
                self.msg.sender = deployer;
                self.this = addr;
                let handler = unsafe { &mut *ptr };
                let result = handler.construct(self, args);
                self.msg.sender = saved_sender;
                self.this = saved_this;
                result?;
            }
        }

        Ok(A::at(addr))
    }

    fn execute_deploy_create2<H, A>(
        &mut self,
        args: Vec<Value>,
        from: Option<Address>,
        name: Option<String>,
        salt: U256,
    ) -> EngineResult<A>
    where
        H: Constructable + 'static,
        A: ContractApi<Handler = H>,
    {
        use alloy_primitives::keccak256;

        let deployer = from.unwrap_or(self.this);
        let label = name.unwrap_or_else(|| std::any::type_name::<A>().rsplit("::").next().unwrap_or("Contract").to_string());

        // CREATE2 address derivation
        let init_code = label.as_bytes();
        let code_hash = keccak256(init_code);
        let mut buf = Vec::with_capacity(1 + 20 + 32 + 32);
        buf.push(0xff);
        buf.extend_from_slice(deployer.as_slice());
        buf.extend_from_slice(&salt.to_be_bytes::<32>());
        buf.extend_from_slice(code_hash.as_slice());
        let hash = keccak256(&buf);
        let addr = Address::from_slice(&hash[12..]);

        self.deploy_code(addr, vec![0xFF]);
        let handler = H::default();
        if let Some(ref registry) = self.call_registry {
            registry.borrow_mut().register(addr, Box::new(handler));
        }

        // Run constructor via raw pointer
        if let Some(ref registry) = self.call_registry {
            let handler_ptr: Option<*mut H> = {
                let mut reg = registry.borrow_mut();
                reg.handlers.get_mut(&addr).and_then(|h| {
                    h.as_any_mut().downcast_mut::<H>().map(|h| h as *mut H)
                })
            };

            if let Some(ptr) = handler_ptr {
                let saved_sender = self.msg.sender;
                let saved_this = self.this;
                self.msg.sender = deployer;
                self.this = addr;
                let handler = unsafe { &mut *ptr };
                let result = handler.construct(self, args);
                self.msg.sender = saved_sender;
                self.this = saved_this;
                result?;
            }
        }

        Ok(A::at(addr))
    }
}

/// Fluent builder returned by `w.deploy::<Api>(args)` and `ctx.deploy::<Api>(args)`.
pub struct CreateBuilder<'t, T: DeployTarget, A: ContractApi>
where
    A::Handler: Constructable + 'static,
{
    target: &'t mut T,
    args: Vec<Value>,
    from: Option<Address>,
    name: Option<String>,
    salt: Option<U256>,
    _phantom: PhantomData<A>,
}

impl<'t, T: DeployTarget, A: ContractApi> CreateBuilder<'t, T, A>
where
    A::Handler: Constructable + 'static,
{
    /// Set the deployer address (`msg.sender` in the constructor).
    pub fn from(mut self, sender: Address) -> Self {
        self.from = Some(sender);
        self
    }

    /// Set a label/name for tracking (defaults to type name).
    pub fn name(mut self, n: &str) -> Self {
        self.name = Some(n.to_string());
        self
    }

    /// Use CREATE2 address derivation with the given salt.
    pub fn salt(mut self, salt: U256) -> Self {
        self.salt = Some(salt);
        self
    }

    /// Deploy the contract, run its constructor, and return the typed API proxy.
    /// Reverts if the constructor fails.
    pub fn exec(self) -> EngineResult<A> {
        if let Some(salt) = self.salt {
            self.target.execute_deploy_create2::<A::Handler, A>(self.args, self.from, self.name, salt)
        } else {
            self.target.execute_deploy::<A::Handler, A>(self.args, self.from, self.name)
        }
    }
}

impl World {
    /// Deploy a contract with constructor args. Returns a builder for `.from()`, `.name()`, `.exec()`.
    ///
    /// ```ignore
    /// let usdc = w.deploy::<USDCApi>(vec![val_str("USDC"), val_str("USDC"), val_u(6)])
    ///     .from(owner)
    ///     .exec()?;
    /// ```
    pub fn deploy<A: ContractApi>(&mut self, args: Vec<Value>) -> CreateBuilder<'_, World, A>
    where
        A::Handler: Constructable + 'static,
    {
        CreateBuilder {
            target: self,
            args,
            from: None,
            name: None,
            salt: None,
            _phantom: PhantomData,
        }
    }
}

/// Extension trait giving `ExecCtx` the same `deploy` API as `World`.
pub trait ExecCtxDeploy {
    /// Deploy a contract from within an `#[rt_contract]` method (factory pattern).
    ///
    /// Uses `ctx.this` as default deployer. `msg.sender` in the child constructor
    /// is the deployer address.
    ///
    /// ```ignore
    /// let child = ctx.deploy::<ChildApi>(vec![val_u(42)]).exec()?;
    /// ```
    fn deploy<A: ContractApi>(&mut self, args: Vec<Value>) -> CreateBuilder<'_, ExecCtx, A>
    where
        A::Handler: Constructable + 'static;
}

impl ExecCtxDeploy for ExecCtx {
    fn deploy<A: ContractApi>(&mut self, args: Vec<Value>) -> CreateBuilder<'_, ExecCtx, A>
    where
        A::Handler: Constructable + 'static,
    {
        CreateBuilder {
            target: self,
            args,
            from: None,
            name: None,
            salt: None,
            _phantom: PhantomData,
        }
    }
}

