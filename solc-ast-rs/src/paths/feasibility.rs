use std::collections::{HashMap, HashSet};

use crate::constraints::*;
use super::types::*;

// ─── IntDomain: Disjunctive Integer Domain ─────────────────────────────────────

/// A single closed interval [lo, hi].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Interval {
    lo: i128,
    hi: i128,
}

impl Interval {
    fn new(lo: i128, hi: i128) -> Self {
        Self { lo, hi }
    }

    fn point(v: i128) -> Self {
        Self { lo: v, hi: v }
    }

    fn is_empty(&self) -> bool {
        self.lo > self.hi
    }

    /// Check if two intervals overlap or are adjacent (can be merged).
    fn overlaps_or_adjacent(&self, other: &Interval) -> bool {
        // Adjacent: self.hi + 1 == other.lo (or vice versa)
        // Overlapping: self.lo <= other.hi && other.lo <= self.hi
        self.lo <= other.hi.saturating_add(1) && other.lo <= self.hi.saturating_add(1)
    }

    /// Merge two overlapping/adjacent intervals.
    fn merge(&self, other: &Interval) -> Interval {
        Interval {
            lo: self.lo.min(other.lo),
            hi: self.hi.max(other.hi),
        }
    }

    /// Intersect two intervals.
    fn intersect(&self, other: &Interval) -> Interval {
        Interval {
            lo: self.lo.max(other.lo),
            hi: self.hi.min(other.hi),
        }
    }

    fn contains(&self, v: i128) -> bool {
        v >= self.lo && v <= self.hi
    }
}

/// A disjunctive integer domain: union of non-overlapping intervals
/// plus an exclusion set for "holes" within intervals.
///
/// Invariants (maintained by normalize):
/// - `intervals` are sorted by `lo`
/// - intervals are non-overlapping and non-adjacent
/// - exclusions only contain values that fall within some interval
/// - at most MAX_INTERVALS intervals (merged if exceeded)
#[derive(Debug, Clone)]
pub struct IntDomain {
    intervals: Vec<Interval>,
    exclusions: HashSet<i128>,
}

const MAX_INTERVALS: usize = 64;

impl IntDomain {
    pub fn new_point(v: i128) -> Self {
        Self {
            intervals: vec![Interval::point(v)],
            exclusions: HashSet::new(),
        }
    }

    pub fn new_range(lo: i128, hi: i128) -> Self {
        if lo > hi {
            return Self::empty();
        }
        Self {
            intervals: vec![Interval::new(lo, hi)],
            exclusions: HashSet::new(),
        }
    }

    pub fn empty() -> Self {
        Self {
            intervals: Vec::new(),
            exclusions: HashSet::new(),
        }
    }

    pub fn full() -> Self {
        Self::new_range(i128::MIN, i128::MAX)
    }

    pub fn is_empty(&self) -> bool {
        if self.intervals.is_empty() {
            return true;
        }
        // Check if all intervals are single points that are excluded
        for iv in &self.intervals {
            if iv.lo == iv.hi {
                if !self.exclusions.contains(&iv.lo) {
                    return false;
                }
            } else {
                // Interval has more than one point — can't all be excluded
                // (we don't track that many exclusions in practice)
                return false;
            }
        }
        true
    }

    /// Get the exact value if this domain contains exactly one value.
    pub fn as_exact(&self) -> Option<i128> {
        if self.intervals.len() != 1 {
            return None;
        }
        let iv = &self.intervals[0];
        if iv.lo == iv.hi && !self.exclusions.contains(&iv.lo) {
            Some(iv.lo)
        } else if iv.lo < iv.hi {
            // Check if it's a two-point interval with one excluded
            if iv.hi == iv.lo + 1 {
                let lo_excluded = self.exclusions.contains(&iv.lo);
                let hi_excluded = self.exclusions.contains(&iv.hi);
                if lo_excluded && !hi_excluded { return Some(iv.hi); }
                if !lo_excluded && hi_excluded { return Some(iv.lo); }
            }
            None
        } else {
            None
        }
    }

    /// Get the minimum possible value.
    pub fn min_bound(&self) -> Option<i128> {
        for iv in &self.intervals {
            // Find first non-excluded value starting from iv.lo
            let mut v = iv.lo;
            while v <= iv.hi && self.exclusions.contains(&v) {
                v = match v.checked_add(1) {
                    Some(next) => next,
                    None => return None,
                };
            }
            if v <= iv.hi {
                return Some(v);
            }
        }
        None
    }

    /// Get the maximum possible value.
    pub fn max_bound(&self) -> Option<i128> {
        for iv in self.intervals.iter().rev() {
            let mut v = iv.hi;
            while v >= iv.lo && self.exclusions.contains(&v) {
                v = match v.checked_sub(1) {
                    Some(prev) => prev,
                    None => return None,
                };
            }
            if v >= iv.lo {
                return Some(v);
            }
        }
        None
    }

    /// Get the intervals as (lo, hi) pairs for serialization.
    pub fn intervals_as_pairs(&self) -> Vec<(i128, i128)> {
        self.intervals.iter().map(|iv| (iv.lo, iv.hi)).collect()
    }

    /// Get the exclusion set for serialization.
    pub fn exclusions_sorted(&self) -> Vec<i128> {
        let mut excl: Vec<i128> = self.exclusions.iter().copied().collect();
        excl.sort();
        excl
    }

    /// Union of two domains.
    pub fn union(&self, other: &IntDomain) -> IntDomain {
        let mut all: Vec<Interval> = Vec::with_capacity(self.intervals.len() + other.intervals.len());
        all.extend_from_slice(&self.intervals);
        all.extend_from_slice(&other.intervals);
        // Exclusions: intersection (a value is excluded from the union only if
        // excluded from both)
        let exclusions: HashSet<i128> = self.exclusions.intersection(&other.exclusions).copied().collect();
        let mut result = IntDomain { intervals: all, exclusions };
        result.normalize();
        result
    }

