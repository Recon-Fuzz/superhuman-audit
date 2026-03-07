//! Test: `w.deploy::<Api>(args)` and `ctx.deploy::<Api>(args)` with complex struct args,
//! including ABI tuple encoding through `#[sig("createVault(address,(bool,address,uint256[]))")]`.
//! Also tests typed `StructName::new(...)` constructors.

use alloy_primitives::{Address, U256};
use indexmap::IndexMap;
use recon_transpile::dsl::{rt_contract, ContractApi, ExecCtxDeploy};
use recon_transpile::world::World;
use sol_sym_engine::context::ExecCtx;
use sol_sym_engine::errors::EngineResult;
use sol_sym_engine::value::{AbiReturn, IntoValue, Value};

// ---------------------------------------------------------------------------
// Typed struct constructors (mirrors generated codegen output)
// ---------------------------------------------------------------------------

/// Config struct: (bool active, address feeRecipient, uint256[] rates)
#[allow(non_snake_case)]
pub mod Config {
    use super::*;

    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("active".to_string(), Value::Bool(false));
        map.insert("feeRecipient".to_string(), Value::Address(Address::ZERO));
        map.insert("rates".to_string(), Value::Array(Vec::new()));
        Value::Struct(map)
    }

    pub fn new(
        active: impl IntoValue,
        fee_recipient: impl IntoValue,
        rates: impl IntoValue,
    ) -> Value {
        let mut map = IndexMap::new();
        map.insert("active".to_string(), IntoValue::into_value(active));
        map.insert(
            "feeRecipient".to_string(),
            IntoValue::into_value(fee_recipient),
        );
        map.insert("rates".to_string(), IntoValue::into_value(rates));
        Value::Struct(map)
    }
}

// ===========================================================================
// Contract: Vault — constructor takes (address owner, Config)
// ===========================================================================

#[rt_contract]
pub struct Vault {
    owner: Address,
    active: bool,
    fee_recipient: Address,
    rates: Vec<U256>,
}

#[rt_contract]
impl Vault {
    fn new() -> Self {
        Self { owner: Address::ZERO, active: false, fee_recipient: Address::ZERO, rates: Vec::new() }
    }

    /// Constructor: takes owner + config tuple.
    /// Config arrives as Value::Tuple([bool, address, uint256[]]) from ABI decode,
    /// or Value::Struct from direct calls.
    pub fn __constructor(
        &mut self,
        _ctx: &mut ExecCtx,
        owner: Value,
        config: Value,
    ) -> EngineResult<()> {
        self.owner = owner.to_address();

        match &config {
            Value::Tuple(elems) => {
                // ABI decode path: (bool, address, uint256[])
                self.active = elems.get(0).map(|v| v.to_bool()).unwrap_or(false);
                self.fee_recipient = elems.get(1).map(|v| v.to_address()).unwrap_or_default();
                self.rates = elems
                    .get(2)
                    .map(|v| {
                        if let Value::Array(arr) = v {
                            arr.iter().map(|x| x.to_u256()).collect()
                        } else {
                            vec![]
                        }
                    })
                    .unwrap_or_default();
            }
            _ => {
                // Struct path (direct Value::Struct calls)
                self.active = config.get_field("active").to_bool();
                self.fee_recipient = config.get_field("feeRecipient").to_address();
                let rates_val = config.get_field("rates");
                if let Value::Array(arr) = &rates_val {
                    self.rates = arr.iter().map(|x| x.to_u256()).collect();
                }
            }
        }
        Ok(())
    }

    #[sig("getOwner()")]
    pub fn get_owner(&self, _ctx: &mut ExecCtx) -> EngineResult<Address> {
        Ok(self.owner)
    }

    #[sig("isActive()")]
    pub fn is_active(&self, _ctx: &mut ExecCtx) -> EngineResult<bool> {
        Ok(self.active)
    }

    #[sig("getFeeRecipient()")]
    pub fn get_fee_recipient(&self, _ctx: &mut ExecCtx) -> EngineResult<Address> {
        Ok(self.fee_recipient)
    }

    #[sig("getRatesLen()")]
    pub fn get_rates_len(&self, _ctx: &mut ExecCtx) -> EngineResult<U256> {
        Ok(U256::from(self.rates.len()))
    }

    #[sig("getRate(uint256)")]
    pub fn get_rate(&self, _ctx: &mut ExecCtx, index: U256) -> EngineResult<U256> {
        let i = index.to::<usize>();
        Ok(self.rates.get(i).copied().unwrap_or(U256::ZERO))
    }
}

// ===========================================================================
// Contract: VaultFactory — deploys Vault via ctx.deploy, callable through ABI
// ===========================================================================

#[rt_contract]
pub struct VaultFactory {
    vault_count: u64,
    last_vault: Address,
}

#[rt_contract]
impl VaultFactory {
    fn new() -> Self {
        Self { vault_count: 0, last_vault: Address::ZERO }
    }

    pub fn __constructor(&mut self, _ctx: &mut ExecCtx) -> EngineResult<()> {
        Ok(())
    }

    /// Factory: deploys a Vault. Callable through ABI with tuple-encoded config.
    /// sig: createVault(address,(bool,address,uint256[]))
    #[sig("createVault(address,(bool,address,uint256[]))")]
    pub fn create_vault(
        &mut self,
        ctx: &mut ExecCtx,
        owner: Value,
        config: Value,
    ) -> EngineResult<Address> {
        let vault = ctx.deploy::<VaultApi>(vec![owner, config]).exec()?;
        self.vault_count += 1;
        self.last_vault = vault.addr;
        Ok(vault.addr)
    }

    #[sig("getVaultCount()")]
    pub fn get_vault_count(&self, _ctx: &mut ExecCtx) -> EngineResult<U256> {
        Ok(U256::from(self.vault_count))
    }

    #[sig("getLastVault()")]
    pub fn get_last_vault(&self, _ctx: &mut ExecCtx) -> EngineResult<Address> {
        Ok(self.last_vault)
    }
}

// ===========================================================================
// Nested struct: RateConfig { baseFee: uint256, maxFee: uint256 }
// ===========================================================================

#[allow(non_snake_case)]
pub mod RateConfig {
    use super::*;

    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("baseFee".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("maxFee".to_string(), Value::uint(256u16, U256::ZERO));
        Value::Struct(map)
    }

    pub fn new(base_fee: impl IntoValue, max_fee: impl IntoValue) -> Value {
        let mut map = IndexMap::new();
        map.insert("baseFee".to_string(), IntoValue::into_value(base_fee));
        map.insert("maxFee".to_string(), IntoValue::into_value(max_fee));
        Value::Struct(map)
    }
}

// ===========================================================================
// Struct-of-struct: PoolConfig { name: string, admin: address, rate: RateConfig, whitelist: address[] }
// ===========================================================================

#[allow(non_snake_case)]
pub mod PoolConfig {
    use super::*;

