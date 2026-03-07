//! Integration tests: load real AST JSON from test_data/parity/, transpile to Rust,
//! and verify the generated code is syntactically valid.

use sol_codegen::config::TranspileConfig;
use solc_ast_rs::ast::reader::ASTReader;
use std::path::PathBuf;

fn parity_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("test_data")
        .join("parity")
}

fn load_and_transpile(name: &str) -> String {
    let path = parity_dir().join(format!("{}.json", name));
    let json_str = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("Failed to read {}: {}", path.display(), e));
    let json: serde_json::Value = serde_json::from_str(&json_str)
        .unwrap_or_else(|e| panic!("Failed to parse JSON for {}: {}", name, e));

    let (ctx, _source_units) = ASTReader::read(&json, None)
        .unwrap_or_else(|e| panic!("Failed to read AST for {}: {:?}", name, e));

    let config = TranspileConfig::default();
    sol_codegen::transpile(&ctx, config)
}

/// Verify that the generated Rust source is syntactically valid by parsing with `syn`.
fn assert_valid_rust(source: &str, name: &str) {
    match syn::parse_file(source) {
        Ok(_) => {} // valid Rust syntax
        Err(e) => {
            // Print first 100 lines for debugging
            let lines: Vec<&str> = source.lines().collect();
            let preview = lines.iter().take(100).enumerate()
                .map(|(i, l)| format!("{:4}: {}", i + 1, l))
                .collect::<Vec<_>>()
                .join("\n");
            panic!(
                "Generated Rust for {} is not valid syntax:\nError: {}\n\nFirst 100 lines:\n{}",
                name, e, preview
            );
        }
    }
}

// ─── Test each contract ─────────────────────────────────────────────────────

#[test]
fn test_transpile_counter() {
    let source = load_and_transpile("Counter");
    assert!(!source.is_empty(), "Counter transpilation produced empty output");
    assert_valid_rust(&source, "Counter");

    // Verify key elements are present
    assert!(source.contains("Counter"), "Should contain Counter struct/impl");
    assert!(source.contains("increment"), "Should contain increment function");
    assert!(source.contains("decrement"), "Should contain decrement function");
    assert!(source.contains("get_count") || source.contains("getCount"),
        "Should contain getCount function");
    assert!(source.contains("multi_op") || source.contains("multiOp"),
        "Should contain multiOp function");
}

#[test]
fn test_transpile_simple_token() {
    let source = load_and_transpile("SimpleToken");
    assert!(!source.is_empty(), "SimpleToken transpilation produced empty output");
    assert_valid_rust(&source, "SimpleToken");

    assert!(source.contains("SimpleToken"), "Should contain SimpleToken");
    assert!(source.contains("transfer"), "Should contain transfer function");
    assert!(source.contains("approve"), "Should contain approve function");
    assert!(source.contains("transfer_from") || source.contains("transferFrom"),
        "Should contain transferFrom function");
}

#[test]
fn test_transpile_math_test() {
    let source = load_and_transpile("MathTest");
    assert!(!source.is_empty(), "MathTest transpilation produced empty output");
    assert_valid_rust(&source, "MathTest");

    assert!(source.contains("MathTest"), "Should contain MathTest");
    assert!(source.contains("checked_add") || source.contains("checkedAdd"),
        "Should contain checkedAdd");
    assert!(source.contains("unchecked_add") || source.contains("uncheckedAdd"),
        "Should contain uncheckedAdd");
    // Should use ArithMode for unchecked blocks
    assert!(source.contains("ArithMode") || source.contains("Unchecked"),
        "Should reference ArithMode/Unchecked for unchecked blocks");
}

#[test]
fn test_transpile_data_structures() {
    let source = load_and_transpile("DataStructures");
    assert!(!source.is_empty(), "DataStructures transpilation produced empty output");
    assert_valid_rust(&source, "DataStructures");

    assert!(source.contains("DataStructures"), "Should contain DataStructures");
    assert!(source.contains("Point") || source.contains("point"),
        "Should reference Point struct");
}

#[test]
fn test_transpile_assembly_test() {
    let source = load_and_transpile("AssemblyTest");
    assert!(!source.is_empty(), "AssemblyTest transpilation produced empty output");
    assert_valid_rust(&source, "AssemblyTest");

    assert!(source.contains("AssemblyTest"), "Should contain AssemblyTest");
    // Should contain yul_ops references for inline assembly
    assert!(source.contains("yul_ops"), "Should contain yul_ops calls for assembly");
}

