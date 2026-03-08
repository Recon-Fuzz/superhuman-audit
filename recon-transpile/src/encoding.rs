//! Binary encoding for `Vec<DynamicTransition>` ↔ `&[u8]`.
//!
//! Fixed-width per action for efficient byte-level mutation by libfuzzer.
//!
//! Action layout:
//! ```text
//! action_index: u8 | caller_index: u8 | time_delta: u16 LE (seconds) | msg_value_gwei: u32 LE | args...
//! ```

use alloy_primitives::{Address, I256, U256};
use sol_sym_engine::value::Value;

use crate::runtime::{ActionDescriptor, DynamicTransition};
use crate::strategies::ValueStrategy;

/// Header size per action (action_index + caller_index + time_delta + msg_value_gwei).
const ACTION_HEADER_SIZE: usize = 1 + 1 + 2 + 4; // 8 bytes

/// Compute the byte size for one action's arguments (excluding header).
pub fn arg_byte_size(strat: &ValueStrategy) -> usize {
    match strat {
        ValueStrategy::Bool => 1,
        ValueStrategy::Uint { bits } | ValueStrategy::Int { bits } => match *bits {
            0..=8 => 1,
            9..=16 => 2,
            17..=32 => 4,
            33..=64 => 8,
            _ => 32, // uint128..uint256 → 32 bytes
        },
        ValueStrategy::Address => 1, // index into actor pool
        ValueStrategy::FixedBytes { size } => *size as usize,
        ValueStrategy::Bytes | ValueStrategy::StringVal => 1, // length byte = 0 (skip)
        ValueStrategy::Enum { .. } => 1,
        ValueStrategy::Array { .. } | ValueStrategy::FixedArray { .. } => 1, // skip (length=0)
        ValueStrategy::Struct { fields } => fields.iter().map(|(_, s)| arg_byte_size(s)).sum(),
        ValueStrategy::Tuple { elements } => elements.iter().map(arg_byte_size).sum(),
    }
}

/// Compute the total byte size for one action (header + args).
pub fn action_byte_size(action: &ActionDescriptor) -> usize {
    let args_size: usize = action
        .params
        .iter()
        .map(|p| {
            let strat = crate::strategies::strategy_for_type(&p.type_string);
            arg_byte_size(&strat)
        })
        .sum();
    ACTION_HEADER_SIZE + args_size
}

/// Encode a sequence of transitions into bytes.
pub fn encode_sequence(
    transitions: &[DynamicTransition],
    actions: &[ActionDescriptor],
    actors: &[Address],
) -> Vec<u8> {
    let mut out = Vec::new();
    for t in transitions {
        // Skip native actions (index >= actions.len()) — they can't be encoded
        if t.action_index >= actions.len() {
            continue;
        }

        out.push(t.action_index as u8);

        // Caller → index into actor pool (or 0 if not found)
        let caller_idx = actors
            .iter()
            .position(|a| a == &t.caller)
            .unwrap_or(0) as u8;
        out.push(caller_idx);

        // Time delta as u16 LE (capped at u16::MAX)
        let time_delta = (t.time_delta_secs).min(u16::MAX as u32) as u16;
        out.extend_from_slice(&time_delta.to_le_bytes());

        // Msg value in gwei (u32 LE)
        let gwei = t.msg_value / U256::from(1_000_000_000u64);
        let gwei_u32 = if gwei > U256::from(u32::MAX) {
            u32::MAX
        } else {
            gwei.to::<u64>() as u32
        };
        out.extend_from_slice(&gwei_u32.to_le_bytes());

        // Args
        let action = &actions[t.action_index];
        for (i, param) in action.params.iter().enumerate() {
            let strat = crate::strategies::strategy_for_type(&param.type_string);
            let val = t.args.get(i).cloned().unwrap_or(Value::Default);
            value_to_bytes(&val, &strat, actors, &mut out);
        }
    }
    out
}

