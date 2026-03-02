use super::NodeBase;
use crate::ast::constants::*;
use crate::ast::node_id::NodeId;
use alloy_primitives::{Address, FixedBytes, U256, I256};
use indexmap::IndexMap;
use num_bigint::BigInt;
use num_traits::{One, Zero};
use serde::{Deserialize, Serialize};

/// Computed Rust value of a literal expression.
///
/// Produced by `eval_literal()` after parsing the raw string value,
/// applying subdenomination multipliers, and resolving hex encodings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiteralValue {
    /// Integer value (after subdenomination multiplication).
    /// Covers uint/int up to 256 bits.
    Integer(BigInt),
    /// Rational value (non-integer decimals like `2.5`).
    Rational { numerator: BigInt, denominator: BigInt },
    /// Boolean value.
    Bool(bool),
    /// String value (UTF-8).
    String(String),
    /// Raw bytes (from hex strings or invalid UTF-8 sequences).
    Bytes(Vec<u8>),
}

impl LiteralValue {
    /// Try to get the integer value, if this is an integer literal.
    pub fn as_integer(&self) -> Option<&BigInt> {
        match self {
            LiteralValue::Integer(v) => Some(v),
            _ => None,
        }
    }

    /// Try to get the boolean value, if this is a bool literal.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            LiteralValue::Bool(v) => Some(*v),
            _ => None,
        }
    }

    /// Try to get the string value.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            LiteralValue::String(s) => Some(s),
            _ => None,
        }
    }

    /// Try to get the bytes value.
    pub fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            LiteralValue::Bytes(b) => Some(b),
            _ => None,
        }
    }

    // ── Alloy type conversions ───────────────────────────────────────────

    /// Convert to `alloy_primitives::U256`.
    ///
    /// Returns `None` if the value is negative or exceeds 256 bits.
    pub fn to_u256(&self) -> Option<U256> {
        match self {
            LiteralValue::Integer(val) => {
                if *val < BigInt::zero() {
                    return None;
                }
                let (_, bytes) = val.to_bytes_be();
                if bytes.len() > 32 {
                    return None;
                }
                Some(U256::from_be_slice(&bytes))
            }
            _ => None,
        }
    }

    /// Convert to `alloy_primitives::I256`.
    ///
    /// Returns `None` if the value exceeds signed 256-bit range.
    pub fn to_i256(&self) -> Option<I256> {
        match self {
            LiteralValue::Integer(val) => {
                // Use two's complement representation
                let u = self.to_u256();
                if *val >= BigInt::zero() {
                    u.map(|v| I256::try_from(v).ok()).flatten()
                } else {
                    // Negative: compute via 2^256 + val
                    let two_256 = BigInt::from(1u32) << 256;
                    let wrapped: BigInt = &two_256 + val;
                    let (_, bytes) = wrapped.to_bytes_be();
                    if bytes.len() > 32 {
                        return None;
                    }
                    let u = U256::from_be_slice(&bytes);
                    Some(I256::from_raw(u))
                }
            }
            _ => None,
        }
    }

    /// Convert to `alloy_primitives::Address`.
    ///
    /// Works for integer values that represent 20-byte addresses
    /// or bytes values of exactly 20 bytes.
    pub fn to_address(&self) -> Option<Address> {
        match self {
            LiteralValue::Integer(val) => {
                if *val < BigInt::zero() {
                    return None;
                }
                let (_, bytes) = val.to_bytes_be();
                if bytes.len() > 20 {
                    return None;
                }
                // Left-pad to 20 bytes
                let mut buf = [0u8; 20];
                let start = 20 - bytes.len();
                buf[start..].copy_from_slice(&bytes);
                Some(Address::from(buf))
            }
            LiteralValue::Bytes(b) if b.len() == 20 => {
                let mut buf = [0u8; 20];
                buf.copy_from_slice(b);
                Some(Address::from(buf))
            }
            _ => None,
        }
    }

    /// Convert to `alloy_primitives::FixedBytes<N>`.
    ///
    /// Works for bytes values of exactly N bytes or integer values
    /// that fit in N bytes.
    pub fn to_fixed_bytes<const N: usize>(&self) -> Option<FixedBytes<N>> {
        match self {
            LiteralValue::Bytes(b) if b.len() == N => {
                let mut buf = [0u8; N];
                buf.copy_from_slice(b);
                Some(FixedBytes::from(buf))
            }
            LiteralValue::Integer(val) => {
                if *val < BigInt::zero() {
                    return None;
                }
                let (_, bytes) = val.to_bytes_be();
                if bytes.len() > N {
                    return None;
                }
                // Right-pad to N bytes (for bytesN, data is left-aligned)
                let mut buf = [0u8; N];
                buf[..bytes.len()].copy_from_slice(&bytes);
                Some(FixedBytes::from(buf))
            }
            _ => None,
        }
    }
}

