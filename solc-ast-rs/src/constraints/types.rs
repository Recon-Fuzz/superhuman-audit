use crate::ast::node_id::NodeId;
use std::fmt;

/// A variable reference in the constraint system.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum VarRef {
    /// A function parameter: (function_id, param_index).
    Parameter(NodeId, usize),
    /// A local variable declaration.
    Local(NodeId),
    /// A state variable.
    StateVar(NodeId),
    /// Storage slot access (e.g., `mapping[key]`). The NodeId is the index-access expression.
    StorageSlot(NodeId),
    /// Return value of a function call.
    ReturnValue(NodeId),
    /// A temporary for an intermediate expression.
    Temp(NodeId),
    /// A builtin symbolic value (e.g., "msg.sender", "block.timestamp").
    Builtin(String),
}

impl fmt::Display for VarRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VarRef::Parameter(fid, idx) => write!(f, "param({fid}, {idx})"),
            VarRef::Local(id) => write!(f, "local({id})"),
            VarRef::StateVar(id) => write!(f, "state({id})"),
            VarRef::StorageSlot(id) => write!(f, "slot({id})"),
            VarRef::ReturnValue(id) => write!(f, "ret({id})"),
            VarRef::Temp(id) => write!(f, "tmp({id})"),
            VarRef::Builtin(name) => write!(f, "builtin({name})"),
        }
    }
}

/// Kind of external call (low-level or interface-level).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalCallKind {
    /// `addr.call{value:}(data)` — low-level, returns (bool, bytes)
    Call,
    /// `addr.delegatecall(data)` — runs callee code in caller's context
    DelegateCall,
    /// `addr.staticcall(data)` — read-only, no state modification
    StaticCall,
    /// `addr.transfer(amount)` — reverts on failure
    Transfer,
    /// `addr.send(amount)` — returns bool
    Send,
    /// `IERC20(addr).transfer(to, amt)` — call to interface/contract method
    InterfaceCall,
}

impl ExternalCallKind {
    /// Whether this call kind returns a bool that should be checked.
    pub fn returns_bool(&self) -> bool {
        matches!(self, ExternalCallKind::Call | ExternalCallKind::Send)
    }

    /// Whether this call kind can trigger reentrancy (i.e., can execute arbitrary code).
    pub fn can_reenter(&self) -> bool {
        !matches!(self, ExternalCallKind::StaticCall)
    }

    /// Whether this call kind involves ETH transfer.
    pub fn transfers_eth(&self) -> bool {
        matches!(self, ExternalCallKind::Call | ExternalCallKind::Transfer | ExternalCallKind::Send)
    }
}

impl fmt::Display for ExternalCallKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExternalCallKind::Call => write!(f, "call"),
            ExternalCallKind::DelegateCall => write!(f, "delegatecall"),
            ExternalCallKind::StaticCall => write!(f, "staticcall"),
            ExternalCallKind::Transfer => write!(f, "transfer"),
            ExternalCallKind::Send => write!(f, "send"),
            ExternalCallKind::InterfaceCall => write!(f, "interface_call"),
        }
    }
}

/// A symbolic expression in the constraint language.
#[derive(Debug, Clone)]
pub enum ConstraintExpr {
    /// A concrete boolean value.
    BoolLit(bool),
    /// A concrete integer value.
    IntLit(i128),
    /// Reference to a variable.
    Var(VarRef),
    /// Binary operation.
    BinOp {
        op: BinOpKind,
        left: Box<ConstraintExpr>,
        right: Box<ConstraintExpr>,
    },
    /// Unary operation.
    UnOp {
        op: UnOpKind,
        operand: Box<ConstraintExpr>,
    },
    /// Unknown/opaque value (we can't reason about it but track origin).
    Havoc(String),
}

impl ConstraintExpr {
    pub fn is_havoc(&self) -> bool {
        matches!(self, ConstraintExpr::Havoc(_))
    }

    /// Try to evaluate to a concrete boolean.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            ConstraintExpr::BoolLit(b) => Some(*b),
            _ => None,
        }
    }

    /// Try to evaluate to a concrete integer.
    pub fn as_int(&self) -> Option<i128> {
        match self {
            ConstraintExpr::IntLit(v) => Some(*v),
            _ => None,
        }
    }
}

/// Binary operator kinds for constraint expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOpKind {
    Eq,
    NotEq,
    Lt,
    Gt,
    LtEq,
    GtEq,
    And,
    Or,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    Exp,
}

impl fmt::Display for BinOpKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            BinOpKind::Eq => "==",
            BinOpKind::NotEq => "!=",
            BinOpKind::Lt => "<",
            BinOpKind::Gt => ">",
            BinOpKind::LtEq => "<=",
            BinOpKind::GtEq => ">=",
            BinOpKind::And => "&&",
            BinOpKind::Or => "||",
            BinOpKind::Add => "+",
            BinOpKind::Sub => "-",
            BinOpKind::Mul => "*",
            BinOpKind::Div => "/",
            BinOpKind::Mod => "%",
            BinOpKind::BitAnd => "&",
            BinOpKind::BitOr => "|",
            BinOpKind::BitXor => "^",
            BinOpKind::Shl => "<<",
            BinOpKind::Shr => ">>",
            BinOpKind::Exp => "**",
        };
        write!(f, "{s}")
    }
}

/// Unary operator kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOpKind {
    Not,
    Neg,
    BitNot,
}

impl fmt::Display for UnOpKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnOpKind::Not => write!(f, "!"),
            UnOpKind::Neg => write!(f, "-"),
            UnOpKind::BitNot => write!(f, "~"),
        }
    }
}

