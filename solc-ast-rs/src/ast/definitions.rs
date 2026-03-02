use std::collections::HashSet;

use crate::ast::constants::*;
use crate::ast::context::ASTContext;
use crate::ast::node_id::NodeId;
use crate::ast::nodes::*;

/// Resolve an identifier name through the scope hierarchy.
///
/// Mirrors `resolveAny()` from definitions.ts.
/// Returns a set of matching definitions (supports overloaded functions/events).
///
/// This is a convenience wrapper that calls `resolve_any_ext` with
/// `inclusive: false, ignore_visibility: false`.
pub fn resolve_any(ctx: &ASTContext, name: &str, from_node_id: NodeId, version: &str) -> HashSet<NodeId> {
    resolve_any_ext(ctx, name, from_node_id, version, false, false)
}

/// Extended resolve with additional control parameters.
///
/// - `inclusive`: if true and `from_node_id` is itself a scope node, look inside it first
///   before walking up. (e.g. if ctx is `contract { uint x; }`, calling with
///   `inclusive=true` for "x" would find the state variable, while `inclusive=false` would not.)
/// - `ignore_visibility`: if true, don't skip private members from base contracts
///   during C3-linearized contract lookup.
pub fn resolve_any_ext(
    ctx: &ASTContext,
    name: &str,
    from_node_id: NodeId,
    version: &str,
    inclusive: bool,
    ignore_visibility: bool,
) -> HashSet<NodeId> {
    let mut visited = HashSet::new();
    resolve_any_internal(ctx, name, from_node_id, version, inclusive, ignore_visibility, &mut visited)
}

/// Internal resolve that tracks visited source units to prevent infinite loops on circular imports,
/// and handles dotted identifier paths (e.g., "A.B.C").
fn resolve_any_internal(
    ctx: &ASTContext,
    name: &str,
    from_node_id: NodeId,
    version: &str,
    inclusive: bool,
    ignore_visibility: bool,
    visited: &mut HashSet<NodeId>,
) -> HashSet<NodeId> {
    // Handle dotted paths: A.B.C
    if name.contains('.') {
        let parts: Vec<&str> = name.splitn(2, '.').collect();
        let first_results = resolve_any_internal(ctx, parts[0], from_node_id, version, inclusive, ignore_visibility, visited);
        if first_results.is_empty() || parts.len() < 2 {
            return first_results;
        }
        let mut final_results = HashSet::new();
        for &first_id in &first_results {
            // Subsequent segments always resolve inclusively within the resolved scope
            let sub_results = resolve_any_internal(ctx, parts[1], first_id, version, true, ignore_visibility, visited);
            final_results.extend(sub_results);
        }
        return final_results;
    }

    // If inclusive and from_node is a scope, look inside it first
    let start_id = if inclusive && is_scope_node(ctx, from_node_id, version) {
        Some(from_node_id)
    } else {
        // Start from the parent (the containing scope)
        ctx.locate(from_node_id).and_then(|n| n.parent_id()).or(Some(from_node_id))
    };

    let mut current_id = start_id;
    let mut child_id = from_node_id; // Track which child led us to the current scope

    while let Some(node_id) = current_id {
        let node = match ctx.locate(node_id) {
            Some(n) => n,
            None => break,
        };

        let results = lookup_in_scope(ctx, node, node_id, child_id, name, version, ignore_visibility, visited);
        if !results.is_empty() {
            return results;
        }

        child_id = node_id;
        current_id = node.parent_id();
    }

    HashSet::new()
}

/// Check if a node is a scope node (for the `inclusive` parameter logic).
fn is_scope_node(ctx: &ASTContext, node_id: NodeId, _version: &str) -> bool {
    match ctx.locate(node_id) {
        Some(ASTNode::SourceUnit(_)) => true,
        Some(ASTNode::ContractDefinition(_)) => true,
        Some(ASTNode::FunctionDefinition(_)) => true,
        Some(ASTNode::ModifierDefinition(_)) => true,
        Some(ASTNode::VariableDeclarationStatement(_)) => true,
        Some(ASTNode::TryCatchClause(_)) => true,
        Some(ASTNode::Block(_)) => false,
        _ => false,
    }
}

