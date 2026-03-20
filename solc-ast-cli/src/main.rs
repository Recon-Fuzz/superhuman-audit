use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{self, Write};
use std::process;

use clap::{Parser, Subcommand};
use serde_json::{json, Value};

use solc_ast_rs::*;
use solc_ast_rs::analysis::{analyze_all, AnalysisConfig, Finding};
use solc_ast_rs::callgraph::CallGraph;
use solc_ast_rs::constraints::reentrancy::Severity;
use solc_ast_rs::state_access::{analyze_state_access, analyze_state_access_scoped};
use solc_ast_rs::ast::context::ASTContext;
use solc_ast_rs::ast::node_id::NodeId;
use solc_ast_rs::ast::nodes::ASTNode;
use solc_ast_rs::output::{format_analysis_text, format_path_statements};

// ─── CLI ─────────────────────────────────────────────────────────────────────

#[derive(Parser)]
#[command(name = "solc-ast", version, about = "Solidity AST analysis CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Quick overview: contracts, functions, state vars, inheritance
    Info {
        /// Build-info or standard-json file
        input: String,
        /// Filter to specific contract
        #[arg(short, long)]
        contract: Option<String>,
        /// Output format
        #[arg(short, long, default_value = "json")]
        format: OutputFormat,
    },
    /// Full analysis: CFG → paths → inlining → feasibility → security findings
    Analyze {
        /// Build-info or standard-json file
        input: String,
        /// Filter to specific contract
        #[arg(short, long)]
        contract: Option<String>,
        /// Filter to specific function (e.g. "borrow" or "Pool.borrow")
        #[arg(short, long)]
        function: Option<String>,
        /// Output format
        #[arg(long, default_value = "json")]
        format: OutputFormat,
        /// Include detailed path statements
        #[arg(long)]
        paths: bool,
        /// Only output security findings
        #[arg(long)]
        findings_only: bool,
    },
    /// Build and output call graph
    Callgraph {
        /// Build-info or standard-json file
        input: String,
        /// Filter to specific contract
        #[arg(short, long)]
        contract: Option<String>,
        /// Output format (json or dot)
        #[arg(short, long, default_value = "json")]
        format: GraphFormat,
    },
    /// State variable read/write analysis
    StateAccess {
        /// Build-info or standard-json file
        input: String,
        /// Filter to specific contract
        #[arg(short, long)]
        contract: Option<String>,
        /// Output format
        #[arg(short, long, default_value = "json")]
        format: OutputFormat,
    },
    /// Compute function selectors and event topics
    Selectors {
        /// Build-info or standard-json file
        input: String,
        /// Filter to specific contract
        #[arg(short, long)]
        contract: Option<String>,
    },
    /// Export as universal-auditor state.json (skip Discovery phase)
    Export {
        /// Build-info or standard-json file
        input: String,
        /// Filter to specific contract (required for scoped export)
        #[arg(short, long)]
        contract: Option<String>,
        /// Source files for the auditor (used in state.json inputFiles)
        #[arg(short, long)]
        source_files: Vec<String>,
        /// Output directory (writes state.json here)
        #[arg(short, long, default_value = "./recon-output")]
        output: String,
    },
}

#[derive(Clone, Debug, clap::ValueEnum)]
enum OutputFormat {
    Json,
    Text,
}

#[derive(Clone, Debug, clap::ValueEnum)]
enum GraphFormat {
    Json,
    Dot,
}

// ─── Main ────────────────────────────────────────────────────────────────────

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Info { input, contract, format } => cmd_info(&input, contract.as_deref(), &format),
        Commands::Analyze { input, contract, function, format, paths, findings_only } => {
            cmd_analyze(&input, contract.as_deref(), function.as_deref(), &format, paths, findings_only)
        }
        Commands::Callgraph { input, contract, format } => cmd_callgraph(&input, contract.as_deref(), &format),
        Commands::StateAccess { input, contract, format } => cmd_state_access(&input, contract.as_deref(), &format),
        Commands::Selectors { input, contract } => cmd_selectors(&input, contract.as_deref()),
        Commands::Export { input, contract, source_files, output } => {
            cmd_export(&input, contract.as_deref(), &source_files, &output)
        }
    }
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn load_ast(path: &str) -> (ASTContext, Vec<NodeId>) {
    let json_str = fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("Error reading {}: {}", path, e);
        process::exit(1);
    });
    let json: Value = serde_json::from_str(&json_str).unwrap_or_else(|e| {
        eprintln!("Error parsing JSON: {}", e);
        process::exit(1);
    });
    ASTReader::read(&json, None).unwrap_or_else(|e| {
        eprintln!("Error reading AST: {}", e);
        process::exit(1);
    })
}

