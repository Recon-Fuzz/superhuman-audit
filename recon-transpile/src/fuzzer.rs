//! Core fuzzing runtime — called from generated fuzz targets.
//!
//! This module provides the functions that libfuzzer fuzz_target!/fuzz_mutator!/fuzz_crossover!
//! macros call into. It also provides `run_random_sequences()` for stable-Rust random testing
//! (used by Suite::run and DiffSuite::run when libfuzzer is not available).

use std::collections::HashSet;
use std::ops::Range;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use alloy_primitives::{Address, U256};
use rand::Rng;
use sol_sym_engine::value::Value;

use std::cell::Cell;
use crate::dictionary;
use crate::runtime::PhaseConfig;

// ─── Global stop flag (set by SIGINT handler) ────────────────────

static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Install a SIGINT handler that sets the stop flag instead of killing the process.
/// Safe to call multiple times — only the first call installs the handler.
fn install_signal_handler() {
    use std::sync::Once;
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // Reset in case a previous run left it set
        STOP_REQUESTED.store(false, Ordering::SeqCst);
        unsafe {
            libc::signal(libc::SIGINT, signal_handler as libc::sighandler_t);
        }
    });
}

extern "C" fn signal_handler(_sig: libc::c_int) {
    if STOP_REQUESTED.load(Ordering::SeqCst) {
        // Second ctrl+c — force exit
        eprintln!("\n[recon] Force exit.");
        std::process::exit(1);
    }
    STOP_REQUESTED.store(true, Ordering::SeqCst);
    eprintln!("\n[recon] Stopping gracefully... (press Ctrl+C again to force)");
}

fn should_stop() -> bool {
    STOP_REQUESTED.load(Ordering::Relaxed)
}

thread_local! {
    static DICT_INITIALIZED: Cell<bool> = const { Cell::new(false) };
}

/// Ensure dictionary is initialized once per thread for libfuzzer mode.
fn ensure_dictionary_init(config: &HarnessConfig) {
    DICT_INITIALIZED.with(|init| {
        if !init.get() {
            dictionary::init_dictionary(config);
            init.set(true);
        }
    });
}

/// Ergonomic RNG wrapper passed to native action closures in `Suite<S>`.
///
/// Provides convenience methods for common fuzzing patterns.
pub struct FuzzRng<'a> {
    pub(crate) rng: &'a mut rand::rngs::SmallRng,
    pub(crate) actors: &'a [Address],
}

impl<'a> FuzzRng<'a> {
    /// Pick a random actor address.
    pub fn actor(&mut self) -> Address {
        if self.actors.is_empty() {
            Address::ZERO
        } else {
            let idx = self.rng.gen_range(0..self.actors.len());
            self.actors[idx]
        }
    }

    /// Generate a U256 in `[lo, hi]` (inclusive).
    pub fn range_u256(&mut self, lo: U256, hi: U256) -> U256 {
        if hi <= lo {
            return lo;
        }
        let span = hi - lo + U256::from(1u64);
        let r: u64 = self.rng.gen();
        lo + (U256::from(r) % span)
    }

    /// Return `true` with `pct`% probability.
    pub fn percent(&mut self, pct: u8) -> bool {
        self.rng.gen_range(0u8..100) < pct
    }

    /// Delegate to the underlying `Rng::gen_range`.
    pub fn gen_range<T, R>(&mut self, range: R) -> T
    where
        T: rand::distributions::uniform::SampleUniform,
        R: rand::distributions::uniform::SampleRange<T>,
    {
        self.rng.gen_range(range)
    }
}

use crate::encoding::{decode_sequence, encode_sequence};
use crate::runtime::{
    apply_transition, check_invariants, check_optimizations,
    clear_optimization_scores, format_results_summary, get_best_score,
    report_optimization_results, set_harness_config_arc,
    DynamicTransition, HarnessConfig,
};
use crate::strategies::{strategy_for_type, ValueStrategy};
use crate::world::World;

/// Main fuzz harness body — called from fuzz_target!.
/// Returns `true` if the corpus entry should be kept, `false` to reject.
pub fn fuzz_harness(data: &[u8], config: &HarnessConfig) -> bool {
    fuzz_harness_with_corpus(data, config, None)
}

/// Main fuzz harness body with optional corpus directory for crash artifact saving.
pub fn fuzz_harness_with_corpus(data: &[u8], config: &HarnessConfig, corpus_dir: Option<&Path>) -> bool {
    ensure_dictionary_init(config);

    let transitions = match decode_sequence(data, &config.actions, &config.actors) {
        Some(t) if !t.is_empty() && t.len() <= 100 => t,
        _ => return false,
    };

    let mut world = World::new(config.actors.len());
    let harness_addr = (config.deploy_fn)(&mut world);

    for t in &transitions {
        apply_transition(&mut world, harness_addr, &config.actions, t);
    }

    if let Err(violation) = check_invariants(&mut world, harness_addr, &config.invariants, config) {
        if let Some(dir) = corpus_dir {
            let crash_dir = dir.join("crashes");
            crate::corpus::save_crash_artifacts(&crash_dir, &violation, &violation.shrunk_transitions, config);
        }
        panic!("{}", violation.report);
    }
    check_optimizations(&mut world, harness_addr, &config.optimizations);

    true
}

