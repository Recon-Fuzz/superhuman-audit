//! Storage oracle: materialize/reconcile between high-level Value fields
//! and flat EVM slot-based storage.
//!
//! Assembly blocks are the **only** place where Yul sload/sstore interact with
//! storage. Before an assembly block, we serialize Value fields into the EVM
//! slot map; after assembly, we deserialize changes back. This makes sload/sstore
//! just work for any storage pattern (arrays, mappings, packed vars, structs).

use alloy_primitives::{keccak256, U256};
use rustc_hash::FxHashMap;

use crate::context::ContractStorage;
use crate::value::Value;

/// Describes how a single state variable maps to storage slots.
#[derive(Debug, Clone)]
pub struct VarSlotInfo {
    pub var_name: &'static str,
    pub type_string: String,
    /// Base slot number assigned at compile time.
    pub base_slot: U256,
    /// Byte offset within the slot (for packed variables).
    pub offset: u64,
    /// Size in bytes (for packed variables).
    pub size_bytes: u64,
    /// For struct types: sub-field layout info. Empty for non-struct types.
    pub struct_fields: Vec<VarSlotInfo>,
}

/// Per-contract storage layout, embedded at transpile time.
#[derive(Debug, Clone, Default)]
pub struct ContractStorageLayout {
    pub vars: Vec<VarSlotInfo>,
}

/// A recorded keccak256 computation so we can reverse-map derived slots.
#[derive(Debug, Clone)]
pub struct KeccakEntry {
    pub input: Vec<u8>,
    pub output: U256,
}

/// Records keccak256 computations during assembly execution.
#[derive(Debug, Clone, Default)]
pub struct KeccakLog {
    pub entries: Vec<KeccakEntry>,
}

impl KeccakLog {
    pub fn new() -> Self {
        Self { entries: Vec::new() }
    }

    pub fn record(&mut self, input: &[u8], output: U256) {
        self.entries.push(KeccakEntry {
            input: input.to_vec(),
            output,
        });
    }
}

/// Compute the byte size of a Value for storage packing purposes.
fn value_storage_bytes(v: &Value) -> u64 {
    match v {
        Value::Bool(_) => 1,
        Value::Uint { bits, .. } | Value::Int { bits, .. } => (*bits as u64 + 7) / 8,
        Value::Address(_) => 20,
        Value::Enum(_) => 1,
        Value::FixedBytes { size, .. } => *size as u64,
        _ => 32,
    }
}

/// Infer a Solidity type_string hint from a Value variant.
/// Used in the fallback path (no explicit struct_fields) so nested arrays, mappings,
/// addresses, etc. get correct type handling instead of being treated as uint256.
fn value_to_type_hint(v: &Value) -> &str {
    match v {
        Value::Bool(_) => "bool",
        Value::Uint { bits, .. } => match bits {
            8 => "uint8",
            16 => "uint16",
            24 => "uint24",
            32 => "uint32",
            40 => "uint40",
            48 => "uint48",
            56 => "uint56",
            64 => "uint64",
            72 => "uint72",
            80 => "uint80",
            88 => "uint88",
            96 => "uint96",
            104 => "uint104",
            112 => "uint112",
            120 => "uint120",
            128 => "uint128",
            136 => "uint136",
            144 => "uint144",
            152 => "uint152",
            160 => "uint160",
            168 => "uint168",
            176 => "uint176",
            184 => "uint184",
            192 => "uint192",
            200 => "uint200",
            208 => "uint208",
            216 => "uint216",
            224 => "uint224",
            232 => "uint232",
            240 => "uint240",
            248 => "uint248",
            _ => "uint256",
        },
        Value::Int { bits, .. } => match bits {
            8 => "int8",
            16 => "int16",
            24 => "int24",
            32 => "int32",
            40 => "int40",
            48 => "int48",
            56 => "int56",
            64 => "int64",
            72 => "int72",
            80 => "int80",
            88 => "int88",
            96 => "int96",
            104 => "int104",
            112 => "int112",
            120 => "int120",
            128 => "int128",
            136 => "int136",
            144 => "int144",
            152 => "int152",
            160 => "int160",
            168 => "int168",
            176 => "int176",
            184 => "int184",
            192 => "int192",
            200 => "int200",
            208 => "int208",
            216 => "int216",
            224 => "int224",
            232 => "int232",
            240 => "int240",
            248 => "int248",
            _ => "int256",
        },
        Value::Address(_) => "address",
        Value::FixedBytes { size, .. } => match size {
            1 => "bytes1",
            2 => "bytes2",
            3 => "bytes3",
            4 => "bytes4",
            5 => "bytes5",
            6 => "bytes6",
            7 => "bytes7",
            8 => "bytes8",
            9 => "bytes9",
            10 => "bytes10",
            11 => "bytes11",
            12 => "bytes12",
            13 => "bytes13",
            14 => "bytes14",
            15 => "bytes15",
            16 => "bytes16",
            17 => "bytes17",
            18 => "bytes18",
            19 => "bytes19",
            20 => "bytes20",
            21 => "bytes21",
            22 => "bytes22",
            23 => "bytes23",
            24 => "bytes24",
            25 => "bytes25",
            26 => "bytes26",
            27 => "bytes27",
            28 => "bytes28",
            29 => "bytes29",
            30 => "bytes30",
            31 => "bytes31",
            _ => "bytes32",
        },
        Value::Array(_) => "uint256[]",
        Value::Mapping(_) => "mapping(uint256 => uint256)",
        Value::Struct(_) => "struct _",
        Value::Enum(_) => "uint8",
        Value::String(_) => "string",
        Value::Bytes(_) => "bytes",
        _ => "uint256",
    }
}

