/// Comments parser for Solidity source code.
///
/// Mirrors the TS `comments/comment.ts` and `comments_parser` module.
/// Parses raw comments from source text, identifying single-line, block,
/// and NatSpec comments.

/// The kind of a raw comment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RawCommentKind {
    /// `// ...`
    SingleLineComment,
    /// `/* ... */`
    BlockComment,
    /// `/// ...` (single or multi-line group)
    LineGroupNatSpec,
    /// `/** ... */`
    BlockNatSpec,
}

/// A raw comment extracted from source code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawComment {
    /// The kind of comment.
    pub kind: RawCommentKind,
    /// Full comment text including delimiters (`//`, `/* */`, etc.).
    pub text: String,
    /// Internal text (body only, without leading `*`, `/`, and whitespace decoration).
    pub internal_text: String,
    /// Byte offset of the start of this comment in the source.
    pub start: usize,
    /// Byte offset of the end of this comment in the source.
    pub end: usize,
}

/// A fragment returned by `parse_comments`: either a comment or source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommentOrSource {
    Comment(RawComment),
    Source(String),
}

/// Parse comments from Solidity source code.
///
/// Returns a list of `CommentOrSource` fragments preserving the original order.
/// Mirrors the TS `parseComments()` function.
pub fn parse_comments(source: &str) -> Vec<CommentOrSource> {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut result = Vec::new();
    let mut i = 0;
    let mut text_start = 0;

    while i < len {
        // Check for string literals (skip them)
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let quote = bytes[i];
            i += 1;
            while i < len {
                if bytes[i] == b'\\' {
                    i += 2; // skip escaped char
                } else if bytes[i] == quote {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            continue;
        }

        // Check for `//` comments
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            // Flush preceding source text
            if i > text_start {
                result.push(CommentOrSource::Source(source[text_start..i].to_string()));
            }

            let start = i;
            // Check if it's a NatSpec `///`
            let is_natspec = i + 2 < len && bytes[i + 2] == b'/';

            // Find end of line (or start of a group for `///`)
            if is_natspec {
                // Collect consecutive `///` lines as a single LineGroupNatSpec
                let group_start = i;
                loop {
                    // Skip to end of current line
                    while i < len && bytes[i] != b'\n' {
                        i += 1;
                    }
                    if i < len {
                        i += 1; // skip \n
                    }
                    // Check if next non-whitespace is another `///`
                    let mut j = i;
                    while j < len && (bytes[j] == b' ' || bytes[j] == b'\t') {
                        j += 1;
                    }
                    if j + 2 < len && bytes[j] == b'/' && bytes[j + 1] == b'/' && bytes[j + 2] == b'/' {
                        i = j; // continue group
                    } else {
                        break;
                    }
                }
                let text = &source[group_start..i];
                let internal = extract_line_natspec_internal(text);
                result.push(CommentOrSource::Comment(RawComment {
                    kind: RawCommentKind::LineGroupNatSpec,
                    text: text.to_string(),
                    internal_text: internal,
                    start: group_start,
                    end: i,
                }));
            } else {
                // Regular single-line comment
                while i < len && bytes[i] != b'\n' {
                    i += 1;
                }
                if i < len {
                    i += 1; // include \n
                }
                let text = &source[start..i];
                let internal = text
                    .trim_start_matches("//")
                    .trim_start()
                    .trim_end_matches('\n')
                    .to_string();
                result.push(CommentOrSource::Comment(RawComment {
                    kind: RawCommentKind::SingleLineComment,
                    text: text.to_string(),
                    internal_text: internal,
                    start,
                    end: i,
                }));
            }
            text_start = i;
            continue;
        }

        // Check for `/*` comments
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            // Flush preceding source text
            if i > text_start {
                result.push(CommentOrSource::Source(source[text_start..i].to_string()));
            }

            let start = i;
            let is_natspec = i + 2 < len && bytes[i + 2] == b'*' && (i + 3 >= len || bytes[i + 3] != b'/');
            i += 2;

            // Find closing `*/`
            while i + 1 < len {
                if bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    i += 2;
                    break;
                }
                i += 1;
            }
            if i >= len && !(bytes[len - 2] == b'*' && bytes[len - 1] == b'/') {
                i = len; // unclosed comment
            }

            let text = &source[start..i];
            let internal = extract_block_comment_internal(text);
            let kind = if is_natspec {
                RawCommentKind::BlockNatSpec
            } else {
                RawCommentKind::BlockComment
            };
            result.push(CommentOrSource::Comment(RawComment {
                kind,
                text: text.to_string(),
                internal_text: internal,
                start,
                end: i,
            }));
            text_start = i;
            continue;
        }

        i += 1;
    }

    // Flush trailing source text
    if text_start < len {
        result.push(CommentOrSource::Source(source[text_start..].to_string()));
    }

    result
}