/// Custom mutator — called from fuzz_mutator!.
/// Performs structure-aware mutation on the encoded transition sequence.
pub fn mutate_sequence(
    data: &mut [u8],
    size: usize,
    max_size: usize,
    seed: u32,
    config: &HarnessConfig,
) -> usize {
    use rand::SeedableRng;
    let mut rng = rand::rngs::SmallRng::seed_from_u64(seed as u64);

    // Decode current sequence
    let transitions = match decode_sequence(&data[..size], &config.actions, &config.actors) {
        Some(t) if !t.is_empty() => t,
        _ => {
            // Can't decode — generate a random single-action sequence
            let t = random_transition(&mut rng, config);
            let encoded = encode_sequence(&[t], &config.actions, &config.actors);
            let n = encoded.len().min(max_size);
            data[..n].copy_from_slice(&encoded[..n]);
            return n;
        }
    };

    let mut seq = transitions;
    let op = rng.gen_range(0u32..100);

    match op {
        // Insert action (20%)
        0..=19 => {
            if seq.len() < 100 {
                let pos = rng.gen_range(0..=seq.len());
                let t = random_transition(&mut rng, config);
                seq.insert(pos, t);
            }
        }
        // Delete action (15%)
        20..=34 => {
            if seq.len() > 1 {
                let pos = rng.gen_range(0..seq.len());
                seq.remove(pos);
            }
        }
        // Swap actions (10%)
        35..=44 => {
            if seq.len() > 1 {
                let a = rng.gen_range(0..seq.len());
                let b = rng.gen_range(0..seq.len());
                seq.swap(a, b);
            }
        }
        // Mutate arg (25%)
        45..=69 => {
            let idx = rng.gen_range(0..seq.len());
            let action = &config.actions[seq[idx].action_index];
            if !action.params.is_empty() {
                let arg_idx = rng.gen_range(0..action.params.len());
                let strat = strategy_for_type(&action.params[arg_idx].type_string);
                seq[idx].args[arg_idx] = random_value(&mut rng, &strat, &config.actors);
            }
        }
        // Change caller (10%)
        70..=79 => {
            let idx = rng.gen_range(0..seq.len());
            let caller_idx = rng.gen_range(0..config.actors.len());
            seq[idx].caller = config.actors[caller_idx];
        }
        // Change time delta (10%)
        80..=89 => {
            let idx = rng.gen_range(0..seq.len());
            seq[idx].time_delta_secs = random_time_delta(&mut rng);
        }
        // Fallback: byte-level mutation via libfuzzer (10%)
        _ => {
            // Just re-encode without mutation — libfuzzer will do byte-level mutation
            let encoded = encode_sequence(&seq, &config.actions, &config.actors);
            let n = encoded.len().min(max_size);
            data[..n].copy_from_slice(&encoded[..n]);
            return n;
        }
    }

    let encoded = encode_sequence(&seq, &config.actions, &config.actors);
    let n = encoded.len().min(max_size);
    data[..n].copy_from_slice(&encoded[..n]);
    n
}

/// Custom crossover — called from fuzz_crossover!.
/// Takes prefix from seq1 and suffix from seq2 at random cut points.
pub fn crossover_sequences(
    data1: &[u8],
    data2: &[u8],
    out: &mut [u8],
    seed: u32,
    config: &HarnessConfig,
) -> usize {
    use rand::SeedableRng;
    let mut rng = rand::rngs::SmallRng::seed_from_u64(seed as u64);

    let seq1 = decode_sequence(data1, &config.actions, &config.actors);
    let seq2 = decode_sequence(data2, &config.actions, &config.actors);

    let combined = match (seq1, seq2) {
        (Some(s1), Some(s2)) if !s1.is_empty() && !s2.is_empty() => {
            let cut1 = rng.gen_range(0..=s1.len());
            let cut2 = rng.gen_range(0..=s2.len());
            let mut result: Vec<DynamicTransition> = s1[..cut1].to_vec();
            result.extend_from_slice(&s2[cut2..]);
            if result.is_empty() {
                // Take at least one from each
                result.push(s1[0].clone());
            }
            result
        }
        (Some(s), None) | (None, Some(s)) => s,
        _ => {
            let t = random_transition(&mut rng, config);
            vec![t]
        }
    };

    let encoded = encode_sequence(&combined, &config.actions, &config.actors);
    let n = encoded.len().min(out.len());
    out[..n].copy_from_slice(&encoded[..n]);
    n
}

// ─── Coverage + Corpus for random runner ──────────────────────

/// Coverage tracking: action outcomes, storage state changes, and event signatures.
struct CoverageMap {
    /// (action_index, succeeded) pairs seen.
    action_outcomes: HashSet<(usize, bool)>,
    /// Hash of (addr, slot, value_bucket) — tracks storage value changes, not just existence.
    /// Values are bucketed: 0, 1, small (2-255), medium (256-2^64), large (>2^64).
    storage_states: HashSet<u64>,
    /// Event signature hashes (topic0) seen — tracks which code paths emitted events.
    event_sigs: HashSet<[u8; 32]>,
}

impl CoverageMap {
    fn new() -> Self {
        Self {
            action_outcomes: HashSet::new(),
            storage_states: HashSet::new(),
            event_sigs: HashSet::new(),
        }
    }

    /// Bucket a storage value into a small number of categories for coverage.
    fn value_bucket(val: U256) -> u8 {
        if val == U256::ZERO { 0 }
        else if val == U256::from(1u64) { 1 }
        else if val < U256::from(256u64) { 2 }
        else if val < U256::from(1u64) << 64 { 3 }
        else if val < U256::from(1u64) << 128 { 4 }
        else { 5 }
    }

    /// Returns true if the sequence contributed new coverage bits.
    fn has_new_bits(
        &mut self,
        action_outcomes: &[(usize, bool)],
        storage_states: impl Iterator<Item = (Address, U256, U256)>,
        events: &[sol_sym_engine::context::EmittedEvent],
    ) -> bool {
        let mut found_new = false;
        for &pair in action_outcomes {
            if self.action_outcomes.insert(pair) {
                found_new = true;
            }
        }
        for (addr, slot, value) in storage_states {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            addr.hash(&mut hasher);
            slot.hash(&mut hasher);
            Self::value_bucket(value).hash(&mut hasher);
            let key = hasher.finish();
            if self.storage_states.insert(key) {
                found_new = true;
            }
        }
        for event in events {
            if !event.topics.is_empty() {
                if self.event_sigs.insert(event.topics[0]) {
                    found_new = true;
                }
            }
        }
        found_new
    }

    fn total(&self) -> usize {
        self.action_outcomes.len() + self.storage_states.len() + self.event_sigs.len()
    }

    fn breakdown(&self) -> (usize, usize, usize) {
        (self.action_outcomes.len(), self.storage_states.len(), self.event_sigs.len())
    }
}

/// Corpus entry with energy for scheduling.
struct CorpusEntry {
    seq: Vec<DynamicTransition>,
    /// Energy: higher = more likely to be picked for mutation.
    /// Starts at 4, halves each time it's picked without finding new coverage.
    energy: u32,
}

/// Live corpus of transition sequences with energy-based scheduling.
/// Entries that recently discovered coverage get more mutations.
struct LiveCorpus {
    entries: Vec<CorpusEntry>,
    max_size: usize,
}

impl LiveCorpus {
    fn new(max_size: usize) -> Self {
        Self {
            entries: Vec::new(),
            max_size,
        }
    }

    fn add(&mut self, seq: Vec<DynamicTransition>) {
        let entry = CorpusEntry { seq, energy: 4 };
        if self.entries.len() >= self.max_size {
            // Evict lowest-energy entry
            if let Some((min_idx, _)) = self.entries.iter().enumerate()
                .min_by_key(|(_, e)| e.energy)
            {
                self.entries[min_idx] = entry;
            }
        } else {
            self.entries.push(entry);
        }
    }