/// Compute how many storage slots a struct Value occupies using Solidity packing rules.
fn compute_struct_slots(fields: &indexmap::IndexMap<&'static str, Value>) -> usize {
    let mut slots = 0usize;
    let mut offset: u64 = 0;
    for (_name, field_val) in fields.iter() {
        let size = value_storage_bytes(field_val);
        if size >= 32 {
            if offset > 0 {
                slots += 1;
                offset = 0;
            }
            slots += 1;
        } else {
            if offset + size > 32 {
                slots += 1;
                offset = 0;
            }
            offset += size;
            if offset >= 32 {
                slots += 1;
                offset = 0;
            }
        }
    }
    if offset > 0 {
        slots += 1;
    }
    slots.max(1)
}

/// Compute how many storage slots a single array element occupies.
/// Uses Solidity struct packing: small fields pack right-to-left within a slot.
fn element_storage_stride(_elem_type: &str, sample: Option<&Value>) -> usize {
    if let Some(Value::Struct(fields)) = sample {
        if !fields.is_empty() {
            return compute_struct_slots(fields);
        }
    }
    1
}

/// Compute keccak256(slot) — the base data slot for a dynamic array.
fn array_data_slot(slot: U256) -> U256 {
    let hash = keccak256(slot.to_be_bytes::<32>());
    U256::from_be_bytes(hash.0)
}

/// Compute keccak256(key . slot) — the slot for a mapping entry.
fn mapping_entry_slot(key: U256, slot: U256) -> U256 {
    let mut data = [0u8; 64];
    data[..32].copy_from_slice(&key.to_be_bytes::<32>());
    data[32..].copy_from_slice(&slot.to_be_bytes::<32>());
    let hash = keccak256(&data);
    U256::from_be_bytes(hash.0)
}

/// Snapshot of slot values written during materialization.
/// Used by reconcile to detect which slots were actually modified by the call.
pub type MaterializeSnapshot = FxHashMap<U256, U256>;

