use std::collections::HashMap;

use num_bigint::BigInt;
use num_traits::{One, Zero};
use once_cell::sync::Lazy;

use crate::ast::constants::*;
use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::*;
use super::type_node::*;

// ─── Named Constants ────────────────────────────────────────────────────────

/// Built-in low-level call functions on address types.
pub const CALL_BUILTINS: &[&str] = &[
    "call", "callcode", "staticcall", "delegatecall", "transfer", "send",
];

/// Binary operator groups for semantic analysis.
pub struct BinaryOperatorGroups;

impl BinaryOperatorGroups {
    pub const ARITHMETIC: &[&str] = &["+", "-", "*", "/", "%", "**"];
    pub const BITWISE: &[&str] = &["<<", ">>", "&", "|", "^"];
    pub const COMPARISON: &[&str] = &["<", ">", "<=", ">="];
    pub const EQUALITY: &[&str] = &["==", "!="];
    pub const LOGICAL: &[&str] = &["&&", "||"];
}

/// Subdenomination multipliers for ether and time units.
pub static SUBDENOMINATION_MULTIPLIERS: Lazy<HashMap<&'static str, BigInt>> = Lazy::new(|| {
    let mut m = HashMap::new();
    // Time units
    m.insert("seconds", BigInt::from(1u64));
    m.insert("minutes", BigInt::from(60u64));
    m.insert("hours", BigInt::from(3600u64));
    m.insert("days", BigInt::from(86400u64));
    m.insert("weeks", BigInt::from(604800u64));
    m.insert("years", BigInt::from(31536000u64));
    // Ether units
    m.insert("wei", BigInt::from(1u64));
    m.insert("gwei", BigInt::from(1_000_000_000u64));
    m.insert("szabo", BigInt::from(1_000_000_000_000u64));
    m.insert("finney", BigInt::from(1_000_000_000_000_000u64));
    m.insert("ether", BigInt::from(1_000_000_000_000_000_000u64));
    m
});

/// Find the smallest unsigned integer type that fits a given value.
pub fn smallest_uint_for(val: &BigInt) -> Option<IntType> {
    if *val < BigInt::zero() {
        return None;
    }
    for bits in (8..=256).step_by(8) {
        let t = IntType {
            n_bits: bits,
            signed: false,
        };
        if t.fits(val) {
            return Some(t);
        }
    }
    None
}

/// Find the smallest signed integer type that fits a given value.
pub fn smallest_int_for(val: &BigInt) -> Option<IntType> {
    for bits in (8..=256).step_by(8) {
        let t = IntType {
            n_bits: bits,
            signed: true,
        };
        if t.fits(val) {
            return Some(t);
        }
    }
    None
}

/// Clamp an integer value to fit within a given integer type (modular arithmetic).
pub fn clamp_int_to_type(val: &BigInt, typ: &IntType) -> BigInt {
    let total = BigInt::one() << typ.n_bits;
    let modded = ((val % &total) + &total) % &total;
    if typ.signed {
        let half = BigInt::one() << (typ.n_bits - 1);
        if modded >= half {
            modded - total
        } else {
            modded
        }
    } else {
        modded
    }
}

/// Find the smallest integer type (signed or unsigned) that fits a single value.
///
/// For non-negative values, returns the smallest uint type.
/// For negative values, returns the smallest int type.
/// Returns `None` if the value exceeds int256/uint256 range.
pub fn smallest_fitting_type_for_value(val: &BigInt) -> Option<IntType> {
    if *val < BigInt::zero() {
        // Need signed type
        smallest_int_for(val)
    } else {
        // Try unsigned first
        smallest_uint_for(val)
    }
}

/// Parse a decimal string like "2.5" into (numerator, denominator).
///
/// Returns `None` if the string doesn't contain a decimal point or can't be parsed.
pub fn decimal_to_rational(val: &str) -> Option<(BigInt, BigInt)> {
    let parts: Vec<&str> = val.splitn(2, '.').collect();
    if parts.len() != 2 {
        return None;
    }

    let int_part: BigInt = if parts[0].is_empty() {
        BigInt::zero()
    } else {
        parts[0].parse().ok()?
    };

    let frac_str = parts[1];
    if frac_str.is_empty() {
        return Some((int_part, BigInt::one()));
    }

    let frac_digits = frac_str.len() as u32;
    let frac_val: BigInt = frac_str.parse().ok()?;
    let denom = BigInt::from(10u64).pow(frac_digits);
    let numer = &int_part * &denom + &frac_val;

    // Simplify by GCD
    let g = gcd(&numer, &denom);
    if g > BigInt::one() {
        Some((numer / &g, denom / &g))
    } else {
        Some((numer, denom))
    }
}

