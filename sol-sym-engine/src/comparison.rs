use crate::value::Value;

/// Less than.
pub fn lt(a: &Value, b: &Value, signed: bool) -> Value {
    let result = if signed {
        a.to_i256() < b.to_i256()
    } else {
        a.to_u256() < b.to_u256()
    };
    Value::Bool(result)
}

/// Greater than.
pub fn gt(a: &Value, b: &Value, signed: bool) -> Value {
    let result = if signed {
        a.to_i256() > b.to_i256()
    } else {
        a.to_u256() > b.to_u256()
    };
    Value::Bool(result)
}

/// Less than or equal.
pub fn le(a: &Value, b: &Value, signed: bool) -> Value {
    let result = if signed {
        a.to_i256() <= b.to_i256()
    } else {
        a.to_u256() <= b.to_u256()
    };
    Value::Bool(result)
}

/// Greater than or equal.
pub fn ge(a: &Value, b: &Value, signed: bool) -> Value {
    let result = if signed {
        a.to_i256() >= b.to_i256()
    } else {
        a.to_u256() >= b.to_u256()
    };
    Value::Bool(result)
}

/// Equality.
pub fn eq(a: &Value, b: &Value) -> Value {
    let result = match (a, b) {
        (Value::Uint { val: av, .. }, Value::Uint { val: bv, .. }) => av == bv,
        (Value::Int { val: av, .. }, Value::Int { val: bv, .. }) => av == bv,
        (Value::Bool(av), Value::Bool(bv)) => av == bv,
        (Value::Address(av), Value::Address(bv)) => av == bv,
        (Value::FixedBytes { val: av, size: as_ }, Value::FixedBytes { val: bv, size: bs }) => {
            as_ == bs && av == bv
        }
        (Value::Enum(av), Value::Enum(bv)) => av == bv,
        // Cross-type: compare U256 representations
        _ => a.to_u256() == b.to_u256(),
    };
    Value::Bool(result)
}

/// Not equal.
pub fn ne(a: &Value, b: &Value) -> Value {
    let r = eq(a, b);
    Value::Bool(!r.is_true())
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloy_primitives::{U256, I256};

    #[test]
    fn test_lt_unsigned() {
        let a = Value::uint(256, U256::from(5));
        let b = Value::uint(256, U256::from(10));
        assert!(lt(&a, &b, false).is_true());
        assert!(!lt(&b, &a, false).is_true());
    }

    #[test]
    fn test_lt_signed() {
        let a = Value::int(256, I256::try_from(-5i64).unwrap());
        let b = Value::int(256, I256::try_from(5i64).unwrap());
        assert!(lt(&a, &b, true).is_true());
        assert!(!lt(&b, &a, true).is_true());
    }

    #[test]
    fn test_eq_values() {
        let a = Value::uint(256, U256::from(42));
        let b = Value::uint(256, U256::from(42));
        assert!(eq(&a, &b).is_true());
    }

    #[test]
    fn test_ne_values() {
        let a = Value::uint(256, U256::from(42));
        let b = Value::uint(256, U256::from(43));
        assert!(ne(&a, &b).is_true());
    }

    #[test]
    fn test_eq_bool() {
        assert!(eq(&Value::Bool(true), &Value::Bool(true)).is_true());
        assert!(!eq(&Value::Bool(true), &Value::Bool(false)).is_true());
    }
}
