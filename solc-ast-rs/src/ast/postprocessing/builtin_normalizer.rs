use crate::ast::context::ASTContext;
use crate::ast::node_id::{NodeId, BUILTIN_ID};
use crate::ast::nodes::ASTNode;
use crate::ast::reader::FileMap;

use super::ASTPostprocessor;

/// Normalizes builtin referenced declarations.
///
/// When a node references a declaration that doesn't exist in the context,
/// it's a builtin reference (e.g., msg.sender, block.number).
/// This normalizer sets such references to BUILTIN_ID (-1).
///
/// Mirrors the TypeScript `BuiltinReferencedDeclarationNormalizer`.
pub struct BuiltinReferencedDeclarationNormalizer;

impl ASTPostprocessor for BuiltinReferencedDeclarationNormalizer {
    fn process(&self, node_id: NodeId, ctx: &mut ASTContext, _sources: Option<&FileMap>) {
        let ref_decl = match ctx.locate(node_id) {
            Some(ASTNode::Identifier(n)) => Some(n.referenced_declaration),
            Some(ASTNode::MemberAccess(n)) => Some(n.referenced_declaration),
            Some(ASTNode::IdentifierPath(n)) => Some(n.referenced_declaration),
            Some(ASTNode::UserDefinedTypeName(n)) => Some(n.referenced_declaration),
            _ => None,
        };

        if let Some(decl_id) = ref_decl {
            // If the referenced declaration doesn't exist in context, it's a builtin
            if decl_id != BUILTIN_ID && !ctx.contains(decl_id) {
                // Set to builtin
                match ctx.get_mut(node_id) {
                    Some(ASTNode::Identifier(n)) => n.referenced_declaration = BUILTIN_ID,
                    Some(ASTNode::MemberAccess(n)) => n.referenced_declaration = BUILTIN_ID,
                    Some(ASTNode::IdentifierPath(n)) => n.referenced_declaration = BUILTIN_ID,
                    Some(ASTNode::UserDefinedTypeName(n)) => {
                        n.referenced_declaration = BUILTIN_ID
                    }
                    _ => {}
                }
            }
        }
    }

    fn is_supported(&self, node_id: NodeId, ctx: &ASTContext) -> bool {
        matches!(
            ctx.locate(node_id),
            Some(ASTNode::Identifier(_))
                | Some(ASTNode::MemberAccess(_))
                | Some(ASTNode::IdentifierPath(_))
                | Some(ASTNode::UserDefinedTypeName(_))
        )
    }
}
