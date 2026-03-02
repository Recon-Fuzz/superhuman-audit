//! Node handles for ergonomic AST traversal and manipulation.
//!
//! Mirrors the TS pattern where methods live on `ASTNode` directly:
//!
//! ```rust,ignore
//! // Read-only traversal (like TS: node.getChildrenByType(FunctionDefinition))
//! let node = ctx.node_ref(some_id).unwrap();
//! let funcs = node.get_children_by_kind(NodeKind::FunctionDefinition, false);
//! let parent = node.get_closest_parent_by_kind(NodeKind::ContractDefinition);
//!
//! // Mutable tree manipulation (like TS: block.appendChild(stmt))
//! ctx.handle(block_id).append_child(stmt_id)?;
//! ```

use crate::ast::context::{ASTContext, ContextError};
use crate::ast::node_id::NodeId;
use crate::ast::nodes::{ASTNode, NodeKind};
use crate::misc::SourceLocation;

// ═══════════════════════════════════════════════════════════════════════════════
// NodeRef — read-only node reference (mirrors TS ASTNode traversal methods)
// ═══════════════════════════════════════════════════════════════════════════════

/// A read-only reference to an AST node with its context.
///
/// This provides the TS-like traversal API where methods are on the node:
/// ```rust,ignore
/// let node = ctx.node_ref(id).unwrap();
/// let funcs = node.get_children_by_kind(NodeKind::FunctionDefinition, false);
/// let parent = node.get_closest_parent_by_kind(NodeKind::ContractDefinition);
/// let all = node.get_children(false);
/// ```
pub struct NodeRef<'a> {
    pub id: NodeId,
    ctx: &'a ASTContext,
}

impl<'a> NodeRef<'a> {
    pub fn new(id: NodeId, ctx: &'a ASTContext) -> Self {
        Self { id, ctx }
    }

