use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};

use crate::ast::node_id::{NodeId, BUILTIN_ID};
use crate::ast::nodes::*;

use thiserror::Error;

/// Errors from ASTContext operations.
#[derive(Error, Debug)]
pub enum ContextError {
    #[error("Node with ID {0} not found in context")]
    NodeNotFound(NodeId),
    #[error("Node with ID {0} already registered in context")]
    DuplicateNode(NodeId),
    #[error("AST context is not set for node {0}")]
    ContextNotSet(NodeId),
    #[error("Expected node type {expected} for ID {id}, got {actual}")]
    TypeMismatch {
        id: NodeId,
        expected: &'static str,
        actual: &'static str,
    },
}

/// Global counter for unique context IDs.
static CONTEXT_ID_SEQ: AtomicI64 = AtomicI64::new(1);

/// Central registry for all AST nodes in a compilation unit.
///
/// Mirrors the TypeScript `ASTContext` class. Every node in the tree
/// is registered here by its ID, enabling cross-reference resolution.
#[derive(Debug)]
pub struct ASTContext {
    /// Unique context ID.
    pub id: i64,
    /// Map of node ID to node data.
    nodes: HashMap<NodeId, ASTNode>,
}

impl ASTContext {
    /// Create a new empty context.
    pub fn new() -> Self {
        Self {
            id: CONTEXT_ID_SEQ.fetch_add(1, Ordering::Relaxed),
            nodes: HashMap::new(),
        }
    }