    /// Intersection of two domains.
    pub fn intersect(&self, other: &IntDomain) -> IntDomain {
        let mut result_intervals = Vec::new();
        // Two-pointer sweep
        let mut i = 0;
        let mut j = 0;
        while i < self.intervals.len() && j < other.intervals.len() {
            let a = &self.intervals[i];
            let b = &other.intervals[j];
            let inter = a.intersect(b);
            if !inter.is_empty() {
                result_intervals.push(inter);
            }
            // Advance the pointer with the smaller hi
            if a.hi <= b.hi {
                i += 1;
            } else {
                j += 1;
            }
        }
        // Exclusions: union
        let exclusions: HashSet<i128> = self.exclusions.union(&other.exclusions).copied().collect();
        let mut result = IntDomain { intervals: result_intervals, exclusions };
        result.normalize();
        result
    }

    /// Narrow: intersect with [v, MAX].
    pub fn narrow_ge(&self, v: i128) -> IntDomain {
        self.intersect(&IntDomain::new_range(v, i128::MAX))
    }

    /// Narrow: intersect with [v+1, MAX].
    pub fn narrow_gt(&self, v: i128) -> IntDomain {
        if let Some(v1) = v.checked_add(1) {
            self.intersect(&IntDomain::new_range(v1, i128::MAX))
        } else {
            IntDomain::empty()
        }
    }

    /// Narrow: intersect with [MIN, v].
    pub fn narrow_le(&self, v: i128) -> IntDomain {
        self.intersect(&IntDomain::new_range(i128::MIN, v))
    }

    /// Narrow: intersect with [MIN, v-1].
    pub fn narrow_lt(&self, v: i128) -> IntDomain {
        if let Some(v1) = v.checked_sub(1) {
            self.intersect(&IntDomain::new_range(i128::MIN, v1))
        } else {
            IntDomain::empty()
        }
    }

    /// Narrow: intersect with {v}.
    pub fn narrow_eq(&self, v: i128) -> IntDomain {
        if self.exclusions.contains(&v) {
            return IntDomain::empty();
        }
        for iv in &self.intervals {
            if iv.contains(v) {
                return IntDomain::new_point(v);
            }
        }
        IntDomain::empty()
    }

    /// Narrow: exclude v (add to exclusion set).
    pub fn narrow_ne(&self, v: i128) -> IntDomain {
        let mut result = self.clone();
        result.exclusions.insert(v);
        result.normalize();
        result
    }

    /// Sort, merge overlapping/adjacent intervals, remove out-of-range exclusions,
    /// cap at MAX_INTERVALS.
    pub fn normalize(&mut self) {
        if self.intervals.is_empty() {
            self.exclusions.clear();
            return;
        }

        // Sort by lo
        self.intervals.sort_by_key(|iv| iv.lo);

        // Merge overlapping/adjacent
        let mut merged: Vec<Interval> = Vec::with_capacity(self.intervals.len());
        merged.push(self.intervals[0]);
        for i in 1..self.intervals.len() {
            let last = merged.last_mut().unwrap();
            if last.overlaps_or_adjacent(&self.intervals[i]) {
                *last = last.merge(&self.intervals[i]);
            } else {
                merged.push(self.intervals[i]);
            }
        }

        // Cap at MAX_INTERVALS by merging adjacent pairs
        while merged.len() > MAX_INTERVALS {
            // Find the pair with the smallest gap and merge them
            let mut best_idx = 0;
            let mut best_gap = i128::MAX;
            for i in 0..merged.len() - 1 {
                let gap = merged[i + 1].lo.saturating_sub(merged[i].hi);
                if gap < best_gap {
                    best_gap = gap;
                    best_idx = i;
                }
            }
            let combined = merged[best_idx].merge(&merged[best_idx + 1]);
            merged[best_idx] = combined;
            merged.remove(best_idx + 1);
        }

        self.intervals = merged;

        // Remove exclusions that don't fall within any interval
        self.exclusions.retain(|&v| self.intervals.iter().any(|iv| iv.contains(v)));

        // Remove exclusions at interval boundaries by splitting
        // E.g., [0,10] \ {0} -> [1,10], [0,10] \ {10} -> [0,9]
        let boundary_exclusions: Vec<i128> = self.exclusions.iter()
            .filter(|&&v| self.intervals.iter().any(|iv| v == iv.lo || v == iv.hi))
            .copied()
            .collect();
        for v in boundary_exclusions {
            self.exclusions.remove(&v);
            // Adjust interval boundaries
            let mut new_intervals = Vec::new();
            for iv in &self.intervals {
                if v == iv.lo && v == iv.hi {
                    // Single-point interval excluded entirely — drop it
                    continue;
                } else if v == iv.lo {
                    new_intervals.push(Interval::new(iv.lo + 1, iv.hi));
                } else if v == iv.hi {
                    new_intervals.push(Interval::new(iv.lo, iv.hi - 1));
                } else {
                    new_intervals.push(*iv);
                }
            }
            self.intervals = new_intervals;
        }

        // Remove empty intervals
        self.intervals.retain(|iv| !iv.is_empty());
    }

    /// Check if this domain definitely contains a value.
    #[allow(dead_code)]
    fn contains(&self, v: i128) -> bool {
        if self.exclusions.contains(&v) {
            return false;
        }
        self.intervals.iter().any(|iv| iv.contains(v))
    }
}

// ─── AbsValue with IntDomain ────────────────────────────────────────────────────

/// Abstract value for a variable in the constraint environment.
#[derive(Debug, Clone)]
pub enum AbsValue {
    /// Known concrete boolean.
    Bool(bool),
    /// Boolean that can be true, false, or both.
    #[allow(dead_code)]
    BoolDomain { can_be_true: bool, can_be_false: bool },
    /// Integer domain (disjunctive intervals + exclusions).
    IntDomain(IntDomain),
    /// Unknown (top).
    Top,
}

impl AbsValue {
    /// Try to extract a known exact integer.
    fn as_exact_int(&self) -> Option<i128> {
        match self {
            AbsValue::IntDomain(d) => d.as_exact(),
            _ => None,
        }
    }

    /// Get the lower bound if known.
    fn min_bound(&self) -> Option<i128> {
        match self {
            AbsValue::IntDomain(d) => d.min_bound(),
            _ => None,
        }
    }

    /// Get the upper bound if known.
    fn max_bound(&self) -> Option<i128> {
        match self {
            AbsValue::IntDomain(d) => d.max_bound(),
            _ => None,
        }
    }

