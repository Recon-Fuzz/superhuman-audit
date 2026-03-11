//! Ctx<S>: self-contained action context for the `.add()` API.
//!
//! Each ctx-based action is a standalone function `fn(&mut Ctx<S>)` that handles
//! its entire lifecycle: arg clamping, dispatch, post-assertions.
//! This eliminates the before/after/allowed_reverts chain and enables
//! multi-file module composition.

use alloy_primitives::{Address, U256};
use rand::rngs::SmallRng;
use rand::Rng;
use sol_sym_engine::value::Value;

use crate::world::World;

// ─── RevertMatcher ──────────────────────────────────────────────

/// Matcher for expected revert selectors/error strings.
#[derive(Clone, Debug)]
pub enum RevertMatcher {
    /// Match by 4-byte selector only (e.g. custom errors).
    Selector([u8; 4]),
    /// Match `Error(string)` reverts.
    /// `None` = match any Error(string), `Some(msg)` = match only if decoded string equals msg.
    ErrorString(Option<String>),
}

impl From<[u8; 4]> for RevertMatcher {
    fn from(sel: [u8; 4]) -> Self {
        RevertMatcher::Selector(sel)
    }
}

impl From<&[u8; 4]> for RevertMatcher {
    fn from(sel: &[u8; 4]) -> Self {
        RevertMatcher::Selector(*sel)
    }
}

impl RevertMatcher {
    /// The `Error(string)` selector: `0x08c379a0`.
    pub const ERROR_STRING_SEL: [u8; 4] = [0x08, 0xc3, 0x79, 0xa0];

    /// Check if this matcher matches the given revert data.
    pub fn matches(&self, revert_data: &[u8]) -> bool {
        match self {
            RevertMatcher::Selector(sel) => {
                revert_data.len() >= 4 && revert_data[..4] == sel[..]
            }
            RevertMatcher::ErrorString(expected_msg) => {
                if revert_data.len() < 4 || revert_data[..4] != Self::ERROR_STRING_SEL {
                    return false;
                }
                match expected_msg {
                    None => true,
                    Some(msg) => {
                        // Decode Error(string): offset(32) + length(32) + data
                        if revert_data.len() < 68 {
                            return false;
                        }
                        let len_start = 36;
                        let mut len_bytes = [0u8; 32];
                        len_bytes.copy_from_slice(&revert_data[len_start..len_start + 32]);
                        let len = U256::from_be_bytes(len_bytes).to::<usize>();
                        let data_start = 68;
                        if revert_data.len() < data_start + len {
                            return false;
                        }
                        let decoded = String::from_utf8_lossy(&revert_data[data_start..data_start + len]);
                        decoded == msg.as_str()
                    }
                }
            }
        }
    }
}

// ─── CallResult ─────────────────────────────────────────────────

/// Result of a contract call made via `Ctx::send()`.
pub struct CallResult {
    pub success: bool,
    return_data: Vec<u8>,
    revert_data: Vec<u8>,
}

impl CallResult {
    /// Was the call successful?
    pub fn ok(&self) -> bool {
        self.success
    }

    /// Did the call revert?
    pub fn reverted(&self) -> bool {
        !self.success
    }

    /// Get the raw return data (empty if reverted).
    pub fn return_data(&self) -> &[u8] {
        &self.return_data
    }

    /// Get the raw revert data (empty if succeeded).
    pub fn revert_data(&self) -> &[u8] {
        &self.revert_data
    }

    /// Panic if the call reverted with an unexpected error.
    /// Pass allowed revert selectors/matchers — if the revert doesn't match any, panics.
    /// No-op if the call succeeded.
    pub fn allow(self, matchers: &[RevertMatcher]) -> Self {
        if self.success {
            return self;
        }

        // Always catch assert(false) = Panic(1) as a genuine bug
        const PANIC_SEL: [u8; 4] = [0x4e, 0x48, 0x7b, 0x71];
        if self.revert_data.len() >= 36 {
            let sel = [self.revert_data[0], self.revert_data[1], self.revert_data[2], self.revert_data[3]];
            if sel == PANIC_SEL && self.revert_data[35] == 0x01 {
                panic!(
                    "[recon] BUG: assert(false) — Panic(1) assertion failure"
                );
            }
        }

        if matchers.is_empty() {
            return self;
        }

        // Empty revert data (< 4 bytes) — simple revert() or out-of-gas, always allow
        if self.revert_data.len() < 4 {
            return self;
        }

        if !matchers.iter().any(|m| m.matches(&self.revert_data)) {
            let sel_str = format!(
                "{:02x}{:02x}{:02x}{:02x}",
                self.revert_data[0], self.revert_data[1],
                self.revert_data[2], self.revert_data[3]
            );
            panic!(
                "[recon] Unexpected revert: selector {} not in allowed list",
                sel_str,
            );
        }

        self
    }

    /// Get the first 4 bytes of revert data as a selector.
    pub fn revert_selector(&self) -> Option<[u8; 4]> {
        if self.revert_data.len() >= 4 {
            Some([self.revert_data[0], self.revert_data[1], self.revert_data[2], self.revert_data[3]])
        } else {
            None
        }
    }
}

// ─── SubCallResult ──────────────────────────────────────────────

/// Tracks a sub-call made via `Ctx::send()` for dictionary harvesting.
pub struct SubCallResult {
    pub success: bool,
    pub data: Vec<u8>,
}

// ─── Ctx<S> ─────────────────────────────────────────────────────