fn write_json(value: &Value) {
    let out = io::stdout();
    let mut out = out.lock();
    serde_json::to_writer_pretty(&mut out, value).unwrap();
    writeln!(out).unwrap();
}

fn resolve_func_name(func: &solc_ast_rs::ast::nodes::FunctionDefinition) -> String {
    if func.name.is_empty() {
        if func.is_constructor {
            "constructor".to_string()
        } else {
            match func.kind {
                FunctionKind::Receive => "receive".to_string(),
                FunctionKind::Fallback => "fallback".to_string(),
                _ => "<unnamed>".to_string(),
            }
        }
    } else {
        func.name.clone()
    }
}

fn get_contract_ids(ctx: &ASTContext, contract_name: &str) -> HashSet<NodeId> {
    let mut ids = HashSet::new();
    for (&id, node) in ctx.iter() {
        if let ASTNode::ContractDefinition(c) = node {
            if c.name == contract_name {
                ids.insert(id);
            }
        }
    }
    ids
}

fn get_contract_function_ids(ctx: &ASTContext, contract_name: &str) -> HashSet<NodeId> {
    let mut func_ids = HashSet::new();
    for (&_id, node) in ctx.iter() {
        if let ASTNode::ContractDefinition(c) = node {
            if c.name == contract_name {
                for &child_id in &c.children {
                    if let Some(ASTNode::FunctionDefinition(_)) = ctx.locate(child_id) {
                        func_ids.insert(child_id);
                    }
                }
            }
        }
    }
    func_ids
}

fn severity_str(s: &Severity) -> &'static str {
    match s {
        Severity::Critical => "critical",
        Severity::High => "high",
        Severity::Medium => "medium",
        Severity::Low => "low",
    }
}

// ─── Commands ────────────────────────────────────────────────────────────────