/// Compute the integer type needed to represent an enum with `member_count` members.
///
/// Returns the smallest uint type that fits values 0..(member_count - 1).
pub fn enum_to_int_type(member_count: usize) -> IntType {
    if member_count == 0 {
        return IntType {
            n_bits: 8,
            signed: false,
        };
    }
    let max_val = BigInt::from(member_count - 1);
    smallest_uint_for(&max_val).unwrap_or(IntType {
        n_bits: 256,
        signed: false,
    })
}

/// Check if a type can be implicitly cast to another (full TS port).
///
/// Mirrors the TypeScript `castable()` from utils.ts.
pub fn castable(from: &TypeNode, to: &TypeNode, _version: &str) -> bool {
    // 1. Type equality (uses definition-only comparison for UserDefined)
    if from.type_eq(to) {
        return true;
    }

    // 2. Fixed-to-dynamic array cast in storage
    if let (TypeNode::Pointer(from_p), TypeNode::Pointer(to_p)) = (from, to) {
        if let (TypeNode::Array(from_arr), TypeNode::Array(to_arr)) =
            (from_p.to.as_ref(), to_p.to.as_ref())
        {
            if from_arr.size.is_some()
                && to_arr.size.is_none()
                && to_p.location == DataLocation::Storage
                && from_arr.element_type == to_arr.element_type
            {
                return true;
            }
        }
    }

    // 3. Pointer equivalence (same inner type, different location)
    if let (TypeNode::Pointer(from_p), TypeNode::Pointer(to_p)) = (from, to) {
        if from_p.to == to_p.to {
            return true;
        }
    }

    // 4. StringLiteral → FixedBytes | String | Bytes (bare or Pointer-wrapped)
    if matches!(from, TypeNode::StringLiteral(_)) {
        if matches!(to, TypeNode::FixedBytes(_)) {
            return true;
        }
        // Bare StringType/Bytes
        if matches!(to, TypeNode::StringType(_) | TypeNode::Bytes(_)) {
            return true;
        }
        // Pointer-wrapped StringType/Bytes
        if let TypeNode::Pointer(to_p) = to {
            if matches!(to_p.to.as_ref(), TypeNode::StringType(_) | TypeNode::Bytes(_)) {
                return true;
            }
        }
    }

    // 5. IntLiteral casting
    if let TypeNode::IntLiteral(from_lit) = from {
        if let Some(ref val) = from_lit.value {
            // IntLiteral → FixedBytes (only non-negative fits)
            if let TypeNode::FixedBytes(to_fb) = to {
                if fits_n_bytes(val, to_fb.size, false) {
                    return true;
                }
            }

            // IntLiteral → IntType
            if let TypeNode::Int(to_int) = to {
                if to_int.fits(val) {
                    return true;
                }
            }

        }
    }

    // 6. Address payable → Address (non-payable)
    if let (TypeNode::Address(_), TypeNode::Address(to_addr)) = (from, to) {
        if !to_addr.payable {
            return true;
        }
    }

    // 7. FixedBytes upsizing
    if let (TypeNode::FixedBytes(from_fb), TypeNode::FixedBytes(to_fb)) = (from, to) {
        if to_fb.size > from_fb.size {
            return true;
        }
    }

    // 8. Int type widening
    if let TypeNode::Int(from_int) = from {
        if let TypeNode::Int(to_int) = to {
            // Same sign, wider
            if from_int.signed == to_int.signed && from_int.n_bits < to_int.n_bits {
                return true;
            }
            // Unsigned → signed (needs wider)
            if !from_int.signed && to_int.signed && from_int.n_bits < to_int.n_bits {
                return true;
            }
        }

        // Unsigned int ≤ 160 bits → address (all versions)
        // Note: only IntLiteralType → AddressType is gated to <0.5.0 (handled above).
        // IntType → AddressType is allowed for all versions.
        if matches!(to, TypeNode::Address(_))
            && !from_int.signed
            && from_int.n_bits <= 160
        {
            return true;
        }
    }

    // 9. Contract → Address or Contract upcasting
    // Without context, we can't verify if it's a ContractDefinition.
    // These are handled by castable_with_ctx when context is available.

    // 10. FunctionType compatibility
    if let (TypeNode::Function(from_fn), TypeNode::Function(to_fn)) = (from, to) {
        if from_fn.parameters == to_fn.parameters
            && from_fn.returns == to_fn.returns
            && from_fn.state_mutability == to_fn.state_mutability
            && function_visibilities_compatible(from_fn.visibility, to_fn.visibility)
        {
            return true;
        }
    }

    false
}