    /// Check if this value is provably contradictory (empty domain).
    fn is_contradictory(&self) -> bool {
        match self {
            AbsValue::IntDomain(d) => d.is_empty(),
            AbsValue::BoolDomain { can_be_true, can_be_false } => !can_be_true && !can_be_false,
            _ => false,
        }
    }

    /// Create an IntDomain value from a single point.
    fn int(v: i128) -> Self {
        AbsValue::IntDomain(IntDomain::new_point(v))
    }

    /// Create an IntDomain value from a range.
    fn int_range(lo: i128, hi: i128) -> Self {
        AbsValue::IntDomain(IntDomain::new_range(lo, hi))
    }

    /// Get the IntDomain if this is an integer domain, or construct one from bounds.
    fn as_int_domain(&self) -> Option<&IntDomain> {
        match self {
            AbsValue::IntDomain(d) => Some(d),
            _ => None,
        }
    }

    /// Narrow this value given an assertion x >= v.
    fn narrow_ge(self, v: i128) -> AbsValue {
        match self {
            AbsValue::IntDomain(d) => AbsValue::IntDomain(d.narrow_ge(v)),
            AbsValue::Top => AbsValue::IntDomain(IntDomain::new_range(v, i128::MAX)),
            other => other,
        }
    }

    /// Narrow this value given an assertion x > v.
    fn narrow_gt(self, v: i128) -> AbsValue {
        match self {
            AbsValue::IntDomain(d) => AbsValue::IntDomain(d.narrow_gt(v)),
            AbsValue::Top => {
                if let Some(v1) = v.checked_add(1) {
                    AbsValue::IntDomain(IntDomain::new_range(v1, i128::MAX))
                } else {
                    AbsValue::IntDomain(IntDomain::empty())
                }
            }
            other => other,
        }
    }

    /// Narrow this value given an assertion x <= v.
    fn narrow_le(self, v: i128) -> AbsValue {
        match self {
            AbsValue::IntDomain(d) => AbsValue::IntDomain(d.narrow_le(v)),
            AbsValue::Top => AbsValue::IntDomain(IntDomain::new_range(i128::MIN, v)),
            other => other,
        }
    }

    /// Narrow this value given an assertion x < v.
    fn narrow_lt(self, v: i128) -> AbsValue {
        match self {
            AbsValue::IntDomain(d) => AbsValue::IntDomain(d.narrow_lt(v)),
            AbsValue::Top => {
                if let Some(v1) = v.checked_sub(1) {
                    AbsValue::IntDomain(IntDomain::new_range(i128::MIN, v1))
                } else {
                    AbsValue::IntDomain(IntDomain::empty())
                }
            }
            other => other,
        }
    }

    /// Narrow this value given an assertion x == v.
    fn narrow_eq_val(self, v: i128) -> AbsValue {
        match self {
            AbsValue::IntDomain(d) => AbsValue::IntDomain(d.narrow_eq(v)),
            AbsValue::Top => AbsValue::int(v),
            other => other,
        }
    }

    /// Narrow this value given an assertion x != v.
    fn narrow_ne(self, v: i128) -> AbsValue {
        match self {
            AbsValue::IntDomain(d) => AbsValue::IntDomain(d.narrow_ne(v)),
            AbsValue::Top => {
                let mut d = IntDomain::full();
                d.exclusions.insert(v);
                d.normalize();
                AbsValue::IntDomain(d)
            }
            other => other,
        }
    }
}

// ─── Feasibility Checker ────────────────────────────────────────────────────────

/// Check feasibility of a path by forward-propagating known values
/// through its constraints.
///
/// When we see `Assign(param, BoolLit(true))` followed by
/// `Assert(Var(param) == BoolLit(true))`, the assert is satisfiable.
/// But `Assert(Var(param) == BoolLit(false))` contradicts -> infeasible.
/// Seed the environment with type-bounded domains for well-known EVM builtins.
/// Only seeds builtins that appear in the path's constraints (lazy — avoids polluting env).
fn seed_builtins(env: &mut HashMap<VarRef, AbsValue>) {
    // Solidity value types represented as i128 bounds:
    // uint160 for addresses: [0, 2^160 - 1]
    let uint160_max: i128 = (1i128 << 120) - 1 + (1i128 << 120); // 2^160 - 1 ≈ the max we can represent
    // uint256 for msg.value: [0, i128::MAX] (limited by our i128 domain)
    let uint256_max: i128 = i128::MAX;
    // block.timestamp: realistic [0, 2^40] (year ~34000)
    let timestamp_max: i128 = 1i128 << 40;
    // block.number: realistic [0, 2^40]
    let block_number_max: i128 = 1i128 << 40;

    let builtins: &[(&str, i128, i128)] = &[
        // msg members
        ("msg.sender", 0, uint160_max),
        ("msg.value", 0, uint256_max),
        // block members
        ("block.timestamp", 0, timestamp_max),
        ("block.number", 0, block_number_max),
        ("block.coinbase", 0, uint160_max),
        ("block.gaslimit", 0, uint256_max),
        ("block.basefee", 0, uint256_max),
        ("block.chainid", 1, 1_000_000), // realistic chain IDs
        ("block.prevrandao", 0, uint256_max),
        ("block.difficulty", 0, uint256_max),
        // tx members
        ("tx.origin", 0, uint160_max),
        ("tx.gasprice", 0, uint256_max),
    ];

    for &(name, lo, hi) in builtins {
        let key = VarRef::Builtin(name.to_string());
        // Don't overwrite if already seeded by caller
        env.entry(key).or_insert_with(|| AbsValue::int_range(lo, hi));
    }
}

pub fn check_feasibility(path: &mut Path) {
    check_feasibility_with_env(path, HashMap::new());
}

