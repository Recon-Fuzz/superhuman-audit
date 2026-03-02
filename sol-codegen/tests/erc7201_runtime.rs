//! Runtime tests for transpiled SimpleERC7201 contract with ERC-7201 namespaced storage.
//!
//! Tests the full lifecycle: constructor, mint, transfer, burn, approve, allowance.
//! The generated code has been hand-patched to add storage write-back (the
//! `_set_erc20_storage()` calls) because the transpiler doesn't yet generate
//! these automatically. These tests serve as the target behavior spec for when
//! automatic storage ref tracking is implemented.

#[path = "simple_erc7201_generated.rs"]
mod generated;

use alloy_primitives::{Address, U256};
use generated::SimpleERC7201;
use sol_sym_engine::context::ExecCtx;
use sol_sym_engine::value::Value;

fn make_ctx() -> ExecCtx {
    let mut ctx = ExecCtx::checked();
    ctx.msg.sender = Address::from([0xAA; 20]);
    ctx
}

/// Compare Value variants without PartialEq (not derived on Value)
fn val_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::String(a), Value::String(b)) => a == b,
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::Address(a), Value::Address(b)) => a == b,
        _ => a.to_u256() == b.to_u256(),
    }
}

fn addr(byte: u8) -> Value {
    Value::Address(Address::from([byte; 20]))
}

fn deploy(name: &str, symbol: &str) -> (SimpleERC7201, ExecCtx) {
    let mut token = SimpleERC7201::new();
    let mut ctx = make_ctx();
    token
        .__constructor(
            &mut ctx,
            Value::String(name.into()),
            Value::String(symbol.into()),
        )
        .expect("constructor should succeed");
    (token, ctx)
}

// ─── Constructor & metadata ──────────────────────────────────────────────────

#[test]
fn test_constructor_sets_name_and_symbol() {
    let (mut token, mut ctx) = deploy("TestToken", "TT");

    let name = token.name(&mut ctx).unwrap();
    assert!(val_eq(&name, &Value::String("TestToken".into())), "name mismatch: {:?}", name);

    let sym = token.symbol(&mut ctx).unwrap();
    assert!(val_eq(&sym, &Value::String("TT".into())), "symbol mismatch: {:?}", sym);
}

#[test]
fn test_decimals() {
    let (mut token, mut ctx) = deploy("T", "T");
    let d = token.decimals(&mut ctx).unwrap();
    assert_eq!(d.to_u256(), U256::from(18));
}

// ─── Mint ────────────────────────────────────────────────────────────────────

#[test]
fn test_mint_increases_balance_and_supply() {
    let (mut token, mut ctx) = deploy("T", "T");
    let alice = addr(0xAA);

    token
        .mint(&mut ctx, alice.clone(), Value::uint(256, U256::from(1000)))
        .unwrap();

    let bal = token.balance_of(&mut ctx, alice).unwrap();
    assert_eq!(bal.to_u256(), U256::from(1000), "balance after mint");

    let supply = token.total_supply(&mut ctx).unwrap();
    assert_eq!(supply.to_u256(), U256::from(1000), "total supply after mint");
}

#[test]
fn test_mint_to_zero_reverts() {
    let (mut token, mut ctx) = deploy("T", "T");
    let result = token.mint(
        &mut ctx,
        Value::Address(Address::ZERO),
        Value::uint(256, U256::from(100)),
    );
    assert!(result.is_err(), "mint to zero address should revert");
}

#[test]
fn test_mint_multiple_accounts() {
    let (mut token, mut ctx) = deploy("T", "T");

    token
        .mint(&mut ctx, addr(0xAA), Value::uint(256, U256::from(500)))
        .unwrap();
    token
        .mint(&mut ctx, addr(0xBB), Value::uint(256, U256::from(300)))
        .unwrap();

    assert_eq!(
        token.balance_of(&mut ctx, addr(0xAA)).unwrap().to_u256(),
        U256::from(500)
    );
    assert_eq!(
        token.balance_of(&mut ctx, addr(0xBB)).unwrap().to_u256(),
        U256::from(300)
    );
    assert_eq!(
        token.total_supply(&mut ctx).unwrap().to_u256(),
        U256::from(800)
    );
}