    /// Create a context with pre-allocated capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            id: CONTEXT_ID_SEQ.fetch_add(1, Ordering::Relaxed),
            nodes: HashMap::with_capacity(capacity),
        }
    }

    /// Register a node in the context. Sets parent references for children.
    pub fn register(&mut self, node: ASTNode) -> Result<(), ContextError> {
        let id = node.id();
        if self.nodes.contains_key(&id) {
            return Err(ContextError::DuplicateNode(id));
        }
        self.nodes.insert(id, node);
        Ok(())
    }

    /// Register a node, overwriting any existing node with the same ID.
    pub fn register_or_replace(&mut self, node: ASTNode) {
        let id = node.id();
        self.nodes.insert(id, node);
    }

    /// Unregister a node from the context.
    pub fn unregister(&mut self, id: NodeId) -> Option<ASTNode> {
        self.nodes.remove(&id)
    }

    /// Look up a node by ID. Returns None if not found.
    pub fn locate(&self, id: NodeId) -> Option<&ASTNode> {
        self.nodes.get(&id)
    }

    /// Look up a node by ID. Returns error if not found.
    pub fn require(&self, id: NodeId) -> Result<&ASTNode, ContextError> {
        self.nodes.get(&id).ok_or(ContextError::NodeNotFound(id))
    }

    /// Get a mutable reference to a node by ID.
    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut ASTNode> {
        self.nodes.get_mut(&id)
    }

    /// Check if a node ID is registered.
    pub fn contains(&self, id: NodeId) -> bool {
        self.nodes.contains_key(&id)
    }

    /// Get the number of registered nodes.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Check if the context is empty.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Get the highest node ID in the context.
    pub fn last_id(&self) -> NodeId {
        self.nodes.keys().copied().max().unwrap_or(0)
    }

    /// Iterate over all registered nodes.
    pub fn iter(&self) -> impl Iterator<Item = (&NodeId, &ASTNode)> {
        self.nodes.iter()
    }

    /// Iterate over all node IDs.
    pub fn node_ids(&self) -> impl Iterator<Item = &NodeId> {
        self.nodes.keys()
    }

    /// Iterate over all nodes.
    pub fn nodes(&self) -> impl Iterator<Item = &ASTNode> {
        self.nodes.values()
    }

    /// Check if a referenced declaration ID refers to a builtin.
    pub fn is_builtin_reference(&self, id: NodeId) -> bool {
        id == BUILTIN_ID || !self.contains(id)
    }

    // ─── Tree Traversal ──────────────────────────────────────────────────

    /// Walk the tree depth-first starting from the given node, calling the
    /// callback for each node visited (including the starting node).
    pub fn walk<F>(&self, start_id: NodeId, callback: &mut F)
    where
        F: FnMut(&ASTNode),
    {
        if let Some(node) = self.locate(start_id) {
            callback(node);
            for child_id in node.children_ids() {
                self.walk(child_id, callback);
            }
        }
    }

    /// Walk only the direct children of a node.
    pub fn walk_children<F>(&self, parent_id: NodeId, callback: &mut F)
    where
        F: FnMut(&ASTNode),
    {
        if let Some(node) = self.locate(parent_id) {
            for child_id in node.children_ids() {
                self.walk(child_id, callback);
            }
        }
    }

    /// Walk up the parent chain from a node.
    pub fn walk_parents<F>(&self, start_id: NodeId, callback: &mut F)
    where
        F: FnMut(&ASTNode),
    {
        let mut current = self
            .locate(start_id)
            .and_then(|n| n.parent_id());
        while let Some(parent_id) = current {
            if let Some(parent) = self.locate(parent_id) {
                callback(parent);
                current = parent.parent_id();
            } else {
                break;
            }
        }
    }

    /// Walk the tree depth-first, passing both `NodeId` and `&ASTNode` to the callback.
    ///
    /// Mirrors TS `ASTNode.walk(callback)` with the addition of the node ID parameter.
    pub fn walk_with_id<F>(&self, start_id: NodeId, callback: &mut F)
    where
        F: FnMut(NodeId, &ASTNode),
    {
        if let Some(node) = self.locate(start_id) {
            callback(start_id, node);
            for child_id in node.children_ids() {
                self.walk_with_id(child_id, callback);
            }
        }
    }

    /// Walk only the children of a node depth-first, passing both `NodeId` and
    /// `&ASTNode` to the callback.
    ///
    /// Mirrors TS `ASTNode.walkChildren(callback)`.
    pub fn walk_children_with_id<F>(&self, parent_id: NodeId, callback: &mut F)
    where
        F: FnMut(NodeId, &ASTNode),
    {
        if let Some(node) = self.locate(parent_id) {
            for child_id in node.children_ids() {
                self.walk_with_id(child_id, callback);
            }
        }
    }

    /// Get immediate children of a node that match a given node type string.
    ///
    /// Unlike `get_children_ids_by_type` which does a deep walk, this only
    /// checks direct children.
    pub fn get_direct_children_by_type(
        &self,
        parent_id: NodeId,
        node_type: &str,
    ) -> Vec<NodeId> {
        let Some(parent) = self.locate(parent_id) else {
            return vec![];
        };
        parent
            .children_ids()
            .into_iter()
            .filter(|id| {
                self.locate(*id)
                    .map(|n| n.node_type() == node_type)
                    .unwrap_or(false)
            })
            .collect()
    }

    /// Get the previous sibling's node ID.
    pub fn previous_sibling_id(&self, node_id: NodeId) -> Option<NodeId> {
        let parent_id = self.locate(node_id)?.parent_id()?;
        let parent = self.locate(parent_id)?;
        let children = parent.children_ids();
        let idx = children.iter().position(|id| *id == node_id)?;
        if idx > 0 {
            Some(children[idx - 1])
        } else {
            None
        }
    }

    /// Get the next sibling's node ID.
    pub fn next_sibling_id(&self, node_id: NodeId) -> Option<NodeId> {
        let parent_id = self.locate(node_id)?.parent_id()?;
        let parent = self.locate(parent_id)?;
        let children = parent.children_ids();
        let idx = children.iter().position(|id| *id == node_id)?;
        if idx + 1 < children.len() {
            Some(children[idx + 1])
        } else {
            None
        }
    }

    /// Find the closest ancestor matching a type string and return its ID.
    pub fn get_closest_parent_id_by_type(
        &self,
        start_id: NodeId,
        node_type: &str,
    ) -> Option<NodeId> {
        let mut current = self.locate(start_id)?.parent_id();
        while let Some(parent_id) = current {
            if let Some(parent) = self.locate(parent_id) {
                if parent.node_type() == node_type {
                    return Some(parent_id);
                }
                current = parent.parent_id();
            } else {
                break;
            }
        }
        None
    }

    /// Collect all descendant node IDs (depth-first).
    pub fn get_children_ids(&self, start_id: NodeId, inclusive: bool) -> Vec<NodeId> {
        let mut result = Vec::new();
        if inclusive {
            self.walk(start_id, &mut |node| result.push(node.id()));
        } else if let Some(node) = self.locate(start_id) {
            for child_id in node.children_ids() {
                self.walk(child_id, &mut |n| result.push(n.id()));
            }
        }
        result
    }

    /// Get all descendants as node references.
    ///
    /// Mirrors TS `ASTNode.getChildren(inclusive)`.
    pub fn get_children(&self, start_id: NodeId, inclusive: bool) -> Vec<&ASTNode> {
        let ids = self.get_children_ids(start_id, inclusive);
        ids.into_iter().filter_map(|id| self.locate(id)).collect()
    }

    /// Get all ancestor nodes (from immediate parent up to root).
    ///
    /// Mirrors TS `ASTNode.getParents()`.
    pub fn get_parents(&self, start_id: NodeId) -> Vec<&ASTNode> {
        let mut result = Vec::new();
        let mut current = self.locate(start_id).and_then(|n| n.parent_id());
        while let Some(parent_id) = current {
            if let Some(parent) = self.locate(parent_id) {
                result.push(parent);
                current = parent.parent_id();
            } else {
                break;
            }
        }
        result
    }

    /// Get the first child of a node.
    ///
    /// Mirrors TS `ASTNode.firstChild` getter.
    pub fn first_child(&self, node_id: NodeId) -> Option<&ASTNode> {
        let node = self.locate(node_id)?;
        let children = node.children_ids();
        children.first().and_then(|id| self.locate(*id))
    }

    /// Get the last child of a node.
    ///
    /// Mirrors TS `ASTNode.lastChild` getter.
    pub fn last_child(&self, node_id: NodeId) -> Option<&ASTNode> {
        let node = self.locate(node_id)?;
        let children = node.children_ids();
        children.last().and_then(|id| self.locate(*id))
    }

    /// Get all descendant node IDs matching a predicate.
    pub fn get_children_ids_by_selector<F>(
        &self,
        start_id: NodeId,
        inclusive: bool,
        selector: F,
    ) -> Vec<NodeId>
    where
        F: Fn(&ASTNode) -> bool,
    {
        let mut result = Vec::new();
        let mut callback = |node: &ASTNode| {
            if selector(node) {
                result.push(node.id());
            }
        };
        if inclusive {
            self.walk(start_id, &mut callback);
        } else if let Some(node) = self.locate(start_id) {
            for child_id in node.children_ids() {
                self.walk(child_id, &mut callback);
            }
        }
        result
    }

    /// Get all descendant node IDs of a specific type.
    pub fn get_children_ids_by_type(
        &self,
        start_id: NodeId,
        node_type: &str,
        inclusive: bool,
    ) -> Vec<NodeId> {
        self.get_children_ids_by_selector(start_id, inclusive, |n| n.node_type() == node_type)
    }

    /// Get all descendant nodes matching a predicate (returns node references).
    ///
    /// Mirrors TS `getChildrenBySelector()`.
    pub fn get_children_by_selector<F>(
        &self,
        start_id: NodeId,
        inclusive: bool,
        selector: F,
    ) -> Vec<&ASTNode>
    where
        F: Fn(&ASTNode) -> bool,
    {
        let ids = self.get_children_ids_by_selector(start_id, inclusive, &selector);
        ids.into_iter().filter_map(|id| self.locate(id)).collect()
    }

    /// Get all descendant nodes of a specific type (returns node references).
    ///
    /// Mirrors TS `getChildrenByType()`.
    pub fn get_children_by_type(
        &self,
        start_id: NodeId,
        node_type: &str,
        inclusive: bool,
    ) -> Vec<&ASTNode> {
        self.get_children_by_selector(start_id, inclusive, |n| n.node_type() == node_type)
    }

    /// Get all ancestor nodes matching a predicate (returns node references).
    ///
    /// Mirrors TS `getParentsBySelector()`.
    pub fn get_parents_by_selector<F>(
        &self,
        start_id: NodeId,
        selector: F,
    ) -> Vec<&ASTNode>
    where
        F: Fn(&ASTNode) -> bool,
    {
        let mut result = Vec::new();
        let mut current = self.locate(start_id).and_then(|n| n.parent_id());
        while let Some(parent_id) = current {
            if let Some(parent) = self.locate(parent_id) {
                if selector(parent) {
                    result.push(parent);
                }
                current = parent.parent_id();
            } else {
                break;
            }
        }
        result
    }

    /// Get all ancestor nodes of a specific type (returns node references).
    ///
    /// Mirrors TS `getParentsByType()`.
    pub fn get_parents_by_type(
        &self,
        start_id: NodeId,
        node_type: &str,
    ) -> Vec<&ASTNode> {
        self.get_parents_by_selector(start_id, |n| n.node_type() == node_type)
    }

    /// Find the closest ancestor matching a predicate.
    pub fn get_closest_parent_by_selector<F>(
        &self,
        start_id: NodeId,
        selector: F,
    ) -> Option<&ASTNode>
    where
        F: Fn(&ASTNode) -> bool,
    {
        let mut current = self
            .locate(start_id)
            .and_then(|n| n.parent_id());
        while let Some(parent_id) = current {
            if let Some(parent) = self.locate(parent_id) {
                if selector(parent) {
                    return Some(parent);
                }
                current = parent.parent_id();
            } else {
                break;
            }
        }
        None
    }

    /// Find the closest ancestor of a specific type.
    pub fn get_closest_parent_by_type(
        &self,
        start_id: NodeId,
        node_type: &str,
    ) -> Option<&ASTNode> {
        self.get_closest_parent_by_selector(start_id, |n| n.node_type() == node_type)
    }

    /// Get the root node (topmost ancestor) from a given node.
    pub fn root(&self, start_id: NodeId) -> Option<&ASTNode> {
        let mut current_id = start_id;
        loop {
            match self.locate(current_id) {
                Some(node) => match node.parent_id() {
                    Some(parent_id) => current_id = parent_id,
                    None => return Some(node),
                },
                None => return None,
            }
        }
    }

    /// Get siblings of a node (other children of the same parent).
    pub fn siblings(&self, node_id: NodeId) -> Vec<&ASTNode> {
        let parent_id = match self.locate(node_id).and_then(|n| n.parent_id()) {
            Some(pid) => pid,
            None => return vec![],
        };
        match self.locate(parent_id) {
            Some(parent) => parent
                .children_ids()
                .into_iter()
                .filter(|id| *id != node_id)
                .filter_map(|id| self.locate(id))
                .collect(),
            None => vec![],
        }
    }

    /// Get the previous sibling of a node.
    pub fn previous_sibling(&self, node_id: NodeId) -> Option<&ASTNode> {
        let parent_id = self.locate(node_id)?.parent_id()?;
        let parent = self.locate(parent_id)?;
        let children = parent.children_ids();
        let idx = children.iter().position(|id| *id == node_id)?;
        if idx > 0 {
            self.locate(children[idx - 1])
        } else {
            None
        }
    }

    /// Get the next sibling of a node.
    pub fn next_sibling(&self, node_id: NodeId) -> Option<&ASTNode> {
        let parent_id = self.locate(node_id)?.parent_id()?;
        let parent = self.locate(parent_id)?;
        let children = parent.children_ids();
        let idx = children.iter().position(|id| *id == node_id)?;
        if idx + 1 < children.len() {
            self.locate(children[idx + 1])
        } else {
            None
        }
    }

    // ─── Tree Manipulation ─────────────────────────────────────────────────

    /// Append a child node to a container node's ordered children list.
    ///
    /// Mirrors TS `ASTNodeWithChildren.appendChild()`. The child must already
    /// be registered in this context. Sets the child's parent to `parent_id`.
    ///
    /// Only works on nodes that have an ordered children list (SourceUnit, Block,
    /// ContractDefinition, UncheckedBlock, ParameterList, OverrideSpecifier).
    pub fn append_child(
        &mut self,
        parent_id: NodeId,
        child_id: NodeId,
    ) -> Result<(), ContextError> {
        // Set parent on child
        if let Some(child) = self.nodes.get_mut(&child_id) {
            child.base_mut().parent = Some(parent_id);
        } else {
            return Err(ContextError::NodeNotFound(child_id));
        }
        // Append to parent's children list
        require_ordered_children_push(&mut self.nodes, parent_id, child_id)?;
        Ok(())
    }

    /// Remove a child node from a container's ordered children list.
    ///
    /// Mirrors TS `ASTNodeWithChildren.removeChild()`. Clears the child's parent.
    pub fn remove_child(
        &mut self,
        parent_id: NodeId,
        child_id: NodeId,
    ) -> Result<(), ContextError> {
        // Remove from parent's children list
        let parent = self
            .nodes
            .get_mut(&parent_id)
            .ok_or(ContextError::NodeNotFound(parent_id))?;
        let node_type = parent.node_type();
        let children = get_ordered_children_mut(parent).ok_or(ContextError::TypeMismatch {
            id: parent_id,
            expected: "container node",
            actual: node_type,
        })?;
        let idx = children
            .iter()
            .position(|id| *id == child_id)
            .ok_or(ContextError::NodeNotFound(child_id))?;
        children.remove(idx);

        // Clear child's parent
        if let Some(child) = self.nodes.get_mut(&child_id) {
            child.base_mut().parent = None;
        }
        Ok(())
    }

    /// Insert a child node before a reference node in a container's children list.
    ///
    /// Mirrors TS `ASTNodeWithChildren.insertBefore()`.
    pub fn insert_before(
        &mut self,
        parent_id: NodeId,
        new_child_id: NodeId,
        reference_id: NodeId,
    ) -> Result<(), ContextError> {
        if let Some(child) = self.nodes.get_mut(&new_child_id) {
            child.base_mut().parent = Some(parent_id);
        } else {
            return Err(ContextError::NodeNotFound(new_child_id));
        }
        let parent = self
            .nodes
            .get_mut(&parent_id)
            .ok_or(ContextError::NodeNotFound(parent_id))?;
        let node_type = parent.node_type();
        let children = get_ordered_children_mut(parent).ok_or(ContextError::TypeMismatch {
            id: parent_id,
            expected: "container node",
            actual: node_type,
        })?;
        let idx = children
            .iter()
            .position(|id| *id == reference_id)
            .ok_or(ContextError::NodeNotFound(reference_id))?;
        children.insert(idx, new_child_id);
        Ok(())
    }

    /// Insert a child node after a reference node in a container's children list.
    ///
    /// Mirrors TS `ASTNodeWithChildren.insertAfter()`.
    pub fn insert_after(
        &mut self,
        parent_id: NodeId,
        new_child_id: NodeId,
        reference_id: NodeId,
    ) -> Result<(), ContextError> {
        if let Some(child) = self.nodes.get_mut(&new_child_id) {
            child.base_mut().parent = Some(parent_id);
        } else {
            return Err(ContextError::NodeNotFound(new_child_id));
        }
        let parent = self
            .nodes
            .get_mut(&parent_id)
            .ok_or(ContextError::NodeNotFound(parent_id))?;
        let node_type = parent.node_type();
        let children = get_ordered_children_mut(parent).ok_or(ContextError::TypeMismatch {
            id: parent_id,
            expected: "container node",
            actual: node_type,
        })?;
        let idx = children
            .iter()
            .position(|id| *id == reference_id)
            .ok_or(ContextError::NodeNotFound(reference_id))?;
        children.insert(idx + 1, new_child_id);
        Ok(())
    }

    /// Insert a child node at the beginning of a container's children list.
    ///
    /// Mirrors TS `ASTNodeWithChildren.insertAtBeginning()`.
    pub fn insert_at_beginning(
        &mut self,
        parent_id: NodeId,
        child_id: NodeId,
    ) -> Result<(), ContextError> {
        if let Some(child) = self.nodes.get_mut(&child_id) {
            child.base_mut().parent = Some(parent_id);
        } else {
            return Err(ContextError::NodeNotFound(child_id));
        }
        let parent = self
            .nodes
            .get_mut(&parent_id)
            .ok_or(ContextError::NodeNotFound(parent_id))?;
        let node_type = parent.node_type();
        get_ordered_children_mut(parent)
            .ok_or(ContextError::TypeMismatch {
                id: parent_id,
                expected: "container node",
                actual: node_type,
            })?
            .insert(0, child_id);
        Ok(())
    }

    /// Replace a child node with a new node in a container's children list.
    ///
    /// Mirrors TS `ASTNodeWithChildren.replaceChild()`. Clears old child's parent,
    /// sets new child's parent.
    pub fn replace_child(
        &mut self,
        parent_id: NodeId,
        new_child_id: NodeId,
        old_child_id: NodeId,
    ) -> Result<(), ContextError> {
        // Set parent on new child
        if let Some(child) = self.nodes.get_mut(&new_child_id) {
            child.base_mut().parent = Some(parent_id);
        } else {
            return Err(ContextError::NodeNotFound(new_child_id));
        }
        // Replace in parent's children list
        let parent = self
            .nodes
            .get_mut(&parent_id)
            .ok_or(ContextError::NodeNotFound(parent_id))?;
        let node_type = parent.node_type();
        let children = get_ordered_children_mut(parent).ok_or(ContextError::TypeMismatch {
            id: parent_id,
            expected: "container node",
            actual: node_type,
        })?;
        let idx = children
            .iter()
            .position(|id| *id == old_child_id)
            .ok_or(ContextError::NodeNotFound(old_child_id))?;
        children[idx] = new_child_id;

        // Clear old child's parent
        if let Some(old_child) = self.nodes.get_mut(&old_child_id) {
            old_child.base_mut().parent = None;
        }
        Ok(())
    }

    /// Replace an arbitrary node property reference (non-container children).
    ///
    /// Mirrors the TS free function `replaceNode()`. Searches all properties of
    /// the parent for `old_node_id` and replaces it with `new_node_id`. Works on
    /// any node type, not just ordered containers.
    pub fn replace_node(
        &mut self,
        old_node_id: NodeId,
        new_node_id: NodeId,
    ) -> Result<(), ContextError> {
        let parent_id = self
            .locate(old_node_id)
            .ok_or(ContextError::NodeNotFound(old_node_id))?
            .parent_id()
            .ok_or(ContextError::NodeNotFound(old_node_id))?;

        // Set parent on new node
        if let Some(new_node) = self.nodes.get_mut(&new_node_id) {
            new_node.base_mut().parent = Some(parent_id);
        } else {
            return Err(ContextError::NodeNotFound(new_node_id));
        }

        // Try replacement in parent (handles both container and non-container)
        let parent = self
            .nodes
            .get_mut(&parent_id)
            .ok_or(ContextError::NodeNotFound(parent_id))?;
        let replaced = replace_node_id_in_node(parent, old_node_id, new_node_id);
        if !replaced {
            // Also try ordered children
            if let Some(children) = get_ordered_children_mut(parent) {
                if let Some(idx) = children.iter().position(|id| *id == old_node_id) {
                    children[idx] = new_node_id;
                    if let Some(old) = self.nodes.get_mut(&old_node_id) {
                        old.base_mut().parent = None;
                    }
                    return Ok(());
                }
            }
            return Err(ContextError::NodeNotFound(old_node_id));
        }
        if let Some(old) = self.nodes.get_mut(&old_node_id) {
            old.base_mut().parent = None;
        }
        Ok(())
    }

    // ─── Source Extraction ────────────────────────────────────────────────

    /// Parse the source location string ("offset:length:sourceIndex") for a node.
    pub fn parse_source_location(
        &self,
        node_id: NodeId,
    ) -> Option<crate::misc::SourceLocation> {
        let node = self.locate(node_id)?;
        crate::misc::SourceLocation::parse(node.src())
    }

    /// Extract the source fragment for a node from the given source text.
    pub fn extract_source_fragment<'a>(
        &self,
        node_id: NodeId,
        source: &'a [u8],
    ) -> Option<&'a [u8]> {
        let loc = self.parse_source_location(node_id)?;
        let start = loc.offset as usize;
        let end = start + loc.length as usize;
        if end <= source.len() {
            Some(&source[start..end])
        } else {
            None
        }
    }

    // ─── AST Printing ────────────────────────────────────────────────────

    /// Print a node and its descendants as a debug tree string.
    ///
    /// Mirrors TS `ASTNode.print(depth)`. If `depth` is 0, only prints the
    /// current node. If `depth > 0`, recursively prints children up to that depth.
    pub fn print_node(&self, node_id: NodeId, depth: usize) -> String {
        let node = match self.locate(node_id) {
            Some(n) => n,
            None => return format!("/* unknown node {node_id} */"),
        };
        let mut buf = String::new();
        self.print_node_impl(node, 0, depth, &mut buf);
        buf
    }

    fn print_node_impl(
        &self,
        node: &ASTNode,
        level: usize,
        max_depth: usize,
        buf: &mut String,
    ) {
        let indent = "  ".repeat(level);
        buf.push_str(&format!(
            "{}{} #{}\n",
            indent,
            node.node_type(),
            node.id()
        ));

        if level < max_depth {
            for child_id in node.children_ids() {
                if let Some(child) = self.locate(child_id) {
                    self.print_node_impl(child, level + 1, max_depth, buf);
                }
            }
        }
    }

    // ─── Parent Relationship Setup ───────────────────────────────────────

    /// Set parent references for all nodes based on children_ids().
    /// Call this after all nodes have been registered.
    pub fn accept_children(&mut self) {
        // Collect all parent-child relationships first
        let relationships: Vec<(NodeId, NodeId)> = self
            .nodes
            .iter()
            .flat_map(|(parent_id, node)| {
                node.children_ids()
                    .into_iter()
                    .map(move |child_id| (child_id, *parent_id))
            })
            .collect();

        // Apply parent references
        for (child_id, parent_id) in relationships {
            if let Some(child) = self.nodes.get_mut(&child_id) {
                child.base_mut().parent = Some(parent_id);
            }
        }
    }
}

