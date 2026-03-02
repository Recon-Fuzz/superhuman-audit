//! Bytecode source map parsing.
//!
//! Parses the source map string from Solc compiler output into structured entries.
//! Mirrors the TS `fastParseBytecodeSourceMapping` function.

/// A decoded source map entry, corresponding to one instruction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedSourceMapEntry {
    /// Byte offset into the source file.
    pub start: i64,
    /// Length in bytes.
    pub length: i64,
    /// Source file index (-1 for generated code).
    pub source_index: i64,
    /// Jump type: 'i' (into), 'o' (out), '-' (regular).
    pub jump: JumpType,
    /// Modifier depth (Solidity >= 0.6.0).
    pub modifier_depth: i64,
}

/// Jump type for a source map instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JumpType {
    /// Jump into a function.
    Into,
    /// Jump out of a function.
    Out,
    /// Regular instruction (no jump).
    Regular,
}

impl Default for JumpType {
    fn default() -> Self {
        JumpType::Regular
    }
}

/// Parse a Solc bytecode source mapping string into structured entries.
///
/// The source map format is semicolon-delimited entries where each entry has
/// colon-delimited fields: `start:length:sourceIndex:jump:modifierDepth`.
/// Fields may be omitted to inherit from the previous entry.
///
/// Example: `"0:100:0:-:0;100:50:0:i:0;:::o;"`
pub fn parse_bytecode_source_mapping(source_map: &str) -> Vec<DecodedSourceMapEntry> {
    if source_map.is_empty() {
        return Vec::new();
    }

    let mut result = Vec::new();
    let mut prev = DecodedSourceMapEntry {
        start: 0,
        length: 0,
        source_index: 0,
        jump: JumpType::Regular,
        modifier_depth: 0,
    };

    for entry_str in source_map.split(';') {
        if entry_str.is_empty() {
            result.push(prev.clone());
            continue;
        }

        let fields: Vec<&str> = entry_str.split(':').collect();

        let start = parse_field(fields.first().copied(), prev.start);
        let length = parse_field(fields.get(1).copied(), prev.length);
        let source_index = parse_field(fields.get(2).copied(), prev.source_index);
        let jump = fields
            .get(3)
            .and_then(|s| {
                if s.is_empty() {
                    None
                } else {
                    Some(parse_jump(s))
                }
            })
            .unwrap_or(prev.jump);
        let modifier_depth = parse_field(fields.get(4).copied(), prev.modifier_depth);

        let entry = DecodedSourceMapEntry {
            start,
            length,
            source_index,
            jump,
            modifier_depth,
        };

        prev = entry.clone();
        result.push(entry);
    }

    result
}

/// Parse a numeric field, inheriting from previous if empty.
fn parse_field(field: Option<&str>, prev: i64) -> i64 {
    match field {
        Some(s) if !s.is_empty() => s.parse().unwrap_or(prev),
        _ => prev,
    }
}

/// Parse a jump type character.
fn parse_jump(s: &str) -> JumpType {
    match s {
        "i" => JumpType::Into,
        "o" => JumpType::Out,
        _ => JumpType::Regular,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        assert!(parse_bytecode_source_mapping("").is_empty());
    }

    #[test]
    fn test_single_entry() {
        let entries = parse_bytecode_source_mapping("0:100:0:-:0");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].start, 0);
        assert_eq!(entries[0].length, 100);
        assert_eq!(entries[0].source_index, 0);
        assert_eq!(entries[0].jump, JumpType::Regular);
        assert_eq!(entries[0].modifier_depth, 0);
    }

    #[test]
    fn test_inheritance() {
        let entries = parse_bytecode_source_mapping("0:100:0:-:0;50:20:::1");
        assert_eq!(entries.len(), 2);
        // First entry
        assert_eq!(entries[0].start, 0);
        assert_eq!(entries[0].length, 100);
        // Second entry inherits source_index and jump
        assert_eq!(entries[1].start, 50);
        assert_eq!(entries[1].length, 20);
        assert_eq!(entries[1].source_index, 0); // inherited
        assert_eq!(entries[1].jump, JumpType::Regular); // inherited
        assert_eq!(entries[1].modifier_depth, 1);
    }

    #[test]
    fn test_jump_types() {
        let entries = parse_bytecode_source_mapping("0:1:0:i:0;::0:o;::0:-");
        assert_eq!(entries[0].jump, JumpType::Into);
        assert_eq!(entries[1].jump, JumpType::Out);
        assert_eq!(entries[2].jump, JumpType::Regular);
    }

    #[test]
    fn test_empty_entry() {
        let entries = parse_bytecode_source_mapping("0:100:0:-:0;;");
        assert_eq!(entries.len(), 3);
        // Empty entries inherit from previous
        assert_eq!(entries[1].start, 0);
        assert_eq!(entries[1].length, 100);
    }

    /// Port of TS srcmap.spec.ts — real-world source mapping samples.
    ///
    /// The TS test verifies that two different parsers produce identical results.
    /// Since we have a single implementation, we verify the parsed output has the
    /// expected structure and consistency (e.g., correct entry count, no panics).
    #[test]
    fn test_real_world_sample_1() {
        let sample = "29071:3352:71:-:0;;;1572:26:47;;;-1:-1:-1;;1572:26:47;1594:4;1572:26;;;29071:3352:71;;;;;;;;;;;;;;;;";
        let entries = parse_bytecode_source_mapping(sample);
        let expected_count = sample.matches(';').count() + 1;
        assert_eq!(entries.len(), expected_count);
        // First entry
        assert_eq!(entries[0].start, 29071);
        assert_eq!(entries[0].length, 3352);
        assert_eq!(entries[0].source_index, 71);
        // Entry with -1:-1:-1 (index 6)
        assert_eq!(entries[6].start, -1);
        assert_eq!(entries[6].length, -1);
        assert_eq!(entries[6].source_index, -1);
    }

    #[test]
    fn test_real_world_sample_2() {
        let sample = "8223:2087:74:-:0;;;8278:61;;;;;;;;;-1:-1:-1;8302:14:74;:30;;-1:-1:-1;;;;;;8302:30:74;8327:4;8302:30;;;8223:2087;;;;;;";
        let entries = parse_bytecode_source_mapping(sample);
        let expected_count = sample.matches(';').count() + 1;
        assert_eq!(entries.len(), expected_count);
        assert_eq!(entries[0].start, 8223);
        assert_eq!(entries[0].length, 2087);
        assert_eq!(entries[0].source_index, 74);
    }

    #[test]
    fn test_real_world_sample_3() {
        let sample = "23093:1079:71:-:0;;;1572:26:47;;;-1:-1:-1;;1572:26:47;1594:4;1572:26;;;23093:1079:71;;;;;;;;;;;;;;;;";
        let entries = parse_bytecode_source_mapping(sample);
        let expected_count = sample.matches(';').count() + 1;
        assert_eq!(entries.len(), expected_count);
        assert_eq!(entries[0].start, 23093);
        assert_eq!(entries[0].length, 1079);
    }

    #[test]
    fn test_real_world_sample_4() {
        let sample = "5343:1530:78:-:0;;;;;;;;;;;;;;;;;;;";
        let entries = parse_bytecode_source_mapping(sample);
        let expected_count = sample.matches(';').count() + 1;
        assert_eq!(entries.len(), expected_count);
        assert_eq!(entries[0].start, 5343);
        assert_eq!(entries[0].length, 1530);
        // All remaining entries should inherit from first
        for entry in &entries[1..] {
            assert_eq!(entry.start, 5343);
            assert_eq!(entry.length, 1530);
            assert_eq!(entry.source_index, 78);
        }
    }
}
