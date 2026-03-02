//! Structured documentation reconstruction postprocessor.
//!
//! Ports the TS `StructuredDocumentationReconstructingPostprocessor`.
//! Finds NatSpec comments (`///` and `/** */`) in source text gaps
//! and creates synthetic StructuredDocumentation nodes.

use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::*;
use crate::ast::reader::FileMap;
use crate::misc::SourceLocation;

use super::ASTPostprocessor;

/// Reconstructs StructuredDocumentation from source text gaps.
///
/// For older compiler versions that don't emit StructuredDocumentation nodes,
/// this postprocessor scans the source text between nodes to find NatSpec
/// comments and creates synthetic documentation nodes.
pub struct StructuredDocumentationReconstructingPostprocessor;

impl ASTPostprocessor for StructuredDocumentationReconstructingPostprocessor {
    fn process(&self, node_id: NodeId, ctx: &mut ASTContext, sources: Option<&FileMap>) {
        let sources = match sources {
            Some(s) => s,
            None => return,
        };

        // Get the node's source location
        let (src_text, offset, source_index) = match get_source_info(node_id, ctx, sources) {
            Some(info) => info,
            None => return,
        };

        // Preceding documentation
        if !has_documentation(node_id, ctx) && offset > 0 {
            let before = &src_text[..offset];
            if let Some((doc_text, doc_offset, doc_len)) = extract_natspec_with_location(before) {
                let doc_src = format!("{}:{}:{}", doc_offset, doc_len, source_index);
                set_documentation_node(node_id, ctx, doc_text, doc_src);
            }
        }

        // Dangling documentation — for container nodes (contracts, structs, enums, blocks)
        // Look for NatSpec at the end of the body, after all children
        if is_container_node(node_id, ctx) {
            if let Some(loc) = SourceLocation::parse(ctx.locate(node_id).map(|n| n.src()).unwrap_or("")) {
                let end = loc.offset + loc.length;
                if end > 0 && end <= src_text.len() {
                    // Find the end of the last child
                    let last_child_end = get_last_child_end(node_id, ctx);
                    if let Some(child_end) = last_child_end {
                        if child_end < end {
                            let gap = &src_text[child_end..end.saturating_sub(1)]; // exclude closing brace
                            if let Some((doc_text, rel_offset, doc_len)) = extract_natspec_forward_with_location(gap) {
                                let doc_offset = child_end + rel_offset;
                                let doc_src = format!("{}:{}:{}", doc_offset, doc_len, source_index);
                                set_dangling_documentation(node_id, ctx, doc_text, doc_src);
                            }
                        }
                    }
                }
            }
        }
    }

    fn is_supported(&self, node_id: NodeId, ctx: &ASTContext) -> bool {
        // For VariableDeclaration, only support state/file-level/struct-member vars
        if matches!(ctx.locate(node_id), Some(ASTNode::VariableDeclaration(_))) {
            let parent_ok = ctx.locate(node_id)
                .and_then(|n| n.parent_id())
                .and_then(|pid| ctx.locate(pid))
                .map(|parent| matches!(parent,
                    ASTNode::ContractDefinition(_)
                    | ASTNode::SourceUnit(_)
                    | ASTNode::StructDefinition(_)
                ))
                .unwrap_or(false);
            return parent_ok;
        }

        matches!(
            ctx.locate(node_id),
            Some(
                // Declarations
                ASTNode::FunctionDefinition(_)
                    | ASTNode::ContractDefinition(_)
                    | ASTNode::ModifierDefinition(_)
                    | ASTNode::EventDefinition(_)
                    | ASTNode::ErrorDefinition(_)
                    | ASTNode::StructDefinition(_)
                    | ASTNode::EnumDefinition(_)
                    // All statement types (TS supports documentation on all statements)
                    | ASTNode::Block(_)
                    | ASTNode::UncheckedBlock(_)
                    | ASTNode::ExpressionStatement(_)
                    | ASTNode::IfStatement(_)
                    | ASTNode::WhileStatement(_)
                    | ASTNode::DoWhileStatement(_)
                    | ASTNode::ForStatement(_)
                    | ASTNode::Return(_)
                    | ASTNode::EmitStatement(_)
                    | ASTNode::RevertStatement(_)
                    | ASTNode::TryStatement(_)
                    | ASTNode::TryCatchClause(_)
                    | ASTNode::VariableDeclarationStatement(_)
                    | ASTNode::InlineAssembly(_)
                    | ASTNode::PlaceholderStatement(_)
                    | ASTNode::Break(_)
                    | ASTNode::Continue(_)
            )
        )
    }
}

