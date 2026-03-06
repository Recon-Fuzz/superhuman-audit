use alloy_primitives::{keccak256, U256, Address};
use crate::errors::{EngineResult, Revert};
use crate::value::Value;

// =============================================================================
// Selectors
// =============================================================================

/// Compute function selector from signature.
/// e.g., "transfer(address,uint256)" → first 4 bytes of keccak256
pub fn function_selector(signature: &str) -> [u8; 4] {
    let hash = keccak256(signature.as_bytes());
    let mut sel = [0u8; 4];
    sel.copy_from_slice(&hash[..4]);
    sel
}

/// Compute custom error selector (same computation as function selector).
pub fn error_selector(signature: &str) -> [u8; 4] {
    function_selector(signature)
}

/// Compute event topic0 (full 32-byte keccak256 of signature).
pub fn event_topic(signature: &str) -> [u8; 32] {
    keccak256(signature.as_bytes()).0
}

// =============================================================================
// ABI Encoding (Solidity ABI spec: head/tail with dynamic offsets)
// =============================================================================

/// Check if a Value is a dynamic type (requires head/tail encoding).
fn is_dynamic(val: &Value) -> bool {
    match val {
        Value::Bytes(_) | Value::String(_) | Value::Array(_) => true,
        // Tuples are only dynamic if any element is dynamic (matches AbiType::Tuple behavior)
        Value::Tuple(elems) => elems.iter().any(is_dynamic),
        Value::Struct(map) => map.values().any(is_dynamic),
        _ => false,
    }
}

/// ABI-encode a single static value as exactly 32 bytes (left-padded).
fn encode_head(val: &Value) -> Vec<u8> {
    match val {
        Value::Uint { val, .. } => val.to_be_bytes::<32>().to_vec(),
        Value::Int { val, .. } => val.into_raw().to_be_bytes::<32>().to_vec(),
        Value::Bool(b) => {
            let v = if *b { U256::from(1) } else { U256::ZERO };
            v.to_be_bytes::<32>().to_vec()
        }
        Value::Address(a) => {
            let mut bytes = [0u8; 32];
            bytes[12..].copy_from_slice(a.as_slice());
            bytes.to_vec()
        }
        Value::FixedBytes { val, .. } => val.to_vec(),
        Value::Enum(e) => U256::from(*e).to_be_bytes::<32>().to_vec(),
        Value::Default => vec![0u8; 32],
        // Static tuples: inline all elements
        Value::Tuple(elems) if !is_dynamic(val) => {
            let mut encoded = Vec::new();
            for elem in elems {
                encoded.extend_from_slice(&encode_head(elem));
            }
            encoded
        }
        // Static structs: inline all field values
        Value::Struct(map) if !is_dynamic(val) => {
            let mut encoded = Vec::new();
            for v in map.values() {
                encoded.extend_from_slice(&encode_head(v));
            }
            encoded
        }
        // Dynamic types should NOT be passed here — they go through encode_dynamic
        _ => vec![0u8; 32],
    }
}

/// ABI-encode a dynamic value (bytes, string, T[], or tuple with dynamic members).
/// Returns the full encoded tail data.
fn encode_dynamic(val: &Value) -> Vec<u8> {
    match val {
        Value::Bytes(data) => encode_bytes_or_string(data),
        Value::String(s) => encode_bytes_or_string(s.as_bytes()),
        Value::Array(elements) => encode_dynamic_array(elements),
        Value::Tuple(elements) => {
            // A tuple is encoded as if its components were top-level arguments.
            // If any component is dynamic, the tuple itself is dynamic.
            abi_encode(elements)
        }
        Value::Struct(map) => {
            // Struct is encoded like a tuple of its field values
            let values: Vec<Value> = map.values().cloned().collect();
            abi_encode(&values)
        }
        // Static types — shouldn't be called but handle gracefully
        _ => encode_head(val),
    }
}

/// Encode `bytes` or `string`: length (32 bytes) + data (padded to 32-byte boundary).
fn encode_bytes_or_string(data: &[u8]) -> Vec<u8> {
    let mut encoded = Vec::new();
    // Length
    encoded.extend_from_slice(&U256::from(data.len()).to_be_bytes::<32>());
    // Data
    encoded.extend_from_slice(data);
    // Padding to 32-byte boundary
    let remainder = data.len() % 32;
    if remainder != 0 {
        encoded.extend(std::iter::repeat(0u8).take(32 - remainder));
    }
    encoded
}

/// Encode a dynamic array: length (32 bytes) + encoded elements.
fn encode_dynamic_array(elements: &[Value]) -> Vec<u8> {
    let mut encoded = Vec::new();
    // Length
    encoded.extend_from_slice(&U256::from(elements.len()).to_be_bytes::<32>());
    // Elements (encoded as if they were tuple components)
    encoded.extend_from_slice(&abi_encode(elements));
    encoded
}

/// Full ABI encoding of multiple values following the Solidity ABI spec.
///
/// For each value:
/// - Static types: encoded inline as 32 bytes in the head
/// - Dynamic types: head contains a 32-byte offset pointer, tail contains the data
///
/// Layout: [head1][head2]...[headN][tail1][tail2]...[tailN]
pub fn abi_encode(values: &[Value]) -> Vec<u8> {
    if values.is_empty() {
        return Vec::new();
    }

    // Check if any value is dynamic
    let has_dynamic = values.iter().any(is_dynamic);

    if !has_dynamic {
        // Fast path: all static — just concatenate 32-byte encodings
        let mut encoded = Vec::with_capacity(values.len() * 32);
        for val in values {
            encoded.extend_from_slice(&encode_head(val));
        }
        return encoded;
    }

    // Head size: 32 bytes per dynamic value (offset pointer),
    // or actual encoded size for static values (may be >32 for static tuples/structs).
    let head_size: usize = values.iter().map(|v| {
        if is_dynamic(v) {
            32 // offset pointer
        } else {
            encode_head(v).len() // actual static encoding size
        }
    }).sum();

    // First pass: encode all tails for dynamic values
    let mut tails: Vec<Option<Vec<u8>>> = Vec::with_capacity(values.len());
    for val in values {
        if is_dynamic(val) {
            tails.push(Some(encode_dynamic(val)));
        } else {
            tails.push(None);
        }
    }

    // Second pass: compute offsets and build output
    let mut head = Vec::with_capacity(head_size);
    let mut tail = Vec::new();

    for (i, val) in values.iter().enumerate() {
        if is_dynamic(val) {
            // Head = offset to tail data (relative to start of encoding)
            let offset = head_size + tail.len();
            head.extend_from_slice(&U256::from(offset).to_be_bytes::<32>());
            // Append tail data
            tail.extend_from_slice(tails[i].as_ref().unwrap());
        } else {
            // Head = inline 32-byte encoding
            head.extend_from_slice(&encode_head(val));
        }
    }

    let mut encoded = head;
    encoded.extend(tail);
    encoded
}