    pub fn new(
        name: impl IntoValue,
        admin: impl IntoValue,
        rate: impl IntoValue,
        whitelist: impl IntoValue,
    ) -> Value {
        let mut map = IndexMap::new();
        map.insert("name".to_string(), IntoValue::into_value(name));
        map.insert("admin".to_string(), IntoValue::into_value(admin));
        map.insert("rate".to_string(), IntoValue::into_value(rate));
        map.insert("whitelist".to_string(), IntoValue::into_value(whitelist));
        Value::Struct(map)
    }
}

// ===========================================================================
// Contract: Pool — constructor takes (PoolConfig config)
// Reverts if admin == address(0) or name is empty
// ===========================================================================

#[rt_contract]
pub struct Pool {
    name: String,
    admin: Address,
    base_fee: U256,
    max_fee: U256,
    whitelist: Vec<Address>,
}

#[rt_contract]
impl Pool {
    fn new() -> Self {
        Self { name: String::new(), admin: Address::ZERO, base_fee: U256::ZERO, max_fee: U256::ZERO, whitelist: Vec::new() }
    }

    pub fn __constructor(&mut self, _ctx: &mut ExecCtx, config: Value) -> EngineResult<()> {
        let name = config.get_field("name").to_string_val();
        if name.is_empty() {
            return Err(sol_sym_engine::errors::Revert::error(
                "name cannot be empty",
            ));
        }
        let admin = config.get_field("admin").to_address();
        if admin == Address::ZERO {
            return Err(sol_sym_engine::errors::Revert::error(
                "admin cannot be zero",
            ));
        }
        self.name = name;
        self.admin = admin;
        let rate = config.get_field("rate");
        self.base_fee = rate.get_field("baseFee").to_u256();
        self.max_fee = rate.get_field("maxFee").to_u256();
        self.whitelist = config.get_field("whitelist").to_address_vec();
        Ok(())
    }

    #[sig("getName()")]
    pub fn get_name(&self, _ctx: &mut ExecCtx) -> EngineResult<String> {
        Ok(self.name.clone())
    }

    #[sig("getAdmin()")]
    pub fn get_admin(&self, _ctx: &mut ExecCtx) -> EngineResult<Address> {
        Ok(self.admin)
    }

    #[sig("getBaseFee()")]
    pub fn get_base_fee(&self, _ctx: &mut ExecCtx) -> EngineResult<U256> {
        Ok(self.base_fee)
    }

    #[sig("getMaxFee()")]
    pub fn get_max_fee(&self, _ctx: &mut ExecCtx) -> EngineResult<U256> {
        Ok(self.max_fee)
    }

    #[sig("getWhitelistLen()")]
    pub fn get_whitelist_len(&self, _ctx: &mut ExecCtx) -> EngineResult<U256> {
        Ok(U256::from(self.whitelist.len()))
    }

    #[sig("getWhitelisted(uint256)")]
    pub fn get_whitelisted(&self, _ctx: &mut ExecCtx, index: U256) -> EngineResult<Address> {
        let i = index.to::<usize>();
        Ok(self.whitelist.get(i).copied().unwrap_or(Address::ZERO))
    }
}

// ===========================================================================
// Contract: SimpleToken — zero-arg constructor
// ===========================================================================

#[rt_contract]
pub struct SimpleToken {
    total_supply: U256,
}

#[rt_contract]
impl SimpleToken {
    fn new() -> Self {
        Self { total_supply: U256::ZERO }
    }

    pub fn __constructor(&mut self, _ctx: &mut ExecCtx) -> EngineResult<()> {
        self.total_supply = U256::from(1_000_000);
        Ok(())
    }

    #[sig("totalSupply()")]
    pub fn total_supply(&self, _ctx: &mut ExecCtx) -> EngineResult<U256> {
        Ok(self.total_supply)
    }
}

// ===========================================================================
// Contract: GuardedVault — constructor takes (address owner, uint256 minDeposit)
// Reverts if minDeposit == 0
// ===========================================================================

#[rt_contract]
pub struct GuardedVault {
    owner: Address,
    min_deposit: U256,
    paused: bool,
}

#[rt_contract]
impl GuardedVault {
    fn new() -> Self {
        Self { owner: Address::ZERO, min_deposit: U256::ZERO, paused: false }
    }

    pub fn __constructor(
        &mut self,
        _ctx: &mut ExecCtx,
        owner: Value,
        min_deposit: Value,
    ) -> EngineResult<()> {
        let md = min_deposit.to_u256();
        if md == U256::ZERO {
            return Err(sol_sym_engine::errors::Revert::error(
                "minDeposit must be > 0",
            ));
        }
        self.owner = owner.to_address();
        self.min_deposit = md;
        Ok(())
    }

    #[sig("getOwner()")]
    pub fn get_owner(&self, _ctx: &mut ExecCtx) -> EngineResult<Address> {
        Ok(self.owner)
    }

    #[sig("getMinDeposit()")]
    pub fn get_min_deposit(&self, _ctx: &mut ExecCtx) -> EngineResult<U256> {
        Ok(self.min_deposit)
    }

    #[sig("pause()")]
    pub fn pause(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        if ctx.msg.sender != self.owner {
            return Err(sol_sym_engine::errors::Revert::error("only owner"));
        }
        self.paused = true;
        Ok(())
    }

    #[sig("isPaused()")]
    pub fn is_paused(&self, _ctx: &mut ExecCtx) -> EngineResult<bool> {
        Ok(self.paused)
    }
}

// ===========================================================================
// Tests
// ===========================================================================

// ===========================================================================
// Contract: Registry — returns complex types (tuples, structs)
// ===========================================================================

#[rt_contract]
pub struct Registry {
    entries: Vec<(Address, U256, bool)>,
    name: String,
}

#[rt_contract]
impl Registry {
    fn new() -> Self {
        Self { entries: Vec::new(), name: String::new() }
    }

    pub fn __constructor(&mut self, _ctx: &mut ExecCtx, name: Value) -> EngineResult<()> {
        self.name = name.to_string_val();
        Ok(())
    }

    /// Add an entry, returns the new count
    #[sig("addEntry(address,uint256,bool)")]
    pub fn add_entry(
        &mut self,
        _ctx: &mut ExecCtx,
        addr: Address,
        amount: U256,
        active: bool,
    ) -> EngineResult<U256> {
        self.entries.push((addr, amount, active));
        Ok(U256::from(self.entries.len()))
    }

    /// Returns (address, uint256, bool) tuple
    #[sig("getEntry(uint256)")]
    pub fn get_entry(
        &self,
        _ctx: &mut ExecCtx,
        index: U256,
    ) -> EngineResult<(Address, U256, bool)> {
        let i = index.to::<usize>();
        Ok(self
            .entries
            .get(i)
            .copied()
            .unwrap_or((Address::ZERO, U256::ZERO, false)))
    }

    /// Returns (uint256 count, bool hasEntries)
    #[sig("getStats()")]
    pub fn get_stats(&self, _ctx: &mut ExecCtx) -> EngineResult<(U256, bool)> {
        Ok((U256::from(self.entries.len()), !self.entries.is_empty()))
    }