/// Decode a byte slice into a sequence of transitions. Returns None on invalid data.
pub fn decode_sequence(
    data: &[u8],
    actions: &[ActionDescriptor],
    actors: &[Address],
) -> Option<Vec<DynamicTransition>> {
    if actions.is_empty() || actors.is_empty() || data.is_empty() {
        return None;
    }

    let mut cursor = data;
    let mut transitions = Vec::new();

    while cursor.len() >= ACTION_HEADER_SIZE {
        let action_index = cursor[0] as usize % actions.len();
        let caller_index = cursor[1] as usize % actors.len();
        let time_delta = u16::from_le_bytes([cursor[2], cursor[3]]) as u32;
        let msg_value_gwei = u32::from_le_bytes([cursor[4], cursor[5], cursor[6], cursor[7]]);
        cursor = &cursor[ACTION_HEADER_SIZE..];

        let action = &actions[action_index];
        let caller = actors[caller_index];
        let msg_value = if action.is_payable {
            U256::from(msg_value_gwei) * U256::from(1_000_000_000u64)
        } else {
            U256::ZERO
        };

        let mut args = Vec::new();
        for param in &action.params {
            let strat = crate::strategies::strategy_for_type(&param.type_string);
            match value_from_bytes(&mut cursor, &strat, actors) {
                Some(val) => args.push(val),
                None => {
                    // Not enough bytes for this arg — use default
                    args.push(default_value(&strat));
                }
            }
        }

        transitions.push(DynamicTransition {
            action_index,
            time_delta_secs: time_delta,
            caller,
            msg_value,
            args,
        });
    }

    if transitions.is_empty() {
        None
    } else {
        Some(transitions)
    }
}

/// Decode a single value from bytes.
pub fn value_from_bytes(
    cursor: &mut &[u8],
    strat: &ValueStrategy,
    actors: &[Address],
) -> Option<Value> {
    match strat {
        ValueStrategy::Bool => {
            if cursor.is_empty() {
                return None;
            }
            let v = cursor[0] & 1 != 0;
            *cursor = &cursor[1..];
            Some(Value::Bool(v))
        }
        ValueStrategy::Uint { bits } => {
            let bits = *bits;
            let n = byte_width(bits);
            if cursor.len() < n {
                return None;
            }
            let val = read_uint(&cursor[..n], bits);
            *cursor = &cursor[n..];
            Some(Value::uint(bits, val))
        }
        ValueStrategy::Int { bits } => {
            let bits = *bits;
            let n = byte_width(bits);
            if cursor.len() < n {
                return None;
            }
            let raw = read_uint(&cursor[..n], bits);
            *cursor = &cursor[n..];
            // Interpret as two's complement
            let ival = I256::from_raw(raw);
            Some(Value::int(bits, ival))
        }
        ValueStrategy::Address => {
            if cursor.is_empty() || actors.is_empty() {
                return None;
            }
            let idx = cursor[0] as usize % actors.len();
            *cursor = &cursor[1..];
            Some(Value::Address(actors[idx]))
        }
        ValueStrategy::FixedBytes { size } => {
            let sz = *size as usize;
            if cursor.len() < sz {
                return None;
            }
            let mut val = [0u8; 32];
            val[..sz].copy_from_slice(&cursor[..sz]);
            *cursor = &cursor[sz..];
            Some(Value::FixedBytes { size: *size, val })
        }
        ValueStrategy::Bytes | ValueStrategy::StringVal => {
            // Skip — consume 1 byte, return empty
            if cursor.is_empty() {
                return None;
            }
            *cursor = &cursor[1..];
            if matches!(strat, ValueStrategy::StringVal) {
                Some(Value::String(String::new()))
            } else {
                Some(Value::Bytes(vec![]))
            }
        }
        ValueStrategy::Enum { variant_count } => {
            if cursor.is_empty() {
                return None;
            }
            let v = cursor[0] % variant_count;
            *cursor = &cursor[1..];
            Some(Value::Enum(v))
        }
        ValueStrategy::Array { .. } | ValueStrategy::FixedArray { .. } => {
            // Skip — consume 1 byte, return empty array
            if cursor.is_empty() {
                return None;
            }
            *cursor = &cursor[1..];
            Some(Value::Array(vec![]))
        }
        ValueStrategy::Struct { fields } => {
            let mut map = indexmap::IndexMap::new();
            for (name, field_strat) in fields {
                let val = value_from_bytes(cursor, field_strat, actors)
                    .unwrap_or_else(|| default_value(field_strat));
                map.insert(name.clone(), val);
            }
            Some(Value::Struct(map))
        }
        ValueStrategy::Tuple { elements } => {
            let mut vals = Vec::new();
            for elem_strat in elements {
                let val = value_from_bytes(cursor, elem_strat, actors)
                    .unwrap_or_else(|| default_value(elem_strat));
                vals.push(val);
            }
            Some(Value::Tuple(vals))
        }
    }
}

