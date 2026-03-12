//! WASM bindings for browser-based AST processing.
//!
//! Exposes key functionality to JavaScript via wasm-bindgen:
//! - Parse build-info JSON into an AST context
//! - Query nodes by ID or type
//! - Write AST back to Solidity source
//! - Navigate cross-references
//! - Full analysis pipeline: CFG, call graph, path analysis, feasibility
//! - State variable compositional analysis

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
use std::collections::{HashMap, HashSet};

#[cfg(feature = "wasm")]
use crate::ast::context::ASTContext;
#[cfg(feature = "wasm")]
use crate::ast::node_id::NodeId;
#[cfg(feature = "wasm")]
use crate::ast::nodes::ASTNode;
#[cfg(feature = "wasm")]
use crate::ast::reader::ASTReader;
#[cfg(feature = "wasm")]
use crate::ast::writer::{ASTWriter, PrettyFormatter};
#[cfg(feature = "wasm")]
use crate::analysis::{analyze_all_with_cfgs, AnalysisConfig, FunctionAnalysis};
#[cfg(feature = "wasm")]
use crate::callgraph::CallGraph;
#[cfg(feature = "wasm")]
use crate::cfg::{build_all_cfgs_scoped, CFG};
#[cfg(feature = "wasm")]
use crate::constraints::ArithCheck;
#[cfg(feature = "wasm")]
use crate::output::{render_path_statements, render_constraint_expr, render_var_ref};
#[cfg(feature = "wasm")]
use crate::paths::feasibility::{check_feasibility_with_snapshots, AbsValue};
#[cfg(feature = "wasm")]
use crate::paths::PathExit;
#[cfg(feature = "wasm")]
use crate::state_access::analyze_state_access_scoped;
#[cfg(feature = "wasm")]
use crate::summaries::GlobalRanges;