// ─── Transfer ────────────────────────────────────────────────────────────────

#[test]
fn test_transfer() {
    let (mut token, mut ctx) = deploy("T", "T");
    let alice = addr(0xAA);
    let bob = addr(0xBB);

    // Mint 1000 to alice (who is msg.sender)
    token
        .mint(&mut ctx, alice.clone(), Value::uint(256, U256::from(1000)))
        .unwrap();

    // Transfer 300 from alice to bob
    let result = token
        .transfer(&mut ctx, bob.clone(), Value::uint(256, U256::from(300)))
        .unwrap();
    assert!(val_eq(&result, &Value::Bool(true)));

    assert_eq!(
        token.balance_of(&mut ctx, alice).unwrap().to_u256(),
        U256::from(700)
    );
    assert_eq!(
        token.balance_of(&mut ctx, bob).unwrap().to_u256(),
        U256::from(300)
    );
    // Total supply unchanged
    assert_eq!(
        token.total_supply(&mut ctx).unwrap().to_u256(),
        U256::from(1000)
    );
}

#[test]
fn test_transfer_insufficient_balance_reverts() {
    let (mut token, mut ctx) = deploy("T", "T");

    token
        .mint(&mut ctx, addr(0xAA), Value::uint(256, U256::from(100)))
        .unwrap();

    let result = token.transfer(&mut ctx, addr(0xBB), Value::uint(256, U256::from(200)));
    assert!(result.is_err(), "should revert on insufficient balance");
}

#[test]
fn test_transfer_to_zero_reverts() {
    let (mut token, mut ctx) = deploy("T", "T");
    token
        .mint(&mut ctx, addr(0xAA), Value::uint(256, U256::from(100)))
        .unwrap();

    let result = token.transfer(
        &mut ctx,
        Value::Address(Address::ZERO),
        Value::uint(256, U256::from(50)),
    );
    assert!(result.is_err(), "transfer to zero should revert");
}

#[test]
fn test_transfer_zero_amount() {
    let (mut token, mut ctx) = deploy("T", "T");
    token
        .mint(&mut ctx, addr(0xAA), Value::uint(256, U256::from(100)))
        .unwrap();

    let result = token.transfer(&mut ctx, addr(0xBB), Value::uint(256, U256::ZERO));
    assert!(result.is_ok(), "transferring 0 should succeed");
}

// ─── Burn ────────────────────────────────────────────────────────────────────

#[test]
fn test_burn() {
    let (mut token, mut ctx) = deploy("T", "T");
    let alice = addr(0xAA);

    token
        .mint(&mut ctx, alice.clone(), Value::uint(256, U256::from(1000)))
        .unwrap();
    token
        .burn(&mut ctx, alice.clone(), Value::uint(256, U256::from(400)))
        .unwrap();

    assert_eq!(
        token.balance_of(&mut ctx, alice).unwrap().to_u256(),
        U256::from(600)
    );
    assert_eq!(
        token.total_supply(&mut ctx).unwrap().to_u256(),
        U256::from(600)
    );
}

#[test]
fn test_burn_exceeds_balance_reverts() {
    let (mut token, mut ctx) = deploy("T", "T");
    token
        .mint(&mut ctx, addr(0xAA), Value::uint(256, U256::from(100)))
        .unwrap();

    let result = token.burn(&mut ctx, addr(0xAA), Value::uint(256, U256::from(200)));
    assert!(result.is_err(), "burn exceeding balance should revert");
}

#[test]
fn test_burn_from_zero_reverts() {
    let (mut token, mut ctx) = deploy("T", "T");
    let result = token.burn(
        &mut ctx,
        Value::Address(Address::ZERO),
        Value::uint(256, U256::from(1)),
    );
    assert!(result.is_err(), "burn from zero should revert");
}

// ─── Approve & Allowance ────────────────────────────────────────────────────

#[test]
fn test_approve_and_allowance() {
    let (mut token, mut ctx) = deploy("T", "T");

    let owner = addr(0xAA);
    let spender = addr(0xBB);

    let result = token
        .approve(&mut ctx, spender.clone(), Value::uint(256, U256::from(500)))
        .unwrap();
    assert!(val_eq(&result, &Value::Bool(true)));

    let allowance = token.allowance(&mut ctx, owner, spender).unwrap();
    assert_eq!(allowance.to_u256(), U256::from(500));
}

