use solc_ast_rs::*;
use solc_ast_rs::output::format_analysis_text;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();

    let json_path = if args.len() > 1 {
        args[1].clone()
    } else {
        // Default to Morpho build-info
        "/Users/kn0t/Projects/recon-fuzzer/morpho/out/build-info/e1b30cd7f3602b43.json".into()
    };

    let contract_filter = args.get(2).map(|s| s.as_str());
    let entry_filter = args.get(3).map(|s| s.as_str());

    eprintln!("Loading {}...", json_path);
    let json_str = fs::read_to_string(&json_path).expect("Failed to read file");

    eprintln!("Parsing JSON ({:.1} MB)...", json_str.len() as f64 / 1_000_000.0);
    let json: serde_json::Value = serde_json::from_str(&json_str).expect("Invalid JSON");

    eprintln!("Reading AST...");
    let (ctx, source_units) = ASTReader::read(&json, None).expect("Failed to read AST");
    eprintln!("Loaded {} source units, {} nodes", source_units.len(), ctx.len());

    // List all contracts and their functions
    if contract_filter.is_none() && entry_filter.is_none() {
        eprintln!("\nContracts found:");
        for (&_id, node) in ctx.iter() {
            if let ASTNode::ContractDefinition(cd) = node {
                let func_count = cd.children.iter().filter(|&&child_id| {
                    matches!(ctx.locate(child_id), Some(ASTNode::FunctionDefinition(_)))
                }).count();
                eprintln!("  {} ({} functions)", cd.name, func_count);
            }
        }
        eprintln!("\nUsage: morpho_analysis <json> <contract> [Contract.function]");
        eprintln!("Example: morpho_analysis morpho.json Morpho Morpho.borrow");
        return;
    }

    eprintln!("Running analysis...");
    let config = AnalysisConfig {
        enumerator: solc_ast_rs::paths::EnumeratorConfig {
            max_paths: 500,
            loop_bound: 2,
        },
        inliner: solc_ast_rs::paths::InlinerConfig {
            max_depth: 10,
            max_paths: 2000,
            max_callee_paths: 500,
            loop_bound: 2,
        },
        inline_calls: true,
        check_feasibility: true,
        include_external: true,
        compiler_version: "0.8.20".to_string(),
    };

    let results = analyze_all(&ctx, &config, contract_filter, entry_filter);

    if results.is_empty() {
        eprintln!("No functions matched the filter.");
        return;
    }

    let text = format_analysis_text(&results);
    println!("{}", text);

    // Summary
    eprintln!("\n--- Summary ---");
    for r in &results {
        let name = if let Some(ref c) = r.contract_name {
            format!("{}.{}", c, r.function_name)
        } else {
            r.function_name.clone()
        };
        eprintln!(
            "{}: {} intra -> {} inter ({} infeasible) -> {} feasible ({} return, {} revert)",
            name, r.intra_paths, r.inter_paths, r.infeasible_paths,
            r.feasible_paths, r.return_paths, r.revert_paths
        );
    }
}