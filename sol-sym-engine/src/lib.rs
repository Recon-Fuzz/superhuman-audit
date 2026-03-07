pub mod value;
pub mod types;
pub mod arithmetic;
pub mod comparison;
pub mod bitwise;
pub mod cast;
pub mod context;
pub mod errors;
pub mod keccak;
pub mod memory;
pub mod storage;
pub mod mapping;
pub mod array;
pub mod events;
pub mod calls;
pub mod abi;
pub mod yul_ops;
pub mod precompiles;
pub mod vm_handler;
pub mod storage_oracle;

pub use value::Value;
pub use value::{IntoValue, AbiReturn};
pub use types::SolType;
pub use context::{ExecCtx, ArithMode, ArithGuard, VmState, PrankInfo};
pub use errors::Revert;
pub use vm_handler::{VmHandler, HEVM_ADDRESS, make_addr, addr_from_pk, sign, sign_with_addr, Signer, register_key, lookup_key};

// --- Compact codegen macros ---

/// Function entry guard: non-payable check + arithmetic mode setup.
///
/// Usage:
/// - `fn_guard!(ctx, non_payable, checked)` — rejects ether, sets checked mode
/// - `fn_guard!(ctx, payable, checked)` — allows ether, sets checked mode
/// - `fn_guard!(ctx, non_payable, unchecked)` — rejects ether, sets unchecked mode
#[macro_export]
macro_rules! fn_guard {
    ($ctx:ident, non_payable, checked) => {
        if $ctx.msg_value().to_u256() > alloy_primitives::U256::ZERO {
            return Err($crate::Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { $crate::ArithGuard::enter_checked(&mut $ctx.arith_mode) };
    };
    ($ctx:ident, payable, checked) => {
        let __fn_arith_guard = unsafe { $crate::ArithGuard::enter_checked(&mut $ctx.arith_mode) };
    };
    ($ctx:ident, non_payable, unchecked) => {
        if $ctx.msg_value().to_u256() > alloy_primitives::U256::ZERO {
            return Err($crate::Revert::error("non-payable function received ether"));
        }
        let __fn_arith_guard = unsafe { $crate::ArithGuard::enter_unchecked(&mut $ctx.arith_mode) };
    };
    ($ctx:ident, payable, unchecked) => {
        let __fn_arith_guard = unsafe { $crate::ArithGuard::enter_unchecked(&mut $ctx.arith_mode) };
    };
}

/// Unchecked arithmetic block.
///
/// Usage: `unchecked!(ctx, { ... })`
#[macro_export]
macro_rules! unchecked {
    ($ctx:ident, $body:block) => {
        {
            let __arith_guard = unsafe { $crate::ArithGuard::enter_unchecked(&mut $ctx.arith_mode) };
            $body
        }
    };
}

/// Parse a hex string into U256 (for Yul literals).
///
/// Usage: `yul_hex!("ff")` → `U256::from_str_radix("ff", 16).unwrap()`
#[macro_export]
macro_rules! yul_hex {
    ($hex:expr) => {
        alloy_primitives::U256::from_str_radix($hex, 16).unwrap()
    };
}

/// Declare a Solidity struct module with default(), new(), Returns, AbiReturn, FIELD_NAMES.
///
/// Usage:
/// ```ignore
/// sol_struct!(MyStruct {
///     "balance" => Value::uint(256u16, U256::ZERO) => sol_sym_engine::abi::AbiType::Uint(256),
///     "owner" => Value::Address(Address::ZERO) => sol_sym_engine::abi::AbiType::Address,
/// });
/// ```
#[macro_export]
macro_rules! sol_struct {
    ($mod_name:ident { $( $sol_name:literal : $param_name:ident => $default_val:expr => $abi_type:expr );+ $(;)? }) => {
        pub mod $mod_name {
            use super::*;

            pub fn default() -> Value {
                let mut map = IndexMap::new();
                $( map.insert($sol_name.to_string(), $default_val); )+
                Value::Struct(map)
            }

            pub fn new($( $param_name: impl IntoValue ),+) -> Value {
                let mut map = IndexMap::new();
                $( map.insert($sol_name.to_string(), IntoValue::into_value($param_name)); )+
                Value::Struct(map)
            }

            pub struct Returns(pub Value);

            impl $crate::value::AbiReturn for Returns {
                fn abi_types() -> Vec<$crate::abi::AbiType> {
                    vec![$( $abi_type ),+]
                }

                fn from_abi_values(values: &[Value]) -> Self {
                    let mut map = IndexMap::new();
                    let mut __i = 0usize;
                    $( map.insert($sol_name.to_string(), values[__i].clone()); __i += 1; )+
                    let _ = __i;
                    Returns(Value::Struct(map))
                }
            }

            impl IntoValue for Returns {
                fn into_value(self) -> Value { self.0 }
            }

            pub const FIELD_NAMES: &[&str] = &[$( $sol_name ),+];
        }
    };
}

/// Declare error selector constants.
///
/// Usage:
/// ```ignore
/// sol_errors! {
///     ERROR_INSUFFICIENT_BALANCE = "InsufficientBalance(uint256,uint256)";
///     ERROR_UNAUTHORIZED = "Unauthorized()";
/// }
/// ```
#[macro_export]
macro_rules! sol_errors {
    ($( $const_name:ident = $sig:literal );+ $(;)?) => {
        $(
            pub const $const_name: [u8; 4] = {
                let hash = $crate::keccak::keccak256($sig.as_bytes());
                [hash[0], hash[1], hash[2], hash[3]]
            };
        )+
    };
}

/// Emit a custom-error revert (divergent — includes `return`).
///
/// Usage:
/// ```ignore
/// revert!("ERC20InvalidSender(address)", Value::ADDRESS_ZERO);
/// revert!("Unauthorized()");
/// ```
#[macro_export]
macro_rules! revert {
    ($name:expr, $($arg:expr),+ $(,)?) => {
        return Err($crate::abi::encode_custom_error($name, &[$($arg),+]))
    };
    ($name:expr) => {
        return Err($crate::abi::encode_custom_error($name, &[]))
    };
}

/// Declare interface stub methods that return "not implemented" errors.
///
/// Usage:
/// ```ignore
/// sol_interface_stubs! {
///     fn total_supply(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value>;
///     fn balance_of(&mut self, ctx: &mut ExecCtx, account: Value) -> EngineResult<Value>;
/// }
/// ```
#[macro_export]
macro_rules! sol_interface_stubs {
    ($( fn $name:ident(&mut self, ctx: &mut ExecCtx $(, $pname:ident : Value)*) -> EngineResult<Value> );+ $(;)?) => {
        $(
            pub fn $name(&mut self, _ctx: &mut ExecCtx, $( $pname: Value, )*) -> EngineResult<Value> {
                Err($crate::Revert::error(concat!("interface stub: ", stringify!($name), " not implemented")))
            }
        )+
    };
}
