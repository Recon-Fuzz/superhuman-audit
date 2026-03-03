use heck::ToSnakeCase;

/// Rust reserved keywords that need escaping.
const RUST_KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
    "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
    "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true",
    "type", "unsafe", "use", "where", "while", "yield", "abstract", "become", "box", "do",
    "final", "macro", "override", "priv", "typeof", "unsized", "virtual",
];

/// Convert a Solidity identifier to a valid Rust identifier.
pub fn to_rust_ident(name: &str) -> String {
    if name.is_empty() {
        return "_unnamed".to_string();
    }

    // Sanitize characters that are invalid in Rust identifiers.
    // Solidity allows `$` in identifiers and Yul uses `x.slot` / `x.offset` syntax.
    let needs_sanitize = name.contains(|c: char| !c.is_alphanumeric() && c != '_');
    let ident = if needs_sanitize {
        name.replace('$', "__dollar")
            .replace('.', "_dot_")
            .replace(|c: char| !c.is_alphanumeric() && c != '_', "_")
    } else {
        name.to_string()
    };

    // Some keywords cannot use r# prefix — rename them instead
    const NO_RAW_IDENT: &[&str] = &["self", "Self", "super", "crate"];
    if NO_RAW_IDENT.contains(&ident.as_str()) {
        return format!("{ident}_");
    }

    // Escape other Rust keywords with r# prefix
    if RUST_KEYWORDS.contains(&ident.as_str()) {
        return format!("r#{ident}");
    }

    // If starts with a number, prefix with underscore
    if ident.starts_with(|c: char| c.is_ascii_digit()) {
        return format!("_{ident}");
    }

    ident
}

/// Convert a Solidity function name to snake_case Rust function name.
pub fn to_rust_fn_name(name: &str) -> String {
    if name.is_empty() {
        return "_unnamed".to_string();
    }

    // Preserve leading underscores (heck strips them)
    let prefix: String = name.chars().take_while(|&c| c == '_').collect();
    let snake = name.to_snake_case();
    if prefix.is_empty() {
        to_rust_ident(&snake)
    } else {
        to_rust_ident(&format!("{prefix}{snake}"))
    }
}

/// Convert a Solidity contract name to a Rust struct name (PascalCase, already is).
pub fn to_rust_struct_name(name: &str) -> String {
    to_rust_ident(name)
}

/// Mangle a function name with its contract for `super` dispatch.
/// e.g., "Base" + "foo" → "__Base_foo"
pub fn mangled_fn_name(contract_name: &str, fn_name: &str) -> String {
    format!("__{contract_name}_{}", to_rust_fn_name(fn_name))
}

/// Generate a mangled function name for a private base function with nodeId for disambiguation.
pub fn mangled_fn_name_with_id(contract_name: &str, fn_name: &str, node_id: i64) -> String {
    format!("__{contract_name}_{}_{}", to_rust_fn_name(fn_name), node_id)
}

/// Convert a Solidity state variable name to a Rust field name.
pub fn to_rust_field_name(name: &str) -> String {
    let snake = name.to_snake_case();
    to_rust_ident(&snake)
}

/// Create a unique variable name for temporaries.
pub fn temp_var(prefix: &str, index: usize) -> String {
    format!("__{prefix}_{index}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rust_keyword_escape() {
        assert_eq!(to_rust_ident("type"), "r#type");
        assert_eq!(to_rust_ident("self"), "self_");
        assert_eq!(to_rust_ident("super"), "super_");
        assert_eq!(to_rust_ident("Self"), "Self_");
        assert_eq!(to_rust_ident("match"), "r#match");
        assert_eq!(to_rust_ident("$"), "__dollar");
        assert_eq!(to_rust_ident("$.slot"), "__dollar_dot_slot");
    }

    #[test]
    fn test_normal_ident() {
        assert_eq!(to_rust_ident("balanceOf"), "balanceOf");
        assert_eq!(to_rust_ident("_owner"), "_owner");
    }

    #[test]
    fn test_number_prefix() {
        assert_eq!(to_rust_ident("1st"), "_1st");
    }

    #[test]
    fn test_fn_name_snake() {
        assert_eq!(to_rust_fn_name("transferFrom"), "transfer_from");
        assert_eq!(to_rust_fn_name("balanceOf"), "balance_of");
        assert_eq!(to_rust_fn_name("_mint"), "_mint");
    }

    #[test]
    fn test_mangled() {
        assert_eq!(mangled_fn_name("ERC20", "transfer"), "__ERC20_transfer");
    }

    #[test]
    fn test_empty() {
        assert_eq!(to_rust_ident(""), "_unnamed");
        assert_eq!(to_rust_fn_name(""), "_unnamed");
    }
}
