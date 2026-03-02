/// Parsed source location from the `src` field of AST nodes.
/// Format: "offset:length:sourceIndex"
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SourceLocation {
    /// Byte offset in the source string.
    pub offset: usize,
    /// Length of the source fragment in bytes.
    pub length: usize,
    /// Index of the source file.
    pub source_index: i32,
}

impl SourceLocation {
    /// Parse a source location from a "offset:length:sourceIndex" string.
    pub fn parse(src: &str) -> Option<SourceLocation> {
        let parts: Vec<&str> = src.split(':').collect();
        if parts.len() != 3 {
            return None;
        }
        Some(SourceLocation {
            offset: parts[0].parse().ok()?,
            length: parts[1].parse().ok()?,
            source_index: parts[2].parse().ok()?,
        })
    }
}

impl std::fmt::Display for SourceLocation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}:{}", self.offset, self.length, self.source_index)
    }
}

/// A location with file name information (for error reporting).
#[derive(Debug, Clone)]
pub struct Location {
    /// Source file name/path.
    pub file_name: String,
    /// Raw source mapping string.
    pub src: String,
}

impl Location {
    pub fn new(file_name: String, src: String) -> Self {
        Self { file_name, src }
    }

    /// Parse the source location.
    pub fn source_location(&self) -> Option<SourceLocation> {
        SourceLocation::parse(&self.src)
    }
}

/// Line and column position in source code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub line: usize,
    pub column: usize,
}

/// Start and end coordinates in source code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coordinates {
    pub start: Point,
    pub end: Point,
}

/// Convert a byte offset to a line/column position in source text.
pub fn offset_to_line_column(source: &str, offset: usize) -> Point {
    let mut line = 1;
    let mut column = 0;
    for (i, ch) in source.char_indices() {
        if i >= offset {
            break;
        }
        if ch == '\n' {
            line += 1;
            column = 0;
        } else {
            column += 1;
        }
    }
    Point { line, column }
}

/// Get line/column coordinates for a source location.
pub fn get_coordinates(source: &str, loc: &SourceLocation) -> Coordinates {
    Coordinates {
        start: offset_to_line_column(source, loc.offset),
        end: offset_to_line_column(source, loc.offset + loc.length),
    }
}

/// Extract the source fragment corresponding to a source location.
pub fn extract_source_fragment<'a>(source: &'a [u8], loc: &SourceLocation) -> &'a [u8] {
    let end = (loc.offset + loc.length).min(source.len());
    let start = loc.offset.min(end);
    &source[start..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Port of TS `Location` constructor test from location.spec.ts
    #[test]
    fn test_location_constructor() {
        let location = Location::new("path/to/file.sol".to_string(), "1:2:0".to_string());
        assert_eq!(location.file_name, "path/to/file.sol");
        assert_eq!(location.src, "1:2:0");
    }

    /// Port of TS `SourceLocation::parse` tests
    #[test]
    fn test_source_location_parse() {
        let loc = SourceLocation::parse("0:26:0").unwrap();
        assert_eq!(loc.offset, 0);
        assert_eq!(loc.length, 26);
        assert_eq!(loc.source_index, 0);

        let loc = SourceLocation::parse("4:22:0").unwrap();
        assert_eq!(loc.offset, 4);
        assert_eq!(loc.length, 22);
        assert_eq!(loc.source_index, 0);

        assert!(SourceLocation::parse("invalid").is_none());
        assert!(SourceLocation::parse("1:2").is_none());
    }

    /// Port of TS `getCoordinates()` tests from location.spec.ts
    #[test]
    fn test_get_coordinates() {
        let source = "pragma solidity 0.5.0;\n\ncontract Test {\n    uint a = 1;\n}\n";

        // "0:0:0" → start(1,0), end(1,0)
        let loc = SourceLocation::parse("0:0:0").unwrap();
        let coords = get_coordinates(source, &loc);
        assert_eq!(coords.start, Point { line: 1, column: 0 });
        assert_eq!(coords.end, Point { line: 1, column: 0 });

        // "0:59:0" → start(1,0), end(6,0) — full file
        let loc = SourceLocation::parse("0:59:0").unwrap();
        let coords = get_coordinates(source, &loc);
        assert_eq!(coords.start, Point { line: 1, column: 0 });
        assert_eq!(coords.end, Point { line: 6, column: 0 });

        // "0:22:0" → start(1,0), end(1,22) — pragma line
        let loc = SourceLocation::parse("0:22:0").unwrap();
        let coords = get_coordinates(source, &loc);
        assert_eq!(coords.start, Point { line: 1, column: 0 });
        assert_eq!(coords.end, Point { line: 1, column: 22 });

        // "24:33:0" → start(3,0), end(5,1) — contract body
        let loc = SourceLocation::parse("24:33:0").unwrap();
        let coords = get_coordinates(source, &loc);
        assert_eq!(coords.start, Point { line: 3, column: 0 });
        assert_eq!(coords.end, Point { line: 5, column: 1 });

        // "44:10:0" → start(4,4), end(4,14) — uint a = 1;
        let loc = SourceLocation::parse("44:10:0").unwrap();
        let coords = get_coordinates(source, &loc);
        assert_eq!(coords.start, Point { line: 4, column: 4 });
        assert_eq!(coords.end, Point { line: 4, column: 14 });

        // "44:4:0" → start(4,4), end(4,8) — uint
        let loc = SourceLocation::parse("44:4:0").unwrap();
        let coords = get_coordinates(source, &loc);
        assert_eq!(coords.start, Point { line: 4, column: 4 });
        assert_eq!(coords.end, Point { line: 4, column: 8 });

        // "53:1:0" → start(4,13), end(4,14) — 1
        let loc = SourceLocation::parse("53:1:0").unwrap();
        let coords = get_coordinates(source, &loc);
        assert_eq!(coords.start, Point { line: 4, column: 13 });
        assert_eq!(coords.end, Point { line: 4, column: 14 });
    }

    /// Port of TS `Display` round-trip
    #[test]
    fn test_source_location_display() {
        let loc = SourceLocation {
            offset: 42,
            length: 10,
            source_index: 3,
        };
        assert_eq!(loc.to_string(), "42:10:3");
    }

    /// Port of TS `extractSourceFragment` test
    #[test]
    fn test_extract_source_fragment() {
        let source = b"pragma solidity 0.5.0;\n\ncontract Test {\n    uint a = 1;\n}\n";
        let loc = SourceLocation {
            offset: 0,
            length: 22,
            source_index: 0,
        };
        let fragment = extract_source_fragment(source, &loc);
        assert_eq!(fragment, b"pragma solidity 0.5.0;");
    }
}