/// Check if a BigInt value fits in N bytes (unsigned or signed two's complement).
fn fits_n_bytes(val: &BigInt, n_bytes: u8, signed: bool) -> bool {
    let n_bits = (n_bytes as u16) * 8;
    let int_type = IntType {
        n_bits,
        signed,
    };
    int_type.fits(val)
}

/// Check if function visibilities are compatible for implicit casting.
///
/// TS logic: a == b || (a == External && isExternallyCallable(b)) ||
///   (b == External && isExternallyCallable(a)) || (a != External && b != External)
fn function_visibilities_compatible(from: FunctionVisibility, to: FunctionVisibility) -> bool {
    if from == to {
        return true;
    }
    use FunctionVisibility::*;
    if from == External && is_visibility_externally_callable(to) {
        return true;
    }
    if to == External && is_visibility_externally_callable(from) {
        return true;
    }
    // Any two non-External visibilities are compatible
    from != External && to != External
}

/// Check if a type can be implicitly cast to another (context-aware version).
///
/// This extends `castable()` with AST context for operations like contract
/// superclass checking and payable fallback detection.
pub fn castable_with_ctx(
    from: &TypeNode,
    to: &TypeNode,
    version: &str,
    ctx: &ASTContext,
) -> bool {
    // First try context-free castable
    if castable(from, to, version) {
        return true;
    }

    // Contract → Address (requires ContractDefinition check)
    if let TypeNode::UserDefined(from_ud) = from {
        if let Some(ASTNode::ContractDefinition(_)) = ctx.locate(from_ud.definition) {
            if let TypeNode::Address(to_addr) = to {
                if !to_addr.payable {
                    // Contract → non-payable address always ok
                    return true;
                }
                // Contract → payable address requires payable fallback/receive
                let fallback_fns = get_fallback_recv_funs(from_ud.definition, ctx);
                return fallback_fns.iter().any(|&fn_id| {
                    matches!(
                        ctx.locate(fn_id),
                        Some(ASTNode::FunctionDefinition(fd))
                            if fd.state_mutability == FunctionStateMutability::Payable
                    )
                });
            }
        }

        // Contract → Contract via linearization
        if let TypeNode::UserDefined(to_ud) = to {
            if let Some(ASTNode::ContractDefinition(from_cd)) = ctx.locate(from_ud.definition) {
                return from_cd
                    .linearized_base_contracts
                    .contains(&to_ud.definition);
            }
        }
    }

    false
}

/// Legacy alias for backward compatibility.
pub fn implicitly_castable(from: &TypeNode, to: &TypeNode) -> bool {
    castable(from, to, "0.8.0")
}

// ─── Utility Functions ───────────────────────────────────────────────────────

/// Get the fully qualified definition name: "Contract.name" or just "name".
pub fn get_fq_def_name(node_id: NodeId, ctx: &ASTContext) -> String {
    let node = match ctx.locate(node_id) {
        Some(n) => n,
        None => return String::new(),
    };

    let name = match node {
        ASTNode::FunctionDefinition(f) => f.name.clone(),
        ASTNode::VariableDeclaration(v) => v.name.clone(),
        ASTNode::StructDefinition(s) => s.name.clone(),
        ASTNode::EnumDefinition(e) => e.name.clone(),
        ASTNode::ErrorDefinition(e) => e.name.clone(),
        ASTNode::EventDefinition(e) => e.name.clone(),
        ASTNode::ModifierDefinition(m) => m.name.clone(),
        ASTNode::ContractDefinition(c) => return c.name.clone(),
        ASTNode::UserDefinedValueTypeDefinition(u) => u.name.clone(),
        _ => return String::new(),
    };

    // Walk up to find containing contract
    if let Some(parent_id) = node.parent_id() {
        if let Some(ASTNode::ContractDefinition(cd)) = ctx.locate(parent_id) {
            return format!("{}.{}", cd.name, name);
        }
    }
    name
}

