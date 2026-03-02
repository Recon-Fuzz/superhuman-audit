//! Type substitution engine for polymorphic built-in types.
//!
//! Ports the TS `polymorphic.ts` module. Implements a unification-based
//! type variable substitution system for TVar and TRest type parameters.

use std::collections::HashMap;
use thiserror::Error;

use super::type_node::*;


/// A mapping from type variable names to their substituted types.
/// Single types map to `SubstitutionValue::Single`, while TRest variables
/// map to `SubstitutionValue::List`.
pub type TypeSubstitution = HashMap<String, SubstitutionValue>;

/// The substituted value for a type variable.
#[derive(Debug, Clone)]
pub enum SubstitutionValue {
    /// A single type (for TVar).
    Single(TypeNode),
    /// A list of types (for TRest).
    List(Vec<TypeNode>),
}

/// Error when type pattern matching fails.
#[derive(Error, Debug)]
#[error("Type pattern mismatch: expected {expected}, got {actual}")]
pub struct TypePatternMismatchError {
    pub expected: String,
    pub actual: String,
}

/// Build a substitution from a pattern type to a concrete type.
///
/// When `pattern` contains TVar/TRest type variables, they are matched against
/// corresponding positions in `concrete` and recorded in the substitution map.
pub fn build_substitution(
    pattern: &TypeNode,
    concrete: &TypeNode,
    m: &mut TypeSubstitution,
    version: &str,
) -> Result<(), TypePatternMismatchError> {
    match pattern {
        // TVar matches any single type
        TypeNode::TVar(tv) => {
            if let Some(existing) = m.get(&tv.name) {
                // Check consistency
                match existing {
                    SubstitutionValue::Single(existing_type) => {
                        if existing_type != concrete {
                            return Err(TypePatternMismatchError {
                                expected: existing_type.pp(),
                                actual: concrete.pp(),
                            });
                        }
                    }
                    _ => {
                        return Err(TypePatternMismatchError {
                            expected: format!("<TVar {}>", tv.name),
                            actual: concrete.pp(),
                        });
                    }
                }
            } else {
                m.insert(tv.name.clone(), SubstitutionValue::Single(concrete.clone()));
            }
            Ok(())
        }

        // TRest should be handled at the list level (build_substitutions)
        TypeNode::TRest(_) => Ok(()),

        // Recursive composite types
        TypeNode::Array(pat_arr) => {
            if let TypeNode::Array(conc_arr) = concrete {
                // Check array sizes match if both have sizes
                match (&pat_arr.size, &conc_arr.size) {
                    (Some(pat_size), Some(conc_size)) => {
                        if pat_size != conc_size {
                            return Err(TypePatternMismatchError {
                                expected: format!("array of size {}", pat_size),
                                actual: format!("array of size {}", conc_size),
                            });
                        }
                    }
                    (Some(pat_size), None) => {
                        return Err(TypePatternMismatchError {
                            expected: format!("fixed-size array [{}]", pat_size),
                            actual: "dynamic array".to_string(),
                        });
                    }
                    _ => {} // pattern dynamic or both None: ok
                }
                build_substitution(&pat_arr.element_type, &conc_arr.element_type, m, version)
            } else {
                Err(TypePatternMismatchError {
                    expected: pattern.pp(),
                    actual: concrete.pp(),
                })
            }
        }

        TypeNode::Pointer(pat_ptr) => {
            if let TypeNode::Pointer(conc_ptr) = concrete {
                build_substitution(&pat_ptr.to, &conc_ptr.to, m, version)
            } else {
                Err(TypePatternMismatchError {
                    expected: pattern.pp(),
                    actual: concrete.pp(),
                })
            }
        }

        TypeNode::Tuple(pat_tup) => {
            if let TypeNode::Tuple(conc_tup) = concrete {
                for (p, c) in pat_tup.elements.iter().zip(conc_tup.elements.iter()) {
                    match (p, c) {
                        (Some(pt), Some(ct)) => {
                            build_substitution(pt, ct, m, version)?;
                        }
                        (None, None) => {
                            // Both are gaps, skip gracefully
                        }
                        (Some(_), None) | (None, Some(_)) => {
                            // Mismatch: one has an element and the other doesn't
                            // Skip gracefully rather than erroring (TS behavior)
                        }
                    }
                }
                Ok(())
            } else {
                Err(TypePatternMismatchError {
                    expected: pattern.pp(),
                    actual: concrete.pp(),
                })
            }
        }

        TypeNode::Mapping(pat_map) => {
            if let TypeNode::Mapping(conc_map) = concrete {
                build_substitution(&pat_map.key_type, &conc_map.key_type, m, version)?;
                build_substitution(&pat_map.value_type, &conc_map.value_type, m, version)
            } else {
                Err(TypePatternMismatchError {
                    expected: pattern.pp(),
                    actual: concrete.pp(),
                })
            }
        }

        TypeNode::TypeName(pat_tn) => {
            if let TypeNode::TypeName(conc_tn) = concrete {
                build_substitution(&pat_tn.inner, &conc_tn.inner, m, version)
            } else {
                Err(TypePatternMismatchError {
                    expected: pattern.pp(),
                    actual: concrete.pp(),
                })
            }
        }

        TypeNode::Function(pat_fn) => {
            if let TypeNode::Function(conc_fn) = concrete {
                // Check visibility and state_mutability match before recursing
                if pat_fn.visibility != conc_fn.visibility {
                    return Err(TypePatternMismatchError {
                        expected: format!("function with visibility {:?}", pat_fn.visibility),
                        actual: format!("function with visibility {:?}", conc_fn.visibility),
                    });
                }
                if pat_fn.state_mutability != conc_fn.state_mutability {
                    return Err(TypePatternMismatchError {
                        expected: format!("function with mutability {:?}", pat_fn.state_mutability),
                        actual: format!("function with mutability {:?}", conc_fn.state_mutability),
                    });
                }
                build_substitutions(&pat_fn.parameters, &conc_fn.parameters, m, version)?;
                build_substitutions(&pat_fn.returns, &conc_fn.returns, m, version)
            } else {
                Err(TypePatternMismatchError {
                    expected: pattern.pp(),
                    actual: concrete.pp(),
                })
            }
        }

        // BuiltinFunctionType: recurse on params and returns
        TypeNode::BuiltinFunction(pat_bf) => {
            if let TypeNode::BuiltinFunction(conc_bf) = concrete {
                build_substitutions(&pat_bf.parameters, &conc_bf.parameters, m, version)?;
                build_substitutions(&pat_bf.returns, &conc_bf.returns, m, version)
            } else {
                Err(TypePatternMismatchError {
                    expected: pattern.pp(),
                    actual: concrete.pp(),
                })
            }
        }

        // BuiltinStructType: match member-by-member
        TypeNode::BuiltinStruct(pat_bs) => {
            if let TypeNode::BuiltinStruct(conc_bs) = concrete {
                for (pat_name, pat_t) in &pat_bs.members {
                    if let Some((_, conc_t)) = conc_bs.members.iter().find(|(n, _)| n == pat_name) {
                        build_substitution(pat_t, conc_t, m, version)?;
                    }
                }
                Ok(())
            } else {
                Err(TypePatternMismatchError {
                    expected: pattern.pp(),
                    actual: concrete.pp(),
                })
            }
        }

        // For non-composite types, check equality then castable fallback
        _ => {
            if pattern == concrete {
                Ok(())
            } else if super::utils::castable(concrete, pattern, version) {
                Ok(())
            } else {
                Err(TypePatternMismatchError {
                    expected: pattern.pp(),
                    actual: concrete.pp(),
                })
            }
        }
    }
}