/// ABI-encode with function selector prepended.
pub fn abi_encode_with_selector(selector: [u8; 4], values: &[Value]) -> Vec<u8> {
    let body = abi_encode(values);
    let mut encoded = Vec::with_capacity(4 + body.len());
    encoded.extend_from_slice(&selector);
    encoded.extend(body);
    encoded
}

/// ABI-encode with function signature string (computes selector automatically).
pub fn abi_encode_with_signature(signature: &str, values: &[Value]) -> Vec<u8> {
    let sel = function_selector(signature);
    abi_encode_with_selector(sel, values)
}

// =============================================================================
// ABI encodePacked (tight packing, no padding, no offsets)
// =============================================================================

/// Tightly pack a single value (no 32-byte padding for small types).
fn encode_packed_value(val: &Value) -> Vec<u8> {
    match val {
        Value::Uint { bits, val } => {
            let byte_len = (*bits as usize + 7) / 8;
            let full = val.to_be_bytes::<32>();
            full[32 - byte_len..].to_vec()
        }
        Value::Int { bits, val } => {
            let byte_len = (*bits as usize + 7) / 8;
            let full = val.into_raw().to_be_bytes::<32>();
            full[32 - byte_len..].to_vec()
        }
        Value::Bool(b) => vec![if *b { 1 } else { 0 }],
        Value::Address(a) => a.as_slice().to_vec(),
        Value::FixedBytes { size, val } => val[..*size as usize].to_vec(),
        Value::Bytes(data) => data.clone(),
        Value::String(s) => s.as_bytes().to_vec(),
        Value::Enum(e) => vec![*e],
        Value::Array(elements) => {
            let mut packed = Vec::new();
            for elem in elements {
                packed.extend(encode_packed_value(elem));
            }
            packed
        }
        Value::Tuple(elements) => {
            let mut packed = Vec::new();
            for elem in elements {
                packed.extend(encode_packed_value(elem));
            }
            packed
        }
        Value::Struct(map) => {
            let mut packed = Vec::new();
            for val in map.values() {
                packed.extend(encode_packed_value(val));
            }
            packed
        }
        Value::Mapping(_) | Value::Function(_) | Value::Default => vec![],
    }
}

/// ABI-encodePacked: tightly pack all values with no padding.
/// Used for keccak256(abi.encodePacked(...)) patterns.
pub fn abi_encode_packed(values: &[Value]) -> Vec<u8> {
    let mut packed = Vec::new();
    for val in values {
        packed.extend(encode_packed_value(val));
    }
    packed
}

// =============================================================================
// ABI Decoding
// =============================================================================

/// Type hint for ABI decoding — tells the decoder what type to expect.
#[derive(Debug, Clone, PartialEq)]
pub enum AbiType {
    Uint(u16),       // uint8..uint256
    Int(u16),        // int8..int256
    Bool,
    Address,
    FixedBytes(u8),  // bytes1..bytes32
    Bytes,           // dynamic bytes
    String,          // dynamic string
    Array(Box<AbiType>), // T[]
    FixedArray(Box<AbiType>, usize), // T[N]
    Tuple(Vec<AbiType>), // (T1, T2, ...)
    Function,        // function (bytes24: 20-byte address + 4-byte selector)
}

impl AbiType {
    /// Whether this type is dynamic (requires offset-based decoding).
    pub fn is_dynamic(&self) -> bool {
        match self {
            AbiType::Bytes | AbiType::String | AbiType::Array(_) => true,
            AbiType::Tuple(types) => types.iter().any(|t| t.is_dynamic()),
            AbiType::FixedArray(inner, _) => inner.is_dynamic(),
            // Function, Uint, Int, Bool, Address, FixedBytes are all static
            _ => false,
        }
    }
}

/// ABI-decode a single U256 value from 32 bytes at the given offset.
pub fn abi_decode_u256(data: &[u8], offset: usize) -> EngineResult<U256> {
    if offset + 32 > data.len() {
        return Err(Revert::error("ABI decode: insufficient data"));
    }
    let mut bytes = [0u8; 32];
    bytes.copy_from_slice(&data[offset..offset + 32]);
    Ok(U256::from_be_bytes(bytes))
}

/// ABI-decode an address from 32 bytes (right-aligned, last 20 bytes).
pub fn abi_decode_address(data: &[u8], offset: usize) -> EngineResult<Address> {
    if offset + 32 > data.len() {
        return Err(Revert::error("ABI decode: insufficient data"));
    }
    Ok(Address::from_slice(&data[offset + 12..offset + 32]))
}

/// ABI-decode a bool from 32 bytes.
pub fn abi_decode_bool(data: &[u8], offset: usize) -> EngineResult<bool> {
    let v = abi_decode_u256(data, offset)?;
    Ok(!v.is_zero())
}