impl Default for ASTContext {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Helper Functions for Tree Manipulation ──────────────────────────────────

/// Push a child ID to a container node's ordered children list.
/// Combines getting the node, checking it's a container, and pushing.
fn require_ordered_children_push(
    nodes: &mut HashMap<NodeId, ASTNode>,
    parent_id: NodeId,
    child_id: NodeId,
) -> Result<(), ContextError> {
    let parent = nodes
        .get_mut(&parent_id)
        .ok_or(ContextError::NodeNotFound(parent_id))?;
    let node_type = parent.node_type();
    get_ordered_children_mut(parent)
        .ok_or(ContextError::TypeMismatch {
            id: parent_id,
            expected: "container node",
            actual: node_type,
        })?
        .push(child_id);
    Ok(())
}

/// Get a mutable reference to the ordered children list of a container node.
/// Returns None for non-container node types.
fn get_ordered_children_mut(node: &mut ASTNode) -> Option<&mut Vec<NodeId>> {
    match node {
        ASTNode::SourceUnit(n) => Some(&mut n.children),
        ASTNode::ContractDefinition(n) => Some(&mut n.children),
        ASTNode::Block(n) => Some(&mut n.statements),
        ASTNode::UncheckedBlock(n) => Some(&mut n.statements),
        ASTNode::ParameterList(n) => Some(&mut n.parameters),
        ASTNode::OverrideSpecifier(n) => Some(&mut n.overrides),
        ASTNode::YulBlock(n) => Some(&mut n.statements),
        _ => None,
    }
}

/// Replace an old node ID with a new one in any property of a node.
/// Returns true if a replacement was made.
fn replace_node_id_in_node(node: &mut ASTNode, old_id: NodeId, new_id: NodeId) -> bool {
    // Helper to replace in an Option<NodeId>
    fn replace_opt(opt: &mut Option<NodeId>, old: NodeId, new: NodeId) -> bool {
        if *opt == Some(old) {
            *opt = Some(new);
            true
        } else {
            false
        }
    }
    // Helper to replace in a Vec<NodeId>
    fn replace_vec(vec: &mut [NodeId], old: NodeId, new: NodeId) -> bool {
        if let Some(pos) = vec.iter().position(|id| *id == old) {
            vec[pos] = new;
            true
        } else {
            false
        }
    }
    // Helper to replace in Vec<Option<NodeId>>
    fn replace_opt_vec(vec: &mut [Option<NodeId>], old: NodeId, new: NodeId) -> bool {
        if let Some(pos) = vec.iter().position(|id| *id == Some(old)) {
            vec[pos] = Some(new);
            true
        } else {
            false
        }
    }

    match node {
        // Expressions
        ASTNode::BinaryOperation(n) => {
            if n.left_expression == old_id {
                n.left_expression = new_id;
                true
            } else if n.right_expression == old_id {
                n.right_expression = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::UnaryOperation(n) => {
            if n.sub_expression == old_id {
                n.sub_expression = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::Assignment(n) => {
            if n.left_hand_side == old_id {
                n.left_hand_side = new_id;
                true
            } else if n.right_hand_side == old_id {
                n.right_hand_side = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::Conditional(n) => {
            if n.condition == old_id {
                n.condition = new_id;
                return true;
            }
            if n.true_expression == old_id {
                n.true_expression = new_id;
                return true;
            }
            if n.false_expression == old_id {
                n.false_expression = new_id;
                return true;
            }
            false
        }
        ASTNode::FunctionCall(n) => {
            if n.expression == old_id {
                n.expression = new_id;
                return true;
            }
            replace_vec(&mut n.arguments, old_id, new_id)
        }
        ASTNode::FunctionCallOptions(n) => {
            if n.expression == old_id {
                n.expression = new_id;
                return true;
            }
            for val in n.options.values_mut() {
                if *val == old_id {
                    *val = new_id;
                    return true;
                }
            }
            false
        }
        ASTNode::MemberAccess(n) => {
            if n.expression == old_id {
                n.expression = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::IndexAccess(n) => {
            if n.base_expression == old_id {
                n.base_expression = new_id;
                return true;
            }
            replace_opt(&mut n.index_expression, old_id, new_id)
        }
        ASTNode::IndexRangeAccess(n) => {
            if n.base_expression == old_id {
                n.base_expression = new_id;
                return true;
            }
            replace_opt(&mut n.start_expression, old_id, new_id)
                || replace_opt(&mut n.end_expression, old_id, new_id)
        }
        ASTNode::NewExpression(n) => {
            if n.type_name == old_id {
                n.type_name = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::TupleExpression(n) => replace_opt_vec(&mut n.components, old_id, new_id),
        ASTNode::ExpressionStatement(n) => {
            if n.expression == old_id {
                n.expression = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::IfStatement(n) => {
            if n.condition == old_id {
                n.condition = new_id;
                return true;
            }
            if n.true_body == old_id {
                n.true_body = new_id;
                return true;
            }
            replace_opt(&mut n.false_body, old_id, new_id)
        }
        ASTNode::WhileStatement(n) => {
            if n.condition == old_id {
                n.condition = new_id;
                return true;
            }
            if n.body == old_id {
                n.body = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::DoWhileStatement(n) => {
            if n.condition == old_id {
                n.condition = new_id;
                return true;
            }
            if n.body == old_id {
                n.body = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::ForStatement(n) => {
            if replace_opt(&mut n.initialization_expression, old_id, new_id) {
                return true;
            }
            if replace_opt(&mut n.condition, old_id, new_id) {
                return true;
            }
            if replace_opt(&mut n.loop_expression, old_id, new_id) {
                return true;
            }
            if n.body == old_id {
                n.body = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::Return(n) => replace_opt(&mut n.expression, old_id, new_id),
        ASTNode::EmitStatement(n) => {
            if n.event_call == old_id {
                n.event_call = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::RevertStatement(n) => {
            if n.error_call == old_id {
                n.error_call = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::TryStatement(n) => {
            if n.external_call == old_id {
                n.external_call = new_id;
                return true;
            }
            replace_vec(&mut n.clauses, old_id, new_id)
        }
        ASTNode::TryCatchClause(n) => {
            if replace_opt(&mut n.parameters, old_id, new_id) {
                return true;
            }
            if n.block == old_id {
                n.block = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::VariableDeclarationStatement(n) => {
            if replace_opt_vec(&mut n.declarations, old_id, new_id) {
                return true;
            }
            replace_opt(&mut n.initial_value, old_id, new_id)
        }
        ASTNode::InlineAssembly(n) => replace_opt(&mut n.yul_body, old_id, new_id),
        // Declarations
        ASTNode::FunctionDefinition(n) => {
            if n.parameters == old_id {
                n.parameters = new_id;
                return true;
            }
            if n.return_parameters == old_id {
                n.return_parameters = new_id;
                return true;
            }
            if replace_opt(&mut n.override_specifier, old_id, new_id) {
                return true;
            }
            if replace_vec(&mut n.modifiers, old_id, new_id) {
                return true;
            }
            replace_opt(&mut n.body, old_id, new_id)
        }
        ASTNode::ModifierDefinition(n) => {
            if n.parameters == old_id {
                n.parameters = new_id;
                return true;
            }
            if replace_opt(&mut n.override_specifier, old_id, new_id) {
                return true;
            }
            replace_opt(&mut n.body, old_id, new_id)
        }
        ASTNode::VariableDeclaration(n) => {
            if replace_opt(&mut n.type_name, old_id, new_id) {
                return true;
            }
            if replace_opt(&mut n.override_specifier, old_id, new_id) {
                return true;
            }
            replace_opt(&mut n.value, old_id, new_id)
        }
        ASTNode::StructDefinition(n) => replace_vec(&mut n.members, old_id, new_id),
        ASTNode::EnumDefinition(n) => replace_vec(&mut n.members, old_id, new_id),
        ASTNode::ErrorDefinition(n) => {
            if n.parameters == old_id {
                n.parameters = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::EventDefinition(n) => {
            if n.parameters == old_id {
                n.parameters = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::UserDefinedValueTypeDefinition(n) => {
            if n.underlying_type == old_id {
                n.underlying_type = new_id;
                true
            } else {
                false
            }
        }
        // Meta
        ASTNode::InheritanceSpecifier(n) => {
            if n.base_type == old_id {
                n.base_type = new_id;
                return true;
            }
            replace_vec(&mut n.arguments, old_id, new_id)
        }
        ASTNode::ModifierInvocation(n) => {
            if n.modifier_name == old_id {
                n.modifier_name = new_id;
                return true;
            }
            replace_vec(&mut n.arguments, old_id, new_id)
        }
        // Type names
        ASTNode::ArrayTypeName(n) => {
            if n.base_type == old_id {
                n.base_type = new_id;
                return true;
            }
            replace_opt(&mut n.length, old_id, new_id)
        }
        ASTNode::FunctionTypeName(n) => {
            if n.parameter_types == old_id {
                n.parameter_types = new_id;
                return true;
            }
            if n.return_parameter_types == old_id {
                n.return_parameter_types = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::Mapping(n) => {
            if n.key_type == old_id {
                n.key_type = new_id;
                return true;
            }
            if n.value_type == old_id {
                n.value_type = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::UserDefinedTypeName(n) => replace_opt(&mut n.path, old_id, new_id),
        // Yul
        ASTNode::YulFunctionCall(n) => {
            if n.function_name == old_id {
                n.function_name = new_id;
                return true;
            }
            replace_vec(&mut n.arguments, old_id, new_id)
        }
        ASTNode::YulVariableDeclaration(n) => {
            if replace_vec(&mut n.variables, old_id, new_id) {
                return true;
            }
            replace_opt(&mut n.value, old_id, new_id)
        }
        ASTNode::YulExpressionStatement(n) => {
            if n.expression == old_id {
                n.expression = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::YulAssignment(n) => {
            if replace_vec(&mut n.variable_names, old_id, new_id) {
                return true;
            }
            if n.value == old_id {
                n.value = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::YulIf(n) => {
            if n.condition == old_id {
                n.condition = new_id;
                return true;
            }
            if n.body == old_id {
                n.body = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::YulSwitch(n) => {
            if n.expression == old_id {
                n.expression = new_id;
                return true;
            }
            replace_vec(&mut n.cases, old_id, new_id)
        }
        ASTNode::YulForLoop(n) => {
            if n.pre == old_id {
                n.pre = new_id;
                return true;
            }
            if n.condition == old_id {
                n.condition = new_id;
                return true;
            }
            if n.post == old_id {
                n.post = new_id;
                return true;
            }
            if n.body == old_id {
                n.body = new_id;
                true
            } else {
                false
            }
        }
        ASTNode::YulFunctionDefinition(n) => {
            if replace_vec(&mut n.parameters, old_id, new_id) {
                return true;
            }
            if replace_vec(&mut n.return_variables, old_id, new_id) {
                return true;
            }
            if n.body == old_id {
                n.body = new_id;
                true
            } else {
                false
            }
        }
        // Leaf nodes or nodes already handled by container
        _ => false,
    }
}

// ─── Ref Factory Methods ─────────────────────────────────────────────────
//
// These create Ref<'a, T> wrappers that enable TS-style `node.vFoo()` calls.

use crate::ast::vgetters::Ref;

/// Macro to generate typed `ref_*` factory methods on ASTContext.
macro_rules! ref_factory {
    ($method:ident, $variant:ident, $ty:ty) => {
        #[doc = concat!("Create a `Ref<", stringify!($ty), ">` for the node with the given ID.")]
        pub fn $method(&self, id: NodeId) -> Option<Ref<'_, $ty>> {
            match self.locate(id)? {
                ASTNode::$variant(inner) => Some(Ref::new(inner, self)),
                _ => None,
            }
        }
    };
}

impl ASTContext {
    /// Create a generic `Ref` for any ASTNode by ID.
    pub fn node_ref(&self, id: NodeId) -> Option<Ref<'_, ASTNode>> {
        let node = self.locate(id)?;
        Some(Ref::new(node, self))
    }

    // Expressions
    ref_factory!(ref_identifier, Identifier, Identifier);
    ref_factory!(ref_member_access, MemberAccess, MemberAccess);
    ref_factory!(ref_identifier_path, IdentifierPath, IdentifierPath);
    ref_factory!(ref_user_defined_type_name, UserDefinedTypeName, UserDefinedTypeName);
    ref_factory!(ref_function_call, FunctionCall, FunctionCall);
    ref_factory!(ref_function_call_options, FunctionCallOptions, FunctionCallOptions);
    ref_factory!(ref_binary_operation, BinaryOperation, BinaryOperation);
    ref_factory!(ref_unary_operation, UnaryOperation, UnaryOperation);
    ref_factory!(ref_assignment, Assignment, Assignment);
    ref_factory!(ref_conditional, Conditional, Conditional);
    ref_factory!(ref_index_access, IndexAccess, IndexAccess);
    ref_factory!(ref_index_range_access, IndexRangeAccess, IndexRangeAccess);
    ref_factory!(ref_new_expression, NewExpression, NewExpression);
    ref_factory!(ref_tuple_expression, TupleExpression, TupleExpression);
    ref_factory!(ref_elementary_type_name_expression, ElementaryTypeNameExpression, ElementaryTypeNameExpression);
    ref_factory!(ref_literal, Literal, Literal);

    // Declarations
    ref_factory!(ref_contract_definition, ContractDefinition, ContractDefinition);
    ref_factory!(ref_function_definition, FunctionDefinition, FunctionDefinition);
    ref_factory!(ref_modifier_definition, ModifierDefinition, ModifierDefinition);
    ref_factory!(ref_variable_declaration, VariableDeclaration, VariableDeclaration);
    ref_factory!(ref_struct_definition, StructDefinition, StructDefinition);
    ref_factory!(ref_enum_definition, EnumDefinition, EnumDefinition);
    ref_factory!(ref_enum_value, EnumValue, EnumValue);
    ref_factory!(ref_error_definition, ErrorDefinition, ErrorDefinition);
    ref_factory!(ref_event_definition, EventDefinition, EventDefinition);
    ref_factory!(ref_user_defined_value_type_definition, UserDefinedValueTypeDefinition, UserDefinedValueTypeDefinition);

    // Meta
    ref_factory!(ref_source_unit, SourceUnit, SourceUnit);
    ref_factory!(ref_import_directive, ImportDirective, ImportDirective);
    ref_factory!(ref_pragma_directive, PragmaDirective, PragmaDirective);
    ref_factory!(ref_inheritance_specifier, InheritanceSpecifier, InheritanceSpecifier);
    ref_factory!(ref_modifier_invocation, ModifierInvocation, ModifierInvocation);
    ref_factory!(ref_override_specifier, OverrideSpecifier, OverrideSpecifier);
    ref_factory!(ref_parameter_list, ParameterList, ParameterList);

    // Statements
    ref_factory!(ref_block, Block, Block);
    ref_factory!(ref_expression_statement, ExpressionStatement, ExpressionStatement);
    ref_factory!(ref_if_statement, IfStatement, IfStatement);
    ref_factory!(ref_while_statement, WhileStatement, WhileStatement);
    ref_factory!(ref_do_while_statement, DoWhileStatement, DoWhileStatement);
    ref_factory!(ref_for_statement, ForStatement, ForStatement);
    ref_factory!(ref_return, Return, Return);
    ref_factory!(ref_emit_statement, EmitStatement, EmitStatement);
    ref_factory!(ref_revert_statement, RevertStatement, RevertStatement);
    ref_factory!(ref_try_statement, TryStatement, TryStatement);
    ref_factory!(ref_try_catch_clause, TryCatchClause, TryCatchClause);
    ref_factory!(ref_variable_declaration_statement, VariableDeclarationStatement, VariableDeclarationStatement);
    ref_factory!(ref_inline_assembly, InlineAssembly, InlineAssembly);
    ref_factory!(ref_unchecked_block, UncheckedBlock, UncheckedBlock);

    // Type Names
    ref_factory!(ref_array_type_name, ArrayTypeName, ArrayTypeName);
    ref_factory!(ref_function_type_name, FunctionTypeName, FunctionTypeName);
    ref_factory!(ref_mapping, Mapping, Mapping);
    ref_factory!(ref_elementary_type_name, ElementaryTypeName, ElementaryTypeName);

    // Yul
    ref_factory!(ref_yul_block, YulBlock, YulBlock);
    ref_factory!(ref_yul_function_call, YulFunctionCall, YulFunctionCall);
    ref_factory!(ref_yul_variable_declaration, YulVariableDeclaration, YulVariableDeclaration);
    ref_factory!(ref_yul_assignment, YulAssignment, YulAssignment);
    ref_factory!(ref_yul_expression_statement, YulExpressionStatement, YulExpressionStatement);
    ref_factory!(ref_yul_if, YulIf, YulIf);
    ref_factory!(ref_yul_switch, YulSwitch, YulSwitch);
    ref_factory!(ref_yul_for_loop, YulForLoop, YulForLoop);
    ref_factory!(ref_yul_function_definition, YulFunctionDefinition, YulFunctionDefinition);
}