/// Serialize a single Value into the slot map at the given slot/offset.
/// Records each written (slot → value) pair into `snapshot` for dirty tracking.
fn materialize_value(
    value: &Value,
    type_string: &str,
    slot: U256,
    offset: u64,
    size_bytes: u64,
    storage: &mut ContractStorage,
    keccak_log: &mut KeccakLog,
    struct_fields: &[VarSlotInfo],
    snapshot: &mut MaterializeSnapshot,
) {
    match value {
        // Dynamic arrays: length at slot, elements at keccak256(slot) + i * stride
        Value::Array(elements) => {
            let len_val = U256::from(elements.len());
            storage.slots.insert(slot, len_val);
            snapshot.insert(slot, len_val);
            // Log the keccak for reverse lookup
            let data_base = array_data_slot(slot);
            keccak_log.record(&slot.to_be_bytes::<32>(), data_base);
            // Compute element stride: number of storage slots per element.
            // For struct elements, each field occupies at least 1 slot.
            let elem_type = element_type(type_string);
            let stride = element_storage_stride(&elem_type, elements.first());
            for (i, elem) in elements.iter().enumerate() {
                let elem_slot = data_base.wrapping_add(U256::from(i * stride));
                materialize_value(elem, &elem_type, elem_slot, 0, 32, storage, keccak_log, &[], snapshot);
            }
        }
        // Mappings: can't enumerate keys, but materialize known entries
        Value::Mapping(map) => {
            let val_type = mapping_value_type(type_string);
            for (&key, val) in map.iter() {
                let entry_slot = mapping_entry_slot(key, slot);
                keccak_log.record(
                    &{
                        let mut d = [0u8; 64];
                        d[..32].copy_from_slice(&key.to_be_bytes::<32>());
                        d[32..].copy_from_slice(&slot.to_be_bytes::<32>());
                        d
                    }[..],
                    entry_slot,
                );
                materialize_value(val, &val_type, entry_slot, 0, 32, storage, keccak_log, &[], snapshot);
            }
        }
        // Structs: recursively materialize fields at sub-slots using struct_fields layout
        Value::Struct(fields) => {
            if !struct_fields.is_empty() {
                for sf in struct_fields {
                    let field_slot = slot.wrapping_add(U256::from(sf.base_slot));
                    if let Some(field_val) = fields.get(&sf.var_name) {
                        materialize_value(field_val, &sf.type_string, field_slot, sf.offset, sf.size_bytes, storage, keccak_log, &sf.struct_fields, snapshot);
                    }
                }
            } else {
                // No explicit struct_fields — compute packing from Value types.
                // Solidity packs struct fields right-to-left within 32-byte slots.
                let mut current_slot_offset: u64 = 0;
                let mut current_slot_idx: u64 = 0;
                for (_name, field_val) in fields.iter() {
                    let size = value_storage_bytes(field_val);
                    if size >= 32 {
                        // Full-slot type: start new slot if needed
                        if current_slot_offset > 0 {
                            current_slot_idx += 1;
                            current_slot_offset = 0;
                        }
                        let field_slot = slot.wrapping_add(U256::from(current_slot_idx));
                        materialize_value(field_val, value_to_type_hint(field_val), field_slot, 0, 32, storage, keccak_log, &[], snapshot);
                        current_slot_idx += 1;
                        continue;
                    }
                    if current_slot_offset + size > 32 {
                        current_slot_idx += 1;
                        current_slot_offset = 0;
                    }
                    let field_slot = slot.wrapping_add(U256::from(current_slot_idx));
                    materialize_value(field_val, value_to_type_hint(field_val), field_slot, current_slot_offset, size, storage, keccak_log, &[], snapshot);
                    current_slot_offset += size;
                    if current_slot_offset >= 32 {
                        current_slot_idx += 1;
                        current_slot_offset = 0;
                    }
                }
            }
        }
        // Primitive types: serialize to U256 and write into slot
        _ => {
            let u = value.to_u256();
            if offset == 0 && size_bytes == 32 {
                storage.slots.insert(slot, u);
                snapshot.insert(slot, u);
            } else {
                let existing = storage.slots.get(&slot).copied().unwrap_or(U256::ZERO);
                let new_val = pack_into_slot(existing, u, offset, size_bytes);
                storage.slots.insert(slot, new_val);
                snapshot.insert(slot, new_val);
            }
        }
    }
}

/// Materialize all state variable Values into the EVM slot map.
/// Returns a snapshot of all slots written, for use with dirty-tracking reconcile.
pub fn materialize(
    layout: &ContractStorageLayout,
    fields: &[(&str, &Value)],
    storage: &mut ContractStorage,
    keccak_log: &mut KeccakLog,
) -> MaterializeSnapshot {
    let mut snapshot = MaterializeSnapshot::default();
    for info in &layout.vars {
        if let Some(&(_name, value)) = fields.iter().find(|(n, _)| *n == info.var_name) {
            materialize_value(
                value,
                &info.type_string,
                info.base_slot,
                info.offset,
                info.size_bytes,
                storage,
                keccak_log,
                &info.struct_fields,
                &mut snapshot,
            );
        }
    }
    snapshot
}

/// Check if a slot's value changed from the materialization snapshot.
/// Returns true if the slot's current storage value differs from what was materialized.
/// If the slot wasn't materialized (not in snapshot), only consider it changed if
/// storage has a non-zero value — meaning an sstore actually wrote to it.
fn slot_changed(slot: U256, storage: &ContractStorage, snapshot: Option<&MaterializeSnapshot>) -> bool {
    match snapshot {
        None => true, // No snapshot = always reconcile (backward compat)
        Some(snap) => {
            let current = storage.slots.get(&slot).copied().unwrap_or(U256::ZERO);
            match snap.get(&slot) {
                Some(&materialized) => current != materialized,
                None => !current.is_zero(), // Unmaterialized slot: only changed if non-zero in storage
            }
        }
    }
}

