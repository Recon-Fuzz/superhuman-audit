use crate::ast::constants::*;
use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::ASTNode;
use num_bigint::BigInt;
use serde::{Deserialize, Serialize};

/// The main type hierarchy for Solidity type inference.
/// Mirrors the TypeScript TypeNode class hierarchy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TypeNode {
    /// Integer type (uint8..uint256, int8..int256).
    Int(IntType),
    /// Fixed-point type (fixedMxN, ufixedMxN).
    FixedPoint(FixedPointType),
    /// Boolean type.
    Bool,
    /// Address type (with optional payable).
    Address(AddressType),
    /// Fixed-size byte array (bytes1..bytes32).
    FixedBytes(FixedBytesType),
    /// Dynamic bytes type.
    Bytes(BytesLocationType),
    /// String type.
    StringType(StringLocationType),
    /// Array type.
    Array(ArrayType),
    /// Mapping type.
    Mapping(MappingType),
    /// Tuple type.
    Tuple(TupleType),
    /// Function type.
    Function(FunctionType),
    /// Pointer/reference type (wraps another type with a data location).
    Pointer(PointerType),
    /// User-defined type (struct, enum, contract, user-defined value type).
    UserDefined(UserDefinedType),
    /// Built-in function type (e.g., require, assert, keccak256).
    BuiltinFunction(BuiltinFunctionType),
    /// Built-in struct type (e.g., msg, block, tx).
    BuiltinStruct(BuiltinStructType),
    /// Event type.
    Event(EventType),
    /// Error type.
    Error(ErrorType),
    /// Modifier type.
    Modifier(ModifierType),
    /// Super type (for `super` keyword).
    Super(SuperType),
    /// Type-of-type (for `type(X)` expressions).
    TypeName(TypeNameType),
    /// Integer literal type (unbounded precision).
    IntLiteral(IntLiteralType),
    /// Rational literal type.
    RationalLiteral(RationalLiteralType),
    /// String literal type.
    StringLiteral(StringLiteralType),
    /// Import reference type.
    ImportRef(ImportRefType),
    /// Module type (for imported source units).
    Module(ModuleType),
    /// Magic type (for `type(X)` built-in members).
    Magic(MagicType),
    /// Type variable for polymorphic built-ins (e.g., T in `type(T)`).
    TVar(TVarType),
    /// Rest/variadic type variable (e.g., T... in `abi.encode(T...)`).
    TRest(TRestType),
    /// Set of overloaded function definitions.
    FunctionSet(FunctionSetType),
}

impl TypeNode {
    /// Pretty-print the type with context awareness (resolves UserDefined prefixes).
    pub fn pp_with_ctx(&self, ctx: &ASTContext) -> String {
        match self {
            TypeNode::UserDefined(ud) => {
                match ctx.locate(ud.definition) {
                    Some(ASTNode::ContractDefinition(cd)) => {
                        if cd.kind == ContractKind::Library {
                            format!("library {}", ud.name)
                        } else {
                            format!("contract {}", ud.name)
                        }
                    }
                    Some(ASTNode::StructDefinition(_)) => format!("struct {}", ud.name),
                    Some(ASTNode::EnumDefinition(_)) => format!("enum {}", ud.name),
                    _ => ud.name.clone(),
                }
            }
            _ => self.pp(),
        }
    }

