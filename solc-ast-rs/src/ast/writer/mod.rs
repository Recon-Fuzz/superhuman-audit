mod formatter;
mod solidity_writer;
mod yul_writer;

pub use formatter::*;
pub use solidity_writer::*;
pub use yul_writer::*;

use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use std::collections::HashMap;

/// Source range map: maps node IDs to their byte range in the written output.
pub type SrcRangeMap = HashMap<NodeId, (usize, usize)>;

/// Source description: a tree of strings and node references.
/// Used as an intermediate representation for source generation with tracking.
#[derive(Debug, Clone)]
pub enum SrcDesc {
    /// Raw text.
    Text(String),
    /// A node reference wrapping inner content.
    Node(NodeId, Vec<SrcDesc>),
    /// A sequence of SrcDesc without a node wrapper (for composition).
    Seq(Vec<SrcDesc>),
}

impl SrcDesc {
    /// Flatten the SrcDesc tree into a string, optionally tracking source ranges.
    pub fn to_string_with_map(&self, offset: &mut usize, map: &mut SrcRangeMap) -> String {
        match self {
            SrcDesc::Text(s) => {
                *offset += s.len();
                s.clone()
            }
            SrcDesc::Node(id, children) => {
                let start = *offset;
                let mut result = String::new();
                for child in children {
                    result.push_str(&child.to_string_with_map(offset, map));
                }
                let length = *offset - start;
                map.insert(*id, (start, length));
                result
            }
            SrcDesc::Seq(children) => {
                let mut result = String::new();
                for child in children {
                    result.push_str(&child.to_string_with_map(offset, map));
                }
                result
            }
        }
    }

    /// Flatten to a plain string (no source mapping).
    pub fn to_plain_string(&self) -> String {
        match self {
            SrcDesc::Text(s) => s.clone(),
            SrcDesc::Node(_, children) | SrcDesc::Seq(children) => {
                children.iter().map(|c| c.to_plain_string()).collect()
            }
        }
    }
}

/// The main AST writer. Converts typed AST nodes back to Solidity source code.
///
/// This mirrors the TypeScript `ASTWriter` class.
pub struct ASTWriter {
    pub formatter: Box<dyn SourceFormatter>,
    pub target_compiler_version: String,
}

impl ASTWriter {
    pub fn new(formatter: Box<dyn SourceFormatter>, target_compiler_version: String) -> Self {
        Self {
            formatter,
            target_compiler_version,
        }
    }

    /// Write a node and all its descendants to source code.
    pub fn write(&self, node_id: NodeId, ctx: &ASTContext) -> String {
        let desc = self.write_node(node_id, ctx);
        desc.to_plain_string()
    }

    /// Write a node with source range mapping (HashMap-based).
    ///
    /// Returns `(source_text, range_map)` where range_map maps each `NodeId`
    /// to its `(byte_offset, byte_length)` in the output string.
    pub fn write_with_map(&self, node_id: NodeId, ctx: &ASTContext) -> (String, SrcRangeMap) {
        let desc = self.write_node(node_id, ctx);
        let mut offset = 0;
        let mut map = SrcRangeMap::new();
        let source = desc.to_string_with_map(&mut offset, &mut map);
        (source, map)
    }

    /// Write a node with source mapping as a `SourceMapping`.
    ///
    /// Returns `(source_text, source_mapping)` where source_mapping contains
    /// a Vec of `(output_offset, output_length, node_id)` entries for each
    /// AST node encountered during writing.
    pub fn write_with_mapping(&self, node_id: NodeId, ctx: &ASTContext) -> (String, SourceMapping) {
        let (source, range_map) = self.write_with_map(node_id, ctx);
        let entries = range_map
            .into_iter()
            .map(|(id, (offset, length))| (offset, length, id))
            .collect();
        (source, SourceMapping { entries })
    }

    /// Generate a SrcDesc for a node.
    fn write_node(&self, node_id: NodeId, ctx: &ASTContext) -> SrcDesc {
        let node = match ctx.locate(node_id) {
            Some(n) => n,
            None => return SrcDesc::Text(format!("/* unknown node {node_id} */")),
        };

        let inner = write_node_inner(node, node_id, ctx, &*self.formatter, &self.target_compiler_version);
        SrcDesc::Node(node_id, vec![inner])
    }
}

/// Source mapping from written output positions back to AST node IDs.
///
/// Each entry is `(output_offset, output_length, node_id)` indicating that
/// the bytes `output[offset..offset+length]` correspond to the given AST node.
#[derive(Debug, Clone, Default)]
pub struct SourceMapping {
    /// Vec of `(output_offset, output_length, node_id)` entries.
    pub entries: Vec<(usize, usize, NodeId)>,
}

impl SourceMapping {
    /// Create an empty source mapping.
    pub fn new() -> Self {
        Self { entries: Vec::new() }
    }

    /// Look up which node ID covers the given byte offset in the output.
    /// Returns the most specific (smallest range) node containing the offset.
    pub fn node_at(&self, offset: usize) -> Option<NodeId> {
        self.entries
            .iter()
            .filter(|(start, len, _)| offset >= *start && offset < start + len)
            .min_by_key(|(_, len, _)| *len)
            .map(|(_, _, id)| *id)
    }

    /// Get the output range for a given node ID, if it was mapped.
    pub fn range_of(&self, node_id: NodeId) -> Option<(usize, usize)> {
        self.entries
            .iter()
            .find(|(_, _, id)| *id == node_id)
            .map(|(offset, len, _)| (*offset, *len))
    }
}
