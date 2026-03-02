use super::types::*;
use crate::ast::constants::DataLocation;
use num_bigint::BigInt;
use std::str::FromStr;

/// Parse a Solc typeIdentifier string into a TypeIdentifier AST.
///
/// Examples:
/// - `t_uint256` -> Int { n_bits: 256, signed: false }
/// - `t_address` -> Address { payable: false }
/// - `t_mapping$_t_address_$_t_uint256_$` -> Mapping { ... }
/// - `t_array$_t_uint256_$dyn_$_storage` -> Pointer { to: Array { ... }, location: Storage }
pub fn parse_type_identifier(input: &str) -> Option<TypeIdentifier> {
    let mut parser = TypeIdentifierParser::new(input);
    parser.parse()
}

struct TypeIdentifierParser<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> TypeIdentifierParser<'a> {
    fn new(input: &'a str) -> Self {
        Self { input, pos: 0 }
    }

    fn remaining(&self) -> &str {
        &self.input[self.pos..]
    }

    fn starts_with(&self, prefix: &str) -> bool {
        self.input[self.pos..].starts_with(prefix)
    }

    fn consume(&mut self, prefix: &str) -> bool {
        if self.input[self.pos..].starts_with(prefix) {
            self.pos += prefix.len();
            true
        } else {
            false
        }
    }

    fn parse(&mut self) -> Option<TypeIdentifier> {
        self.parse_type()
    }

    fn parse_type(&mut self) -> Option<TypeIdentifier> {
        // Elementary types
        if self.consume("t_bool") {
            return Some(TypeIdentifier::Bool);
        }
        if self.consume("t_address_payable") {
            return self.wrap_location(TypeIdentifier::Address { payable: true });
        }
        if self.consume("t_address") {
            return self.wrap_location(TypeIdentifier::Address { payable: false });
        }

        // String literal: t_stringliteral_<hex> (must come before t_string)
        if self.consume("t_stringliteral_") {
            let hash = self.consume_hex_digits();
            return Some(TypeIdentifier::StringLiteral {
                hash: if hash.is_empty() { None } else { Some(hash) },
            });
        }

        // String type: t_string (with optional location suffix)
        if self.consume("t_string") {
            return self.wrap_location(TypeIdentifier::StringType);
        }

        // Dynamic bytes: t_bytes (but not t_bytes<digit> which is FixedBytes)
        if self.starts_with("t_bytes") {
            let after = &self.input[self.pos + 7..]; // after "t_bytes" (7 chars)
            let is_fixed = after
                .as_bytes()
                .first()
                .map_or(false, |c| c.is_ascii_digit());
            if !is_fixed {
                self.consume("t_bytes");
                return self.wrap_location(TypeIdentifier::Bytes);
            }
        }

        // Rational number: t_rational_<num>_by_<den> or t_rational_minus_<num>_by_<den>
        // Also supports t_rational_-<num>_by_<den>
        if self.consume("t_rational_") {
            let negative = self.consume("minus_") || self.consume("-");
            // Parse numerator digits
            let num_str = self.consume_digits();
            let numerator = if !num_str.is_empty() {
                let n = BigInt::from_str(&num_str).ok();
                n.map(|v| if negative { -v } else { v })
            } else {
                None
            };
            // Parse _by_<denominator>
            let denominator = if self.consume("_by_") {
                let den_str = self.consume_digits();
                BigInt::from_str(&den_str).ok()
            } else {
                None
            };
            return Some(TypeIdentifier::RationalNumber {
                numerator,
                denominator,
                value: None,
            });
        }

        // Fixed-point types: t_fixed<M>x<N>, t_ufixed<M>x<N>
        if self.starts_with("t_ufixed") || self.starts_with("t_fixed") {
            let signed = self.starts_with("t_fixed");
            let prefix = if signed { "t_fixed" } else { "t_ufixed" };
            let save_pos = self.pos;
            self.consume(prefix);
            let rest = self.remaining();
            if let Some(x_pos) = rest.find('x') {
                if let Ok(m) = rest[..x_pos].parse::<u16>() {
                    // Parse n_bits after 'x', stopping at '_' or '$' or end
                    let after_x = &rest[x_pos + 1..];
                    let n_end = after_x
                        .find(|c: char| c == '_' || c == '$')
                        .unwrap_or(after_x.len());
                    if let Ok(n) = after_x[..n_end].parse::<u16>() {
                        self.pos += x_pos + 1 + n_end;
                        return self.wrap_location(TypeIdentifier::FixedPoint { m, n, signed });
                    }
                }
            }
            // Not a valid fixed-point, restore position
            self.pos = save_pos;
        }

        // Integer constant: t_int_const (not in the PEG grammar but appears in typeString)
        if self.consume("t_int_const") {
            // Optional value: t_int_const_<digits> or t_int_const_minus_<digits>
            let value = if self.consume("_") {
                let negative = self.consume("minus_") || self.consume("-");
                let num_str = self.consume_digits();
                if !num_str.is_empty() {
                    let n = BigInt::from_str(&num_str).ok();
                    n.map(|v| if negative { -v } else { v })
                } else {
                    None
                }
            } else {
                None
            };
            return Some(TypeIdentifier::IntConst { value });
        }

        // Integer types: t_uint8 .. t_uint256, t_int8 .. t_int256
        if self.starts_with("t_uint") || self.starts_with("t_int") {
            let signed = self.starts_with("t_int");
            let prefix = if signed { "t_int" } else { "t_uint" };
            self.consume(prefix);
            let bits_str = self.consume_digits();
            if let Ok(bits) = bits_str.parse::<u16>() {
                return self.wrap_location(TypeIdentifier::Int {
                    n_bits: bits,
                    signed,
                });
            }
        }

        // Fixed bytes: t_bytes1 .. t_bytes32
        if self.starts_with("t_bytes") && !self.starts_with("t_bytes_") {
            self.consume("t_bytes");
            let size_str = self.consume_digits();
            if let Ok(size) = size_str.parse::<u8>() {
                if (1..=32).contains(&size) {
                    return self.wrap_location(TypeIdentifier::FixedBytes { size });
                }
            }
        }

        // Array: t_array$_<type>_$<size> (PEG: "t_array" ParenthesizedTypeList ArraySize)
        if self.starts_with("t_array") {
            let save = self.pos;
            self.consume("t_array");
            // Parse the element type as a parenthesized type list (should have 1 element)
            let elements = self.parse_parenthesized_type_list();
            if elements.len() == 1 {
                // Parse array size: "dyn" or a number
                let size = if self.consume("dyn") {
                    None
                } else {
                    let s = self.consume_digits();
                    BigInt::from_str(&s).ok()
                };
                let arr = TypeIdentifier::Array {
                    element_type: Box::new(elements.into_iter().next().unwrap()),
                    size,
                };
                return self.wrap_location(arr);
            }
            self.pos = save;
        }

        // Mapping: t_mapping$_<keyType>_$_<valueType>_$
        // (PEG: "t_mapping" ParenthesizedTypeList)
        if self.starts_with("t_mapping") {
            let save = self.pos;
            self.consume("t_mapping");
            let types = self.parse_parenthesized_type_list();
            if types.len() == 2 {
                let mut iter = types.into_iter();
                return Some(TypeIdentifier::Mapping {
                    key_type: Box::new(iter.next().unwrap()),
                    value_type: Box::new(iter.next().unwrap()),
                });
            }
            self.pos = save;
        }

        // Tuple: t_tuple$_<type>_$_<type>..._$
        // (PEG: "t_tuple" ParenthesizedTypeList)
        if self.starts_with("t_tuple") {
            self.consume("t_tuple");
            let components = self.parse_parenthesized_type_list();
            return Some(TypeIdentifier::Tuple {
                components: components.into_iter().map(Some).collect(),
            });
        }

        // Contract: t_contract$_<Name>_$<id>
        // (PEG: "t_contract" ParenthesizedUserIdentifier Nat)
        if self.starts_with("t_contract") {
            self.consume("t_contract");
            let name = self.consume_parenthesized_user_identifier();
            let id_str = self.consume_digits();
            let id = id_str.parse::<i64>().unwrap_or(-1);
            return Some(TypeIdentifier::Contract { name, id });
        }

        // Struct: t_struct$_<Name>_$<id> (can have location suffix via PointerType)
        // (PEG: "t_struct" ParenthesizedUserIdentifier Nat)
        if self.starts_with("t_struct") {
            self.consume("t_struct");
            let name = self.consume_parenthesized_user_identifier();
            let id_str = self.consume_digits();
            let id = id_str.parse::<i64>().unwrap_or(-1);
            let inner = TypeIdentifier::Struct { name, id };
            return self.wrap_location(inner);
        }

        // Enum: t_enum$_<Name>_$<id>
        // (PEG: "t_enum" ParenthesizedUserIdentifier Nat)
        if self.starts_with("t_enum") {
            self.consume("t_enum");
            let name = self.consume_parenthesized_user_identifier();
            let id_str = self.consume_digits();
            let id = id_str.parse::<i64>().unwrap_or(-1);
            return Some(TypeIdentifier::Enum { name, id });
        }

        // Error: t_error (no fields)
        if self.consume("t_error") {
            return Some(TypeIdentifier::Error);
        }

        // UserDefinedValueType: t_userDefinedValueType$_<Name>_$<id>
        if self.starts_with("t_userDefinedValueType") {
            self.consume("t_userDefinedValueType");
            let name = self.consume_parenthesized_user_identifier();
            let id_str = self.consume_digits();
            let id = id_str.parse::<i64>().unwrap_or(-1);
            return Some(TypeIdentifier::UserDefinedValueType { name, id });
        }

        // Type: t_type$_<type>_$
        // (PEG: "t_type" ParenthesizedTypeList with exactly 1)
        if self.starts_with("t_type") {
            let save = self.pos;
            self.consume("t_type");
            let types = self.parse_parenthesized_type_list();
            if types.len() == 1 {
                return Some(TypeIdentifier::Type {
                    actual: Box::new(types.into_iter().next().unwrap()),
                });
            }
            self.pos = save;
        }

        // Super: t_super$_<Name>_$<id>
        // (PEG: "t_super" ParenthesizedUserIdentifier Nat)
        if self.starts_with("t_super") {
            self.consume("t_super");
            let name = self.consume_parenthesized_user_identifier();
            let id_str = self.consume_digits();
            let id = id_str.parse::<i64>().unwrap_or(-1);
            return Some(TypeIdentifier::Super { name, id });
        }

        // Magic meta_type: t_magic_meta_type_<inner> (PEG: MetaType)
        if self.starts_with("t_magic_meta_type_") {
            self.consume("t_magic_meta_type_");
            let inner = self.parse_type()?;
            return Some(TypeIdentifier::MetaType {
                inner: Box::new(inner),
            });
        }

        // Magic types: t_magic_block, t_magic_message, t_magic_transaction, t_magic_abi
        if self.consume("t_magic_") {
            let name = self.remaining().to_string();
            self.pos = self.input.len();
            return Some(TypeIdentifier::Magic { name });
        }

        // Event: t_event$_<Name>_$<id> (not in PEG grammar, kept for compatibility)
        if self.starts_with("t_event") {
            self.consume("t_event");
            let name = self.consume_parenthesized_user_identifier();
            let id_str = self.consume_digits();
            let id = id_str.parse::<i64>().unwrap_or(-1);
            return Some(TypeIdentifier::Event { name, id });
        }

        // Modifier: t_modifier$_<params>_$
        // (PEG: "t_modifier" ParenthesizedTypeList)
        if self.starts_with("t_modifier") {
            self.consume("t_modifier");
            let parameters = self.parse_parenthesized_type_list();
            return Some(TypeIdentifier::Modifier { parameters });
        }

        // Module: t_module_<id>
        if self.consume("t_module_") {
            let id_str = self.consume_digits();
            let id = id_str.parse::<i64>().unwrap_or(-1);
            return Some(TypeIdentifier::Module { id });
        }

        // Function: t_function_<kind>_<mutability>$_<params>_$returns$_<returns>_$[flags]
        if self.consume("t_function_") {
            // Parse function kind
            let kind = self.consume_function_kind();
            self.consume("_");

            // Parse state mutability
            let mutability = self.consume_state_mutability();

            // Parse parameters: $_<types>_$
            let parameters = self.parse_parenthesized_type_list();

            // Parse returns: returns$_<types>_$
            self.consume("returns");
            let returns = self.parse_parenthesized_type_list();

            // Optional flags (no $_ prefix per PEG grammar)
            let gas_set = self.consume("gas");
            let value_set = self.consume("value");
            let salt_set = self.consume("salt");

            // Optional bound type: ("attached_to"/"bound_to") ParenthesizedTypeList
            let bound_first_arg =
                if self.consume("attached_to") || self.consume("bound_to") {
                    let bound_types = self.parse_parenthesized_type_list();
                    if bound_types.len() == 1 {
                        Some(Box::new(bound_types.into_iter().next().unwrap()))
                    } else {
                        None
                    }
                } else {
                    None
                };

            return Some(TypeIdentifier::Function {
                parameters,
                returns,
                visibility: Some(kind),
                state_mutability: Some(mutability),
                gas_set,
                value_set,
                salt_set,
                bound_first_arg,
            });
        }

        None
    }

    fn consume_function_kind(&mut self) -> String {
        let kinds = [
            "declaration",
            "internal",
            "external",
            "delegatecall",
            "barecallcode",
            "barecall",
            "baredelegatecall",
            "barestaticcall",
            "creation",
            "send",
            "transfer",
            "keccak256",
            "selfdestruct",
            "revert",
            "ecrecover",
            "sha3",
            "sha256",
            "ripemd160",
            "gasleft",
            "event",
            "error",
            "wrap",
            "unwrap",
            "setgas",
            "setvalue",
            "blockhash",
            "addmod",
            "mulmod",
            "arraypush",
            "arraypop",
            "bytesconcat",
            "stringconcat",
            "objectcreation",
            "assert",
            "require",
            "abiencodepacked",
            "abiencodewithselector",
            "abiencodecall",
            "abiencodewithsignature",
            "abiencode",
            "abidecode",
            "blobhash",
            "metatype",
            "log0",
            "log1",
            "log2",
            "log3",
            "log4",
        ];
        for kind in &kinds {
            if self.starts_with(kind) {
                let k = kind.to_string();
                self.pos += kind.len();
                return k;
            }
        }
        // Fallback: consume until underscore
        self.consume_until("_").unwrap_or_default()
    }

    fn consume_state_mutability(&mut self) -> String {
        for m in &["pure", "view", "nonpayable", "payable"] {
            if self.starts_with(m) {
                let s = m.to_string();
                self.pos += m.len();
                return s;
            }
        }
        "nonpayable".to_string()
    }

    /// Parse a parenthesized type list: `$_<type>_$_<type>..._$`
    /// Returns empty vec if no `$_` prefix found.
    fn parse_parenthesized_type_list(&mut self) -> Vec<TypeIdentifier> {
        if !self.consume("$_") {
            return vec![];
        }
        let mut types = Vec::new();
        // Empty list case
        if self.starts_with("_$") {
            self.consume("_$");
            return types;
        }
        // Parse first type
        if let Some(t) = self.parse_type() {
            types.push(t);
        }
        // Parse remaining types separated by _$_
        while self.consume("_$_") {
            if let Some(t) = self.parse_type() {
                types.push(t);
            }
        }
        self.consume("_$");
        types
    }

    /// Try to wrap the result with a storage location suffix, and then with _slice.
    /// PEG grammar: PointerType = RefType "_" loc ("_ptr"?)
    ///              ArraySliceType = PointerType "_slice"
    fn wrap_location(&mut self, inner: TypeIdentifier) -> Option<TypeIdentifier> {
        let result = if self.consume("_storage_ptr") || self.consume("_storage_pointer") {
            TypeIdentifier::Pointer {
                to: Box::new(inner),
                location: DataLocation::Storage,
                is_pointer: true,
            }
        } else if self.consume("_storage") {
            TypeIdentifier::Pointer {
                to: Box::new(inner),
                location: DataLocation::Storage,
                is_pointer: false,
            }
        } else if self.consume("_memory_ptr") || self.consume("_memory_pointer") {
            TypeIdentifier::Pointer {
                to: Box::new(inner),
                location: DataLocation::Memory,
                is_pointer: true,
            }
        } else if self.consume("_memory") {
            TypeIdentifier::Pointer {
                to: Box::new(inner),
                location: DataLocation::Memory,
                is_pointer: false,
            }
        } else if self.consume("_calldata_ptr") || self.consume("_calldata_pointer") {
            TypeIdentifier::Pointer {
                to: Box::new(inner),
                location: DataLocation::CallData,
                is_pointer: true,
            }
        } else if self.consume("_calldata") {
            TypeIdentifier::Pointer {
                to: Box::new(inner),
                location: DataLocation::CallData,
                is_pointer: false,
            }
        } else if self.consume("_transient_ptr") || self.consume("_transient_pointer") {
            TypeIdentifier::Pointer {
                to: Box::new(inner),
                location: DataLocation::Transient,
                is_pointer: true,
            }
        } else if self.consume("_transient") {
            TypeIdentifier::Pointer {
                to: Box::new(inner),
                location: DataLocation::Transient,
                is_pointer: false,
            }
        } else {
            inner
        };

        // Check for _slice suffix (ArraySliceType in PEG grammar)
        if self.consume("_slice") {
            if let pointer @ TypeIdentifier::Pointer { .. } = result {
                return Some(TypeIdentifier::ArraySlice {
                    base_type: Box::new(pointer),
                });
            }
        }

        Some(result)
    }

    /// Consume a parenthesized user identifier: `$_<name>_$`
    /// Handles `$$$` -> `$` escaping per the PEG grammar.
    fn consume_parenthesized_user_identifier(&mut self) -> String {
        if self.consume("$_") {
            // Standard format: $_name_$
            let start = self.pos;
            // Consume until we hit _$ followed by a digit or end (the id separator)
            while self.pos < self.input.len() {
                let remaining = &self.input[self.pos..];
                // Stop at _$ followed by a digit or end-of-input
                if remaining.starts_with("_$") {
                    let after = &remaining[2..];
                    if after.is_empty() || after.as_bytes()[0].is_ascii_digit() {
                        break;
                    }
                }
                self.pos += 1;
            }
            let mut name = self.input[start..self.pos].to_string();
            // Replace $$$ with $ (dollar escaping)
            name = name.replace("$$$", "$");
            // Consume the closing _$
            self.consume("_$");
            name
        } else {
            // Legacy/fallback: consume_identifier_name style
            self.consume("_");
            let start = self.pos;
            while self.pos < self.input.len() {
                let remaining = &self.input[self.pos..];
                if remaining.starts_with("_$")
                    && remaining.len() > 2
                    && remaining.as_bytes()[2].is_ascii_digit()
                {
                    break;
                }
                if remaining.starts_with('_')
                    && remaining.len() > 1
                    && remaining.as_bytes()[1].is_ascii_digit()
                {
                    break;
                }
                self.pos += 1;
            }
            let mut name = self.input[start..self.pos].to_string();
            name = name.replace("$$$", "$");
            if !self.consume("_$") {
                self.consume("_");
            }
            name
        }
    }

    fn consume_digits(&mut self) -> String {
        let start = self.pos;
        while self.pos < self.input.len() && self.input.as_bytes()[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        self.input[start..self.pos].to_string()
    }

    fn consume_hex_digits(&mut self) -> String {
        let start = self.pos;
        while self.pos < self.input.len() && self.input.as_bytes()[self.pos].is_ascii_hexdigit() {
            self.pos += 1;
        }
        self.input[start..self.pos].to_string()
    }

    fn consume_until(&mut self, delimiter: &str) -> Option<String> {
        if let Some(idx) = self.remaining().find(delimiter) {
            let result = self.remaining()[..idx].to_string();
            self.pos += idx + delimiter.len();
            Some(result)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_basic_types() {
        assert_eq!(
            parse_type_identifier("t_uint256"),
            Some(TypeIdentifier::Int {
                n_bits: 256,
                signed: false
            })
        );
        assert_eq!(
            parse_type_identifier("t_int128"),
            Some(TypeIdentifier::Int {
                n_bits: 128,
                signed: true
            })
        );
        assert_eq!(parse_type_identifier("t_bool"), Some(TypeIdentifier::Bool));
        assert_eq!(
            parse_type_identifier("t_address"),
            Some(TypeIdentifier::Address { payable: false })
        );
        assert_eq!(
            parse_type_identifier("t_address_payable"),
            Some(TypeIdentifier::Address { payable: true })
        );
        assert_eq!(
            parse_type_identifier("t_bytes32"),
            Some(TypeIdentifier::FixedBytes { size: 32 })
        );
        assert_eq!(
            parse_type_identifier("t_bytes4"),
            Some(TypeIdentifier::FixedBytes { size: 4 })
        );
    }

    #[test]
    fn test_parse_string_and_bytes_types() {
        assert_eq!(
            parse_type_identifier("t_string"),
            Some(TypeIdentifier::StringType)
        );
        assert_eq!(
            parse_type_identifier("t_bytes"),
            Some(TypeIdentifier::Bytes)
        );
        // String with storage location
        assert_eq!(
            parse_type_identifier("t_string_storage"),
            Some(TypeIdentifier::Pointer {
                to: Box::new(TypeIdentifier::StringType),
                location: DataLocation::Storage,
                is_pointer: false,
            })
        );
        assert_eq!(
            parse_type_identifier("t_string_memory_ptr"),
            Some(TypeIdentifier::Pointer {
                to: Box::new(TypeIdentifier::StringType),
                location: DataLocation::Memory,
                is_pointer: true,
            })
        );
        // Bytes with storage location
        assert_eq!(
            parse_type_identifier("t_bytes_storage"),
            Some(TypeIdentifier::Pointer {
                to: Box::new(TypeIdentifier::Bytes),
                location: DataLocation::Storage,
                is_pointer: false,
            })
        );
    }

    #[test]
    fn test_parse_storage_locations() {
        assert_eq!(
            parse_type_identifier("t_uint256_storage"),
            Some(TypeIdentifier::Pointer {
                to: Box::new(TypeIdentifier::Int {
                    n_bits: 256,
                    signed: false
                }),
                location: DataLocation::Storage,
                is_pointer: false,
            })
        );
    }

    #[test]
    fn test_parse_mapping() {
        let result = parse_type_identifier("t_mapping$_t_address_$_t_uint256_$");
        assert!(result.is_some());
        if let Some(TypeIdentifier::Mapping {
            key_type,
            value_type,
        }) = result
        {
            assert_eq!(*key_type, TypeIdentifier::Address { payable: false });
            assert_eq!(
                *value_type,
                TypeIdentifier::Int {
                    n_bits: 256,
                    signed: false
                }
            );
        }
    }

    #[test]
    fn test_parse_array() {
        // Dynamic array
        let result = parse_type_identifier("t_array$_t_uint256_$dyn");
        assert!(
            matches!(result, Some(TypeIdentifier::Array { ref size, .. }) if size.is_none())
        );

        // Fixed-size array
        let result = parse_type_identifier("t_array$_t_uint256_$5");
        assert!(
            matches!(result, Some(TypeIdentifier::Array { ref size, .. }) if *size == Some(BigInt::from(5)))
        );

        // Array with storage location
        let result = parse_type_identifier("t_array$_t_uint256_$dyn_storage");
        assert!(matches!(result, Some(TypeIdentifier::Pointer { .. })));
    }

    #[test]
    fn test_parse_struct() {
        let result = parse_type_identifier("t_struct$_MyStruct_$42");
        assert_eq!(
            result,
            Some(TypeIdentifier::Struct {
                name: "MyStruct".to_string(),
                id: 42,
            })
        );
        // Struct with storage
        let result = parse_type_identifier("t_struct$_MyStruct_$42_storage");
        assert!(matches!(
            result,
            Some(TypeIdentifier::Pointer {
                location: DataLocation::Storage,
                is_pointer: false,
                ..
            })
        ));
    }

    #[test]
    fn test_parse_contract() {
        let result = parse_type_identifier("t_contract$_MyContract_$10");
        assert_eq!(
            result,
            Some(TypeIdentifier::Contract {
                name: "MyContract".to_string(),
                id: 10,
            })
        );
    }

    #[test]
    fn test_parse_enum() {
        let result = parse_type_identifier("t_enum$_Status_$5");
        assert_eq!(
            result,
            Some(TypeIdentifier::Enum {
                name: "Status".to_string(),
                id: 5,
            })
        );
    }

    #[test]
    fn test_parse_super() {
        let result = parse_type_identifier("t_super$_Base_$7");
        assert_eq!(
            result,
            Some(TypeIdentifier::Super {
                name: "Base".to_string(),
                id: 7,
            })
        );
    }

    #[test]
    fn test_parse_modifier() {
        // Modifier with parameters
        let result = parse_type_identifier("t_modifier$_t_uint256_$");
        assert_eq!(
            result,
            Some(TypeIdentifier::Modifier {
                parameters: vec![TypeIdentifier::Int {
                    n_bits: 256,
                    signed: false
                }],
            })
        );
        // Modifier with no parameters
        let result = parse_type_identifier("t_modifier$__$");
        assert_eq!(
            result,
            Some(TypeIdentifier::Modifier {
                parameters: vec![],
            })
        );
    }

    #[test]
    fn test_parse_user_defined_value_type() {
        let result = parse_type_identifier("t_userDefinedValueType$_MyType_$15");
        assert_eq!(
            result,
            Some(TypeIdentifier::UserDefinedValueType {
                name: "MyType".to_string(),
                id: 15,
            })
        );
    }

    #[test]
    fn test_parse_function() {
        // Simple internal function
        let result =
            parse_type_identifier("t_function_internal_pure$_t_uint256_$returns$_t_bool_$");
        assert!(matches!(result, Some(TypeIdentifier::Function { .. })));
        if let Some(TypeIdentifier::Function {
            parameters,
            returns,
            visibility,
            state_mutability,
            gas_set,
            value_set,
            salt_set,
            bound_first_arg,
        }) = result
        {
            assert_eq!(parameters.len(), 1);
            assert_eq!(returns.len(), 1);
            assert_eq!(visibility.as_deref(), Some("internal"));
            assert_eq!(state_mutability.as_deref(), Some("pure"));
            assert!(!gas_set);
            assert!(!value_set);
            assert!(!salt_set);
            assert!(bound_first_arg.is_none());
        }
    }

    #[test]
    fn test_parse_function_with_flags() {
        let result =
            parse_type_identifier("t_function_external_payable$__$returns$__$gasvalue");
        if let Some(TypeIdentifier::Function {
            gas_set,
            value_set,
            salt_set,
            ..
        }) = result
        {
            assert!(gas_set);
            assert!(value_set);
            assert!(!salt_set);
        } else {
            panic!("Expected function type");
        }
    }

    #[test]
    fn test_parse_function_with_bound() {
        let result = parse_type_identifier(
            "t_function_internal_pure$_t_uint256_$returns$_t_bool_$attached_to$_t_address_$",
        );
        if let Some(TypeIdentifier::Function {
            bound_first_arg, ..
        }) = result
        {
            assert!(bound_first_arg.is_some());
            assert_eq!(
                *bound_first_arg.unwrap(),
                TypeIdentifier::Address { payable: false }
            );
        } else {
            panic!("Expected function type with bound arg");
        }
    }

    #[test]
    fn test_parse_type_type() {
        let result = parse_type_identifier("t_type$_t_uint256_$");
        assert_eq!(
            result,
            Some(TypeIdentifier::Type {
                actual: Box::new(TypeIdentifier::Int {
                    n_bits: 256,
                    signed: false
                }),
            })
        );
    }

    #[test]
    fn test_parse_magic_meta_type() {
        let result = parse_type_identifier("t_magic_meta_type_t_uint256");
        assert_eq!(
            result,
            Some(TypeIdentifier::MetaType {
                inner: Box::new(TypeIdentifier::Int {
                    n_bits: 256,
                    signed: false
                }),
            })
        );
    }

    #[test]
    fn test_parse_magic_types() {
        assert_eq!(
            parse_type_identifier("t_magic_block"),
            Some(TypeIdentifier::Magic {
                name: "block".to_string()
            })
        );
        assert_eq!(
            parse_type_identifier("t_magic_message"),
            Some(TypeIdentifier::Magic {
                name: "message".to_string()
            })
        );
        assert_eq!(
            parse_type_identifier("t_magic_transaction"),
            Some(TypeIdentifier::Magic {
                name: "transaction".to_string()
            })
        );
        assert_eq!(
            parse_type_identifier("t_magic_abi"),
            Some(TypeIdentifier::Magic {
                name: "abi".to_string()
            })
        );
    }

    #[test]
    fn test_parse_string_literal() {
        let result = parse_type_identifier("t_stringliteral_abc123");
        assert_eq!(
            result,
            Some(TypeIdentifier::StringLiteral {
                hash: Some("abc123".to_string()),
            })
        );
    }

    #[test]
    fn test_parse_rational() {
        let result = parse_type_identifier("t_rational_42_by_1");
        assert_eq!(
            result,
            Some(TypeIdentifier::RationalNumber {
                numerator: Some(BigInt::from(42)),
                denominator: Some(BigInt::from(1)),
                value: None,
            })
        );
        // Negative with minus_
        let result = parse_type_identifier("t_rational_minus_5_by_2");
        assert_eq!(
            result,
            Some(TypeIdentifier::RationalNumber {
                numerator: Some(BigInt::from(-5)),
                denominator: Some(BigInt::from(2)),
                value: None,
            })
        );
        // Negative with -
        let result = parse_type_identifier("t_rational_-5_by_2");
        assert_eq!(
            result,
            Some(TypeIdentifier::RationalNumber {
                numerator: Some(BigInt::from(-5)),
                denominator: Some(BigInt::from(2)),
                value: None,
            })
        );
    }

    #[test]
    fn test_parse_int_const() {
        assert_eq!(
            parse_type_identifier("t_int_const"),
            Some(TypeIdentifier::IntConst { value: None })
        );
    }

    #[test]
    fn test_parse_module() {
        assert_eq!(
            parse_type_identifier("t_module_123"),
            Some(TypeIdentifier::Module { id: 123 })
        );
    }

    #[test]
    fn test_parse_error() {
        assert_eq!(parse_type_identifier("t_error"), Some(TypeIdentifier::Error));
    }

    #[test]
    fn test_parse_array_slice() {
        let result = parse_type_identifier("t_bytes_calldata_ptr_slice");
        assert!(matches!(result, Some(TypeIdentifier::ArraySlice { .. })));
        if let Some(TypeIdentifier::ArraySlice { base_type }) = result {
            assert!(matches!(
                *base_type,
                TypeIdentifier::Pointer {
                    location: DataLocation::CallData,
                    is_pointer: true,
                    ..
                }
            ));
        }
    }

    #[test]
    fn test_parse_tuple() {
        let result = parse_type_identifier("t_tuple$_t_address_$_t_uint256_$");
        assert!(matches!(result, Some(TypeIdentifier::Tuple { .. })));
        if let Some(TypeIdentifier::Tuple { components }) = result {
            assert_eq!(components.len(), 2);
        }
    }

    #[test]
    fn test_parse_fixed_point() {
        let result = parse_type_identifier("t_fixed128x18");
        assert_eq!(
            result,
            Some(TypeIdentifier::FixedPoint {
                m: 128,
                n: 18,
                signed: true
            })
        );
        let result = parse_type_identifier("t_ufixed256x80");
        assert_eq!(
            result,
            Some(TypeIdentifier::FixedPoint {
                m: 256,
                n: 80,
                signed: false
            })
        );
    }

    #[test]
    fn test_parse_dollar_escaping() {
        // Name with $ in it should be encoded as $$$
        let result = parse_type_identifier("t_contract$_My$$$Contract_$10");
        assert_eq!(
            result,
            Some(TypeIdentifier::Contract {
                name: "My$Contract".to_string(),
                id: 10,
            })
        );
    }

    #[test]
    fn test_pp_roundtrip() {
        // Verify that parsing then pp() produces the original input
        let cases = vec![
            "t_uint256",
            "t_int8",
            "t_bool",
            "t_address",
            "t_address_payable",
            "t_bytes32",
            "t_bytes",
            "t_string",
            "t_contract$_Foo_$10",
            "t_struct$_Bar_$20",
            "t_enum$_Status_$5",
            "t_module_123",
            "t_error",
        ];
        for input in cases {
            let parsed = parse_type_identifier(input);
            assert!(parsed.is_some(), "Failed to parse: {}", input);
            let pp = parsed.unwrap().pp();
            assert_eq!(pp, input, "pp() mismatch for: {}", input);
        }
    }
}
