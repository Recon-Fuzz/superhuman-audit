use crate::config::TestMode;
use crate::harness::AuditHarness;
use crate::modes::AuditCheck;
use crate::modes::optimization::OptTracker;
use crate::report::{AuditReport, Finding, FindingKind};

use alloy_primitives::{Address, I256, U256};
use recon_transpile::runtime::{
    ActionDescriptor, DynamicTransition,
};
use recon_transpile::strategies::strategy_for_type;
use sol_sym_engine::value::Value;

use proptest::prelude::*;
use proptest::strategy::BoxedStrategy;
use proptest::test_runner::{TestRunner, Config as ProptestConfig};

use std::cell::{Cell, RefCell};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// Generate a proptest `BoxedStrategy<Value>` from a Solidity type string.
fn value_strategy_for_type(type_string: &str, actors: &[Address]) -> BoxedStrategy<Value> {
    let strat = strategy_for_type(type_string);
    value_strategy_from_desc(&strat, actors)
}

fn value_strategy_from_desc(
    strat: &recon_transpile::strategies::ValueStrategy,
    actors: &[Address],
) -> BoxedStrategy<Value> {
    use recon_transpile::strategies::ValueStrategy;

    match strat {
        ValueStrategy::Bool => any::<bool>().prop_map(Value::Bool).boxed(),
        ValueStrategy::Uint { bits } => {
            let bits = *bits;
            prop_oneof![
                1 => Just(Value::uint(bits, U256::ZERO)),
                1 => Just(Value::uint(bits, U256::from(1u64))),
                1 => Just(Value::uint(bits, if bits >= 256 { U256::MAX } else { (U256::from(1u64) << bits) - U256::from(1u64) })),
                7 => any::<u64>().prop_map(move |v| Value::uint(bits, U256::from(v))),
            ]
            .boxed()
        }
        ValueStrategy::Int { bits } => {
            let bits = *bits;
            prop_oneof![
                1 => Just(Value::int(bits, I256::ZERO)),
                1 => Just(Value::int(bits, I256::try_from(1i64).unwrap())),
                1 => Just(Value::int(bits, I256::try_from(-1i64).unwrap())),
                7 => any::<i64>().prop_map(move |v| Value::int(bits, I256::try_from(v).unwrap())),
            ]
            .boxed()
        }
        ValueStrategy::Address => {
            let actors = actors.to_vec();
            if actors.is_empty() {
                Just(Value::Address(Address::ZERO)).boxed()
            } else {
                (0..actors.len())
                    .prop_map(move |i| Value::Address(actors[i]))
                    .boxed()
            }
        }
        ValueStrategy::FixedBytes { size } => {
            let size = *size;
            any::<[u8; 32]>()
                .prop_map(move |mut val| {
                    // Zero out bytes beyond size
                    for i in size as usize..32 {
                        val[i] = 0;
                    }
                    Value::FixedBytes { size, val }
                })
                .boxed()
        }
        ValueStrategy::Bytes => Just(Value::Bytes(vec![])).boxed(),
        ValueStrategy::StringVal => Just(Value::String(String::new())).boxed(),
        ValueStrategy::Enum { variant_count } => {
            let count = *variant_count;
            (0..count).prop_map(Value::Enum).boxed()
        }
        ValueStrategy::Array { element } => {
            let inner = value_strategy_from_desc(element, actors);
            proptest::collection::vec(inner, 0..4)
                .prop_map(Value::Array)
                .boxed()
        }
        ValueStrategy::FixedArray { element, size } => {
            let inner = value_strategy_from_desc(element, actors);
            let size = *size;
            proptest::collection::vec(inner, size..=size)
                .prop_map(Value::Array)
                .boxed()
        }
        ValueStrategy::Struct { fields } => {
            let field_strats: Vec<(String, BoxedStrategy<Value>)> = fields
                .iter()
                .map(|(name, fs)| (name.clone(), value_strategy_from_desc(fs, actors)))
                .collect();
            let names: Vec<String> = field_strats.iter().map(|(n, _)| n.clone()).collect();
            let strats: Vec<BoxedStrategy<Value>> =
                field_strats.into_iter().map(|(_, s)| s).collect();
            strats
                .prop_map(move |vals| {
                    let mut map = indexmap::IndexMap::new();
                    for (name, val) in names.iter().zip(vals) {
                        let key: &'static str = Box::leak(name.clone().into_boxed_str());
                        map.insert(key, val);
                    }
                    Value::Struct(map)
                })
                .boxed()
        }
        ValueStrategy::Tuple { elements } => {
            let strats: Vec<BoxedStrategy<Value>> = elements
                .iter()
                .map(|e| value_strategy_from_desc(e, actors))
                .collect();
            strats
                .prop_map(Value::Tuple)
                .boxed()
        }
    }
}