/// Evaluate a `Literal` node into a computed Rust value.
///
/// Handles:
/// - Numbers: strips underscores, parses scientific notation (`1e18`),
///   applies subdenomination multipliers (`1 ether` → 10^18)
/// - Hex strings: decodes hex_value to `Vec<u8>`
/// - Booleans: `true` / `false`
/// - Strings: uses `value` field, falls back to hex_value decoding
/// - Rational literals: parses decimal numbers like `2.5` into numerator/denominator
pub fn eval_literal(literal: &Literal) -> Option<LiteralValue> {
    match literal.kind {
        LiteralKind::Bool => {
            let val = literal.value.as_deref().unwrap_or("");
            Some(LiteralValue::Bool(val == "true"))
        }
        LiteralKind::Number => eval_number_literal(literal),
        LiteralKind::String | LiteralKind::UnicodeString => {
            // Use value if present, otherwise decode hex_value
            match &literal.value {
                Some(s) => Some(LiteralValue::String(s.clone())),
                None => {
                    // Decode hex_value to bytes, then try UTF-8
                    let bytes = decode_hex(&literal.hex_value)?;
                    match String::from_utf8(bytes.clone()) {
                        Ok(s) => Some(LiteralValue::String(s)),
                        Err(_) => Some(LiteralValue::Bytes(bytes)),
                    }
                }
            }
        }
        LiteralKind::HexString => {
            let bytes = decode_hex(&literal.hex_value)?;
            Some(LiteralValue::Bytes(bytes))
        }
    }
}

/// Parse a number literal value, handling underscores, scientific notation, and rationals.
fn eval_number_literal(literal: &Literal) -> Option<LiteralValue> {
    let raw = literal.value.as_deref().or(Some(&literal.hex_value))?;

    // Strip underscores (Solidity allows `1_000_000`)
    let cleaned: String = raw.chars().filter(|c| *c != '_').collect();

    if cleaned.is_empty() {
        return None;
    }

    // Check if it's a hex number (0x prefix)
    if cleaned.starts_with("0x") || cleaned.starts_with("0X") {
        let hex_str = &cleaned[2..];
        let val = BigInt::parse_bytes(hex_str.as_bytes(), 16)?;
        return Some(apply_subdenomination(val, literal.subdenomination));
    }

    // Check for decimal point (rational)
    if cleaned.contains('.') {
        return parse_rational(&cleaned, literal.subdenomination);
    }

    // Check for scientific notation (e or E)
    if cleaned.contains('e') || cleaned.contains('E') {
        return parse_scientific(&cleaned, literal.subdenomination);
    }

    // Plain integer
    let val = cleaned.parse::<BigInt>().ok()?;
    Some(apply_subdenomination(val, literal.subdenomination))
}

/// Parse a rational number like "2.5" into a LiteralValue.
fn parse_rational(s: &str, subdenomination: Option<Subdenomination>) -> Option<LiteralValue> {
    let parts: Vec<&str> = s.splitn(2, '.').collect();
    if parts.len() != 2 {
        return None;
    }

    let integer_part = if parts[0].is_empty() {
        BigInt::zero()
    } else {
        parts[0].parse::<BigInt>().ok()?
    };

    let frac_str = parts[1];
    let frac_digits = frac_str.len() as u32;

    if frac_digits == 0 {
        // "123." — treat as integer
        return Some(apply_subdenomination(integer_part, subdenomination));
    }

    let frac_val = frac_str.parse::<BigInt>().ok()?;
    let denom = BigInt::from(10u64).pow(frac_digits);
    let numerator = &integer_part * &denom + &frac_val;

    // Check if the result is a whole number
    if &numerator % &denom == BigInt::zero() {
        let val = &numerator / &denom;
        return Some(apply_subdenomination(val, subdenomination));
    }

    // Apply subdenomination to the rational
    if let Some(sub) = subdenomination {
        let multiplier = subdenomination_multiplier(sub);
        let new_num = &numerator * &multiplier;
        if &new_num % &denom == BigInt::zero() {
            return Some(LiteralValue::Integer(&new_num / &denom));
        }
        return Some(LiteralValue::Rational {
            numerator: new_num,
            denominator: denom,
        });
    }

    Some(LiteralValue::Rational {
        numerator,
        denominator: denom,
    })
}