/// ABI-decode dynamic bytes from the tail.
/// `offset` points to the 32-byte offset word in the head;
/// the actual data is at `base + offset_value`.
fn decode_bytes(data: &[u8], base: usize, head_offset: usize) -> EngineResult<Vec<u8>> {
    let data_offset_val = abi_decode_u256(data, head_offset)?;
    let data_start = base + data_offset_val.as_limbs()[0] as usize;

    if data_start + 32 > data.len() {
        return Err(Revert::error("ABI decode bytes: offset out of bounds"));
    }

    let length = abi_decode_u256(data, data_start)?.as_limbs()[0] as usize;
    let content_start = data_start + 32;

    if content_start + length > data.len() {
        return Err(Revert::error("ABI decode bytes: data too short"));
    }

    Ok(data[content_start..content_start + length].to_vec())
}

/// Decode a single Value from ABI-encoded data given its type.
///
/// - `data`: the full ABI-encoded buffer
/// - `base`: the base offset for resolving dynamic pointers (usually 0 for top-level)
/// - `offset`: current read position in the head
fn decode_value(data: &[u8], base: usize, offset: usize, abi_type: &AbiType) -> EngineResult<(Value, usize)> {
    match abi_type {
        AbiType::Uint(bits) => {
            let v = abi_decode_u256(data, offset)?;
            Ok((Value::uint(*bits, v), offset + 32))
        }
        AbiType::Int(bits) => {
            let v = abi_decode_u256(data, offset)?;
            Ok((Value::int(*bits, alloy_primitives::I256::from_raw(v)), offset + 32))
        }
        AbiType::Bool => {
            let b = abi_decode_bool(data, offset)?;
            Ok((Value::Bool(b), offset + 32))
        }
        AbiType::Address => {
            let addr = abi_decode_address(data, offset)?;
            Ok((Value::Address(addr), offset + 32))
        }
        AbiType::FixedBytes(size) => {
            if offset + 32 > data.len() {
                return Err(Revert::error("ABI decode: insufficient data"));
            }
            let mut val = [0u8; 32];
            val.copy_from_slice(&data[offset..offset + 32]);
            Ok((Value::FixedBytes { size: *size, val }, offset + 32))
        }
        AbiType::Bytes => {
            let bytes = decode_bytes(data, base, offset)?;
            Ok((Value::Bytes(bytes), offset + 32))
        }
        AbiType::String => {
            let bytes = decode_bytes(data, base, offset)?;
            let s = std::string::String::from_utf8_lossy(&bytes).to_string();
            Ok((Value::String(s), offset + 32))
        }
        AbiType::Array(inner_type) => {
            // Dynamic array: head has offset, tail has length + elements
            let data_offset_val = abi_decode_u256(data, offset)?;
            let data_start = base + data_offset_val.as_limbs()[0] as usize;

            let length = abi_decode_u256(data, data_start)?.as_limbs()[0] as usize;
            let elements_start = data_start + 32;

            let mut elements = Vec::with_capacity(length);
            let mut elem_offset = elements_start;
            for _ in 0..length {
                let (val, next) = decode_value(data, elements_start, elem_offset, inner_type)?;
                elements.push(val);
                elem_offset = next;
            }

            Ok((Value::Array(elements), offset + 32))
        }
        AbiType::FixedArray(inner_type, count) => {
            // Fixed array: elements are inline (or with offsets if dynamic)
            let mut elements = Vec::with_capacity(*count);
            let array_base = offset; // base for resolving inner dynamic offsets
            let mut elem_offset = offset;
            for _ in 0..*count {
                let (val, next) = decode_value(data, array_base, elem_offset, inner_type)?;
                elements.push(val);
                elem_offset = next;
            }
            Ok((Value::Array(elements), elem_offset))
        }
        AbiType::Function => {
            // function = bytes24 (20-byte address + 4-byte selector), left-aligned in 32 bytes
            if offset + 32 > data.len() {
                return Err(Revert::error("ABI decode: insufficient data"));
            }
            let mut val = [0u8; 32];
            val.copy_from_slice(&data[offset..offset + 32]);
            Ok((Value::FixedBytes { size: 24, val }, offset + 32))
        }
        AbiType::Tuple(types) => {
            if abi_type.is_dynamic() {
                // Dynamic tuple: head has offset, tail has encoded tuple
                let data_offset_val = abi_decode_u256(data, offset)?;
                let tuple_start = base + data_offset_val.as_limbs()[0] as usize;

                let mut elements = Vec::with_capacity(types.len());
                let mut elem_offset = tuple_start;
                for t in types {
                    let (val, next) = decode_value(data, tuple_start, elem_offset, t)?;
                    elements.push(val);
                    elem_offset = next;
                }
                Ok((Value::Tuple(elements), offset + 32))
            } else {
                // Static tuple: elements are inline
                let mut elements = Vec::with_capacity(types.len());
                let mut elem_offset = offset;
                for t in types {
                    let (val, next) = decode_value(data, base, elem_offset, t)?;
                    elements.push(val);
                    elem_offset = next;
                }
                Ok((Value::Tuple(elements), elem_offset))
            }
        }
    }
}

/// ABI-decode data into Values given a list of expected types.
///
/// This implements the full Solidity ABI decoding spec with head/tail,
/// dynamic offsets, nested arrays, and tuples.
pub fn abi_decode(data: &[u8], types: &[AbiType]) -> EngineResult<Vec<Value>> {
    let mut values = Vec::with_capacity(types.len());
    let mut offset = 0;
    let base = 0;

    for abi_type in types {
        let (val, next_offset) = decode_value(data, base, offset, abi_type)?;
        values.push(val);
        offset = next_offset;
    }

    Ok(values)
}

/// Convenience: decode calldata (skip first 4 bytes = selector).
pub fn abi_decode_calldata(data: &[u8], types: &[AbiType]) -> EngineResult<Vec<Value>> {
    if data.len() < 4 {
        return Err(Revert::error("calldata too short for selector"));
    }
    abi_decode(&data[4..], types)
}

/// Convenience: decode return data given a comma-separated type string.
///
/// Example: `abi_decode_returns(data, "address[],uint256[],uint256[]")`
pub fn abi_decode_returns(data: &[u8], type_list: &str) -> EngineResult<Vec<Value>> {
    let types: Vec<AbiType> = split_tuple_types(type_list)
        .iter()
        .map(|s| parse_abi_type(s.trim()).ok_or_else(|| Revert::error(format!("unknown ABI type: {}", s.trim()))))
        .collect::<EngineResult<Vec<_>>>()?;
    abi_decode(data, &types)
}