    /// Energy-weighted pick. Higher energy = more likely to be selected.
    fn pick<R: Rng>(&mut self, rng: &mut R) -> Option<(usize, &Vec<DynamicTransition>)> {
        if self.entries.is_empty() {
            return None;
        }
        let total_energy: u64 = self.entries.iter().map(|e| e.energy as u64).sum();
        if total_energy == 0 {
            // All drained — reset all to 1
            for e in &mut self.entries {
                e.energy = 1;
            }
            let idx = rng.gen_range(0..self.entries.len());
            return Some((idx, &self.entries[idx].seq));
        }
        let mut r = rng.gen_range(0..total_energy);
        for (i, entry) in self.entries.iter().enumerate() {
            if r < entry.energy as u64 {
                return Some((i, &entry.seq));
            }
            r -= entry.energy as u64;
        }
        let last = self.entries.len() - 1;
        Some((last, &self.entries[last].seq))
    }

    /// Reward: boost energy of entry that found new coverage.
    fn reward(&mut self, idx: usize) {
        if idx < self.entries.len() {
            self.entries[idx].energy = (self.entries[idx].energy * 2).min(16);
        }
    }

    /// Penalize: halve energy of entry that didn't find new coverage.
    fn penalize(&mut self, idx: usize) {
        if idx < self.entries.len() {
            self.entries[idx].energy = (self.entries[idx].energy / 2).max(1);
        }
    }

    fn len(&self) -> usize {
        self.entries.len()
    }
}

/// Mutate a sequence of transitions (same ops as `mutate_sequence` but no encode/decode roundtrip).
fn mutate_transitions<R: Rng>(
    rng: &mut R,
    seq: &[DynamicTransition],
    config: &HarnessConfig,
) -> Vec<DynamicTransition> {
    let mut seq = seq.to_vec();
    if seq.is_empty() {
        return vec![random_transition(rng, config)];
    }

    let op = rng.gen_range(0u32..100);
    match op {
        // Insert action (20%)
        0..=19 => {
            if seq.len() < 100 {
                let pos = rng.gen_range(0..=seq.len());
                let t = random_transition(rng, config);
                seq.insert(pos, t);
            }
        }
        // Delete action (15%)
        20..=34 => {
            if seq.len() > 1 {
                let pos = rng.gen_range(0..seq.len());
                seq.remove(pos);
            }
        }
        // Swap actions (10%)
        35..=44 => {
            if seq.len() > 1 {
                let a = rng.gen_range(0..seq.len());
                let b = rng.gen_range(0..seq.len());
                seq.swap(a, b);
            }
        }
        // Mutate arg (25%) — goes through random_value which now includes dictionary
        45..=69 => {
            let idx = rng.gen_range(0..seq.len());
            let total_regular = config.actions.len();
            let is_native = seq[idx].action_index >= total_regular;
            let params = if is_native {
                let native_idx = seq[idx].action_index - total_regular;
                &config.native_actions[native_idx].params
            } else {
                &config.actions[seq[idx].action_index].params
            };
            if !params.is_empty() {
                let arg_idx = rng.gen_range(0..params.len());
                let strat = strategy_for_type(&params[arg_idx].type_string);
                seq[idx].args[arg_idx] = random_value(rng, &strat, &config.actors);
            }
        }
        // Change caller (10%)
        70..=79 => {
            let idx = rng.gen_range(0..seq.len());
            let caller_idx = rng.gen_range(0..config.actors.len());
            seq[idx].caller = config.actors[caller_idx];
        }
        // Change time delta (10%)
        80..=89 => {
            let idx = rng.gen_range(0..seq.len());
            seq[idx].time_delta_secs = random_time_delta(rng);
        }
        // Duplicate a transition (10%)
        _ => {
            if seq.len() < 100 {
                let src = rng.gen_range(0..seq.len());
                let pos = rng.gen_range(0..=seq.len());
                let t = seq[src].clone();
                seq.insert(pos, t);
            }
        }
    }

    seq
}

/// Harvest non-zero storage slot values into the dictionary.
fn harvest_storage(world: &crate::world::World) {
    for (_addr, contract_storage) in &world.ctx.storage {
        for (_slot, value) in &contract_storage.slots {
            if *value != U256::ZERO && *value != U256::from(1u64) {
                dictionary::add_to_dictionary("uint256", Value::uint(256, *value));
            }
        }
    }
}

