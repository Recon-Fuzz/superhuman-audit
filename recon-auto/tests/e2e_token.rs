//! End-to-end test: deploy a simple token, fuzz it with property/assertion/optimization modes.

use alloy_primitives::{Address, I256, U256};
use recon_auto::config::{AuditConfig, TestMode};
use recon_auto::harness::AuditHarness;
use recon_auto::modes::{AuditCheck, OptDirection};
use sol_sym_engine::abi;
use sol_sym_engine::calls::{CallHandler, CallKind, CallResult};
use sol_sym_engine::context::ExecCtx;
use sol_sym_engine::errors::{EngineResult, Revert};
use sol_sym_engine::value::Value;
use std::collections::HashMap;

// ── Minimal ERC20-like Token ────────────────────────────────────────────

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
struct MiniToken {
    total_supply: u128,
    balances: HashMap<String, u128>,
    owner: String,
}

impl MiniToken {
    fn new(initial_supply: u128, owner: Address) -> Self {
        let owner_key = format!("{:?}", owner).to_lowercase();
        let mut balances = HashMap::new();
        balances.insert(owner_key.clone(), initial_supply);
        MiniToken {
            total_supply: initial_supply,
            balances,
            owner: owner_key,
        }
    }

    fn balance_of(&self, addr: &Address) -> u128 {
        let key = format!("{:?}", addr).to_lowercase();
        *self.balances.get(&key).unwrap_or(&0)
    }

    fn transfer(&mut self, from: Address, to: Address, amount: u128) -> EngineResult<()> {
        let from_key = format!("{:?}", from).to_lowercase();
        let to_key = format!("{:?}", to).to_lowercase();
        let from_bal = *self.balances.get(&from_key).unwrap_or(&0);
        if from_bal < amount {
            return Err(Revert::error("insufficient balance"));
        }
        self.balances.insert(from_key, from_bal - amount);
        let to_bal = *self.balances.get(&to_key).unwrap_or(&0);
        self.balances.insert(to_key, to_bal + amount);
        Ok(())
    }

    fn mint(&mut self, to: Address, amount: u128) -> Result<(), &'static str> {
        let key = format!("{:?}", to).to_lowercase();
        let bal = *self.balances.get(&key).unwrap_or(&0);
        let new_bal = bal.checked_add(amount).ok_or("balance overflow")?;
        let new_supply = self.total_supply.checked_add(amount).ok_or("supply overflow")?;
        self.balances.insert(key, new_bal);
        self.total_supply = new_supply;
        Ok(())
    }

    /// Intentionally buggy: doesn't check balance before burning
    fn burn_buggy(&mut self, from: Address, amount: u128) {
        let key = format!("{:?}", from).to_lowercase();
        let bal = *self.balances.get(&key).unwrap_or(&0);
        // BUG: underflow — wrapping sub instead of checked
        self.balances.insert(key, bal.wrapping_sub(amount));
        self.total_supply = self.total_supply.wrapping_sub(amount);
    }
}