/// Encode a single value to bytes.
pub fn value_to_bytes(
    val: &Value,
    strat: &ValueStrategy,
    actors: &[Address],
    out: &mut Vec<u8>,
) {
    match strat {
        ValueStrategy::Bool => {
            let b = match val {
                Value::Bool(b) => *b,
                _ => false,
            };
            out.push(if b { 1 } else { 0 });
        }
        ValueStrategy::Uint { bits } => {
            let n = byte_width(*bits);
            let raw = match val {
                Value::Uint { val, .. } => *val,
                _ => U256::ZERO,
            };
            write_uint(raw, n, out);
        }
        ValueStrategy::Int { bits } => {
            let n = byte_width(*bits);
            let raw = match val {
                Value::Int { val, .. } => val.into_raw(),
                _ => U256::ZERO,
            };
            write_uint(raw, n, out);
        }
        ValueStrategy::Address => {
            let addr = match val {
                Value::Address(a) => *a,
                _ => Address::ZERO,
            };
            let idx = actors.iter().position(|a| a == &addr).unwrap_or(0) as u8;
            out.push(idx);
        }
        ValueStrategy::FixedBytes { size } => {
            let sz = *size as usize;
            match val {
                Value::FixedBytes { val, .. } => out.extend_from_slice(&val[..sz]),
                _ => out.extend_from_slice(&vec![0u8; sz]),
            }
        }
        ValueStrategy::Bytes | ValueStrategy::StringVal => {
            out.push(0); // length = 0
        }
        ValueStrategy::Enum { .. } => {
            let v = match val {
                Value::Enum(e) => *e,
                _ => 0,
            };
            out.push(v);
        }
        ValueStrategy::Array { .. } | ValueStrategy::FixedArray { .. } => {
            out.push(0); // empty
        }
        ValueStrategy::Struct { fields } => {
            for (name, field_strat) in fields {
                let field_val = match val {
                    Value::Struct(m) => m.get(name).cloned().unwrap_or(Value::Default),
                    _ => Value::Default,
                };
                value_to_bytes(&field_val, field_strat, actors, out);
            }
        }
        ValueStrategy::Tuple { elements } => {
            for (i, elem_strat) in elements.iter().enumerate() {
                let elem_val = match val {
                    Value::Tuple(v) => v.get(i).cloned().unwrap_or(Value::Default),
                    _ => Value::Default,
                };
                value_to_bytes(&elem_val, elem_strat, actors, out);
            }
        }
    }
}

/// Get the byte width for a given bit width.
fn byte_width(bits: u16) -> usize {
    match bits {
        0..=8 => 1,
        9..=16 => 2,
        17..=32 => 4,
        33..=64 => 8,
        _ => 32,
    }
}