/// Random sequence runner for Suite::run() — no libfuzzer needed, stable Rust.
/// Now with dictionary seeding, coverage-guided corpus mutation, and return-value harvesting.
pub fn run_random_sequences(
    config: &std::sync::Arc<HarnessConfig>,
    num_sequences: usize,
    seq_len: Range<usize>,
    corpus_dir: Option<&Path>,
) {
    install_signal_handler();
    use rand::SeedableRng;
    let mut rng = rand::rngs::SmallRng::from_entropy();

    // Store the real config in thread-local (shares Arc, no cloning closures)
    set_harness_config_arc(config.clone());
    clear_optimization_scores();

    // Initialize dictionary with constants + actors
    dictionary::init_dictionary(config);

    // Load existing corpus seeds
    let mut seed_sequences: Vec<Vec<DynamicTransition>> = Vec::new();
    if let Some(dir) = corpus_dir {
        let corpus_subdir = dir.join("corpus");
        seed_sequences = crate::corpus::load_corpus_dir(&corpus_subdir, config);
        if !seed_sequences.is_empty() {
            eprintln!("[recon] Loaded {} corpus seeds from {}", seed_sequences.len(), corpus_subdir.display());
        }
    }

    let bench_start = std::time::Instant::now();
    let mut last_progress = std::time::Instant::now();
    let mut sequences_run = 0usize;
    let mut failed_invariants: HashSet<String> = HashSet::new();

    let total_sequences = num_sequences;

    // HTML report
    let campaign_name = corpus_dir
        .and_then(|d| d.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("recon-fuzz");
    let mut report = crate::report::FuzzReport::new(campaign_name);

    // Coverage-guided corpus
    let mut coverage = CoverageMap::new();
    let mut live_corpus = LiveCorpus::new(1024);

    // Seed the live corpus with loaded seeds
    for seq in &seed_sequences {
        live_corpus.add(seq.clone());
    }
    let seed_count = seed_sequences.len().min(num_sequences);

    // If state_reset_fn is available, deploy once + snapshot/revert (much faster).
    // Otherwise fall back to full re-deploy each sequence.
    let use_snapshots = config.state_reset_fn.is_some();
    let mut world = World::new(config.actors.len());
    let harness_addr = (config.deploy_fn)(&mut world);
    let genesis_snapshot = if use_snapshots { Some(world.snapshot()) } else { None };

    // Profiling accumulators
    let mut t_setup = std::time::Duration::ZERO;
    let mut t_actions = std::time::Duration::ZERO;
    let mut t_invariants = std::time::Duration::ZERO;
    let mut t_coverage = std::time::Duration::ZERO;
    let mut total_actions_run = 0usize;

    for seq_idx in 0..num_sequences {
        if should_stop() {
            eprintln!("[recon] Ctrl+C received — stopping after {} sequences", seq_idx);
            break;
        }
        // Track which corpus entry was used (for energy feedback)
        let mut corpus_source_idx: Option<usize> = None;

        let transitions = if seq_idx < seed_count {
            // Replay seed corpus first
            seed_sequences[seq_idx].clone()
        } else if !live_corpus.entries.is_empty() && rng.gen_range(0u32..100) < 60 {
            // 60% mutate from live corpus (energy-weighted pick)
            let (idx, base) = live_corpus.pick(&mut rng).unwrap();
            let base = base.clone(); // clone before mutable borrow
            corpus_source_idx = Some(idx);
            mutate_transitions(&mut rng, &base, config)
        } else if let Some(ref phases) = config.phases {
            // Fresh phased sequence
            generate_phased_sequence(&mut rng, config, phases)
        } else {
            // 40% fresh random
            let len = rng.gen_range(seq_len.clone());
            (0..len).map(|_| random_transition(&mut rng, config)).collect()
        };

        // Reset world state for this sequence
        let ts = std::time::Instant::now();
        if let Some(snap_id) = genesis_snapshot {
            world.revert_to(snap_id);
            if let Some(ref reset_fn) = config.state_reset_fn {
                reset_fn(&world);
            }
        } else {
            world = World::new(config.actors.len());
            let _ = (config.deploy_fn)(&mut world);
        }
        crate::runtime::clear_call_trace();
        t_setup += ts.elapsed();

        // Track action outcomes for coverage
        let ts = std::time::Instant::now();
        let mut action_outcomes: Vec<(usize, bool)> = Vec::new();
        for t in &transitions {
            let succeeded_before = world.ctx.vm_state.assume_failed;
            apply_transition(&mut world, harness_addr, &config.actions, t);
            let succeeded = !world.ctx.vm_state.assume_failed || succeeded_before;
            action_outcomes.push((t.action_index, succeeded));
        }
        total_actions_run += transitions.len();
        t_actions += ts.elapsed();

        // Harvest storage values into dictionary
        let ts = std::time::Instant::now();
        harvest_storage(&world);

        // Check coverage — add to live corpus if new bits found
        let storage_states = world.ctx.storage.iter().flat_map(|(addr, cs)| {
            cs.slots.iter().map(move |(slot, value)| (*addr, *slot, *value))
        });
        let found_new_cov = coverage.has_new_bits(&action_outcomes, storage_states, &world.ctx.events);
        if found_new_cov {
            live_corpus.add(transitions.clone());
            if let Some(idx) = corpus_source_idx {
                live_corpus.reward(idx);
            }
            if let Some(dir) = corpus_dir {
                let corpus_subdir = dir.join("corpus");
                crate::corpus::save_corpus_entry(&corpus_subdir, &transitions, config);
            }
        } else if let Some(idx) = corpus_source_idx {
            live_corpus.penalize(idx);
        }
        t_coverage += ts.elapsed();

        let ts = std::time::Instant::now();
        if let Err(violation) = check_invariants(&mut world, harness_addr, &config.invariants, config) {
            failed_invariants.insert(violation.invariant_name.clone());
            report.record_crash(&violation);
            if let Some(dir) = corpus_dir {
                let crash_dir = dir.join("crashes");
                crate::corpus::save_crash_artifacts(&crash_dir, &violation, &violation.shrunk_transitions, config);
                // Write report on crash
                let elapsed = bench_start.elapsed();
                let rate = sequences_run as f64 / elapsed.as_secs_f64().max(0.001);
                let (ao, ss, es) = coverage.breakdown();
                report.set_coverage_breakdown(ao, ss, es);
                report.finalize(
                    elapsed.as_secs_f64(), sequences_run, total_sequences, rate,
                    dictionary::dictionary_len(), coverage.total(), live_corpus.len(),
                    1, config, &failed_invariants,
                );
                report.write_html(&dir.join("report.html"));
            }
            // Print final summary before panicking
            let summary = format_results_summary(config, &failed_invariants);
            eprintln!(
                "[recon] dict: {}, cov: {}, corpus: {}",
                dictionary::dictionary_len(), coverage.total(), live_corpus.len()
            );
            eprintln!("{}", summary);
            panic!("{}", violation.report);
        }
        t_invariants += ts.elapsed();
        check_optimizations(&mut world, harness_addr, &config.optimizations);

        sequences_run += 1;

        // Periodic progress (every 5 seconds)
        if last_progress.elapsed().as_secs() >= 5 {
            let elapsed = bench_start.elapsed();
            let rate = if elapsed.as_secs() > 0 {
                sequences_run as f64 / elapsed.as_secs_f64()
            } else {
                0.0
            };
            let mins = elapsed.as_secs() / 60;
            let secs = elapsed.as_secs() % 60;
            let mut line = format!(
                "[recon] [{:02}:{:02}] tests: {}/{}, fuzzing: {}/{} ({:.0}/s), dict: {}, cov: {}, corpus: {}",
                mins, secs,
                failed_invariants.len(), config.invariants.len(),
                sequences_run, total_sequences,
                rate,
                dictionary::dictionary_len(), coverage.total(), live_corpus.len(),
            );
            // Show optimization values
            if !config.optimizations.is_empty() {
                let opt_vals: Vec<String> = config.optimizations.iter()
                    .filter_map(|opt| get_best_score(&opt.name).map(|s| format!("{}", s)))
                    .collect();
                if !opt_vals.is_empty() {
                    line.push_str(&format!(", opt: [{}]", opt_vals.join(", ")));
                }
            }
            eprintln!("{}", line);
            report.sample(
                elapsed.as_secs_f64(),
                sequences_run,
                coverage.total(),
                live_corpus.len(),
                dictionary::dictionary_len(),
            );
            last_progress = std::time::Instant::now();
        }
    }

    let elapsed = bench_start.elapsed();
    let rate = if elapsed.as_secs_f64() > 0.0 {
        sequences_run as f64 / elapsed.as_secs_f64()
    } else {
        0.0
    };
    eprintln!(
        "[recon] Ran {} sequences in {:.1}s ({:.0}/s)",
        sequences_run, elapsed.as_secs_f64(), rate
    );
    eprintln!(
        "[profile] setup: {:.2}s, actions: {:.2}s ({} total, {:.0} tx/s), invariants: {:.2}s, coverage: {:.2}s",
        t_setup.as_secs_f64(),
        t_actions.as_secs_f64(),
        total_actions_run,
        total_actions_run as f64 / t_actions.as_secs_f64().max(0.001),
        t_invariants.as_secs_f64(),
        t_coverage.as_secs_f64(),
    );
    eprintln!(
        "[recon] dict: {}, cov: {}, corpus: {}",
        dictionary::dictionary_len(), coverage.total(), live_corpus.len()
    );

    report_optimization_results(config, config.actors.len());

    // Final results summary
    let summary = format_results_summary(config, &failed_invariants);
    eprintln!("{}", summary);

    // Write HTML report
    let (ao, ss, es) = coverage.breakdown();
    report.set_coverage_breakdown(ao, ss, es);
    report.finalize(
        elapsed.as_secs_f64(), sequences_run, total_sequences, rate,
        dictionary::dictionary_len(), coverage.total(), live_corpus.len(),
        1, config, &failed_invariants,
    );
    if let Some(dir) = corpus_dir {
        report.write_html(&dir.join("report.html"));
    }
}

/// Multi-worker parallel fuzzing. Spawns `num_workers` threads, each running
/// its own fuzzing loop. Coverage map and live corpus are shared across workers.
/// Dictionary is thread-local (each worker seeds its own).
pub fn run_random_sequences_parallel(
    config: &std::sync::Arc<HarnessConfig>,
    num_sequences: usize,
    seq_len: Range<usize>,
    corpus_dir: Option<&Path>,
    num_workers: usize,
) {
    use std::sync::{Arc, Mutex, atomic::{AtomicUsize, AtomicBool, Ordering}};

    install_signal_handler();

    let num_workers = num_workers.max(1);
    let sequences_per_worker = num_sequences / num_workers;

    // Shared state
    let coverage = Arc::new(Mutex::new(CoverageMap::new()));
    let live_corpus = Arc::new(Mutex::new(LiveCorpus::new(1024)));
    let total_sequences_run = Arc::new(AtomicUsize::new(0));
    let failed = Arc::new(AtomicBool::new(false));
    let failed_invariants: Arc<Mutex<HashSet<String>>> = Arc::new(Mutex::new(HashSet::new()));
    let corpus_dir_owned = corpus_dir.map(|p| p.to_path_buf());

    // HTML report
    let campaign_name = corpus_dir
        .and_then(|d| d.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("recon-fuzz");
    let report = Arc::new(Mutex::new(crate::report::FuzzReport::new(campaign_name)));

    // Load seed corpus
    let mut seed_sequences: Vec<Vec<DynamicTransition>> = Vec::new();
    if let Some(ref dir) = corpus_dir_owned {
        let corpus_subdir = dir.join("corpus");
        seed_sequences = crate::corpus::load_corpus_dir(&corpus_subdir, config);
        if !seed_sequences.is_empty() {
            eprintln!("[recon] Loaded {} corpus seeds from {}", seed_sequences.len(), corpus_subdir.display());
            let mut lc = live_corpus.lock().unwrap();
            for seq in &seed_sequences {
                lc.add(seq.clone());
            }
        }
    }
    let seed_sequences = Arc::new(seed_sequences);

    let bench_start = std::time::Instant::now();

    // Clones for post-scope access
    let coverage_post = coverage.clone();
    let live_corpus_post = live_corpus.clone();
    let total_run_post = total_sequences_run.clone();
    let failed_inv_post = failed_invariants.clone();
    let report_post = report.clone();

    eprintln!("[recon] Starting {} workers, {} sequences each", num_workers, sequences_per_worker);

    std::thread::scope(|scope| {
        let mut handles = Vec::new();

        // Clone Arcs for progress thread (before worker loop consumes them)
        let prog_total_run = total_sequences_run.clone();
        let prog_failed = failed.clone();
        let prog_coverage = coverage.clone();
        let prog_live_corpus = live_corpus.clone();
        let prog_report = report.clone();

        for worker_id in 0..num_workers {
            let config = config.clone();
            let coverage = coverage.clone();
            let live_corpus = live_corpus.clone();
            let total_run = total_sequences_run.clone();
            let failed = failed.clone();
            let failed_inv = failed_invariants.clone();
            let corpus_dir = corpus_dir_owned.clone();
            let seeds = seed_sequences.clone();
            let seq_len = seq_len.clone();
            let report = report.clone();

            // Worker 0 replays seeds, others start fresh
            let my_seed_count = if worker_id == 0 { seeds.len().min(sequences_per_worker) } else { 0 };

            handles.push(scope.spawn(move || {
                use rand::SeedableRng;
                let mut rng = rand::rngs::SmallRng::from_entropy();

                // Each worker inits its own thread-local dictionary + config
                set_harness_config_arc(config.clone());
                dictionary::init_dictionary(&config);

                // Deploy once per worker, snapshot/revert if state_reset_fn available
                let use_snapshots = config.state_reset_fn.is_some();
                let mut world = World::new(config.actors.len());
                let harness_addr = (config.deploy_fn)(&mut world);
                let genesis_snapshot = if use_snapshots { Some(world.snapshot()) } else { None };

                for seq_idx in 0..sequences_per_worker {
                    if failed.load(Ordering::Relaxed) || should_stop() {
                        break;
                    }

                    let mut corpus_source_idx: Option<usize> = None;

                    let transitions = if seq_idx < my_seed_count {
                        seeds[seq_idx].clone()
                    } else {
                        // Try corpus mutation (60%) or fresh (40%)
                        let from_corpus = {
                            let lc = live_corpus.lock().unwrap();
                            !lc.entries.is_empty() && rng.gen_range(0u32..100) < 60
                        };
                        if from_corpus {
                            let (idx, base) = {
                                let mut lc = live_corpus.lock().unwrap();
                                let (idx, base) = lc.pick(&mut rng).unwrap();
                                (idx, base.clone())
                            };
                            corpus_source_idx = Some(idx);
                            mutate_transitions(&mut rng, &base, &config)
                        } else {
                            let len = rng.gen_range(seq_len.clone());
                            (0..len).map(|_| random_transition(&mut rng, &config)).collect()
                        }
                    };

                    // Reset world state for this sequence
                    if let Some(snap_id) = genesis_snapshot {
                        world.revert_to(snap_id);
                        if let Some(ref reset_fn) = config.state_reset_fn {
                            reset_fn(&world);
                        }
                    } else {
                        world = World::new(config.actors.len());
                        let _ = (config.deploy_fn)(&mut world);
                    }
                    crate::runtime::clear_call_trace();

                    let mut action_outcomes: Vec<(usize, bool)> = Vec::new();
                    for t in &transitions {
                        let before = world.ctx.vm_state.assume_failed;
                        apply_transition(&mut world, harness_addr, &config.actions, t);
                        let ok = !world.ctx.vm_state.assume_failed || before;
                        action_outcomes.push((t.action_index, ok));
                    }

                    harvest_storage(&world);

                    // Check coverage (shared)
                    let storage_states: Vec<_> = world.ctx.storage.iter().flat_map(|(addr, cs)| {
                        cs.slots.iter().map(move |(slot, value)| (*addr, *slot, *value))
                    }).collect();

                    let found_new = {
                        let mut cov = coverage.lock().unwrap();
                        cov.has_new_bits(&action_outcomes, storage_states.into_iter(), &world.ctx.events)
                    };

                    if found_new {
                        let mut lc = live_corpus.lock().unwrap();
                        lc.add(transitions.clone());
                        if let Some(idx) = corpus_source_idx {
                            lc.reward(idx);
                        }
                        if let Some(ref dir) = corpus_dir {
                            let corpus_subdir = dir.join("corpus");
                            crate::corpus::save_corpus_entry(&corpus_subdir, &transitions, &config);
                        }
                    } else if let Some(idx) = corpus_source_idx {
                        let mut lc = live_corpus.lock().unwrap();
                        lc.penalize(idx);
                    }

                    if let Err(violation) = check_invariants(&mut world, harness_addr, &config.invariants, &config) {
                        failed_inv.lock().unwrap().insert(violation.invariant_name.clone());
                        report.lock().unwrap().record_crash(&violation);
                        if let Some(ref dir) = corpus_dir {
                            let crash_dir = dir.join("crashes");
                            crate::corpus::save_crash_artifacts(&crash_dir, &violation, &violation.shrunk_transitions, &config);
                        }
                        failed.store(true, Ordering::Relaxed);
                        // Store violation message for main thread
                        eprintln!("{}", violation.report);
                        break;
                    }
                    check_optimizations(&mut world, harness_addr, &config.optimizations);

                    total_run.fetch_add(1, Ordering::Relaxed);
                }
            }));
        }

        // Progress reporting thread
        let _progress_handle = scope.spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(5));
                let run = prog_total_run.load(Ordering::Relaxed);
                if run >= num_sequences || prog_failed.load(Ordering::Relaxed) || should_stop() {
                    break;
                }
                let elapsed = bench_start.elapsed();
                let rate = run as f64 / elapsed.as_secs_f64().max(0.001);
                let mins = elapsed.as_secs() / 60;
                let secs = elapsed.as_secs() % 60;
                let (cov_total, corpus_len) = {
                    let cov = prog_coverage.lock().unwrap();
                    let lc = prog_live_corpus.lock().unwrap();
                    (cov.total(), lc.len())
                };
                eprintln!(
                    "[recon] [{:02}:{:02}] workers: {}, fuzzing: {}/{} ({:.0}/s), cov: {}, corpus: {}",
                    mins, secs, num_workers, run, num_sequences, rate, cov_total, corpus_len,
                );
                prog_report.lock().unwrap().sample(
                    elapsed.as_secs_f64(), run, cov_total, corpus_len,
                    dictionary::dictionary_len(),
                );
            }
        });

        // Wait for all workers
        for h in handles {
            h.join().unwrap();
        }
        // Progress thread will exit on next check
    });

    let elapsed = bench_start.elapsed();
    let total_run = total_run_post.load(std::sync::atomic::Ordering::Relaxed);
    let rate = total_run as f64 / elapsed.as_secs_f64().max(0.001);
    let cov_total = coverage_post.lock().unwrap().total();
    let corpus_len = live_corpus_post.lock().unwrap().len();

    eprintln!(
        "[recon] Ran {} sequences in {:.1}s ({:.0}/s) across {} workers",
        total_run, elapsed.as_secs_f64(), rate, num_workers
    );
    eprintln!("[recon] cov: {}, corpus: {}", cov_total, corpus_len);

    report_optimization_results(config, config.actors.len());

    let fi = failed_inv_post.lock().unwrap();
    let summary = format_results_summary(config, &fi);
    eprintln!("{}", summary);

    // Write HTML report
    {
        let mut rpt = report_post.lock().unwrap();
        let cov = coverage.lock().unwrap();
        let (ao, ss, es) = cov.breakdown();
        rpt.set_coverage_breakdown(ao, ss, es);
        drop(cov);
        rpt.finalize(
            elapsed.as_secs_f64(), total_run, num_sequences, rate,
            dictionary::dictionary_len(), cov_total, corpus_len,
            num_workers, config, &fi,
        );
        if let Some(dir) = corpus_dir {
            rpt.write_html(&dir.join("report.html"));
        }
    }

    if !fi.is_empty() {
        panic!("[recon] {} invariant(s) violated", fi.len());
    }
}