/// Convenience wrapper that returns a single result (first match).
pub fn resolve_any_single(ctx: &ASTContext, name: &str, from_node_id: NodeId, version: &str) -> Option<NodeId> {
    let results = resolve_any(ctx, name, from_node_id, version);
    results.into_iter().next()
}

/// Look up a name in a specific scope node.
///
/// `from_child_id` is the node that led us to this scope (used for sibling-aware
/// lookups in blocks for >=0.5.0).
fn lookup_in_scope(
    ctx: &ASTContext,
    node: &ASTNode,
    node_id: NodeId,
    from_child_id: NodeId,
    name: &str,
    _version: &str,
    ignore_visibility: bool,
    visited: &mut HashSet<NodeId>,
) -> HashSet<NodeId> {
    let mut results = HashSet::new();

    match node {
        ASTNode::SourceUnit(su) => {
            lookup_in_source_unit(ctx, su, node_id, name, &mut results, visited);
        }

        ASTNode::ContractDefinition(cd) => {
            lookup_in_contract_definition(ctx, cd, node_id, name, ignore_visibility, &mut results);
        }

        ASTNode::FunctionDefinition(fd) => {
            if let Some(found) = find_in_parameter_list(ctx, fd.parameters, name) {
                results.insert(found);
            }
            if let Some(found) = find_in_parameter_list(ctx, fd.return_parameters, name) {
                results.insert(found);
            }
        }

        ASTNode::ModifierDefinition(md) => {
            if let Some(found) = find_in_parameter_list(ctx, md.parameters, name) {
                results.insert(found);
            }
        }

        ASTNode::Block(block) => {
            // Only look at VDS that precede the from_node in the block (sibling-aware scoping)
            let from_pos = find_statement_position(ctx, &block.statements, from_child_id);
            if let Some(pos) = from_pos {
                let preceding = &block.statements[..pos];
                find_in_var_decl_statements(ctx, preceding, name, &mut results);
            }
        }

        ASTNode::UncheckedBlock(ub) => {
            find_in_var_decl_statements(ctx, &ub.statements, name, &mut results);
        }

        ASTNode::VariableDeclarationStatement(vds) => {
            find_in_declarations(ctx, &vds.declarations, name, &mut results);
        }

        ASTNode::TryCatchClause(tc) => {
            if let Some(param_id) = tc.parameters {
                if let Some(found) = find_in_parameter_list(ctx, param_id, name) {
                    results.insert(found);
                }
            }
        }

        ASTNode::ForStatement(fs) => {
            if let Some(init_id) = fs.initialization_expression {
                if let Some(ASTNode::VariableDeclarationStatement(vds)) = ctx.locate(init_id) {
                    find_in_declarations(ctx, &vds.declarations, name, &mut results);
                }
            }
        }

        _ => {}
    }

    results
}

