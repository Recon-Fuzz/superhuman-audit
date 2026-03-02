//! # solc-ast-rs
//!
//! A Rust port of [solc-typed-ast](https://github.com/ConsenSys/solc-typed-ast) -
//! a normalized typed Solidity AST library with utilities to read and write ASTs
//! from Solc compiler JSON output.
//!
//! ## Key Features
//!
//! - **100% functional parity** with the TypeScript `solc-typed-ast` library
//! - **WASM-first**: Designed for compilation to WebAssembly for browser-based static analysis
//! - **First-class Yul nodes**: Unlike the TS version, Yul nodes share the same node system
//!   with full parent/children connectivity and cross-referencing
//! - **Efficient**: Arena-based node storage optimized for large build-info files (500MB+)
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use solc_ast_rs::ast::reader::ASTReader;
//! use serde_json::Value;
//!
//! let json: Value = serde_json::from_str(r#"{"sources": {}}"#).unwrap();
//! let (context, source_units) = ASTReader::read(&json, None).unwrap();
//! ```

pub mod ast;
pub mod misc;
pub mod types;
pub mod type_identifiers;
pub mod cfg;
pub mod constraints;
pub mod paths;
pub mod output;
pub mod callgraph;
#[allow(dead_code)]
pub mod summaries;
pub mod analysis;
pub mod state_access;
#[cfg(feature = "wasm")]
pub mod wasm;

// ─── Re-export key types at crate root ──────────────────────────────────────

// Core AST types
pub use ast::constants::*;
pub use ast::context::ASTContext;
pub use ast::handles::{NodeHandle, NodeRef};
pub use ast::node_id::{NodeId, BUILTIN_ID};
pub use ast::nodes::{ASTNode, NodeKind};

// Reader
pub use ast::reader::{ASTReader, FileMap, ReaderError};

// Writer
pub use ast::writer::{
    ASTWriter, PrettyFormatter, SourceFormatter, SourceMapping, SpacelessFormatter, SrcDesc,
    SrcRangeMap,
};

// Node factory
pub use ast::node_factory::ASTNodeFactory;

// Definitions & dispatch
pub use ast::definitions::{resolve_any, resolve_any_ext, resolve_any_single};
pub use ast::dispatch::{
    get_constructor, get_fallback_receive, resolve_by_name, resolve_by_name_ext,
    resolve_by_signature, resolve_callable, resolve_event, resolve_event_by_definition,
    resolve_in_contract,
};

// Postprocessing
pub use ast::postprocessing::{run_postprocessors, ASTPostprocessor};

// Type system
pub use types::{
    ABIEncoderVersion, TypeNode,
    // ABI utilities
    abi_type_to_canonical_name, encode_event_signature, encode_function_signature,
    event_topic, function_selector, get_abi_encoder_version, to_abi_encoded_type,
};
pub use types::infer::InferType;
pub use types::utils::{
    castable, implicitly_castable, get_fq_def_name, smallest_fitting_type_for_value,
};
pub use types::eval_const::{eval_constant_expr, is_constant};

// Type identifiers
pub use type_identifiers::{parse_type_identifier, TypeIdentifier};

// Misc: source location
pub use misc::SourceLocation;

// Misc: pretty printing
pub use misc::pp::{pp, pp_arr, pp_iter, pp_map, pp_set, pp_type, ASTNodeFormatter};

// Misc: source map parsing
pub use misc::srcmap::{parse_bytecode_source_mapping, DecodedSourceMapEntry, JumpType};

// CFG
pub use cfg::{build_all_cfgs, build_cfg, CFG, BasicBlock, BlockId, Terminator};

// Constraints
pub use constraints::{
    Constraint, ConstraintExpr, VarRef, BinOpKind, UnOpKind, ExternalCallKind,
    collect_statement_constraints, ast_expr_to_constraint, resolve_internal_callee, resolve_callee,
};

// Paths
pub use paths::{
    Path, PathExit, InlinedCallInfo,
    enumerate_paths, EnumeratorConfig,
    inline_paths, InlinerConfig,
    check_feasibility, filter_infeasible_paths,
};

// Call graph
pub use callgraph::{CallGraph, CallEdge, ExternalCallInfo, EXTERNAL_SENTINEL};

// Summaries & global ranges
pub use summaries::{FunctionSummary, GlobalRanges};
pub use paths::feasibility::{IntDomain, AbsValue};

// State access analysis
pub use state_access::{analyze_state_access, StateVarAccessInfo, StateVarAccessMap};

// Analysis
pub use analysis::{analyze_function, analyze_all, FunctionAnalysis, AnalysisConfig, Finding};

// Output
pub use output::{format_analysis_text, format_path_statements, render_path_statements, render_constraint_expr};