fn cmd_info(input: &str, contract_filter: Option<&str>, format: &OutputFormat) {
    eprintln!("Loading {}...", input);
    let (ctx, _source_units) = load_ast(input);
    eprintln!("Loaded {} nodes", ctx.len());

    let mut contracts: Vec<Value> = Vec::new();

    for (&_id, node) in ctx.iter() {
        let c = match node {
            ASTNode::ContractDefinition(c) => c,
            _ => continue,
        };

        if let Some(filter) = contract_filter {
            if c.name != filter {
                continue;
            }
        }

        let mut functions: Vec<Value> = Vec::new();
        let mut state_vars: Vec<Value> = Vec::new();
        let mut events: Vec<Value> = Vec::new();
        let mut errors: Vec<Value> = Vec::new();

        for &child_id in &c.children {
            match ctx.locate(child_id) {
                Some(ASTNode::FunctionDefinition(f)) => {
                    let name = resolve_func_name(f);
                    functions.push(json!({
                        "id": child_id,
                        "name": name,
                        "visibility": format!("{:?}", f.visibility),
                        "stateMutability": format!("{:?}", f.state_mutability),
                        "kind": format!("{:?}", f.kind),
                        "isConstructor": f.is_constructor,
                        "hasBody": f.body.is_some(),
                        "modifiers": f.modifiers.iter().filter_map(|m| {
                            if let Some(ASTNode::ModifierInvocation(mi)) = ctx.locate(*m) {
                                // Resolve modifier name from the referenced node
                                match ctx.locate(mi.modifier_name) {
                                    Some(ASTNode::Identifier(ident)) => Some(ident.name.clone()),
                                    Some(ASTNode::IdentifierPath(ip)) => Some(ip.name.clone()),
                                    _ => Some(format!("#{}", mi.modifier_name)),
                                }
                            } else {
                                None
                            }
                        }).collect::<Vec<_>>(),
                    }));
                }
                Some(ASTNode::VariableDeclaration(vd)) if vd.state_variable => {
                    state_vars.push(json!({
                        "id": child_id,
                        "name": vd.name,
                        "type": vd.type_string,
                        "visibility": format!("{:?}", vd.visibility),
                        "mutability": format!("{:?}", vd.mutability),
                        "constant": vd.constant,
                    }));
                }
                Some(ASTNode::EventDefinition(e)) => {
                    events.push(json!({
                        "id": child_id,
                        "name": e.name,
                    }));
                }
                Some(ASTNode::ErrorDefinition(e)) => {
                    errors.push(json!({
                        "id": child_id,
                        "name": e.name,
                    }));
                }
                _ => {}
            }
        }

        let base_contracts: Vec<String> = c.linearized_base_contracts.iter()
            .filter_map(|&base_id| {
                if let Some(ASTNode::ContractDefinition(bc)) = ctx.locate(base_id) {
                    Some(bc.name.clone())
                } else {
                    None
                }
            })
            .collect();

        contracts.push(json!({
            "id": c.base.id,
            "name": c.name,
            "kind": format!("{:?}", c.kind),
            "abstract": c.is_abstract,
            "baseContracts": base_contracts,
            "functions": functions,
            "stateVariables": state_vars,
            "events": events,
            "errors": errors,
        }));
    }

    match format {
        OutputFormat::Json => {
            write_json(&json!({
                "nodeCount": ctx.len(),
                "contracts": contracts,
            }));
        }
        OutputFormat::Text => {
            println!("Loaded {} AST nodes\n", ctx.len());
            for c in &contracts {
                println!("━━━ {} ({}) ━━━", c["name"].as_str().unwrap(), c["kind"].as_str().unwrap());
                if let Some(bases) = c["baseContracts"].as_array() {
                    if bases.len() > 1 {
                        let names: Vec<&str> = bases.iter().filter_map(|b| b.as_str()).collect();
                        println!("  Inherits: {}", names.join(" → "));
                    }
                }
                println!();

                if let Some(vars) = c["stateVariables"].as_array() {
                    if !vars.is_empty() {
                        println!("  State Variables:");
                        for v in vars {
                            println!("    {} {} {}", v["type"].as_str().unwrap(), v["visibility"].as_str().unwrap(), v["name"].as_str().unwrap());
                        }
                        println!();
                    }
                }

                if let Some(funcs) = c["functions"].as_array() {
                    println!("  Functions:");
                    for f in funcs {
                        let mods = f["modifiers"].as_array()
                            .map(|m| m.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join(", "))
                            .unwrap_or_default();
                        let mod_str = if mods.is_empty() { String::new() } else { format!(" [{}]", mods) };
                        println!("    {} {} {}{}", f["visibility"].as_str().unwrap(), f["stateMutability"].as_str().unwrap(), f["name"].as_str().unwrap(), mod_str);
                    }
                    println!();
                }
            }
        }
    }
}