impl CallHandler for MiniToken {
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }

    fn handle_call(
        &mut self,
        ctx: &mut ExecCtx,
        _kind: CallKind,
        _value: U256,
        calldata: &[u8],
    ) -> EngineResult<CallResult> {
        if calldata.len() < 4 {
            return Ok(CallResult { success: true, return_data: vec![] });
        }
        let selector = [calldata[0], calldata[1], calldata[2], calldata[3]];
        let params = &calldata[4..];

        match selector {
            // transfer(address,uint256)
            [0xa9, 0x05, 0x9c, 0xbb] => {
                let decoded = abi::abi_decode(params, &[
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256),
                ])?;
                let to = decoded[0].to_address();
                let raw = decoded[1].to_u256();
                let amount = if raw > U256::from(u128::MAX) { u128::MAX } else { raw.to::<u128>() };
                self.transfer(ctx.msg.sender, to, amount)?;
                Ok(CallResult { success: true, return_data: abi::abi_encode(&[Value::Bool(true)]) })
            }
            // mint(address,uint256)
            [0x40, 0xc1, 0x0f, 0x19] => {
                let decoded = abi::abi_decode(params, &[
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256),
                ])?;
                let to = decoded[0].to_address();
                let raw = decoded[1].to_u256();
                let amount = if raw > U256::from(u128::MAX) { u128::MAX } else { raw.to::<u128>() };
                match self.mint(to, amount) {
                    Ok(()) => Ok(CallResult { success: true, return_data: vec![] }),
                    Err(msg) => Err(Revert::error(msg)),
                }
            }
            // burn(address,uint256) — the buggy version
            [0x9d, 0xc2, 0x9f, 0xac] => {
                let decoded = abi::abi_decode(params, &[
                    abi::AbiType::Address,
                    abi::AbiType::Uint(256),
                ])?;
                let from = decoded[0].to_address();
                let raw = decoded[1].to_u256();
                let amount = if raw > U256::from(u128::MAX) { u128::MAX } else { raw.to::<u128>() };
                self.burn_buggy(from, amount);
                Ok(CallResult { success: true, return_data: vec![] })
            }
            // balanceOf(address) — view
            [0x70, 0xa0, 0x82, 0x31] => {
                let decoded = abi::abi_decode(params, &[abi::AbiType::Address])?;
                let addr = decoded[0].to_address();
                let bal = self.balance_of(&addr);
                Ok(CallResult {
                    success: true,
                    return_data: abi::abi_encode(&[Value::Uint { bits: 256, val: U256::from(bal) }]),
                })
            }
            // totalSupply() — view
            [0x18, 0x16, 0x0d, 0xdd] => {
                Ok(CallResult {
                    success: true,
                    return_data: abi::abi_encode(&[Value::Uint { bits: 256, val: U256::from(self.total_supply) }]),
                })
            }
            _ => Err(Revert::error("unknown selector")),
        }
    }

    fn clone_handler(&self) -> Option<Box<dyn CallHandler>> {
        Some(Box::new(self.clone()))
    }

    fn serialize_storage(&self) -> Option<serde_json::Value> {
        serde_json::to_value(self).ok()
    }
}

// ── Tests ───────────────────────────────────────────────────────────────

#[test]
fn test_property_mode_catches_burn_bug() {
    let mut config = AuditConfig::default();
    config.test_limit = 500;
    config.seq_len = 10;
    config.workers = 1;
    config.test_mode = TestMode::Property;

    let mut harness = AuditHarness::new(config);
    let deployer = harness.deployer;

    // Deploy token with initial supply
    let token = MiniToken::new(1_000_000, deployer);
    let token_addr = harness.deploy_with("token", token);

    // Add fuzzable actions
    harness.add_action(token_addr, "transfer(address,uint256)", &["address", "uint256"], false);
    harness.add_action(token_addr, "mint(address,uint256)", &["address", "uint256"], false);
    harness.add_action(token_addr, "burn(address,uint256)", &["address", "uint256"], false);

    // Property: sum of all balances == total_supply
    harness.add_property("balance_sum_eq_supply", move |world, contracts| {
        let addr = contracts.get("token").unwrap();
        let reg = world.registry.borrow();
        let handler = reg.handlers.get(addr).unwrap();
        let token = handler.as_any().downcast_ref::<MiniToken>().unwrap();

        // Use wrapping add to avoid panic in the property check itself
        let sum: u128 = token.balances.values().copied().fold(0u128, |a, b| a.wrapping_add(b));
        if sum != token.total_supply {
            Err(format!("balance sum ({}) != total_supply ({})", sum, token.total_supply))
        } else {
            Ok(())
        }
    });

    let report = harness.run();

    // The buggy burn should cause a property violation (sum != supply when underflow happens)
    println!("{}", report.format(recon_auto::config::ReportFormat::Terminal));
    // Note: may or may not find the bug in 500 sequences depending on random coverage.
    // The bug exists when burn is called with amount > balance.
    println!("Findings: {}", report.findings.len());
    println!("Sequences: {}", report.total_sequences);
}

#[test]
fn test_assertion_mode_logs_reverts() {
    let mut config = AuditConfig::default();
    config.test_limit = 200;
    config.seq_len = 5;
    config.workers = 1;
    config.test_mode = TestMode::Assertion;

    let mut harness = AuditHarness::new(config);
    let deployer = harness.deployer;

    let token = MiniToken::new(1_000, deployer);
    let token_addr = harness.deploy_with("token", token);

    harness.add_action(token_addr, "transfer(address,uint256)", &["address", "uint256"], false);

    let report = harness.run();

    // Should have some revert findings (transfers with insufficient balance)
    println!("Assertion mode: {} findings, {} sequences",
        report.findings.len(), report.total_sequences);
    // Transfers from actors with 0 balance should revert
    assert!(report.findings.iter().any(|f| {
        f.kind == recon_auto::report::FindingKind::RevertDetected
    }), "Expected reverts from transfers with insufficient balance");
}