/// Run the full audit campaign.
pub fn run_campaign(harness: AuditHarness) -> AuditReport {
    let start = Instant::now();

    let findings: Arc<Mutex<Vec<Finding>>> = Arc::new(Mutex::new(Vec::new()));
    let opt_tracker = OptTracker::new();

    let actions = harness.actions.clone();
    let actors = harness.actors.clone();
    let contracts = harness.contracts.clone();
    let seq_len = harness.config.seq_len;
    let test_mode = harness.config.test_mode;
    let checks = harness.checks;

    let mut world = harness.world;
    let initial_snapshot = world.snapshot();

    // Wrap mutable state in RefCell/Cell for Fn closure compatibility
    let world = RefCell::new(world);

    let strategy = build_sequence_strategy(&actions, &actors, seq_len);

    let mut runner = TestRunner::new(ProptestConfig {
        cases: harness.config.test_limit as u32,
        max_shrink_iters: harness.config.shrink_limit as u32,
        ..ProptestConfig::default()
    });

    let findings_ref = Arc::clone(&findings);
    let seq_count = Cell::new(0usize);
    let tx_count = Cell::new(0usize);
    let default_target = contracts.values().next().copied().unwrap_or(Address::ZERO);

    let _result = runner.run(&strategy, |sequence| {
        let mut world = world.borrow_mut();
        world.revert_to(initial_snapshot);
        seq_count.set(seq_count.get() + 1);
        let mut executed = Vec::new();

        for tx in &sequence {
            if tx.time_delta_secs > 0 {
                let ts = world.timestamp();
                world.warp(ts + U256::from(tx.time_delta_secs));
                let bn = world.block_number();
                world.roll(bn + U256::from(tx.time_delta_secs / 12 + 1));
            }

            let action = &actions[tx.action_index % actions.len()];
            let call_result = world.call(
                tx.caller,
                default_target,
                action.selector,
                tx.args.clone(),
                tx.msg_value,
            );

            if matches!(test_mode, TestMode::Assertion | TestMode::All) {
                if let Err(ref e) = call_result {
                    findings_ref.lock().unwrap().push(Finding {
                        check_name: action.name.clone(),
                        kind: FindingKind::RevertDetected,
                        message: format!("{}", e),
                        sequence: executed.clone(),
                        step: executed.len(),
                    });
                }
            }

            executed.push(tx.clone());
            tx_count.set(tx_count.get() + 1);

            // Property checks — fail on violation for shrinking
            if matches!(test_mode, TestMode::Property | TestMode::All) {
                for check in &checks {
                    if let AuditCheck::Property { name, check: f } = check {
                        if let Err(msg) = f(&*world, &contracts) {
                            findings_ref.lock().unwrap().push(Finding {
                                check_name: name.clone(),
                                kind: FindingKind::PropertyViolation,
                                message: msg.clone(),
                                sequence: executed.clone(),
                                step: executed.len() - 1,
                            });
                            return Err(proptest::test_runner::TestCaseError::Fail(
                                format!("Property '{}' violated: {}", name, msg).into(),
                            ));
                        }
                    }
                }
            }

            // Assertion checks — log but continue
            if matches!(test_mode, TestMode::Assertion | TestMode::All) {
                for check in &checks {
                    if let AuditCheck::Assertion { name, check: f } = check {
                        if let Err(msg) = f(&*world, &contracts) {
                            findings_ref.lock().unwrap().push(Finding {
                                check_name: name.clone(),
                                kind: FindingKind::AssertionFailure,
                                message: msg.clone(),
                                sequence: executed.clone(),
                                step: executed.len() - 1,
                            });
                        }
                    }
                }
            }

            // Optimization checks
            if matches!(test_mode, TestMode::Optimization | TestMode::All) {
                for check in &checks {
                    if let AuditCheck::Optimization { name, metric, direction } = check {
                        let value = metric(&*world, &contracts);
                        opt_tracker.update(name, value, *direction, &executed);
                    }
                }
            }
        }

        Ok(())
    });

    let mut report = AuditReport::default();
    report.findings = match Arc::try_unwrap(findings) {
        Ok(mutex) => mutex.into_inner().unwrap(),
        Err(arc) => arc.lock().unwrap().clone(),
    };
    report.optimizations = opt_tracker.results();
    report.total_sequences = seq_count.get();
    report.total_transitions = tx_count.get();
    report.duration_secs = start.elapsed().as_secs_f64();
    report.properties_checked = checks.iter().filter(|c| c.is_property()).count();
    report.assertions_checked = checks.iter().filter(|c| c.is_assertion()).count();

    report
}