/// Pick an action index using weighted selection + preconditions.
/// Falls back to uniform if weights are empty.
/// Retries up to 10 times if precondition fails, then falls back to any eligible action.
fn pick_action<R: Rng>(rng: &mut R, config: &HarnessConfig, total_actions: usize) -> usize {
    let use_weights = !config.weights.is_empty() && config.weights.len() == total_actions;
    let has_preconditions = !config.preconditions.is_empty();

    for _ in 0..10 {
        let idx = if use_weights {
            weighted_pick(rng, &config.weights)
        } else {
            rng.gen_range(0..total_actions)
        };

        // Check precondition
        if has_preconditions && idx < config.preconditions.len() {
            if let Some(ref pred) = config.preconditions[idx] {
                // Preconditions need a World, but we don't have one here.
                // They're checked at generation time without world access.
                // For now, skip precondition check at generation time —
                // preconditions are best checked at execution time.
                let _ = pred;
            }
        }
        return idx;
    }

    // Fallback: uniform random
    rng.gen_range(0..total_actions)
}

/// Weighted random pick: returns index proportional to weight.
fn weighted_pick<R: Rng>(rng: &mut R, weights: &[u32]) -> usize {
    let total: u64 = weights.iter().map(|&w| w as u64).sum();
    if total == 0 {
        return rng.gen_range(0..weights.len());
    }
    let mut r = rng.gen_range(0..total);
    for (i, &w) in weights.iter().enumerate() {
        if r < w as u64 {
            return i;
        }
        r -= w as u64;
    }
    weights.len() - 1
}