/// Parse scientific notation like "1e18" or "1.5e3".
fn parse_scientific(s: &str, subdenomination: Option<Subdenomination>) -> Option<LiteralValue> {
    let e_pos = s.find(|c: char| c == 'e' || c == 'E')?;
    let mantissa = &s[..e_pos];
    let exponent_str = &s[e_pos + 1..];
    let exponent: i64 = exponent_str.parse().ok()?;

    // Mantissa may have decimal point
    if mantissa.contains('.') {
        let parts: Vec<&str> = mantissa.splitn(2, '.').collect();
        let int_part = if parts[0].is_empty() {
            BigInt::zero()
        } else {
            parts[0].parse::<BigInt>().ok()?
        };
        let frac_str = parts[1];
        let frac_digits = frac_str.len() as i64;
        let frac_val = if frac_str.is_empty() {
            BigInt::zero()
        } else {
            frac_str.parse::<BigInt>().ok()?
        };

        let effective_exp = exponent - frac_digits;
        let combined = &int_part * BigInt::from(10u64).pow(frac_digits as u32) + frac_val;

        if effective_exp >= 0 {
            let val = combined * BigInt::from(10u64).pow(effective_exp as u32);
            return Some(apply_subdenomination(val, subdenomination));
        } else {
            let denom = BigInt::from(10u64).pow((-effective_exp) as u32);
            if &combined % &denom == BigInt::zero() {
                return Some(apply_subdenomination(
                    &combined / &denom,
                    subdenomination,
                ));
            }
            // Rational result
            return Some(LiteralValue::Rational {
                numerator: combined,
                denominator: denom,
            });
        }
    }

    // No decimal point in mantissa
    let base: BigInt = mantissa.parse().ok()?;

    if exponent >= 0 {
        let val = base * BigInt::from(10u64).pow(exponent as u32);
        Some(apply_subdenomination(val, subdenomination))
    } else {
        let denom = BigInt::from(10u64).pow((-exponent) as u32);
        if &base % &denom == BigInt::zero() {
            Some(apply_subdenomination(&base / &denom, subdenomination))
        } else {
            Some(LiteralValue::Rational {
                numerator: base,
                denominator: denom,
            })
        }
    }
}

/// Apply subdenomination multiplier to an integer value.
fn apply_subdenomination(val: BigInt, sub: Option<Subdenomination>) -> LiteralValue {
    match sub {
        Some(s) => LiteralValue::Integer(val * subdenomination_multiplier(s)),
        None => LiteralValue::Integer(val),
    }
}

/// Get the multiplier for a subdenomination.
pub fn subdenomination_multiplier(sub: Subdenomination) -> BigInt {
    match sub {
        Subdenomination::Ether(EtherUnit::Wei) => BigInt::one(),
        Subdenomination::Ether(EtherUnit::GWei) => BigInt::from(1_000_000_000u64),
        Subdenomination::Ether(EtherUnit::Szabo) => BigInt::from(1_000_000_000_000u64),
        Subdenomination::Ether(EtherUnit::Finney) => BigInt::from(1_000_000_000_000_000u64),
        Subdenomination::Ether(EtherUnit::Ether) => BigInt::from(1_000_000_000_000_000_000u64),
        Subdenomination::Time(TimeUnit::Seconds) => BigInt::one(),
        Subdenomination::Time(TimeUnit::Minutes) => BigInt::from(60u64),
        Subdenomination::Time(TimeUnit::Hours) => BigInt::from(3600u64),
        Subdenomination::Time(TimeUnit::Days) => BigInt::from(86400u64),
        Subdenomination::Time(TimeUnit::Weeks) => BigInt::from(604800u64),
        Subdenomination::Time(TimeUnit::Years) => BigInt::from(31536000u64),
    }
}