/// Decode return data into a typed result via `FromAbiValues`.
///
/// ```ignore
/// let (users, _coll, debts): (Vec<Address>, Vec<U256>, Vec<U256>) =
///     abi::decode_as(&data, "address[],uint256[],uint256[]")?;
/// ```
pub fn decode_as<T: crate::value::FromAbiValues>(data: &[u8], type_list: &str) -> EngineResult<T> {
    let values = abi_decode_returns(data, type_list)?;
    Ok(T::from_abi_values(&values))
}

/// Convenience: decode a single value from ABI data (no type needed, returns raw U256).
pub fn abi_decode_single_u256(data: &[u8], offset: usize) -> EngineResult<U256> {
    abi_decode_u256(data, offset)
}

// =============================================================================
// ABI Type Parsing (from Solidity type strings)
// =============================================================================

/// Parse a Solidity type string into an AbiType.
/// Handles: uint8..uint256, int8..int256, bool, address, bytesN, bytes, string,
/// T[], T[N], (T1,T2,...) tuples.
pub fn parse_abi_type(type_str: &str) -> Option<AbiType> {
    let s = type_str.trim();

    // Tuple: (T1,T2,...)
    if s.starts_with('(') && s.ends_with(')') {
        let inner = &s[1..s.len() - 1];
        let types = split_tuple_types(inner);
        let parsed: Option<Vec<AbiType>> = types.into_iter().map(|t| parse_abi_type(&t)).collect();
        return parsed.map(AbiType::Tuple);
    }

    // Dynamic array: T[]
    if s.ends_with("[]") {
        let inner = &s[..s.len() - 2];
        return parse_abi_type(inner).map(|t| AbiType::Array(Box::new(t)));
    }

    // Fixed array: T[N]
    if s.ends_with(']') {
        if let Some(bracket_start) = s.rfind('[') {
            let inner = &s[..bracket_start];
            let size_str = &s[bracket_start + 1..s.len() - 1];
            if let Ok(size) = size_str.parse::<usize>() {
                return parse_abi_type(inner).map(|t| AbiType::FixedArray(Box::new(t), size));
            }
        }
    }

    // Elementary types
    if s.starts_with("uint") {
        let bits_str = &s[4..];
        if bits_str.is_empty() {
            return Some(AbiType::Uint(256));
        }
        return bits_str.parse::<u16>().ok().map(AbiType::Uint);
    }
    if s.starts_with("int") {
        let bits_str = &s[3..];
        if bits_str.is_empty() {
            return Some(AbiType::Int(256));
        }
        return bits_str.parse::<u16>().ok().map(AbiType::Int);
    }
    if s.starts_with("bytes") && s.len() > 5 {
        if let Ok(size) = s[5..].parse::<u8>() {
            if size >= 1 && size <= 32 {
                return Some(AbiType::FixedBytes(size));
            }
        }
    }

    match s {
        "bool" => Some(AbiType::Bool),
        "address" | "address payable" => Some(AbiType::Address),
        "bytes" => Some(AbiType::Bytes),
        "string" => Some(AbiType::String),
        "function" => Some(AbiType::Function),
        _ => None,
    }
}

