use crate::ast::constants::FunctionKind;

/// Split a string by a separator, but only when not inside balanced braces.
///
/// Mirrors the TS `split()` function from `ast/utils.ts`.
///
/// # Arguments
/// * `input` - The string to split
/// * `separator` - The separator string
/// * `open_brace` - The opening brace character
/// * `close_brace` - The closing brace character
///
/// # Panics
/// Panics if braces are mismatched.
pub fn split_respecting_braces(
    input: &str,
    separator: &str,
    open_brace: char,
    close_brace: char,
) -> Vec<String> {
    let mut result = Vec::new();
    let mut depth: i32 = 0;
    let mut current = String::new();
    let sep_len = separator.len();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if ch == open_brace {
            depth += 1;
            current.push(ch);
            i += 1;
        } else if ch == close_brace {
            depth -= 1;
            if depth < 0 {
                panic!("Mismatched closing brace at position {i}");
            }
            current.push(ch);
            i += 1;
        } else if depth == 0 && input[current_byte_offset(&chars, i)..].starts_with(separator) {
            result.push(current);
            current = String::new();
            i += sep_len;
        } else {
            current.push(ch);
            i += 1;
        }
    }

    if depth != 0 {
        panic!("Mismatched opening brace (depth={depth})");
    }

    result.push(current);
    result
}

/// Helper to get byte offset from char index.
fn current_byte_offset(chars: &[char], char_idx: usize) -> usize {
    chars[..char_idx].iter().map(|c| c.len_utf8()).sum()
}

/// Parse the function kind from a `kind` string field.
///
/// Modern ASTs (Solidity >= 0.5.0) always have a `kind` field on FunctionDefinition.
pub fn detect_function_kind(kind: &str) -> FunctionKind {
    match kind {
        "constructor" => FunctionKind::Constructor,
        "fallback" => FunctionKind::Fallback,
        "receive" => FunctionKind::Receive,
        "freeFunction" => FunctionKind::Free,
        _ => FunctionKind::Function,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_simple() {
        let result = split_respecting_braces("a,b,c", ",", '(', ')');
        assert_eq!(result, vec!["a", "b", "c"]);
    }

    #[test]
    fn test_split_respects_parens() {
        let result = split_respecting_braces("a,b,c(d,e)", ",", '(', ')');
        assert_eq!(result, vec!["a", "b", "c(d,e)"]);
    }

    #[test]
    fn test_split_nested() {
        let result = split_respecting_braces("a(b(c,d),e),f", ",", '(', ')');
        assert_eq!(result, vec!["a(b(c,d),e)", "f"]);
    }

    #[test]
    fn test_split_no_separator() {
        let result = split_respecting_braces("abc", ",", '(', ')');
        assert_eq!(result, vec!["abc"]);
    }

    #[test]
    fn test_split_empty() {
        let result = split_respecting_braces("", ",", '(', ')');
        assert_eq!(result, vec![""]);
    }

    #[test]
    #[should_panic(expected = "Mismatched closing brace")]
    fn test_split_mismatched_close() {
        split_respecting_braces("a)b", ",", '(', ')');
    }

    #[test]
    #[should_panic(expected = "Mismatched opening brace")]
    fn test_split_mismatched_open() {
        split_respecting_braces("a(b", ",", '(', ')');
    }

    #[test]
    fn test_detect_function_kind() {
        assert_eq!(detect_function_kind("constructor"), FunctionKind::Constructor);
        assert_eq!(detect_function_kind("fallback"), FunctionKind::Fallback);
        assert_eq!(detect_function_kind("receive"), FunctionKind::Receive);
        assert_eq!(detect_function_kind("freeFunction"), FunctionKind::Free);
        assert_eq!(detect_function_kind("function"), FunctionKind::Function);
        assert_eq!(detect_function_kind("unknown"), FunctionKind::Function);
    }
}