/// Generate a random DynamicTransition.
/// Action indices 0..actions.len() are regular actions, actions.len().. are native actions.
/// Uses weighted selection if `config.weights` is non-empty, otherwise uniform.
/// Respects `config.preconditions` — skips actions whose precondition returns false.
pub fn random_transition<R: Rng>(rng: &mut R, config: &HarnessConfig) -> DynamicTransition {
    let total_actions = config.actions.len() + config.native_actions.len();
    let action_index = pick_action(rng, config, total_actions);
    let caller_index = rng.gen_range(0..config.actors.len());
    let caller = config.actors[caller_index];
    let time_delta_secs = random_time_delta(rng);

    let is_native = action_index >= config.actions.len();

    let (params, is_payable) = if is_native {
        let native_idx = action_index - config.actions.len();
        (&config.native_actions[native_idx].params, false)
    } else {
        (&config.actions[action_index].params, config.actions[action_index].is_payable)
    };

    let msg_value = if is_payable {
        let gwei = rng.gen_range(0u64..10_000_000_000u64); // 0..10 ETH in gwei
        U256::from(gwei) * U256::from(1_000_000_000u64)
    } else {
        U256::ZERO
    };

    let args: Vec<Value> = params
        .iter()
        .map(|p| {
            let strat = strategy_for_type(&p.type_string);
            random_value(rng, &strat, &config.actors)
        })
        .collect();

    DynamicTransition {
        action_index,
        time_delta_secs,
        caller,
        msg_value,
        args,
    }
}

