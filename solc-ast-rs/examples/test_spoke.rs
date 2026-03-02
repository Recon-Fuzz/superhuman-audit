use solc_ast_rs::*;
use solc_ast_rs::analysis::{analyze_function, AnalysisConfig};
use solc_ast_rs::cfg::build_all_cfgs;
use std::fs;
use std::time::Instant;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| {
        "/Users/kn0t/Projects/aave-v4-1/out/build-info/3faa28aac9033d33.json".into()
    });
    eprintln!("Loading...");
    let json_str = fs::read_to_string(&path).unwrap();
    let json: serde_json::Value = serde_json::from_str(&json_str).unwrap();
    let (ctx, _) = ASTReader::read(&json, None).unwrap();
    eprintln!("Loaded {} nodes", ctx.len());

    let cfg_map = build_all_cfgs(&ctx);
    let config = AnalysisConfig::default();

    eprintln!("Enumerator: loop_bound={}, max_paths={}", config.enumerator.loop_bound, config.enumerator.max_paths);
    eprintln!("Inliner: max_depth={}, max_paths={}, max_callee_paths={}\n",
        config.inliner.max_depth, config.inliner.max_paths, config.inliner.max_callee_paths);

    // Find Spoke functions
    let func_ids: Vec<(i64, String)> = ctx.iter()
        .filter_map(|(&_id, node)| {
            if let ast::nodes::ASTNode::ContractDefinition(c) = node {
                if c.name == "Spoke" { return Some(c.children.clone()); }
            }
            None
        })
        .flatten()
        .filter_map(|child_id| {
            if let Some(ast::nodes::ASTNode::FunctionDefinition(f)) = ctx.locate(child_id) {
                if f.body.is_some() && cfg_map.contains_key(&child_id) {
                    return Some((child_id, f.name.clone()));
                }
            }
            None
        })
        .collect();

    let mut total_paths = 0;
    let mut total_constraints = 0;
    let t_all = Instant::now();

    for (func_id, func_name) in &func_ids {
        let name = if func_name.is_empty() { "constructor" } else { func_name.as_str() };
        let t = Instant::now();
        match analyze_function(*func_id, &ctx, &cfg_map, &config) {
            Some(result) => {
                let constraints: usize = result.paths.iter().map(|p| p.constraints.len()).sum();
                total_paths += result.paths.len();
                total_constraints += constraints;
                if result.paths.len() > 20 || t.elapsed().as_millis() > 50 {
                    eprintln!("  {} — {} paths ({} feasible), {} constraints, {:?}",
                        name, result.paths.len(), result.feasible_paths, constraints, t.elapsed());
                }
            }
            None => {}
        }
    }

    eprintln!("\nTotal: {} functions, {} paths, {} constraints in {:?}",
        func_ids.len(), total_paths, total_constraints, t_all.elapsed());
}
