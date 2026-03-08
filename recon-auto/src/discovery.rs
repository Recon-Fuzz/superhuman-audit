use recon_transpile::runtime::{ActionDescriptor, ParamDescriptor};
use alloy_primitives::keccak256;

/// Descriptor for a discovered contract.
#[derive(Debug)]
pub struct ContractDescriptor {
    pub name: String,
    pub actions: Vec<ActionDescriptor>,
    pub fields: Vec<String>,
}

/// Parse a transpiled Rust source file to extract callable functions.
///
/// Looks for `#[sig("...")]` attributes on impl methods and extracts:
/// - Function signature → selector + param types
/// - `fn_guard!(ctx, payable, ...)` → is_payable
/// - `&self` vs `&mut self` → view vs state-changing
pub fn discover_from_source(source: &str) -> Vec<ContractDescriptor> {
    let file = match syn::parse_file(source) {
        Ok(f) => f,
        Err(_) => return Vec::new(),
    };

    let mut contracts = Vec::new();

    for item in &file.items {
        if let syn::Item::Impl(impl_block) = item {
            let struct_name = match &*impl_block.self_ty {
                syn::Type::Path(p) => {
                    p.path.segments.last().map(|s| s.ident.to_string())
                }
                _ => None,
            };
            let struct_name = match struct_name {
                Some(n) => n,
                None => continue,
            };

            let mut actions = Vec::new();

            for impl_item in &impl_block.items {
                if let syn::ImplItem::Fn(method) = impl_item {
                    if let Some(action) = parse_method_action(method) {
                        actions.push(action);
                    }
                }
            }

            if !actions.is_empty() {
                contracts.push(ContractDescriptor {
                    name: struct_name,
                    actions,
                    fields: Vec::new(),
                });
            }
        }

        // Extract struct fields
        if let syn::Item::Struct(s) = item {
            let name = s.ident.to_string();
            // Check if we already have this contract, add fields
            if let Some(contract) = contracts.iter_mut().find(|c| c.name == name) {
                for field in &s.fields {
                    if let Some(ident) = &field.ident {
                        contract.fields.push(ident.to_string());
                    }
                }
            }
        }
    }

    contracts
}

/// Parse a single impl method for #[sig("...")] attribute.
fn parse_method_action(method: &syn::ImplItemFn) -> Option<ActionDescriptor> {
    let mut sig_string = None;

    for attr in &method.attrs {
        if attr.path().is_ident("sig") {
            // Parse #[sig("transfer(address,uint256)")]
            if let Ok(syn::Expr::Lit(lit)) = attr.parse_args::<syn::Expr>() {
                if let syn::Lit::Str(s) = &lit.lit {
                    sig_string = Some(s.value());
                }
            }
        }
    }

    let sig_str = sig_string?;

    // Compute selector
    let hash = keccak256(sig_str.as_bytes());
    let mut selector = [0u8; 4];
    selector.copy_from_slice(&hash[..4]);

    // Parse params from signature: "funcName(type1,type2,...)"
    let params = parse_sig_params(&sig_str);

    // Detect payability from method body (look for fn_guard!(ctx, payable, ...))
    let is_payable = detect_payable(method);

    Some(ActionDescriptor {
        name: sig_str,
        selector,
        params,
        is_payable,
    })
}

/// Parse parameter types from a Solidity-style signature.
fn parse_sig_params(sig: &str) -> Vec<ParamDescriptor> {
    let open = match sig.find('(') {
        Some(i) => i,
        None => return Vec::new(),
    };
    let close = match sig.rfind(')') {
        Some(i) => i,
        None => return Vec::new(),
    };

    let params_str = &sig[open + 1..close];
    if params_str.is_empty() {
        return Vec::new();
    }

    params_str
        .split(',')
        .enumerate()
        .map(|(i, ty)| ParamDescriptor {
            name: format!("arg{}", i),
            type_string: ty.trim().to_string(),
        })
        .collect()
}

/// Detect if a method has `fn_guard!(ctx, payable, ...)` in its body.
fn detect_payable(method: &syn::ImplItemFn) -> bool {
    let body = method.block.to_token_stream_string();
    body.contains("payable")
}

/// Helper trait for converting TokenStream to string (for body inspection).
trait ToTokenStreamString {
    fn to_token_stream_string(&self) -> String;
}

impl ToTokenStreamString for syn::Block {
    fn to_token_stream_string(&self) -> String {
        use quote::ToTokens;
        let mut tokens = proc_macro2::TokenStream::new();
        self.to_tokens(&mut tokens);
        tokens.to_string()
    }
}