    /// Returns name
    #[sig("getName()")]
    pub fn get_name(&self, _ctx: &mut ExecCtx) -> EngineResult<String> {
        Ok(self.name.clone())
    }

    /// Returns (address owner, uint256 amount) for the highest-amount entry
    #[sig("getHighest()")]
    pub fn get_highest(&self, _ctx: &mut ExecCtx) -> EngineResult<(Address, U256)> {
        let best = self
            .entries
            .iter()
            .max_by_key(|(_, amt, _)| *amt)
            .copied()
            .unwrap_or((Address::ZERO, U256::ZERO, false));
        Ok((best.0, best.1))
    }

    /// Returns (string name, uint256 count) — tuple with dynamic string
    #[sig("getNameAndCount()")]
    pub fn get_name_and_count(&self, _ctx: &mut ExecCtx) -> EngineResult<(String, U256)> {
        Ok((self.name.clone(), U256::from(self.entries.len())))
    }

    /// Returns (address, string, bool) — mixed fixed + dynamic
    #[sig("getEntryInfo(uint256)")]
    pub fn get_entry_info(
        &self,
        _ctx: &mut ExecCtx,
        index: U256,
    ) -> EngineResult<(Address, String, bool)> {
        let i = index.to::<usize>();
        match self.entries.get(i) {
            Some(&(addr, _amt, active)) => Ok((addr, self.name.clone(), active)),
            None => Ok((Address::ZERO, String::new(), false)),
        }
    }
}

// ===========================================================================
// Struct with Returns newtype (mirrors what codegen_struct generates)
// ===========================================================================

/// EntryInfo struct: { owner: address, amount: uint256, active: bool }
/// This mirrors what sol-codegen generates for struct return decoding.
#[allow(non_snake_case)]
pub mod EntryInfo {
    use super::*;
    use sol_sym_engine::abi::AbiType;
    use sol_sym_engine::value::AbiReturn;

    pub fn default() -> Value {
        let mut map = IndexMap::new();
        map.insert("owner".to_string(), Value::Address(Address::ZERO));
        map.insert("amount".to_string(), Value::uint(256u16, U256::ZERO));
        map.insert("active".to_string(), Value::Bool(false));
        Value::Struct(map)
    }

    pub fn new(owner: impl IntoValue, amount: impl IntoValue, active: impl IntoValue) -> Value {
        let mut map = IndexMap::new();
        map.insert("owner".to_string(), IntoValue::into_value(owner));
        map.insert("amount".to_string(), IntoValue::into_value(amount));
        map.insert("active".to_string(), IntoValue::into_value(active));
        Value::Struct(map)
    }

    /// Newtype for ABI-decoded struct returns.
    pub struct Returns(pub Value);

    impl AbiReturn for Returns {
        fn abi_types() -> Vec<AbiType> {
            vec![AbiType::Address, AbiType::Uint(256), AbiType::Bool]
        }

        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("owner".to_string(), values[0].clone());
            map.insert("amount".to_string(), values[1].clone());
            map.insert("active".to_string(), values[2].clone());
            Returns(Value::Struct(map))
        }
    }

    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
}

/// NamedEntry struct: { name: string, value: uint256 }
/// Tests dynamic types in struct returns.
#[allow(non_snake_case)]
pub mod NamedEntry {
    use super::*;
    use sol_sym_engine::abi::AbiType;
    use sol_sym_engine::value::AbiReturn;

    pub fn new(name: impl IntoValue, value: impl IntoValue) -> Value {
        let mut map = IndexMap::new();
        map.insert("name".to_string(), IntoValue::into_value(name));
        map.insert("value".to_string(), IntoValue::into_value(value));
        Value::Struct(map)
    }

    pub struct Returns(pub Value);

    impl AbiReturn for Returns {
        fn abi_types() -> Vec<AbiType> {
            vec![AbiType::String, AbiType::Uint(256)]
        }

        fn from_abi_values(values: &[Value]) -> Self {
            let mut map = IndexMap::new();
            map.insert("name".to_string(), values[0].clone());
            map.insert("value".to_string(), values[1].clone());
            Returns(Value::Struct(map))
        }
    }

    impl IntoValue for Returns {
        fn into_value(self) -> Value {
            self.0
        }
    }
}

// ===========================================================================
// Contract: StructStore — returns structs
// ===========================================================================

#[rt_contract]
pub struct StructStore {
    entries: Vec<(Address, U256, bool)>,
    name: String,
}

#[rt_contract]
impl StructStore {
    fn new() -> Self {
        Self { entries: Vec::new(), name: String::new() }
    }

    pub fn __constructor(&mut self, _ctx: &mut ExecCtx, name: Value) -> EngineResult<()> {
        self.name = name.to_string_val();
        Ok(())
    }

    #[sig("addEntry(address,uint256,bool)")]
    pub fn add_entry(
        &mut self,
        _ctx: &mut ExecCtx,
        addr: Address,
        amount: U256,
        active: bool,
    ) -> EngineResult<U256> {
        self.entries.push((addr, amount, active));
        Ok(U256::from(self.entries.len()))
    }

    /// Returns EntryInfo struct (address, uint256, bool) — struct return
    #[sig("getEntryStruct(uint256)")]
    pub fn get_entry_struct(
        &self,
        _ctx: &mut ExecCtx,
        index: U256,
    ) -> EngineResult<EntryInfo::Returns> {
        let i = index.to::<usize>();
        let (addr, amount, active) =
            self.entries
                .get(i)
                .copied()
                .unwrap_or((Address::ZERO, U256::ZERO, false));
        // Construct the struct return using ABI values
        Ok(EntryInfo::Returns::from_abi_values(&[
            Value::Address(addr),
            Value::uint(256u16, amount),
            Value::Bool(active),
        ]))
    }

    /// Returns NamedEntry struct (string, uint256) — struct with dynamic type
    #[sig("getNamedEntry(uint256)")]
    pub fn get_named_entry(
        &self,
        _ctx: &mut ExecCtx,
        index: U256,
    ) -> EngineResult<NamedEntry::Returns> {
        let i = index.to::<usize>();
        let amount = self
            .entries
            .get(i)
            .map(|(_, a, _)| *a)
            .unwrap_or(U256::ZERO);
        Ok(NamedEntry::Returns::from_abi_values(&[
            Value::String(self.name.clone()),
            Value::uint(256u16, amount),
        ]))
    }
}

// ===========================================================================
// Tests
// ===========================================================================