// ─── Non-payable guard ───────────────────────────────────────────────────────

#[test]
fn test_nonpayable_rejects_ether() {
    let (mut token, mut ctx) = deploy("T", "T");
    ctx.msg.value = U256::from(1);

    let result = token.decimals(&mut ctx);
    assert!(result.is_err(), "should reject ether");
}

// ─── Dispatch (ABI selector routing) ─────────────────────────────────────────

#[test]
fn test_dispatch_decimals() {
    let (mut token, mut ctx) = deploy("T", "T");
    // decimals() selector: 0x313ce567
    let calldata = hex::decode("313ce567").unwrap();
    let encoded = token.dispatch(&mut ctx, &calldata).unwrap();
    assert!(encoded.len() >= 32);
    assert_eq!(U256::from_be_slice(&encoded[..32]), U256::from(18));
}

#[test]
fn test_dispatch_empty_calldata() {
    let (mut token, mut ctx) = deploy("T", "T");
    let result = token.dispatch(&mut ctx, &[]);
    assert!(result.is_ok());
    assert!(result.unwrap().is_empty());
}

#[test]
fn test_dispatch_unknown_selector() {
    let (mut token, mut ctx) = deploy("T", "T");
    let calldata = hex::decode("deadbeef").unwrap();
    assert!(token.dispatch(&mut ctx, &calldata).is_err());
}

#[test]
fn test_dispatch_mint_then_balance_of() {
    let (mut token, mut ctx) = deploy("T", "T");

    // mint(address,uint256) selector: 0x40c10f19
    let mut calldata = hex::decode("40c10f19").unwrap();
    // to = 0xAA..AA
    calldata.extend_from_slice(&[0u8; 12]);
    calldata.extend_from_slice(&[0xAA; 20]);
    // amount = 5000
    let mut amt = [0u8; 32];
    amt[31] = 0x88;
    amt[30] = 0x13; // 5000 = 0x1388
    calldata.extend_from_slice(&amt);

    token.dispatch(&mut ctx, &calldata).unwrap();

    // balanceOf(address) selector: 0x70a08231
    let mut calldata2 = hex::decode("70a08231").unwrap();
    calldata2.extend_from_slice(&[0u8; 12]);
    calldata2.extend_from_slice(&[0xAA; 20]);

    let encoded = token.dispatch(&mut ctx, &calldata2).unwrap();
    assert_eq!(U256::from_be_slice(&encoded[..32]), U256::from(5000));
}

// ─── Full lifecycle via dispatch ─────────────────────────────────────────────

#[test]
fn test_full_lifecycle_via_direct_calls() {
    let (mut token, mut ctx) = deploy("CapUSD", "CUSD");

    let alice = addr(0xAA);
    let bob = addr(0xBB);

    // Verify metadata
    assert!(val_eq(&token.name(&mut ctx).unwrap(), &Value::String("CapUSD".into())));
    assert!(val_eq(&token.symbol(&mut ctx).unwrap(), &Value::String("CUSD".into())));

    // Mint 10000 to alice
    token
        .mint(&mut ctx, alice.clone(), Value::uint(256, U256::from(10000)))
        .unwrap();

    // Transfer 3000 to bob
    token
        .transfer(&mut ctx, bob.clone(), Value::uint(256, U256::from(3000)))
        .unwrap();

    // Burn 1000 from alice
    token
        .burn(&mut ctx, alice.clone(), Value::uint(256, U256::from(1000)))
        .unwrap();

    // Final state
    assert_eq!(
        token.balance_of(&mut ctx, alice).unwrap().to_u256(),
        U256::from(6000),
        "alice: 10000 - 3000 - 1000 = 6000"
    );
    assert_eq!(
        token.balance_of(&mut ctx, bob).unwrap().to_u256(),
        U256::from(3000),
        "bob: 3000"
    );
    assert_eq!(
        token.total_supply(&mut ctx).unwrap().to_u256(),
        U256::from(9000),
        "supply: 10000 - 1000 = 9000"
    );
}