/// Check feasibility with an initial environment (for global range seeding).
pub fn check_feasibility_with_env(path: &mut Path, mut env: HashMap<VarRef, AbsValue>) {
    // Seed well-known builtins with type-bounded domains
    seed_builtins(&mut env);

    for constraint in &path.constraints {
        match constraint {
            Constraint::Assign { target, value, .. } => {
                let abs = eval_expr(value, &env);
                env.insert(target.clone(), abs);
            }

            Constraint::Assert { expr, .. } => {
                if !check_assert(expr, &env, true) {
                    path.feasible = false;
                    return;
                }
                // Narrow the environment based on the assertion
                let snapshot = env.clone();
                narrow_from_assert(expr, &snapshot, true, &mut env);
                // Check for contradictions introduced by narrowing
                if env.values().any(|v| v.is_contradictory()) {
                    path.feasible = false;
                    return;
                }
            }

            Constraint::AssertNot { expr, .. } => {
                if !check_assert(expr, &env, false) {
                    path.feasible = false;
                    return;
                }
                let snapshot = env.clone();
                narrow_from_assert(expr, &snapshot, false, &mut env);
                if env.values().any(|v| v.is_contradictory()) {
                    path.feasible = false;
                    return;
                }
            }

            Constraint::Havoc { target, type_hint, .. } => {
                if let Some(t) = target {
                    if let Some(bounds) = type_hint {
                        // Use type bounds instead of pure Top
                        env.insert(t.clone(), AbsValue::int_range(bounds.min_value(), bounds.max_value()));
                    } else {
                        env.insert(t.clone(), AbsValue::Top);
                    }
                }
            }

            Constraint::CheckedArith { check, bound, .. } => {
                // For checked arithmetic, the bound must hold.
                match check {
                    ArithCheck::DivByZero => {
                        if !check_assert(bound, &env, true) {
                            path.feasible = false;
                            return;
                        }
                    }
                    ArithCheck::Underflow => {
                        if !check_assert(bound, &env, true) {
                            path.feasible = false;
                            return;
                        }
                    }
                    ArithCheck::DowncastTruncation => {
                        if !check_assert(bound, &env, true) {
                            path.feasible = false;
                            return;
                        }
                    }
                    ArithCheck::Overflow | ArithCheck::ExpOverflow => {
                        if !check_assert(bound, &env, true) {
                            path.feasible = false;
                            return;
                        }
                    }
                    // Precision loss and unchecked return checks are informational — they don't affect feasibility.
                    ArithCheck::DivisionTruncation
                    | ArithCheck::RightShiftTruncation
                    | ArithCheck::MulAfterDiv
                    | ArithCheck::UncheckedReturn => {}
                }
            }

            _ => {}
        }
    }

    path.feasible = true;
}

/// Check feasibility and capture environment snapshots after each constraint.
/// Returns (is_feasible, snapshots) where each snapshot is the env state after
/// processing the corresponding constraint. Only called on-demand by getPathDetail.
pub fn check_feasibility_with_snapshots(
    constraints: &[Constraint],
    initial_env: HashMap<VarRef, AbsValue>,
) -> (bool, Vec<HashMap<VarRef, AbsValue>>) {
    let mut env = initial_env;
    seed_builtins(&mut env);
    let mut snapshots = Vec::with_capacity(constraints.len());

    for constraint in constraints {
        match constraint {
            Constraint::Assign { target, value, .. } => {
                let abs = eval_expr(value, &env);
                env.insert(target.clone(), abs);
            }

            Constraint::Assert { expr, .. } => {
                if !check_assert(expr, &env, true) {
                    snapshots.push(env.clone());
                    // Fill remaining with last snapshot
                    while snapshots.len() < constraints.len() {
                        snapshots.push(snapshots.last().cloned().unwrap_or_default());
                    }
                    return (false, snapshots);
                }
                let snapshot = env.clone();
                narrow_from_assert(expr, &snapshot, true, &mut env);
                if env.values().any(|v| v.is_contradictory()) {
                    snapshots.push(env.clone());
                    while snapshots.len() < constraints.len() {
                        snapshots.push(snapshots.last().cloned().unwrap_or_default());
                    }
                    return (false, snapshots);
                }
            }

            Constraint::AssertNot { expr, .. } => {
                if !check_assert(expr, &env, false) {
                    snapshots.push(env.clone());
                    while snapshots.len() < constraints.len() {
                        snapshots.push(snapshots.last().cloned().unwrap_or_default());
                    }
                    return (false, snapshots);
                }
                let snapshot = env.clone();
                narrow_from_assert(expr, &snapshot, false, &mut env);
                if env.values().any(|v| v.is_contradictory()) {
                    snapshots.push(env.clone());
                    while snapshots.len() < constraints.len() {
                        snapshots.push(snapshots.last().cloned().unwrap_or_default());
                    }
                    return (false, snapshots);
                }
            }

            Constraint::Havoc { target, type_hint, .. } => {
                if let Some(t) = target {
                    if let Some(bounds) = type_hint {
                        env.insert(t.clone(), AbsValue::int_range(bounds.min_value(), bounds.max_value()));
                    } else {
                        env.insert(t.clone(), AbsValue::Top);
                    }
                }
            }

            Constraint::CheckedArith { check, bound, .. } => {
                match check {
                    ArithCheck::DivByZero
                    | ArithCheck::Underflow
                    | ArithCheck::DowncastTruncation
                    | ArithCheck::Overflow
                    | ArithCheck::ExpOverflow => {
                        if !check_assert(bound, &env, true) {
                            snapshots.push(env.clone());
                            while snapshots.len() < constraints.len() {
                                snapshots.push(snapshots.last().cloned().unwrap_or_default());
                            }
                            return (false, snapshots);
                        }
                    }
                    ArithCheck::DivisionTruncation
                    | ArithCheck::RightShiftTruncation
                    | ArithCheck::MulAfterDiv
                    | ArithCheck::UncheckedReturn => {}
                }
            }

            _ => {}
        }

        snapshots.push(env.clone());
    }

    (true, snapshots)
}

/// Evaluate a constraint expression to an abstract value.
fn eval_expr(expr: &ConstraintExpr, env: &HashMap<VarRef, AbsValue>) -> AbsValue {
    match expr {
        ConstraintExpr::BoolLit(b) => AbsValue::Bool(*b),
        ConstraintExpr::IntLit(v) => AbsValue::int(*v),

        ConstraintExpr::Var(var_ref) => {
            env.get(var_ref).cloned().unwrap_or(AbsValue::Top)
        }

        ConstraintExpr::BinOp { op, left, right } => {
            let lv = eval_expr(left, env);
            let rv = eval_expr(right, env);
            eval_binop(*op, &lv, &rv)
        }

        ConstraintExpr::UnOp { op, operand } => {
            let v = eval_expr(operand, env);
            eval_unop(*op, &v)
        }

        ConstraintExpr::Havoc(_) => AbsValue::Top,
    }
}