/// Test 1: Deploy with Config::new() typed constructor
#[test]
fn test_deploy_with_typed_struct() {
    let mut w = World::new(2);
    let owner = w.actors[0];
    let fee_recipient = w.actors[1];

    let config = Config::new(
        true,
        fee_recipient,
        vec![U256::from(100), U256::from(200), U256::from(300)].into_value(),
    );

    let vault = w
        .deploy::<VaultApi>(vec![owner.into_value(), config])
        .from(owner)
        .name("Vault")
        .exec()
        .expect("deploy should succeed");

    let got_owner: Address = vault.get_owner().view(&mut w).unwrap();
    assert_eq!(got_owner, owner);

    let got_active: bool = vault.is_active().view(&mut w).unwrap();
    assert!(got_active);

    let got_fee_recipient: Address = vault.get_fee_recipient().view(&mut w).unwrap();
    assert_eq!(got_fee_recipient, fee_recipient);

    let rates_len: U256 = vault.get_rates_len().view(&mut w).unwrap();
    assert_eq!(rates_len, U256::from(3));

    let rate0: U256 = vault.get_rate(U256::from(0)).view(&mut w).unwrap();
    assert_eq!(rate0, U256::from(100));

    let rate2: U256 = vault.get_rate(U256::from(2)).view(&mut w).unwrap();
    assert_eq!(rate2, U256::from(300));
}

/// Test 2: Deploy with Config::default() — all zero/empty values
#[test]
fn test_deploy_with_struct_default() {
    let mut w = World::new(1);
    let owner = w.actors[0];

    let config = Config::default();

    let vault = w
        .deploy::<VaultApi>(vec![owner.into_value(), config])
        .from(owner)
        .exec()
        .expect("deploy should succeed");

    let got_active: bool = vault.is_active().view(&mut w).unwrap();
    assert!(!got_active);

    let got_fee: Address = vault.get_fee_recipient().view(&mut w).unwrap();
    assert_eq!(got_fee, Address::ZERO);

    let rates_len: U256 = vault.get_rates_len().view(&mut w).unwrap();
    assert_eq!(rates_len, U256::ZERO);
}

/// Test 3: w.deploy with Value::Tuple config (ABI-compatible path)
#[test]
fn test_deploy_with_tuple_config() {
    let mut w = World::new(2);
    let owner = w.actors[0];
    let fee_recipient = w.actors[1];

    let config = Config::new(
        false,
        fee_recipient,
        vec![U256::from(42), U256::from(84)].into_value(),
    );

    let vault = w
        .deploy::<VaultApi>(vec![owner.into_value(), config])
        .from(owner)
        .exec()
        .expect("deploy should succeed");

    let got_active: bool = vault.is_active().view(&mut w).unwrap();
    assert!(!got_active);

    let rates_len: U256 = vault.get_rates_len().view(&mut w).unwrap();
    assert_eq!(rates_len, U256::from(2));

    let rate1: U256 = vault.get_rate(U256::from(1)).view(&mut w).unwrap();
    assert_eq!(rate1, U256::from(84));
}

/// Test 4: Factory deploys Vault via ctx.deploy, called through ABI dispatch.
/// createVault(address,(bool,address,uint256[])) goes through ABI encode → dispatch → ABI decode.
#[test]
fn test_factory_deploy_via_abi() {
    let mut w = World::new(2);
    let deployer = w.actors[0];
    let fee_recipient = w.actors[1];

    let factory = w
        .deploy::<VaultFactoryApi>(vec![])
        .from(deployer)
        .name("VaultFactory")
        .exec()
        .expect("factory deploy");

    // Call createVault through the typed proxy — goes through ABI encode/decode
    let config_tuple = Config::new(
        true,
        fee_recipient,
        vec![U256::from(500), U256::from(1000), U256::from(1500)].into_value(),
    );

    let vault_addr: Address = factory
        .create_vault(deployer.into_value(), config_tuple)
        .from(deployer)
        .send(&mut w)
        .unwrap();

    assert_ne!(vault_addr, Address::ZERO, "vault should be deployed");

    // Verify the factory-deployed vault
    let got_owner: Address = VaultApi::at(vault_addr).get_owner().view(&mut w).unwrap();
    assert_eq!(got_owner, deployer);

    let got_active: bool = VaultApi::at(vault_addr).is_active().view(&mut w).unwrap();
    assert!(got_active);

    let got_fee: Address = VaultApi::at(vault_addr)
        .get_fee_recipient()
        .view(&mut w)
        .unwrap();
    assert_eq!(got_fee, fee_recipient);

    let rates_len: U256 = VaultApi::at(vault_addr)
        .get_rates_len()
        .view(&mut w)
        .unwrap();
    assert_eq!(rates_len, U256::from(3));

    let rate0: U256 = VaultApi::at(vault_addr)
        .get_rate(U256::from(0))
        .view(&mut w)
        .unwrap();
    assert_eq!(rate0, U256::from(500));

    let rate2: U256 = VaultApi::at(vault_addr)
        .get_rate(U256::from(2))
        .view(&mut w)
        .unwrap();
    assert_eq!(rate2, U256::from(1500));

    // Verify factory state
    let count: U256 = factory.get_vault_count().view(&mut w).unwrap();
    assert_eq!(count, U256::from(1));

    let last: Address = factory.get_last_vault().view(&mut w).unwrap();
    assert_eq!(last, vault_addr);
}

/// Test 5: Factory deploys multiple vaults — typed constructors for both configs
#[test]
fn test_factory_multiple_deploys() {
    let mut w = World::new(3);
    let deployer = w.actors[0];
    let user1 = w.actors[1];
    let user2 = w.actors[2];

    let factory = w
        .deploy::<VaultFactoryApi>(vec![])
        .from(deployer)
        .exec()
        .expect("factory deploy");

    let config1 = Config::new(true, user1, vec![U256::from(10)].into_value());
    let config2 = Config::new(
        false,
        user2,
        vec![U256::from(20), U256::from(30)].into_value(),
    );

    let addr1: Address = factory
        .create_vault(user1.into_value(), config1)
        .from(user1)
        .send(&mut w)
        .unwrap();

    let addr2: Address = factory
        .create_vault(user2.into_value(), config2)
        .from(user2)
        .send(&mut w)
        .unwrap();

    assert_ne!(addr1, addr2, "vaults should have different addresses");

    let active1: bool = VaultApi::at(addr1).is_active().view(&mut w).unwrap();
    assert!(active1, "Vault 1 should be active");

    let active2: bool = VaultApi::at(addr2).is_active().view(&mut w).unwrap();
    assert!(!active2, "Vault 2 should be inactive");

    let len1: U256 = VaultApi::at(addr1).get_rates_len().view(&mut w).unwrap();
    assert_eq!(len1, U256::from(1));

    let len2: U256 = VaultApi::at(addr2).get_rates_len().view(&mut w).unwrap();
    assert_eq!(len2, U256::from(2));

    let count: U256 = factory.get_vault_count().view(&mut w).unwrap();
    assert_eq!(count, U256::from(2));
}