/// Check if a function visibility is externally callable (External or Public).
pub fn is_visibility_externally_callable(vis: FunctionVisibility) -> bool {
    matches!(vis, FunctionVisibility::External | FunctionVisibility::Public)
}

/// Convert a fixed-bytes type size to the equivalent unsigned integer type.
/// bytesN → uint(N*8)
pub fn fixed_bytes_type_to_int_type(size: u8) -> IntType {
    IntType {
        n_bits: (size as u16) * 8,
        signed: false,
    }
}

/// Get fallback and receive functions from a contract and all its linearized bases.
pub fn get_fallback_recv_funs(contract_id: NodeId, ctx: &ASTContext) -> Vec<NodeId> {
    let cd = match ctx.locate(contract_id) {
        Some(ASTNode::ContractDefinition(cd)) => cd,
        _ => return vec![],
    };

    let mut result = Vec::new();
    for &base_id in &cd.linearized_base_contracts {
        let base_cd = match ctx.locate(base_id) {
            Some(ASTNode::ContractDefinition(cd)) => cd,
            _ => continue,
        };
        for &child_id in &base_cd.children {
            if let Some(ASTNode::FunctionDefinition(fd)) = ctx.locate(child_id) {
                if matches!(fd.kind, FunctionKind::Fallback | FunctionKind::Receive) {
                    result.push(child_id);
                }
            }
        }
    }
    result
}

/// Recursively unwrap single-element tuple expressions.
pub fn strip_singleton_parens(node_id: NodeId, ctx: &ASTContext) -> NodeId {
    if let Some(ASTNode::TupleExpression(te)) = ctx.locate(node_id) {
        if !te.is_inline_array && te.components.len() == 1 {
            if let Some(inner_id) = te.components[0] {
                return strip_singleton_parens(inner_id, ctx);
            }
        }
    }
    node_id
}

/// Infer the common visibility for two function visibilities.
///
/// Returns None if the visibilities are incompatible.
pub fn infer_common_visibility(
    a: FunctionVisibility,
    b: FunctionVisibility,
) -> Option<FunctionVisibility> {
    if a == b {
        return Some(a);
    }
    use FunctionVisibility::*;
    match (a, b) {
        (External, Public) | (Public, External) => Some(External),
        (External, _) | (_, External) => None,
        _ => Some(Internal),
    }
}

/// Check if a type is equal to another (structural equality via PartialEq).
pub fn eq(a: &TypeNode, b: &TypeNode) -> bool {
    a == b
}

/// Check if a value fits in a given int type.
pub fn type_fits(val: &BigInt, typ: &IntType) -> bool {
    typ.fits(val)
}