/// Deserialize a single Value from the slot map.
/// Returns `None` if the value is unchanged (avoids cloning).
/// When `snapshot` is provided, only reconciles fields whose storage slots actually
/// changed from the materialized values. This preserves direct Value modifications
/// made by library functions (not through sstore).
fn reconcile_value(
    type_string: &str,
    slot: U256,
    offset: u64,
    size_bytes: u64,
    storage: &ContractStorage,
    keccak_log: &KeccakLog,
    original: &Value,
    struct_fields: &[VarSlotInfo],
    snapshot: Option<&MaterializeSnapshot>,
) -> Option<Value> {
    // Dynamic arrays
    if type_string.contains("[]") {
        let length_changed = slot_changed(slot, storage, snapshot);
        let original_elems = if let Value::Array(a) = original { a } else { &Vec::new() };
        let elem_type = element_type(type_string);
        let stride = element_storage_stride(&elem_type, original_elems.first());

        if length_changed {
            // Length slot changed (e.g., sstore set new length) — full reconcile
            let len_u256 = storage.slots.get(&slot).copied().unwrap_or(U256::ZERO);
            let len = len_u256.as_limbs()[0] as usize;
            let data_base = array_data_slot(slot);
            let mut elems = Vec::with_capacity(len);
            for i in 0..len {
                let elem_slot = data_base.wrapping_add(U256::from(i * stride));
                let orig = original_elems.get(i).unwrap_or(&Value::Default);
                elems.push(reconcile_value(&elem_type, elem_slot, 0, 32, storage, keccak_log, orig, &[], snapshot).unwrap_or_else(|| orig.clone()));
            }
            return Some(Value::Array(elems));
        }

        // Length unchanged — check if any element slots were modified
        if snapshot.is_some() {
            let data_base = array_data_slot(slot);
            let mut any_elem_changed = false;
            for i in 0..original_elems.len() {
                for s in 0..stride {
                    let check_slot = data_base.wrapping_add(U256::from(i * stride + s));
                    if slot_changed(check_slot, storage, snapshot) {
                        any_elem_changed = true;
                        break;
                    }
                }
                if any_elem_changed { break; }
            }
            if any_elem_changed {
                let mut elems = Vec::with_capacity(original_elems.len());
                for i in 0..original_elems.len() {
                    let elem_slot = data_base.wrapping_add(U256::from(i * stride));
                    let orig = &original_elems[i];
                    elems.push(reconcile_value(&elem_type, elem_slot, 0, 32, storage, keccak_log, orig, &[], snapshot).unwrap_or_else(|| orig.clone()));
                }
                return Some(Value::Array(elems));
            }
            // No changes at all — keep original (no clone!)
            return None;
        }

        // No snapshot — full reconcile (backward compat)
        let len_u256 = storage.slots.get(&slot).copied().unwrap_or(U256::ZERO);
        let len = len_u256.as_limbs()[0] as usize;
        let data_base = array_data_slot(slot);
        let mut elems = Vec::with_capacity(len);
        for i in 0..len {
            let elem_slot = data_base.wrapping_add(U256::from(i * stride));
            let orig = original_elems.get(i).unwrap_or(&Value::Default);
            elems.push(reconcile_value(&elem_type, elem_slot, 0, 32, storage, keccak_log, orig, &[], snapshot).unwrap_or_else(|| orig.clone()));
        }
        return Some(Value::Array(elems));
    }

    // Mappings: use keccak log to find accessed keys
    if type_string.starts_with("mapping(") {
        let val_type = mapping_value_type(type_string);
        let slot_bytes = slot.to_be_bytes::<32>();
        // Check if any keccak log entries match this mapping slot
        let has_entries = keccak_log.entries.iter().any(|e| e.input.len() == 64 && e.input[32..] == slot_bytes);
        if !has_entries {
            return None; // No assembly access to this mapping — keep original
        }
        let mut result_map = if let Value::Mapping(m) = original {
            m.clone()
        } else {
            FxHashMap::default()
        };
        for entry in &keccak_log.entries {
            if entry.input.len() == 64 && entry.input[32..] == slot_bytes {
                let key = U256::from_be_slice(&entry.input[..32]);
                let entry_slot = entry.output;
                let orig_val = result_map.get(&key).unwrap_or(&Value::Default);
                let new_val = reconcile_value(&val_type, entry_slot, 0, 32, storage, keccak_log, orig_val, &[], snapshot).unwrap_or_else(|| orig_val.clone());
                result_map.insert(key, new_val);
            }
        }
        return Some(Value::Mapping(result_map));
    }

    // Structs: recursively reconcile each field (dirty tracking is per-field)
    if type_string.starts_with("struct ") {
        if !struct_fields.is_empty() {
            let existing_fields = if let Value::Struct(f) = original { Some(f) } else { None };
            let mut any_changed = false;
            let mut new_fields = indexmap::IndexMap::new();
            for sf in struct_fields {
                let field_slot = slot.wrapping_add(U256::from(sf.base_slot));
                let orig = existing_fields
                    .and_then(|f| f.get(&sf.var_name))
                    .unwrap_or(&Value::Default);
                match reconcile_value(
                    &sf.type_string, field_slot, sf.offset, sf.size_bytes,
                    storage, keccak_log, orig, &sf.struct_fields, snapshot,
                ) {
                    Some(new_val) => {
                        any_changed = true;
                        new_fields.insert(sf.var_name, new_val);
                    }
                    None => {
                        new_fields.insert(sf.var_name, orig.clone());
                    }
                }
            }
            return if any_changed { Some(Value::Struct(new_fields)) } else { None };
        }
        if let Value::Struct(fields) = original {
            let mut new_fields = indexmap::IndexMap::new();
            let mut current_slot_offset: u64 = 0;
            let mut current_slot_idx: u64 = 0;
            let mut any_changed = false;
            for (name, field_val) in fields.iter() {
                let size = value_storage_bytes(field_val);
                if size >= 32 {
                    if current_slot_offset > 0 {
                        current_slot_idx += 1;
                        current_slot_offset = 0;
                    }
                    let field_slot = slot.wrapping_add(U256::from(current_slot_idx));
                    match reconcile_value(value_to_type_hint(field_val), field_slot, 0, 32, storage, keccak_log, field_val, &[], snapshot) {
                        Some(new_val) => {
                            any_changed = true;
                            new_fields.insert(*name, new_val);
                        }
                        None => {
                            new_fields.insert(*name, field_val.clone());
                        }
                    }
                    current_slot_idx += 1;
                    continue;
                }
                if current_slot_offset + size > 32 {
                    current_slot_idx += 1;
                    current_slot_offset = 0;
                }
                let field_slot = slot.wrapping_add(U256::from(current_slot_idx));
                match reconcile_value(value_to_type_hint(field_val), field_slot, current_slot_offset, size, storage, keccak_log, field_val, &[], snapshot) {
                    Some(new_val) => {
                        any_changed = true;
                        new_fields.insert(*name, new_val);
                    }
                    None => {
                        new_fields.insert(*name, field_val.clone());
                    }
                }
                current_slot_offset += size;
                if current_slot_offset >= 32 {
                    current_slot_idx += 1;
                    current_slot_offset = 0;
                }
            }
            return if any_changed { Some(Value::Struct(new_fields)) } else { None };
        }
        return None;
    }

    // Primitive types: check if slot changed before reconciling
    if !slot_changed(slot, storage, snapshot) {
        return None; // Unchanged — no clone needed
    }

    let raw = if offset == 0 && size_bytes == 32 {
        storage.slots.get(&slot).copied().unwrap_or(U256::ZERO)
    } else {
        let full = storage.slots.get(&slot).copied().unwrap_or(U256::ZERO);
        unpack_from_slot(full, offset, size_bytes)
    };

    Some(match original {
        Value::Bool(_) => Value::Bool(!raw.is_zero()),
        Value::Address(_) => {
            let mut addr_bytes = [0u8; 20];
            addr_bytes.copy_from_slice(&raw.to_be_bytes::<32>()[12..]);
            Value::Address(alloy_primitives::Address::from(addr_bytes))
        }
        Value::Int { bits, .. } => Value::Int {
            bits: *bits,
            val: alloy_primitives::I256::from_raw(raw),
        },
        Value::Uint { bits, .. } => Value::Uint {
            bits: *bits,
            val: raw,
        },
        Value::Enum(_) => Value::Enum(raw.as_limbs()[0] as u8),
        Value::FixedBytes { size, .. } => {
            let mut val = [0u8; 32];
            val.copy_from_slice(&raw.to_be_bytes::<32>());
            Value::FixedBytes { size: *size, val }
        }
        _ => {
            Value::Uint { bits: 256, val: raw }
        }
    })
}