fn eval_binop(op: BinOpKind, left: &AbsValue, right: &AbsValue) -> AbsValue {
    // First try exact int evaluation
    if let (Some(l), Some(r)) = (left.as_exact_int(), right.as_exact_int()) {
        return match op {
            BinOpKind::Add => AbsValue::int(l.wrapping_add(r)),
            BinOpKind::Sub => AbsValue::int(l.wrapping_sub(r)),
            BinOpKind::Mul => AbsValue::int(l.wrapping_mul(r)),
            BinOpKind::Div if r != 0 => AbsValue::int(l / r),
            BinOpKind::Mod if r != 0 => AbsValue::int(l % r),
            BinOpKind::Eq => AbsValue::Bool(l == r),
            BinOpKind::NotEq => AbsValue::Bool(l != r),
            BinOpKind::Lt => AbsValue::Bool(l < r),
            BinOpKind::Gt => AbsValue::Bool(l > r),
            BinOpKind::LtEq => AbsValue::Bool(l <= r),
            BinOpKind::GtEq => AbsValue::Bool(l >= r),
            BinOpKind::BitAnd => AbsValue::int(l & r),
            BinOpKind::BitOr => AbsValue::int(l | r),
            BinOpKind::BitXor => AbsValue::int(l ^ r),
            _ => AbsValue::Top,
        };
    }

    // Range-aware comparison evaluation using IntDomain
    match op {
        BinOpKind::Eq => {
            // If ranges don't overlap, equality is impossible
            if let (Some(l_min), Some(r_max)) = (left.min_bound(), right.max_bound()) {
                if l_min > r_max {
                    return AbsValue::Bool(false);
                }
            }
            if let (Some(l_max), Some(r_min)) = (left.max_bound(), right.min_bound()) {
                if l_max < r_min {
                    return AbsValue::Bool(false);
                }
            }
            // If both are exact and equal, that's handled by exact int above
            // Check if both are single-point domains at the same value
            if let (Some(l), Some(r)) = (left.as_exact_int(), right.as_exact_int()) {
                return AbsValue::Bool(l == r);
            }
        }
        BinOpKind::NotEq => {
            if let (Some(l_min), Some(r_max)) = (left.min_bound(), right.max_bound()) {
                if l_min > r_max {
                    return AbsValue::Bool(true);
                }
            }
            if let (Some(l_max), Some(r_min)) = (left.max_bound(), right.min_bound()) {
                if l_max < r_min {
                    return AbsValue::Bool(true);
                }
            }
        }
        BinOpKind::Gt => {
            if let (Some(l_min), Some(r_max)) = (left.min_bound(), right.max_bound()) {
                if l_min > r_max {
                    return AbsValue::Bool(true);
                }
            }
            if let (Some(l_max), Some(r_min)) = (left.max_bound(), right.min_bound()) {
                if l_max <= r_min {
                    return AbsValue::Bool(false);
                }
            }
        }
        BinOpKind::Lt => {
            if let (Some(l_max), Some(r_min)) = (left.max_bound(), right.min_bound()) {
                if l_max < r_min {
                    return AbsValue::Bool(true);
                }
            }
            if let (Some(l_min), Some(r_max)) = (left.min_bound(), right.max_bound()) {
                if l_min >= r_max {
                    return AbsValue::Bool(false);
                }
            }
        }
        BinOpKind::GtEq => {
            if let (Some(l_min), Some(r_max)) = (left.min_bound(), right.max_bound()) {
                if l_min >= r_max {
                    return AbsValue::Bool(true);
                }
            }
            if let (Some(l_max), Some(r_min)) = (left.max_bound(), right.min_bound()) {
                if l_max < r_min {
                    return AbsValue::Bool(false);
                }
            }
        }
        BinOpKind::LtEq => {
            if let (Some(l_max), Some(r_min)) = (left.max_bound(), right.min_bound()) {
                if l_max <= r_min {
                    return AbsValue::Bool(true);
                }
            }
            if let (Some(l_min), Some(r_max)) = (left.min_bound(), right.max_bound()) {
                if l_min > r_max {
                    return AbsValue::Bool(false);
                }
            }
        }

        // Interval arithmetic for Add/Sub/Mul when we have bounded domains
        BinOpKind::Add => {
            if let (Some(ld), Some(rd)) = (left.as_int_domain(), right.as_int_domain()) {
                if !ld.intervals.is_empty() && !rd.intervals.is_empty() {
                    let mut result = IntDomain::empty();
                    for a in &ld.intervals {
                        for b in &rd.intervals {
                            let lo = a.lo.saturating_add(b.lo);
                            let hi = a.hi.saturating_add(b.hi);
                            result = result.union(&IntDomain::new_range(lo, hi));
                        }
                    }
                    return AbsValue::IntDomain(result);
                }
            }
        }
        BinOpKind::Sub => {
            if let (Some(ld), Some(rd)) = (left.as_int_domain(), right.as_int_domain()) {
                if !ld.intervals.is_empty() && !rd.intervals.is_empty() {
                    let mut result = IntDomain::empty();
                    for a in &ld.intervals {
                        for b in &rd.intervals {
                            let lo = a.lo.saturating_sub(b.hi);
                            let hi = a.hi.saturating_sub(b.lo);
                            result = result.union(&IntDomain::new_range(lo, hi));
                        }
                    }
                    return AbsValue::IntDomain(result);
                }
            }
        }
        BinOpKind::Mul => {
            if let (Some(ld), Some(rd)) = (left.as_int_domain(), right.as_int_domain()) {
                if !ld.intervals.is_empty() && !rd.intervals.is_empty() {
                    let mut result = IntDomain::empty();
                    for a in &ld.intervals {
                        for b in &rd.intervals {
                            // For multiplication, consider all four corner products
                            let products = [
                                a.lo.saturating_mul(b.lo),
                                a.lo.saturating_mul(b.hi),
                                a.hi.saturating_mul(b.lo),
                                a.hi.saturating_mul(b.hi),
                            ];
                            let lo = *products.iter().min().unwrap();
                            let hi = *products.iter().max().unwrap();
                            result = result.union(&IntDomain::new_range(lo, hi));
                        }
                    }
                    return AbsValue::IntDomain(result);
                }
            }
        }
        BinOpKind::Div => {
            if let (Some(ld), Some(rd)) = (left.as_int_domain(), right.as_int_domain()) {
                if !ld.intervals.is_empty() && !rd.intervals.is_empty() {
                    // Only compute when divisor doesn't span zero
                    let r_min = rd.min_bound();
                    let r_max = rd.max_bound();
                    if let (Some(rmin), Some(rmax)) = (r_min, r_max) {
                        if rmin > 0 || rmax < 0 {
                            // Divisor is strictly positive or strictly negative
                            let mut result = IntDomain::empty();
                            for a in &ld.intervals {
                                for b in &rd.intervals {
                                    if b.lo == 0 || b.hi == 0 { continue; }
                                    // Integer division: consider all four corner quotients
                                    // (Solidity truncates toward zero)
                                    let quotients = [
                                        a.lo.checked_div(b.lo),
                                        a.lo.checked_div(b.hi),
                                        a.hi.checked_div(b.lo),
                                        a.hi.checked_div(b.hi),
                                    ];
                                    let vals: Vec<i128> = quotients.into_iter().flatten().collect();
                                    if !vals.is_empty() {
                                        let lo = *vals.iter().min().unwrap();
                                        let hi = *vals.iter().max().unwrap();
                                        result = result.union(&IntDomain::new_range(lo, hi));
                                    }
                                }
                            }
                            if !result.is_empty() {
                                return AbsValue::IntDomain(result);
                            }
                        }
                    }
                }
            }
        }
        BinOpKind::Mod => {
            // a % b is always in [0, |b|-1] for unsigned, or [-(|b|-1), |b|-1] for signed
            // Conservative: if we know divisor bounds, result is in [0, max_abs_b - 1]
            if let Some(rd) = right.as_int_domain() {
                if let (Some(rmin), Some(rmax)) = (rd.min_bound(), rd.max_bound()) {
                    if rmin > 0 {
                        // Positive divisor: result ∈ [0, rmax - 1]
                        return AbsValue::IntDomain(IntDomain::new_range(0, rmax - 1));
                    } else if rmax < 0 {
                        // Negative divisor: result ∈ [rmin + 1, 0]
                        return AbsValue::IntDomain(IntDomain::new_range(rmin + 1, 0));
                    }
                }
            }
        }
        _ => {}
    }

    // Bool operations
    if let (AbsValue::Bool(l), AbsValue::Bool(r)) = (left, right) {
        return match op {
            BinOpKind::And => AbsValue::Bool(*l && *r),
            BinOpKind::Or => AbsValue::Bool(*l || *r),
            BinOpKind::Eq => AbsValue::Bool(l == r),
            BinOpKind::NotEq => AbsValue::Bool(l != r),
            _ => AbsValue::Top,
        };
    }

    AbsValue::Top
}