/// WASM-exposed AST handle wrapping the context and cached analysis results.
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub struct WasmAST {
    ctx: ASTContext,
    source_units: Vec<NodeId>,
    /// Set of contract IDs from non-excluded source units.
    allowed_contracts: HashSet<NodeId>,
    /// Set of function IDs from non-excluded contracts (functions with bodies).
    allowed_functions: HashSet<NodeId>,
    // Cached after analyzeAll():
    cfg_map: Option<HashMap<NodeId, CFG>>,
    call_graph: Option<CallGraph>,
    analysis_results: Option<Vec<FunctionAnalysis>>,
    global_ranges: Option<GlobalRanges>,
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl WasmAST {
    // ─── Construction & Basic Navigation ─────────────────────────────────

    /// Parse a JSON string (build-info or standard output) into an AST.
    #[wasm_bindgen(constructor)]
    pub fn new(json_str: &str) -> Result<WasmAST, JsError> {
        #[cfg(feature = "wasm")]
        console_error_panic_hook::set_once();

        let value: serde_json::Value =
            serde_json::from_str(json_str).map_err(|e| JsError::new(&e.to_string()))?;
        let (ctx, all_source_units) = ASTReader::read(&value, None)
            .map_err(|e| JsError::new(&e.to_string()))?;
        // Filter out test/mock/library source units at load time so they are
        // never processed by analysis, call graph, CFG, etc.
        let source_units: Vec<NodeId> = all_source_units
            .into_iter()
            .filter(|&su_id| {
                if let Some(ASTNode::SourceUnit(su)) = ctx.locate(su_id) {
                    !Self::is_excluded_path(&su.source_entry_key)
                } else {
                    true
                }
            })
            .collect();

        // Build allowed contract and function sets (single source of truth).
        let mut allowed_contracts = HashSet::new();
        let mut allowed_functions = HashSet::new();
        for &su_id in &source_units {
            if let Some(ASTNode::SourceUnit(su)) = ctx.locate(su_id) {
                for &child_id in &su.children {
                    if let Some(ASTNode::ContractDefinition(c)) = ctx.locate(child_id) {
                        allowed_contracts.insert(child_id);
                        for &member_id in &c.children {
                            if let Some(ASTNode::FunctionDefinition(f)) = ctx.locate(member_id) {
                                if f.body.is_some() {
                                    allowed_functions.insert(member_id);
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(WasmAST {
            ctx,
            source_units,
            allowed_contracts,
            allowed_functions,
            cfg_map: None,
            call_graph: None,
            analysis_results: None,
            global_ranges: None,
        })
    }

    /// Get all source unit node IDs.
    #[wasm_bindgen(js_name = "getSourceUnits")]
    pub fn get_source_units(&self) -> Vec<i64> {
        self.source_units.clone()
    }

    /// Get a node's type string by ID.
    #[wasm_bindgen(js_name = "getNodeType")]
    pub fn get_node_type(&self, id: i64) -> Option<String> {
        self.ctx.locate(id).map(|n| n.node_type().to_string())
    }

    /// Get a node serialized as JSON.
    #[wasm_bindgen(js_name = "getNodeJSON")]
    pub fn get_node_json(&self, id: i64) -> Option<String> {
        self.ctx
            .locate(id)
            .and_then(|n| serde_json::to_string(n).ok())
    }

    /// Get the children IDs of a node.
    #[wasm_bindgen(js_name = "getChildren")]
    pub fn get_children(&self, id: i64) -> Vec<i64> {
        self.ctx
            .locate(id)
            .map(|n| n.children_ids())
            .unwrap_or_default()
    }

    /// Get the parent ID of a node (-1 if root).
    #[wasm_bindgen(js_name = "getParent")]
    pub fn get_parent(&self, id: i64) -> i64 {
        self.ctx
            .locate(id)
            .and_then(|n| n.parent_id())
            .unwrap_or(-1)
    }

    /// Write a node back to Solidity source code.
    #[wasm_bindgen(js_name = "writeNode")]
    pub fn write_node(&self, id: i64) -> String {
        let writer = ASTWriter::new(
            Box::new(PrettyFormatter::default()),
            String::new(),
        );
        writer.write(id, &self.ctx)
    }

    /// Write a node back to Solidity source with line-level source mapping.
    ///
    /// Returns JSON: `{ "source": "...", "lineMap": [[line, col, nodeId], ...] }`
    /// where line/col are 1-based and nodeId is the AST node covering that position.
    #[wasm_bindgen(js_name = "writeNodeWithMapping")]
    pub fn write_node_with_mapping(&self, id: i64) -> String {
        let writer = ASTWriter::new(
            Box::new(PrettyFormatter::default()),
            String::new(),
        );
        let (raw_source, mapping) = writer.write_with_mapping(id, &self.ctx);

        // Strip blank lines and re-indent based on brace nesting
        let raw_lines: Vec<&str> = raw_source.split('\n').collect();
        let mut kept_lines: Vec<String> = Vec::new();
        let mut old_to_new: Vec<usize> = Vec::with_capacity(raw_lines.len());
        let mut depth: usize = 0;
        for line in &raw_lines {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                old_to_new.push(0); // blank line — will be dropped
                continue;
            }
            // Decrease depth before lines that start with closing brace
            if trimmed.starts_with('}') && depth > 0 {
                depth -= 1;
            }
            let indented = if depth > 0 {
                format!("{}{}", "    ".repeat(depth), trimmed)
            } else {
                trimmed.to_string()
            };
            kept_lines.push(indented);
            old_to_new.push(kept_lines.len()); // 1-based new line number
            // Increase depth after lines that end with opening brace
            if trimmed.ends_with('{') {
                depth += 1;
            }
        }
        let source = kept_lines.join("\n");

        // Build line start offsets for the RAW source (to map byte offsets → old line numbers)
        let mut line_starts: Vec<usize> = vec![0];
        for (i, b) in raw_source.as_bytes().iter().enumerate() {
            if *b == b'\n' {
                line_starts.push(i + 1);
            }
        }

        let mut line_map: Vec<(usize, usize, i64)> = Vec::new();
        for (offset, _length, node_id) in &mapping.entries {
            // Find old line number (0-indexed)
            let old_line_idx = match line_starts.binary_search(offset) {
                Ok(i) => i,
                Err(i) => i.saturating_sub(1),
            };
            // Remap to new line number (skip if on a blank line)
            if old_line_idx < old_to_new.len() {
                let new_line = old_to_new[old_line_idx];
                if new_line > 0 {
                    let col = offset - line_starts[old_line_idx];
                    line_map.push((new_line, col + 1, *node_id));
                }
            }
        }

        // Sort by line, then col for deterministic output
        line_map.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));

        serde_json::json!({
            "source": source,
            "lineMap": line_map,
        }).to_string()
    }

    /// Get all function call references within a subtree.
    /// Returns JSON: [{name, targetId}] for Identifier/MemberAccess nodes
    /// that reference FunctionDefinitions.
    #[wasm_bindgen(js_name = "getFunctionRefs")]
    pub fn get_function_refs(&self, root_id: i64) -> String {
        let mut refs: Vec<serde_json::Value> = Vec::new();
        let mut seen = HashSet::new();

        self.ctx.walk(root_id, &mut |node| {
            let (name, ref_decl) = match node {
                ASTNode::Identifier(id) => (id.name.clone(), id.referenced_declaration),
                ASTNode::MemberAccess(ma) => (ma.member_name.clone(), ma.referenced_declaration),
                _ => return,
            };
            if ref_decl < 0 { return; } // builtin
            if let Some(ASTNode::FunctionDefinition(_)) = self.ctx.locate(ref_decl) {
                let key = (name.clone(), ref_decl);
                if seen.insert(key) {
                    refs.push(serde_json::json!({
                        "name": name,
                        "targetId": ref_decl,
                    }));
                }
            }
        });

        serde_json::to_string(&refs).unwrap_or_else(|_| "[]".to_string())
    }

    /// Get total number of nodes in the context.
    #[wasm_bindgen(js_name = "nodeCount")]
    pub fn node_count(&self) -> usize {
        self.ctx.len()
    }

    /// Check if a node exists.
    #[wasm_bindgen(js_name = "hasNode")]
    pub fn has_node(&self, id: i64) -> bool {
        self.ctx.contains(id)
    }

    // ─── Contract List ───────────────────────────────────────────────────

    /// Get a structured list of all contracts, their functions, state vars, events, etc.
    /// Excludes contracts from test directories (test/, tests/, mock/, mocks/).
    /// Returns JSON string.
    #[wasm_bindgen(js_name = "getContractList")]
    pub fn get_contract_list(&self) -> String {
        let mut contracts = Vec::new();

        for &su_id in &self.source_units {
            if let Some(ASTNode::SourceUnit(su)) = self.ctx.locate(su_id) {
                let source_file = su.source_entry_key.clone();
                if Self::is_excluded_path(&source_file) {
                    continue;
                }
                for &child_id in &su.children {
                    if let Some(ASTNode::ContractDefinition(c)) = self.ctx.locate(child_id) {
                        contracts.push(self.serialize_contract(c, &source_file));
                    }
                }
            }
        }

        serde_json::to_string(&contracts).unwrap_or_else(|_| "[]".to_string())
    }

    fn is_excluded_path(path: &str) -> bool {
        let p = path.to_lowercase();
        // Test / mock directories (with or without leading slash)
        let segments: Vec<&str> = p.split('/').collect();
        let has_segment = |s: &str| segments.iter().any(|seg| *seg == s);

        has_segment("tests") || has_segment("test") ||
        has_segment("mock") || has_segment("mocks") ||
        // Library dependencies
        p.contains("lib/chimera") || p.contains("lib/forge-std") || p.contains("lib/setup-helpers") ||
        // node_modules
        p.contains("node_modules/")
    }

    // ─── Full Analysis ───────────────────────────────────────────────────

    /// Run the full analysis pipeline and return all results as JSON.
    /// Config JSON: { "compilerVersion"?: string, "maxLoopIters"?: number,
    ///               "maxPaths"?: number, "maxInlineDepth"?: number,
    ///               "inlineCalls"?: bool, "checkFeasibility"?: bool }
    /// Analyze a single contract by name. Includes inherited functions.
    /// Returns the same JSON shape as the old analyzeAll but scoped to one contract.
    #[wasm_bindgen(js_name = "analyzeContract")]
    pub fn analyze_contract(&mut self, contract_name: &str, config_json: &str) -> Result<String, JsError> {
        #[cfg(feature = "wasm")]
        console_error_panic_hook::set_once();

        let config = parse_analysis_config(config_json)?;

        // Build CFGs if not cached (needed for all functions, not just target contract,
        // because inlining may call into functions outside the contract)
        if self.cfg_map.is_none() {
            self.cfg_map = Some(build_all_cfgs_scoped(&self.ctx, Some(&self.allowed_functions)));
        }

        // Build call graph if not cached
        if self.call_graph.is_none() {
            self.call_graph = Some(CallGraph::build_scoped(&self.ctx, Some(&self.allowed_functions)));
        }

        let cfg_map = self.cfg_map.as_ref().unwrap();
        let call_graph = self.call_graph.as_ref().unwrap();

        // Run analysis scoped to this contract using pre-built (scoped) CFG map
        let results = analyze_all_with_cfgs(&self.ctx, &config, Some(contract_name), None, cfg_map);

        // Build global ranges from this contract's paths
        let function_paths: Vec<(NodeId, &[crate::paths::Path])> = results.iter()
            .map(|r| (r.function_id, r.paths.as_slice()))
            .collect();
        let global_ranges = GlobalRanges::build(&function_paths);

        // Build state var access for this contract
        let state_access = analyze_state_access_scoped(&self.ctx, Some(&self.allowed_contracts), Some(&self.allowed_functions));

        // Collect analyzed function IDs for scoped call graph
        let analyzed_func_ids: Vec<NodeId> = results.iter().map(|r| r.function_id).collect();

        // Serialize with scoped call graph (only analyzed functions + 1-hop neighbors)
        let output = self.serialize_analysis_scoped(&results, call_graph, &global_ranges, &state_access, &analyzed_func_ids);

        // Append to cached results
        if let Some(ref mut existing) = self.analysis_results {
            existing.extend(results);
        } else {
            self.analysis_results = Some(results);
        }
        self.global_ranges = Some(global_ranges);

        Ok(output)
    }

    // ─── Call Graph ──────────────────────────────────────────────────────

    /// Get the call graph. Builds it if not cached.
    /// Returns JSON: { nodes: [{id, name, contractName}], edges: [{from, to, callSite, isExternal}],
    ///                 recursiveFunctions: [id] }
    #[wasm_bindgen(js_name = "getCallGraph")]
    pub fn get_call_graph(&mut self) -> String {
        if self.call_graph.is_none() {
            self.call_graph = Some(CallGraph::build_scoped(&self.ctx, Some(&self.allowed_functions)));
        }
        let cg = self.call_graph.as_ref().unwrap();
        self.serialize_call_graph(cg)
    }

    // ─── CFG ─────────────────────────────────────────────────────────────

    /// Get the CFG for a specific function.
    /// Returns JSON: { functionId, functionName, blocks: [{id, stmts: [string], terminator}],
    ///                 entry, exits: [id], reverts: [id], edges: [{from, to, label}] }
    #[wasm_bindgen(js_name = "getCFG")]
    pub fn get_cfg(&mut self, func_id: i64) -> Option<String> {
        if self.cfg_map.is_none() {
            self.cfg_map = Some(build_all_cfgs_scoped(&self.ctx, Some(&self.allowed_functions)));
        }
        let cfg_map = self.cfg_map.as_ref().unwrap();
        let cfg = cfg_map.get(&func_id)?;
        Some(self.serialize_cfg(cfg))
    }

    // ─── Inlined CFG ──────────────────────────────────────────────────────

    /// Get a composite CFG showing a function with its internal callees inlined.
    /// Returns JSON: { rootFunction: { id, name, blocks, edges },
    ///                 inlinedCallees: [{ callSite, callee: { id, name, blocks, edges }, parentBlock }],
    ///                 crossEdges: [{ from, to, label }] }
    #[wasm_bindgen(js_name = "getInlinedCFG")]
    pub fn get_inlined_cfg(&mut self, func_id: i64) -> Option<String> {
        if self.cfg_map.is_none() {
            self.cfg_map = Some(build_all_cfgs_scoped(&self.ctx, Some(&self.allowed_functions)));
        }
        if self.call_graph.is_none() {
            self.call_graph = Some(CallGraph::build_scoped(&self.ctx, Some(&self.allowed_functions)));
        }

        let cfg_map = self.cfg_map.as_ref().unwrap();
        let call_graph = self.call_graph.as_ref().unwrap();
        let root_cfg = cfg_map.get(&func_id)?;

        let root_json = serde_json::from_str::<serde_json::Value>(
            &self.serialize_cfg(root_cfg)
        ).ok()?;

        // Collect internal callees and their CFGs
        let mut inlined_callees = Vec::new();
        let mut cross_edges = Vec::new();

        for edge in call_graph.callees_of(func_id) {
            if edge.is_external {
                continue;
            }
            if let Some(callee_cfg) = cfg_map.get(&edge.callee) {
                let callee_json = serde_json::from_str::<serde_json::Value>(
                    &self.serialize_cfg(callee_cfg)
                ).ok();

                // Find which block in the root CFG contains this call site
                let parent_block = root_cfg.blocks.iter()
                    .find(|b| b.stmts.iter().any(|&s| {
                        self.stmt_contains_call(s, edge.call_site)
                    }))
                    .map(|b| b.id);

                if let Some(cj) = callee_json {
                    let callee_id_str = format!("callee_{}", edge.callee);
                    let entry = callee_cfg.entry;

                    // Cross-edge: call site block → callee entry
                    if let Some(pb) = parent_block {
                        cross_edges.push(serde_json::json!({
                            "from": format!("root:B{}", pb),
                            "to": format!("{}:B{}", callee_id_str, entry),
                            "label": "call",
                        }));
                        // Return edges: callee exits → next block in root
                        for &exit_id in &callee_cfg.exits {
                            cross_edges.push(serde_json::json!({
                                "from": format!("{}:B{}", callee_id_str, exit_id),
                                "to": format!("root:B{}", pb),
                                "label": "return",
                            }));
                        }
                    }

                    inlined_callees.push(serde_json::json!({
                        "callSite": edge.call_site,
                        "callee": cj,
                        "parentBlock": parent_block,
                    }));
                }
            }
        }

        let output = serde_json::json!({
            "rootFunction": root_json,
            "inlinedCallees": inlined_callees,
            "crossEdges": cross_edges,
        });

        Some(output.to_string())
    }

    // ─── Path Detail (lazy loading) ──────────────────────────────────────

    /// Get detailed path info for a specific function's paths.
    /// Returns JSON: [{index, exit, feasible, statements: [{text, type, ranges}], arithChecks: [...], ...}]
    /// This is called on-demand when the user views a specific function's paths.
    #[wasm_bindgen(js_name = "getPathDetail")]
    pub fn get_path_detail(&self, func_id: i64) -> Option<String> {
        let results = self.analysis_results.as_ref()?;
        let func_result = results.iter().find(|r| r.function_id == func_id)?;

        let paths: Vec<serde_json::Value> = func_result.paths.iter().enumerate().map(|(i, path)| {
            let stmt_texts = render_path_statements(path, &self.ctx);
            let (_, snapshots) = check_feasibility_with_snapshots(&path.constraints, HashMap::new());

            // Build structured statements with range diffs and source NodeIds
            let statements: Vec<serde_json::Value> = stmt_texts.iter().enumerate().map(|(si, text)| {
                let stmt_type = constraint_type(&path.constraints.get(si));
                let ranges = if si < snapshots.len() {
                    let prev = if si > 0 { snapshots.get(si - 1) } else { None };
                    self.diff_env_snapshot(&snapshots[si], prev)
                } else {
                    serde_json::json!({})
                };
                // Extract source NodeId from the constraint for direct line mapping
                let source_node: Option<i64> = path.constraints.get(si).and_then(|c| {
                    match c {
                        crate::constraints::Constraint::Assert { source, .. } => *source,
                        crate::constraints::Constraint::AssertNot { source, .. } => *source,
                        crate::constraints::Constraint::Assign { source, .. } => *source,
                        crate::constraints::Constraint::ExternalCall { source, .. } => *source,
                        crate::constraints::Constraint::InternalCall { call_node, .. } => Some(*call_node),
                        crate::constraints::Constraint::CheckedArith { op_node, .. } => Some(*op_node),
                        crate::constraints::Constraint::Havoc { .. } => None,
                        crate::constraints::Constraint::Stmt(node_id) => Some(*node_id),
                    }
                });
                serde_json::json!({
                    "text": text,
                    "type": stmt_type,
                    "ranges": ranges,
                    "sourceNodeId": source_node,
                })
            }).collect();

            let arith_checks: Vec<serde_json::Value> = path.constraints.iter()
                .filter_map(|c| {
                    if let crate::constraints::Constraint::CheckedArith { op_node, check, bound } = c {
                        // Write the operation node to get its source text for line matching
                        let op_text = if self.ctx.contains(*op_node) {
                            let w = ASTWriter::new(Box::new(PrettyFormatter::default()), String::new());
                            w.write(*op_node, &self.ctx)
                        } else {
                            String::new()
                        };
                        Some(serde_json::json!({
                            "opNode": op_node,
                            "check": format!("{:?}", check),
                            "severity": arith_severity(check),
                            "bound": render_constraint_expr(bound, &self.ctx),
                            "opText": op_text,
                        }))
                    } else { None }
                }).collect();

            let inlined: Vec<serde_json::Value> = path.inlined_calls.iter().map(|ic| {
                serde_json::json!({
                    "callNode": ic.call_node,
                    "calleeId": ic.callee_function_id,
                    "calleeName": ic.callee_name,
                    "calleePaths": ic.callee_paths,
                    "feasiblePaths": ic.feasible_paths,
                })
            }).collect();

            serde_json::json!({
                "index": i,
                "exit": match path.exit {
                    PathExit::Return => "return",
                    PathExit::Revert => "revert",
                    PathExit::Truncated => "truncated",
                },
                "feasible": path.feasible,
                "statements": statements,
                "arithChecks": arith_checks,
                "inlinedCalls": inlined,
                "constraintCount": path.constraints.len(),
            })
        }).collect();

        Some(serde_json::to_string(&paths).unwrap_or_default())
    }

    // ─── State Variable Access ───────────────────────────────────────────

    /// Get the state variable read/write map.
    /// Returns JSON: [{varId, varName, typeString, contractId, contractName,
    ///                 readers: [{funcId, funcName, contractName}],
    ///                 writers: [{funcId, funcName, contractName}]}]
    #[wasm_bindgen(js_name = "getStateVarAccess")]
    pub fn get_state_var_access(&self) -> String {
        let access = analyze_state_access_scoped(&self.ctx, Some(&self.allowed_contracts), Some(&self.allowed_functions));
        self.serialize_state_access(&access)
    }

    // ─── Source Reconstruction ───────────────────────────────────────────

    /// Write a full source unit back to Solidity source code.
    #[wasm_bindgen(js_name = "writeSourceUnit")]
    pub fn write_source_unit(&self, id: i64) -> String {
        let writer = ASTWriter::new(
            Box::new(PrettyFormatter::default()),
            String::new(),
        );
        writer.write(id, &self.ctx)
    }
}

// ─── Private Serialization Helpers ───────────────────────────────────────────

#[cfg(feature = "wasm")]
impl WasmAST {
    /// Check if a statement node contains a specific call node ID in its subtree.
    fn stmt_contains_call(&self, stmt_id: NodeId, call_id: NodeId) -> bool {
        if stmt_id == call_id {
            return true;
        }
        let call_ids = self.ctx.get_children_ids_by_type(stmt_id, "FunctionCall", true);
        call_ids.contains(&call_id)
    }

    fn serialize_contract(
        &self,
        c: &crate::ast::nodes::ContractDefinition,
        source_file: &str,
    ) -> serde_json::Value {
        let mut functions = Vec::new();
        let mut state_vars = Vec::new();
        let mut events = Vec::new();
        let mut errors = Vec::new();
        let mut modifiers = Vec::new();
        let mut structs = Vec::new();
        let mut enums = Vec::new();

        for &child_id in &c.children {
            match self.ctx.locate(child_id) {
                Some(ASTNode::FunctionDefinition(f)) => {
                    let params = self.get_param_list(f.parameters);
                    let return_params = self.get_param_list(f.return_parameters);
                    functions.push(serde_json::json!({
                        "id": f.base.id,
                        "name": if !f.name.is_empty() {
                        f.name.as_str()
                    } else if f.is_constructor {
                        "constructor"
                    } else {
                        match f.kind {
                            crate::ast::constants::FunctionKind::Receive => "receive",
                            crate::ast::constants::FunctionKind::Fallback => "fallback",
                            crate::ast::constants::FunctionKind::Constructor => "constructor",
                            _ => "",
                        }
                    },
                        "visibility": format!("{:?}", f.visibility),
                        "stateMutability": format!("{:?}", f.state_mutability),
                        "isConstructor": f.is_constructor,
                        "isVirtual": f.is_virtual,
                        "kind": format!("{:?}", f.kind),
                        "params": params,
                        "returnParams": return_params,
                        "hasBody": f.body.is_some(),
                    }));
                }
                Some(ASTNode::VariableDeclaration(vd)) if vd.state_variable => {
                    state_vars.push(serde_json::json!({
                        "id": vd.base.id,
                        "name": vd.name,
                        "typeString": vd.type_string,
                        "visibility": format!("{:?}", vd.visibility),
                        "constant": vd.constant,
                        "mutability": format!("{:?}", vd.mutability),
                    }));
                }
                Some(ASTNode::EventDefinition(e)) => {
                    events.push(serde_json::json!({
                        "id": e.base.id,
                        "name": e.name,
                        "anonymous": e.anonymous,
                    }));
                }
                Some(ASTNode::ErrorDefinition(e)) => {
                    errors.push(serde_json::json!({
                        "id": e.base.id,
                        "name": e.name,
                    }));
                }
                Some(ASTNode::ModifierDefinition(m)) => {
                    modifiers.push(serde_json::json!({
                        "id": m.base.id,
                        "name": m.name,
                    }));
                }
                Some(ASTNode::StructDefinition(s)) => {
                    let members: Vec<serde_json::Value> = s.members.iter().filter_map(|&mid| {
                        if let Some(ASTNode::VariableDeclaration(vd)) = self.ctx.locate(mid) {
                            Some(serde_json::json!({"name": vd.name, "typeString": vd.type_string}))
                        } else { None }
                    }).collect();
                    structs.push(serde_json::json!({
                        "id": s.base.id,
                        "name": s.name,
                        "members": members,
                    }));
                }
                Some(ASTNode::EnumDefinition(e)) => {
                    let members: Vec<String> = e.members.iter().filter_map(|&mid| {
                        if let Some(ASTNode::EnumValue(ev)) = self.ctx.locate(mid) {
                            Some(ev.name.clone())
                        } else { None }
                    }).collect();
                    enums.push(serde_json::json!({
                        "id": e.base.id,
                        "name": e.name,
                        "members": members,
                    }));
                }
                _ => {}
            }
        }

        let base_contracts: Vec<i64> = c.linearized_base_contracts.clone();

        serde_json::json!({
            "id": c.base.id,
            "name": c.name,
            "kind": format!("{:?}", c.kind),
            "isAbstract": c.is_abstract,
            "sourceFile": source_file,
            "baseContracts": base_contracts,
            "functions": functions,
            "stateVars": state_vars,
            "events": events,
            "errors": errors,
            "modifiers": modifiers,
            "structs": structs,
            "enums": enums,
        })
    }

    fn get_param_list(&self, param_list_id: NodeId) -> Vec<serde_json::Value> {
        match self.ctx.locate(param_list_id) {
            Some(ASTNode::ParameterList(pl)) => {
                pl.parameters.iter().filter_map(|&pid| {
                    if let Some(ASTNode::VariableDeclaration(vd)) = self.ctx.locate(pid) {
                        Some(serde_json::json!({
                            "name": vd.name,
                            "typeString": vd.type_string,
                        }))
                    } else { None }
                }).collect()
            }
            _ => Vec::new(),
        }
    }

    fn serialize_analysis_scoped(
        &self,
        results: &[FunctionAnalysis],
        call_graph: &CallGraph,
        global_ranges: &GlobalRanges,
        state_access: &crate::state_access::StateVarAccessMap,
        scope: &[NodeId],
    ) -> String {
        // Serialize function summaries without path details (lazy-loaded via getPathDetail)
        let functions: Vec<serde_json::Value> = results.iter().map(|r| {
            // Only include lightweight path summaries (no statements - those are loaded on demand)
            let paths: Vec<serde_json::Value> = r.paths.iter().enumerate().map(|(i, path)| {
                // Include arithChecks even in summary (lightweight, needed for sidebar risk dots + gutter)
                let arith_checks: Vec<serde_json::Value> = path.constraints.iter()
                    .filter_map(|c| {
                        if let crate::constraints::Constraint::CheckedArith { op_node, check, bound } = c {
                            let op_text = if self.ctx.contains(*op_node) {
                                let w = ASTWriter::new(Box::new(PrettyFormatter::default()), String::new());
                                w.write(*op_node, &self.ctx)
                            } else {
                                String::new()
                            };
                            Some(serde_json::json!({
                                "opNode": op_node,
                                "check": format!("{:?}", check),
                                "severity": arith_severity(check),
                                "bound": render_constraint_expr(bound, &self.ctx),
                                "opText": op_text,
                            }))
                        } else { None }
                    }).collect();

                serde_json::json!({
                    "index": i,
                    "exit": match path.exit {
                        PathExit::Return => "return",
                        PathExit::Revert => "revert",
                        PathExit::Truncated => "truncated",
                    },
                    "feasible": path.feasible,
                    "statements": [],
                    "arithChecks": arith_checks,
                    "inlinedCalls": path.inlined_calls.iter().map(|ic| {
                        serde_json::json!({
                            "callNode": ic.call_node,
                            "calleeId": ic.callee_function_id,
                            "calleeName": ic.callee_name,
                            "calleePaths": ic.callee_paths,
                            "feasiblePaths": ic.feasible_paths,
                        })
                    }).collect::<Vec<_>>(),
                    "constraintCount": path.constraints.len(),
                })
            }).collect();

            // Serialize findings
            let findings: Vec<serde_json::Value> = r.findings.iter().map(|finding| {
                match finding {
                    crate::analysis::Finding::Reentrancy(rf) => {
                        serde_json::json!({
                            "category": "reentrancy",
                            "severity": format!("{}", rf.severity),
                            "externalCall": rf.external_call,
                            "callKind": format!("{}", rf.call_kind),
                            "stateWritesAfter": rf.state_writes_after.iter().map(|(id, name)| {
                                serde_json::json!({"varId": id, "varName": name})
                            }).collect::<Vec<_>>(),
                            "stateReadsBefore": rf.state_reads_before.iter().map(|(id, name)| {
                                serde_json::json!({"varId": id, "varName": name})
                            }).collect::<Vec<_>>(),
                        })
                    }
                    crate::analysis::Finding::AccessControl(ac) => {
                        serde_json::json!({
                            "category": "access-control",
                            "severity": format!("{}", ac.severity),
                            "functionId": ac.function_id,
                            "functionName": ac.function_name,
                            "visibility": ac.visibility,
                            "stateMutations": ac.state_mutations,
                            "hasSenderCheck": ac.has_sender_check,
                            "rolePattern": ac.role_pattern,
                        })
                    }
                }
            }).collect();

            serde_json::json!({
                "functionId": r.function_id,
                "functionName": r.function_name,
                "contractName": r.contract_name,
                "intraPaths": r.intra_paths,
                "interPaths": r.inter_paths,
                "infeasiblePaths": r.infeasible_paths,
                "feasiblePaths": r.feasible_paths,
                "returnPaths": r.return_paths,
                "revertPaths": r.revert_paths,
                "paths": paths,
                "inlinedCallees": r.inlined_callees.iter().map(|(n, c)| {
                    serde_json::json!({"name": n, "paths": c})
                }).collect::<Vec<_>>(),
                "findings": findings,
            })
        }).collect();

        // Call graph (scoped to analyzed functions + 1-hop neighbors)
        let cg_json = serde_json::from_str::<serde_json::Value>(
            &self.serialize_call_graph_scoped(call_graph, Some(scope))
        ).unwrap_or(serde_json::json!(null));

        // Summaries
        let summaries: Vec<serde_json::Value> = global_ranges.summaries.iter().map(|(&func_id, summary)| {
            let func_name = self.resolve_func_name(func_id);
            let contract_name = self.resolve_func_contract(func_id);

            let param_ranges: Vec<serde_json::Value> = summary.param_ranges.iter().map(|(&idx, domain)| {
                serde_json::json!({
                    "paramIndex": idx,
                    "min": domain.min_bound(),
                    "max": domain.max_bound(),
                })
            }).collect();

            let state_writes: Vec<serde_json::Value> = summary.state_writes.iter().map(|(&var_id, domain)| {
                let var_name = self.resolve_var_name(var_id);
                serde_json::json!({
                    "varId": var_id,
                    "varName": var_name,
                    "min": domain.min_bound(),
                    "max": domain.max_bound(),
                })
            }).collect();

            serde_json::json!({
                "functionId": func_id,
                "functionName": func_name,
                "contractName": contract_name,
                "paramRanges": param_ranges,
                "returnRange": summary.return_range.as_ref().map(|d| {
                    serde_json::json!({"min": d.min_bound(), "max": d.max_bound()})
                }),
                "stateWrites": state_writes,
            })
        }).collect();

        // Global state ranges
        let global_state: Vec<serde_json::Value> = global_ranges.state_ranges.iter().map(|(&var_id, domain)| {
            let var_name = self.resolve_var_name(var_id);
            let contract_name = self.resolve_var_contract(var_id);
            let type_string = self.resolve_var_type(var_id);
            serde_json::json!({
                "varId": var_id,
                "varName": var_name,
                "contractName": contract_name,
                "typeString": type_string,
                "min": domain.min_bound(),
                "max": domain.max_bound(),
            })
        }).collect();

        // State var access
        let state_var_analysis: Vec<serde_json::Value> = state_access.vars.values().map(|info| {
            let readers: Vec<serde_json::Value> = info.readers.iter().map(|&fid| {
                serde_json::json!({
                    "funcId": fid,
                    "funcName": self.resolve_func_name(fid),
                    "contractName": self.resolve_func_contract(fid),
                })
            }).collect();
            let writers: Vec<serde_json::Value> = info.writers.iter().map(|&fid| {
                serde_json::json!({
                    "funcId": fid,
                    "funcName": self.resolve_func_name(fid),
                    "contractName": self.resolve_func_contract(fid),
                })
            }).collect();

            serde_json::json!({
                "varId": info.var_id,
                "varName": info.var_name,
                "typeString": info.type_string,
                "contractId": info.contract_id,
                "contractName": info.contract_name,
                "readers": readers,
                "writers": writers,
            })
        }).collect();

        let output = serde_json::json!({
            "functions": functions,
            "callGraph": cg_json,
            "summaries": summaries,
            "globalRanges": global_state,
            "stateVarAnalysis": state_var_analysis,
        });

        serde_json::to_string(&output).unwrap_or_else(|_| "{}".to_string())
    }

    fn serialize_call_graph(&self, cg: &CallGraph) -> String {
        self.serialize_call_graph_scoped(cg, None)
    }

    /// Serialize call graph scoped to a set of root functions + their direct callees/callers.
    /// If `scope` is None, serializes the full graph.
    fn serialize_call_graph_scoped(&self, cg: &CallGraph, scope: Option<&[NodeId]>) -> String {
        use std::collections::HashSet;

        // Build the set of function IDs to include
        let included: HashSet<NodeId> = if let Some(roots) = scope {
            let mut set: HashSet<NodeId> = roots.iter().copied().collect();
            // Add direct callees and callers (1 hop)
            for &fid in roots {
                for edge in cg.callees_of(fid) {
                    set.insert(edge.callee);
                }
                for &(_call_site, caller_func) in cg.callers_of(fid) {
                    set.insert(caller_func);
                }
            }
            set
        } else {
            cg.functions().iter().copied().collect()
        };

        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        let mut recursive = Vec::new();

        for &func_id in &included {
            let name = self.resolve_func_name(func_id);
            let contract = self.resolve_func_contract(func_id);
            nodes.push(serde_json::json!({
                "id": func_id,
                "name": name,
                "contractName": contract,
            }));

            if cg.is_recursive(func_id) {
                recursive.push(func_id);
            }

            for edge in cg.callees_of(func_id) {
                if edge.is_external {
                    // Always include external edges (callee is EXTERNAL_SENTINEL)
                    let ext_info = edge.external_info.as_ref();
                    edges.push(serde_json::json!({
                        "from": func_id,
                        "to": null,
                        "callSite": edge.call_site,
                        "isExternal": true,
                        "callKind": ext_info.map(|i| format!("{}", i.call_kind)),
                        "targetType": ext_info.map(|i| i.target_type.as_str()),
                        "memberName": ext_info.map(|i| i.member_name.as_str()),
                    }));
                } else if included.contains(&edge.callee) {
                    edges.push(serde_json::json!({
                        "from": func_id,
                        "to": edge.callee,
                        "callSite": edge.call_site,
                        "isExternal": false,
                    }));
                }
            }
        }

        serde_json::json!({
            "nodes": nodes,
            "edges": edges,
            "recursiveFunctions": recursive,
        }).to_string()
    }

    fn serialize_cfg(&self, cfg: &CFG) -> String {
        use crate::cfg::Terminator;

        let blocks: Vec<serde_json::Value> = cfg.blocks.iter().map(|block| {
            let stmts: Vec<String> = block.stmts.iter().map(|&stmt_id| {
                self.write_node(stmt_id)
            }).collect();

            let (terminator_type, terminator_detail) = match &block.terminator {
                Terminator::Goto(target) => ("goto", serde_json::json!({"target": target})),
                Terminator::Branch { condition, true_block, false_block } => {
                    ("branch", serde_json::json!({
                        "condition": self.write_node(*condition),
                        "trueBlock": true_block,
                        "falseBlock": false_block,
                    }))
                }
                Terminator::Return(expr) => ("return", serde_json::json!({"expr": expr.map(|e| self.write_node(e))})),
                Terminator::Revert(expr) => ("revert", serde_json::json!({"expr": expr.map(|e| self.write_node(e))})),
                Terminator::LoopBack(target) => ("loopBack", serde_json::json!({"target": target})),
                Terminator::LoopBreak(target) => ("loopBreak", serde_json::json!({"target": target})),
                Terminator::Unreachable => ("unreachable", serde_json::json!(null)),
            };

            serde_json::json!({
                "id": block.id,
                "stmts": stmts,
                "terminatorType": terminator_type,
                "terminator": terminator_detail,
            })
        }).collect();

        // Compute edges from terminators
        let mut edges = Vec::new();
        for block in &cfg.blocks {
            for succ in cfg.successors(block.id) {
                let label = match &block.terminator {
                    Terminator::Branch { true_block, .. } if succ == *true_block => "true",
                    Terminator::Branch { false_block, .. } if succ == *false_block => "false",
                    Terminator::LoopBack(_) => "loopBack",
                    Terminator::LoopBreak(_) => "loopBreak",
                    _ => "goto",
                };
                edges.push(serde_json::json!({
                    "from": block.id,
                    "to": succ,
                    "label": label,
                }));
            }
        }

        serde_json::json!({
            "functionId": cfg.function_id,
            "functionName": cfg.function_name,
            "blocks": blocks,
            "entry": cfg.entry,
            "exits": cfg.exits,
            "reverts": cfg.reverts,
            "edges": edges,
        }).to_string()
    }

    fn serialize_state_access(&self, access: &crate::state_access::StateVarAccessMap) -> String {
        let items: Vec<serde_json::Value> = access.vars.values().map(|info| {
            let readers: Vec<serde_json::Value> = info.readers.iter().map(|&fid| {
                serde_json::json!({
                    "funcId": fid,
                    "funcName": self.resolve_func_name(fid),
                    "contractName": self.resolve_func_contract(fid),
                })
            }).collect();
            let writers: Vec<serde_json::Value> = info.writers.iter().map(|&fid| {
                serde_json::json!({
                    "funcId": fid,
                    "funcName": self.resolve_func_name(fid),
                    "contractName": self.resolve_func_contract(fid),
                })
            }).collect();

            serde_json::json!({
                "varId": info.var_id,
                "varName": info.var_name,
                "typeString": info.type_string,
                "contractId": info.contract_id,
                "contractName": info.contract_name,
                "readers": readers,
                "writers": writers,
            })
        }).collect();

        serde_json::to_string(&items).unwrap_or_else(|_| "[]".to_string())
    }

    // ─── Environment Snapshot Helpers ────────────────────────────────────

    /// Diff an env snapshot against a previous one, returning only changed IntDomain variables.
    /// Values are serialized as strings (i128 overflows JS Number).
    fn diff_env_snapshot(
        &self,
        current: &HashMap<crate::constraints::VarRef, AbsValue>,
        prev: Option<&HashMap<crate::constraints::VarRef, AbsValue>>,
    ) -> serde_json::Value {
        let mut ranges = serde_json::Map::new();
        for (var_ref, val) in current {
            // Skip Builtin env vars (msg.sender, block.timestamp etc) — noise
            if matches!(var_ref, crate::constraints::VarRef::Builtin(_)) { continue; }

            let var_kind = match var_ref {
                crate::constraints::VarRef::StateVar(_) => "state",
                crate::constraints::VarRef::Local(_) => "local",
                crate::constraints::VarRef::Parameter(_, _) => "param",
                crate::constraints::VarRef::Builtin(_) => "builtin",
                _ => "other",
            };

            match val {
                AbsValue::IntDomain(domain) => {
                    let intervals = domain.intervals_as_pairs();
                    if intervals.is_empty() { continue; }
                    // Check if range changed from previous snapshot
                    let changed = match prev {
                        Some(prev_env) => match prev_env.get(var_ref) {
                            Some(AbsValue::IntDomain(prev_d)) => {
                                prev_d.min_bound() != domain.min_bound()
                                    || prev_d.max_bound() != domain.max_bound()
                                    || prev_d.intervals_as_pairs() != intervals
                            }
                            _ => true,
                        },
                        None => true,
                    };
                    if changed {
                        let name = render_var_ref(var_ref, &self.ctx);
                        let ivs: Vec<serde_json::Value> = intervals.iter().map(|(lo, hi)| {
                            serde_json::json!([lo.to_string(), hi.to_string()])
                        }).collect();
                        let excl = domain.exclusions_sorted();
                        let excl_strs: Vec<String> = excl.iter().map(|v| v.to_string()).collect();
                        let min = domain.min_bound().map(|v| v.to_string());
                        let max = domain.max_bound().map(|v| v.to_string());
                        ranges.insert(name, serde_json::json!({
                            "min": min,
                            "max": max,
                            "intervals": ivs,
                            "exclusions": excl_strs,
                            "kind": var_kind,
                        }));
                    }
                }
                AbsValue::Top => {
                    // Include Top values so local vars assigned from Havoc appear in the watch
                    let is_new = match prev {
                        Some(prev_env) => !prev_env.contains_key(var_ref),
                        None => true,
                    };
                    if is_new {
                        let name = render_var_ref(var_ref, &self.ctx);
                        ranges.insert(name, serde_json::json!({
                            "min": null,
                            "max": null,
                            "intervals": [],
                            "exclusions": [],
                            "kind": var_kind,
                        }));
                    }
                }
                _ => {}
            }
        }
        serde_json::Value::Object(ranges)
    }

    // ─── Name Resolution Helpers ─────────────────────────────────────────

    fn resolve_func_name(&self, func_id: NodeId) -> String {
        match self.ctx.locate(func_id) {
            Some(ASTNode::FunctionDefinition(f)) => {
                if f.name.is_empty() {
                    if f.is_constructor { "constructor".to_string() }
                    else { "<fallback>".to_string() }
                } else {
                    f.name.clone()
                }
            }
            _ => format!("fn#{}", func_id),
        }
    }

    fn resolve_func_contract(&self, func_id: NodeId) -> Option<String> {
        let parent_id = self.ctx.locate(func_id)?.parent_id()?;
        match self.ctx.locate(parent_id)? {
            ASTNode::ContractDefinition(c) => Some(c.name.clone()),
            _ => None,
        }
    }

    fn resolve_var_name(&self, var_id: NodeId) -> String {
        match self.ctx.locate(var_id) {
            Some(ASTNode::VariableDeclaration(vd)) => vd.name.clone(),
            _ => format!("var#{}", var_id),
        }
    }

    fn resolve_var_contract(&self, var_id: NodeId) -> Option<String> {
        let parent_id = self.ctx.locate(var_id)?.parent_id()?;
        match self.ctx.locate(parent_id)? {
            ASTNode::ContractDefinition(c) => Some(c.name.clone()),
            _ => None,
        }
    }

    fn resolve_var_type(&self, var_id: NodeId) -> String {
        match self.ctx.locate(var_id) {
            Some(ASTNode::VariableDeclaration(vd)) => vd.type_string.clone(),
            _ => "unknown".to_string(),
        }
    }
}

// ─── Config Parsing ──────────────────────────────────────────────────────────

#[cfg(feature = "wasm")]
fn parse_analysis_config(json_str: &str) -> Result<AnalysisConfig, JsError> {
    use crate::constraints::VarRef;
    use crate::paths::AbsValue;

    let v: serde_json::Value = serde_json::from_str(json_str)
        .map_err(|e| JsError::new(&format!("Invalid config JSON: {}", e)))?;

    let mut config = AnalysisConfig::default();

    if let Some(ver) = v.get("compilerVersion").and_then(|v| v.as_str()) {
        config.compiler_version = ver.to_string();
    }
    if let Some(n) = v.get("maxLoopIters").and_then(|v| v.as_u64()) {
        config.enumerator.loop_bound = n as usize;
    }
    if let Some(n) = v.get("maxPaths").and_then(|v| v.as_u64()) {
        config.enumerator.max_paths = n as usize;
    }
    if let Some(n) = v.get("maxInlineDepth").and_then(|v| v.as_u64()) {
        config.inliner.max_depth = n as usize;
    }
    if let Some(b) = v.get("inlineCalls").and_then(|v| v.as_bool()) {
        config.inline_calls = b;
    }
    if let Some(b) = v.get("checkFeasibility").and_then(|v| v.as_bool()) {
        config.check_feasibility = b;
    }
    if let Some(b) = v.get("includeExternal").and_then(|v| v.as_bool()) {
        config.include_external = b;
    }

    // Parse initial bounds: [{ nodeId, min, max, kind }]
    // kind: "stateVar" | "parameter" (with optional paramIndex)
    if let Some(bounds) = v.get("initialBounds").and_then(|v| v.as_array()) {
        for entry in bounds {
            let node_id: NodeId = match entry.get("nodeId").and_then(|v| v.as_i64()) {
                Some(id) => id,
                None => continue,
            };

            // Parse min/max as string (to handle large numbers) or number
            let min_val = parse_bound_value(entry.get("min")).unwrap_or(0);
            let max_val = parse_bound_value(entry.get("max")).unwrap_or(i128::MAX);

            let var_ref = match entry.get("kind").and_then(|v| v.as_str()) {
                Some("stateVar") => VarRef::StateVar(node_id),
                Some("parameter") => {
                    let idx = entry.get("paramIndex").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                    VarRef::Parameter(node_id, idx)
                }
                _ => VarRef::StateVar(node_id), // default to state var
            };

            if min_val == max_val {
                config.initial_env.insert(var_ref, AbsValue::int(min_val));
            } else {
                config.initial_env.insert(var_ref, AbsValue::int_range(min_val, max_val));
            }
        }
    }

    Ok(config)
}

/// Parse a bound value from JSON — supports both numbers and strings (for large values).
#[cfg(feature = "wasm")]
fn parse_bound_value(val: Option<&serde_json::Value>) -> Option<i128> {
    match val {
        Some(serde_json::Value::Number(n)) => {
            if let Some(i) = n.as_i64() {
                Some(i as i128)
            } else if let Some(f) = n.as_f64() {
                Some(f as i128)
            } else {
                None
            }
        }
        Some(serde_json::Value::String(s)) => s.parse::<i128>().ok(),
        _ => None,
    }
}

#[cfg(feature = "wasm")]
fn constraint_type(constraint: &Option<&crate::constraints::Constraint>) -> &'static str {
    match constraint {
        Some(crate::constraints::Constraint::Assert { .. }) => "assert",
        Some(crate::constraints::Constraint::AssertNot { .. }) => "assertNot",
        Some(crate::constraints::Constraint::Assign { .. }) => "assign",
        Some(crate::constraints::Constraint::Havoc { .. }) => "havoc",
        Some(crate::constraints::Constraint::CheckedArith { .. }) => "checked",
        Some(crate::constraints::Constraint::InternalCall { .. }) => "call",
        Some(crate::constraints::Constraint::ExternalCall { .. }) => "external_call",
        Some(crate::constraints::Constraint::Stmt(_)) => "stmt",
        None => "stmt",
    }
}

#[cfg(feature = "wasm")]
fn arith_severity(check: &ArithCheck) -> &'static str {
    match check {
        ArithCheck::Overflow | ArithCheck::Underflow => "high",
        ArithCheck::DivByZero | ArithCheck::ExpOverflow => "high",
        ArithCheck::DowncastTruncation => "medium",
        ArithCheck::DivisionTruncation | ArithCheck::RightShiftTruncation => "medium",
        ArithCheck::MulAfterDiv => "medium",
        ArithCheck::UncheckedReturn => "medium",
    }
}