/// A constraint along a path.
#[derive(Debug, Clone)]
pub enum Constraint {
    /// A condition that must be true on this path (from branch/require).
    Assert {
        expr: ConstraintExpr,
        /// The AST node that produced this constraint (for ASTWriter rendering).
        source: Option<NodeId>,
    },
    /// A condition that must be false on this path (negated branch).
    AssertNot {
        expr: ConstraintExpr,
        /// The AST node that produced this constraint (for ASTWriter rendering).
        source: Option<NodeId>,
    },
    /// Variable assignment: var = expr.
    Assign {
        target: VarRef,
        value: ConstraintExpr,
        /// The AST node that produced this constraint (for ASTWriter rendering).
        source: Option<NodeId>,
    },
    /// An internal function call that should be inlined.
    InternalCall {
        /// The FunctionCall AST node.
        call_node: NodeId,
        /// The resolved callee FunctionDefinition NodeId.
        callee_function_id: NodeId,
        /// Argument expressions (for parameter binding during inlining).
        arguments: Vec<ConstraintExpr>,
        /// Callee parameter variable refs (for binding).
        callee_params: Vec<VarRef>,
    },
    /// An external (cross-contract) function call.
    ExternalCall {
        /// The FunctionCall AST node.
        call_node: NodeId,
        /// The address/object being called on (symbolic).
        callee_expr: ConstraintExpr,
        /// What kind of external call.
        call_kind: ExternalCallKind,
        /// The AST node for source location.
        source: Option<NodeId>,
    },
    /// A value we can't reason about (external call, complex expression, etc.).
    Havoc {
        target: Option<VarRef>,
        reason: String,
        /// Type bounds for the havoc'd value (if known from return type).
        type_hint: Option<TypeBounds>,
    },
    /// Solidity >=0.8 checked arithmetic: result of `op` on operands
    /// must not overflow/underflow (unless inside `unchecked {}`).
    /// The ConstraintExpr describes the bound (e.g., a * b <= MAX_UINT256).
    CheckedArith {
        /// The binary operation AST node.
        op_node: NodeId,
        /// What kind of check (overflow, underflow, div-by-zero).
        check: ArithCheck,
        /// The constraint that must hold (e.g., rhs != 0 for div).
        bound: ConstraintExpr,
    },
    /// Statement execution (for tracking, not constraining).
    Stmt(NodeId),
}

/// Kind of arithmetic safety check (Solidity >=0.8 checked mode).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArithCheck {
    /// a + b, a * b must not exceed type max.
    Overflow,
    /// a - b must not go below type min (0 for unsigned).
    Underflow,
    /// Divisor must not be zero.
    DivByZero,
    /// Exponent overflow (a ** b).
    ExpOverflow,
    /// Downcast truncation (e.g., uint256 -> uint128 loses high bits).
    DowncastTruncation,
    /// Integer division truncation (a / b loses remainder).
    DivisionTruncation,
    /// Right shift truncation (a >> b loses low bits, equivalent to div by 2^b).
    RightShiftTruncation,
    /// Multiplication after division: a value derived from division is later multiplied,
    /// amplifying precision loss. E.g., `(a / b) * c` loses more precision than `(a * c) / b`.
    MulAfterDiv,
    /// Unchecked return value: `.call()` or `.send()` returns bool but it's never checked.
    UncheckedReturn,
}

/// Type width information for constraint bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeBounds {
    pub bits: u16,
    pub signed: bool,
}

impl TypeBounds {
    pub fn uint(bits: u16) -> Self {
        Self { bits, signed: false }
    }

    pub fn int(bits: u16) -> Self {
        Self { bits, signed: true }
    }

    /// Maximum value for this type.
    pub fn max_value(&self) -> i128 {
        if self.signed {
            // int_N max = 2^(N-1) - 1
            if self.bits >= 128 { i128::MAX } else { (1i128 << (self.bits - 1)) - 1 }
        } else {
            // uint_N max = 2^N - 1
            if self.bits >= 128 { i128::MAX } else { (1i128 << self.bits) - 1 }
        }
    }

    /// Minimum value for this type.
    pub fn min_value(&self) -> i128 {
        if self.signed {
            if self.bits >= 128 { i128::MIN } else { -(1i128 << (self.bits - 1)) }
        } else {
            0
        }
    }
}

/// Parse a Solidity type string (e.g., "uint256", "int128") into TypeBounds.
pub fn parse_type_bounds(type_string: &str) -> Option<TypeBounds> {
    let s = type_string.trim();
    if let Some(rest) = s.strip_prefix("uint") {
        let bits: u16 = if rest.is_empty() { 256 } else { rest.parse().ok()? };
        Some(TypeBounds::uint(bits))
    } else if let Some(rest) = s.strip_prefix("int") {
        let bits: u16 = if rest.is_empty() { 256 } else { rest.parse().ok()? };
        Some(TypeBounds::int(bits))
    } else {
        None
    }
}

impl fmt::Display for Constraint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Constraint::Assert { expr, .. } => write!(f, "assert({expr:?})"),
            Constraint::AssertNot { expr, .. } => write!(f, "assert_not({expr:?})"),
            Constraint::Assign { target, value, .. } => write!(f, "{target} = {value:?}"),
            Constraint::InternalCall { callee_function_id, .. } => {
                write!(f, "call(fn#{callee_function_id})")
            }
            Constraint::ExternalCall { call_kind, call_node, .. } => {
                write!(f, "external_{call_kind}(#{call_node})")
            }
            Constraint::Havoc { target, reason, .. } => {
                if let Some(t) = target {
                    write!(f, "{t} = havoc({reason})")
                } else {
                    write!(f, "havoc({reason})")
                }
            }
            Constraint::CheckedArith { check, .. } => write!(f, "checked_{check:?}"),
            Constraint::Stmt(id) => write!(f, "stmt#{id}"),
        }
    }
}
