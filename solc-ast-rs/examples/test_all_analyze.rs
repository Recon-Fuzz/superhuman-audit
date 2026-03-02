use solc_ast_rs::*;
use solc_ast_rs::callgraph::CallGraph;
use solc_ast_rs::summaries::GlobalRanges;
use solc_ast_rs::state_access::analyze_state_access;
use solc_ast_rs::cfg::build_all_cfgs;
use std::fs;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| {
        "/Users/kn0t/Projects/aave-v4-1/out/build-info/3faa28aac9033d33.json".into()
    });
    eprintln!("Loading...");
    let json_str = fs::read_to_string(&path).unwrap();
    let json: serde_json::Value = serde_json::from_str(&json_str).unwrap();
    let (ctx, _) = ASTReader::read(&json, None).unwrap();
    eprintln!("Loaded {} nodes", ctx.len());

    let config = AnalysisConfig::default();
    
    eprintln!("Building CFGs...");
    let _cfg_map = build_all_cfgs(&ctx);
    
    eprintln!("Building call graph...");
    let _call_graph = CallGraph::build(&ctx);
    
    eprintln!("Running analyze_all...");
    let results = analyze_all(&ctx, &config, None, None);
    eprintln!("Got {} function results", results.len());
    
    let total_paths: usize = results.iter().map(|r| r.paths.len()).sum();
    eprintln!("Total paths: {}", total_paths);
    
    eprintln!("Building global ranges...");
    let function_paths: Vec<(i64, &[solc_ast_rs::paths::Path])> = results.iter()
        .map(|r| (r.function_id, r.paths.as_slice()))
        .collect();
    let _global_ranges = GlobalRanges::build(&function_paths);
    
    eprintln!("Building state access...");
    let _state_access = analyze_state_access(&ctx);
    
    eprintln!("All steps completed successfully!");
}