/// Extract internal text from a `///` line group.
fn extract_line_natspec_internal(text: &str) -> String {
    text.lines()
        .map(|line| {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("///") {
                rest.trim_start().to_string()
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/// Extract internal text from a `/* */` or `/** */` block comment.
fn extract_block_comment_internal(text: &str) -> String {
    let s = text
        .trim_start_matches("/**")
        .trim_start_matches("/*")
        .trim_end_matches("*/");
    s.lines()
        .map(|line| {
            let trimmed = line.trim();
            trimmed.strip_prefix("* ").or_else(|| trimmed.strip_prefix('*')).unwrap_or(trimmed)
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/// Check if a comment is a NatSpec comment.
pub fn is_natspec(comment: &RawComment) -> bool {
    matches!(
        comment.kind,
        RawCommentKind::LineGroupNatSpec | RawCommentKind::BlockNatSpec
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_single_line_comment() {
        let source = "// hello\ncode";
        let result = parse_comments(source);
        assert_eq!(result.len(), 2);
        match &result[0] {
            CommentOrSource::Comment(c) => {
                assert_eq!(c.kind, RawCommentKind::SingleLineComment);
                assert_eq!(c.internal_text, "hello");
            }
            _ => panic!("expected comment"),
        }
    }

    #[test]
    fn test_parse_block_comment() {
        let source = "/* hello */code";
        let result = parse_comments(source);
        assert_eq!(result.len(), 2);
        match &result[0] {
            CommentOrSource::Comment(c) => {
                assert_eq!(c.kind, RawCommentKind::BlockComment);
                assert_eq!(c.internal_text, "hello");
            }
            _ => panic!("expected comment"),
        }
    }

    #[test]
    fn test_parse_natspec_block() {
        let source = "/** @dev Hello */code";
        let result = parse_comments(source);
        assert_eq!(result.len(), 2);
        match &result[0] {
            CommentOrSource::Comment(c) => {
                assert_eq!(c.kind, RawCommentKind::BlockNatSpec);
                assert!(c.internal_text.contains("@dev Hello"));
            }
            _ => panic!("expected comment"),
        }
    }

    #[test]
    fn test_parse_natspec_line_group() {
        let source = "/// @dev Hello\n/// @param x The value\ncode";
        let result = parse_comments(source);
        assert_eq!(result.len(), 2);
        match &result[0] {
            CommentOrSource::Comment(c) => {
                assert_eq!(c.kind, RawCommentKind::LineGroupNatSpec);
                assert!(c.internal_text.contains("@dev Hello"));
                assert!(c.internal_text.contains("@param x The value"));
            }
            _ => panic!("expected comment"),
        }
    }

    #[test]
    fn test_parse_skips_strings() {
        let source = r#"let s = "// not a comment"; // real comment"#;
        let result = parse_comments(source);
        // Should have source + comment, not treating string content as comment
        let comments: Vec<_> = result
            .iter()
            .filter(|f| matches!(f, CommentOrSource::Comment(_)))
            .collect();
        assert_eq!(comments.len(), 1);
    }

    #[test]
    fn test_parse_mixed() {
        let source = "pragma solidity ^0.8.0;\n/// @title Test\ncontract Test {}";
        let result = parse_comments(source);
        let comments: Vec<_> = result
            .iter()
            .filter_map(|f| match f {
                CommentOrSource::Comment(c) => Some(c),
                _ => None,
            })
            .collect();
        assert_eq!(comments.len(), 1);
        assert_eq!(comments[0].kind, RawCommentKind::LineGroupNatSpec);
    }
}