/// Self-contained action context. Each `.add()` function receives `&mut Ctx<S>`.
///
/// For sig-based actions (name contains `(`), `args` are pre-generated by the fuzzer.
/// For non-sig actions, `rng` is seeded from a fuzzed entropy value.
pub struct Ctx<'a, S> {
    pub world: &'a mut World,
    pub state: &'a mut S,
    rng: SmallRng,
    /// Sig-based action context (None for non-sig actions)
    sig_ctx: Option<SigCtx>,
    caller: Address,
    msg_value: U256,
    /// Accumulated sub-call results for dictionary harvesting
    pub(crate) call_results: Vec<SubCallResult>,
    /// For regression test codegen: args as actually dispatched
    pub(crate) dispatched_args: Option<Vec<Value>>,
    /// FuzzRng-style param logging for non-sig actions
    pub(crate) resolved_args: Vec<(String, String)>,
}

pub(crate) struct SigCtx {
    pub target: Address,
    pub selector: [u8; 4],
    pub args: Vec<Value>,
}

impl<'a, S> Ctx<'a, S> {
    // ── Arg access (sig-based only) ──

    /// Get a reference to arg at index. Panics if non-sig action.
    pub fn arg(&self, idx: usize) -> &Value {
        &self.sig_ctx.as_ref().expect("arg() only for sig-based actions").args[idx]
    }

    /// Get a mutable reference to arg at index. Panics if non-sig action.
    pub fn arg_mut(&mut self, idx: usize) -> &mut Value {
        &mut self.sig_ctx.as_mut().expect("arg_mut() only for sig-based actions").args[idx]
    }

    /// Set arg at index. Panics if non-sig action.
    pub fn set(&mut self, idx: usize, val: Value) {
        self.sig_ctx.as_mut().expect("set() only for sig-based actions").args[idx] = val;
    }

    /// Get a slice of all args. Panics if non-sig action.
    pub fn args(&self) -> &[Value] {
        &self.sig_ctx.as_ref().expect("args() only for sig-based actions").args
    }

    /// Get a mutable reference to all args. Panics if non-sig action.
    pub fn args_mut(&mut self) -> &mut Vec<Value> {
        &mut self.sig_ctx.as_mut().expect("args_mut() only for sig-based actions").args
    }

    /// Get mutable args and immutable state simultaneously (avoids split-borrow issues).
    pub fn args_and_state(&mut self) -> (&mut Vec<Value>, &mut S) {
        (
            &mut self.sig_ctx.as_mut().expect("args_and_state() only for sig-based actions").args,
            &mut *self.state,
        )
    }

    // ── Caller ──

    /// The caller address for this transition.
    pub fn caller(&self) -> Address {
        self.caller
    }

    /// The msg.value for this transition.
    pub fn msg_value(&self) -> U256 {
        self.msg_value
    }

    // ── Dispatch ──

    /// Dispatch the sig-based action to the target contract.
    /// Uses `self.caller` as the sender.
    pub fn send(&mut self) -> CallResult {
        self.send_from(self.caller)
    }

    /// Dispatch the sig-based action from a specific address.
    pub fn send_from(&mut self, from: Address) -> CallResult {
        let sig_ctx = self.sig_ctx.as_ref().expect("send() only for sig-based actions");
        let target = sig_ctx.target;
        let selector = sig_ctx.selector;
        let args = sig_ctx.args.clone();

        // Record dispatched args for regression test codegen
        self.dispatched_args = Some(args.clone());

        let result = self.world.call(from, target, selector, args, self.msg_value);

        let call_result = match result {
            Ok(data) => {
                self.call_results.push(SubCallResult {
                    success: true,
                    data: data.clone(),
                });
                CallResult {
                    success: true,
                    return_data: data,
                    revert_data: Vec::new(),
                }
            }
            Err(revert) => {
                let bytes = revert.to_bytes();
                self.call_results.push(SubCallResult {
                    success: false,
                    data: bytes.clone(),
                });
                CallResult {
                    success: false,
                    return_data: Vec::new(),
                    revert_data: bytes,
                }
            }
        };

        call_result
    }

    /// Alias for `send()`.
    pub fn call(&mut self) -> CallResult {
        self.send()
    }

    // ── RNG ──

    /// Access the random number generator.
    pub fn rng(&mut self) -> &mut SmallRng {
        &mut self.rng
    }

    /// Generate a random value in the given range.
    pub fn gen_range<T, R>(&mut self, range: R) -> T
    where
        T: rand::distributions::uniform::SampleUniform,
        R: rand::distributions::uniform::SampleRange<T>,
    {
        self.rng.gen_range(range)
    }

    /// Generate a random U256 in [lo, hi] inclusive.
    pub fn range_u256(&mut self, lo: U256, hi: U256) -> U256 {
        if hi <= lo {
            return lo;
        }
        let span = hi - lo + U256::from(1u64);
        let r: u64 = self.rng.gen();
        lo + (U256::from(r) % span)
    }

    // ── Time manipulation ──

    /// Advance block.timestamp by `secs` seconds.
    pub fn warp(&mut self, secs: u64) {
        let ts = self.world.timestamp();
        self.world.warp(ts + U256::from(secs));
    }

    /// Advance block.number by `blocks` blocks.
    pub fn roll(&mut self, blocks: u64) {
        let bn = self.world.block_number();
        self.world.roll(bn + U256::from(blocks));
    }

    // ── Actors ──

    /// Get the actor list from the world.
    pub fn actors(&self) -> &[Address] {
        &self.world.actors
    }

    // ── Logging ──

    /// Record a named parameter for trace display + regression test comments.
    pub fn log(&mut self, name: &str, value: impl std::fmt::Display) {
        self.resolved_args.push((name.to_string(), value.to_string()));
    }
}