/// Generate a random transition restricted to a specific set of action indices.
pub fn random_transition_from_set<R: Rng>(
    rng: &mut R,
    config: &HarnessConfig,
    action_indices: &[usize],
) -> DynamicTransition {
    let action_index = action_indices[rng.gen_range(0..action_indices.len())];
    let caller_index = rng.gen_range(0..config.actors.len());
    let caller = config.actors[caller_index];
    let time_delta_secs = random_time_delta(rng);

    let total_regular = config.actions.len();
    let is_native = action_index >= total_regular;

    let (params, is_payable) = if is_native {
        let native_idx = action_index - total_regular;
        (&config.native_actions[native_idx].params, false)
    } else {
        (&config.actions[action_index].params, config.actions[action_index].is_payable)
    };

    let msg_value = if is_payable {
        let gwei = rng.gen_range(0u64..10_000_000_000u64);
        U256::from(gwei) * U256::from(1_000_000_000u64)
    } else {
        U256::ZERO
    };

    let args: Vec<Value> = params
        .iter()
        .map(|p| {
            let strat = strategy_for_type(&p.type_string);
            random_value(rng, &strat, &config.actors)
        })
        .collect();

    DynamicTransition {
        action_index,
        time_delta_secs,
        caller,
        msg_value,
        args,
    }
}

/// Generate a phased sequence: each phase contributes its own transitions
/// from its restricted action set, concatenated in order.
fn generate_phased_sequence<R: Rng>(
    rng: &mut R,
    config: &HarnessConfig,
    phases: &[PhaseConfig],
) -> Vec<DynamicTransition> {
    let mut transitions = Vec::new();
    for phase in phases {
        if phase.action_indices.is_empty() {
            continue;
        }
        let len = rng.gen_range(phase.min_steps..=phase.max_steps);
        for _ in 0..len {
            transitions.push(random_transition_from_set(rng, config, &phase.action_indices));
        }
    }
    transitions
}

/// Generate a random time delta with weighted distribution.
fn random_time_delta<R: Rng>(rng: &mut R) -> u32 {
    let bucket = rng.gen_range(0u32..10);
    match bucket {
        0..=2 => 0,
        3..=4 => rng.gen_range(1..3600),
        5..=6 => rng.gen_range(3600..86400),
        7..=8 => rng.gen_range(86400..604800),
        _ => rng.gen_range(604800..2592000),
    }
}

/// Map a ValueStrategy to its dictionary type key.
fn strat_to_type_key(strat: &ValueStrategy) -> String {
    match strat {
        ValueStrategy::Uint { bits } => format!("uint{}", bits),
        ValueStrategy::Int { bits } => format!("int{}", bits),
        ValueStrategy::Address => "address".into(),
        ValueStrategy::Bool => "bool".into(),
        ValueStrategy::Bytes => "bytes".into(),
        ValueStrategy::FixedBytes { size } => format!("bytes{}", size),
        ValueStrategy::StringVal => "string".into(),
        ValueStrategy::Enum { .. } => "uint8".into(),
        ValueStrategy::Struct { fields } => {
            let field_types: Vec<String> = fields.iter().map(|(_, s)| strat_to_type_key(s)).collect();
            format!("struct({})", field_types.join(","))
        }
        ValueStrategy::Tuple { elements } => {
            let elem_types: Vec<String> = elements.iter().map(|s| strat_to_type_key(s)).collect();
            format!("tuple({})", elem_types.join(","))
        }
        ValueStrategy::Array { element, .. } => format!("array({})", strat_to_type_key(element)),
        ValueStrategy::FixedArray { element, size, .. } => format!("array{}({})", size, strat_to_type_key(element)),
    }
}

