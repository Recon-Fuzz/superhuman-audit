use super::type_node::*;
use crate::ast::constants::*;

// ─── Version Helpers ─────────────────────────────────────────────────────────

/// Check if a compiler version satisfies a semver requirement string.
pub fn version_satisfies(version: &str, req: &str) -> bool {
    let ver = match semver::Version::parse(&normalize_version(version)) {
        Ok(v) => v,
        Err(_) => return false,
    };
    let requirement = match semver::VersionReq::parse(req) {
        Ok(r) => r,
        Err(_) => return false,
    };
    requirement.matches(&ver)
}

fn normalize_version(version: &str) -> String {
    let parts: Vec<&str> = version.split('.').collect();
    match parts.len() {
        1 => format!("{}.0.0", parts[0]),
        2 => format!("{}.{}.0", parts[0], parts[1]),
        _ => version.to_string(),
    }
}

// ─── Common type aliases ─────────────────────────────────────────────────────

fn uint256() -> TypeNode {
    TypeNode::Int(IntType { n_bits: 256, signed: false })
}

fn uint8() -> TypeNode {
    TypeNode::Int(IntType { n_bits: 8, signed: false })
}

fn bytes32() -> TypeNode {
    TypeNode::FixedBytes(FixedBytesType { size: 32 })
}

fn bytes4() -> TypeNode {
    TypeNode::FixedBytes(FixedBytesType { size: 4 })
}

fn bytes20() -> TypeNode {
    TypeNode::FixedBytes(FixedBytesType { size: 20 })
}

fn addr() -> TypeNode {
    TypeNode::Address(AddressType { payable: false })
}

fn addr_payable() -> TypeNode {
    TypeNode::Address(AddressType { payable: true })
}

fn bytes_mem() -> TypeNode {
    TypeNode::Pointer(PointerType {
        to: Box::new(TypeNode::Bytes(BytesLocationType { location: DataLocation::Memory })),
        location: DataLocation::Memory,
        kind: PointerKind::Pointer,
    })
}

fn bytes_calldata() -> TypeNode {
    TypeNode::Pointer(PointerType {
        to: Box::new(TypeNode::Bytes(BytesLocationType { location: DataLocation::CallData })),
        location: DataLocation::CallData,
        kind: PointerKind::Pointer,
    })
}

fn string_mem() -> TypeNode {
    TypeNode::Pointer(PointerType {
        to: Box::new(TypeNode::StringType(StringLocationType { location: DataLocation::Memory })),
        location: DataLocation::Memory,
        kind: PointerKind::Pointer,
    })
}

fn bool_t() -> TypeNode {
    TypeNode::Bool
}

fn tvar(name: &str) -> TypeNode {
    TypeNode::TVar(TVarType { name: name.to_string() })
}

fn trest(name: &str) -> TypeNode {
    TypeNode::TRest(TRestType { name: name.to_string() })
}

fn builtin_fn(name: &str, params: Vec<TypeNode>, returns: Vec<TypeNode>) -> TypeNode {
    TypeNode::BuiltinFunction(BuiltinFunctionType {
        name: name.to_string(),
        parameters: params,
        returns,
    })
}

// ─── MSG ─────────────────────────────────────────────────────────────────────

/// Create the built-in `msg` struct type.
/// Requires Solidity >= 0.6.0.
pub fn msg_type(compiler_version: &str) -> TypeNode {
    let sender_type = if version_satisfies(compiler_version, ">=0.8.0") {
        addr()
    } else {
        // 0.6.0 ..< 0.8.0: address payable
        addr_payable()
    };

    let members = vec![
        ("sender".to_string(), sender_type),
        ("data".to_string(), bytes_calldata()),
        ("sig".to_string(), bytes4()),
        ("value".to_string(), uint256()),
    ];

    TypeNode::BuiltinStruct(BuiltinStructType {
        name: "msg".to_string(),
        members,
    })
}

// ─── BLOCK ───────────────────────────────────────────────────────────────────