/// Read a U256 from `n` bytes (little-endian).
fn read_uint(bytes: &[u8], bits: u16) -> U256 {
    match bytes.len() {
        1 => U256::from(bytes[0]),
        2 => U256::from(u16::from_le_bytes([bytes[0], bytes[1]])),
        4 => U256::from(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
        8 => U256::from(u64::from_le_bytes(bytes[..8].try_into().unwrap())),
        32 => {
            // LE → BE for U256
            let mut be = [0u8; 32];
            for (i, b) in bytes.iter().enumerate() {
                be[31 - i] = *b;
            }
            let raw = U256::from_be_bytes(be);
            // Mask to actual bit width
            if bits < 256 {
                let mask = (U256::from(1u64) << bits) - U256::from(1u64);
                raw & mask
            } else {
                raw
            }
        }
        _ => U256::ZERO,
    }
}

/// Write a U256 to `n` bytes (little-endian).
fn write_uint(val: U256, n: usize, out: &mut Vec<u8>) {
    match n {
        1 => out.push(val.byte(0)),
        2 => out.extend_from_slice(&(val.to::<u64>() as u16).to_le_bytes()),
        4 => out.extend_from_slice(&(val.to::<u64>() as u32).to_le_bytes()),
        8 => out.extend_from_slice(&val.to::<u64>().to_le_bytes()),
        32 => {
            let be = val.to_be_bytes::<32>();
            // BE → LE
            for i in (0..32).rev() {
                out.push(be[i]);
            }
        }
        _ => {}
    }
}

/// Default value for a strategy (used when not enough bytes).
fn default_value(strat: &ValueStrategy) -> Value {
    match strat {
        ValueStrategy::Bool => Value::Bool(false),
        ValueStrategy::Uint { bits } => Value::uint(*bits, U256::ZERO),
        ValueStrategy::Int { bits } => Value::int(*bits, I256::ZERO),
        ValueStrategy::Address => Value::Address(Address::ZERO),
        ValueStrategy::FixedBytes { size } => Value::FixedBytes {
            size: *size,
            val: [0u8; 32],
        },
        ValueStrategy::Bytes => Value::Bytes(vec![]),
        ValueStrategy::StringVal => Value::String(String::new()),
        ValueStrategy::Enum { .. } => Value::Enum(0),
        ValueStrategy::Array { .. } | ValueStrategy::FixedArray { .. } => Value::Array(vec![]),
        ValueStrategy::Struct { fields } => {
            let mut map = indexmap::IndexMap::new();
            for (name, fs) in fields {
                map.insert(name.clone(), default_value(fs));
            }
            Value::Struct(map)
        }
        ValueStrategy::Tuple { elements } => {
            Value::Tuple(elements.iter().map(default_value).collect())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{ActionDescriptor, ParamDescriptor};

    fn test_actions() -> Vec<ActionDescriptor> {
        vec![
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
        ]
    }

    fn test_actors() -> Vec<Address> {
        crate::runtime::build_actors(3)
    }

    #[test]
    fn test_roundtrip_empty_args() {
        let actors = test_actors();
        let actions = test_actions();
        let transitions = vec![DynamicTransition {
            action_index: 1, // withdraw (no args)
            time_delta_secs: 100,
            caller: actors[1],
            msg_value: U256::ZERO,
            args: vec![],
        }];

        let encoded = encode_sequence(&transitions, &actions, &actors);
        let decoded = decode_sequence(&encoded, &actions, &actors).unwrap();

        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].action_index, 1);
        assert_eq!(decoded[0].time_delta_secs, 100);
        assert_eq!(decoded[0].caller, actors[1]);
        assert_eq!(decoded[0].msg_value, U256::ZERO);
        assert!(decoded[0].args.is_empty());
    }

    #[test]
    fn test_roundtrip_uint256() {
        let actors = test_actors();
        let actions = test_actions();
        let val = U256::from(42u64);
        let transitions = vec![DynamicTransition {
            action_index: 0, // deposit(uint256)
            time_delta_secs: 0,
            caller: actors[0],
            msg_value: U256::from(1_000_000_000u64), // 1 gwei
            args: vec![Value::uint(256, val)],
        }];

        let encoded = encode_sequence(&transitions, &actions, &actors);
        let decoded = decode_sequence(&encoded, &actions, &actors).unwrap();

        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].action_index, 0);
        match &decoded[0].args[0] {
            Value::Uint { val: v, .. } => assert_eq!(*v, val),
            other => panic!("expected Uint, got {:?}", other),
        }
    }

    #[test]
    fn test_roundtrip_multi_action() {
        let actors = test_actors();
        let actions = test_actions();
        let transitions = vec![
            DynamicTransition {
                action_index: 0,
                time_delta_secs: 3600,
                caller: actors[0],
                msg_value: U256::from(5_000_000_000u64) * U256::from(1_000_000_000u64),
                args: vec![Value::uint(256, U256::from(1000u64))],
            },
            DynamicTransition {
                action_index: 1,
                time_delta_secs: 0,
                caller: actors[2],
                msg_value: U256::ZERO,
                args: vec![],
            },
        ];

        let encoded = encode_sequence(&transitions, &actions, &actors);
        let decoded = decode_sequence(&encoded, &actions, &actors).unwrap();

        assert_eq!(decoded.len(), 2);
        assert_eq!(decoded[0].action_index, 0);
        assert_eq!(decoded[0].time_delta_secs, 3600);
        assert_eq!(decoded[0].caller, actors[0]);
        assert_eq!(decoded[1].action_index, 1);
        assert_eq!(decoded[1].caller, actors[2]);
    }

    #[test]
    fn test_decode_empty() {
        let actions = test_actions();
        let actors = test_actors();
        assert!(decode_sequence(&[], &actions, &actors).is_none());
    }

    #[test]
    fn test_action_byte_size_no_params() {
        let action = ActionDescriptor {
            name: "noop".into(),
            selector: [0; 4],
            params: vec![],
            is_payable: false,
        };
        assert_eq!(action_byte_size(&action), ACTION_HEADER_SIZE);
    }

    #[test]
    fn test_action_byte_size_uint256() {
        let action = ActionDescriptor {
            name: "deposit".into(),
            selector: [0; 4],
            params: vec![ParamDescriptor {
                name: "amount".into(),
                type_string: "uint256".into(),
            }],
            is_payable: false,
        };
        assert_eq!(action_byte_size(&action), ACTION_HEADER_SIZE + 32);
    }

    #[test]
    fn test_bool_roundtrip() {
        let actors = test_actors();
        let strat = ValueStrategy::Bool;
        let val = Value::Bool(true);
        let mut buf = Vec::new();
        value_to_bytes(&val, &strat, &actors, &mut buf);
        assert_eq!(buf.len(), 1);
        let mut cursor = buf.as_slice();
        let decoded = value_from_bytes(&mut cursor, &strat, &actors).unwrap();
        match decoded {
            Value::Bool(v) => assert!(v),
            _ => panic!("wrong type"),
        }
    }

    #[test]
    fn test_uint8_roundtrip() {
        let actors = test_actors();
        let strat = ValueStrategy::Uint { bits: 8 };
        let val = Value::uint(8, U256::from(200u8));
        let mut buf = Vec::new();
        value_to_bytes(&val, &strat, &actors, &mut buf);
        assert_eq!(buf.len(), 1);
        let mut cursor = buf.as_slice();
        let decoded = value_from_bytes(&mut cursor, &strat, &actors).unwrap();
        match decoded {
            Value::Uint { val: v, .. } => assert_eq!(v, U256::from(200u8)),
            _ => panic!("wrong type"),
        }
    }

    #[test]
    fn test_address_roundtrip() {
        let actors = test_actors();
        let strat = ValueStrategy::Address;
        let val = Value::Address(actors[2]);
        let mut buf = Vec::new();
        value_to_bytes(&val, &strat, &actors, &mut buf);
        assert_eq!(buf.len(), 1);
        let mut cursor = buf.as_slice();
        let decoded = value_from_bytes(&mut cursor, &strat, &actors).unwrap();
        match decoded {
            Value::Address(a) => assert_eq!(a, actors[2]),
            _ => panic!("wrong type"),
        }
    }
}