#[test]
fn test_transpile_control_flow() {
    let source = load_and_transpile("ControlFlow");
    assert!(!source.is_empty(), "ControlFlow transpilation produced empty output");
    assert_valid_rust(&source, "ControlFlow");

    assert!(source.contains("ControlFlow"), "Should contain ControlFlow");
    assert!(source.contains("factorial"), "Should contain factorial function");
    assert!(source.contains("collatz"), "Should contain collatz function");
}

#[test]
fn test_transpile_inheritance_test() {
    let source = load_and_transpile("InheritanceTest");
    assert!(!source.is_empty(), "InheritanceTest transpilation produced empty output");
    assert_valid_rust(&source, "InheritanceTest");

    // Super chain: D inherits C inherits B inherits A
    assert!(source.contains("pub struct D"), "Should contain D struct");
    assert!(source.contains("pub struct C"), "Should contain C struct");
    // Private var mangling
    assert!(source.contains("__A__secret") || source.contains("__B__secret"),
        "Should mangle private state vars from base contracts");
    // Mangled function names for inheritance
    assert!(source.contains("__A_foo") || source.contains("__C_foo"),
        "Should have mangled base function names");
}

#[test]
fn test_transpile_cap_token() {
    let source = load_and_transpile("CapToken");
    assert!(!source.is_empty(), "CapToken transpilation produced empty output");
    assert_valid_rust(&source, "CapToken");

    // Verify key contracts present
    assert!(source.contains("pub struct CapToken"), "Should contain CapToken struct");
    assert!(source.contains("pub struct Vault"), "Should contain Vault struct");

    // ERC-7201 namespaced storage: $ -> __dollar
    assert!(source.contains("__dollar"), "Should sanitize $ to __dollar");
    assert!(!source.contains("\"$\""), "Should not have raw $ in identifiers");

    // Key ERC20 functions
    assert!(source.contains("fn transfer"), "Should contain transfer");
    assert!(source.contains("fn balance_of"), "Should contain balance_of");
    assert!(source.contains("fn approve"), "Should contain approve");
    assert!(source.contains("fn _mint"), "Should contain _mint");
    assert!(source.contains("fn _burn"), "Should contain _burn");

    // Initialization chain
    assert!(source.contains("fn initialize"), "Should contain initialize");
    assert!(source.contains("__vault_init"), "Should contain __vault_init");
    assert!(source.contains("__erc20_init"), "Should contain __erc20_init");

    // Access control
    assert!(source.contains("_check_access"), "Should contain _check_access");

    // Pausable
    assert!(source.contains("_require_not_paused"), "Should contain _require_not_paused");
}

#[test]
fn test_transpile_storage_ref() {
    let source = load_and_transpile("StorageRefTest");
    assert!(!source.is_empty(), "StorageRefTest transpilation produced empty output");
    assert_valid_rust(&source, "StorageRefTest");

    // ERC-7201 namespace fields
    assert!(source.contains("ns_"), "Should have namespace fields");
    assert!(source.contains("__dollar"), "Should sanitize $ to __dollar");

    // Key functions
    assert!(source.contains("fn initialize"), "Should contain initialize");
    assert!(source.contains("fn transfer"), "Should contain transfer");
    assert!(source.contains("fn balance_of") || source.contains("fn balanceOf"),
        "Should contain balanceOf");
    assert!(source.contains("fn approve"), "Should contain approve");
    assert!(source.contains("fn allowance"), "Should contain allowance");
    assert!(source.contains("fn mint"), "Should contain mint");
    assert!(source.contains("fn burn"), "Should contain burn");

    // Library module
    assert!(source.contains("mod TokenLib") || source.contains("TokenLib"),
        "Should contain TokenLib module");

    // Counter namespace
    assert!(source.contains("fn increment"), "Should contain increment");
    assert!(source.contains("fn get_count") || source.contains("fn getCount"),
        "Should contain getCount");
}