/// Create the built-in `block` struct type.
/// Requires Solidity >= 0.6.0.
pub fn block_type(compiler_version: &str) -> TypeNode {
    let mut members = vec![
        ("coinbase".to_string(), if version_satisfies(compiler_version, ">=0.8.0") {
            addr()
        } else {
            // 0.6.0 ..< 0.8.0: address payable
            addr_payable()
        }),
        ("difficulty".to_string(), uint256()),
        ("gaslimit".to_string(), uint256()),
        ("number".to_string(), uint256()),
        ("timestamp".to_string(), uint256()),
    ];

    if version_satisfies(compiler_version, ">=0.8.0") {
        members.push(("chainid".to_string(), uint256()));
    }

    if version_satisfies(compiler_version, ">=0.8.7") {
        members.push(("basefee".to_string(), uint256()));
    }

    if version_satisfies(compiler_version, ">=0.8.18") {
        members.push(("prevrandao".to_string(), uint256()));
    }

    if version_satisfies(compiler_version, ">=0.8.24") {
        members.push(("blobbasefee".to_string(), uint256()));
    }

    TypeNode::BuiltinStruct(BuiltinStructType {
        name: "block".to_string(),
        members,
    })
}

// ─── TX ──────────────────────────────────────────────────────────────────────

/// Create the built-in `tx` struct type.
/// Requires Solidity >= 0.6.0.
pub fn tx_type(compiler_version: &str) -> TypeNode {
    let origin_type = if version_satisfies(compiler_version, ">=0.8.0") {
        addr()
    } else {
        // 0.6.0 ..< 0.8.0: address payable
        addr_payable()
    };

    let members = vec![
        ("origin".to_string(), origin_type),
        ("gasprice".to_string(), uint256()),
    ];

    TypeNode::BuiltinStruct(BuiltinStructType {
        name: "tx".to_string(),
        members,
    })
}

// ─── ABI ─────────────────────────────────────────────────────────────────────

/// Create the built-in `abi` struct type.
/// Requires Solidity >= 0.6.0.
pub fn abi_type(compiler_version: &str) -> TypeNode {
    let mut members = vec![
        ("encode".to_string(), builtin_fn("encode", vec![trest("T")], vec![bytes_mem()])),
        ("encodePacked".to_string(), builtin_fn("encodePacked", vec![trest("T")], vec![bytes_mem()])),
        ("encodeWithSelector".to_string(), builtin_fn(
            "encodeWithSelector",
            vec![bytes4(), trest("T")],
            vec![bytes_mem()],
        )),
        ("encodeWithSignature".to_string(), builtin_fn(
            "encodeWithSignature",
            vec![string_mem(), trest("T")],
            vec![bytes_mem()],
        )),
        ("decode".to_string(), builtin_fn(
            "decode",
            vec![bytes_mem()],
            vec![], // polymorphic return
        )),
    ];

    // abi.encodeCall (>= 0.8.11)
    if version_satisfies(compiler_version, ">=0.8.11") {
        members.push(("encodeCall".to_string(), builtin_fn(
            "encodeCall",
            vec![tvar("TFunPtr"), trest("T")],
            vec![bytes_mem()],
        )));
    }

    TypeNode::BuiltinStruct(BuiltinStructType {
        name: "abi".to_string(),
        members,
    })
}

// ─── ADDRESS BUILTINS ────────────────────────────────────────────────────────

/// Address member builtins for >= 0.6.0 non-payable addresses.
pub fn address06_builtins(compiler_version: &str) -> BuiltinStructType {
    let call_ret = vec![bool_t(), bytes_mem()];

    let mut members = vec![
        ("balance".to_string(), uint256()),
    ];

    if version_satisfies(compiler_version, ">=0.8.0") {
        members.push(("code".to_string(), bytes_mem()));
        members.push(("codehash".to_string(), bytes32()));
    }

    members.push(("call".to_string(), builtin_fn("call", vec![bytes_mem()], call_ret.clone())));
    members.push(("delegatecall".to_string(), builtin_fn("delegatecall", vec![bytes_mem()], call_ret.clone())));
    members.push(("staticcall".to_string(), builtin_fn("staticcall", vec![bytes_mem()], call_ret)));

    BuiltinStructType {
        name: "address".to_string(),
        members,
    }
}