/// Build substitutions from a list of patterns to a list of concretes.
///
/// Supports TRest as the last element of patterns, which matches
/// the remaining concrete types.
pub fn build_substitutions(
    patterns: &[TypeNode],
    concretes: &[TypeNode],
    m: &mut TypeSubstitution,
    version: &str,
) -> Result<(), TypePatternMismatchError> {
    // Check if last pattern is a TRest
    let has_rest = patterns.last().map_or(false, |p| matches!(p, TypeNode::TRest(_)));

    if has_rest {
        let fixed_patterns = &patterns[..patterns.len() - 1];
        let rest_name = match patterns.last() {
            Some(TypeNode::TRest(tr)) => &tr.name,
            _ => unreachable!(),
        };

        // Validate enough concretes for fixed patterns
        if concretes.len() < fixed_patterns.len() {
            return Err(TypePatternMismatchError {
                expected: format!("at least {} parameters", fixed_patterns.len()),
                actual: format!("{} arguments", concretes.len()),
            });
        }

        // Match fixed patterns
        for (pat, conc) in fixed_patterns.iter().zip(concretes.iter()) {
            build_substitution(pat, conc, m, version)?;
        }

        // Remaining concretes go to the TRest variable
        let rest_types: Vec<TypeNode> = if concretes.len() > fixed_patterns.len() {
            concretes[fixed_patterns.len()..].to_vec()
        } else {
            vec![]
        };

        // Check if an existing mapping exists with the same key
        if let Some(existing) = m.get(rest_name) {
            match existing {
                SubstitutionValue::List(existing_types) => {
                    if existing_types != &rest_types {
                        return Err(TypePatternMismatchError {
                            expected: format!("TRest {} = {:?}", rest_name, existing_types.iter().map(|t| t.pp()).collect::<Vec<_>>()),
                            actual: format!("{:?}", rest_types.iter().map(|t| t.pp()).collect::<Vec<_>>()),
                        });
                    }
                }
                SubstitutionValue::Single(_) => {
                    return Err(TypePatternMismatchError {
                        expected: format!("<TRest {}>", rest_name),
                        actual: "conflicting single value".to_string(),
                    });
                }
            }
        } else {
            m.insert(rest_name.clone(), SubstitutionValue::List(rest_types));
        }
        Ok(())
    } else {
        // No rest: match 1:1
        if patterns.len() > concretes.len() {
            return Err(TypePatternMismatchError {
                expected: format!("{} parameters", patterns.len()),
                actual: format!("{} arguments", concretes.len()),
            });
        }
        for (pat, conc) in patterns.iter().zip(concretes.iter()) {
            build_substitution(pat, conc, m, version)?;
        }
        Ok(())
    }
}

