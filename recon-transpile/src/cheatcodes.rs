use alloy_primitives::{Address, U256};
use sol_sym_engine::context::PrankInfo;

use crate::snapshot::SnapshotId;
use crate::world::{ExpectEmit, ExpectRevert, World};

/// Foundry-compatible cheatcodes implemented as methods on World.
impl World {
    // ---- Pranks ----

    /// Override msg.sender for the next call only.
    pub fn prank(&mut self, sender: Address) {
        self.ctx.vm_state.prank = Some(PrankInfo {
            sender,
            persistent: false,
        });
    }

    /// Override msg.sender persistently until stop_prank().
    pub fn start_prank(&mut self, sender: Address) {
        self.ctx.vm_state.prank = Some(PrankInfo {
            sender,
            persistent: true,
        });
    }

    /// Clear persistent prank.
    pub fn stop_prank(&mut self) {
        self.ctx.vm_state.prank = None;
    }

    // ---- State Manipulation ----

    /// Set ETH balance of an address.
    pub fn deal(&mut self, addr: Address, amount: U256) {
        self.ctx.set_balance(addr, amount);
    }



    /// Set block.timestamp.
    pub fn warp(&mut self, timestamp: U256) {
        self.ctx.block.timestamp = timestamp;
    }

    /// Set block.number.
    pub fn roll(&mut self, number: U256) {
        self.ctx.block.number = number;
    }

    /// Set block.basefee.
    pub fn fee(&mut self, base_fee: U256) {
        self.ctx.block.basefee = base_fee;
    }

    // ---- Storage ----

    /// Write a storage slot for an address.
    pub fn store(&mut self, addr: Address, slot: U256, value: U256) {
        std::rc::Rc::make_mut(&mut self.ctx.storage)
            .entry(addr)
            .or_default()
            .slots
            .insert(slot, value);
    }

    /// Read a storage slot for an address.
    pub fn load(&self, addr: Address, slot: U256) -> U256 {
        self.ctx
            .storage
            .get(&addr)
            .and_then(|s| s.slots.get(&slot))
            .copied()
            .unwrap_or(U256::ZERO)
    }

    // ---- Expectations ----

    /// Expect the next call to revert.
    pub fn expect_revert(&mut self) {
        self.expect_revert = Some(ExpectRevert { selector: None });
    }

    /// Expect the next call to revert with a specific selector.
    pub fn expect_revert_with(&mut self, selector: [u8; 4]) {
        self.expect_revert = Some(ExpectRevert {
            selector: Some(selector),
        });
    }

    /// Expect an event emission. The next emit must match the specified fields.
    pub fn expect_emit(
        &mut self,
        check_topic1: bool,
        check_topic2: bool,
        check_topic3: bool,
        check_data: bool,
    ) {
        self.expect_emit.push(ExpectEmit {
            check_topic1,
            check_topic2,
            check_topic3,
            check_data,
            expected: None,
        });
    }

    // ---- Labels ----

    /// Label an address for debugging output.
    pub fn label(&mut self, addr: Address, name: impl Into<String>) {
        self.labels.insert(addr, name.into());
    }

    /// Get label for an address.
    pub fn get_label(&self, addr: &Address) -> Option<&str> {
        self.labels.get(addr).map(|s| s.as_str())
    }

    // ---- Snapshots (Foundry vm.snapshot / vm.revertTo) ----

    /// vm.snapshot() — save state, return ID.
    pub fn vm_snapshot(&mut self) -> SnapshotId {
        self.snapshot()
    }

    /// vm.revertTo(id) — restore state.
    pub fn vm_revert_to(&mut self, id: SnapshotId) {
        self.revert_to(id);
    }

    // ---- Chain ----

    /// Set chain ID.
    pub fn chain_id(&mut self, id: U256) {
        self.ctx.block.chainid = id;
    }

    /// Set tx.gasprice.
    pub fn tx_gas_price(&mut self, price: U256) {
        self.ctx.tx.gasprice = price;
    }

    /// Set block.coinbase.
    pub fn coinbase(&mut self, addr: Address) {
        self.ctx.block.coinbase = addr;
    }

    /// Set block.prevrandao (difficulty in pre-merge).
    pub fn prevrandao(&mut self, val: U256) {
        self.ctx.block.prevrandao = val;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prank_single() {
        let mut world = World::new(2);
        let actor = world.actors[0];
        world.prank(actor);
        assert!(world.ctx.vm_state.prank.is_some());
        assert_eq!(world.ctx.vm_state.prank.as_ref().unwrap().sender, actor);
        assert!(!world.ctx.vm_state.prank.as_ref().unwrap().persistent);
    }

    #[test]
    fn test_start_stop_prank() {
        let mut world = World::new(2);
        let actor = world.actors[0];
        world.start_prank(actor);
        assert!(world.ctx.vm_state.prank.is_some());
        assert!(world.ctx.vm_state.prank.as_ref().unwrap().persistent);
        world.stop_prank();
        assert!(world.ctx.vm_state.prank.is_none());
    }

    #[test]
    fn test_deal() {
        let mut world = World::new(1);
        let target = Address::from([0x42; 20]);
        world.deal(target, U256::from(999));
        assert_eq!(world.balance_of(target), U256::from(999));
    }

    #[test]
    fn test_warp_and_roll() {
        let mut world = World::new(1);
        world.warp(U256::from(2_000_000_000u64));
        assert_eq!(world.timestamp(), U256::from(2_000_000_000u64));
        world.roll(U256::from(20_000_000u64));
        assert_eq!(world.block_number(), U256::from(20_000_000u64));
    }

    #[test]
    fn test_store_and_load() {
        let mut world = World::new(1);
        let addr = Address::from([0x55; 20]);
        let slot = U256::from(0);
        let value = U256::from(42);
        world.store(addr, slot, value);
        assert_eq!(world.load(addr, slot), value);
    }

    #[test]
    fn test_label() {
        let mut world = World::new(1);
        let addr = Address::from([0x77; 20]);
        world.label(addr, "MyContract");
        assert_eq!(world.get_label(&addr), Some("MyContract"));
    }

    #[test]
    fn test_chain_settings() {
        let mut world = World::new(1);
        world.chain_id(U256::from(137));
        assert_eq!(world.ctx.block.chainid, U256::from(137));
        world.fee(U256::from(50_000_000_000u64));
        assert_eq!(world.ctx.block.basefee, U256::from(50_000_000_000u64));
    }
}