/// Reconcile all state variable Values from the EVM slot map.
/// When `snapshot` is provided, only updates fields whose storage slots were
/// actually modified (different from materialized values). This is the key to
/// correctly handling library functions that modify Values directly AND through sstore.
pub fn reconcile(
    layout: &ContractStorageLayout,
    storage: &ContractStorage,
    keccak_log: &KeccakLog,
    fields: &mut [(&str, &mut Value)],
    snapshot: Option<&MaterializeSnapshot>,
) {
    for info in &layout.vars {
        if let Some((_name, ref mut value)) = fields.iter_mut().find(|(n, _)| *n == info.var_name) {
            if let Some(new_val) = reconcile_value(
                &info.type_string,
                info.base_slot,
                info.offset,
                info.size_bytes,
                storage,
                keccak_log,
                value,
                &info.struct_fields,
                snapshot,
            ) {
                **value = new_val;
            }
            // None = unchanged, skip assignment (no clone)
        }
    }
}

/// Read a value from flat storage at a given slot, using its type_string to interpret the data.
/// This is used to reconstruct a Value from flat EVM storage for mapping entries
/// where the high-level Value is Default (data was written via assembly sload/sstore).
pub fn read_value_from_storage(
    type_string: &str,
    slot: U256,
    storage: &ContractStorage,
    keccak_log: &mut KeccakLog,
    struct_fields: &[VarSlotInfo],
) -> Value {
    // Use reconcile_value with Default as the original — it reads from storage.
    // With snapshot=None, slot_changed always returns true, so this always returns Some.
    reconcile_value(type_string, slot, 0, 32, storage, keccak_log, &Value::Default, struct_fields, None)
        .unwrap_or(Value::Default)
}