fn eval_unop(op: UnOpKind, val: &AbsValue) -> AbsValue {
    match (op, val) {
        (UnOpKind::Not, AbsValue::Bool(b)) => AbsValue::Bool(!b),
        (UnOpKind::Neg, AbsValue::IntDomain(d)) => {
            if let Some(v) = d.as_exact() {
                AbsValue::int(-v)
            } else {
                // -[a,b] = [-b, -a], handle multi-interval
                let mut result = IntDomain::empty();
                for (lo, hi) in d.intervals_as_pairs() {
                    // Negate flips and reverses: -[lo, hi] = [-hi, -lo]
                    // Saturating neg to handle i128::MIN
                    let new_lo = hi.checked_neg().unwrap_or(i128::MAX);
                    let new_hi = lo.checked_neg().unwrap_or(i128::MAX);
                    if new_lo <= new_hi {
                        result = result.union(&IntDomain::new_range(new_lo, new_hi));
                    }
                }
                if result.is_empty() {
                    AbsValue::Top
                } else {
                    AbsValue::IntDomain(result)
                }
            }
        }
        (UnOpKind::BitNot, AbsValue::IntDomain(d)) => {
            if let Some(v) = d.as_exact() {
                AbsValue::int(!v)
            } else {
                AbsValue::Top
            }
        }
        _ => AbsValue::Top,
    }
}

/// Check if an assertion is satisfiable given the current environment.
/// `positive` = true means we're asserting the expression is true;
/// `positive` = false means we're asserting it's false.
fn check_assert(
    expr: &ConstraintExpr,
    env: &HashMap<VarRef, AbsValue>,
    positive: bool,
) -> bool {
    let val = eval_expr(expr, env);

    match val {
        AbsValue::Bool(b) => {
            if positive { b } else { !b }
        }
        AbsValue::IntDomain(d) => {
            if let Some(v) = d.as_exact() {
                // In Solidity, non-zero is truthy
                if positive { v != 0 } else { v == 0 }
            } else {
                true // Can't prove infeasible
            }
        }
        AbsValue::BoolDomain { can_be_true, can_be_false } => {
            if positive { can_be_true } else { can_be_false }
        }
        AbsValue::Top => true, // Can't prove infeasible
    }
}

/// The effective comparison operation after accounting for Assert/AssertNot polarity.
#[derive(Debug, Clone, Copy)]
enum NarrowOp {
    Gt,  // left > right
    Ge,  // left >= right
    Lt,  // left < right
    Le,  // left <= right
}