/// Build a proptest strategy that generates sequences of DynamicTransition.
fn build_sequence_strategy(
    actions: &[ActionDescriptor],
    actors: &[Address],
    max_len: usize,
) -> BoxedStrategy<Vec<DynamicTransition>> {
    let action_count = actions.len();
    if action_count == 0 || actors.is_empty() {
        return Just(Vec::new()).boxed();
    }

    let actors = actors.to_vec();
    let actions: Vec<ActionDescriptor> = actions.to_vec();

    proptest::collection::vec(
        (0..action_count).prop_flat_map(move |action_idx| {
            let action = actions[action_idx].clone();
            let actors_inner = actors.clone();

            let param_strategies: Vec<BoxedStrategy<Value>> = action
                .params
                .iter()
                .map(|p| value_strategy_for_type(&p.type_string, &actors_inner))
                .collect();

            let args_strategy = if param_strategies.is_empty() {
                Just(Vec::new()).boxed()
            } else {
                param_strategies
                    .into_iter()
                    .collect::<Vec<_>>()
                    .prop_map(|args| args)
                    .boxed()
            };

            let time_strategy = prop_oneof![
                8 => Just(0u32),
                3 => Just(3600u32),
                2 => Just(86400u32),
                1 => Just(604800u32),
                1 => Just(2592000u32),
            ];

            let value_strategy = if action.is_payable {
                prop_oneof![
                    5 => Just(U256::ZERO),
                    3 => (1u64..1_000_000u64).prop_map(|v| U256::from(v) * U256::from(10u64).pow(U256::from(15u64))),
                    1 => Just(U256::from(10u64).pow(U256::from(18u64))),
                ].boxed()
            } else {
                Just(U256::ZERO).boxed()
            };

            (
                Just(action_idx),
                time_strategy,
                proptest::sample::select(actors_inner),
                value_strategy,
                args_strategy,
            )
                .prop_map(|(action_index, time_delta_secs, caller, msg_value, args)| {
                    DynamicTransition {
                        action_index,
                        time_delta_secs,
                        block_delta: time_delta_secs / 12 + 1,
                        caller,
                        msg_value,
                        args,
                        resolved_args: vec![],
                    }
                })
        }),
        1..=max_len,
    )
    .boxed()
}