/// Decode a hex string (without 0x prefix) into bytes.
fn decode_hex(hex: &str) -> Option<Vec<u8>> {
    if hex.is_empty() {
        return Some(Vec::new());
    }
    let hex = if hex.len() % 2 != 0 {
        format!("0{}", hex)
    } else {
        hex.to_string()
    };
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for i in (0..hex.len()).step_by(2) {
        let byte = u8::from_str_radix(&hex[i..i + 2], 16).ok()?;
        bytes.push(byte);
    }
    Some(bytes)
}

/// Common data for expression nodes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpressionBase {
    /// Type string, e.g. "uint256".
    pub type_string: String,
    /// Type identifier, e.g. "t_uint256". May be None for legacy ASTs.
    pub type_identifier: Option<String>,
}

/// Identifier expression (e.g., `foo`, `msg`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Identifier {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub expr: ExpressionBase,
    /// Identifier name.
    pub name: String,
    /// Referenced declaration node ID (-1 for builtins).
    pub referenced_declaration: NodeId,
    /// Overloaded declaration node IDs (for overloaded functions).
    pub overloaded_declarations: Vec<NodeId>,
}

/// Literal expression (numbers, strings, booleans, hex strings).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Literal {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub expr: ExpressionBase,
    /// Literal kind.
    pub kind: LiteralKind,
    /// Hex-encoded value.
    pub hex_value: String,
    /// Human-readable value.
    pub value: Option<String>,
    /// Subdenomination (e.g., ether, seconds).
    pub subdenomination: Option<Subdenomination>,
    /// Computed Rust value (populated during AST reading).
    #[serde(skip)]
    pub computed_value: Option<LiteralValue>,
}

/// Binary operation (e.g., `a + b`, `x && y`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BinaryOperation {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub expr: ExpressionBase,
    /// Operator (e.g., "+", "-", "&&", "==").
    pub operator: String,
    /// Left operand expression node ID.
    pub left_expression: NodeId,
    /// Right operand expression node ID.
    pub right_expression: NodeId,
    /// User-defined operator function ID (Solidity >= 0.8.19).
    pub user_function: Option<NodeId>,
}

/// Unary operation (e.g., `!x`, `++i`, `delete y`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnaryOperation {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub expr: ExpressionBase,
    /// Whether the operator is a prefix (true) or postfix (false).
    pub prefix: bool,
    /// Operator (e.g., "!", "++", "--", "delete", "~").
    pub operator: String,
    /// Operand expression node ID.
    pub sub_expression: NodeId,
    /// User-defined operator function ID (Solidity >= 0.8.19).
    pub user_function: Option<NodeId>,
}

/// Assignment expression (e.g., `x = 1`, `a += b`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Assignment {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub expr: ExpressionBase,
    /// Assignment operator (e.g., "=", "+=", "-=").
    pub operator: String,
    /// Left-hand side expression node ID.
    pub left_hand_side: NodeId,
    /// Right-hand side expression node ID.
    pub right_hand_side: NodeId,
}

/// Conditional (ternary) expression (e.g., `cond ? a : b`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conditional {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub expr: ExpressionBase,
    /// Condition expression node ID.
    pub condition: NodeId,
    /// True branch expression node ID.
    pub true_expression: NodeId,
    /// False branch expression node ID.
    pub false_expression: NodeId,
}

/// Function call expression (e.g., `foo(1, 2)`, `uint256(x)`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionCall {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub expr: ExpressionBase,
    /// Call kind.
    pub kind: FunctionCallKind,
    /// Callee expression node ID.
    pub expression: NodeId,
    /// Argument expression node IDs.
    pub arguments: Vec<NodeId>,
    /// Named argument names (for struct constructors and named calls).
    pub names: Vec<String>,
}

/// Function call options (e.g., `foo{value: 1, gas: 2000}(...)`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionCallOptions {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub expr: ExpressionBase,
    /// Inner expression node ID.
    pub expression: NodeId,
    /// Option name -> expression node ID map (preserves insertion order).
    pub options: IndexMap<String, NodeId>,
}

