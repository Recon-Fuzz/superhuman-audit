use proc_macro2::TokenStream;
use quote::quote;
use solc_ast_rs::ast::node_id::NodeId;

use crate::codegen::CodegenCtx;
use crate::expressions::codegen_expr;

/// Generate abi.encode(args...) call.
pub fn codegen_abi_encode(ctx: &mut CodegenCtx, args: &[NodeId]) -> TokenStream {
    let arg_exprs: Vec<TokenStream> = args.iter().map(|&a| codegen_expr(ctx, a)).collect();
    quote! {
        Value::Bytes(abi::abi_encode(&[#(#arg_exprs),*]))
    }
}

/// Generate abi.encodePacked(args...) call.
pub fn codegen_abi_encode_packed(ctx: &mut CodegenCtx, args: &[NodeId]) -> TokenStream {
    let arg_exprs: Vec<TokenStream> = args.iter().map(|&a| codegen_expr(ctx, a)).collect();
    // encodePacked uses tight packing without padding
    quote! {
        {
            let mut __packed = Vec::new();
            #(
                __packed.extend_from_slice(&(#arg_exprs).to_bytes());
            )*
            Value::Bytes(__packed)
        }
    }
}

/// Generate abi.encodeWithSelector(selector, args...) call.
pub fn codegen_abi_encode_with_selector(ctx: &mut CodegenCtx, args: &[NodeId]) -> TokenStream {
    if args.is_empty() {
        return quote! { Value::Bytes(vec![]) };
    }

    let selector = codegen_expr(ctx, args[0]);
    let rest: Vec<TokenStream> = args[1..].iter().map(|&a| codegen_expr(ctx, a)).collect();
    quote! {
        {
            let __sel_bytes = (#selector).to_fixed_bytes_raw();
            Value::Bytes(abi::abi_encode_with_selector(
                [__sel_bytes[0], __sel_bytes[1], __sel_bytes[2], __sel_bytes[3]],
                &[#(#rest),*],
            ))
        }
    }
}

/// Generate abi.encodeWithSignature(sig, args...) call.
pub fn codegen_abi_encode_with_signature(ctx: &mut CodegenCtx, args: &[NodeId]) -> TokenStream {
    if args.is_empty() {
        return quote! { Value::Bytes(vec![]) };
    }

    let sig = codegen_expr(ctx, args[0]);
    let rest: Vec<TokenStream> = args[1..].iter().map(|&a| codegen_expr(ctx, a)).collect();
    quote! {
        {
            let __sig_str = (#sig).to_string_val();
            let __sel = abi::function_selector(&__sig_str);
            Value::Bytes(abi::abi_encode_with_selector(__sel, &[#(#rest),*]))
        }
    }
}

/// Generate abi.decode(data, (types...)) call.
/// Decodes ABI-encoded data into individual values based on 32-byte word boundaries.
pub fn codegen_abi_decode(ctx: &mut CodegenCtx, args: &[NodeId]) -> TokenStream {
    if args.is_empty() {
        return quote! { Value::Default };
    }

    let data = codegen_expr(ctx, args[0]);
    quote! {
        {
            let __data = (#data).to_bytes();
            let __num_words = __data.len() / 32;
            let mut __values = Vec::with_capacity(__num_words);
            for __i in 0..__num_words {
                let __offset = __i * 32;
                if __offset + 32 <= __data.len() {
                    let __word = &__data[__offset..__offset + 32];
                    __values.push(Value::uint(256, U256::from_be_slice(__word)));
                }
            }
            if __values.len() == 1 {
                __values.into_iter().next().unwrap()
            } else {
                Value::Tuple(__values)
            }
        }
    }
}

/// Generate abi.encodeCall(fn, (args...)) call (Solidity >= 0.8.11).
/// encodeCall takes a function pointer and a tuple of arguments,
/// extracts the selector from the pointer, and ABI-encodes.
pub fn codegen_abi_encode_call(ctx: &mut CodegenCtx, args: &[NodeId]) -> TokenStream {
    if args.len() < 2 {
        return quote! { Value::Bytes(vec![]) };
    }

    let func_ref = codegen_expr(ctx, args[0]);
    let call_args = codegen_expr(ctx, args[1]);
    quote! {
        {
            let __sel_bytes = (#func_ref).to_fixed_bytes_raw();
            let __sel = [__sel_bytes[0], __sel_bytes[1], __sel_bytes[2], __sel_bytes[3]];
            let __args = #call_args;
            let __arg_list = match __args {
                Value::Tuple(ref t) => t.as_slice(),
                ref v => std::slice::from_ref(v),
            };
            Value::Bytes(abi::abi_encode_with_selector(__sel, __arg_list))
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_abi_codegen_compiles() {
        // Real tests require an ASTContext
    }
}
