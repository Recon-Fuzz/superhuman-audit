use alloy_primitives::{keccak256, Address};
use crate::context::ExecCtx;
use crate::value::Value;

/// An emitted event with topics and data.
#[derive(Debug, Clone)]
pub struct EmittedEvent {
    pub address: Address,
    /// Event signature hash (topic0) + indexed params.
    pub topics: Vec<[u8; 32]>,
    /// ABI-encoded non-indexed params.
    pub data: Vec<u8>,
    /// Human-readable event name (for logging/debugging).
    pub name: String,
    /// Decoded argument values (for test assertions and logging).
    pub args: Vec<(String, Value)>,
}

impl EmittedEvent {
    /// Format as a human-readable log line (like console.log).
    pub fn to_log_string(&self) -> String {
        let args_str: Vec<String> = self
            .args
            .iter()
            .map(|(name, val)| {
                let val_str = format_value(val);
                if name.is_empty() {
                    val_str
                } else {
                    format!("{name}: {val_str}")
                }
            })
            .collect();
        format!("emit {}({})", self.name, args_str.join(", "))
    }
}

fn format_value(v: &Value) -> String {
    match v {
        Value::Uint { val, .. } => format!("{val}"),
        Value::Int { val, .. } => format!("{val}"),
        Value::Bool(b) => format!("{b}"),
        Value::Address(a) => format!("{a}"),
        Value::String(s) => format!("\"{s}\""),
        Value::Bytes(b) => format!("0x{}", hex_encode(b)),
        Value::FixedBytes { val, size } => format!("0x{}", hex_encode(&val[..*size as usize])),
        Value::Tuple(vs) => {
            let inner: Vec<String> = vs.iter().map(format_value).collect();
            format!("({})", inner.join(", "))
        }
        Value::Array(vs) => {
            let inner: Vec<String> = vs.iter().map(format_value).collect();
            format!("[{}]", inner.join(", "))
        }
        Value::Struct(fields) => {
            let inner: Vec<String> = fields
                .iter()
                .map(|(k, v)| format!("{k}: {}", format_value(v)))
                .collect();
            format!("{{{}}}", inner.join(", "))
        }
        Value::Enum(e) => format!("{e}"),
        Value::Mapping(m) => format!("mapping({})", m.len()),
        Value::Function(_) => "<function>".to_string(),
        Value::Default => "0".to_string(),
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Compute the event selector (topic0) from event signature.
/// e.g., "Transfer(address,address,uint256)" → keccak256 hash
pub fn event_selector(signature: &str) -> [u8; 32] {
    keccak256(signature.as_bytes()).0
}

/// Emit an event, recording it in the execution context.
///
/// `indexed_values` become topics (after topic0 = selector).
/// `data_values` are ABI-encoded into the data field.
pub fn emit_event(
    ctx: &mut ExecCtx,
    name: &str,
    signature: &str,
    indexed_values: &[(&str, Value)],
    data_values: &[(&str, Value)],
) -> crate::errors::EngineResult<()> {
    if ctx.read_only {
        return Err(crate::errors::Revert::error("state modification in STATICCALL context"));
    }
    // Skip event encoding/storage when events are disabled (e.g. during fuzzing)
    if ctx.events_disabled {
        return Ok(());
    }
    let mut topics = Vec::new();

    // Topic 0: event selector
    if !signature.is_empty() {
        topics.push(event_selector(signature));
    }

    // Topics 1-3: indexed parameters
    // Dynamic types (string, bytes, arrays) are keccak256-hashed per Solidity ABI spec
    let mut args = Vec::new();
    for (param_name, val) in indexed_values {
        let bytes = match val {
            Value::String(s) => keccak256(s.as_bytes()).0,
            Value::Bytes(b) => keccak256(b.as_slice()).0,
            Value::Array(_) | Value::Struct(_) | Value::Tuple(_) => {
                let encoded = crate::abi::abi_encode(&[val.clone()]);
                keccak256(&encoded).0
            }
            _ => val.to_u256().to_be_bytes::<32>(),
        };
        topics.push(bytes);
        args.push((param_name.to_string(), val.clone()));
    }

    // Data: non-indexed parameters — full ABI encoding (handles dynamic types correctly)
    let data_vals: Vec<Value> = data_values.iter().map(|(_, v)| v.clone()).collect();
    let data = if data_vals.is_empty() {
        Vec::new()
    } else {
        crate::abi::abi_encode(&data_vals)
    };
    for (param_name, val) in data_values {
        args.push((param_name.to_string(), val.clone()));
    }

    let event = EmittedEvent {
        address: ctx.this,
        topics,
        data,
        name: name.to_string(),
        args,
    };

    // Log to stderr (acts like console.log in test/debug mode)
    #[cfg(debug_assertions)]
    eprintln!("[EVENT] {}", event.to_log_string());

    ctx.events.push(crate::context::EmittedEvent {
        address: event.address,
        topics: event.topics,
        data: event.data,
    });
    Ok(())
}

/// Emit an anonymous event (no selector topic).
pub fn emit_anonymous(
    ctx: &mut ExecCtx,
    topics: Vec<[u8; 32]>,
    data: Vec<u8>,
) -> crate::errors::EngineResult<()> {
    if ctx.read_only {
        return Err(crate::errors::Revert::error("state modification in STATICCALL context"));
    }
    if ctx.events_disabled {
        return Ok(());
    }
    ctx.events.push(crate::context::EmittedEvent {
        address: ctx.this,
        topics,
        data,
    });
    Ok(())
}

/// Get all events from context (for test assertions).
pub fn get_events(ctx: &ExecCtx) -> &[crate::context::EmittedEvent] {
    &ctx.events
}

/// Check if a specific event was emitted (by selector).
pub fn was_emitted(ctx: &ExecCtx, signature: &str) -> bool {
    let selector = event_selector(signature);
    ctx.events
        .iter()
        .any(|e| e.topics.first() == Some(&selector))
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloy_primitives::U256;


    #[test]
    fn test_event_selector() {
        // Transfer(address,address,uint256) is the standard ERC20 Transfer event
        let sel = event_selector("Transfer(address,address,uint256)");
        // Known keccak256 hash
        assert_ne!(sel, [0u8; 32]);
    }

    #[test]
    fn test_emit_event() {
        let mut ctx = ExecCtx::new();
        emit_event(
            &mut ctx,
            "Transfer",
            "Transfer(address,address,uint256)",
            &[
                ("from", Value::Address(Address::ZERO)),
                ("to", Value::Address(Address::ZERO)),
            ],
            &[("amount", Value::uint(256, U256::from(1000)))],
        )
        .unwrap();
        assert_eq!(ctx.events.len(), 1);
        assert_eq!(ctx.events[0].topics.len(), 3); // selector + 2 indexed
        assert!(was_emitted(&ctx, "Transfer(address,address,uint256)"));
        assert!(!was_emitted(&ctx, "Approval(address,address,uint256)"));
    }

    #[test]
    fn test_emitted_event_log_string() {
        let event = EmittedEvent {
            address: Address::ZERO,
            topics: vec![],
            data: vec![],
            name: "Transfer".to_string(),
            args: vec![
                ("from".to_string(), Value::Address(Address::ZERO)),
                ("amount".to_string(), Value::uint(256, U256::from(100))),
            ],
        };
        let log = event.to_log_string();
        assert!(log.contains("Transfer"));
        assert!(log.contains("from:"));
        assert!(log.contains("amount: 100"));
    }
}