fn cmd_analyze(
    input: &str,
    contract_filter: Option<&str>,
    function_filter: Option<&str>,
    format: &OutputFormat,
    show_paths: bool,
    findings_only: bool,
) {
    eprintln!("Loading {}...", input);
    let (ctx, _) = load_ast(input);
    eprintln!("Loaded {} nodes", ctx.len());

    let config = AnalysisConfig::default();

    eprintln!("Running analysis...");
    let results = analyze_all(&ctx, &config, contract_filter, function_filter);
    eprintln!("Analyzed {} functions", results.len());

    if findings_only {
        let mut findings: Vec<Value> = Vec::new();
        for r in &results {
            for f in &r.findings {
                findings.push(finding_to_json(f, &r.function_name, r.contract_name.as_deref()));
            }
        }
        match format {
            OutputFormat::Json => write_json(&json!({ "findings": findings })),
            OutputFormat::Text => {
                if findings.is_empty() {
                    println!("No security findings.");
                } else {
                    for f in &findings {
                        println!("[{}] {}.{}: {}",
                            f["severity"].as_str().unwrap(),
                            f["contract"].as_str().unwrap_or("?"),
                            f["function"].as_str().unwrap(),
                            f["description"].as_str().unwrap(),
                        );
                    }
                }
            }
        }
        return;
    }

    match format {
        OutputFormat::Json => {
            let mut json_results: Vec<Value> = Vec::new();
            for r in &results {
                let mut entry = json!({
                    "functionId": r.function_id,
                    "functionName": r.function_name,
                    "contractName": r.contract_name,
                    "intraPaths": r.intra_paths,
                    "interPaths": r.inter_paths,
                    "infeasiblePaths": r.infeasible_paths,
                    "feasiblePaths": r.feasible_paths,
                    "returnPaths": r.return_paths,
                    "revertPaths": r.revert_paths,
                    "inlinedCallees": r.inlined_callees.iter().map(|(name, count)| {
                        json!({ "name": name, "paths": count })
                    }).collect::<Vec<_>>(),
                    "findings": r.findings.iter().map(|f| {
                        finding_to_json(f, &r.function_name, r.contract_name.as_deref())
                    }).collect::<Vec<_>>(),
                });

                if show_paths {
                    let path_stmts = format_path_statements(r, &ctx);
                    entry.as_object_mut().unwrap().insert("pathStatements".to_string(), json!(path_stmts));
                }

                json_results.push(entry);
            }

            let total_findings: usize = results.iter().map(|r| r.findings.len()).sum();
            write_json(&json!({
                "functionsAnalyzed": results.len(),
                "totalFindings": total_findings,
                "results": json_results,
            }));
        }
        OutputFormat::Text => {
            let text = format_analysis_text(&results);
            print!("{}", text);

            // Print findings summary
            let all_findings: Vec<_> = results.iter()
                .flat_map(|r| r.findings.iter().map(move |f| (f, &r.function_name, r.contract_name.as_deref())))
                .collect();

            if !all_findings.is_empty() {
                println!("\n━━━ Security Findings ━━━\n");
                for (f, func_name, contract_name) in &all_findings {
                    let qualified = contract_name.map(|c| format!("{}.{}", c, func_name)).unwrap_or(func_name.to_string());
                    match f {
                        Finding::Reentrancy(rf) => {
                            println!("[{}] {} — Reentrancy: {} state writes after external {}",
                                severity_str(&rf.severity), qualified,
                                rf.state_writes_after.len(), rf.call_kind);
                            for (_, name) in &rf.state_writes_after {
                                println!("    Write: {}", name);
                            }
                            for (_, name) in &rf.state_reads_before {
                                println!("    Stale read: {}", name);
                            }
                        }
                        Finding::AccessControl(ac) => {
                            println!("[{}] {} — Missing access control: {} mutates {} state vars",
                                severity_str(&ac.severity), qualified, ac.visibility, ac.state_mutations.len());
                            for m in &ac.state_mutations {
                                println!("    Mutates: {}", m);
                            }
                        }
                    }
                }
            }
        }
    }
}

fn finding_to_json(f: &Finding, func_name: &str, contract_name: Option<&str>) -> Value {
    match f {
        Finding::Reentrancy(rf) => json!({
            "category": "reentrancy",
            "severity": severity_str(&rf.severity),
            "function": func_name,
            "contract": contract_name,
            "callKind": format!("{}", rf.call_kind),
            "stateWritesAfter": rf.state_writes_after.iter().map(|(id, name)| json!({"id": id, "name": name})).collect::<Vec<_>>(),
            "staleReads": rf.state_reads_before.iter().map(|(id, name)| json!({"id": id, "name": name})).collect::<Vec<_>>(),
            "description": format!("Reentrancy: {} state write(s) after external {} call", rf.state_writes_after.len(), rf.call_kind),
        }),
        Finding::AccessControl(ac) => json!({
            "category": "access-control",
            "severity": severity_str(&ac.severity),
            "function": func_name,
            "contract": contract_name,
            "visibility": ac.visibility,
            "stateMutations": ac.state_mutations,
            "hasSenderCheck": ac.has_sender_check,
            "rolePattern": ac.role_pattern,
            "description": format!("Missing access control: {} {} mutates state without msg.sender check", ac.visibility, func_name),
        }),
    }
}