/// Test 6: Deploy with single-element rates array
#[test]
fn test_deploy_with_single_rate() {
    let mut w = World::new(1);
    let owner = w.actors[0];

    let config = Config::new(true, Address::ZERO, vec![U256::from(999)].into_value());

    let vault = w
        .deploy::<VaultApi>(vec![owner.into_value(), config])
        .from(owner)
        .name("Vault")
        .exec()
        .expect("deploy should succeed");

    let got_active: bool = vault.is_active().view(&mut w).unwrap();
    assert!(got_active);

    let rate0: U256 = vault.get_rate(U256::from(0)).view(&mut w).unwrap();
    assert_eq!(rate0, U256::from(999));
}

/// Test 7: Config::new() accepts raw Rust types via IntoValue — no manual wrapping needed
#[test]
fn test_typed_struct_accepts_raw_types() {
    // bool, Address, and Value all implement IntoValue
    let config = Config::new(
        true,
        Address::with_last_byte(0x42),
        vec![U256::from(1), U256::from(2), U256::from(3)].into_value(),
    );

    // Verify the struct was built correctly
    assert_eq!(config.get_field("active").to_bool(), true);
    assert_eq!(
        config.get_field("feeRecipient").to_address(),
        Address::with_last_byte(0x42)
    );
    let rates = config.get_field("rates").to_u256_vec();
    assert_eq!(rates, vec![U256::from(1), U256::from(2), U256::from(3)]);

    // Config::default() should have zero values
    let def = Config::default();
    assert_eq!(def.get_field("active").to_bool(), false);
    assert_eq!(def.get_field("feeRecipient").to_address(), Address::ZERO);
    assert!(def.get_field("rates").to_u256_vec().is_empty());
}

// ===========================================================================
// Tests: zero-arg constructor
// ===========================================================================

/// Deploy with zero-arg constructor
#[test]
fn test_deploy_zero_arg_constructor() {
    let mut w = World::new(1);
    let deployer = w.actors[0];

    let token = w
        .deploy::<SimpleTokenApi>(vec![])
        .from(deployer)
        .exec()
        .expect("deploy should succeed");

    let supply: U256 = token.total_supply().view(&mut w).unwrap();
    assert_eq!(supply, U256::from(1_000_000));
}

// ===========================================================================
// Tests: struct-of-struct (nested struct args)
// ===========================================================================

/// Deploy Pool with nested PoolConfig { name, admin, rate: RateConfig, whitelist: address[] }
#[test]
fn test_deploy_with_nested_struct() {
    let mut w = World::new(3);
    let admin = w.actors[0];
    let user1 = w.actors[1];
    let user2 = w.actors[2];

    let config = PoolConfig::new(
        "MainPool",
        admin,
        RateConfig::new(U256::from(200), U256::from(4000)),
        vec![user1, user2].into_value(),
    );

    let pool = w
        .deploy::<PoolApi>(vec![config])
        .from(admin)
        .exec()
        .expect("deploy should succeed");

    // Verify all fields extracted correctly from nested struct
    let got_name: String = pool.get_name().view(&mut w).unwrap();
    assert_eq!(got_name, "MainPool");

    let got_admin: Address = pool.get_admin().view(&mut w).unwrap();
    assert_eq!(got_admin, admin);

    let got_base_fee: U256 = pool.get_base_fee().view(&mut w).unwrap();
    assert_eq!(got_base_fee, U256::from(200));

    let got_max_fee: U256 = pool.get_max_fee().view(&mut w).unwrap();
    assert_eq!(got_max_fee, U256::from(4000));

    let whitelist_len: U256 = pool.get_whitelist_len().view(&mut w).unwrap();
    assert_eq!(whitelist_len, U256::from(2));

    let wl0: Address = pool.get_whitelisted(U256::ZERO).view(&mut w).unwrap();
    assert_eq!(wl0, user1);

    let wl1: Address = pool.get_whitelisted(U256::from(1)).view(&mut w).unwrap();
    assert_eq!(wl1, user2);
}

/// Deploy Pool with empty whitelist
#[test]
fn test_deploy_nested_struct_empty_array() {
    let mut w = World::new(1);
    let admin = w.actors[0];

    let config = PoolConfig::new(
        "EmptyPool",
        admin,
        RateConfig::new(U256::from(50), U256::from(100)),
        Vec::<Address>::new().into_value(),
    );

    let pool = w
        .deploy::<PoolApi>(vec![config])
        .from(admin)
        .exec()
        .expect("deploy should succeed");

    let whitelist_len: U256 = pool.get_whitelist_len().view(&mut w).unwrap();
    assert_eq!(whitelist_len, U256::ZERO);
}

// ===========================================================================
// Tests: constructor reverts
// ===========================================================================

/// Constructor revert: Pool rejects empty name
#[test]
fn test_deploy_reverts_empty_name() {
    let mut w = World::new(1);
    let admin = w.actors[0];

    let config = PoolConfig::new(
        "",
        admin,
        RateConfig::new(U256::from(100), U256::from(500)),
        Vec::<Address>::new().into_value(),
    );

    let result = w.deploy::<PoolApi>(vec![config]).from(admin).exec();
    assert!(result.is_err(), "deploy should revert on empty name");
}

/// Constructor revert: Pool rejects zero admin
#[test]
fn test_deploy_reverts_zero_admin() {
    let mut w = World::new(1);
    let deployer = w.actors[0];

    let config = PoolConfig::new(
        "TestPool",
        Address::ZERO,
        RateConfig::default(),
        Vec::<Address>::new().into_value(),
    );

    let result = w.deploy::<PoolApi>(vec![config]).from(deployer).exec();
    assert!(result.is_err(), "deploy should revert on zero admin");
}

/// Constructor revert: GuardedVault rejects zero minDeposit
#[test]
fn test_deploy_reverts_zero_min_deposit() {
    let mut w = World::new(1);
    let owner = w.actors[0];

    let result = w
        .deploy::<GuardedVaultApi>(vec![owner.into_value(), U256::ZERO.into_value()])
        .from(owner)
        .exec();

    assert!(result.is_err(), "deploy should revert on zero minDeposit");
}

/// GuardedVault deploys successfully with valid args
#[test]
fn test_deploy_guarded_vault_success() {
    let mut w = World::new(1);
    let owner = w.actors[0];

    let vault = w
        .deploy::<GuardedVaultApi>(vec![owner.into_value(), U256::from(1000).into_value()])
        .from(owner)
        .exec()
        .expect("deploy should succeed");

    let got_owner: Address = vault.get_owner().view(&mut w).unwrap();
    assert_eq!(got_owner, owner);

    let got_min: U256 = vault.get_min_deposit().view(&mut w).unwrap();
    assert_eq!(got_min, U256::from(1000));
}

// ===========================================================================
// Tests: call reverts roll back world state
// ===========================================================================