/// Get source text, offset, and source index for a node.
fn get_source_info(
    node_id: NodeId,
    ctx: &ASTContext,
    sources: &FileMap,
) -> Option<(String, usize, i32)> {
    let node = ctx.locate(node_id)?;
    let loc = SourceLocation::parse(node.src())?;

    // Find the correct source file by matching the source_index to a SourceUnit's
    // source_list_index, then looking up the source_entry_key in the FileMap.
    let source_key = find_source_key_for_index(ctx, loc.source_index)?;
    let source_text = sources.get(&source_key)?;

    if loc.offset < source_text.len() {
        Some((source_text.clone(), loc.offset, loc.source_index))
    } else {
        None
    }
}

/// Find the source_entry_key for a given source_list_index by scanning registered SourceUnits.
fn find_source_key_for_index(ctx: &ASTContext, source_index: i32) -> Option<String> {
    for node in ctx.nodes() {
        if let ASTNode::SourceUnit(su) = node {
            if su.source_list_index == source_index {
                return Some(su.source_entry_key.clone());
            }
        }
    }
    None
}

/// Check if a node is a container that can have dangling documentation.
fn is_container_node(node_id: NodeId, ctx: &ASTContext) -> bool {
    matches!(
        ctx.locate(node_id),
        Some(
            ASTNode::ContractDefinition(_)
                | ASTNode::StructDefinition(_)
                | ASTNode::EnumDefinition(_)
                | ASTNode::Block(_)
                | ASTNode::UncheckedBlock(_)
        )
    )
}

/// Get the byte offset of the end of the last child in a container node.
fn get_last_child_end(node_id: NodeId, ctx: &ASTContext) -> Option<usize> {
    let children: &[NodeId] = match ctx.locate(node_id)? {
        ASTNode::ContractDefinition(cd) => &cd.children,
        ASTNode::StructDefinition(sd) => &sd.members,
        ASTNode::EnumDefinition(ed) => &ed.members,
        ASTNode::Block(b) => &b.statements,
        ASTNode::UncheckedBlock(ub) => &ub.statements,
        _ => return None,
    };

    let mut max_end: Option<usize> = None;
    for &child_id in children {
        if let Some(child_node) = ctx.locate(child_id) {
            if let Some(loc) = SourceLocation::parse(child_node.src()) {
                let end = loc.offset + loc.length;
                max_end = Some(max_end.map_or(end, |m: usize| m.max(end)));
            }
        }
    }
    max_end
}

/// Create a StructuredDocumentation node, register it in the context, and return its ID.
/// Uses `last_id + 1` as the ID, matching the TS behavior.
fn create_doc_node(ctx: &mut ASTContext, text: String, src: String) -> NodeId {
    let doc_id = ctx.last_id() + 1;
    let node = ASTNode::StructuredDocumentation(StructuredDocumentationNode {
        base: NodeBase::new(doc_id, src, None),
        text,
    });
    ctx.register_or_replace(node);
    doc_id
}

/// Set dangling documentation on a container node.
fn set_dangling_documentation(node_id: NodeId, ctx: &mut ASTContext, text: String, src: String) {
    let doc_id = create_doc_node(ctx, text, src);
    // Set parent of the doc node to the container
    if let Some(doc_node) = ctx.get_mut(doc_id) {
        doc_node.base_mut().parent = Some(node_id);
    }
    let doc = Some(Documentation::Node(doc_id));
    match ctx.get_mut(node_id) {
        Some(ASTNode::ContractDefinition(n)) => n.dangling_documentation = doc,
        Some(ASTNode::StructDefinition(n)) => n.dangling_documentation = doc,
        Some(ASTNode::EnumDefinition(n)) => n.dangling_documentation = doc,
        Some(ASTNode::Block(n)) => n.dangling_documentation = doc,
        Some(ASTNode::UncheckedBlock(n)) => n.dangling_documentation = doc,
        _ => {}
    }
}