/// Compute the derived slot for a mapping entry: keccak256(key_padded ++ base_slot_padded).
/// Also records the derivation in the keccak log so reconcile can reverse-map it.
pub fn mapping_derived_slot(key: &Value, base_slot: U256, keccak_log: &mut KeccakLog) -> U256 {
    let key_u256 = key.to_u256();
    let mut input = [0u8; 64];
    input[..32].copy_from_slice(&key_u256.to_be_bytes::<32>());
    input[32..].copy_from_slice(&base_slot.to_be_bytes::<32>());
    let hash = keccak256(&input);
    let output = U256::from_be_slice(hash.as_slice());
    keccak_log.record(&input, output);
    output
}

/// Pack a value into a 32-byte storage slot at a given byte offset.
/// Solidity packs small variables from right to left (low bytes = low offset).
fn pack_into_slot(existing: U256, value: U256, offset: u64, size_bytes: u64) -> U256 {
    let bit_offset = offset * 8;
    let bit_size = size_bytes * 8;
    // Create mask for the field
    let mask = if bit_size >= 256 {
        U256::MAX
    } else {
        (U256::from(1u64) << bit_size as usize) - U256::from(1u64)
    };
    // Clear the field in existing
    let cleared = existing & !(mask << bit_offset as usize);
    // Set the field
    cleared | ((value & mask) << bit_offset as usize)
}

/// Unpack a value from a 32-byte storage slot at a given byte offset.
fn unpack_from_slot(slot_val: U256, offset: u64, size_bytes: u64) -> U256 {
    let bit_offset = offset * 8;
    let bit_size = size_bytes * 8;
    let mask = if bit_size >= 256 {
        U256::MAX
    } else {
        (U256::from(1u64) << bit_size as usize) - U256::from(1u64)
    };
    (slot_val >> bit_offset as usize) & mask
}

/// Extract element type from an array type string (e.g., "uint256[]" → "uint256").
fn element_type(type_string: &str) -> String {
    if let Some(base) = type_string.strip_suffix("[]") {
        base.to_string()
    } else if let Some(base) = type_string.strip_suffix(" storage ref[]") {
        base.to_string()
    } else {
        "uint256".to_string()
    }
}