/// Look up a name in a SourceUnit scope.
/// Tracks visited source units to prevent infinite loops on circular imports.
fn lookup_in_source_unit(
    ctx: &ASTContext,
    su: &SourceUnit,
    su_node_id: NodeId,
    name: &str,
    results: &mut HashSet<NodeId>,
    visited: &mut HashSet<NodeId>,
) {
    // Cycle detection: skip if we've already visited this source unit
    if !visited.insert(su_node_id) {
        return;
    }

    // Check exported symbols
    for (sym_name, sym_ids) in &su.exported_symbols {
        if sym_name == name {
            for &id in sym_ids {
                results.insert(id);
            }
        }
    }

    if !results.is_empty() {
        return;
    }

    // Check direct children
    for &child_id in &su.children {
        if let Some(found) = match_name_in_node(ctx, child_id, name) {
            results.insert(found);
        }
    }

    if !results.is_empty() {
        return;
    }

    // Check imported symbols
    for &child_id in &su.children {
        if let Some(ASTNode::ImportDirective(import)) = ctx.locate(child_id) {
            // Unit alias
            if !import.unit_alias.is_empty() && import.unit_alias == name {
                results.insert(import.source_unit);
                return;
            }
            // Symbol aliases
            for alias in &import.symbol_aliases {
                let alias_name = alias.local.as_deref().unwrap_or_else(|| {
                    if let Some(ASTNode::Identifier(ident)) = ctx.locate(alias.foreign) {
                        &ident.name
                    } else {
                        ""
                    }
                });
                if alias_name == name {
                    results.insert(alias.foreign);
                }
            }
            // Wildcard import: recursively resolve in the imported source unit (with cycle detection).
            // The TS version does a full `lookupInScope(name, child.vSourceUnit, ...)` here,
            // not just checking `exported_symbols`.
            if import.unit_alias.is_empty() && import.symbol_aliases.is_empty() {
                let imported_su_id = import.source_unit;
                if let Some(ASTNode::SourceUnit(imported_su)) = ctx.locate(imported_su_id) {
                    let imported_su = imported_su.clone();
                    lookup_in_source_unit(ctx, &imported_su, imported_su_id, name, results, visited);
                }
            }
        }
    }
}

/// Look up a name in a ContractDefinition with C3 linearization,
/// visibility filtering, and signature hash dedup.
fn lookup_in_contract_definition(
    ctx: &ASTContext,
    cd: &ContractDefinition,
    scope_id: NodeId,
    name: &str,
    ignore_visibility: bool,
    results: &mut HashSet<NodeId>,
) {
    let mut seen_sig_hashes: HashSet<String> = HashSet::new();

    // Walk linearized base contracts (first is self)
    for &base_id in &cd.linearized_base_contracts {
        let is_self = base_id == scope_id;
        let base_cd = match ctx.locate(base_id) {
            Some(ASTNode::ContractDefinition(cd)) => cd,
            _ => continue,
        };

        for &child_id in &base_cd.children {
            if let Some(found) = match_name_in_node(ctx, child_id, name) {
                // Visibility filtering — skip private members from base contracts
                // unless ignore_visibility is true.
                if !ignore_visibility && !is_self {
                    match ctx.locate(child_id) {
                        Some(ASTNode::FunctionDefinition(fd))
                            if fd.visibility == FunctionVisibility::Private =>
                        {
                            continue;
                        }
                        Some(ASTNode::VariableDeclaration(vd))
                            if vd.visibility == StateVariableVisibility::Private =>
                        {
                            continue;
                        }
                        _ => {}
                    }
                }

                // Gap #21: Signature hash dedup for callable members
                // Functions, events, and public variables can be overridden in C3 linearization.
                // Skip duplicates with the same signature hash.
                let sig_hash = get_sig_hash_for_dedup(ctx, child_id);
                if let Some(hash) = sig_hash {
                    if !seen_sig_hashes.insert(hash) {
                        continue; // Already seen this signature
                    }
                }

                results.insert(found);
            }
        }
    }
}