fn cmd_callgraph(input: &str, contract_filter: Option<&str>, format: &GraphFormat) {
    eprintln!("Loading {}...", input);
    let (ctx, _) = load_ast(input);
    eprintln!("Loaded {} nodes", ctx.len());

    let cg = if let Some(contract_name) = contract_filter {
        let func_ids = get_contract_function_ids(&ctx, contract_name);
        CallGraph::build_scoped(&ctx, Some(&func_ids))
    } else {
        CallGraph::build(&ctx)
    };

    match format {
        GraphFormat::Json => {
            let mut nodes: Vec<Value> = Vec::new();
            let mut edges: Vec<Value> = Vec::new();

            for &func_id in cg.functions() {
                let (name, contract) = match ctx.locate(func_id) {
                    Some(ASTNode::FunctionDefinition(f)) => {
                        let name = resolve_func_name(f);
                        let contract = f.base.parent.and_then(|pid| {
                            if let Some(ASTNode::ContractDefinition(c)) = ctx.locate(pid) {
                                Some(c.name.clone())
                            } else {
                                None
                            }
                        });
                        (name, contract)
                    }
                    _ => continue,
                };

                nodes.push(json!({
                    "id": func_id,
                    "name": name,
                    "contract": contract,
                    "qualified": contract.as_ref().map(|c| format!("{}.{}", c, name)).unwrap_or(name.clone()),
                }));

                for edge in cg.callees_of(func_id) {
                    let callee_name = if edge.is_external {
                        edge.external_info.as_ref()
                            .map(|e| format!("{}.{}", e.target_type, e.member_name))
                            .unwrap_or_else(|| "external".to_string())
                    } else {
                        match ctx.locate(edge.callee) {
                            Some(ASTNode::FunctionDefinition(f)) => resolve_func_name(f),
                            _ => format!("#{}", edge.callee),
                        }
                    };

                    edges.push(json!({
                        "from": func_id,
                        "to": edge.callee,
                        "calleeName": callee_name,
                        "isExternal": edge.is_external,
                        "callKind": edge.external_info.as_ref().map(|e| format!("{}", e.call_kind)),
                    }));
                }
            }

            write_json(&json!({
                "nodes": nodes,
                "edges": edges,
            }));
        }
        GraphFormat::Dot => {
            println!("digraph callgraph {{");
            println!("  rankdir=LR;");
            println!("  node [shape=box, fontname=\"monospace\"];");

            for &func_id in cg.functions() {
                let label = match ctx.locate(func_id) {
                    Some(ASTNode::FunctionDefinition(f)) => {
                        let name = resolve_func_name(f);
                        let contract = f.base.parent.and_then(|pid| {
                            if let Some(ASTNode::ContractDefinition(c)) = ctx.locate(pid) {
                                Some(c.name.clone())
                            } else {
                                None
                            }
                        });
                        contract.map(|c| format!("{}.{}", c, name)).unwrap_or(name)
                    }
                    _ => continue,
                };

                println!("  n{} [label=\"{}\"];", func_id, label);

                for edge in cg.callees_of(func_id) {
                    if edge.is_external {
                        let ext_label = edge.external_info.as_ref()
                            .map(|e| format!("{}.{}", e.target_type, e.member_name))
                            .unwrap_or_else(|| "external".to_string());
                        println!("  ext_{}_{}  [label=\"{}\", style=dashed, color=red];", func_id, edge.call_site, ext_label);
                        println!("  n{} -> ext_{}_{} [style=dashed, color=red];", func_id, func_id, edge.call_site);
                    } else {
                        println!("  n{} -> n{};", func_id, edge.callee);
                    }
                }
            }

            println!("}}");
        }
    }
}