    /// Pretty-print the type.
    pub fn pp(&self) -> String {
        match self {
            TypeNode::Int(t) => t.pp(),
            TypeNode::FixedPoint(t) => t.pp(),
            TypeNode::Bool => "bool".to_string(),
            TypeNode::Address(t) => t.pp(),
            TypeNode::FixedBytes(t) => format!("bytes{}", t.size),
            TypeNode::Bytes(_) => "bytes".to_string(),
            TypeNode::StringType(_) => "string".to_string(),
            TypeNode::Array(t) => t.pp(),
            TypeNode::Mapping(t) => t.pp(),
            TypeNode::Tuple(t) => t.pp(),
            TypeNode::Function(t) => t.pp(),
            TypeNode::Pointer(t) => t.pp(),
            TypeNode::UserDefined(t) => t.name.clone(),
            TypeNode::BuiltinFunction(t) => {
                let params: Vec<String> = t.parameters.iter().map(|p| p.pp()).collect();
                let rets: Vec<String> = t.returns.iter().map(|r| r.pp()).collect();
                if rets.is_empty() {
                    format!("builtin_function {}({})", t.name, params.join(","))
                } else {
                    format!(
                        "builtin_function {}({}) returns ({})",
                        t.name,
                        params.join(","),
                        rets.join(",")
                    )
                }
            }
            TypeNode::BuiltinStruct(t) => t.name.clone(),
            TypeNode::Event(t) => {
                let params: Vec<String> = t.parameters.iter().map(|p| p.pp()).collect();
                format!("event {}({})", t.name, params.join(","))
            }
            TypeNode::Error(t) => {
                let params: Vec<String> = t.parameters.iter().map(|p| p.pp()).collect();
                format!("error {}({})", t.name, params.join(","))
            }
            TypeNode::Modifier(t) => {
                let params: Vec<String> = t.parameters.iter().map(|p| p.pp()).collect();
                format!("modifier {}({})", t.name, params.join(","))
            }
            // Note: The TS format is `super(ContractName#id)` but we only have
            // `contract_id` here and pp() has no access to ASTContext to resolve
            // the contract name. Use pp_with_ctx() for the full TS-compatible format.
            TypeNode::Super(t) => format!("super({})", t.contract_id),
            TypeNode::TypeName(t) => format!("type({})", t.inner.pp()),
            TypeNode::IntLiteral(t) => match &t.value {
                Some(v) => format!("int_const {v}"),
                None => "int_const".to_string(),
            },
            TypeNode::RationalLiteral(t) => match (&t.numerator, &t.denominator) {
                (Some(n), Some(d)) => format!("rational_const {n} / {d}"),
                _ => "rational_const".to_string(),
            },
            TypeNode::StringLiteral(t) => {
                let prefix = match &t.kind {
                    Some(StringLiteralKind::HexString) => "literal_hex_string",
                    _ => "literal_string",
                };
                match &t.value {
                    Some(v) => format!("{} \"{}\"", prefix, v),
                    None => prefix.to_string(),
                }
            }
            TypeNode::ImportRef(t) => match (&t.path, &t.alias) {
                (Some(p), Some(a)) => format!("<import {} as {}>", p, a),
                (Some(p), None) => format!("<import {}>", p),
                _ => "import".to_string(),
            },
            TypeNode::Module(_) => "module".to_string(),
            TypeNode::Magic(t) => format!("magic({})", t.name),
            TypeNode::TVar(t) => format!("<TVar {}>", t.name),
            TypeNode::TRest(t) => format!("<TRest {}>", t.name),
            TypeNode::FunctionSet(t) => t.pp(),
        }
    }