/// Get a signature hash string for dedup purposes.
/// Returns Some(hash) for functions, events, and public state variables.
/// Returns None for non-callable declarations (structs, enums, etc.) which should never be deduped.
fn get_sig_hash_for_dedup(ctx: &ASTContext, node_id: NodeId) -> Option<String> {
    match ctx.locate(node_id) {
        Some(ASTNode::FunctionDefinition(fd)) => {
            // Use selector bytes if available, otherwise use signature or name+kind
            if let Some(ref sel) = fd.selector {
                Some(format!("{:02x}{:02x}{:02x}{:02x}", sel[0], sel[1], sel[2], sel[3]))
            } else if let Some(ref sig) = fd.signature {
                Some(sig.clone())
            } else {
                Some(format!("fn:{}:{:?}", fd.name, fd.kind))
            }
        }
        Some(ASTNode::EventDefinition(ed)) => {
            if let Some(ref sig) = ed.signature {
                Some(sig.clone())
            } else {
                Some(format!("event:{}", ed.name))
            }
        }
        Some(ASTNode::VariableDeclaration(vd)) => {
            if vd.visibility == StateVariableVisibility::Public {
                if let Some(ref sel) = vd.function_selector {
                    Some(sel.clone())
                } else {
                    Some(format!("var:{}", vd.name))
                }
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Check if a node matches a given name.
fn match_name_in_node(ctx: &ASTContext, node_id: NodeId, name: &str) -> Option<NodeId> {
    match ctx.locate(node_id) {
        Some(ASTNode::ContractDefinition(c)) if c.name == name => Some(node_id),
        Some(ASTNode::FunctionDefinition(f)) if f.name == name => Some(node_id),
        Some(ASTNode::VariableDeclaration(v)) if v.name == name => Some(node_id),
        Some(ASTNode::StructDefinition(s)) if s.name == name => Some(node_id),
        Some(ASTNode::EnumDefinition(e)) if e.name == name => Some(node_id),
        Some(ASTNode::ErrorDefinition(e)) if e.name == name => Some(node_id),
        Some(ASTNode::EventDefinition(e)) if e.name == name => Some(node_id),
        Some(ASTNode::ModifierDefinition(m)) if m.name == name => Some(node_id),
        Some(ASTNode::UserDefinedValueTypeDefinition(u)) if u.name == name => Some(node_id),
        _ => None,
    }
}

/// Find a name in a ParameterList.
fn find_in_parameter_list(ctx: &ASTContext, param_list_id: NodeId, name: &str) -> Option<NodeId> {
    if let Some(ASTNode::ParameterList(pl)) = ctx.locate(param_list_id) {
        for &param_id in &pl.parameters {
            if let Some(ASTNode::VariableDeclaration(vd)) = ctx.locate(param_id) {
                if vd.name == name {
                    return Some(param_id);
                }
            }
        }
    }
    None
}

/// Find matching variable declarations in a list of statements.
fn find_in_var_decl_statements(
    ctx: &ASTContext,
    statements: &[NodeId],
    name: &str,
    results: &mut HashSet<NodeId>,
) {
    for &stmt_id in statements {
        if let Some(ASTNode::VariableDeclarationStatement(vds)) = ctx.locate(stmt_id) {
            find_in_declarations(ctx, &vds.declarations, name, results);
        }
    }
}

/// Find matching declarations in a declarations list.
fn find_in_declarations(
    ctx: &ASTContext,
    declarations: &[Option<NodeId>],
    name: &str,
    results: &mut HashSet<NodeId>,
) {
    for &decl_opt in declarations {
        if let Some(decl_id) = decl_opt {
            if let Some(ASTNode::VariableDeclaration(vd)) = ctx.locate(decl_id) {
                if vd.name == name {
                    results.insert(decl_id);
                }
            }
        }
    }
}

/// Find the position of the statement that contains or is `from_node_id` in a block's statements.
///
/// Used for sibling-aware scoping in >=0.5.0: a variable declared in statement N
/// is NOT visible before statement N.
fn find_statement_position(
    ctx: &ASTContext,
    statements: &[NodeId],
    from_node_id: NodeId,
) -> Option<usize> {
    // Direct match: from_node_id is one of the statements
    for (i, &stmt_id) in statements.iter().enumerate() {
        if stmt_id == from_node_id {
            return Some(i);
        }
    }

    // Walk up from from_node_id to find which statement contains it
    let mut current = from_node_id;
    loop {
        let node = ctx.locate(current)?;
        let parent_id = node.parent_id()?;
        // Check if parent_id is one of the statements — if so, current's parent
        // is a statement in this block
        for (i, &stmt_id) in statements.iter().enumerate() {
            if parent_id == stmt_id {
                return Some(i);
            }
        }
        current = parent_id;
    }
}