/// Narrow both sides of a comparison, supporting both Var-vs-Const AND Var-vs-Var.
///
/// For Var-vs-Const (the original behavior): use the exact constant to narrow.
/// For Var-vs-Var (NEW): use the other variable's domain bounds to narrow.
///   e.g. Assert(a < b): narrow a.max to b.max-1, narrow b.min to a.min+1
fn narrow_comparison(
    left: &ConstraintExpr,
    right: &ConstraintExpr,
    env: &HashMap<VarRef, AbsValue>,
    out_env: &mut HashMap<VarRef, AbsValue>,
    op: NarrowOp,
) {
    let lv = eval_expr(left, env);
    let rv = eval_expr(right, env);

    // Narrow left variable
    if let ConstraintExpr::Var(ref left_var) = *left {
        let current = out_env.get(left_var).cloned()
            .unwrap_or_else(|| env.get(left_var).cloned().unwrap_or(AbsValue::Top));
        // Try exact constant first (more precise)
        if let Some(rv_exact) = rv.as_exact_int() {
            let narrowed = match op {
                NarrowOp::Gt => current.narrow_gt(rv_exact),
                NarrowOp::Ge => current.narrow_ge(rv_exact),
                NarrowOp::Lt => current.narrow_lt(rv_exact),
                NarrowOp::Le => current.narrow_le(rv_exact),
            };
            out_env.insert(left_var.clone(), narrowed);
        } else {
            // Var-vs-Var: use the RHS domain bounds
            let narrowed = match op {
                NarrowOp::Gt => {
                    // left > right: left.min > right.min (at least), left >= right.min + 1
                    if let Some(r_min) = rv.min_bound() {
                        current.narrow_gt(r_min)
                    } else { current }
                }
                NarrowOp::Ge => {
                    // left >= right: left >= right.min
                    if let Some(r_min) = rv.min_bound() {
                        current.narrow_ge(r_min)
                    } else { current }
                }
                NarrowOp::Lt => {
                    // left < right: left < right.max, so left <= right.max - 1
                    if let Some(r_max) = rv.max_bound() {
                        current.narrow_lt(r_max)
                    } else { current }
                }
                NarrowOp::Le => {
                    // left <= right: left <= right.max
                    if let Some(r_max) = rv.max_bound() {
                        current.narrow_le(r_max)
                    } else { current }
                }
            };
            out_env.insert(left_var.clone(), narrowed);
        }
    }

    // Narrow right variable (reversed comparison)
    if let ConstraintExpr::Var(ref right_var) = *right {
        let current = out_env.get(right_var).cloned()
            .unwrap_or_else(|| env.get(right_var).cloned().unwrap_or(AbsValue::Top));
        // Try exact constant first
        if let Some(lv_exact) = lv.as_exact_int() {
            let narrowed = match op {
                NarrowOp::Gt => current.narrow_lt(lv_exact),   // left > right → right < left
                NarrowOp::Ge => current.narrow_le(lv_exact),   // left >= right → right <= left
                NarrowOp::Lt => current.narrow_gt(lv_exact),   // left < right → right > left
                NarrowOp::Le => current.narrow_ge(lv_exact),   // left <= right → right >= left
            };
            out_env.insert(right_var.clone(), narrowed);
        } else {
            // Var-vs-Var: use the LHS domain bounds
            let narrowed = match op {
                NarrowOp::Gt => {
                    // left > right → right < left.max
                    if let Some(l_max) = lv.max_bound() {
                        current.narrow_lt(l_max)
                    } else { current }
                }
                NarrowOp::Ge => {
                    // left >= right → right <= left.max
                    if let Some(l_max) = lv.max_bound() {
                        current.narrow_le(l_max)
                    } else { current }
                }
                NarrowOp::Lt => {
                    // left < right → right > left.min
                    if let Some(l_min) = lv.min_bound() {
                        current.narrow_gt(l_min)
                    } else { current }
                }
                NarrowOp::Le => {
                    // left <= right → right >= left.min
                    if let Some(l_min) = lv.min_bound() {
                        current.narrow_ge(l_min)
                    } else { current }
                }
            };
            out_env.insert(right_var.clone(), narrowed);
        }
    }
}

