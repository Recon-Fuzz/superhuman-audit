//! Unicode utilities for UTF-8/UTF-16 index conversions.
//!
//! Needed for WASM JS interop where JavaScript uses UTF-16 indexing
//! but Rust uses UTF-8.

/// Convert a UTF-16 index to a UTF-8 byte offset in a string.
///
/// Returns `None` if the index is out of bounds.
pub fn utf16_index_to_utf8_offset(s: &str, utf16_idx: usize) -> Option<usize> {
    let mut utf16_count = 0;
    for (byte_offset, ch) in s.char_indices() {
        if utf16_count == utf16_idx {
            return Some(byte_offset);
        }
        utf16_count += ch.len_utf16();
        if utf16_count > utf16_idx {
            // Index falls in the middle of a surrogate pair
            return None;
        }
    }
    if utf16_count == utf16_idx {
        Some(s.len())
    } else {
        None
    }
}

/// Convert a UTF-8 byte offset to a UTF-16 index.
///
/// Returns `None` if the offset doesn't fall on a character boundary.
pub fn utf8_offset_to_utf16_index(s: &str, byte_offset: usize) -> Option<usize> {
    if byte_offset > s.len() {
        return None;
    }
    if byte_offset == s.len() {
        return Some(s.encode_utf16().count());
    }
    if !s.is_char_boundary(byte_offset) {
        return None;
    }
    let mut utf16_count = 0;
    for (bo, ch) in s.char_indices() {
        if bo == byte_offset {
            return Some(utf16_count);
        }
        utf16_count += ch.len_utf16();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ascii_roundtrip() {
        let s = "hello";
        assert_eq!(utf16_index_to_utf8_offset(s, 0), Some(0));
        assert_eq!(utf16_index_to_utf8_offset(s, 3), Some(3));
        assert_eq!(utf16_index_to_utf8_offset(s, 5), Some(5));
        assert_eq!(utf8_offset_to_utf16_index(s, 0), Some(0));
        assert_eq!(utf8_offset_to_utf16_index(s, 3), Some(3));
    }

    #[test]
    fn test_multibyte_chars() {
        // "héllo" — é is 2 bytes UTF-8, 1 unit UTF-16
        let s = "h\u{00e9}llo";
        assert_eq!(utf16_index_to_utf8_offset(s, 0), Some(0)); // 'h'
        assert_eq!(utf16_index_to_utf8_offset(s, 1), Some(1)); // 'é'
        assert_eq!(utf16_index_to_utf8_offset(s, 2), Some(3)); // 'l'
        assert_eq!(utf8_offset_to_utf16_index(s, 0), Some(0));
        assert_eq!(utf8_offset_to_utf16_index(s, 1), Some(1));
        assert_eq!(utf8_offset_to_utf16_index(s, 3), Some(2));
    }

    #[test]
    fn test_surrogate_pair() {
        // "A𐍈B" — 𐍈 is 4 bytes UTF-8, 2 units UTF-16
        let s = "A\u{10348}B";
        assert_eq!(utf16_index_to_utf8_offset(s, 0), Some(0)); // 'A'
        assert_eq!(utf16_index_to_utf8_offset(s, 1), Some(1)); // start of 𐍈
        assert_eq!(utf16_index_to_utf8_offset(s, 2), None);    // middle of surrogate pair
        assert_eq!(utf16_index_to_utf8_offset(s, 3), Some(5)); // 'B'
        assert_eq!(utf8_offset_to_utf16_index(s, 0), Some(0));
        assert_eq!(utf8_offset_to_utf16_index(s, 1), Some(1));
        assert_eq!(utf8_offset_to_utf16_index(s, 5), Some(3));
    }
}