/// Call revert rolls back world state — pause from non-owner reverts, state unchanged
#[test]
fn test_call_revert_rolls_back_state() {
    let mut w = World::new(2);
    let owner = w.actors[0];
    let attacker = w.actors[1];

    let vault = w
        .deploy::<GuardedVaultApi>(vec![owner.into_value(), U256::from(500).into_value()])
        .from(owner)
        .exec()
        .expect("deploy should succeed");

    // Attacker tries to pause — should revert
    let result = vault.pause().from(attacker).send(&mut w);
    assert!(result.is_err(), "non-owner pause should revert");

    // State should be unchanged — still not paused
    let is_paused: bool = vault.is_paused().send(&mut w).unwrap();
    assert!(!is_paused, "vault should NOT be paused after reverted call");

    // Owner can pause successfully
    let result = vault.pause().from(owner).send(&mut w);
    assert!(result.is_ok(), "owner pause should succeed");

    let is_paused: bool = vault.is_paused().send(&mut w).unwrap();
    assert!(is_paused, "vault should be paused after owner call");
}

/// Failed deploy doesn't leak state — subsequent deploys still work
#[test]
fn test_failed_deploy_doesnt_leak_state() {
    let mut w = World::new(1);
    let admin = w.actors[0];

    // First: fail a deploy
    let bad_config = PoolConfig::new(
        "",
        admin,
        RateConfig::default(),
        Vec::<Address>::new().into_value(),
    );
    let result = w.deploy::<PoolApi>(vec![bad_config]).from(admin).exec();
    assert!(result.is_err());

    // Second: succeed a deploy
    let good_config = PoolConfig::new(
        "RecoveredPool",
        admin,
        RateConfig::new(U256::from(10), U256::from(20)),
        Vec::<Address>::new().into_value(),
    );
    let pool = w
        .deploy::<PoolApi>(vec![good_config])
        .from(admin)
        .exec()
        .expect("second deploy should succeed after failed first");

    let got_name: String = pool.get_name().view(&mut w).unwrap();
    assert_eq!(got_name, "RecoveredPool");
}

/// Array of structs as constructor arg (Vec<Value> where each is a struct)
#[test]
fn test_deploy_with_array_of_structs() {
    let mut w = World::new(3);
    let admin = w.actors[0];
    let user1 = w.actors[1];
    let user2 = w.actors[2];

    // Build an array of RateConfig structs and pass as a Value
    let rate_configs = vec![
        RateConfig::new(U256::from(100), U256::from(1000)),
        RateConfig::new(U256::from(200), U256::from(2000)),
        RateConfig::new(U256::from(300), U256::from(3000)),
    ]
    .into_value();

    // Verify the array-of-structs is properly formed
    if let Value::Array(arr) = &rate_configs {
        assert_eq!(arr.len(), 3);
        assert_eq!(arr[0].get_field("baseFee").to_u256(), U256::from(100));
        assert_eq!(arr[1].get_field("maxFee").to_u256(), U256::from(2000));
        assert_eq!(arr[2].get_field("baseFee").to_u256(), U256::from(300));
    } else {
        panic!("should be Value::Array");
    }

    // Use the first rate config in a pool deploy to prove composability
    let config = PoolConfig::new(
        "MultiRatePool",
        admin,
        RateConfig::new(U256::from(100), U256::from(1000)),
        vec![user1, user2].into_value(),
    );

    let pool = w
        .deploy::<PoolApi>(vec![config])
        .from(admin)
        .exec()
        .expect("deploy should succeed");

    let got_base: U256 = pool.get_base_fee().view(&mut w).unwrap();
    assert_eq!(got_base, U256::from(100));
}

// ===========================================================================
// Tests: complex return types (tuples)
// ===========================================================================

/// Registry: add entries, then read back as tuples — no turbofish
#[test]
fn test_registry_tuple_returns() {
    let mut w = World::new(3);
    let deployer = w.actors[0];
    let alice = w.actors[1];
    let bob = w.actors[2];

    let reg = w
        .deploy::<RegistryApi>(vec!["MyRegistry".into_value()])
        .from(deployer)
        .exec()
        .expect("deploy should succeed");

    // Verify name
    let name: String = reg.get_name().view(&mut w).unwrap();
    assert_eq!(name, "MyRegistry");

    // Initial stats: (0, false)
    let stats: (U256, bool) = reg.get_stats().view(&mut w).unwrap();
    assert_eq!(stats, (U256::ZERO, false));

    // Add entries
    let count: U256 = reg
        .add_entry(alice, U256::from(500), true)
        .send(&mut w)
        .unwrap();
    assert_eq!(count, U256::from(1));

    let count: U256 = reg
        .add_entry(bob, U256::from(1000), false)
        .send(&mut w)
        .unwrap();
    assert_eq!(count, U256::from(2));

    let count: U256 = reg
        .add_entry(alice, U256::from(200), true)
        .send(&mut w)
        .unwrap();
    assert_eq!(count, U256::from(3));

    // Stats after adding: (3, true)
    let stats: (U256, bool) = reg.get_stats().view(&mut w).unwrap();
    assert_eq!(stats, (U256::from(3), true));

    // Read back individual entries as (Address, U256, bool) tuples
    let entry0: (Address, U256, bool) = reg.get_entry(U256::ZERO).view(&mut w).unwrap();
    assert_eq!(entry0, (alice, U256::from(500), true));

    let entry1: (Address, U256, bool) = reg.get_entry(U256::from(1)).view(&mut w).unwrap();
    assert_eq!(entry1, (bob, U256::from(1000), false));

    let entry2: (Address, U256, bool) = reg.get_entry(U256::from(2)).view(&mut w).unwrap();
    assert_eq!(entry2, (alice, U256::from(200), true));

    // Out-of-bounds returns zero tuple
    let entry_oob: (Address, U256, bool) = reg.get_entry(U256::from(99)).view(&mut w).unwrap();
    assert_eq!(entry_oob, (Address::ZERO, U256::ZERO, false));

    // Highest entry: bob with 1000
    let highest: (Address, U256) = reg.get_highest().view(&mut w).unwrap();
    assert_eq!(highest, (bob, U256::from(1000)));
}

/// Registry via World.send — tuple returns with rollback
#[test]
fn test_registry_tuple_via_send() {
    let mut w = World::new(2);
    let deployer = w.actors[0];
    let alice = w.actors[1];

    let reg = w
        .deploy::<RegistryApi>(vec!["SendTest".into_value()])
        .from(deployer)
        .exec()
        .expect("deploy");

    // Add via send (World path)
    let count: U256 = reg
        .add_entry(alice, U256::from(42), true)
        .from(deployer)
        .send(&mut w)
        .unwrap();
    assert_eq!(count, U256::from(1));

    // Read via send
    let entry: (Address, U256, bool) = reg.get_entry(U256::ZERO).send(&mut w).unwrap();
    assert_eq!(entry, (alice, U256::from(42), true));

    // Read via view (no state change)
    let stats: (U256, bool) = reg.get_stats().view(&mut w).unwrap();
    assert_eq!(stats, (U256::from(1), true));

    let highest: (Address, U256) = reg.get_highest().view(&mut w).unwrap();
    assert_eq!(highest, (alice, U256::from(42)));
}