/// Address member builtins for >= 0.6.0 payable addresses.
pub fn address06_payable_builtins(compiler_version: &str) -> BuiltinStructType {
    let call_ret = vec![bool_t(), bytes_mem()];

    let mut members = vec![
        ("balance".to_string(), uint256()),
    ];

    if version_satisfies(compiler_version, ">=0.8.0") {
        members.push(("code".to_string(), bytes_mem()));
        members.push(("codehash".to_string(), bytes32()));
    }

    members.push(("call".to_string(), builtin_fn("call", vec![bytes_mem()], call_ret.clone())));
    members.push(("delegatecall".to_string(), builtin_fn("delegatecall", vec![bytes_mem()], call_ret.clone())));
    members.push(("staticcall".to_string(), builtin_fn("staticcall", vec![bytes_mem()], call_ret)));
    members.push(("transfer".to_string(), builtin_fn("transfer", vec![uint256()], vec![])));
    members.push(("send".to_string(), builtin_fn("send", vec![uint256()], vec![bool_t()])));

    BuiltinStructType {
        name: "address payable".to_string(),
        members,
    }
}

/// Get the address builtins for a given address type and compiler version.
/// Requires Solidity >= 0.6.0.
pub fn get_address_builtins(payable: bool, compiler_version: &str) -> BuiltinStructType {
    if payable {
        address06_payable_builtins(compiler_version)
    } else {
        address06_builtins(compiler_version)
    }
}

// ─── TYPE(T) BUILTINS ────────────────────────────────────────────────────────

/// type(uint/int) → BuiltinFunctionType("type", [TypeNameType(TVar("T"))], [BuiltinStructType { min, max }])
pub fn type_int_builtin(compiler_version: &str) -> TypeNode {
    let mut members = Vec::new();

    // min/max only available >= 0.6.8
    if version_satisfies(compiler_version, ">=0.6.8") {
        members.push(("min".to_string(), tvar("T")));
        members.push(("max".to_string(), tvar("T")));
    }

    TypeNode::BuiltinFunction(BuiltinFunctionType {
        name: "type".to_string(),
        parameters: vec![TypeNode::TypeName(TypeNameType {
            inner: Box::new(tvar("T")),
        })],
        returns: vec![TypeNode::BuiltinStruct(BuiltinStructType {
            name: "typeInt".to_string(),
            members,
        })],
    })
}

/// type(Contract) → BuiltinFunctionType("type", [TypeNameType(TVar("T"))], [BuiltinStructType { name, creationCode, runtimeCode }])
pub fn type_contract_builtin(compiler_version: &str) -> TypeNode {
    let mut members = Vec::new();

    if version_satisfies(compiler_version, ">=0.5.5") {
        members.push(("name".to_string(), string_mem()));
    }
    if version_satisfies(compiler_version, ">=0.5.3") {
        members.push(("creationCode".to_string(), bytes_mem()));
        members.push(("runtimeCode".to_string(), bytes_mem()));
    }

    TypeNode::BuiltinFunction(BuiltinFunctionType {
        name: "type".to_string(),
        parameters: vec![TypeNode::TypeName(TypeNameType {
            inner: Box::new(tvar("T")),
        })],
        returns: vec![TypeNode::BuiltinStruct(BuiltinStructType {
            name: "typeContract".to_string(),
            members,
        })],
    })
}