    /// Get the underlying ASTNode.
    pub fn node(&self) -> Option<&'a ASTNode> {
        self.ctx.locate(self.id)
    }

    /// Get the context.
    pub fn context(&self) -> &'a ASTContext {
        self.ctx
    }

    /// Get the node kind (enum-based, autocomplete-friendly).
    pub fn kind(&self) -> Option<NodeKind> {
        self.node().map(|n| n.kind())
    }

    /// Get the node type string.
    pub fn node_type(&self) -> &'static str {
        self.node().map(|n| n.node_type()).unwrap_or("unknown")
    }

    /// Get the source location.
    pub fn source_info(&self) -> Option<SourceLocation> {
        self.ctx.parse_source_location(self.id)
    }

    /// Get the name of this node if it has one.
    pub fn name(&self) -> Option<&'a str> {
        self.node()?.name()
    }

    // ─── Children ────────────────────────────────────────────────────────

    /// Get direct children IDs.
    pub fn children_ids(&self) -> Vec<NodeId> {
        self.node().map(|n| n.children_ids()).unwrap_or_default()
    }

    /// Get direct children as NodeRefs.
    pub fn children(&self) -> Vec<NodeRef<'a>> {
        self.children_ids()
            .into_iter()
            .map(|id| NodeRef::new(id, self.ctx))
            .collect()
    }

    /// Get the first child.
    pub fn first_child(&self) -> Option<NodeRef<'a>> {
        self.ctx.first_child(self.id).map(|n| NodeRef::new(n.id(), self.ctx))
    }

    /// Get the last child.
    pub fn last_child(&self) -> Option<NodeRef<'a>> {
        self.ctx.last_child(self.id).map(|n| NodeRef::new(n.id(), self.ctx))
    }

    // ─── Parent / Siblings ───────────────────────────────────────────────

    /// Get the parent node.
    pub fn parent(&self) -> Option<NodeRef<'a>> {
        let pid = self.node()?.parent_id()?;
        Some(NodeRef::new(pid, self.ctx))
    }

    /// Get the previous sibling.
    pub fn previous_sibling(&self) -> Option<NodeRef<'a>> {
        self.ctx.previous_sibling(self.id).map(|n| NodeRef::new(n.id(), self.ctx))
    }

    /// Get the next sibling.
    pub fn next_sibling(&self) -> Option<NodeRef<'a>> {
        self.ctx.next_sibling(self.id).map(|n| NodeRef::new(n.id(), self.ctx))
    }

    /// Get the root node.
    pub fn root(&self) -> Option<NodeRef<'a>> {
        self.ctx.root(self.id).map(|n| NodeRef::new(n.id(), self.ctx))
    }

    // ─── Descendant Queries ──────────────────────────────────────────────

    /// Get all descendants (optionally including self).
    ///
    /// Mirrors TS `ASTNode.getChildren(inclusive)`.
    pub fn get_children(&self, inclusive: bool) -> Vec<&'a ASTNode> {
        self.ctx.get_children(self.id, inclusive)
    }

    /// Get all descendants matching a predicate.
    ///
    /// Mirrors TS `ASTNode.getChildrenBySelector(selector, inclusive)`.
    pub fn get_children_by_selector<F>(&self, selector: F, inclusive: bool) -> Vec<&'a ASTNode>
    where
        F: Fn(&ASTNode) -> bool,
    {
        self.ctx.get_children_by_selector(self.id, inclusive, selector)
    }

    /// Get all descendants of a specific kind.
    ///
    /// Mirrors TS `ASTNode.getChildrenByType(Type, inclusive)`.
    /// Uses `NodeKind` enum for autocomplete:
    /// ```rust,ignore
    /// let funcs = node.get_children_by_kind(NodeKind::FunctionDefinition, false);
    /// ```
    pub fn get_children_by_kind(&self, kind: NodeKind, inclusive: bool) -> Vec<&'a ASTNode> {
        self.ctx.get_children_by_selector(self.id, inclusive, |n| n.kind() == kind)
    }

    /// Get all descendants matching a type string.
    ///
    /// Mirrors TS `ASTNode.getChildrenByTypeString(typeString, inclusive)`.
    pub fn get_children_by_type_string(&self, type_string: &str, inclusive: bool) -> Vec<&'a ASTNode> {
        self.ctx.get_children_by_type(self.id, type_string, inclusive)
    }

    // ─── Ancestor Queries ────────────────────────────────────────────────

    /// Get all ancestors (from immediate parent to root).
    ///
    /// Mirrors TS `ASTNode.getParents()`.
    pub fn get_parents(&self) -> Vec<&'a ASTNode> {
        self.ctx.get_parents(self.id)
    }

    /// Get all ancestors matching a predicate.
    ///
    /// Mirrors TS `ASTNode.getParentsBySelector(selector)`.
    pub fn get_parents_by_selector<F>(&self, selector: F) -> Vec<&'a ASTNode>
    where
        F: Fn(&ASTNode) -> bool,
    {
        self.ctx.get_parents_by_selector(self.id, selector)
    }

    /// Find the closest ancestor of a specific kind.
    ///
    /// Mirrors TS `ASTNode.getClosestParentByType(Type)`.
    /// ```rust,ignore
    /// let contract = node.get_closest_parent_by_kind(NodeKind::ContractDefinition);
    /// ```
    pub fn get_closest_parent_by_kind(&self, kind: NodeKind) -> Option<&'a ASTNode> {
        self.ctx.get_closest_parent_by_selector(self.id, |n| n.kind() == kind)
    }

    /// Find the closest ancestor matching a predicate.
    ///
    /// Mirrors TS `ASTNode.getClosestParentBySelector(selector)`.
    pub fn get_closest_parent_by_selector<F>(&self, selector: F) -> Option<&'a ASTNode>
    where
        F: Fn(&ASTNode) -> bool,
    {
        self.ctx.get_closest_parent_by_selector(self.id, selector)
    }

    /// Find the closest ancestor matching a type string.
    ///
    /// Mirrors TS `ASTNode.getClosestParentByTypeString(typeString)`.
    pub fn get_closest_parent_by_type_string(&self, type_string: &str) -> Option<&'a ASTNode> {
        self.ctx.get_closest_parent_by_type(self.id, type_string)
    }

    // ─── Walk ────────────────────────────────────────────────────────────

    /// Walk this node and all descendants depth-first.
    ///
    /// Mirrors TS `ASTNode.walk(callback)`.
    pub fn walk<F>(&self, callback: &mut F)
    where
        F: FnMut(&ASTNode),
    {
        self.ctx.walk(self.id, callback);
    }

    /// Walk only direct children recursively.
    ///
    /// Mirrors TS `ASTNode.walkChildren(callback)`.
    pub fn walk_children<F>(&self, callback: &mut F)
    where
        F: FnMut(&ASTNode),
    {
        self.ctx.walk_children(self.id, callback);
    }

    /// Walk up the parent chain.
    ///
    /// Mirrors TS `ASTNode.walkParents(callback)`.
    pub fn walk_parents<F>(&self, callback: &mut F)
    where
        F: FnMut(&ASTNode),
    {
        self.ctx.walk_parents(self.id, callback);
    }

    // ─── Source ──────────────────────────────────────────────────────────

    /// Extract the source fragment for this node.
    ///
    /// Mirrors TS `ASTNode.extractSourceFragment(source)`.
    pub fn extract_source_fragment<'b>(&self, source: &'b [u8]) -> Option<&'b [u8]> {
        self.node()?.extract_source_fragment(source)
    }

    /// Print this node as a debug tree string.
    ///
    /// Mirrors TS `ASTNode.print(depth)`.
    pub fn print(&self, depth: usize) -> String {
        self.ctx.print_node(self.id, depth)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// NodeHandle — mutable handle (inherits read-only + adds mutation)
// ═══════════════════════════════════════════════════════════════════════════════

/// A mutable handle to a node in the AST context.
///
/// Provides all read-only traversal methods from `NodeRef` plus
/// tree mutation methods (appendChild, removeChild, etc.):
/// ```rust,ignore
/// let mut handle = ctx.handle(block_id);
/// handle.append_child(stmt_id)?;
///
/// // Also has traversal:
/// let children = handle.children_ids();
/// ```
pub struct NodeHandle<'a> {
    pub id: NodeId,
    ctx: &'a mut ASTContext,
}

