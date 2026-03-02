//! Signature postprocessor — computes function/event/error signatures and selectors.
//!
//! Populates the `signature`, `selector`, and `topic` fields on
//! FunctionDefinition, EventDefinition, and ErrorDefinition nodes.

use crate::ast::constants::*;
use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::*;
use crate::ast::reader::FileMap;
use crate::types::{function_selector, event_topic};

use super::ASTPostprocessor;

/// Computes and populates function/event/error signatures and selectors.
pub struct SignaturePostprocessor;

impl ASTPostprocessor for SignaturePostprocessor {
    fn process(&self, node_id: NodeId, ctx: &mut ASTContext, _sources: Option<&FileMap>) {
        // First, compute the signature (needs immutable access)
        let sig_info = compute_signature_info(node_id, ctx);

        // Then, apply the computed values (needs mutable access)
        if let Some(info) = sig_info {
            apply_signature(node_id, ctx, info);
        }
    }

    fn is_supported(&self, node_id: NodeId, ctx: &ASTContext) -> bool {
        matches!(
            ctx.locate(node_id),
            Some(
                ASTNode::FunctionDefinition(_)
                    | ASTNode::EventDefinition(_)
                    | ASTNode::ErrorDefinition(_)
            )
        )
    }
}

/// Computed signature information.
enum SignatureInfo {
    Function {
        signature: String,
        selector: [u8; 4],
    },
    Event {
        signature: String,
        topic: [u8; 32],
    },
    Error {
        signature: String,
        selector: [u8; 4],
    },
}

/// Compute signature info for a node.
fn compute_signature_info(node_id: NodeId, ctx: &ASTContext) -> Option<SignatureInfo> {
    let node = ctx.locate(node_id)?;

    match node {
        ASTNode::FunctionDefinition(fd) => {
            // Skip constructors, fallbacks, receives
            if matches!(
                fd.kind,
                FunctionKind::Constructor | FunctionKind::Receive | FunctionKind::Fallback
            ) {
                return None;
            }

            let params = resolve_param_type_strings(fd.parameters, ctx);
            let sig = format!("{}({})", fd.name, params.join(","));
            let selector = function_selector(&sig);

            Some(SignatureInfo::Function { signature: sig, selector })
        }
        ASTNode::EventDefinition(ed) => {
            let params = resolve_param_type_strings(ed.parameters, ctx);
            let sig = format!("{}({})", ed.name, params.join(","));
            let topic = event_topic(&sig);

            Some(SignatureInfo::Event { signature: sig, topic })
        }
        ASTNode::ErrorDefinition(ed) => {
            let params = resolve_param_type_strings(ed.parameters, ctx);
            let sig = format!("{}({})", ed.name, params.join(","));
            let selector = function_selector(&sig);

            Some(SignatureInfo::Error { signature: sig, selector })
        }
        _ => None,
    }
}

/// Apply computed signature to the node.
fn apply_signature(node_id: NodeId, ctx: &mut ASTContext, info: SignatureInfo) {
    match info {
        SignatureInfo::Function { signature, selector } => {
            if let Some(ASTNode::FunctionDefinition(fd)) = ctx.get_mut(node_id) {
                fd.signature = Some(signature);
                fd.selector = Some(selector);
            }
        }
        SignatureInfo::Event { signature, topic } => {
            if let Some(ASTNode::EventDefinition(ed)) = ctx.get_mut(node_id) {
                ed.signature = Some(signature);
                ed.topic = Some(topic);
            }
        }
        SignatureInfo::Error { signature, selector } => {
            if let Some(ASTNode::ErrorDefinition(ed)) = ctx.get_mut(node_id) {
                ed.signature = Some(signature);
                ed.selector = Some(selector);
            }
        }
    }
}

/// Resolve parameter types from a ParameterList into canonical ABI type strings.
fn resolve_param_type_strings(param_list_id: NodeId, ctx: &ASTContext) -> Vec<String> {
    let param_list = match ctx.locate(param_list_id) {
        Some(ASTNode::ParameterList(pl)) => pl,
        _ => return vec![],
    };

    param_list
        .parameters
        .iter()
        .filter_map(|&param_id| {
            if let Some(ASTNode::VariableDeclaration(vd)) = ctx.locate(param_id) {
                Some(type_string_to_abi_canonical(&vd.type_string))
            } else {
                None
            }
        })
        .collect()
}

/// Convert a Solidity type_string to its ABI canonical form.
fn type_string_to_abi_canonical(type_string: &str) -> String {
    let s = type_string.trim();

    // Strip data location qualifiers
    let s = s
        .replace(" memory", "")
        .replace(" storage ref", "")
        .replace(" storage pointer", "")
        .replace(" storage", "")
        .replace(" calldata", "");
    let s = s.trim();

    // Handle array types first: strip suffix, canonicalize base, re-add suffix
    if s.ends_with("[]") {
        let base = &s[..s.len() - 2];
        return format!("{}[]", type_string_to_abi_canonical(base));
    }
    if s.ends_with(']') {
        if let Some(bracket_pos) = s.rfind('[') {
            let base = &s[..bracket_pos];
            let size = &s[bracket_pos..];
            return format!("{}{}", type_string_to_abi_canonical(base), size);
        }
    }

    // Handle "contract X" -> "address"
    if s.starts_with("contract ") {
        return "address".to_string();
    }

    // Handle "enum X" -> "uint8"
    if s.starts_with("enum ") {
        return "uint8".to_string();
    }

    // Handle "struct X" -> needs deeper resolution, but as fallback:
    if s.starts_with("struct ") {
        return "tuple".to_string();
    }

    s.to_string()
}