/// Apply a substitution to a single type node.
///
/// Replaces TVar nodes with their mapped types and recursively processes
/// composite types.
pub fn apply_substitution(t: &TypeNode, m: &TypeSubstitution) -> TypeNode {
    match t {
        TypeNode::TVar(tv) => {
            if let Some(sub) = m.get(&tv.name) {
                match sub {
                    SubstitutionValue::Single(replacement) => replacement.clone(),
                    SubstitutionValue::List(_) => {
                        // TVar should never map to a list
                        t.clone()
                    }
                }
            } else {
                t.clone()
            }
        }

        TypeNode::TRest(_) => t.clone(),

        TypeNode::Array(arr) => TypeNode::Array(ArrayType {
            element_type: Box::new(apply_substitution(&arr.element_type, m)),
            size: arr.size.clone(),
        }),

        TypeNode::Pointer(ptr) => TypeNode::Pointer(PointerType {
            to: Box::new(apply_substitution(&ptr.to, m)),
            location: ptr.location,
            kind: ptr.kind,
        }),

        TypeNode::Tuple(tup) => TypeNode::Tuple(TupleType {
            elements: tup
                .elements
                .iter()
                .map(|e| e.as_ref().map(|t| apply_substitution(t, m)))
                .collect(),
        }),

        TypeNode::Mapping(map) => TypeNode::Mapping(MappingType {
            key_type: Box::new(apply_substitution(&map.key_type, m)),
            value_type: Box::new(apply_substitution(&map.value_type, m)),
        }),

        TypeNode::TypeName(tn) => TypeNode::TypeName(TypeNameType {
            inner: Box::new(apply_substitution(&tn.inner, m)),
        }),

        TypeNode::Function(ft) => TypeNode::Function(FunctionType {
            name: ft.name.clone(),
            parameters: apply_substitutions(&ft.parameters, m),
            returns: apply_substitutions(&ft.returns, m),
            visibility: ft.visibility,
            state_mutability: ft.state_mutability,
            implicit_first_arg: ft.implicit_first_arg,
        }),

        TypeNode::BuiltinFunction(bf) => TypeNode::BuiltinFunction(BuiltinFunctionType {
            name: bf.name.clone(),
            parameters: apply_substitutions(&bf.parameters, m),
            returns: apply_substitutions(&bf.returns, m),
        }),

        TypeNode::BuiltinStruct(bs) => TypeNode::BuiltinStruct(BuiltinStructType {
            name: bs.name.clone(),
            members: bs
                .members
                .iter()
                .map(|(name, t)| (name.clone(), apply_substitution(t, m)))
                .collect(),
        }),

        TypeNode::Event(ev) => TypeNode::Event(EventType {
            name: ev.name.clone(),
            parameters: apply_substitutions(&ev.parameters, m),
            definition: ev.definition,
        }),

        TypeNode::Error(er) => TypeNode::Error(ErrorType {
            name: er.name.clone(),
            parameters: apply_substitutions(&er.parameters, m),
            definition: er.definition,
        }),

        _ => t.clone(),
    }
}