impl<'a> NodeHandle<'a> {
    pub fn new(id: NodeId, ctx: &'a mut ASTContext) -> Self {
        Self { id, ctx }
    }

    /// Get a reference to the underlying node.
    pub fn node(&self) -> Option<&ASTNode> {
        self.ctx.locate(self.id)
    }

    /// Get a mutable reference to the underlying node.
    pub fn node_mut(&mut self) -> Option<&mut ASTNode> {
        self.ctx.get_mut(self.id)
    }

    /// Get the context (shared reference).
    pub fn context(&self) -> &ASTContext {
        self.ctx
    }

    /// Get the context (mutable reference).
    pub fn context_mut(&mut self) -> &mut ASTContext {
        self.ctx
    }

    /// Get the node kind.
    pub fn kind(&self) -> Option<NodeKind> {
        self.node().map(|n| n.kind())
    }

    /// Get the node type string.
    pub fn node_type(&self) -> &'static str {
        self.node().map(|n| n.node_type()).unwrap_or("unknown")
    }

    /// Get the source location.
    pub fn source_info(&self) -> Option<SourceLocation> {
        self.ctx.parse_source_location(self.id)
    }

    // ─── Read-only traversal (delegates to context) ──────────────────────

    pub fn children_ids(&self) -> Vec<NodeId> {
        self.node().map(|n| n.children_ids()).unwrap_or_default()
    }

    pub fn parent_id(&self) -> Option<NodeId> {
        self.ctx.locate(self.id)?.parent_id()
    }

    pub fn first_child(&self) -> Option<&ASTNode> {
        self.ctx.first_child(self.id)
    }

    pub fn last_child(&self) -> Option<&ASTNode> {
        self.ctx.last_child(self.id)
    }

    pub fn previous_sibling(&self) -> Option<&ASTNode> {
        self.ctx.previous_sibling(self.id)
    }

    pub fn next_sibling(&self) -> Option<&ASTNode> {
        self.ctx.next_sibling(self.id)
    }

    /// Get all descendants (optionally including self).
    pub fn get_children(&self, inclusive: bool) -> Vec<&ASTNode> {
        self.ctx.get_children(self.id, inclusive)
    }

    /// Get all descendants matching a predicate.
    pub fn get_children_by_selector<F>(&self, selector: F, inclusive: bool) -> Vec<&ASTNode>
    where
        F: Fn(&ASTNode) -> bool,
    {
        self.ctx.get_children_by_selector(self.id, inclusive, selector)
    }

    /// Get all descendants of a specific kind.
    ///
    /// Mirrors TS `node.getChildrenByType(FunctionDefinition)`.
    pub fn get_children_by_kind(&self, kind: NodeKind, inclusive: bool) -> Vec<&ASTNode> {
        self.ctx.get_children_by_selector(self.id, inclusive, |n| n.kind() == kind)
    }

    /// Get all descendants matching a type string.
    pub fn get_children_by_type_string(&self, type_string: &str, inclusive: bool) -> Vec<&ASTNode> {
        self.ctx.get_children_by_type(self.id, type_string, inclusive)
    }

    /// Get all ancestors.
    pub fn get_parents(&self) -> Vec<&ASTNode> {
        self.ctx.get_parents(self.id)
    }

    /// Find the closest ancestor of a specific kind.
    pub fn get_closest_parent_by_kind(&self, kind: NodeKind) -> Option<&ASTNode> {
        self.ctx.get_closest_parent_by_selector(self.id, |n| n.kind() == kind)
    }

    /// Find the closest ancestor matching a predicate.
    pub fn get_closest_parent_by_selector<F>(&self, selector: F) -> Option<&ASTNode>
    where
        F: Fn(&ASTNode) -> bool,
    {
        self.ctx.get_closest_parent_by_selector(self.id, selector)
    }

    // ─── Tree Mutation ───────────────────────────────────────────────────

    /// Append a child. Mirrors TS `ASTNodeWithChildren.appendChild()`.
    pub fn append_child(&mut self, child_id: NodeId) -> Result<(), ContextError> {
        self.ctx.append_child(self.id, child_id)
    }

    /// Remove a child. Mirrors TS `ASTNodeWithChildren.removeChild()`.
    pub fn remove_child(&mut self, child_id: NodeId) -> Result<(), ContextError> {
        self.ctx.remove_child(self.id, child_id)
    }

    /// Insert before a reference node.
    pub fn insert_before(
        &mut self,
        new_child_id: NodeId,
        reference_id: NodeId,
    ) -> Result<(), ContextError> {
        self.ctx.insert_before(self.id, new_child_id, reference_id)
    }

    /// Insert after a reference node.
    pub fn insert_after(
        &mut self,
        new_child_id: NodeId,
        reference_id: NodeId,
    ) -> Result<(), ContextError> {
        self.ctx.insert_after(self.id, new_child_id, reference_id)
    }

    /// Insert at the beginning.
    pub fn insert_at_beginning(&mut self, child_id: NodeId) -> Result<(), ContextError> {
        self.ctx.insert_at_beginning(self.id, child_id)
    }

    /// Replace one child with another.
    pub fn replace_child(
        &mut self,
        new_child_id: NodeId,
        old_child_id: NodeId,
    ) -> Result<(), ContextError> {
        self.ctx.replace_child(self.id, new_child_id, old_child_id)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Factory methods on ASTContext
// ═══════════════════════════════════════════════════════════════════════════════

impl ASTContext {
    /// Create a read-only node reference for traversal.
    ///
    /// ```rust,ignore
    /// let node = ctx.node_ref(id).unwrap();
    /// let funcs = node.get_children_by_kind(NodeKind::FunctionDefinition, false);
    /// ```
    pub fn node_ref_handle(&self, id: NodeId) -> Option<NodeRef<'_>> {
        if self.contains(id) {
            Some(NodeRef::new(id, self))
        } else {
            None
        }
    }

    /// Create a mutable handle for tree manipulation.
    ///
    /// ```rust,ignore
    /// ctx.handle(block_id).append_child(stmt_id)?;
    /// ```
    pub fn handle(&mut self, id: NodeId) -> NodeHandle<'_> {
        NodeHandle::new(id, self)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Tests
// ═══════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::node_factory::ASTNodeFactory;

    #[test]
    fn test_handle_append_child() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);
        let block_id = factory.make_block(vec![]);
        let break_id = factory.make_break();
        let continue_id = factory.make_continue();

        let mut handle = ctx.handle(block_id);
        handle.append_child(break_id).unwrap();
        handle.append_child(continue_id).unwrap();

        assert_eq!(handle.children_ids(), vec![break_id, continue_id]);
    }

    #[test]
    fn test_handle_insert_before() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);
        let block_id = factory.make_block(vec![]);
        let a = factory.make_break();
        let b = factory.make_continue();
        let c = factory.make_placeholder_statement();

        ctx.handle(block_id).append_child(a).unwrap();
        ctx.handle(block_id).append_child(c).unwrap();
        ctx.handle(block_id).insert_before(b, c).unwrap();

        let children = ctx.handle(block_id).children_ids();
        assert_eq!(children, vec![a, b, c]);
    }

    #[test]
    fn test_handle_remove_child() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);
        let block_id = factory.make_block(vec![]);
        let a = factory.make_break();
        let b = factory.make_continue();

        ctx.handle(block_id).append_child(a).unwrap();
        ctx.handle(block_id).append_child(b).unwrap();
        ctx.handle(block_id).remove_child(a).unwrap();

        assert_eq!(ctx.handle(block_id).children_ids(), vec![b]);
        assert_eq!(ctx.locate(a).unwrap().parent_id(), None);
    }

    #[test]
    fn test_handle_replace_child() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);
        let block_id = factory.make_block(vec![]);
        let a = factory.make_break();
        let b = factory.make_continue();

        ctx.handle(block_id).append_child(a).unwrap();
        ctx.handle(block_id).replace_child(b, a).unwrap();

        assert_eq!(ctx.handle(block_id).children_ids(), vec![b]);
        assert_eq!(ctx.locate(b).unwrap().parent_id(), Some(block_id));
        assert_eq!(ctx.locate(a).unwrap().parent_id(), None);
    }

    #[test]
    fn test_handle_insert_at_beginning() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);
        let block_id = factory.make_block(vec![]);
        let a = factory.make_break();
        let b = factory.make_continue();

        ctx.handle(block_id).append_child(b).unwrap();
        ctx.handle(block_id).insert_at_beginning(a).unwrap();

        assert_eq!(ctx.handle(block_id).children_ids(), vec![a, b]);
    }

    #[test]
    fn test_handle_first_last_child() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);
        let block_id = factory.make_block(vec![]);
        let a = factory.make_break();
        let b = factory.make_continue();

        ctx.handle(block_id).append_child(a).unwrap();
        ctx.handle(block_id).append_child(b).unwrap();

        let handle = ctx.handle(block_id);
        assert_eq!(handle.first_child().unwrap().id(), a);
        assert_eq!(handle.last_child().unwrap().id(), b);
    }

    #[test]
    fn test_node_ref_get_children_by_kind() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);

        // Create a source unit with mixed children
        let break_id = factory.make_break();
        let continue_id = factory.make_continue();
        let placeholder_id = factory.make_placeholder_statement();
        let block_id = factory.make_block(vec![break_id, continue_id, placeholder_id]);

        // Set parent relationships
        ctx.accept_children();

        let node = ctx.node_ref_handle(block_id).unwrap();

        // Get only Break nodes
        let breaks = node.get_children_by_kind(NodeKind::Break, false);
        assert_eq!(breaks.len(), 1);
        assert_eq!(breaks[0].id(), break_id);

        // Get only Continue nodes
        let continues = node.get_children_by_kind(NodeKind::Continue, false);
        assert_eq!(continues.len(), 1);
        assert_eq!(continues[0].id(), continue_id);

        // inclusive = true should include the block itself
        let blocks = node.get_children_by_kind(NodeKind::Block, true);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].id(), block_id);

        // inclusive = false should not find the block in its own descendants
        let blocks = node.get_children_by_kind(NodeKind::Block, false);
        assert_eq!(blocks.len(), 0);
    }

    #[test]
    fn test_node_ref_get_closest_parent_by_kind() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);

        let break_id = factory.make_break();
        let block_id = factory.make_block(vec![break_id]);

        ctx.accept_children();

        let node = ctx.node_ref_handle(break_id).unwrap();
        let parent = node.get_closest_parent_by_kind(NodeKind::Block);
        assert!(parent.is_some());
        assert_eq!(parent.unwrap().id(), block_id);

        // No SourceUnit parent
        let su = node.get_closest_parent_by_kind(NodeKind::SourceUnit);
        assert!(su.is_none());
    }

    #[test]
    fn test_node_ref_get_parents() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);

        let break_id = factory.make_break();
        let block_id = factory.make_block(vec![break_id]);

        ctx.accept_children();

        let node = ctx.node_ref_handle(break_id).unwrap();
        let parents = node.get_parents();
        assert_eq!(parents.len(), 1);
        assert_eq!(parents[0].id(), block_id);
    }

    #[test]
    fn test_handle_get_children_by_kind() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);

        let break_id = factory.make_break();
        let continue_id = factory.make_continue();
        let block_id = factory.make_block(vec![break_id, continue_id]);
        ctx.accept_children();

        // NodeHandle also has traversal methods
        let handle = ctx.handle(block_id);
        let breaks = handle.get_children_by_kind(NodeKind::Break, false);
        assert_eq!(breaks.len(), 1);
        assert_eq!(breaks[0].id(), break_id);
    }

    #[test]
    fn test_node_kind_enum() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);

        let break_id = factory.make_break();
        let node = ctx.locate(break_id).unwrap();

        assert_eq!(node.kind(), NodeKind::Break);
        assert!(node.is_kind(NodeKind::Break));
        assert!(!node.is_kind(NodeKind::Continue));
    }

    #[test]
    fn test_node_ref_walk() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);

        let a = factory.make_break();
        let b = factory.make_continue();
        let block_id = factory.make_block(vec![a, b]);
        ctx.accept_children();

        let node = ctx.node_ref_handle(block_id).unwrap();
        let mut visited = Vec::new();
        node.walk(&mut |n| visited.push(n.id()));
        assert_eq!(visited, vec![block_id, a, b]);
    }

    #[test]
    fn test_node_ref_children_returns_refs() {
        let mut ctx = ASTContext::new();
        let mut factory = ASTNodeFactory::new(&mut ctx);

        let a = factory.make_break();
        let b = factory.make_continue();
        let block_id = factory.make_block(vec![a, b]);
        ctx.accept_children();

        let node = ctx.node_ref_handle(block_id).unwrap();
        let children = node.children();
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].kind(), Some(NodeKind::Break));
        assert_eq!(children[1].kind(), Some(NodeKind::Continue));

        // Can chain further
        let parent = children[0].parent();
        assert!(parent.is_some());
        assert_eq!(parent.unwrap().id, block_id);
    }
}