/// Member access expression (e.g., `obj.member`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberAccess {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub expr: ExpressionBase,
    /// Member name being accessed.
    pub member_name: String,
    /// Accessed expression node ID.
    pub expression: NodeId,
    /// Referenced declaration node ID (-1 for builtins).
    pub referenced_declaration: NodeId,
}

/// Index access expression (e.g., `arr[i]`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexAccess {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub expr: ExpressionBase,
    /// Base expression node ID (the array/mapping).
    pub base_expression: NodeId,
    /// Index expression node ID (None for `arr[]` in type contexts).
    pub index_expression: Option<NodeId>,
}

/// Index range access expression (e.g., `arr[start:end]`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexRangeAccess {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub expr: ExpressionBase,
    /// Base expression node ID.
    pub base_expression: NodeId,
    /// Start expression node ID.
    pub start_expression: Option<NodeId>,
    /// End expression node ID.
    pub end_expression: Option<NodeId>,
}

/// New expression (e.g., `new Foo()`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewExpression {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub expr: ExpressionBase,
    /// Type being created (TypeName node ID).
    pub type_name: NodeId,
}

/// Tuple expression (e.g., `(a, b, c)` or inline array `[1, 2, 3]`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TupleExpression {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub expr: ExpressionBase,
    /// Whether this is an inline array literal.
    pub is_inline_array: bool,
    /// Component expression node IDs (None entries for gaps: `(a, , b)`).
    pub components: Vec<Option<NodeId>>,
}

/// Elementary type name used as expression (e.g., `uint256` in a cast context).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementaryTypeNameExpression {
    #[serde(flatten)]
    pub base: NodeBase,
    #[serde(flatten)]
    pub expr: ExpressionBase,
    /// Type name (either a raw string or an ElementaryTypeName node ID).
    pub type_name: ElementaryTypeNameOrString,
}

