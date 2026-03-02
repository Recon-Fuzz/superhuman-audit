mod builtin_normalizer;
mod type_identifier_normalizer;
pub mod doc_reconstruction;
pub mod signature_postprocessor;

pub use builtin_normalizer::*;
pub use type_identifier_normalizer::*;
pub use doc_reconstruction::StructuredDocumentationReconstructingPostprocessor;
pub use signature_postprocessor::SignaturePostprocessor;

use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::reader::FileMap;

/// Trait for post-processing AST nodes after tree construction.
/// Mirrors the TypeScript `ASTNodePostprocessor` interface.
pub trait ASTPostprocessor {
    /// Process a single node. Called for each node in the tree.
    fn process(&self, node_id: NodeId, ctx: &mut ASTContext, sources: Option<&FileMap>);

    /// Check if this post-processor should handle the given node.
    fn is_supported(&self, node_id: NodeId, ctx: &ASTContext) -> bool;
}

/// Run all standard post-processors on the context.
///
/// Post-processors are applied in this order (matching the TS version):
/// 1. BuiltinReferencedDeclarationNormalizer
/// 2. StructuredDocumentationReconstructingPostprocessor
/// 3. TypeIdentifierNormalizer
/// 4. SignaturePostprocessor
pub fn run_postprocessors(ctx: &mut ASTContext, sources: Option<&FileMap>) {
    let node_ids: Vec<NodeId> = ctx.node_ids().copied().collect();

    let processors: Vec<Box<dyn ASTPostprocessor>> = vec![
        Box::new(BuiltinReferencedDeclarationNormalizer),
        Box::new(StructuredDocumentationReconstructingPostprocessor),
        Box::new(TypeIdentifierNormalizer),
        Box::new(SignaturePostprocessor),
    ];

    for processor in &processors {
        for &node_id in &node_ids {
            if processor.is_supported(node_id, ctx) {
                processor.process(node_id, ctx, sources);
            }
        }
    }
}