    /// TS-compatible type equality.
    ///
    /// Unlike the derived `PartialEq` (which compares all fields), this matches
    /// the TypeScript `solc-typed-ast` semantics:
    /// - `UserDefined` types are compared by `definition` (node ID) only, not by `name`.
    /// - All other variants delegate to the standard `PartialEq`.
    pub fn type_eq(&self, other: &TypeNode) -> bool {
        match (self, other) {
            (TypeNode::UserDefined(a), TypeNode::UserDefined(b)) => {
                a.definition == b.definition
            }
            (TypeNode::Pointer(a), TypeNode::Pointer(b)) => {
                a.to.type_eq(&b.to) && a.location == b.location && a.kind == b.kind
            }
            (TypeNode::Array(a), TypeNode::Array(b)) => {
                a.element_type.type_eq(&b.element_type) && a.size == b.size
            }
            (TypeNode::Mapping(a), TypeNode::Mapping(b)) => {
                a.key_type.type_eq(&b.key_type) && a.value_type.type_eq(&b.value_type)
            }
            (TypeNode::Tuple(a), TypeNode::Tuple(b)) => {
                a.elements.len() == b.elements.len()
                    && a.elements.iter().zip(b.elements.iter()).all(|(ae, be)| {
                        match (ae, be) {
                            (Some(at), Some(bt)) => at.type_eq(bt),
                            (None, None) => true,
                            _ => false,
                        }
                    })
            }
            (TypeNode::TypeName(a), TypeNode::TypeName(b)) => a.inner.type_eq(&b.inner),
            _ => self == other,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntType {
    /// Number of bits (8, 16, ..., 256).
    pub n_bits: u16,
    /// Whether signed.
    pub signed: bool,
}

impl IntType {
    pub fn pp(&self) -> String {
        if self.signed {
            format!("int{}", self.n_bits)
        } else {
            format!("uint{}", self.n_bits)
        }
    }

    /// Minimum value for this int type.
    pub fn min(&self) -> BigInt {
        if self.signed {
            -(BigInt::from(1) << (self.n_bits - 1))
        } else {
            BigInt::from(0)
        }
    }

    /// Maximum value for this int type.
    pub fn max(&self) -> BigInt {
        if self.signed {
            (BigInt::from(1) << (self.n_bits - 1)) - 1
        } else {
            (BigInt::from(1) << self.n_bits) - 1
        }
    }

    /// Check if a value fits in this type.
    pub fn fits(&self, value: &BigInt) -> bool {
        *value >= self.min() && *value <= self.max()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixedPointType {
    pub m: u16,
    pub n: u16,
    pub signed: bool,
}

impl FixedPointType {
    pub fn pp(&self) -> String {
        if self.signed {
            format!("fixed{}x{}", self.m, self.n)
        } else {
            format!("ufixed{}x{}", self.m, self.n)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddressType {
    pub payable: bool,
}

impl AddressType {
    pub fn pp(&self) -> String {
        if self.payable {
            "address payable".to_string()
        } else {
            "address".to_string()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixedBytesType {
    /// Size in bytes (1..32).
    pub size: u8,
}

/// Dynamic bytes type with embedded location.
///
/// **Architectural note**: The TS `solc-typed-ast` wraps `bytes` and `string`
/// in `PointerType` to attach a data location, keeping `BytesType`/`StringType`
/// as simple marker types. Our Rust version embeds the location directly in the
/// type struct instead. This is intentional — the difference is handled correctly
/// in `specialize_type` / `generalize_type`, which wrap/unwrap `PointerType` as
/// needed. The net effect is equivalent behavior without an extra indirection layer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BytesLocationType {
    pub location: DataLocation,
}

/// Dynamic string type with embedded location.
///
/// See [`BytesLocationType`] for the architectural note on why location is
/// embedded here rather than using a wrapping `PointerType` as in the TS version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StringLocationType {
    pub location: DataLocation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArrayType {
    pub element_type: Box<TypeNode>,
    /// Size for fixed-size arrays, None for dynamic.
    pub size: Option<BigInt>,
}

impl ArrayType {
    pub fn pp(&self) -> String {
        match &self.size {
            Some(s) => format!("{}[{}]", self.element_type.pp(), s),
            None => format!("{}[]", self.element_type.pp()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MappingType {
    pub key_type: Box<TypeNode>,
    pub value_type: Box<TypeNode>,
}

impl MappingType {
    pub fn pp(&self) -> String {
        format!(
            "mapping({} => {})",
            self.key_type.pp(),
            self.value_type.pp()
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TupleType {
    pub elements: Vec<Option<TypeNode>>,
}

impl TupleType {
    pub fn pp(&self) -> String {
        let parts: Vec<String> = self
            .elements
            .iter()
            .map(|e| match e {
                Some(t) => t.pp(),
                None => "".to_string(),
            })
            .collect();
        format!("tuple({})", parts.join(","))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FunctionType {
    pub name: Option<String>,
    pub parameters: Vec<TypeNode>,
    pub returns: Vec<TypeNode>,
    pub visibility: FunctionVisibility,
    pub state_mutability: FunctionStateMutability,
    /// Whether there's an implicit first argument (e.g., `this` for library functions).
    pub implicit_first_arg: bool,
}

impl FunctionType {
    pub fn pp(&self) -> String {
        let params: Vec<String> = self.parameters.iter().map(|t| t.pp()).collect();
        let rets: Vec<String> = self.returns.iter().map(|t| t.pp()).collect();
        let mut s = match &self.name {
            Some(name) => format!("function {}({})", name, params.join(",")),
            None => format!("function({})", params.join(",")),
        };
        if !matches!(self.state_mutability, FunctionStateMutability::NonPayable) {
            s.push_str(&format!(" {}", self.state_mutability));
        }
        if !matches!(self.visibility, FunctionVisibility::Internal | FunctionVisibility::Default) {
            s.push_str(&format!(" {}", self.visibility));
        }
        if !rets.is_empty() {
            s.push_str(&format!(" returns ({})", rets.join(",")));
        }
        s
    }
}

/// The kind of pointer (how the reference relates to the underlying data).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PointerKind {
    /// A reference (default).
    Ref,
    /// A pointer.
    Pointer,
    /// A slice (calldata arrays).
    Slice,
}

impl Default for PointerKind {
    fn default() -> Self {
        PointerKind::Ref
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PointerType {
    pub to: Box<TypeNode>,
    pub location: DataLocation,
    #[serde(default)]
    pub kind: PointerKind,
}

impl PointerType {
    pub fn pp(&self) -> String {
        format!("{} {}", self.to.pp(), self.location)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserDefinedType {
    pub name: String,
    /// Node ID of the definition (StructDefinition, EnumDefinition, ContractDefinition, etc.).
    pub definition: NodeId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuiltinFunctionType {
    pub name: String,
    pub parameters: Vec<TypeNode>,
    pub returns: Vec<TypeNode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuiltinStructType {
    pub name: String,
    pub members: Vec<(String, TypeNode)>,
}

impl BuiltinStructType {
    /// Look up a member by name (simple non-versioned lookup).
    pub fn get_field(&self, name: &str) -> Option<&TypeNode> {
        self.members.iter().find(|(n, _)| n == name).map(|(_, t)| t)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventType {
    pub name: String,
    pub parameters: Vec<TypeNode>,
    pub definition: NodeId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorType {
    pub name: String,
    pub parameters: Vec<TypeNode>,
    pub definition: NodeId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModifierType {
    pub name: String,
    pub parameters: Vec<TypeNode>,
    pub definition: NodeId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SuperType {
    pub contract_id: NodeId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeNameType {
    pub inner: Box<TypeNode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntLiteralType {
    pub value: Option<BigInt>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RationalLiteralType {
    pub numerator: Option<BigInt>,
    pub denominator: Option<BigInt>,
}

/// The kind of string literal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum StringLiteralKind {
    String,
    UnicodeString,
    HexString,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StringLiteralType {
    pub value: Option<String>,
    #[serde(default)]
    pub kind: Option<StringLiteralKind>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportRefType {
    pub source_unit: NodeId,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub alias: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleType {
    pub source_unit: NodeId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MagicType {
    pub name: String,
    pub members: Vec<(String, TypeNode)>,
}

/// Type variable — represents a single polymorphic type parameter.
/// Used in built-in signatures like `type(T)` where T is resolved at use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TVarType {
    pub name: String,
}

/// Rest/variadic type variable — matches zero or more types.
/// Always appears as the last parameter. Used in `abi.encode(T...)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TRestType {
    pub name: String,
}

/// A set of overloaded function definitions.
/// Used when a name resolves to multiple function implementations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FunctionSetType {
    pub defs: Vec<TypeNode>,
}

impl FunctionSetType {
    pub fn pp(&self) -> String {
        let parts: Vec<String> = self.defs.iter().map(|d| d.pp()).collect();
        format!("function_set {{ {} }}", parts.join(", "))
    }

    /// Merge another function-like type into this set.
    pub fn merge(mut self, other: TypeNode) -> Self {
        match other {
            TypeNode::FunctionSet(fs) => {
                self.defs.extend(fs.defs);
            }
            TypeNode::Function(_) | TypeNode::BuiltinFunction(_) => {
                self.defs.push(other);
            }
            _ => {}
        }
        self
    }
}

// ─── Type Utilities ──────────────────────────────────────────────────────────

/// Check if a type is a reference type (needs storage/memory/calldata location).
///
/// Note: UserDefined is only a reference type when it's a struct.
/// Without context, we can't distinguish, so callers with context should use
/// `is_reference_type_with_ctx` instead.
pub fn is_reference_type(t: &TypeNode) -> bool {
    matches!(
        t,
        TypeNode::Array(_)
            | TypeNode::Mapping(_)
            | TypeNode::Bytes(_)
            | TypeNode::StringType(_)
    )
}

/// Check if a type is a reference type with context awareness.
/// UserDefined types are only reference types when they refer to StructDefinition.
pub fn is_reference_type_with_ctx(t: &TypeNode, ctx: &ASTContext) -> bool {
    if is_reference_type(t) {
        return true;
    }
    if let TypeNode::UserDefined(ud) = t {
        return matches!(ctx.locate(ud.definition), Some(ASTNode::StructDefinition(_)));
    }
    false
}

/// Mark the first argument of a function type as implicit (for using-for).
pub fn mark_first_arg_implicit(t: TypeNode) -> TypeNode {
    match t {
        TypeNode::Function(mut ft) => {
            ft.implicit_first_arg = true;
            TypeNode::Function(ft)
        }
        TypeNode::FunctionSet(fs) => {
            let defs = fs.defs.into_iter().map(mark_first_arg_implicit).collect();
            TypeNode::FunctionSet(FunctionSetType { defs })
        }
        other => other,
    }
}

/// Generalize a type by stripping its data location.
/// Returns the generalized type and the original location (if any).
pub fn generalize_type(t: &TypeNode) -> (TypeNode, Option<DataLocation>) {
    match t {
        // Bare Bytes/StringType with embedded location → strip location to Default
        TypeNode::Bytes(_) => (
            TypeNode::Bytes(BytesLocationType { location: DataLocation::Default }),
            None,
        ),
        TypeNode::StringType(_) => (
            TypeNode::StringType(StringLocationType { location: DataLocation::Default }),
            None,
        ),
        TypeNode::Pointer(p) => {
            // Pointer(Bytes/StringType) → unwrap to bare Bytes/StringType(Default)
            match p.to.as_ref() {
                TypeNode::Bytes(_) => (
                    TypeNode::Bytes(BytesLocationType { location: DataLocation::Default }),
                    Some(p.location),
                ),
                TypeNode::StringType(_) => (
                    TypeNode::StringType(StringLocationType { location: DataLocation::Default }),
                    Some(p.location),
                ),
                _ => {
                    let (inner, _) = generalize_type(&p.to);
                    (inner, Some(p.location))
                }
            }
        }
        TypeNode::Array(arr) => {
            let (elem, _) = generalize_type(&arr.element_type);
            (
                TypeNode::Array(ArrayType {
                    element_type: Box::new(elem),
                    size: arr.size.clone(),
                }),
                None,
            )
        }
        TypeNode::Mapping(m) => {
            let (key, _) = generalize_type(&m.key_type);
            let (val, _) = generalize_type(&m.value_type);
            (
                TypeNode::Mapping(MappingType {
                    key_type: Box::new(key),
                    value_type: Box::new(val),
                }),
                Some(DataLocation::Storage),
            )
        }
        TypeNode::TypeName(tn) => {
            // Strip TypeNameType wrapper entirely (match TS behavior)
            generalize_type(&tn.inner)
        }
        TypeNode::Tuple(tup) => {
            let elements: Vec<Option<TypeNode>> = tup
                .elements
                .iter()
                .map(|e| e.as_ref().map(|t| generalize_type(t).0))
                .collect();
            (TypeNode::Tuple(TupleType { elements }), None)
        }
        _ => (t.clone(), None),
    }
}

/// Specialize a type by adding a data location (recursive).
/// For UserDefined types, always wraps in Pointer (caller should check struct vs enum).
pub fn specialize_type(t: TypeNode, location: DataLocation) -> TypeNode {
    specialize_type_impl(t, location, true)
}

/// Specialize a type by adding a data location (context-aware).
/// Only wraps UserDefined in Pointer if it's a StructDefinition.
pub fn specialize_type_with_ctx(t: TypeNode, location: DataLocation, ctx: &ASTContext) -> TypeNode {
    match &t {
        TypeNode::UserDefined(ud) => {
            if matches!(ctx.locate(ud.definition), Some(ASTNode::StructDefinition(_))) {
                TypeNode::Pointer(PointerType {
                    to: Box::new(t),
                    location,
                    kind: PointerKind::Ref,
                })
            } else {
                // Enums, contracts, UDVTs are value types — don't wrap
                t
            }
        }
        _ => specialize_type_impl(t, location, true),
    }
}

fn specialize_type_impl(t: TypeNode, location: DataLocation, wrap_user_defined: bool) -> TypeNode {
    match &t {
        TypeNode::Bytes(_) | TypeNode::StringType(_) => TypeNode::Pointer(PointerType {
            to: Box::new(t),
            location,
            kind: PointerKind::Ref,
        }),
        TypeNode::Array(arr) => {
            let elem = specialize_type_impl((*arr.element_type).clone(), location, wrap_user_defined);
            TypeNode::Pointer(PointerType {
                to: Box::new(TypeNode::Array(ArrayType {
                    element_type: Box::new(elem),
                    size: arr.size.clone(),
                })),
                location,
                kind: PointerKind::Ref,
            })
        }
        TypeNode::UserDefined(_ud) if wrap_user_defined => {
            TypeNode::Pointer(PointerType {
                to: Box::new(t),
                location,
                kind: PointerKind::Ref,
            })
        }
        TypeNode::Mapping(m) => {
            let key = specialize_type_impl((*m.key_type).clone(), DataLocation::Memory, wrap_user_defined);
            let val = specialize_type_impl((*m.value_type).clone(), DataLocation::Storage, wrap_user_defined);
            TypeNode::Pointer(PointerType {
                to: Box::new(TypeNode::Mapping(MappingType {
                    key_type: Box::new(key),
                    value_type: Box::new(val),
                })),
                location: DataLocation::Storage,
                kind: PointerKind::Ref,
            })
        }
        _ if is_reference_type(&t) => TypeNode::Pointer(PointerType {
            to: Box::new(t),
            location,
            kind: PointerKind::Ref,
        }),
        _ => t,
    }
}

/// Find the smallest unsigned integer type that fits both values.
pub fn smallest_fitting_uint(a: &BigInt, b: &BigInt) -> Option<IntType> {
    let max_val = std::cmp::max(a, b);
    for bits in (8..=256).step_by(8) {
        let t = IntType {
            n_bits: bits,
            signed: false,
        };
        if t.fits(max_val) {
            return Some(t);
        }
    }
    None
}

/// Find the smallest integer type (signed or unsigned) that fits both values.
pub fn smallest_fitting_type(a: &BigInt, b: &BigInt) -> Option<IntType> {
    let min_val = std::cmp::min(a, b);
    let max_val = std::cmp::max(a, b);
    let zero = BigInt::from(0);

    // Try unsigned first if both non-negative
    if *min_val >= zero {
        return smallest_fitting_uint(a, b);
    }

    // Need signed
    for bits in (8..=256).step_by(8) {
        let t = IntType {
            n_bits: bits,
            signed: true,
        };
        if t.fits(min_val) && t.fits(max_val) {
            return Some(t);
        }
    }
    None
}

/// Merge two function-like types into a FunctionSetType.
pub fn merge_fun_types(a: TypeNode, b: TypeNode) -> TypeNode {
    let mut defs = Vec::new();
    match a {
        TypeNode::FunctionSet(fs) => defs.extend(fs.defs),
        TypeNode::Function(_) | TypeNode::BuiltinFunction(_) => defs.push(a),
        _ => {}
    }
    match b {
        TypeNode::FunctionSet(fs) => defs.extend(fs.defs),
        TypeNode::Function(_) | TypeNode::BuiltinFunction(_) => defs.push(b),
        _ => {}
    }
    TypeNode::FunctionSet(FunctionSetType { defs })
}