/// Split comma-separated types in a tuple, respecting nesting.
fn split_tuple_types(s: &str) -> Vec<String> {
    let mut types = Vec::new();
    let mut depth = 0;
    let mut current = String::new();

    for ch in s.chars() {
        match ch {
            '(' => {
                depth += 1;
                current.push(ch);
            }
            ')' => {
                depth -= 1;
                current.push(ch);
            }
            ',' if depth == 0 => {
                let trimmed = current.trim().to_string();
                if !trimmed.is_empty() {
                    types.push(trimmed);
                }
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    let trimmed = current.trim().to_string();
    if !trimmed.is_empty() {
        types.push(trimmed);
    }
    types
}

// =============================================================================
// Error/Revert Encoding Helpers
// =============================================================================

/// Infer an ABI type string from a runtime Value (for building error signatures).
fn infer_abi_type_string(v: &Value) -> std::string::String {
    match v {
        Value::Address(_) => "address".to_string(),
        Value::Bool(_) => "bool".to_string(),
        Value::String(_) => "string".to_string(),
        Value::Bytes(_) => "bytes".to_string(),
        Value::FixedBytes { size, .. } => format!("bytes{}", size),
        Value::Int { bits, .. } => format!("int{}", bits),
        Value::Uint { bits, .. } => format!("uint{}", bits),
        Value::Enum(_) => "uint8".to_string(),
        Value::Array(elems) => {
            let inner = elems.first()
                .map(infer_abi_type_string)
                .unwrap_or_else(|| "uint256".to_string());
            format!("{}[]", inner)
        }
        Value::Tuple(elems) => {
            let inner: Vec<std::string::String> = elems.iter().map(infer_abi_type_string).collect();
            format!("({})", inner.join(","))
        }
        Value::Struct(map) => {
            let inner: Vec<std::string::String> = map.values().map(infer_abi_type_string).collect();
            format!("({})", inner.join(","))
        }
        _ => "uint256".to_string(),
    }
}

/// Encode a custom error revert: selector + ABI-encoded args.
pub fn encode_custom_error(signature: &str, args: &[Value]) -> Revert {
    // If signature already contains '(', use it directly.
    // Otherwise, build the full signature from the error name + arg types.
    let full_sig = if signature.contains('(') {
        signature.to_string()
    } else {
        let type_strs: Vec<std::string::String> = args.iter().map(|v| infer_abi_type_string(v)).collect();
        format!("{}({})", signature, type_strs.join(","))
    };
    let sel = error_selector(&full_sig);
    let data = abi_encode(args);
    Revert::Custom {
        selector: sel.into(),
        data,
    }
}

/// Encode Error(string) revert — the standard revert(string) encoding.
pub fn encode_error_string(msg: &str) -> Vec<u8> {
    let selector = function_selector("Error(string)");
    let msg_val = Value::String(msg.to_string());
    abi_encode_with_selector(selector, &[msg_val])
}

/// Encode Panic(uint256) revert.
pub fn encode_panic(code: u8) -> Vec<u8> {
    let selector = function_selector("Panic(uint256)");
    let code_val = Value::uint(256, U256::from(code));
    abi_encode_with_selector(selector, &[code_val])
}

/// Decode an Error(string) revert message.
pub fn decode_error_string(data: &[u8]) -> Option<String> {
    if data.len() < 4 {
        return None;
    }
    let selector = &data[..4];
    let expected = function_selector("Error(string)");
    if selector != expected {
        return None;
    }
    let decoded = abi_decode(&data[4..], &[AbiType::String]).ok()?;
    if let Some(Value::String(s)) = decoded.first() {
        Some(s.clone())
    } else {
        None
    }
}

/// Decode a Panic(uint256) revert code.
pub fn decode_panic_code(data: &[u8]) -> Option<u8> {
    if data.len() < 4 {
        return None;
    }
    let selector = &data[..4];
    let expected = function_selector("Panic(uint256)");
    if selector != expected {
        return None;
    }
    let decoded = abi_decode(&data[4..], &[AbiType::Uint(256)]).ok()?;
    if let Some(Value::Uint { val, .. }) = decoded.first() {
        Some(val.as_limbs()[0] as u8)
    } else {
        None
    }
}

// =============================================================================
// Legacy convenience functions (backwards-compatible)
// =============================================================================

/// ABI-encode a single value as 32 bytes (for static types only).
/// For dynamic types, use `abi_encode(&[val])` instead.
pub fn abi_encode_value(val: &Value) -> Vec<u8> {
    encode_head(val)
}

/// ABI-encode a return value.  In Solidity, multiple return values are encoded
/// as top-level ABI elements (not wrapped in a tuple).  So if the return value
/// is a `Value::Tuple`, we unwrap it and encode its elements individually.
pub fn abi_encode_return(val: &Value) -> Vec<u8> {
    match val {
        Value::Tuple(elements) => abi_encode(elements),
        // Struct returns are ABI-encoded as a tuple of their field values
        Value::Struct(map) => abi_encode(&map.values().cloned().collect::<Vec<_>>()),
        other => abi_encode(&[other.clone()]),
    }
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use alloy_primitives::I256;

    #[test]
    fn test_function_selector() {
        let sel = function_selector("transfer(address,uint256)");
        assert_eq!(sel, [0xa9, 0x05, 0x9c, 0xbb]);
    }

    #[test]
    fn test_abi_encode_decode_u256() {
        let val = Value::uint(256, U256::from(42));
        let encoded = abi_encode(&[val]);
        assert_eq!(encoded.len(), 32);
        let decoded = abi_decode(&encoded, &[AbiType::Uint(256)]).unwrap();
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].to_u256(), U256::from(42));
    }

    #[test]
    fn test_abi_encode_address() {
        let addr = Address::from([0xAB; 20]);
        let val = Value::Address(addr);
        let encoded = abi_encode(&[val]);
        assert_eq!(encoded.len(), 32);
        let decoded = abi_decode(&encoded, &[AbiType::Address]).unwrap();
        match &decoded[0] {
            Value::Address(a) => assert_eq!(*a, addr),
            _ => panic!("expected Address"),
        }
    }

    #[test]
    fn test_abi_encode_bool() {
        let val = Value::Bool(true);
        let encoded = abi_encode(&[val]);
        let decoded = abi_decode(&encoded, &[AbiType::Bool]).unwrap();
        match &decoded[0] {
            Value::Bool(b) => assert!(*b),
            _ => panic!("expected Bool"),
        }
    }

    #[test]
    fn test_abi_encode_string() {
        let val = Value::String("hello world".to_string());
        let encoded = abi_encode(&[val]);
        // head (32 bytes offset) + tail (32 bytes length + 32 bytes padded data)
        assert_eq!(encoded.len(), 32 + 32 + 32);

        let decoded = abi_decode(&encoded, &[AbiType::String]).unwrap();
        match &decoded[0] {
            Value::String(s) => assert_eq!(s, "hello world"),
            _ => panic!("expected String, got {:?}", decoded[0]),
        }
    }

    #[test]
    fn test_abi_encode_bytes() {
        let data = vec![0xDE, 0xAD, 0xBE, 0xEF];
        let val = Value::Bytes(data.clone());
        let encoded = abi_encode(&[val]);

        let decoded = abi_decode(&encoded, &[AbiType::Bytes]).unwrap();
        match &decoded[0] {
            Value::Bytes(b) => assert_eq!(*b, data),
            _ => panic!("expected Bytes"),
        }
    }

    #[test]
    fn test_abi_encode_mixed_static_dynamic() {
        // encode(uint256, string, address)
        let values = vec![
            Value::uint(256, U256::from(42)),
            Value::String("test".to_string()),
            Value::Address(Address::from([0x11; 20])),
        ];
        let encoded = abi_encode(&values);

        let types = vec![AbiType::Uint(256), AbiType::String, AbiType::Address];
        let decoded = abi_decode(&encoded, &types).unwrap();
        assert_eq!(decoded.len(), 3);
        assert_eq!(decoded[0].to_u256(), U256::from(42));
        match &decoded[1] {
            Value::String(s) => assert_eq!(s, "test"),
            _ => panic!("expected String"),
        }
        match &decoded[2] {
            Value::Address(a) => assert_eq!(*a, Address::from([0x11; 20])),
            _ => panic!("expected Address"),
        }
    }

    #[test]
    fn test_abi_encode_dynamic_array() {
        let arr = Value::Array(vec![
            Value::uint(256, U256::from(1)),
            Value::uint(256, U256::from(2)),
            Value::uint(256, U256::from(3)),
        ]);
        let encoded = abi_encode(&[arr]);

        let types = vec![AbiType::Array(Box::new(AbiType::Uint(256)))];
        let decoded = abi_decode(&encoded, &types).unwrap();
        match &decoded[0] {
            Value::Array(elements) => {
                assert_eq!(elements.len(), 3);
                assert_eq!(elements[0].to_u256(), U256::from(1));
                assert_eq!(elements[1].to_u256(), U256::from(2));
                assert_eq!(elements[2].to_u256(), U256::from(3));
            }
            _ => panic!("expected Array"),
        }
    }

    #[test]
    fn test_abi_encode_packed() {
        // uint8(1) packed = 0x01 (1 byte)
        // address packed = 20 bytes
        let values = vec![
            Value::Uint { bits: 8, val: U256::from(1) },
            Value::Address(Address::from([0xAA; 20])),
        ];
        let packed = abi_encode_packed(&values);
        assert_eq!(packed.len(), 1 + 20); // 1 byte + 20 bytes
        assert_eq!(packed[0], 1);
        assert_eq!(&packed[1..], &[0xAA; 20]);
    }

    #[test]
    fn test_abi_encode_with_selector() {
        let sel = function_selector("transfer(address,uint256)");
        let values = vec![
            Value::Address(Address::from([0xBB; 20])),
            Value::uint(256, U256::from(1000)),
        ];
        let encoded = abi_encode_with_selector(sel, &values);
        assert_eq!(&encoded[..4], &sel);
        assert_eq!(encoded.len(), 4 + 64);
    }

    #[test]
    fn test_custom_error_encode() {
        let err = encode_custom_error(
            "InsufficientBalance(uint256,uint256)",
            &[
                Value::uint(256, U256::from(100)),
                Value::uint(256, U256::from(200)),
            ],
        );
        match err {
            Revert::Custom { selector, data } => {
                assert_eq!(selector.len(), 4);
                assert_eq!(data.len(), 64);
            }
            _ => panic!("expected Custom revert"),
        }
    }

    #[test]
    fn test_error_string_roundtrip() {
        let encoded = encode_error_string("insufficient funds");
        let decoded = decode_error_string(&encoded);
        assert_eq!(decoded, Some("insufficient funds".to_string()));
    }

    #[test]
    fn test_panic_code_roundtrip() {
        let encoded = encode_panic(0x11);
        let decoded = decode_panic_code(&encoded);
        assert_eq!(decoded, Some(0x11));
    }

    #[test]
    fn test_parse_abi_type() {
        assert_eq!(parse_abi_type("uint256"), Some(AbiType::Uint(256)));
        assert_eq!(parse_abi_type("int128"), Some(AbiType::Int(128)));
        assert_eq!(parse_abi_type("bool"), Some(AbiType::Bool));
        assert_eq!(parse_abi_type("address"), Some(AbiType::Address));
        assert_eq!(parse_abi_type("bytes32"), Some(AbiType::FixedBytes(32)));
        assert_eq!(parse_abi_type("bytes"), Some(AbiType::Bytes));
        assert_eq!(parse_abi_type("string"), Some(AbiType::String));
        assert_eq!(
            parse_abi_type("uint256[]"),
            Some(AbiType::Array(Box::new(AbiType::Uint(256))))
        );
        assert_eq!(
            parse_abi_type("address[3]"),
            Some(AbiType::FixedArray(Box::new(AbiType::Address), 3))
        );
        assert_eq!(
            parse_abi_type("(uint256,address)"),
            Some(AbiType::Tuple(vec![AbiType::Uint(256), AbiType::Address]))
        );
    }

    #[test]
    fn test_multiple_strings() {
        // encode(string, string)
        let values = vec![
            Value::String("hello".to_string()),
            Value::String("world".to_string()),
        ];
        let encoded = abi_encode(&values);

        let types = vec![AbiType::String, AbiType::String];
        let decoded = abi_decode(&encoded, &types).unwrap();
        assert_eq!(decoded.len(), 2);
        match (&decoded[0], &decoded[1]) {
            (Value::String(a), Value::String(b)) => {
                assert_eq!(a, "hello");
                assert_eq!(b, "world");
            }
            _ => panic!("expected two strings"),
        }
    }

    #[test]
    fn test_encode_signed_int() {
        let val = Value::int(256, I256::try_from(-1i64).unwrap());
        let encoded = abi_encode(&[val]);
        assert_eq!(encoded.len(), 32);
        // -1 as two's complement = all 0xFF bytes
        assert!(encoded.iter().all(|&b| b == 0xFF));

        let decoded = abi_decode(&encoded, &[AbiType::Int(256)]).unwrap();
        assert_eq!(decoded[0].to_i256(), I256::try_from(-1i64).unwrap());
    }

    #[test]
    fn test_parse_abi_type_address_payable() {
        assert_eq!(parse_abi_type("address payable"), Some(AbiType::Address));
    }

    #[test]
    fn test_parse_abi_type_function() {
        assert_eq!(parse_abi_type("function"), Some(AbiType::Function));
    }

    #[test]
    fn test_function_type_encode_decode() {
        // function = bytes24 (20-byte address + 4-byte selector)
        let mut val_bytes = [0u8; 32];
        val_bytes[..20].copy_from_slice(&[0xAB; 20]); // address
        val_bytes[20..24].copy_from_slice(&[0x01, 0x02, 0x03, 0x04]); // selector
        let val = Value::FixedBytes { size: 24, val: val_bytes };
        let encoded = abi_encode(&[val]);
        assert_eq!(encoded.len(), 32);

        let decoded = abi_decode(&encoded, &[AbiType::Function]).unwrap();
        match &decoded[0] {
            Value::FixedBytes { size, val } => {
                assert_eq!(*size, 24);
                assert_eq!(&val[..20], &[0xAB; 20]);
                assert_eq!(&val[20..24], &[0x01, 0x02, 0x03, 0x04]);
            }
            _ => panic!("expected FixedBytes"),
        }
    }

    #[test]
    fn test_function_type_not_dynamic() {
        assert!(!AbiType::Function.is_dynamic());
    }

    #[test]
    fn test_nested_array_parse() {
        // uint256[][] should parse
        let t = parse_abi_type("uint256[][]").unwrap();
        assert_eq!(t, AbiType::Array(Box::new(AbiType::Array(Box::new(AbiType::Uint(256))))));

        // uint256[3][] should parse
        let t = parse_abi_type("uint256[3][]").unwrap();
        assert_eq!(t, AbiType::Array(Box::new(AbiType::FixedArray(Box::new(AbiType::Uint(256)), 3))));
    }

    #[test]
    fn test_nested_array_encode_decode() {
        // uint256[][] — [[1,2],[3]]
        let inner1 = Value::Array(vec![
            Value::uint(256, U256::from(1)),
            Value::uint(256, U256::from(2)),
        ]);
        let inner2 = Value::Array(vec![
            Value::uint(256, U256::from(3)),
        ]);
        let outer = Value::Array(vec![inner1, inner2]);
        let encoded = abi_encode(&[outer]);

        let types = vec![AbiType::Array(Box::new(AbiType::Array(Box::new(AbiType::Uint(256)))))];
        let decoded = abi_decode(&encoded, &types).unwrap();
        match &decoded[0] {
            Value::Array(outer) => {
                assert_eq!(outer.len(), 2);
                match &outer[0] {
                    Value::Array(inner) => {
                        assert_eq!(inner.len(), 2);
                        assert_eq!(inner[0].to_u256(), U256::from(1));
                        assert_eq!(inner[1].to_u256(), U256::from(2));
                    }
                    _ => panic!("expected inner array"),
                }
                match &outer[1] {
                    Value::Array(inner) => {
                        assert_eq!(inner.len(), 1);
                        assert_eq!(inner[0].to_u256(), U256::from(3));
                    }
                    _ => panic!("expected inner array"),
                }
            }
            _ => panic!("expected outer array"),
        }
    }

    #[test]
    fn test_infer_abi_type_string() {
        assert_eq!(infer_abi_type_string(&Value::Address(Address::ZERO)), "address");
        assert_eq!(infer_abi_type_string(&Value::Bool(true)), "bool");
        assert_eq!(infer_abi_type_string(&Value::uint(128, U256::ZERO)), "uint128");
        assert_eq!(
            infer_abi_type_string(&Value::Array(vec![Value::Address(Address::ZERO)])),
            "address[]"
        );
        assert_eq!(
            infer_abi_type_string(&Value::Tuple(vec![Value::uint(256, U256::ZERO), Value::Bool(true)])),
            "(uint256,bool)"
        );
    }

    #[test]
    fn test_decode_calldata() {
        let sel = function_selector("transfer(address,uint256)");
        let values = vec![
            Value::Address(Address::from([0xCC; 20])),
            Value::uint(256, U256::from(500)),
        ];
        let calldata = abi_encode_with_selector(sel, &values);

        let types = vec![AbiType::Address, AbiType::Uint(256)];
        let decoded = abi_decode_calldata(&calldata, &types).unwrap();
        assert_eq!(decoded.len(), 2);
        match &decoded[0] {
            Value::Address(a) => assert_eq!(*a, Address::from([0xCC; 20])),
            _ => panic!("expected address"),
        }
        assert_eq!(decoded[1].to_u256(), U256::from(500));
    }

    // ═══════════════════════════════════════════════════════════════════════
    // Nested dynamic type roundtrip tests
    // ═══════════════════════════════════════════════════════════════════════

    fn assert_addr(v: &Value, expected: Address) {
        match v {
            Value::Address(a) => assert_eq!(*a, expected),
            _ => panic!("expected Address, got {:?}", v),
        }
    }
    fn assert_bytes(v: &Value, expected: &[u8]) {
        match v {
            Value::Bytes(b) => assert_eq!(b.as_slice(), expected),
            _ => panic!("expected Bytes, got {:?}", v),
        }
    }
    fn assert_string(v: &Value, expected: &str) {
        match v {
            Value::String(s) => assert_eq!(s.as_str(), expected),
            _ => panic!("expected String, got {:?}", v),
        }
    }

    #[test]
    fn test_nested_dynamic_array_of_tuples_with_bytes() {
        // (address, bytes)[] — dynamic array of tuples with dynamic field
        let values = vec![Value::Array(vec![
            Value::Tuple(vec![
                Value::Address(Address::from([0xAA; 20])),
                Value::Bytes(vec![0xDE, 0xAD]),
            ]),
            Value::Tuple(vec![
                Value::Address(Address::from([0xBB; 20])),
                Value::Bytes(vec![0xBE, 0xEF, 0xCA, 0xFE]),
            ]),
        ])];
        let types = vec![AbiType::Array(Box::new(AbiType::Tuple(vec![
            AbiType::Address,
            AbiType::Bytes,
        ])))];
        let encoded = abi_encode(&values);
        let decoded = abi_decode(&encoded, &types).unwrap();
        assert_eq!(decoded.len(), 1);
        match &decoded[0] {
            Value::Array(arr) => {
                assert_eq!(arr.len(), 2);
                match &arr[0] {
                    Value::Tuple(t) => {
                        assert_addr(&t[0], Address::from([0xAA; 20]));
                        assert_bytes(&t[1], &[0xDE, 0xAD]);
                    }
                    _ => panic!("expected tuple"),
                }
                match &arr[1] {
                    Value::Tuple(t) => {
                        assert_addr(&t[0], Address::from([0xBB; 20]));
                        assert_bytes(&t[1], &[0xBE, 0xEF, 0xCA, 0xFE]);
                    }
                    _ => panic!("expected tuple"),
                }
            }
            _ => panic!("expected array"),
        }
    }

    #[test]
    fn test_nested_array_of_tuples_with_string() {
        // (uint256, string)[] — array of tuples with dynamic field
        // Note: abi_encode always encodes Value::Array as dynamic array (with length prefix),
        // so we decode as Array (not FixedArray) for roundtrip consistency.
        let values = vec![Value::Array(vec![
            Value::Tuple(vec![
                Value::uint(256, U256::from(42)),
                Value::String("hello".to_string()),
            ]),
            Value::Tuple(vec![
                Value::uint(256, U256::from(99)),
                Value::String("world".to_string()),
            ]),
        ])];
        let types = vec![AbiType::Array(
            Box::new(AbiType::Tuple(vec![AbiType::Uint(256), AbiType::String])),
        )];
        let encoded = abi_encode(&values);
        let decoded = abi_decode(&encoded, &types).unwrap();
        assert_eq!(decoded.len(), 1);
        match &decoded[0] {
            Value::Array(arr) => {
                assert_eq!(arr.len(), 2);
                match &arr[0] {
                    Value::Tuple(t) => {
                        assert_eq!(t[0].to_u256(), U256::from(42));
                        assert_string(&t[1], "hello");
                    }
                    _ => panic!("expected tuple"),
                }
                match &arr[1] {
                    Value::Tuple(t) => {
                        assert_eq!(t[0].to_u256(), U256::from(99));
                        assert_string(&t[1], "world");
                    }
                    _ => panic!("expected tuple"),
                }
            }
            _ => panic!("expected array"),
        }
    }

    #[test]
    fn test_nested_tuple_containing_dynamic_array() {
        // (uint256, bytes[]) — tuple containing dynamic array
        let values = vec![Value::Tuple(vec![
            Value::uint(256, U256::from(123)),
            Value::Array(vec![
                Value::Bytes(vec![0x01, 0x02]),
                Value::Bytes(vec![0x03, 0x04, 0x05]),
            ]),
        ])];
        let types = vec![AbiType::Tuple(vec![
            AbiType::Uint(256),
            AbiType::Array(Box::new(AbiType::Bytes)),
        ])];
        let encoded = abi_encode(&values);
        let decoded = abi_decode(&encoded, &types).unwrap();
        assert_eq!(decoded.len(), 1);
        match &decoded[0] {
            Value::Tuple(t) => {
                assert_eq!(t[0].to_u256(), U256::from(123));
                match &t[1] {
                    Value::Array(arr) => {
                        assert_eq!(arr.len(), 2);
                        assert_bytes(&arr[0], &[0x01, 0x02]);
                        assert_bytes(&arr[1], &[0x03, 0x04, 0x05]);
                    }
                    _ => panic!("expected array"),
                }
            }
            _ => panic!("expected tuple"),
        }
    }

    #[test]
    fn test_nested_dynamic_array_of_bytes() {
        // bytes[] — dynamic array of dynamic type
        let values = vec![Value::Array(vec![
            Value::Bytes(vec![0xAA, 0xBB, 0xCC]),
            Value::Bytes(vec![]),
            Value::Bytes(vec![0xFF]),
        ])];
        let types = vec![AbiType::Array(Box::new(AbiType::Bytes))];
        let encoded = abi_encode(&values);
        let decoded = abi_decode(&encoded, &types).unwrap();
        assert_eq!(decoded.len(), 1);
        match &decoded[0] {
            Value::Array(arr) => {
                assert_eq!(arr.len(), 3);
                assert_bytes(&arr[0], &[0xAA, 0xBB, 0xCC]);
                assert_bytes(&arr[1], &[]);
                assert_bytes(&arr[2], &[0xFF]);
            }
            _ => panic!("expected array"),
        }
    }

    #[test]
    fn test_nested_tuple_in_array() {
        // ((uint256, bytes), address)[] — nested tuple in array
        let values = vec![Value::Array(vec![
            Value::Tuple(vec![
                Value::Tuple(vec![
                    Value::uint(256, U256::from(1)),
                    Value::Bytes(vec![0x11, 0x22]),
                ]),
                Value::Address(Address::from([0xAA; 20])),
            ]),
            Value::Tuple(vec![
                Value::Tuple(vec![
                    Value::uint(256, U256::from(2)),
                    Value::Bytes(vec![0x33]),
                ]),
                Value::Address(Address::from([0xBB; 20])),
            ]),
        ])];
        let types = vec![AbiType::Array(Box::new(AbiType::Tuple(vec![
            AbiType::Tuple(vec![AbiType::Uint(256), AbiType::Bytes]),
            AbiType::Address,
        ])))];
        let encoded = abi_encode(&values);
        let decoded = abi_decode(&encoded, &types).unwrap();
        assert_eq!(decoded.len(), 1);
        match &decoded[0] {
            Value::Array(arr) => {
                assert_eq!(arr.len(), 2);
                match &arr[0] {
                    Value::Tuple(outer) => {
                        match &outer[0] {
                            Value::Tuple(inner) => {
                                assert_eq!(inner[0].to_u256(), U256::from(1));
                                assert_bytes(&inner[1], &[0x11, 0x22]);
                            }
                            _ => panic!("expected inner tuple"),
                        }
                        assert_addr(&outer[1], Address::from([0xAA; 20]));
                    }
                    _ => panic!("expected outer tuple"),
                }
                match &arr[1] {
                    Value::Tuple(outer) => {
                        match &outer[0] {
                            Value::Tuple(inner) => {
                                assert_eq!(inner[0].to_u256(), U256::from(2));
                                assert_bytes(&inner[1], &[0x33]);
                            }
                            _ => panic!("expected inner tuple"),
                        }
                        assert_addr(&outer[1], Address::from([0xBB; 20]));
                    }
                    _ => panic!("expected outer tuple"),
                }
            }
            _ => panic!("expected array"),
        }
    }

    #[test]
    fn test_nested_dynamic_array_of_strings() {
        // string[] — dynamic array of strings
        let values = vec![Value::Array(vec![
            Value::String("alpha".to_string()),
            Value::String("beta".to_string()),
            Value::String("gamma".to_string()),
        ])];
        let types = vec![AbiType::Array(Box::new(AbiType::String))];
        let encoded = abi_encode(&values);
        let decoded = abi_decode(&encoded, &types).unwrap();
        assert_eq!(decoded.len(), 1);
        match &decoded[0] {
            Value::Array(arr) => {
                assert_eq!(arr.len(), 3);
                assert_string(&arr[0], "alpha");
                assert_string(&arr[1], "beta");
                assert_string(&arr[2], "gamma");
            }
            _ => panic!("expected array"),
        }
    }
}