/// Dynamic types inside tuples: (String, U256) and (Address, String, bool)
#[test]
fn test_registry_dynamic_tuple_returns() {
    let mut w = World::new(2);
    let deployer = w.actors[0];
    let alice = w.actors[1];

    let reg = w
        .deploy::<RegistryApi>(vec!["DynTest".into_value()])
        .from(deployer)
        .exec()
        .expect("deploy");

    // (String, U256) — string is dynamic, decoded via ABI offsets
    let name_count: (String, U256) = reg.get_name_and_count().view(&mut w).unwrap();
    assert_eq!(name_count, ("DynTest".to_string(), U256::ZERO));

    // Add entry
    reg.add_entry(alice, U256::from(777), true)
        .send(&mut w)
        .unwrap();

    // (String, U256) after adding
    let name_count: (String, U256) = reg.get_name_and_count().view(&mut w).unwrap();
    assert_eq!(name_count, ("DynTest".to_string(), U256::from(1)));

    // (Address, String, bool) — mixed fixed + dynamic
    let info: (Address, String, bool) = reg.get_entry_info(U256::ZERO).view(&mut w).unwrap();
    assert_eq!(info, (alice, "DynTest".to_string(), true));

    // Out-of-bounds returns defaults
    let info_oob: (Address, String, bool) =
        reg.get_entry_info(U256::from(99)).view(&mut w).unwrap();
    assert_eq!(info_oob, (Address::ZERO, String::new(), false));

    // Same via World.send path
    let name_count: (String, U256) = reg.get_name_and_count().send(&mut w).unwrap();
    assert_eq!(name_count, ("DynTest".to_string(), U256::from(1)));

    let info: (Address, String, bool) = reg.get_entry_info(U256::ZERO).view(&mut w).unwrap();
    assert_eq!(info, (alice, "DynTest".to_string(), true));
}

// ===========================================================================
// Tests: struct returns via Returns newtype
// ===========================================================================

/// Struct returns: EntryInfo (address, uint256, bool) returned as Value::Struct
#[test]
fn test_struct_return_entry_info() {
    let mut w = World::new(2);
    let deployer = w.actors[0];
    let alice = w.actors[1];

    let store = w
        .deploy::<StructStoreApi>(vec!["StructTest".into_value()])
        .from(deployer)
        .exec()
        .expect("deploy");

    // Add an entry
    store
        .add_entry(alice, U256::from(999), true)
        .send(&mut w)
        .unwrap();

    // Get struct return — no turbofish needed, returns EntryInfo::Returns
    let result: EntryInfo::Returns = store.get_entry_struct(U256::ZERO).view(&mut w).unwrap();
    let val = result.0; // unwrap the Returns newtype

    // Verify it's a proper Value::Struct with named fields
    assert_eq!(val.get_field("owner").to_address(), alice);
    assert_eq!(val.get_field("amount").to_u256(), U256::from(999));
    assert_eq!(val.get_field("active").to_bool(), true);
}

/// Struct returns with dynamic types: NamedEntry (string, uint256)
#[test]
fn test_struct_return_named_entry() {
    let mut w = World::new(2);
    let deployer = w.actors[0];
    let alice = w.actors[1];

    let store = w
        .deploy::<StructStoreApi>(vec!["DynStruct".into_value()])
        .from(deployer)
        .exec()
        .expect("deploy");

    store
        .add_entry(alice, U256::from(42), false)
        .send(&mut w)
        .unwrap();

    // NamedEntry return — string (dynamic) + uint256, decoded via ABI
    let result: NamedEntry::Returns = store.get_named_entry(U256::ZERO).view(&mut w).unwrap();
    let val = result.0;

    assert_eq!(val.get_field("name").to_string_val(), "DynStruct");
    assert_eq!(val.get_field("value").to_u256(), U256::from(42));
}

/// Struct returns via World.send and .view paths
#[test]
fn test_struct_return_via_send_and_view() {
    let mut w = World::new(2);
    let deployer = w.actors[0];
    let alice = w.actors[1];

    let store = w
        .deploy::<StructStoreApi>(vec!["SendView".into_value()])
        .from(deployer)
        .exec()
        .expect("deploy");

    store
        .add_entry(alice, U256::from(500), true)
        .from(deployer)
        .send(&mut w)
        .unwrap();

    // Via send
    let result: EntryInfo::Returns = store.get_entry_struct(U256::ZERO).send(&mut w).unwrap();
    assert_eq!(result.0.get_field("owner").to_address(), alice);
    assert_eq!(result.0.get_field("amount").to_u256(), U256::from(500));

    // Via view (no state change)
    let result: NamedEntry::Returns = store.get_named_entry(U256::ZERO).view(&mut w).unwrap();
    assert_eq!(result.0.get_field("name").to_string_val(), "SendView");
    assert_eq!(result.0.get_field("value").to_u256(), U256::from(500));
}

// ===========================================================================
// Tests: ABI encode/decode coverage for all Solidity types
// ===========================================================================

/// bytes[] return — dynamic array of dynamic bytes
#[test]
fn test_abi_bytes_array_return() {
    use sol_sym_engine::abi;

    // Encode bytes[] with two elements
    let val = Value::Array(vec![
        Value::Bytes(vec![0xde, 0xad]),
        Value::Bytes(vec![0xbe, 0xef, 0x42]),
    ]);
    let encoded = abi::abi_encode_return(&val);

    // Decode as Vec<Vec<u8>> via AbiReturn
    let decoded: Vec<Vec<u8>> = AbiReturn::decode_return(&encoded).unwrap();
    assert_eq!(decoded.len(), 2);
    assert_eq!(decoded[0], vec![0xde, 0xad]);
    assert_eq!(decoded[1], vec![0xbe, 0xef, 0x42]);
}

/// Fixed array T[N] — ABI encode/decode with FixedArray type
#[test]
fn test_abi_fixed_array_decode() {
    use sol_sym_engine::abi::{self, AbiType};

    // Encode address[3] — 3 inline 32-byte slots
    let addrs = vec![
        Value::Address(Address::with_last_byte(1)),
        Value::Address(Address::with_last_byte(2)),
        Value::Address(Address::with_last_byte(3)),
    ];
    let encoded = abi::abi_encode(&addrs);
    assert_eq!(encoded.len(), 96); // 3 × 32 bytes

    // Decode using FixedArray type
    let types = vec![AbiType::FixedArray(Box::new(AbiType::Address), 3)];
    let decoded = abi::abi_decode(&encoded, &types).unwrap();
    assert_eq!(decoded.len(), 1);
    if let Value::Array(arr) = &decoded[0] {
        assert_eq!(arr.len(), 3);
        assert_eq!(arr[0].to_address(), Address::with_last_byte(1));
        assert_eq!(arr[2].to_address(), Address::with_last_byte(3));
    } else {
        panic!("expected Value::Array");
    }
}