/// Apply substitutions to a list of types.
///
/// If the last element is a TRest and its substitution is a list,
/// the list is expanded in place.
pub fn apply_substitutions(ts: &[TypeNode], m: &TypeSubstitution) -> Vec<TypeNode> {
    let mut result = Vec::new();

    for t in ts {
        match t {
            TypeNode::TRest(tr) => {
                if let Some(sub) = m.get(&tr.name) {
                    match sub {
                        SubstitutionValue::List(types) => {
                            result.extend(types.clone());
                        }
                        SubstitutionValue::Single(single) => {
                            result.push(single.clone());
                        }
                    }
                } else {
                    // Preserve unmapped TRest (TS behavior)
                    result.push(t.clone());
                }
            }
            _ => {
                result.push(apply_substitution(t, m));
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tvar_substitution() {
        let pattern = TypeNode::TVar(TVarType { name: "T".to_string() });
        let concrete = TypeNode::Int(IntType { n_bits: 256, signed: false });
        let mut m = TypeSubstitution::new();
        build_substitution(&pattern, &concrete, &mut m, "0.8.0").unwrap();

        assert!(matches!(m.get("T"), Some(SubstitutionValue::Single(_))));
        let result = apply_substitution(&pattern, &m);
        assert_eq!(result, concrete);
    }

    #[test]
    fn test_trest_substitution() {
        let patterns = vec![
            TypeNode::FixedBytes(FixedBytesType { size: 4 }),
            TypeNode::TRest(TRestType { name: "T".to_string() }),
        ];
        let concretes = vec![
            TypeNode::FixedBytes(FixedBytesType { size: 4 }),
            TypeNode::Int(IntType { n_bits: 256, signed: false }),
            TypeNode::Bool,
        ];
        let mut m = TypeSubstitution::new();
        build_substitutions(&patterns, &concretes, &mut m, "0.8.0").unwrap();

        match m.get("T") {
            Some(SubstitutionValue::List(types)) => {
                assert_eq!(types.len(), 2);
                assert_eq!(types[0], TypeNode::Int(IntType { n_bits: 256, signed: false }));
                assert_eq!(types[1], TypeNode::Bool);
            }
            _ => panic!("Expected list substitution"),
        }
    }

    #[test]
    fn test_apply_to_function_type() {
        let mut m = TypeSubstitution::new();
        m.insert("T".to_string(), SubstitutionValue::Single(
            TypeNode::Int(IntType { n_bits: 256, signed: false }),
        ));

        let pattern = TypeNode::BuiltinStruct(BuiltinStructType {
            name: "typeInt".to_string(),
            members: vec![
                ("min".to_string(), TypeNode::TVar(TVarType { name: "T".to_string() })),
                ("max".to_string(), TypeNode::TVar(TVarType { name: "T".to_string() })),
            ],
        });

        let result = apply_substitution(&pattern, &m);
        if let TypeNode::BuiltinStruct(bs) = &result {
            assert_eq!(bs.members[0].1, TypeNode::Int(IntType { n_bits: 256, signed: false }));
            assert_eq!(bs.members[1].1, TypeNode::Int(IntType { n_bits: 256, signed: false }));
        } else {
            panic!("Expected BuiltinStruct");
        }
    }
}