/// Extract value type from a mapping type string (e.g., "mapping(address => uint256)" → "uint256").
fn mapping_value_type(type_string: &str) -> String {
    // Look for " => " then take everything after until closing ")"
    if let Some(idx) = type_string.find(" => ") {
        let rest = &type_string[idx + 4..];
        // Strip trailing ")"
        if let Some(stripped) = rest.strip_suffix(')') {
            return stripped.to_string();
        }
        return rest.to_string();
    }
    "uint256".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pack_unpack_slot() {
        let slot = U256::ZERO;
        // Pack a bool at offset 0 (1 byte)
        let packed = pack_into_slot(slot, U256::from(1u64), 0, 1);
        assert_eq!(unpack_from_slot(packed, 0, 1), U256::from(1u64));

        // Pack an address at offset 1 (20 bytes)
        let addr_val = U256::from(0xDEADBEEFu64);
        let packed = pack_into_slot(packed, addr_val, 1, 20);
        // Bool should still be there
        assert_eq!(unpack_from_slot(packed, 0, 1), U256::from(1u64));
        assert_eq!(unpack_from_slot(packed, 1, 20), addr_val);
    }

    #[test]
    fn test_materialize_simple() {
        let layout = ContractStorageLayout {
            vars: vec![VarSlotInfo {
                var_name: "x",
                type_string: "uint256".into(),
                base_slot: U256::from(0u64),
                offset: 0,
                size_bytes: 32,
                struct_fields: vec![],
            }],
        };
        let val = Value::Uint { bits: 256, val: U256::from(42u64) };
        let fields: Vec<(&str, &Value)> = vec![("x", &val)];
        let mut storage = ContractStorage::default();
        let mut klog = KeccakLog::new();
        materialize(&layout, &fields, &mut storage, &mut klog);
        assert_eq!(storage.slots.get(&U256::ZERO).copied(), Some(U256::from(42u64)));
    }

    #[test]
    fn test_materialize_reconcile_array() {
        let layout = ContractStorageLayout {
            vars: vec![VarSlotInfo {
                var_name: "arr",
                type_string: "uint256[]".into(),
                base_slot: U256::from(0u64),
                offset: 0,
                size_bytes: 32,
                struct_fields: vec![],
            }],
        };
        let val = Value::Array(vec![
            Value::Uint { bits: 256, val: U256::from(10u64) },
            Value::Uint { bits: 256, val: U256::from(20u64) },
            Value::Uint { bits: 256, val: U256::from(30u64) },
        ]);
        let fields: Vec<(&str, &Value)> = vec![("arr", &val)];
        let mut storage = ContractStorage::default();
        let mut klog = KeccakLog::new();
        materialize(&layout, &fields, &mut storage, &mut klog);

        // Length should be 3
        assert_eq!(storage.slots.get(&U256::ZERO).copied(), Some(U256::from(3u64)));
        // Data should be at keccak256(0) + i
        let data_base = array_data_slot(U256::ZERO);
        assert_eq!(storage.slots.get(&data_base).copied(), Some(U256::from(10u64)));
        assert_eq!(storage.slots.get(&data_base.wrapping_add(U256::from(1u64))).copied(), Some(U256::from(20u64)));
        assert_eq!(storage.slots.get(&data_base.wrapping_add(U256::from(2u64))).copied(), Some(U256::from(30u64)));

        // Now reconcile back (no snapshot = always reconcile)
        let mut val2 = val.clone();
        let mut fields_mut: Vec<(&str, &mut Value)> = vec![("arr", &mut val2)];
        reconcile(&layout, &storage, &klog, &mut fields_mut, None);
        if let Value::Array(elems) = &val2 {
            assert_eq!(elems.len(), 3);
            assert_eq!(elems[0].to_u256(), U256::from(10u64));
            assert_eq!(elems[1].to_u256(), U256::from(20u64));
            assert_eq!(elems[2].to_u256(), U256::from(30u64));
        } else {
            panic!("Expected Array");
        }
    }

    #[test]
    fn test_materialize_reconcile_array_length_change() {
        let layout = ContractStorageLayout {
            vars: vec![VarSlotInfo {
                var_name: "arr",
                type_string: "uint256[]".into(),
                base_slot: U256::from(0u64),
                offset: 0,
                size_bytes: 32,
                struct_fields: vec![],
            }],
        };
        let val = Value::Array(vec![
            Value::Uint { bits: 256, val: U256::from(10u64) },
            Value::Uint { bits: 256, val: U256::from(20u64) },
        ]);
        let fields: Vec<(&str, &Value)> = vec![("arr", &val)];
        let mut storage = ContractStorage::default();
        let mut klog = KeccakLog::new();
        let snap = materialize(&layout, &fields, &mut storage, &mut klog);

        // Simulate assembly: change length to 3 and add element
        storage.slots.insert(U256::ZERO, U256::from(3u64));
        let data_base = array_data_slot(U256::ZERO);
        storage.slots.insert(data_base.wrapping_add(U256::from(2u64)), U256::from(99u64));

        // Reconcile with snapshot — length slot changed, so array gets reconciled
        let mut val2 = val.clone();
        let mut fields_mut: Vec<(&str, &mut Value)> = vec![("arr", &mut val2)];
        reconcile(&layout, &storage, &klog, &mut fields_mut, Some(&snap));
        if let Value::Array(elems) = &val2 {
            assert_eq!(elems.len(), 3);
            assert_eq!(elems[2].to_u256(), U256::from(99u64));
        } else {
            panic!("Expected Array");
        }
    }

    #[test]
    fn test_element_type() {
        assert_eq!(element_type("uint256[]"), "uint256");
        assert_eq!(element_type("address[]"), "address");
        assert_eq!(element_type("bytes32[]"), "bytes32");
    }

    #[test]
    fn test_mapping_value_type() {
        assert_eq!(mapping_value_type("mapping(address => uint256)"), "uint256");
        assert_eq!(mapping_value_type("mapping(uint256 => bool)"), "bool");
    }

    #[test]
    fn test_packed_vars() {
        let layout = ContractStorageLayout {
            vars: vec![
                VarSlotInfo {
                    var_name: "flag",
                    type_string: "bool".into(),
                    base_slot: U256::from(0u64),
                    offset: 0,
                    size_bytes: 1,
                    struct_fields: vec![],
                },
                VarSlotInfo {
                    var_name: "count",
                    type_string: "uint8".into(),
                    base_slot: U256::from(0u64),
                    offset: 1,
                    size_bytes: 1,
                    struct_fields: vec![],
                },
            ],
        };
        let flag = Value::Bool(true);
        let count = Value::Uint { bits: 8, val: U256::from(42u64) };
        let fields: Vec<(&str, &Value)> = vec![("flag", &flag), ("count", &count)];
        let mut storage = ContractStorage::default();
        let mut klog = KeccakLog::new();
        materialize(&layout, &fields, &mut storage, &mut klog);

        let slot_val = storage.slots.get(&U256::ZERO).copied().unwrap();
        // flag at offset 0 = 1, count at offset 1 = 42
        assert_eq!(unpack_from_slot(slot_val, 0, 1), U256::from(1u64));
        assert_eq!(unpack_from_slot(slot_val, 1, 1), U256::from(42u64));

        // Reconcile
        let mut flag2 = flag.clone();
        let mut count2 = count.clone();
        let mut fields_mut: Vec<(&str, &mut Value)> = vec![("flag", &mut flag2), ("count", &mut count2)];
        reconcile(&layout, &storage, &klog, &mut fields_mut, None);
        assert!(matches!(flag2, Value::Bool(true)));
        assert_eq!(count2.to_u256(), U256::from(42u64));
    }

    #[test]
    fn test_dirty_tracking_skips_unchanged_slots() {
        // Simulate a struct with _count (slot 0) and _data (slot 1, array)
        // Library function modifies _count on Value directly (no sstore),
        // and modifies _data length via sstore. Dirty tracking should:
        // - Keep _count from Value (slot unchanged)
        // - Reconcile _data from storage (slot changed)
        let layout = ContractStorageLayout {
            vars: vec![VarSlotInfo {
                var_name: "buffer",
                type_string: "struct Test.Buffer".into(),
                base_slot: U256::ZERO,
                offset: 0,
                size_bytes: 32,
                struct_fields: vec![
                    VarSlotInfo {
                        var_name: "_count",
                        type_string: "uint256".into(),
                        base_slot: U256::ZERO,
                        offset: 0,
                        size_bytes: 32,
                        struct_fields: vec![],
                    },
                    VarSlotInfo {
                        var_name: "_data",
                        type_string: "bytes32[]".into(),
                        base_slot: U256::from(1u64),
                        offset: 0,
                        size_bytes: 32,
                        struct_fields: vec![],
                    },
                ],
            }],
        };

        // Initial: _count=0, _data=[]
        let mut buffer = Value::Struct({
            let mut m = indexmap::IndexMap::new();
            m.insert("_count", Value::Uint { bits: 256, val: U256::ZERO });
            m.insert("_data", Value::Array(vec![]));
            m
        });

        let fields: Vec<(&str, &Value)> = vec![("buffer", &buffer)];
        let mut storage = ContractStorage::default();
        let mut klog = KeccakLog::new();
        let snap = materialize(&layout, &fields, &mut storage, &mut klog);

        // Simulate: library sets _count=5 directly on Value (no sstore)
        if let Value::Struct(ref mut f) = buffer {
            f.insert("_count", Value::Uint { bits: 256, val: U256::from(5u64) });
        }

        // Simulate: assembly sets _data length to 3 via sstore at slot 1
        storage.slots.insert(U256::from(1u64), U256::from(3u64));

        // Reconcile with snapshot
        let mut fields_mut: Vec<(&str, &mut Value)> = vec![("buffer", &mut buffer)];
        reconcile(&layout, &storage, &klog, &mut fields_mut, Some(&snap));

        if let Value::Struct(f) = &buffer {
            // _count: slot 0 unchanged → kept from Value = 5
            assert_eq!(f["_count"].to_u256(), U256::from(5u64));
            // _data: slot 1 changed (0 → 3) → reconciled from storage = array of 3
            if let Value::Array(a) = &f["_data"] {
                assert_eq!(a.len(), 3);
            } else {
                panic!("Expected _data to be Array");
            }
        } else {
            panic!("Expected Struct");
        }
    }

    #[test]
    fn test_dirty_tracking_no_snapshot_reconciles_all() {
        // Without snapshot, reconcile should update everything (backward compat)
        let layout = ContractStorageLayout {
            vars: vec![VarSlotInfo {
                var_name: "x",
                type_string: "uint256".into(),
                base_slot: U256::ZERO,
                offset: 0,
                size_bytes: 32,
                struct_fields: vec![],
            }],
        };
        let mut storage = ContractStorage::default();
        let mut klog = KeccakLog::new();
        let val = Value::Uint { bits: 256, val: U256::from(10u64) };
        let fields: Vec<(&str, &Value)> = vec![("x", &val)];
        materialize(&layout, &fields, &mut storage, &mut klog);

        // Value changed directly, storage unchanged
        let mut val2 = Value::Uint { bits: 256, val: U256::from(99u64) };
        let mut fields_mut: Vec<(&str, &mut Value)> = vec![("x", &mut val2)];
        // No snapshot → always reconcile from storage → overwrites to 10
        reconcile(&layout, &storage, &klog, &mut fields_mut, None);
        assert_eq!(val2.to_u256(), U256::from(10u64));
    }
}