/// The type_name field of ElementaryTypeNameExpression can be a string or node.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ElementaryTypeNameOrString {
    /// A raw type string (legacy ASTs).
    String(String),
    /// An ElementaryTypeName node ID.
    Node(NodeId),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_literal_value_to_u256() {
        let val = LiteralValue::Integer(BigInt::from(42u32));
        let u = val.to_u256().unwrap();
        assert_eq!(u, U256::from(42));

        // Max uint256
        let max = (BigInt::from(1u32) << 256) - BigInt::from(1u32);
        let val = LiteralValue::Integer(max);
        assert!(val.to_u256().is_some());

        // Negative returns None
        let val = LiteralValue::Integer(BigInt::from(-1));
        assert!(val.to_u256().is_none());

        // 1 ether = 10^18
        let val = LiteralValue::Integer(BigInt::from(1_000_000_000_000_000_000u64));
        let u = val.to_u256().unwrap();
        assert_eq!(u, U256::from(1_000_000_000_000_000_000u64));
    }

    #[test]
    fn test_literal_value_to_i256() {
        let val = LiteralValue::Integer(BigInt::from(-1));
        let i = val.to_i256().unwrap();
        assert_eq!(i, I256::MINUS_ONE);

        let val = LiteralValue::Integer(BigInt::from(127));
        let i = val.to_i256().unwrap();
        assert_eq!(i, I256::try_from(127i64).unwrap());
    }

    #[test]
    fn test_literal_value_to_address() {
        // 20-byte address
        let addr_int = BigInt::parse_bytes(b"deadbeefdeadbeefdeadbeefdeadbeefdeadbeef", 16).unwrap();
        let val = LiteralValue::Integer(addr_int);
        let addr = val.to_address().unwrap();
        assert_eq!(
            format!("{addr:?}").to_lowercase(),
            "0xdeadbeefdeadbeefdeadbeefdeadbeefdeadbeef"
        );

        // From bytes
        let bytes = vec![0xde, 0xad, 0xbe, 0xef, 0xde, 0xad, 0xbe, 0xef, 0xde, 0xad,
                         0xbe, 0xef, 0xde, 0xad, 0xbe, 0xef, 0xde, 0xad, 0xbe, 0xef];
        let val = LiteralValue::Bytes(bytes);
        assert!(val.to_address().is_some());
    }

    #[test]
    fn test_literal_value_to_fixed_bytes() {
        let val = LiteralValue::Bytes(vec![0x12, 0x34, 0x56, 0x78]);
        let fb: FixedBytes<4> = val.to_fixed_bytes().unwrap();
        assert_eq!(fb.as_slice(), &[0x12, 0x34, 0x56, 0x78]);
    }

    #[test]
    fn test_eval_literal_number() {
        let lit = Literal {
            base: NodeBase::new(1, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: "int_const 42".to_string(),
                type_identifier: None,
            },
            kind: LiteralKind::Number,
            hex_value: String::new(),
            value: Some("42".to_string()),
            subdenomination: None,
            computed_value: None,
        };
        let val = eval_literal(&lit).unwrap();
        assert_eq!(val, LiteralValue::Integer(BigInt::from(42)));
    }

    #[test]
    fn test_eval_literal_ether() {
        let lit = Literal {
            base: NodeBase::new(1, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: String::new(),
                type_identifier: None,
            },
            kind: LiteralKind::Number,
            hex_value: String::new(),
            value: Some("1".to_string()),
            subdenomination: Some(Subdenomination::Ether(EtherUnit::Ether)),
            computed_value: None,
        };
        let val = eval_literal(&lit).unwrap();
        assert_eq!(
            val,
            LiteralValue::Integer(BigInt::from(1_000_000_000_000_000_000u64))
        );
    }

    #[test]
    fn test_eval_literal_scientific() {
        let lit = Literal {
            base: NodeBase::new(1, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: String::new(),
                type_identifier: None,
            },
            kind: LiteralKind::Number,
            hex_value: String::new(),
            value: Some("1e18".to_string()),
            subdenomination: None,
            computed_value: None,
        };
        let val = eval_literal(&lit).unwrap();
        assert_eq!(
            val,
            LiteralValue::Integer(BigInt::from(1_000_000_000_000_000_000u64))
        );
    }

    #[test]
    fn test_eval_literal_underscore() {
        let lit = Literal {
            base: NodeBase::new(1, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: String::new(),
                type_identifier: None,
            },
            kind: LiteralKind::Number,
            hex_value: String::new(),
            value: Some("1_000_000".to_string()),
            subdenomination: None,
            computed_value: None,
        };
        let val = eval_literal(&lit).unwrap();
        assert_eq!(val, LiteralValue::Integer(BigInt::from(1_000_000)));
    }

    #[test]
    fn test_eval_literal_hex_string() {
        let lit = Literal {
            base: NodeBase::new(1, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: String::new(),
                type_identifier: None,
            },
            kind: LiteralKind::HexString,
            hex_value: "deadbeef".to_string(),
            value: None,
            subdenomination: None,
            computed_value: None,
        };
        let val = eval_literal(&lit).unwrap();
        assert_eq!(val, LiteralValue::Bytes(vec![0xde, 0xad, 0xbe, 0xef]));
    }

    #[test]
    fn test_eval_literal_bool() {
        let lit = Literal {
            base: NodeBase::new(1, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: String::new(),
                type_identifier: None,
            },
            kind: LiteralKind::Bool,
            hex_value: String::new(),
            value: Some("true".to_string()),
            subdenomination: None,
            computed_value: None,
        };
        let val = eval_literal(&lit).unwrap();
        assert_eq!(val, LiteralValue::Bool(true));
    }

    #[test]
    fn test_eval_literal_rational() {
        let lit = Literal {
            base: NodeBase::new(1, "0:0:0".to_string(), None),
            expr: ExpressionBase {
                type_string: String::new(),
                type_identifier: None,
            },
            kind: LiteralKind::Number,
            hex_value: String::new(),
            value: Some("2.5".to_string()),
            subdenomination: None,
            computed_value: None,
        };
        let val = eval_literal(&lit).unwrap();
        // eval_literal doesn't reduce fractions — 2.5 = 25/10
        assert_eq!(
            val,
            LiteralValue::Rational {
                numerator: BigInt::from(25),
                denominator: BigInt::from(10),
            }
        );
    }
}
