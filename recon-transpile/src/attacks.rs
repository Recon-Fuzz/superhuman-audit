//! Attack templates: composable exploit primitives.
//!
//! Each template generates structured `Phase`s for the fuzzer.
//! Users compose them to create multi-step attack campaigns.

use alloy_primitives::{Address, U256};

use crate::suite::Phase;

/// Flash loan attack template.
///
/// Wraps a sub-sequence in borrow → callback → repay.
/// The fuzzer fills the callback body with fuzzed actions.
pub struct FlashLoanTemplate {
    /// Address of the flash loan provider contract.
    pub provider: Address,
    /// Token to borrow.
    pub token: Address,
    /// Range of amounts to borrow.
    pub amount_range: (U256, U256),
    /// Name of the borrow action.
    pub borrow_action: String,
    /// Name of the repay action.
    pub repay_action: String,
}

impl FlashLoanTemplate {
    /// Generate phases for a flash loan attack.
    ///
    /// Phase 1 (setup): deposit/approve actions
    /// Phase 2 (borrow): flash loan borrow
    /// Phase 3 (callback): fuzzed actions during callback
    /// Phase 4 (repay): flash loan repay
    pub fn into_phases(
        self,
        setup_actions: Vec<String>,
        callback_actions: Vec<String>,
    ) -> Vec<Phase> {
        vec![
            Phase {
                name: "setup".into(),
                action_names: setup_actions,
                min_steps: 1,
                max_steps: 5,
            },
            Phase {
                name: "borrow".into(),
                action_names: vec![self.borrow_action],
                min_steps: 1,
                max_steps: 1,
            },
            Phase {
                name: "callback".into(),
                action_names: callback_actions,
                min_steps: 1,
                max_steps: 20,
            },
            Phase {
                name: "repay".into(),
                action_names: vec![self.repay_action],
                min_steps: 1,
                max_steps: 1,
            },
        ]
    }
}

/// Sandwich attack template.
///
/// Inserts frontrun/backrun around a victim action.
pub struct SandwichTemplate {
    /// Pool or DEX address.
    pub pool: Address,
    /// Name of the victim's action.
    pub victim_action: String,
    /// Name of the frontrun action (e.g., large buy).
    pub frontrun_action: String,
    /// Name of the backrun action (e.g., sell).
    pub backrun_action: String,
}

impl SandwichTemplate {
    /// Generate phases for a sandwich attack.
    pub fn into_phases(self, setup_actions: Vec<String>) -> Vec<Phase> {
        vec![
            Phase {
                name: "setup".into(),
                action_names: setup_actions,
                min_steps: 1,
                max_steps: 5,
            },
            Phase {
                name: "frontrun".into(),
                action_names: vec![self.frontrun_action],
                min_steps: 1,
                max_steps: 1,
            },
            Phase {
                name: "victim".into(),
                action_names: vec![self.victim_action],
                min_steps: 1,
                max_steps: 1,
            },
            Phase {
                name: "backrun".into(),
                action_names: vec![self.backrun_action],
                min_steps: 1,
                max_steps: 1,
            },
        ]
    }
}

/// Reentrancy attack template.
///
/// Configures the harness callback to re-enter N times.
pub struct ReentrancyTemplate {
    /// Target contract address.
    pub target: Address,
    /// Entry function name.
    pub entry_fn: String,
    /// Callback function signature (the one that gets called during reentrancy).
    pub callback_sig: String,
    /// Maximum reentrancy depth.
    pub max_depth: usize,
}

impl ReentrancyTemplate {
    /// Generate phases for a reentrancy attack.
    ///
    /// Phase 1 (setup): deposit, configure callback
    /// Phase 2 (trigger): call the entry function (which triggers reentrancy)
    /// Phase 3 (extract): withdraw profits
    pub fn into_phases(
        self,
        setup_actions: Vec<String>,
        extract_actions: Vec<String>,
    ) -> Vec<Phase> {
        vec![
            Phase {
                name: "setup".into(),
                action_names: setup_actions,
                min_steps: 1,
                max_steps: 10,
            },
            Phase {
                name: "trigger".into(),
                action_names: vec![self.entry_fn],
                min_steps: 1,
                max_steps: 3,
            },
            Phase {
                name: "extract".into(),
                action_names: extract_actions,
                min_steps: 0,
                max_steps: 5,
            },
        ]
    }
}

/// Price manipulation attack template.
///
/// Manipulate an oracle/pool price before exploiting a dependent protocol.
pub struct PriceManipTemplate {
    /// Name of the action that moves the price.
    pub manipulate_action: String,
    /// Name of the action that exploits the stale/manipulated price.
    pub exploit_action: String,
}

impl PriceManipTemplate {
    pub fn into_phases(
        self,
        setup_actions: Vec<String>,
        extract_actions: Vec<String>,
    ) -> Vec<Phase> {
        vec![
            Phase {
                name: "setup".into(),
                action_names: setup_actions,
                min_steps: 1,
                max_steps: 5,
            },
            Phase {
                name: "manipulate".into(),
                action_names: vec![self.manipulate_action],
                min_steps: 1,
                max_steps: 3,
            },
            Phase {
                name: "exploit".into(),
                action_names: vec![self.exploit_action],
                min_steps: 1,
                max_steps: 3,
            },
            Phase {
                name: "extract".into(),
                action_names: extract_actions,
                min_steps: 0,
                max_steps: 5,
            },
        ]
    }
}