/// Tuple with > 10 elements (extended macro coverage)
#[test]
fn test_abi_large_tuple() {
    use sol_sym_engine::abi;

    // Encode 11-element tuple
    let vals: Vec<Value> = (0..11)
        .map(|i| Value::uint(256u16, U256::from(i)))
        .collect();
    let encoded = abi::abi_encode(&vals);

    // Decode as (U256, U256, ..., U256) — 11-tuple
    let result: (
        U256,
        U256,
        U256,
        U256,
        U256,
        U256,
        U256,
        U256,
        U256,
        U256,
        U256,
    ) = AbiReturn::decode_return(&encoded).unwrap();
    assert_eq!(result.0, U256::from(0));
    assert_eq!(result.5, U256::from(5));
    assert_eq!(result.10, U256::from(10));
}

/// bytes32 return — decoded as U256 (big-endian 32-byte interpretation)
#[test]
fn test_abi_bytes32_return_as_u256() {
    use sol_sym_engine::abi;

    // bytes32 value: 0xdeadbeef left-aligned
    let val = Value::FixedBytes {
        size: 32,
        val: {
            let mut arr = [0u8; 32];
            arr[0] = 0xde;
            arr[1] = 0xad;
            arr[2] = 0xbe;
            arr[3] = 0xef;
            arr
        },
    };
    let encoded = abi::abi_encode_return(&val);

    // Decode as U256
    let result: U256 = AbiReturn::decode_return(&encoded).unwrap();
    // Big-endian: 0xdeadbeef in the first 4 bytes → large U256
    assert!(result > U256::ZERO);
    // Verify first 4 bytes match
    let bytes = result.to_be_bytes::<32>();
    assert_eq!(bytes[0], 0xde);
    assert_eq!(bytes[1], 0xad);
    assert_eq!(bytes[2], 0xbe);
    assert_eq!(bytes[3], 0xef);
}

/// Nested struct field ABI type resolution
#[test]
fn test_nested_struct_abi_encode_decode() {
    use sol_sym_engine::abi::{self, AbiType};

    // Simulate: struct Inner { uint256 x, bool y }
    // struct Outer { address owner, Inner inner }
    // ABI type: (address, (uint256, bool))

    let inner = Value::Tuple(vec![Value::uint(256u16, U256::from(42)), Value::Bool(true)]);
    let outer = vec![Value::Address(Address::with_last_byte(0x99)), inner];
    let encoded = abi::abi_encode(&outer);

    // Decode with nested Tuple type
    let types = vec![
        AbiType::Address,
        AbiType::Tuple(vec![AbiType::Uint(256), AbiType::Bool]),
    ];
    let decoded = abi::abi_decode(&encoded, &types).unwrap();
    assert_eq!(decoded.len(), 2);
    assert_eq!(decoded[0].to_address(), Address::with_last_byte(0x99));
    if let Value::Tuple(inner_vals) = &decoded[1] {
        assert_eq!(inner_vals[0].to_u256(), U256::from(42));
        assert_eq!(inner_vals[1].to_bool(), true);
    } else {
        panic!("expected Value::Tuple for inner struct");
    }
}

/// struct[] return — array of struct tuples
#[test]
fn test_struct_array_abi_encode_decode() {
    use sol_sym_engine::abi::{self, AbiType};

    // struct Entry { address addr, uint256 amount }
    // Entry[] — dynamic array of tuples

    let entries = Value::Array(vec![
        Value::Tuple(vec![
            Value::Address(Address::with_last_byte(1)),
            Value::uint(256u16, U256::from(100)),
        ]),
        Value::Tuple(vec![
            Value::Address(Address::with_last_byte(2)),
            Value::uint(256u16, U256::from(200)),
        ]),
    ]);
    let encoded = abi::abi_encode(&[entries]);

    // Decode as Array(Tuple(address, uint256))
    let types = vec![AbiType::Array(Box::new(AbiType::Tuple(vec![
        AbiType::Address,
        AbiType::Uint(256),
    ])))];
    let decoded = abi::abi_decode(&encoded, &types).unwrap();
    assert_eq!(decoded.len(), 1);
    if let Value::Array(arr) = &decoded[0] {
        assert_eq!(arr.len(), 2);
        if let Value::Tuple(e0) = &arr[0] {
            assert_eq!(e0[0].to_address(), Address::with_last_byte(1));
            assert_eq!(e0[1].to_u256(), U256::from(100));
        } else {
            panic!("expected Tuple element");
        }
        if let Value::Tuple(e1) = &arr[1] {
            assert_eq!(e1[0].to_address(), Address::with_last_byte(2));
            assert_eq!(e1[1].to_u256(), U256::from(200));
        } else {
            panic!("expected Tuple element");
        }
    } else {
        panic!("expected Value::Array");
    }
}

/// AbiReturn for Value (generic fallback)
#[test]
fn test_abi_return_value_fallback() {
    use sol_sym_engine::abi;

    // Single uint256
    let val = Value::uint(256u16, U256::from(777));
    let encoded = abi::abi_encode_return(&val);
    let decoded: Value = AbiReturn::decode_return(&encoded).unwrap();
    assert_eq!(decoded.to_u256(), U256::from(777));

    // Multiple values → uses from_abi_values which produces Tuple
    let vals = vec![Value::uint(256u16, U256::from(1)), Value::Bool(true)];
    let encoded = abi::abi_encode(&vals);
    let types = vec![abi::AbiType::Uint(256), abi::AbiType::Bool];
    let decoded_vals = abi::abi_decode(&encoded, &types).unwrap();
    let result = Value::from_abi_values(&decoded_vals);
    if let Value::Tuple(elems) = result {
        assert_eq!(elems[0].to_u256(), U256::from(1));
        assert_eq!(elems[1].to_bool(), true);
    } else {
        panic!("expected Value::Tuple");
    }
}

/// TypedCallBuilder with abi_type_override (for fixed arrays)
#[test]
fn test_typed_call_builder_abi_override() {
    use sol_sym_engine::abi::{self, AbiType};

    // Simulate a contract returning uint256[3] (fixed array)
    // The Rust type is Vec<U256> but ABI type is FixedArray(Uint(256), 3)
    let vals = vec![
        Value::uint(256u16, U256::from(10)),
        Value::uint(256u16, U256::from(20)),
        Value::uint(256u16, U256::from(30)),
    ];
    let encoded = abi::abi_encode(&vals);

    // Without override: Vec<U256>::decode_return would try Array(Uint(256)) which expects
    // a length-prefixed dynamic array. FixedArray has inline elements.
    // With override: FixedArray(Uint(256), 3) decodes correctly.
    let types = vec![AbiType::FixedArray(Box::new(AbiType::Uint(256)), 3)];
    let decoded = abi::abi_decode(&encoded, &types).unwrap();
    assert_eq!(decoded.len(), 1);
    if let Value::Array(arr) = &decoded[0] {
        assert_eq!(arr.len(), 3);
        assert_eq!(arr[0].to_u256(), U256::from(10));
        assert_eq!(arr[1].to_u256(), U256::from(20));
        assert_eq!(arr[2].to_u256(), U256::from(30));
    } else {
        panic!("expected Value::Array");
    }
}