/// type(Interface) → BuiltinFunctionType("type", [TypeNameType(TVar("T"))], [BuiltinStructType { name, creationCode, runtimeCode, interfaceId }])
pub fn type_interface_builtin(compiler_version: &str) -> TypeNode {
    let mut members = Vec::new();

    if version_satisfies(compiler_version, ">=0.5.5") {
        members.push(("name".to_string(), string_mem()));
    }
    if version_satisfies(compiler_version, ">=0.5.3") {
        members.push(("creationCode".to_string(), bytes_mem()));
        members.push(("runtimeCode".to_string(), bytes_mem()));
    }
    if version_satisfies(compiler_version, ">=0.6.7") {
        members.push(("interfaceId".to_string(), bytes4()));
    }

    TypeNode::BuiltinFunction(BuiltinFunctionType {
        name: "type".to_string(),
        parameters: vec![TypeNode::TypeName(TypeNameType {
            inner: Box::new(tvar("T")),
        })],
        returns: vec![TypeNode::BuiltinStruct(BuiltinStructType {
            name: "typeInterface".to_string(),
            members,
        })],
    })
}

// ─── GLOBAL BUILTINS ─────────────────────────────────────────────────────────

/// Global built-in functions and variables available in Solidity.
/// Requires Solidity >= 0.6.0.
pub fn global_builtins(compiler_version: &str) -> Vec<(String, TypeNode)> {
    let mut builtins = Vec::new();

    // abi
    builtins.push(("abi".to_string(), abi_type(compiler_version)));

    // block, tx, msg
    builtins.push(("block".to_string(), block_type(compiler_version)));
    builtins.push(("tx".to_string(), tx_type(compiler_version)));
    builtins.push(("msg".to_string(), msg_type(compiler_version)));

    // gasleft
    builtins.push(("gasleft".to_string(), builtin_fn("gasleft", vec![], vec![uint256()])));

    // blockhash
    builtins.push(("blockhash".to_string(), builtin_fn("blockhash", vec![uint256()], vec![bytes32()])));

    // blobhash (>= 0.8.24)
    if version_satisfies(compiler_version, ">=0.8.24") {
        builtins.push(("blobhash".to_string(), builtin_fn("blobhash", vec![uint256()], vec![bytes32()])));
    }

    // assert
    builtins.push(("assert".to_string(), builtin_fn("assert", vec![bool_t()], vec![])));

    // now (deprecated < 0.7.0)
    if version_satisfies(compiler_version, "<0.7.0") {
        builtins.push(("now".to_string(), uint256()));
    }

    // Math builtins
    builtins.push(("addmod".to_string(), builtin_fn(
        "addmod",
        vec![uint256(), uint256(), uint256()],
        vec![uint256()],
    )));
    builtins.push(("mulmod".to_string(), builtin_fn(
        "mulmod",
        vec![uint256(), uint256(), uint256()],
        vec![uint256()],
    )));

    // Hashing (>= 0.5.0 style: bytes memory parameter)
    builtins.push(("keccak256".to_string(), builtin_fn("keccak256", vec![bytes_mem()], vec![bytes32()])));
    builtins.push(("sha256".to_string(), builtin_fn("sha256", vec![bytes_mem()], vec![bytes32()])));
    builtins.push(("ripemd160".to_string(), builtin_fn("ripemd160", vec![bytes_mem()], vec![bytes20()])));

    // ecrecover
    builtins.push(("ecrecover".to_string(), builtin_fn(
        "ecrecover",
        vec![bytes32(), uint8(), bytes32(), bytes32()],
        vec![addr()],
    )));

    // selfdestruct (address payable parameter since 0.5.0)
    builtins.push(("selfdestruct".to_string(), builtin_fn(
        "selfdestruct",
        vec![addr_payable()],
        vec![],
    )));

    // log0..log4 (< 0.8.0)
    if version_satisfies(compiler_version, "<0.8.0") {
        for i in 0..=4u8 {
            let mut params = vec![bytes32()];
            for _ in 0..i {
                params.push(bytes32());
            }
            builtins.push((format!("log{}", i), builtin_fn(&format!("log{}", i), params, vec![])));
        }
    }

    builtins
}
