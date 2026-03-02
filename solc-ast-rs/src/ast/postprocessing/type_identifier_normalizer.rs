use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::ASTNode;
use crate::ast::reader::FileMap;

use super::ASTPostprocessor;

/// Normalizes missing type identifiers on certain nodes.
///
/// Some TypeName nodes in Solidity 0.6.x may have missing typeIdentifier fields.
/// This normalizer fills them in from the parent expression's typeDescriptions.
///
/// Mirrors the TypeScript `TypeIdentifierNormalizer`.
pub struct TypeIdentifierNormalizer;

impl ASTPostprocessor for TypeIdentifierNormalizer {
    fn process(&self, node_id: NodeId, ctx: &mut ASTContext, _sources: Option<&FileMap>) {
        // Handle Identifier under ImportDirective: copy typeIdentifier from referenced declaration
        if let Some(ASTNode::Identifier(ident)) = ctx.locate(node_id) {
            if ident.expr.type_identifier.is_none() || ident.expr.type_identifier.as_deref() == Some("") {
                let parent_is_import = ident.base.parent
                    .and_then(|pid| ctx.locate(pid))
                    .map(|p| matches!(p, ASTNode::ImportDirective(_)))
                    .unwrap_or(false);

                if parent_is_import {
                    let ref_id = ident.referenced_declaration;
                    let ref_type_id = match ctx.locate(ref_id) {
                        Some(ASTNode::VariableDeclaration(vd)) => vd.type_identifier.clone(),
                        _ => None,
                    };

                    if let Some(type_id) = ref_type_id {
                        if let Some(ASTNode::Identifier(ident_mut)) = ctx.get_mut(node_id) {
                            ident_mut.expr.type_identifier = Some(type_id);
                        }
                    }
                }
            }
            return;
        }

        // Check if this is a TypeName with missing type_identifier
        let needs_fix = match ctx.locate(node_id) {
            Some(ASTNode::ElementaryTypeName(n)) => n.type_base.type_identifier.is_none(),
            Some(ASTNode::ArrayTypeName(n)) => n.type_base.type_identifier.is_none(),
            Some(ASTNode::FunctionTypeName(n)) => n.type_base.type_identifier.is_none(),
            Some(ASTNode::Mapping(n)) => n.type_base.type_identifier.is_none(),
            Some(ASTNode::UserDefinedTypeName(n)) => n.type_base.type_identifier.is_none(),
            _ => false,
        };

        if !needs_fix {
            return;
        }

        // Try to get type_identifier from parent expression
        let parent_id = match ctx.locate(node_id).and_then(|n| n.parent_id()) {
            Some(pid) => pid,
            None => return,
        };

        let parent_type_id = match ctx.locate(parent_id) {
            Some(ASTNode::VariableDeclaration(n)) => n.type_identifier.clone(),
            // When parent is ElementaryTypeNameExpression, extract inner type from
            // its typeIdentifier string (format: "t_type$_XXX_$").
            Some(ASTNode::ElementaryTypeNameExpression(etne)) => {
                etne.expr.type_identifier.as_ref().and_then(|tid| {
                    // Extract the inner type identifier from "t_type$_XXX_$" format
                    if let Some(start) = tid.find("t_type$_") {
                        let inner_start = start + "t_type$_".len();
                        if let Some(end) = tid[inner_start..].find("_$") {
                            let inner = &tid[inner_start..inner_start + end];
                            if !inner.is_empty() {
                                return Some(format!("t_{inner}"));
                            }
                        }
                    }
                    None
                })
            }
            _ => None,
        };

        if let Some(type_id) = parent_type_id {
            match ctx.get_mut(node_id) {
                Some(ASTNode::ElementaryTypeName(n)) => {
                    n.type_base.type_identifier = Some(type_id);
                }
                Some(ASTNode::ArrayTypeName(n)) => {
                    n.type_base.type_identifier = Some(type_id);
                }
                Some(ASTNode::FunctionTypeName(n)) => {
                    n.type_base.type_identifier = Some(type_id);
                }
                Some(ASTNode::Mapping(n)) => {
                    n.type_base.type_identifier = Some(type_id);
                }
                Some(ASTNode::UserDefinedTypeName(n)) => {
                    n.type_base.type_identifier = Some(type_id);
                }
                _ => {}
            }
        }
    }

    fn is_supported(&self, node_id: NodeId, ctx: &ASTContext) -> bool {
        // Also support Identifier nodes (for ImportDirective children)
        if let Some(ASTNode::Identifier(ident)) = ctx.locate(node_id) {
            if ident.expr.type_identifier.is_none() || ident.expr.type_identifier.as_deref() == Some("") {
                return ident.base.parent
                    .and_then(|pid| ctx.locate(pid))
                    .map(|p| matches!(p, ASTNode::ImportDirective(_)))
                    .unwrap_or(false);
            }
            return false;
        }

        matches!(
            ctx.locate(node_id),
            Some(ASTNode::ElementaryTypeName(_))
                | Some(ASTNode::ArrayTypeName(_))
                | Some(ASTNode::FunctionTypeName(_))
                | Some(ASTNode::Mapping(_))
                | Some(ASTNode::UserDefinedTypeName(_))
        )
    }
}