/// Narrow environment variables based on an assertion.
fn narrow_from_assert(
    expr: &ConstraintExpr,
    env: &HashMap<VarRef, AbsValue>,
    positive: bool,
    out_env: &mut HashMap<VarRef, AbsValue>,
) {
    match expr {
        // Assert(Var(x) == expr) -> narrow x to the RHS value/domain
        ConstraintExpr::BinOp { op: BinOpKind::Eq, left, right } if positive => {
            let lv = eval_expr(left, env);
            let rv = eval_expr(right, env);
            if let ConstraintExpr::Var(ref var) = **left {
                if let Some(v) = rv.as_exact_int() {
                    let current = out_env.get(var).cloned()
                        .unwrap_or_else(|| env.get(var).cloned().unwrap_or(AbsValue::Top));
                    out_env.insert(var.clone(), current.narrow_eq_val(v));
                } else if let Some(rd) = rv.as_int_domain() {
                    // Var-vs-Var equality: intersect domains (a == b means a ∈ dom(b))
                    let current = out_env.get(var).cloned()
                        .unwrap_or_else(|| env.get(var).cloned().unwrap_or(AbsValue::Top));
                    if let Some(cd) = current.as_int_domain() {
                        out_env.insert(var.clone(), AbsValue::IntDomain(cd.intersect(rd)));
                    } else if matches!(current, AbsValue::Top) {
                        out_env.insert(var.clone(), AbsValue::IntDomain(rd.clone()));
                    }
                } else if !matches!(rv, AbsValue::Top) {
                    out_env.insert(var.clone(), rv.clone());
                }
            }
            if let ConstraintExpr::Var(ref var) = **right {
                if let Some(v) = lv.as_exact_int() {
                    let current = out_env.get(var).cloned()
                        .unwrap_or_else(|| env.get(var).cloned().unwrap_or(AbsValue::Top));
                    out_env.insert(var.clone(), current.narrow_eq_val(v));
                } else if let Some(ld) = lv.as_int_domain() {
                    // Var-vs-Var equality: intersect domains
                    let current = out_env.get(var).cloned()
                        .unwrap_or_else(|| env.get(var).cloned().unwrap_or(AbsValue::Top));
                    if let Some(cd) = current.as_int_domain() {
                        out_env.insert(var.clone(), AbsValue::IntDomain(cd.intersect(ld)));
                    } else if matches!(current, AbsValue::Top) {
                        out_env.insert(var.clone(), AbsValue::IntDomain(ld.clone()));
                    }
                } else if !matches!(lv, AbsValue::Top) {
                    out_env.insert(var.clone(), lv.clone());
                }
            }
        }

        // Assert(NOT (Var(x) == IntLit(v))) i.e. x != v — NOW with exclusion sets!
        ConstraintExpr::BinOp { op: BinOpKind::Eq, left, right } if !positive => {
            if let ConstraintExpr::Var(ref var) = **left {
                if let Some(v) = eval_expr(right, env).as_exact_int() {
                    let current = out_env.get(var).cloned()
                        .unwrap_or_else(|| env.get(var).cloned().unwrap_or(AbsValue::Top));
                    out_env.insert(var.clone(), current.narrow_ne(v));
                }
            }
            if let ConstraintExpr::Var(ref var) = **right {
                if let Some(v) = eval_expr(left, env).as_exact_int() {
                    let current = out_env.get(var).cloned()
                        .unwrap_or_else(|| env.get(var).cloned().unwrap_or(AbsValue::Top));
                    out_env.insert(var.clone(), current.narrow_ne(v));
                }
            }
        }

        // Assert(Var(x) != IntLit(v)) — add exclusion
        ConstraintExpr::BinOp { op: BinOpKind::NotEq, left, right } if positive => {
            if let ConstraintExpr::Var(ref var) = **left {
                if let Some(v) = eval_expr(right, env).as_exact_int() {
                    let current = out_env.get(var).cloned()
                        .unwrap_or_else(|| env.get(var).cloned().unwrap_or(AbsValue::Top));
                    out_env.insert(var.clone(), current.narrow_ne(v));
                }
            }
            if let ConstraintExpr::Var(ref var) = **right {
                if let Some(v) = eval_expr(left, env).as_exact_int() {
                    let current = out_env.get(var).cloned()
                        .unwrap_or_else(|| env.get(var).cloned().unwrap_or(AbsValue::Top));
                    out_env.insert(var.clone(), current.narrow_ne(v));
                }
            }
        }

        // AssertNot(x != v) means x == v
        ConstraintExpr::BinOp { op: BinOpKind::NotEq, left, right } if !positive => {
            if let ConstraintExpr::Var(ref var) = **left {
                if let Some(v) = eval_expr(right, env).as_exact_int() {
                    let current = out_env.get(var).cloned()
                        .unwrap_or_else(|| env.get(var).cloned().unwrap_or(AbsValue::Top));
                    out_env.insert(var.clone(), current.narrow_eq_val(v));
                }
            }
            if let ConstraintExpr::Var(ref var) = **right {
                if let Some(v) = eval_expr(left, env).as_exact_int() {
                    let current = out_env.get(var).cloned()
                        .unwrap_or_else(|| env.get(var).cloned().unwrap_or(AbsValue::Top));
                    out_env.insert(var.clone(), current.narrow_eq_val(v));
                }
            }
        }

        // Assert(x > v) → narrow x min to v+1
        ConstraintExpr::BinOp { op: BinOpKind::Gt, left, right } if positive => {
            narrow_comparison(left, right, env, out_env, NarrowOp::Gt);
        }

        // AssertNot(x > v) means x <= v
        ConstraintExpr::BinOp { op: BinOpKind::Gt, left, right } if !positive => {
            narrow_comparison(left, right, env, out_env, NarrowOp::Le);
        }

        // Assert(x >= v) → narrow x min to v
        ConstraintExpr::BinOp { op: BinOpKind::GtEq, left, right } if positive => {
            narrow_comparison(left, right, env, out_env, NarrowOp::Ge);
        }

        // AssertNot(x >= v) means x < v
        ConstraintExpr::BinOp { op: BinOpKind::GtEq, left, right } if !positive => {
            narrow_comparison(left, right, env, out_env, NarrowOp::Lt);
        }

        // Assert(x < v) → narrow x max to v-1
        ConstraintExpr::BinOp { op: BinOpKind::Lt, left, right } if positive => {
            narrow_comparison(left, right, env, out_env, NarrowOp::Lt);
        }

        // AssertNot(x < v) means x >= v
        ConstraintExpr::BinOp { op: BinOpKind::Lt, left, right } if !positive => {
            narrow_comparison(left, right, env, out_env, NarrowOp::Ge);
        }

        // Assert(x <= v) → narrow x max to v
        ConstraintExpr::BinOp { op: BinOpKind::LtEq, left, right } if positive => {
            narrow_comparison(left, right, env, out_env, NarrowOp::Le);
        }

        // AssertNot(x <= v) means x > v
        ConstraintExpr::BinOp { op: BinOpKind::LtEq, left, right } if !positive => {
            narrow_comparison(left, right, env, out_env, NarrowOp::Gt);
        }

        // Assert(Var(x)) where x is a bool — means x = true
        ConstraintExpr::Var(ref var) if positive => {
            out_env.insert(var.clone(), AbsValue::Bool(true));
        }

        // Assert(NOT Var(x)) — means x = false
        ConstraintExpr::Var(ref var) if !positive => {
            out_env.insert(var.clone(), AbsValue::Bool(false));
        }

        // Assert(!expr) -> Assert(NOT expr) with flipped polarity
        ConstraintExpr::UnOp { op: UnOpKind::Not, operand } => {
            narrow_from_assert(operand, env, !positive, out_env);
        }

        // Assert(a && b) -> both must be true
        ConstraintExpr::BinOp { op: BinOpKind::And, left, right } if positive => {
            narrow_from_assert(left, env, true, out_env);
            narrow_from_assert(right, env, true, out_env);
        }

        // Assert(NOT (a || b)) -> both must be false
        ConstraintExpr::BinOp { op: BinOpKind::Or, left, right } if !positive => {
            narrow_from_assert(left, env, false, out_env);
            narrow_from_assert(right, env, false, out_env);
        }

        _ => {}
    }
}

/// Run feasibility checking on all paths, filtering out infeasible ones.
/// Returns (feasible_paths, total_infeasible_count).
pub fn filter_infeasible_paths(paths: &mut Vec<Path>) -> usize {
    let mut infeasible_count = 0;
    for path in paths.iter_mut() {
        check_feasibility(path);
        if !path.feasible {
            infeasible_count += 1;
        }
    }
    infeasible_count
}

/// Run feasibility checking with global range seeding on all paths.
#[allow(dead_code)]
pub fn filter_infeasible_paths_with_env(
    paths: &mut Vec<Path>,
    initial_env: &HashMap<VarRef, AbsValue>,
) -> usize {
    let mut infeasible_count = 0;
    for path in paths.iter_mut() {
        check_feasibility_with_env(path, initial_env.clone());
        if !path.feasible {
            infeasible_count += 1;
        }
    }
    infeasible_count
}