/// Extract NatSpec from a gap (forward direction, for dangling docs).
/// Returns (cleaned_text, relative_byte_offset, byte_length) within the gap.
fn extract_natspec_forward_with_location(gap: &str) -> Option<(String, usize, usize)> {
    if gap.trim().is_empty() {
        return None;
    }

    // Check for block NatSpec: /** ... */
    if let Some(start_idx) = gap.find("/**") {
        if let Some(end_idx) = gap[start_idx..].find("*/") {
            let full_comment_end = start_idx + end_idx + 2; // include */
            let block = &gap[start_idx + 3..start_idx + end_idx];
            let cleaned = clean_block_comment(block);
            if !cleaned.is_empty() {
                return Some((cleaned, start_idx, full_comment_end - start_idx));
            }
        }
    }

    // Check for line NatSpec: consecutive /// lines
    let mut doc_lines = Vec::new();
    let mut found_doc = false;
    let mut first_line_offset: Option<usize> = None;
    let mut last_line_end: usize = 0;
    let mut current_offset = 0;

    for line in gap.lines() {
        let line_start = current_offset;
        let line_end = current_offset + line.len();
        current_offset = line_end + 1; // +1 for newline

        let stripped = line.trim();
        if let Some(content) = stripped.strip_prefix("///") {
            if !found_doc {
                found_doc = true;
                // Find where /// starts in the original gap
                if let Some(triple_pos) = gap[line_start..line_end].find("///") {
                    first_line_offset = Some(line_start + triple_pos);
                }
            }
            doc_lines.push(content.strip_prefix(' ').unwrap_or(content));
            last_line_end = line_end;
        } else if found_doc {
            break;
        }
    }

    if doc_lines.is_empty() {
        return None;
    }

    let offset = first_line_offset.unwrap_or(0);
    let length = last_line_end.saturating_sub(offset);
    Some((doc_lines.join("\n"), offset, length))
}

/// Check if a node already has documentation set.
fn has_documentation(node_id: NodeId, ctx: &ASTContext) -> bool {
    match ctx.locate(node_id) {
        Some(ASTNode::FunctionDefinition(n)) => n.documentation.is_some(),
        Some(ASTNode::ContractDefinition(n)) => n.documentation.is_some(),
        Some(ASTNode::VariableDeclaration(n)) => n.documentation.is_some(),
        Some(ASTNode::ModifierDefinition(n)) => n.documentation.is_some(),
        Some(ASTNode::EventDefinition(n)) => n.documentation.is_some(),
        Some(ASTNode::ErrorDefinition(n)) => n.documentation.is_some(),
        Some(ASTNode::StructDefinition(n)) => n.documentation.is_some(),
        Some(ASTNode::EnumDefinition(n)) => n.documentation.is_some(),
        // Statement types
        Some(ASTNode::Block(n)) => n.documentation.is_some(),
        Some(ASTNode::UncheckedBlock(n)) => n.documentation.is_some(),
        Some(ASTNode::ExpressionStatement(n)) => n.documentation.is_some(),
        Some(ASTNode::IfStatement(n)) => n.documentation.is_some(),
        Some(ASTNode::WhileStatement(n)) => n.documentation.is_some(),
        Some(ASTNode::DoWhileStatement(n)) => n.documentation.is_some(),
        Some(ASTNode::ForStatement(n)) => n.documentation.is_some(),
        Some(ASTNode::Return(n)) => n.documentation.is_some(),
        Some(ASTNode::EmitStatement(n)) => n.documentation.is_some(),
        Some(ASTNode::RevertStatement(n)) => n.documentation.is_some(),
        Some(ASTNode::TryStatement(n)) => n.documentation.is_some(),
        Some(ASTNode::TryCatchClause(n)) => n.documentation.is_some(),
        Some(ASTNode::VariableDeclarationStatement(n)) => n.documentation.is_some(),
        Some(ASTNode::InlineAssembly(n)) => n.documentation.is_some(),
        Some(ASTNode::PlaceholderStatement(n)) => n.documentation.is_some(),
        Some(ASTNode::Break(n)) => n.documentation.is_some(),
        Some(ASTNode::Continue(n)) => n.documentation.is_some(),
        _ => true,
    }
}

/// Set documentation on a node by creating a StructuredDocumentation AST node,
/// registering it in the context, and storing a `Documentation::Node(id)` reference.
fn set_documentation_node(node_id: NodeId, ctx: &mut ASTContext, text: String, src: String) {
    let doc_id = create_doc_node(ctx, text, src);
    // Set parent of the doc node
    if let Some(doc_node) = ctx.get_mut(doc_id) {
        doc_node.base_mut().parent = Some(node_id);
    }
    let doc = Some(Documentation::Node(doc_id));
    match ctx.get_mut(node_id) {
        Some(ASTNode::FunctionDefinition(n)) => n.documentation = doc,
        Some(ASTNode::ContractDefinition(n)) => n.documentation = doc,
        Some(ASTNode::VariableDeclaration(n)) => n.documentation = doc,
        Some(ASTNode::ModifierDefinition(n)) => n.documentation = doc,
        Some(ASTNode::EventDefinition(n)) => n.documentation = doc,
        Some(ASTNode::ErrorDefinition(n)) => n.documentation = doc,
        Some(ASTNode::StructDefinition(n)) => n.documentation = doc,
        Some(ASTNode::EnumDefinition(n)) => n.documentation = doc,
        // Statement types
        Some(ASTNode::Block(n)) => n.documentation = doc,
        Some(ASTNode::UncheckedBlock(n)) => n.documentation = doc,
        Some(ASTNode::ExpressionStatement(n)) => n.documentation = doc,
        Some(ASTNode::IfStatement(n)) => n.documentation = doc,
        Some(ASTNode::WhileStatement(n)) => n.documentation = doc,
        Some(ASTNode::DoWhileStatement(n)) => n.documentation = doc,
        Some(ASTNode::ForStatement(n)) => n.documentation = doc,
        Some(ASTNode::Return(n)) => n.documentation = doc,
        Some(ASTNode::EmitStatement(n)) => n.documentation = doc,
        Some(ASTNode::RevertStatement(n)) => n.documentation = doc,
        Some(ASTNode::TryStatement(n)) => n.documentation = doc,
        Some(ASTNode::TryCatchClause(n)) => n.documentation = doc,
        Some(ASTNode::VariableDeclarationStatement(n)) => n.documentation = doc,
        Some(ASTNode::InlineAssembly(n)) => n.documentation = doc,
        Some(ASTNode::PlaceholderStatement(n)) => n.documentation = doc,
        Some(ASTNode::Break(n)) => n.documentation = doc,
        Some(ASTNode::Continue(n)) => n.documentation = doc,
        _ => {}
    }
}