fn cmd_state_access(input: &str, contract_filter: Option<&str>, format: &OutputFormat) {
    eprintln!("Loading {}...", input);
    let (ctx, _) = load_ast(input);
    eprintln!("Loaded {} nodes", ctx.len());

    let access_map = if let Some(contract_name) = contract_filter {
        let contract_ids = get_contract_ids(&ctx, contract_name);
        let func_ids = get_contract_function_ids(&ctx, contract_name);
        analyze_state_access_scoped(&ctx, Some(&contract_ids), Some(&func_ids))
    } else {
        analyze_state_access(&ctx)
    };

    let mut vars: Vec<Value> = Vec::new();

    for (_var_id, info) in &access_map.vars {
        let readers: Vec<String> = info.readers.iter().filter_map(|&fid| {
            if let Some(ASTNode::FunctionDefinition(f)) = ctx.locate(fid) {
                Some(resolve_func_name(f))
            } else {
                None
            }
        }).collect();

        let writers: Vec<String> = info.writers.iter().filter_map(|&fid| {
            if let Some(ASTNode::FunctionDefinition(f)) = ctx.locate(fid) {
                Some(resolve_func_name(f))
            } else {
                None
            }
        }).collect();

        vars.push(json!({
            "name": info.var_name,
            "type": info.type_string,
            "contract": info.contract_name,
            "readers": readers,
            "writers": writers,
            "readerCount": readers.len(),
            "writerCount": writers.len(),
            "shared": readers.len() > 0 && writers.len() > 0,
        }));
    }

    // Sort by name for stable output
    vars.sort_by(|a, b| a["name"].as_str().unwrap().cmp(b["name"].as_str().unwrap()));

    match format {
        OutputFormat::Json => {
            write_json(&json!({
                "stateVariables": vars,
            }));
        }
        OutputFormat::Text => {
            println!("State Variable Access Analysis\n");
            for v in &vars {
                let shared = if v["shared"].as_bool().unwrap() { " [SHARED]" } else { "" };
                println!("━━━ {}.{} ({}){}",
                    v["contract"].as_str().unwrap(),
                    v["name"].as_str().unwrap(),
                    v["type"].as_str().unwrap(),
                    shared,
                );
                if let Some(readers) = v["readers"].as_array() {
                    if !readers.is_empty() {
                        let names: Vec<&str> = readers.iter().filter_map(|r| r.as_str()).collect();
                        println!("  Readers: {}", names.join(", "));
                    }
                }
                if let Some(writers) = v["writers"].as_array() {
                    if !writers.is_empty() {
                        let names: Vec<&str> = writers.iter().filter_map(|w| w.as_str()).collect();
                        println!("  Writers: {}", names.join(", "));
                    }
                }
                println!();
            }
        }
    }
}

fn cmd_selectors(input: &str, contract_filter: Option<&str>) {
    eprintln!("Loading {}...", input);
    let (ctx, _) = load_ast(input);
    eprintln!("Loaded {} nodes", ctx.len());

    let mut selectors: Vec<Value> = Vec::new();

    for (&_id, node) in ctx.iter() {
        let c = match node {
            ASTNode::ContractDefinition(c) => c,
            _ => continue,
        };

        if let Some(filter) = contract_filter {
            if c.name != filter {
                continue;
            }
        }

        for &child_id in &c.children {
            match ctx.locate(child_id) {
                Some(ASTNode::FunctionDefinition(f)) => {
                    if f.visibility == FunctionVisibility::External || f.visibility == FunctionVisibility::Public {
                        if let Some(sel) = &f.selector {
                            let hex = format!("0x{}", sel.iter().map(|b| format!("{:02x}", b)).collect::<String>());
                            selectors.push(json!({
                                "contract": c.name,
                                "name": resolve_func_name(f),
                                "selector": hex,
                                "signature": f.signature,
                                "kind": "function",
                            }));
                        }
                    }
                }
                Some(ASTNode::EventDefinition(e)) => {
                    if let Some(topic) = &e.event_selector {
                        selectors.push(json!({
                            "contract": c.name,
                            "name": e.name,
                            "selector": topic,
                            "kind": "event",
                        }));
                    }
                }
                Some(ASTNode::ErrorDefinition(e)) => {
                    if let Some(sel) = &e.error_selector {
                        selectors.push(json!({
                            "contract": c.name,
                            "name": e.name,
                            "selector": sel,
                            "kind": "error",
                        }));
                    }
                }
                _ => {}
            }
        }
    }

    write_json(&json!({ "selectors": selectors }));
}