/// Greatest common divisor (Euclidean algorithm).
fn gcd(a: &BigInt, b: &BigInt) -> BigInt {
    let mut a = if *a < BigInt::zero() { -a.clone() } else { a.clone() };
    let mut b = if *b < BigInt::zero() { -b.clone() } else { b.clone() };
    while b != BigInt::zero() {
        let t = b.clone();
        b = &a % &b;
        a = t;
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_smallest_uint() {
        assert_eq!(
            smallest_uint_for(&BigInt::from(255u32)),
            Some(IntType {
                n_bits: 8,
                signed: false
            })
        );
        assert_eq!(
            smallest_uint_for(&BigInt::from(256u32)),
            Some(IntType {
                n_bits: 16,
                signed: false
            })
        );
    }

    #[test]
    fn test_clamp() {
        let t = IntType {
            n_bits: 8,
            signed: false,
        };
        assert_eq!(clamp_int_to_type(&BigInt::from(256), &t), BigInt::from(0));
        assert_eq!(clamp_int_to_type(&BigInt::from(257), &t), BigInt::from(1));

        let t = IntType {
            n_bits: 8,
            signed: true,
        };
        assert_eq!(
            clamp_int_to_type(&BigInt::from(128), &t),
            BigInt::from(-128)
        );
    }

    #[test]
    fn test_decimal_to_rational() {
        let (n, d) = decimal_to_rational("2.5").unwrap();
        assert_eq!(n, BigInt::from(5));
        assert_eq!(d, BigInt::from(2));
    }

    #[test]
    fn test_enum_to_int_type() {
        assert_eq!(enum_to_int_type(3).n_bits, 8);
        assert_eq!(enum_to_int_type(256).n_bits, 8);
        assert_eq!(enum_to_int_type(257).n_bits, 16);
    }

    /// Port of TS `smallestFittingType()` tests from types/utils.spec.ts
    #[test]
    fn test_smallest_fitting_type_for_value() {
        // 0 → uint8
        assert_eq!(
            smallest_fitting_type_for_value(&BigInt::from(0)),
            Some(IntType { n_bits: 8, signed: false })
        );
        // 1 → uint8
        assert_eq!(
            smallest_fitting_type_for_value(&BigInt::from(1)),
            Some(IntType { n_bits: 8, signed: false })
        );
        // -1 → int8
        assert_eq!(
            smallest_fitting_type_for_value(&BigInt::from(-1)),
            Some(IntType { n_bits: 8, signed: true })
        );
        // -2 → int8
        assert_eq!(
            smallest_fitting_type_for_value(&BigInt::from(-2)),
            Some(IntType { n_bits: 8, signed: true })
        );
        // -128 → int8 (min int8)
        assert_eq!(
            smallest_fitting_type_for_value(&BigInt::from(-128)),
            Some(IntType { n_bits: 8, signed: true })
        );
        // -129 → int16 (exceeds int8)
        assert_eq!(
            smallest_fitting_type_for_value(&BigInt::from(-129)),
            Some(IntType { n_bits: 16, signed: true })
        );
        // 127 → uint8
        assert_eq!(
            smallest_fitting_type_for_value(&BigInt::from(127)),
            Some(IntType { n_bits: 8, signed: false })
        );
        // 128 → uint8 (still fits unsigned)
        assert_eq!(
            smallest_fitting_type_for_value(&BigInt::from(128)),
            Some(IntType { n_bits: 8, signed: false })
        );
        // 255 → uint8 (max uint8)
        assert_eq!(
            smallest_fitting_type_for_value(&BigInt::from(255u32)),
            Some(IntType { n_bits: 8, signed: false })
        );
        // 256 → uint16 (exceeds uint8)
        assert_eq!(
            smallest_fitting_type_for_value(&BigInt::from(256u32)),
            Some(IntType { n_bits: 16, signed: false })
        );
    }

    /// Port of TS boundary tests for uint256/int256 max values
    #[test]
    fn test_smallest_fitting_type_boundaries() {
        // Max uint256: 2^256 - 1
        let max_uint256 = (BigInt::from(1u32) << 256) - BigInt::from(1u32);
        assert_eq!(
            smallest_fitting_type_for_value(&max_uint256),
            Some(IntType { n_bits: 256, signed: false })
        );

        // Exceeds uint256: 2^256
        let exceeds_uint256 = BigInt::from(1u32) << 256;
        assert_eq!(smallest_fitting_type_for_value(&exceeds_uint256), None);

        // Large positive in uint256 range
        let large_positive = (BigInt::from(1u32) << 255) - BigInt::from(1u32);
        assert_eq!(
            smallest_fitting_type_for_value(&large_positive),
            Some(IntType { n_bits: 256, signed: false })
        );

        // Min int256: -(2^255)
        let two_to_255: BigInt = BigInt::from(1u32) << 255;
        let min_int256 = -two_to_255.clone();
        assert_eq!(
            smallest_fitting_type_for_value(&min_int256),
            Some(IntType { n_bits: 256, signed: true })
        );

        // Below int256: -(2^255) - 1
        let below_int256 = -two_to_255 - BigInt::from(1u32);
        assert_eq!(smallest_fitting_type_for_value(&below_int256), None);
    }
}