#[test]
fn test_transpile_builtins_test() {
    let source = load_and_transpile("BuiltinsTest");
    assert!(!source.is_empty(), "BuiltinsTest transpilation produced empty output");
    assert_valid_rust(&source, "BuiltinsTest");

    // Crypto builtins
    assert!(source.contains("sha256_hash"), "Should use sha256_hash precompile");
    assert!(source.contains("ripemd160_hash"), "Should use ripemd160_hash precompile");
    assert!(source.contains("ecrecover"), "Should use ecrecover precompile");

    // Math builtins
    assert!(source.contains("add_mod"), "Should use add_mod for addmod");
    assert!(source.contains("mul_mod"), "Should use mul_mod for mulmod");

    // type() expressions
    assert!(source.contains("BuiltinsTest"), "Should contain type name");
    // interfaceId is computed at compile time as byte constants (not a zero placeholder)
    assert!(source.contains("1u8") || source.contains("99u8") || source.contains("190u8"),
        "Should have compile-time interfaceId byte values");

    // Block/tx properties
    assert!(source.contains("block_timestamp"), "Should have block_timestamp");
    assert!(source.contains("block_number"), "Should have block_number");
    assert!(source.contains("msg_sender"), "Should have msg_sender");
    assert!(source.contains("tx_origin") || source.contains("tx.origin"),
        "Should have tx_origin");
}

#[test]
fn test_transpile_transient_test() {
    let source = load_and_transpile("TransientTest");
    assert!(!source.is_empty(), "TransientTest transpilation produced empty output");
    assert_valid_rust(&source, "TransientTest");

    assert!(source.contains("TransientTest"), "Should contain TransientTest");
    // Should contain tstore/tload yul_ops calls
    assert!(source.contains("yul_ops"), "Should contain yul_ops calls for assembly");
}

// ─── Cross-cutting checks ───────────────────────────────────────────────────

#[test]
fn test_all_contracts_have_preamble() {
    for name in &["Counter", "SimpleToken", "MathTest", "DataStructures", "AssemblyTest", "ControlFlow"] {
        let source = load_and_transpile(name);
        assert!(source.contains("use sol_sym_engine"), "{} missing engine import", name);
        assert!(source.contains("Value"), "{} missing Value type", name);
        assert!(source.contains("ExecCtx"), "{} missing ExecCtx type", name);
    }
}

#[test]
fn test_transpile_proxy_test() {
    let source = load_and_transpile("ProxyTest");
    assert!(!source.is_empty(), "ProxyTest transpilation produced empty output");
    assert_valid_rust(&source, "ProxyTest");

    // Verify both contracts present
    assert!(source.contains("pub struct Implementation"), "Should contain Implementation struct");
    assert!(source.contains("pub struct Proxy"), "Should contain Proxy struct");

    // Proxy functions
    assert!(source.contains("delegate_set_value") || source.contains("delegateSetValue"),
        "Should contain delegateSetValue function");
    assert!(source.contains("delegate_get_value") || source.contains("delegateGetValue"),
        "Should contain delegateGetValue function");

    // DelegateCall kind
    assert!(source.contains("DelegateCall"), "Should use DelegateCall kind");

    // ABI decoding with type awareness (from our fix)
    assert!(source.contains("parse_abi_type"), "Should use parse_abi_type for abi.decode");

    // encodeWithSignature
    assert!(source.contains("function_selector"), "Should use function_selector for encodeWithSignature");
}

#[test]
fn test_transpile_multicall_test() {
    let source = load_and_transpile("MulticallTest");
    assert!(!source.is_empty(), "MulticallTest transpilation produced empty output");
    assert_valid_rust(&source, "MulticallTest");

    // Verify contract present
    assert!(source.contains("pub struct MulticallTest"), "Should contain MulticallTest struct");

    // Multicall function
    assert!(source.contains("fn multicall"), "Should contain multicall function");

    // In compact mode, dispatch is generated by #[rt_contract] proc macro,
    // so the text doesn't appear inline. In raw mode, dispatch appears inline.
    // Either way, external_call is used for address(this).delegatecall().
    assert!(source.contains("external_call") || source.contains("self.dispatch") || source.contains("self . dispatch") || source.contains("rt_contract"),
        "Should use external_call for delegatecall or have dispatch via rt_contract");

    // Should have increment and setValue
    assert!(source.contains("fn increment"), "Should contain increment function");
    assert!(source.contains("fn set_value"), "Should contain set_value function");
}

#[test]
fn test_all_contracts_generate_nonempty() {
    let contracts = ["Counter", "SimpleToken", "MathTest", "DataStructures", "AssemblyTest", "ControlFlow"];
    for name in &contracts {
        let source = load_and_transpile(name);
        // Each contract should generate at least a struct and impl block
        assert!(source.contains("struct") || source.contains("impl"),
            "{} should generate struct or impl", name);
        // Should have at least one function
        assert!(source.contains("fn "), "{} should generate at least one function", name);
    }
}