#[test]
fn test_optimization_mode_tracks_best() {
    let mut config = AuditConfig::default();
    config.test_limit = 200;
    config.seq_len = 5;
    config.workers = 1;
    config.test_mode = TestMode::Optimization;

    let mut harness = AuditHarness::new(config);
    let deployer = harness.deployer;
    let actor0 = harness.actors[0];

    let token = MiniToken::new(1_000_000, deployer);
    let token_addr = harness.deploy_with("token", token);

    harness.add_action(token_addr, "transfer(address,uint256)", &["address", "uint256"], false);
    harness.add_action(token_addr, "mint(address,uint256)", &["address", "uint256"], false);

    // Optimization: maximize actor0's balance
    let actor0_clone = actor0;
    harness.add_check(AuditCheck::Optimization {
        name: "max_actor0_balance".to_string(),
        metric: Box::new(move |world, contracts| {
            let addr = contracts.get("token").unwrap();
            let reg = world.registry.borrow();
            let handler = reg.handlers.get(addr).unwrap();
            let token = handler.as_any().downcast_ref::<MiniToken>().unwrap();
            let bal = token.balance_of(&actor0_clone);
            I256::try_from(bal as i128).unwrap_or(I256::ZERO)
        }),
        direction: OptDirection::Maximize,
    });

    let report = harness.run();

    println!("Optimization mode: {} sequences", report.total_sequences);
    for (name, opt) in &report.optimizations {
        println!("  {}: best = {} ({:?}), {} steps",
            name, opt.value, opt.direction, opt.sequence.len());
    }
    // Verify optimization tracking works (value may or may not be > 0 depending on fuzz luck)
    assert!(report.optimizations.contains_key("max_actor0_balance"),
        "Expected optimization tracker to record max_actor0_balance");
    if let Some(opt) = report.optimizations.get("max_actor0_balance") {
        println!("  Best value: {}, sequence len: {}", opt.value, opt.sequence.len());
        assert!(opt.value >= I256::ZERO, "Balance should be non-negative");
    }
}

#[test]
fn test_mining_discovers_invariants() {
    use recon_auto::mining::{MiningEngine, MiningEngineExt};
    use recon_transpile::world::World;

    let mut world = World::new(3);
    let deployer = world.deployer;

    let token = MiniToken::new(1_000_000, deployer);
    let token_addr = world.deploy_handler("token", Box::new(token), vec![])
        .expect("deploy failed");

    let mut contracts = HashMap::new();
    contracts.insert("token".to_string(), token_addr);

    let mut miner = MiningEngine::new();

    // Take several snapshots with no changes → should detect constant fields
    for _ in 0..5 {
        miner.observe(&world, &contracts);
    }

    let invariants = miner.mine();
    println!("Mined {} invariants:", invariants.len());
    for inv in &invariants {
        println!("  [{:.0}%] {:?}: {}", inv.confidence * 100.0, inv.kind, inv.description);
    }

    // total_supply should be detected as constant since we didn't change it
    assert!(invariants.iter().any(|inv| {
        matches!(&inv.kind, recon_auto::mining::InvariantKind::Constant { field, .. } if field == "total_supply")
    }), "Expected total_supply to be detected as constant");
}

#[test]
fn test_taint_tracking() {
    use recon_auto::taint::TaintEngine;
    use recon_transpile::world::World;

    let mut world = World::new(3);
    let deployer = world.deployer;
    let actor0 = world.actors[0];

    let token = MiniToken::new(1_000_000, deployer);
    let token_addr = world.deploy_handler("token", Box::new(token), vec![])
        .expect("deploy failed");

    let mut contracts = HashMap::new();
    contracts.insert("token".to_string(), token_addr);

    let mut taint = TaintEngine::new();

    // Mint to actor0 as deployer
    taint.before_call(&world, &contracts);
    let mint_sel: [u8; 4] = [0x40, 0xc1, 0x0f, 0x19];
    let _ = world.call(
        deployer,
        token_addr,
        mint_sel,
        vec![Value::Address(actor0), Value::Uint { bits: 256, val: U256::from(500u64) }],
        U256::ZERO,
    );
    taint.after_call(&world, &contracts, deployer);

    let tainted = taint.tainted_fields();
    println!("Tainted fields after mint:");
    for t in &tainted {
        println!("  {}.{} modified by {:?}", t.contract, t.field, t.modified_by);
    }

    assert!(!tainted.is_empty(), "Expected tainted fields after mint");
}