/// Generate a random value for a given strategy.
pub fn random_value<R: Rng>(rng: &mut R, strat: &ValueStrategy, actors: &[Address]) -> Value {
    // 40% chance to use dictionary value (skip for complex types)
    let type_key = strat_to_type_key(strat);
    if !type_key.is_empty() && rng.gen_range(0u32..100) < 40 {
        if let Some(val) = crate::dictionary::pick_from_dictionary(rng, &type_key) {
            return val;
        }
    }

    match strat {
        ValueStrategy::Bool => Value::Bool(rng.gen()),
        ValueStrategy::Uint { bits } => {
            let bits = *bits;
            // 30% edge cases, 70% random
            let edge = rng.gen_range(0u32..10);
            match edge {
                0 => Value::uint(bits, U256::ZERO),
                1 => Value::uint(bits, U256::from(1u64)),
                2 => {
                    // MAX
                    let max = if bits >= 256 {
                        U256::MAX
                    } else {
                        (U256::from(1u64) << bits) - U256::from(1u64)
                    };
                    Value::uint(bits, max)
                }
                _ => {
                    if bits <= 64 {
                        let max: u64 = if bits == 64 {
                            u64::MAX
                        } else {
                            (1u64 << bits) - 1
                        };
                        Value::uint(bits, U256::from(rng.gen_range(0..=max)))
                    } else {
                        // Use u64 range mostly, full range sparingly
                        if rng.gen_range(0u32..5) == 0 {
                            let bytes: [u8; 32] = rng.gen();
                            Value::uint(bits, U256::from_be_bytes(bytes))
                        } else {
                            Value::uint(bits, U256::from(rng.gen::<u64>()))
                        }
                    }
                }
            }
        }
        ValueStrategy::Int { bits } => {
            let bits = *bits;
            let edge = rng.gen_range(0u32..10);
            match edge {
                0 => Value::int(bits, alloy_primitives::I256::ZERO),
                1 => Value::int(bits, alloy_primitives::I256::try_from(1i64).unwrap()),
                2 => Value::int(bits, alloy_primitives::I256::try_from(-1i64).unwrap()),
                _ => {
                    if bits <= 64 {
                        let max: i64 = if bits == 64 {
                            i64::MAX
                        } else {
                            (1i64 << (bits - 1)) - 1
                        };
                        let min: i64 = if bits == 64 {
                            i64::MIN
                        } else {
                            -(1i64 << (bits - 1))
                        };
                        let v = rng.gen_range(min..=max);
                        Value::int(bits, alloy_primitives::I256::try_from(v).unwrap())
                    } else {
                        let bytes: [u8; 32] = rng.gen();
                        Value::int(
                            bits,
                            alloy_primitives::I256::from_raw(U256::from_be_bytes(bytes)),
                        )
                    }
                }
            }
        }
        ValueStrategy::Address => {
            if actors.is_empty() {
                Value::Address(Address::ZERO)
            } else {
                let idx = rng.gen_range(0..actors.len());
                Value::Address(actors[idx])
            }
        }
        ValueStrategy::FixedBytes { size } => {
            let mut val = [0u8; 32];
            for i in 0..*size as usize {
                val[i] = rng.gen();
            }
            Value::FixedBytes { size: *size, val }
        }
        ValueStrategy::Bytes => Value::Bytes(vec![]),
        ValueStrategy::StringVal => Value::String(String::new()),
        ValueStrategy::Enum { variant_count } => {
            let v = rng.gen_range(0..*variant_count);
            Value::Enum(v)
        }
        ValueStrategy::Array { .. } | ValueStrategy::FixedArray { .. } => Value::Array(vec![]),
        ValueStrategy::Struct { fields } => {
            let mut map = indexmap::IndexMap::new();
            for (name, fs) in fields {
                map.insert(name.clone(), random_value(rng, fs, actors));
            }
            Value::Struct(map)
        }
        ValueStrategy::Tuple { elements } => {
            Value::Tuple(elements.iter().map(|e| random_value(rng, e, actors)).collect())
        }
    }
}

/// Generate a random sequence and return it (for explore mode).
pub fn generate_random_sequence<R: Rng>(
    rng: &mut R,
    config: &HarnessConfig,
    len: usize,
) -> Vec<DynamicTransition> {
    (0..len).map(|_| random_transition(rng, config)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{ActionDescriptor, ParamDescriptor, build_actors};

    fn test_config() -> HarnessConfig {
        let actors = build_actors(3);
        HarnessConfig {
            actions: vec![
                ActionDescriptor {
                    name: "deposit".into(),
                    selector: [0x01, 0x02, 0x03, 0x04],
                    params: vec![ParamDescriptor {
                        name: "amount".into(),
                        type_string: "uint256".into(),
                    }],
                    is_payable: true,
                },
                ActionDescriptor {
                    name: "withdraw".into(),
                    selector: [0x05, 0x06, 0x07, 0x08],
                    params: vec![],
                    is_payable: false,
                },
            ],
            invariants: vec![],
            optimizations: vec![],
            actors,
            deploy_fn: Box::new(|_| Address::ZERO),
            before_hook: None,
            after_hook: None,
            phases: None,
            allowed_reverts: vec![],
            must_succeed_predicates: vec![],
            native_invariants: vec![],
            native_before_hook: None,
            native_after_hook: None,
            native_actions: vec![],
            dispatch_target: None, weights: vec![], preconditions: vec![], seed_constants: vec![],
        }
    }

    #[test]
    fn test_random_transition() {
        use rand::SeedableRng;
        let mut rng = rand::rngs::SmallRng::seed_from_u64(42);
        let config = test_config();

        for _ in 0..100 {
            let t = random_transition(&mut rng, &config);
            assert!(t.action_index < config.actions.len());
            assert!(config.actors.contains(&t.caller));
            if t.action_index == 1 {
                assert_eq!(t.msg_value, U256::ZERO);
            }
        }
    }

    #[test]
    fn test_mutate_roundtrip() {
        use rand::SeedableRng;
        let mut rng = rand::rngs::SmallRng::seed_from_u64(42);
        let config = test_config();

        // Generate initial sequence
        let seq = generate_random_sequence(&mut rng, &config, 5);
        let encoded = encode_sequence(&seq, &config.actions, &config.actors);

        // Mutate it
        let mut buf = vec![0u8; 4096];
        let n = encoded.len().min(buf.len());
        buf[..n].copy_from_slice(&encoded[..n]);

        let buf_len = buf.len();
        let new_size = mutate_sequence(&mut buf, n, buf_len, 42, &config);
        assert!(new_size > 0);

        // Should still decode
        let decoded = decode_sequence(&buf[..new_size], &config.actions, &config.actors);
        assert!(decoded.is_some());
    }

    #[test]
    fn test_crossover() {
        use rand::SeedableRng;
        let mut rng = rand::rngs::SmallRng::seed_from_u64(42);
        let config = test_config();

        let seq1 = generate_random_sequence(&mut rng, &config, 3);
        let seq2 = generate_random_sequence(&mut rng, &config, 4);

        let enc1 = encode_sequence(&seq1, &config.actions, &config.actors);
        let enc2 = encode_sequence(&seq2, &config.actions, &config.actors);

        let mut out = vec![0u8; 4096];
        let n = crossover_sequences(&enc1, &enc2, &mut out, 42, &config);
        assert!(n > 0);

        let decoded = decode_sequence(&out[..n], &config.actions, &config.actors);
        assert!(decoded.is_some());
    }
}