fn cmd_export(input: &str, contract_filter: Option<&str>, source_files: &[String], output_dir: &str) {
    eprintln!("Loading {}...", input);
    let (ctx, _) = load_ast(input);
    eprintln!("Loaded {} nodes", ctx.len());

    // Build structural analysis
    eprintln!("Building call graph...");
    let cg = CallGraph::build(&ctx);

    eprintln!("Analyzing state access...");
    let access_map = analyze_state_access(&ctx);

    eprintln!("Running analysis...");
    let config = AnalysisConfig::default();
    let results = analyze_all(&ctx, &config, contract_filter, None);
    eprintln!("Analyzed {} functions", results.len());

    // Build universal-auditor compatible state.json
    // This populates the Discovery phase output so the auditor can skip straight to Review

    // 1. Build function checklist
    let mut checklist: Vec<(String, Value)> = Vec::new();
    let mut call_graph_entries: Vec<(String, Vec<String>)> = Vec::new();

    // Map NodeId -> func_id string for cross-referencing
    let mut id_to_func_id: HashMap<NodeId, String> = HashMap::new();

    // First pass: register all functions
    for (&_node_id, node) in ctx.iter() {
        let c = match node {
            ASTNode::ContractDefinition(c) => c,
            _ => continue,
        };

        if let Some(filter) = contract_filter {
            if c.name != filter {
                continue;
            }
        }

        for &child_id in &c.children {
            if let Some(ASTNode::FunctionDefinition(f)) = ctx.locate(child_id) {
                let name = resolve_func_name(f);
                let func_id = format!("{}:{}", c.name, name);
                id_to_func_id.insert(child_id, func_id.clone());

                // Classify function kind
                let kind = classify_function_kind(f, &ctx);

                // Get source code via AST writer
                let code = solc_ast_rs::ASTWriter::new(
                    Box::new(solc_ast_rs::PrettyFormatter::new(4)),
                    "0.8.20".to_string(),
                ).write(child_id, &ctx);

                // Look up state access info
                let mut storage_reads: Vec<String> = Vec::new();
                let mut storage_writes: Vec<String> = Vec::new();
                for info in access_map.vars.values() {
                    if info.readers.contains(&child_id) {
                        storage_reads.push(info.var_name.clone());
                    }
                    if info.writers.contains(&child_id) {
                        storage_writes.push(info.var_name.clone());
                    }
                }

                let entry = json!({
                    "id": func_id,
                    "file": source_files.first().unwrap_or(&input.to_string()),
                    "name": name,
                    "startLine": 0,
                    "endLine": 0,
                    "status": "unvisited",
                    "kind": kind,
                    "resolvedValue": "",
                    "code": code,
                    "summary": "",
                    "concerns": [],
                    "callers": [],
                    "callees": [],
                    "crossRefNote": "",
                    "ragNote": "",
                    "notes": "",
                    "semanticClasses": [],
                    "storageReads": storage_reads,
                    "storageWrites": storage_writes,
                });

                checklist.push((func_id, entry));
            }
        }
    }

    // Second pass: build call graph with string IDs
    for (&func_node_id, func_id_str) in &id_to_func_id {
        let mut callees: Vec<String> = Vec::new();
        for edge in cg.callees_of(func_node_id) {
            if !edge.is_external {
                if let Some(callee_str) = id_to_func_id.get(&edge.callee) {
                    callees.push(callee_str.clone());
                }
            }
        }
        call_graph_entries.push((func_id_str.clone(), callees.clone()));

        // Update checklist entry with callees
        for (id, entry) in &mut checklist {
            if id == func_id_str {
                entry.as_object_mut().unwrap().insert("callees".to_string(), json!(callees));
            }
        }
    }

    // Update callers
    for (caller_id, callees) in &call_graph_entries {
        for callee_id in callees {
            for (id, entry) in &mut checklist {
                if id == callee_id {
                    let callers = entry["callers"].as_array_mut().unwrap();
                    if !callers.contains(&json!(caller_id)) {
                        callers.push(json!(caller_id));
                    }
                }
            }
        }
    }

    // 2. Build storage map
    let mut storage_vars: Vec<Value> = Vec::new();
    let mut reads_map: HashMap<String, Vec<String>> = HashMap::new();
    let mut writes_map: HashMap<String, Vec<String>> = HashMap::new();

    for info in access_map.vars.values() {
        storage_vars.push(json!({
            "name": info.var_name,
            "type": info.type_string,
            "mutability": "mutable",
        }));

        for &reader_id in &info.readers {
            if let Some(func_str) = id_to_func_id.get(&reader_id) {
                let func_name = func_str.split(':').last().unwrap_or(func_str);
                reads_map.entry(func_name.to_string())
                    .or_default()
                    .push(info.var_name.clone());
            }
        }

        for &writer_id in &info.writers {
            if let Some(func_str) = id_to_func_id.get(&writer_id) {
                let func_name = func_str.split(':').last().unwrap_or(func_str);
                writes_map.entry(func_name.to_string())
                    .or_default()
                    .push(info.var_name.clone());
            }
        }
    }

    let storage_map = json!({
        "vars": storage_vars,
        "reads": reads_map,
        "writes": writes_map,
    });

    // 3. Include pre-analyzed findings
    let mut findings: Vec<Value> = Vec::new();
    for r in &results {
        for f in &r.findings {
            let func_id = r.contract_name.as_ref()
                .map(|c| format!("{}:{}", c, r.function_name))
                .unwrap_or(r.function_name.clone());

            let (title, severity, description) = match f {
                Finding::Reentrancy(rf) => (
                    format!("Reentrancy in {}", r.function_name),
                    severity_str(&rf.severity),
                    format!(
                        "CEI violation: {} state write(s) after external {} call. Writes: {}",
                        rf.state_writes_after.len(),
                        rf.call_kind,
                        rf.state_writes_after.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>().join(", "),
                    ),
                ),
                Finding::AccessControl(ac) => (
                    format!("Missing access control in {}", r.function_name),
                    severity_str(&ac.severity),
                    format!(
                        "{} function {} mutates state ({}) without msg.sender check",
                        ac.visibility, r.function_name,
                        ac.state_mutations.join(", "),
                    ),
                ),
            };

            findings.push(json!({
                "id": format!("ast_finding_{}", findings.len()),
                "title": title,
                "severity": severity,
                "description": description,
                "functionId": func_id,
                "recommendation": "",
                "source": "review",
                "relatedFunctions": [],
                "relatedStorage": [],
                "semanticClasses": [],
            }));
        }
    }

    // 4. Assemble state.json
    let input_files: Vec<String> = if source_files.is_empty() {
        vec![input.to_string()]
    } else {
        source_files.to_vec()
    };

    let state = json!({
        "phase": "review",
        "checklist": checklist.iter().map(|(id, entry)| json!([id, entry])).collect::<Vec<_>>(),
        "findings": findings,
        "callGraph": call_graph_entries.iter().map(|(id, callees)| json!([id, callees])).collect::<Vec<_>>(),
        "inputFiles": input_files,
        "storageMap": storage_map,
        "traversalLog": [],
        "tentativeIssues": [],
    });

    // Write output
    fs::create_dir_all(output_dir).unwrap_or_else(|e| {
        eprintln!("Error creating output dir: {}", e);
        process::exit(1);
    });

    let state_path = format!("{}/state.json", output_dir);
    let state_str = serde_json::to_string_pretty(&state).unwrap();
    fs::write(&state_path, &state_str).unwrap_or_else(|e| {
        eprintln!("Error writing state.json: {}", e);
        process::exit(1);
    });

    eprintln!("Exported state.json to {}", state_path);
    eprintln!("  Functions: {}", checklist.len());
    eprintln!("  Call edges: {}", call_graph_entries.iter().map(|(_, c)| c.len()).sum::<usize>());
    eprintln!("  State variables: {}", storage_vars.len());
    eprintln!("  Pre-analyzed findings: {}", findings.len());
    eprintln!();
    eprintln!("Resume universal-auditor from Review phase:");
    eprintln!("  npx tsx src/index.ts <source-files> --resume --from review -o {}", output_dir);
}

/// Classify a function into universal-auditor function kinds.
fn classify_function_kind(
    func: &solc_ast_rs::ast::nodes::FunctionDefinition,
    ctx: &ASTContext,
) -> &'static str {
    // Pure functions with no parameters that return a constant → "constant"
    if func.state_mutability == FunctionStateMutability::Pure {
        if let Some(ASTNode::ParameterList(params)) = ctx.locate(func.parameters) {
            if params.parameters.is_empty() {
                return "constant";
            }
        }
    }

    // View functions that just read state (no logic) → "accessor"
    if func.state_mutability == FunctionStateMutability::View {
        // Simple heuristic: if the function body is just a return statement, it's an accessor
        if let Some(body_id) = func.body {
            let stmts = ctx.get_children_ids_by_type(body_id, "Return", false);
            let all_stmts = ctx.get_children_ids_by_type(body_id, "ExpressionStatement", false);
            // If only return statements and no expression statements, likely accessor
            if !stmts.is_empty() && all_stmts.is_empty() {
                return "accessor";
            }
        }
    }

    // Everything else is "logic"
    "logic"
}