/// Extract NatSpec comment text from the source text preceding a node.
/// Returns (cleaned_text, byte_offset_of_comment, byte_length_of_comment).
///
/// Handles:
/// - `///` single-line NatSpec comments (consecutive lines)
/// - `/** ... */` block NatSpec comments
fn extract_natspec_with_location(before: &str) -> Option<(String, usize, usize)> {
    let trimmed = before.trim_end();

    // Check for block NatSpec: /** ... */
    if trimmed.ends_with("*/") {
        if let Some(start_idx) = trimmed.rfind("/**") {
            let block = &trimmed[start_idx + 3..trimmed.len() - 2];
            let cleaned = clean_block_comment(block);
            if !cleaned.is_empty() {
                let length = trimmed.len() - start_idx;
                return Some((cleaned, start_idx, length));
            }
        }
    }

    // Check for line NatSpec: consecutive /// lines
    let lines: Vec<&str> = trimmed.lines().collect();
    let mut doc_lines = Vec::new();
    // Track byte positions of the first and last /// line
    let mut first_line_byte_start: Option<usize> = None;
    let mut last_line_byte_end: usize = 0;

    // Build a list of (byte_offset, line) pairs
    let mut line_offsets = Vec::new();
    let mut offset = 0;
    for line in &lines {
        line_offsets.push((offset, *line));
        offset += line.len() + 1; // +1 for newline (approximate)
    }

    // Recompute byte offsets accurately using the original string
    let mut accurate_offsets = Vec::new();
    let mut pos = 0;
    for line in trimmed.lines() {
        accurate_offsets.push(pos);
        pos += line.len() + 1; // +1 for newline
    }

    // Walk backwards from the last line
    for (idx, line) in lines.iter().enumerate().rev() {
        let stripped = line.trim();
        if let Some(content) = stripped.strip_prefix("///") {
            doc_lines.push(content.strip_prefix(' ').unwrap_or(content));
            let line_byte_start = accurate_offsets[idx];
            // Find where /// starts within the line
            let triple_offset = line.find("///").unwrap_or(0);
            if first_line_byte_start.is_none() {
                last_line_byte_end = line_byte_start + line.len();
            }
            first_line_byte_start = Some(line_byte_start + triple_offset);
        } else if stripped.is_empty() {
            // Allow blank lines between NatSpec and the node
            if doc_lines.is_empty() {
                continue;
            }
            break;
        } else {
            break;
        }
    }

    if doc_lines.is_empty() {
        return None;
    }

    doc_lines.reverse();
    let start = first_line_byte_start.unwrap_or(0);
    let length = last_line_byte_end.saturating_sub(start);
    Some((doc_lines.join("\n"), start, length))
}

/// Clean a block comment, removing leading `*` and normalizing whitespace.
fn clean_block_comment(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let cleaned: Vec<&str> = lines
        .iter()
        .map(|line| {
            let stripped = line.trim();
            stripped.strip_prefix("* ").unwrap_or(
                stripped.strip_prefix('*').unwrap_or(stripped),
            )
        })
        .collect();

    // Trim leading/trailing empty lines
    let start = cleaned.iter().position(|l| !l.is_empty()).unwrap_or(0);
    let end = cleaned
        .iter()
        .rposition(|l| !l.is_empty())
        .map(|i| i + 1)
        .unwrap_or(0);

    if start >= end {
        return String::new();
    }

    cleaned[start..end].join("\n")
}
