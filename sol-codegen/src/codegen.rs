use std::collections::{HashMap, HashSet};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use solc_ast_rs::ast::context::ASTContext;
use solc_ast_rs::ast::nodes::*;
use solc_ast_rs::ast::node_id::NodeId;
use solc_ast_rs::FunctionStateMutability;
use crate::config::TranspileConfig;

/// Check if a Solidity type_string represents a memory struct type.
/// Only structs need `&mut` pass-by-reference in library functions because
/// struct field mutations must be visible to the caller.
/// Arrays/bytes/string use Yul-level pointer operations and work correctly by value.
fn is_memory_reference_type(type_string: &str) -> bool {
    type_string.trim().starts_with("struct ")
}

/// Derive a flat Rust module name from a Solidity source unit absolute path.
///
/// Example: `src/interfaces/IERC20.sol` → `src_interfaces_ierc20`
pub fn source_unit_mod_name(absolute_path: &str) -> String {
    let name = absolute_path
        .trim_end_matches(".sol")
        .replace(['/', '\\', '-', '.', ' ', '@'], "_")
        .to_lowercase();
    // Ensure it starts with a letter (prefix with `m_` if starts with digit)
    if name.starts_with(|c: char| c.is_ascii_digit()) {
        format!("m_{}", name)
    } else if name.is_empty() {
        "unknown_source".to_string()
    } else {
        name
    }
}

/// Derive a nested directory path and module name from a Solidity source path.
///
/// Example: `src/interfaces/IERC20.sol` → (`"src/interfaces"`, `"ierc20"`)
/// Example: `Morpho.sol` → (`""`, `"morpho"`)
pub fn source_unit_path(absolute_path: &str) -> (String, String) {
    let path = absolute_path.trim_end_matches(".sol");

    // Split into directory and filename
    let (dir, filename) = if let Some(pos) = path.rfind(|c: char| c == '/' || c == '\\') {
        (&path[..pos], &path[pos + 1..])
    } else {
        ("", path)
    };

    // Sanitize each path component
    let sanitize_component = |s: &str| -> String {
        let name = s
            .replace(['-', '.', ' ', '@'], "_")
            .to_lowercase();
        if name.starts_with(|c: char| c.is_ascii_digit()) {
            format!("m_{}", name)
        } else if name.is_empty() {
            "unknown".to_string()
        } else if name == "lib" || name == "main" || name == "mod" {
            // Avoid conflict with Rust special filenames
            format!("{}_", name)
        } else {
            name
        }
    };

    let dir_parts: Vec<String> = if dir.is_empty() {
        vec![]
    } else {
        dir.split(|c: char| c == '/' || c == '\\')
            .map(|s| sanitize_component(s))
            .collect()
    };

    let dir_path = dir_parts.join("/");
    let mod_name = sanitize_component(filename);

    (dir_path, mod_name)
}

fn build_crate_path_with_prefix(dir: &str, mod_name: &str, prefix: Option<&str>) -> TokenStream {
    let crate_ident = format_ident!("crate");
    let mut path = quote! { #crate_ident };
    if let Some(pfx) = prefix {
        for part in pfx.split('/') {
            if !part.is_empty() {
                let ident = format_ident!("{}", part);
                path = quote! { #path::#ident };
            }
        }
    }
    if !dir.is_empty() {
        for part in dir.split('/') {
            let ident = format_ident!("{}", part);
            path = quote! { #path::#ident };
        }
    }
    let mod_ident = format_ident!("{}", mod_name);
    quote! { #path::#mod_ident }
}

/// Entry for a using-for directive binding.
#[derive(Debug, Clone)]
pub struct UsingForEntry {
    /// The library or free-function's containing contract/library name.
    pub library_name: String,
    /// The function name to call.
    pub function_name: String,
    /// The FunctionDefinition node ID.
    pub function_id: NodeId,
}

/// Main code generation context.
pub struct CodegenCtx<'a> {
    pub ast: &'a ASTContext,
    pub config: TranspileConfig,
    /// Counter for generating unique temp variable names.
    pub temp_counter: usize,
    /// VariableDeclaration IDs that are state variables in the current contract.
    pub state_var_ids: HashSet<i64>,
    /// VariableDeclaration IDs in the current function scope (params + locals).
    pub local_scope_ids: HashSet<i64>,
    /// The current contract node ID (for resolving `self`).
    pub current_contract_id: Option<NodeId>,
    /// The current contract name.
    pub current_contract_name: Option<String>,
    /// Whether we are currently inside a library module (affects self vs direct calls).
    pub in_library: bool,
    /// using-for map: type_string -> list of library function bindings.
    /// A key of "*" means it applies to all types.
    pub using_for_map: HashMap<String, Vec<UsingForEntry>>,
    /// External Solidity variable names referenced in the current Yul assembly block.
    /// Used to generate .to_u256() / Value::uint() conversions at Yul boundaries.
    pub yul_external_vars: std::collections::HashSet<String>,
    /// Map of external Yul variable name → type info (e.g., "int256", "uint256").
    /// Used to generate correct Value type wrapping for signed vs unsigned integers.
    pub yul_external_var_types: std::collections::HashMap<String, String>,
    /// External Solidity variable names that are constants (need () call).
    pub yul_external_constants: std::collections::HashSet<String>,
    /// External Solidity variable names that are bytes/string type.
    /// These are marshaled into __mem as Value::uint(256, ptr) before the Yul block.
    pub yul_external_bytes_vars: std::collections::HashSet<String>,
    /// Bytes/string vars marshaled to __mem during ANY assembly block in the current function.
    /// Decoded at function return. Vec of (rust_ident_name, is_string).
    pub fn_marshaled_bytes_vars: Vec<(String, bool)>,
    /// Memory array params serialized to ctx.mem at function entry.
    /// These need to be deserialized from ctx.mem at return if the return value
    /// references one of these params. Vec of (rust_ident_name, element_type).
    pub fn_mem_array_params: Vec<(String, String)>,
    /// When > 0, we're inside a modifier body that has post-placeholder cleanup code.
    /// `return Ok(expr)` becomes `break '__mod_body Ok(expr)` to let cleanup run.
    pub modifier_body_depth: u32,
    /// Whether we are generating a constant expression (no ctx available).
    pub in_constant: bool,
    /// Set of already-emitted contract/struct/interface names (for deduplication).
    pub emitted_names: HashSet<String>,
    /// Map of function node ID → mangled name for overloaded functions.
    /// Only populated when two functions in the same contract have the same name
    /// but different parameter counts (Rust doesn't support overloading).
    pub overloaded_fn_names: HashMap<NodeId, String>,
    /// The "source" contract whose code we're currently generating.
    /// For most-derived functions, this equals current_contract_id.
    /// For mangled base functions, this is the base contract's ID.
    /// Used to correctly resolve `super` in base contract code.
    pub codegen_source_contract_id: Option<NodeId>,
    /// Map of function node ID → mangled method name.
    /// Populated for private base functions and overridden base functions.
    /// When a function call's referencedDeclaration matches a key here,
    /// the codegen uses the mangled name instead of the original.
    pub mangled_fn_names: HashMap<NodeId, String>,
    /// Map of state variable node ID → Rust field name.
    /// Used for private base vars that get mangled names (e.g., `__Base__secret`).
    pub state_var_field_names: HashMap<NodeId, String>,
    /// Map of storage reference local variables: node_id → StoragePath.
    /// When a local var has `storage` location, reads/writes go through the original storage location.
    pub storage_refs: HashMap<NodeId, crate::storage_ref::StoragePath>,
    /// Set of parameter NodeIds that are storage-located (`T storage` params).
    /// These are generated as `&mut Value` and assignments use `*param = val`.
    pub storage_param_ids: HashSet<i64>,
    /// Set of local variable NodeIds whose values are storage slot pointers
    /// (from functions like `_unsafeAccess` that return `T storage` via assembly `.slot`).
    /// Member access on these generates sload; member write generates sstore.
    pub storage_pointer_vars: HashSet<i64>,
    /// Map of storage pointer var decl ID → initializer expression NodeId.
    /// Used to generate write-back code when fields are modified on the local copy.
    pub storage_pointer_init_exprs: HashMap<NodeId, NodeId>,
    /// Detected ERC-7201 namespaces in the current contract.
    pub namespace_infos: Vec<crate::storage_ref::NamespaceInfo>,
    /// Map of namespace getter function ID → namespace field name.
    /// Used to rewrite getter bodies and inject write-backs.
    pub namespace_getter_ids: HashMap<NodeId, String>,
    /// Map of contract name → (creation_bytecode_hex, runtime_bytecode_hex).
    /// Populated from solc compiler output for type(C).creationCode/runtimeCode.
    pub bytecodes: HashMap<String, (String, String)>,
    /// Stack of loop kinds: 0 = while, 1 = for-loop, 2 = do-while.
    /// For-loops: `continue` → `break '__for_body_N` (skips rest of body, runs increment).
    /// Do-while: `continue` → `break '__dowhile_body_N` (skips rest of body, checks condition).
    /// While: `continue` → plain `continue;`.
    pub loop_kind_stack: Vec<u8>,
    /// Pending value expression for the next typed external call.
    /// Set by FunctionCallOptions handler when `{value: X}` is present,
    /// consumed by the typed external call codegen.
    pub pending_call_value: Option<proc_macro2::TokenStream>,
    /// Storage layout for the current contract (slot assignments for all state vars).
    pub storage_layout: Option<Vec<crate::storage_layout::SlotAssignment>>,
    /// Map of modifier parameter NodeId → renamed Rust identifier.
    /// Used to avoid shadowing function parameters when modifier params share the same name.
    pub modifier_var_renames: HashMap<NodeId, String>,
    /// Stack of Yul for-loop body labels. YulContinue emits `break 'label` to skip
    /// the rest of the body but still execute the post block.
    pub yul_for_labels: Vec<syn::Lifetime>,
    /// Counter for unique label IDs.
    pub label_counter: usize,
    /// Counter for unique coverage edge IDs.
    /// Each branch point allocates 2+ edge IDs (one per outgoing edge).
    pub next_edge_id: usize,
    /// True when generating code inside a `view` or `pure` function.
    /// Used to suppress storage write-backs for "using for" library calls,
    /// matching EVM `staticcall` semantics where view/pure cannot write storage.
    pub in_view_or_pure: bool,
}

impl<'a> CodegenCtx<'a> {
    pub fn new(ast: &'a ASTContext, config: TranspileConfig) -> Self {
        Self {
            ast,
            bytecodes: config.bytecodes.clone(),
            config,
            temp_counter: 0,
            state_var_ids: HashSet::new(),
            local_scope_ids: HashSet::new(),
            current_contract_id: None,
            current_contract_name: None,
            in_library: false,
            using_for_map: HashMap::new(),
            yul_external_vars: std::collections::HashSet::new(),
            yul_external_var_types: std::collections::HashMap::new(),
            modifier_body_depth: 0,
            yul_external_constants: std::collections::HashSet::new(),
            yul_external_bytes_vars: std::collections::HashSet::new(),
            fn_marshaled_bytes_vars: Vec::new(),
            fn_mem_array_params: Vec::new(),
            in_constant: false,
            emitted_names: HashSet::new(),
            overloaded_fn_names: HashMap::new(),
            codegen_source_contract_id: None,
            mangled_fn_names: HashMap::new(),
            state_var_field_names: HashMap::new(),
            storage_refs: HashMap::new(),
            storage_param_ids: HashSet::new(),
            storage_pointer_vars: HashSet::new(),
            storage_pointer_init_exprs: HashMap::new(),
            namespace_infos: Vec::new(),
            namespace_getter_ids: HashMap::new(),
            loop_kind_stack: Vec::new(),
            pending_call_value: None,
            storage_layout: None,
            modifier_var_renames: HashMap::new(),
            yul_for_labels: Vec::new(),
            label_counter: 0,
            next_edge_id: 0,
            in_view_or_pure: false,
        }
    }

    /// Generate a unique label ID for Yul for-loop body blocks.
    pub fn next_label_id(&mut self) -> usize {
        let id = self.label_counter;
        self.label_counter += 1;
        id
    }

    /// Allocate `count` consecutive coverage edge IDs.
    /// Returns the first ID in the allocated range.
    pub fn alloc_edge_ids(&mut self, count: usize) -> usize {
        let base = self.next_edge_id;
        self.next_edge_id += count;
        base
    }

    /// Generate a fresh temporary variable name.
    pub fn fresh_temp(&mut self, prefix: &str) -> proc_macro2::Ident {
        let n = self.temp_counter;
        self.temp_counter += 1;
        format_ident!("__{prefix}_{n}")
    }

    /// Enter a contract scope — populates state var IDs, using-for map, and namespace detection.
    pub fn enter_contract(&mut self, contract: &ContractDefinition) {
        self.current_contract_id = Some(contract.base.id);
        self.current_contract_name = Some(contract.name.clone());
        self.in_library = contract.kind == solc_ast_rs::ContractKind::Library;
        self.state_var_ids.clear();
        self.using_for_map.clear();
        self.namespace_infos.clear();
        self.namespace_getter_ids.clear();

        for &child_id in &contract.children {
            match self.ast.locate(child_id) {
                Some(ASTNode::VariableDeclaration(var)) => {
                    if var.state_variable {
                        self.state_var_ids.insert(child_id);
                    }
                }
                Some(ASTNode::UsingForDirective(ufd)) => {
                    self.process_using_for(ufd);
                }
                _ => {}
            }
        }

        // Detect ERC-7201 namespace getters
        let ns_infos = crate::storage_ref::detect_namespace_structs(self.ast, contract.base.id);
        for ns in &ns_infos {
            self.namespace_getter_ids.insert(ns.getter_func_id, ns.field_name.clone());
        }
        self.namespace_infos = ns_infos;

        // Compute storage layout for materialize/reconcile
        self.storage_layout = Some(crate::storage_layout::compute_layout(self.ast, contract.base.id));
    }

    /// Enter a contract scope with inheritance — walks linearized bases for all state vars + using-for.
    pub fn enter_contract_with_inheritance(&mut self, contract_id: NodeId) {
        let contract = match self.ast.locate(contract_id) {
            Some(ASTNode::ContractDefinition(c)) => c.clone(),
            _ => return,
        };
        self.current_contract_id = Some(contract.base.id);
        self.current_contract_name = Some(contract.name.clone());
        self.in_library = contract.kind == solc_ast_rs::ContractKind::Library;
        self.state_var_ids.clear();
        self.using_for_map.clear();
        self.namespace_infos.clear();
        self.namespace_getter_ids.clear();

        // Walk linearization in reverse (base-first) to collect all state vars and using-for
        for &base_id in contract.linearized_base_contracts.iter().rev() {
            if let Some(ASTNode::ContractDefinition(base)) = self.ast.locate(base_id) {
                let base = base.clone();
                for &child_id in &base.children {
                    match self.ast.locate(child_id) {
                        Some(ASTNode::VariableDeclaration(var)) => {
                            if var.state_variable {
                                self.state_var_ids.insert(child_id);
                            }
                        }
                        Some(ASTNode::UsingForDirective(ufd)) => {
                            let ufd = ufd.clone();
                            self.process_using_for(&ufd);
                        }
                        _ => {}
                    }
                }

                // Detect namespace getters in each base contract
                let ns_infos = crate::storage_ref::detect_namespace_structs(self.ast, base_id);
                for ns in &ns_infos {
                    self.namespace_getter_ids.insert(ns.getter_func_id, ns.field_name.clone());
                }
                self.namespace_infos.extend(ns_infos);
            }
        }

        // Compute storage layout for materialize/reconcile
        self.storage_layout = Some(crate::storage_layout::compute_layout(self.ast, contract_id));
    }

    /// Leave a contract scope.
    pub fn leave_contract(&mut self) {
        self.current_contract_id = None;
        self.current_contract_name = None;
        self.in_library = false;
        self.state_var_ids.clear();
        self.using_for_map.clear();
        self.overloaded_fn_names.clear();
        self.mangled_fn_names.clear();
        self.state_var_field_names.clear();
        self.storage_refs.clear();
        self.namespace_infos.clear();
        self.namespace_getter_ids.clear();
        self.storage_layout = None;
    }

    /// Resolve the Rust field name for a state variable node ID.
    /// Returns the mangled name if one exists, otherwise the default snake_case name.
    pub fn resolve_state_var_field_name(&self, node_id: NodeId, default_name: &str) -> String {
        if let Some(mangled) = self.state_var_field_names.get(&node_id) {
            mangled.clone()
        } else {
            crate::names::to_rust_field_name(default_name)
        }
    }

    /// Detect overloaded functions and register mangled names.
    /// Call this after entering a contract scope.
    /// Uses the resolved (most-derived) function list from inheritance resolution.
    pub fn detect_overloads(&mut self, contract_id: NodeId) {
        self.overloaded_fn_names.clear();
        // Collect most-derived function IDs across the full inheritance chain
        let functions = crate::inheritance::resolve_functions(self.ast, contract_id);
        let most_derived_ids: Vec<NodeId> = functions.iter()
            .filter(|f| f.is_most_derived)
            .map(|f| f.node_id)
            .collect();
        self.detect_overloads_in_children(&most_derived_ids);

        // Map overridden base function IDs to the most-derived function's mangled name.
        // When a call references a base function (e.g., Asserts.t node 53), we need to
        // resolve it to the most-derived version's name (e.g., t_266 from CryticAsserts).
        // Build signature → most-derived-mangled-name map from already-resolved overload names.
        let mut sig_to_mangled: HashMap<String, String> = HashMap::new();
        for f in functions.iter().filter(|f| f.is_most_derived) {
            if let Some(mangled) = self.overloaded_fn_names.get(&f.node_id) {
                if let Some(ASTNode::FunctionDefinition(fd)) = self.ast.locate(f.node_id) {
                    let sig = crate::inheritance::function_signature(self.ast, fd);
                    sig_to_mangled.insert(sig, mangled.clone());
                }
            }
        }
        // Now map non-most-derived (overridden) base function IDs to the same mangled name
        for f in functions.iter().filter(|f| !f.is_most_derived && !f.is_private_base) {
            if let Some(ASTNode::FunctionDefinition(fd)) = self.ast.locate(f.node_id) {
                let sig = crate::inheritance::function_signature(self.ast, fd);
                if let Some(mangled) = sig_to_mangled.get(&sig) {
                    self.overloaded_fn_names.insert(f.node_id, mangled.clone());
                }
            }
        }
    }

    /// Detect overloads among a set of child node IDs (functions).
    /// Shared by contract and interface codegen paths.
    pub fn detect_overloads_in_children(&mut self, children: &[NodeId]) {
        let names = resolve_overload_names(self.ast, children);
        for (fn_id, mangled) in names {
            self.overloaded_fn_names.insert(fn_id, mangled);
        }
    }

    /// Get the (possibly mangled) Rust function name for a function definition.
    pub fn resolve_fn_name(&self, fn_node_id: NodeId, base_name: &str) -> String {
        if let Some(mangled) = self.overloaded_fn_names.get(&fn_node_id) {
            mangled.clone()
        } else if let Some(mangled) = self.mangled_fn_names.get(&fn_node_id) {
            mangled.clone()
        } else {
            crate::names::to_rust_fn_name(base_name)
        }
    }

    /// Enter a function scope — populates local var IDs (params + body locals).
    pub fn enter_function(&mut self, func: &FunctionDefinition) {
        self.local_scope_ids.clear();
        self.in_view_or_pure = matches!(
            func.state_mutability,
            FunctionStateMutability::View | FunctionStateMutability::Pure
        );

        // Add parameter IDs
        if let Some(ASTNode::ParameterList(pl)) = self.ast.locate(func.parameters) {
            for &param_id in &pl.parameters {
                self.local_scope_ids.insert(param_id);
            }
        }

        // Add return parameter IDs
        if let Some(ASTNode::ParameterList(pl)) = self.ast.locate(func.return_parameters) {
            for &param_id in &pl.parameters {
                self.local_scope_ids.insert(param_id);
            }
        }

        // Walk the body to collect VariableDeclarationStatement declaration IDs
        if let Some(body_id) = func.body {
            self.collect_local_vars(body_id);
        }
    }

    /// Leave a function scope.
    pub fn leave_function(&mut self) {
        self.local_scope_ids.clear();
        self.in_view_or_pure = false;
        self.storage_refs.clear();
        self.storage_param_ids.clear();
        self.storage_pointer_vars.clear();
        self.storage_pointer_init_exprs.clear();
        self.fn_marshaled_bytes_vars.clear();
        self.fn_mem_array_params.clear();
    }

    /// Check if a variable's NodeId is a storage-located function parameter.
    /// These are generated as `&mut Value` and require dereference on assignment.
    pub fn is_storage_param(&self, ref_id: NodeId) -> bool {
        self.storage_param_ids.contains(&ref_id)
    }

    /// Check if a variable is a storage pointer (a slot number from assembly,
    /// e.g. from `_unsafeAccess` which returns `T storage` via `.slot` assignment).
    pub fn is_storage_pointer_var(&self, ref_id: NodeId) -> bool {
        self.storage_pointer_vars.contains(&ref_id)
    }

    /// Get which parameter indices of a callee function have `DataLocation::Storage`
    /// or (for library functions) `DataLocation::Memory` with reference types.
    /// Returns a set of 0-based indices. Used at call sites to generate
    /// clone-call-writeback patterns for storage-ref arguments.
    pub fn get_callee_storage_param_indices(&self, callee_func_id: NodeId) -> HashSet<usize> {
        let mut result = HashSet::new();
        if let Some(ASTNode::FunctionDefinition(fd)) = self.ast.locate(callee_func_id) {
            // Check if the callee is in a library
            let callee_in_library = if let Some(ASTNode::ContractDefinition(cd)) = self.ast.locate(fd.scope) {
                cd.kind == solc_ast_rs::ContractKind::Library
            } else {
                false
            };
            if let Some(ASTNode::ParameterList(pl)) = self.ast.locate(fd.parameters) {
                for (i, &param_id) in pl.parameters.iter().enumerate() {
                    if let Some(ASTNode::VariableDeclaration(var)) = self.ast.locate(param_id) {
                        let is_mut_ref = var.storage_location == solc_ast_rs::ast::constants::DataLocation::Storage
                            || (callee_in_library
                                && var.storage_location == solc_ast_rs::ast::constants::DataLocation::Memory
                                && is_memory_reference_type(&var.type_string));
                        if is_mut_ref {
                            result.insert(i);
                        }
                    }
                }
            }
        }
        result
    }

    /// Check if a variable reference is a storage ref.
    /// Returns the StoragePath if this variable is a storage pointer,
    /// enabling transparent read/write redirection to the actual storage location.
    pub fn get_storage_ref(&self, ref_id: NodeId) -> Option<&crate::storage_ref::StoragePath> {
        self.storage_refs.get(&ref_id)
    }

    /// Build the full canonical error signature from an ErrorDefinition node.
    /// Returns e.g. "InsufficientLiquidity(uint256)" by resolving parameter types
    /// from the ParameterList in the AST.
    pub fn build_error_signature(&self, error_def_id: NodeId) -> Option<String> {
        let ed = match self.ast.locate(error_def_id) {
            Some(ASTNode::ErrorDefinition(ed)) => ed,
            _ => return None,
        };
        // If the postprocessor already computed it, use that
        if let Some(ref sig) = ed.signature {
            return Some(sig.clone());
        }
        // Build from ParameterList
        let param_types = self.resolve_param_abi_types(ed.parameters);
        Some(format!("{}({})", ed.name, param_types.join(",")))
    }

    /// Resolve parameter types from a ParameterList into canonical ABI type strings.
    fn resolve_param_abi_types(&self, param_list_id: NodeId) -> Vec<String> {
        let param_list = match self.ast.locate(param_list_id) {
            Some(ASTNode::ParameterList(pl)) => pl,
            _ => return vec![],
        };
        param_list
            .parameters
            .iter()
            .filter_map(|&param_id| {
                if let Some(ASTNode::VariableDeclaration(vd)) = self.ast.locate(param_id) {
                    Some(type_string_to_abi_canonical(&vd.type_string))
                } else {
                    None
                }
            })
            .collect()
    }

    /// Recursively collect VariableDeclaration IDs from a block.
    fn collect_local_vars(&mut self, node_id: NodeId) {
        let node = match self.ast.locate(node_id) {
            Some(n) => n.clone(),
            None => return,
        };

        match &node {
            ASTNode::Block(b) => {
                for &stmt_id in &b.statements {
                    self.collect_local_vars(stmt_id);
                }
            }
            ASTNode::UncheckedBlock(b) => {
                for &stmt_id in &b.statements {
                    self.collect_local_vars(stmt_id);
                }
            }
            ASTNode::VariableDeclarationStatement(vds) => {
                for decl in &vds.declarations {
                    if let Some(decl_id) = decl {
                        self.local_scope_ids.insert(*decl_id);
                    }
                }
            }
            ASTNode::IfStatement(s) => {
                self.collect_local_vars(s.true_body);
                if let Some(fb) = s.false_body {
                    self.collect_local_vars(fb);
                }
            }
            ASTNode::WhileStatement(s) => {
                self.collect_local_vars(s.body);
            }
            ASTNode::DoWhileStatement(s) => {
                self.collect_local_vars(s.body);
            }
            ASTNode::ForStatement(s) => {
                if let Some(init) = s.initialization_expression {
                    self.collect_local_vars(init);
                }
                self.collect_local_vars(s.body);
            }
            ASTNode::TryStatement(s) => {
                for &clause_id in &s.clauses {
                    if let Some(ASTNode::TryCatchClause(clause)) = self.ast.locate(clause_id) {
                        let clause = clause.clone();
                        self.collect_local_vars(clause.block);
                    }
                }
            }
            _ => {}
        }
    }

    /// Check if a referenced_declaration ID is a state variable.
    pub fn is_state_var(&self, ref_id: i64) -> bool {
        self.state_var_ids.contains(&ref_id)
    }

    /// Get the storage slot number for a state variable, if known.
    pub fn get_state_var_slot(&self, ref_id: i64) -> Option<u64> {
        self.storage_layout.as_ref().and_then(|layout| {
            layout.iter().find(|s| s.var_id == ref_id).map(|s| s.slot)
        })
    }

    /// Check if a referenced_declaration ID is a local variable.
    pub fn is_local_var(&self, ref_id: i64) -> bool {
        self.local_scope_ids.contains(&ref_id)
    }

    /// Resolve a using-for binding for a given type_string and member name.
    pub fn resolve_using_for(&self, type_string: &str, member: &str) -> Option<&UsingForEntry> {
        self.resolve_using_for_with_args(type_string, member, None)
    }

    /// Resolve a using-for binding, optionally matching by argument count.
    /// `arg_count` is the number of VALUE arguments at the call site (including the self/target).
    pub fn resolve_using_for_with_args(&self, type_string: &str, member: &str, arg_count: Option<usize>) -> Option<&UsingForEntry> {
        let find_match = |entries: &[UsingForEntry]| -> Option<usize> {
            // If arg_count is specified, match by param count strictly
            if let Some(count) = arg_count {
                for (i, e) in entries.iter().enumerate() {
                    if e.function_name != member { continue; }
                    let param_count = if let Some(ASTNode::FunctionDefinition(fd)) = self.ast.locate(e.function_id) {
                        if let Some(ASTNode::ParameterList(pl)) = self.ast.locate(fd.parameters) {
                            pl.parameters.len()
                        } else { 0 }
                    } else { 0 };
                    if param_count == count {
                        return Some(i);
                    }
                }
                // No param count match — don't fall back to wrong overload
                return None;
            }
            // No arg_count specified — first name match
            entries.iter().position(|e| e.function_name == member)
        };

        // Try exact type match first
        if let Some(entries) = self.using_for_map.get(type_string) {
            if let Some(idx) = find_match(entries) {
                return Some(&entries[idx]);
            }
        }
        // Try normalized type match: strip "struct ", " memory", " storage ref", " storage", " calldata", " pointer"
        let normalized = type_string
            .trim_start_matches("struct ")
            .trim_start_matches("contract ")
            .trim_start_matches("enum ")
            .trim_end_matches(" ref")
            .trim_end_matches(" pointer")
            .trim_end_matches(" memory")
            .trim_end_matches(" storage")
            .trim_end_matches(" calldata");
        if normalized != type_string {
            if let Some(entries) = self.using_for_map.get(normalized) {
                if let Some(idx) = find_match(entries) {
                    return Some(&entries[idx]);
                }
            }
        }
        // Try short name (last component after '.') — handles "IHub.Asset" matching key "Asset"
        let short_name = normalized.rsplit('.').next().unwrap_or(normalized);
        if short_name != normalized {
            if let Some(entries) = self.using_for_map.get(short_name) {
                if let Some(idx) = find_match(entries) {
                    return Some(&entries[idx]);
                }
            }
        }
        // Try matching map keys that end with the short name (key "ContractName.Type" vs query "Type")
        if !normalized.contains('.') {
            for (key, entries) in &self.using_for_map {
                let key_short = key.rsplit('.').next().unwrap_or(key);
                if key_short == normalized {
                    if let Some(idx) = find_match(entries) {
                        return Some(&entries[idx]);
                    }
                }
            }
        }
        // Try wildcard
        if let Some(entries) = self.using_for_map.get("*") {
            if let Some(idx) = find_match(entries) {
                return Some(&entries[idx]);
            }
        }
        None
    }

    /// Process a UsingForDirective and add entries to the using_for_map.
    fn process_using_for(&mut self, ufd: &UsingForDirective) {
        // Determine the type name this applies to
        let type_key = if let Some(type_name_id) = ufd.type_name {
            self.resolve_type_name_string(type_name_id)
        } else {
            "*".to_string()
        };

        if let Some(lib_name_id) = ufd.library_name {
            // `using LibraryName for TypeName` — bind all library functions
            let lib_name = self.resolve_library_name(lib_name_id);
            if let Some(ASTNode::UserDefinedTypeName(udtn)) = self.ast.locate(lib_name_id) {
                let ref_id = udtn.referenced_declaration;
                if let Some(ASTNode::ContractDefinition(cd)) = self.ast.locate(ref_id) {
                    let cd = cd.clone();
                    for &child_id in &cd.children {
                        if let Some(ASTNode::FunctionDefinition(fd)) = self.ast.locate(child_id) {
                            let entry = UsingForEntry {
                                library_name: lib_name.clone(),
                                function_name: fd.name.clone(),
                                function_id: child_id,
                            };
                            self.using_for_map
                                .entry(type_key.clone())
                                .or_default()
                                .push(entry);
                        }
                    }
                }
            } else if let Some(ASTNode::IdentifierPath(ip)) = self.ast.locate(lib_name_id) {
                let ref_id = ip.referenced_declaration;
                if let Some(ASTNode::ContractDefinition(cd)) = self.ast.locate(ref_id) {
                    let cd = cd.clone();
                    for &child_id in &cd.children {
                        if let Some(ASTNode::FunctionDefinition(fd)) = self.ast.locate(child_id) {
                            let entry = UsingForEntry {
                                library_name: lib_name.clone(),
                                function_name: fd.name.clone(),
                                function_id: child_id,
                            };
                            self.using_for_map
                                .entry(type_key.clone())
                                .or_default()
                                .push(entry);
                        }
                    }
                }
            }
        }

        if let Some(ref func_list) = ufd.function_list {
            // `using { func1, func2 } for TypeName` — bind specific functions
            for entry in func_list {
                let entry_id = match entry {
                    UsingForFunctionEntry::Plain(id) => *id,
                    UsingForFunctionEntry::Operator(op) => op.definition,
                };
                if let Some(ASTNode::IdentifierPath(ip)) = self.ast.locate(entry_id) {
                    let func_name = ip.name.rsplit('.').next().unwrap_or(&ip.name).to_string();
                    let lib_name = if ip.name.contains('.') {
                        ip.name.rsplitn(2, '.').nth(1).unwrap_or("").to_string()
                    } else {
                        String::new()
                    };
                    let using_entry = UsingForEntry {
                        library_name: lib_name,
                        function_name: func_name,
                        function_id: ip.referenced_declaration,
                    };
                    self.using_for_map
                        .entry(type_key.clone())
                        .or_default()
                        .push(using_entry);
                }
            }
        }
    }

    /// Resolve a library name node to a string name.
    fn resolve_library_name(&self, node_id: NodeId) -> String {
        match self.ast.locate(node_id) {
            Some(ASTNode::UserDefinedTypeName(udtn)) => {
                udtn.name.clone().unwrap_or_default()
            }
            Some(ASTNode::IdentifierPath(ip)) => {
                ip.name.clone()
            }
            _ => String::new(),
        }
    }

    /// Resolve a type_name node to its type string for lookup.
    fn resolve_type_name_string(&self, node_id: NodeId) -> String {
        match self.ast.locate(node_id) {
            Some(ASTNode::ElementaryTypeName(etn)) => etn.name.clone(),
            Some(ASTNode::UserDefinedTypeName(udtn)) => {
                // Try name field first, then fall back to path (IdentifierPath) node
                if let Some(name) = &udtn.name {
                    if !name.is_empty() {
                        return name.clone();
                    }
                }
                // Solidity >= 0.8: name is in the pathNode (IdentifierPath child)
                if let Some(path_id) = udtn.path {
                    if let Some(ASTNode::IdentifierPath(ip)) = self.ast.locate(path_id) {
                        return ip.name.clone();
                    }
                }
                // Last resort: use the typeString
                udtn.type_base.type_string.clone()
            }
            Some(ASTNode::IdentifierPath(ip)) => ip.name.clone(),
            Some(ASTNode::ArrayTypeName(atn)) => {
                atn.type_base.type_string.clone()
            }
            _ => "*".to_string(),
        }
    }

    /// Generate the complete Rust source code from all source units.
    ///
    /// When a single source unit is present, output is flat (backward compatible).
    /// When multiple source units exist, each is wrapped in a `pub mod` block
    /// named after the source file path, with ImportDirective driving `use` statements.
    pub fn generate(&mut self) -> String {
        // Collect all source units
        let source_units: Vec<(NodeId, String)> = self.ast.iter()
            .filter_map(|(id, node)| {
                if let ASTNode::SourceUnit(su) = node {
                    Some((*id, su.absolute_path.clone()))
                } else {
                    None
                }
            })
            .collect();

        if source_units.len() <= 1 {
            // Single source unit: flat output (backward compatible with parity tests)
            let mut tokens = TokenStream::new();
            tokens.extend(self.generate_preamble());
            for (id, _) in &source_units {
                tokens.extend(self.codegen_source_unit(*id));
            }
            return tokens.to_string();
        }

        // Multiple source units: wrap each in a module
        let mut tokens = TokenStream::new();
        tokens.extend(self.generate_preamble());

        // Build source_unit_id → mod_name map
        let su_mod_map: HashMap<NodeId, String> = source_units.iter()
            .map(|(id, path)| (*id, source_unit_mod_name(path)))
            .collect();

        for (su_id, _path) in &source_units {
            let mod_name = &su_mod_map[su_id];
            let mod_ident = format_ident!("{}", mod_name);

            // Generate `use` statements from ImportDirective nodes
            let imports = self.codegen_import_uses(*su_id, &su_mod_map);

            // Generate source unit body
            let body = self.codegen_source_unit(*su_id);

            tokens.extend(quote! {
                pub mod #mod_ident {
                    use super::*;
                    #imports
                    #body
                }
            });
        }

        tokens.to_string()
    }

    /// Generate multi-file output: each source unit becomes a separate file
    /// in a nested directory structure matching the Solidity source layout.
    ///
    /// Returns a list of (relative_path, content) pairs.
    /// The first entry is always `lib.rs` with preamble and top-level `mod` declarations.
    /// Intermediate `mod.rs` files are auto-generated for each directory.
    ///
    /// For single-source-unit projects, output is flat (backward compatible).
    pub fn generate_files(&mut self) -> Vec<(String, String)> {
        let mut seen_paths: HashSet<String> = HashSet::new();
        let source_units: Vec<(NodeId, String)> = self.ast.iter()
            .filter_map(|(id, node)| {
                if let ASTNode::SourceUnit(su) = node {
                    // Apply source filter if configured
                    if let Some(ref filter) = self.config.source_filter {
                        if !filter.contains(id) {
                            return None;
                        }
                    }
                    // Deduplicate by absolute path (same SU can appear with different NodeIds)
                    if !seen_paths.insert(su.absolute_path.clone()) {
                        return None;
                    }
                    Some((*id, su.absolute_path.clone()))
                } else {
                    None
                }
            })
            .collect();

        // Single source unit: flat output (backward compat with parity tests)
        if source_units.len() <= 1 {
            return self.generate_files_flat(&source_units);
        }

        // Build path info for each source unit: (dir, mod_name)
        let mut su_path_map: HashMap<NodeId, (String, String)> = source_units.iter()
            .map(|(id, path)| (*id, source_unit_path(path)))
            .collect();

        // Collect excluded source units referenced via ImportDirective and generate stubs
        let included_su_ids: HashSet<NodeId> = source_units.iter().map(|(id, _)| *id).collect();
        let excluded_stubs = self.collect_excluded_deps(&included_su_ids);
        // Add excluded SU paths to su_path_map so import resolution works
        for (su_id, path) in &excluded_stubs {
            su_path_map.entry(*su_id).or_insert_with(|| source_unit_path(path));
        }

        let preamble = self.generate_preamble();
        let mut files: Vec<(String, String)> = Vec::new();

        // Collect all directory paths that need mod.rs files
        // Also track which modules exist at each directory level
        let mut dir_modules: HashMap<String, std::collections::BTreeSet<String>> = HashMap::new();

        // Helper closure to register a source unit's module path in dir_modules
        let mut register_su_path = |dir: &str, mod_name: &str| {
            dir_modules.entry(dir.to_string()).or_default().insert(mod_name.to_string());
            if !dir.is_empty() {
                let parts: Vec<&str> = dir.split('/').collect();
                for i in 0..parts.len() {
                    let parent = if i == 0 {
                        String::new()
                    } else {
                        parts[..i].join("/")
                    };
                    let child = parts[i].to_string();
                    dir_modules.entry(parent).or_default().insert(child);
                }
            }
        };

        for (su_id, _) in &source_units {
            let (dir, mod_name) = &su_path_map[su_id];
            register_su_path(dir, mod_name);
        }

        // Also register excluded stub source units in dir_modules
        for (su_id, _) in &excluded_stubs {
            if let Some((dir, mod_name)) = su_path_map.get(su_id) {
                register_su_path(dir, mod_name);
            }
        }

        // Generate lib.rs with top-level mod declarations
        let top_level_mods: Vec<TokenStream> = dir_modules
            .get("")
            .map(|mods| {
                mods.iter().map(|m| {
                    let mod_ident = format_ident!("{}", m);
                    quote! { pub mod #mod_ident; }
                }).collect()
            })
            .unwrap_or_default();

        // When a module_prefix is set (e.g., "contracts"), this lib.rs becomes
        // a mod.rs under that prefix. The real lib.rs (written by rt.rs) has all
        // the pub use re-exports, so we just need `use crate::*;` here.
        let lib_rs = if self.config.module_prefix.is_some() {
            quote! {
                use crate::*;
                #(#top_level_mods)*
            }
        } else {
            quote! {
                #preamble
                #(#top_level_mods)*
            }
        };
        files.push(("lib.rs".to_string(), lib_rs.to_string()));

        // Generate mod.rs files for each subdirectory
        for (dir, children) in &dir_modules {
            if dir.is_empty() {
                continue; // Top-level is handled in lib.rs
            }

            let mod_decls: Vec<TokenStream> = children.iter().map(|m| {
                let mod_ident = format_ident!("{}", m);
                quote! { pub mod #mod_ident; }
            }).collect();

            let mod_rs = quote! {
                #(#mod_decls)*
            };

            files.push((format!("{}/mod.rs", dir), mod_rs.to_string()));
        }

        // Generate each source unit file
        for (su_id, _path) in &source_units {
            let (dir, mod_name) = &su_path_map[su_id];
            let imports = self.codegen_import_uses_nested(*su_id, &su_path_map);
            let body = self.codegen_source_unit(*su_id);

            let file_content = quote! {
                use crate::*;
                #imports
                #body
            };

            let file_path = if dir.is_empty() {
                format!("{}.rs", mod_name)
            } else {
                format!("{}/{}.rs", dir, mod_name)
            };

            files.push((file_path, file_content.to_string()));
        }

        // Generate stub files for excluded dependencies
        for (su_id, _path) in &excluded_stubs {
            if let Some((dir, mod_name)) = su_path_map.get(su_id) {
                let stub_body = self.generate_stub_for_su(*su_id);
                let file_content = quote! {
                    use crate::*;
                    #stub_body
                };

                let file_path = if dir.is_empty() {
                    format!("{}.rs", mod_name)
                } else {
                    format!("{}/{}.rs", dir, mod_name)
                };

                files.push((file_path, file_content.to_string()));
            }
        }

        // Generate api.rs: flat re-export module for all *Api proxy types
        if self.config.emit_dispatch_table {
            let mut api_entries: Vec<(String, (String, String))> = Vec::new(); // (api_name, (dir, mod_name))

            // Scan all included source units for contracts that get proxies
            for (su_id, _) in source_units.iter().chain(excluded_stubs.iter()) {
                if let Some(ASTNode::SourceUnit(su)) = self.ast.locate(*su_id) {
                    let (dir, mod_name) = &su_path_map[su_id];

                    for &child_id in &su.children {
                        if let Some(ASTNode::ContractDefinition(contract)) = self.ast.locate(child_id) {
                            if contract.kind != solc_ast_rs::ContractKind::Interface
                                && contract.kind != solc_ast_rs::ContractKind::Library
                                && !contract.is_abstract
                            {
                                // Only generate Api re-export if the contract has
                                // public/external functions or public state variables.
                                // Contracts with only fallback/receive (no named functions)
                                // don't get an Api struct generated.
                                let has_dispatch_entries = contract.linearized_base_contracts.iter().any(|&base_id| {
                                    if let Some(ASTNode::ContractDefinition(base)) = self.ast.locate(base_id) {
                                        base.children.iter().any(|&cid| {
                                            match self.ast.locate(cid) {
                                                Some(ASTNode::FunctionDefinition(f)) => {
                                                    !f.is_constructor
                                                        && f.kind != solc_ast_rs::FunctionKind::Fallback
                                                        && f.kind != solc_ast_rs::FunctionKind::Receive
                                                        && (f.visibility == solc_ast_rs::FunctionVisibility::Public
                                                            || f.visibility == solc_ast_rs::FunctionVisibility::External)
                                                }
                                                Some(ASTNode::VariableDeclaration(v)) => {
                                                    v.state_variable && v.visibility == solc_ast_rs::StateVariableVisibility::Public
                                                }
                                                _ => false,
                                            }
                                        })
                                    } else {
                                        false
                                    }
                                });

                                if has_dispatch_entries {
                                    let api_name = format!("{}Api", crate::names::to_rust_struct_name(&contract.name));
                                    api_entries.push((api_name, (dir.clone(), mod_name.clone())));
                                }
                            }
                        }
                    }
                }
            }

            if !api_entries.is_empty() {
                // Handle name conflicts: when multiple source files export the same Api name,
                // prefer the one whose module name matches (e.g., testownable2step.rs for TestOwnable2StepApi).
                // Group entries by api_name to detect conflicts.
                let mut by_name: HashMap<String, Vec<usize>> = HashMap::new();
                for (i, (api_name, _)) in api_entries.iter().enumerate() {
                    by_name.entry(api_name.clone()).or_default().push(i);
                }
                // For each group with conflicts, determine which index gets the bare name.
                let mut bare_winner: HashMap<String, usize> = HashMap::new();
                for (api_name, indices) in &by_name {
                    if indices.len() == 1 {
                        bare_winner.insert(api_name.clone(), indices[0]);
                    } else {
                        // Prefer the entry whose module name matches the contract name (strip "Api" suffix, lowercase).
                        let contract_lower = api_name.strip_suffix("Api").unwrap_or(api_name).to_lowercase();
                        let best = indices.iter().find(|&&i| {
                            let (_, mod_name) = &api_entries[i].1;
                            mod_name == &contract_lower
                        }).copied().unwrap_or(indices[0]);
                        bare_winner.insert(api_name.clone(), best);
                    }
                }

                let mut name_counts: HashMap<String, usize> = HashMap::new();
                let mut reexports: Vec<TokenStream> = Vec::new();

                for (i, (api_name, (dir, mod_name))) in api_entries.iter().enumerate() {
                    let mod_path = build_crate_path_with_prefix(dir, mod_name, self.config.module_prefix.as_deref());
                    let original_ident = format_ident!("{}", api_name);

                    if bare_winner.get(api_name) == Some(&i) {
                        reexports.push(quote! {
                            pub use #mod_path::#original_ident;
                        });
                    } else {
                        let count = name_counts.entry(api_name.clone()).or_insert(1);
                        *count += 1;
                        let alias = format_ident!("{}_{}", api_name, count);
                        reexports.push(quote! {
                            pub use #mod_path::#original_ident as #alias;
                        });
                    }
                }

                let api_rs = quote! {
                    #(#reexports)*
                };
                files.push(("api.rs".to_string(), api_rs.to_string()));

                // Patch lib.rs to include `pub mod api;`
                if let Some(lib_entry) = files.iter_mut().find(|(p, _)| p == "lib.rs") {
                    let lib_content = &lib_entry.1;
                    lib_entry.1 = format!("{}\npub mod api;\n", lib_content);
                }
            }
        }

        // Generate errors.rs: deduplicated custom error definitions with selectors
        {
            let errors_rs = self.generate_errors_file();
            if !errors_rs.is_empty() {
                files.push(("errors.rs".to_string(), errors_rs));
                // Patch lib.rs to include `pub mod errors;`
                if let Some(lib_entry) = files.iter_mut().find(|(p, _)| p == "lib.rs") {
                    lib_entry.1 = format!("{}\npub mod errors;\n", lib_entry.1);
                }
            }
        }

        files
    }

    /// Generate an `errors.rs` file containing all custom error definitions in the project,
    /// deduplicated by signature. Each error gets a const with its 4-byte selector and
    /// a doc comment showing the full Solidity signature.
    fn generate_errors_file(&self) -> String {
        use std::collections::BTreeMap;

        // Collect all ErrorDefinition nodes, deduplicate by signature
        // Key: signature string (e.g. "InsufficientBalance(uint256,uint256)")
        // Value: (name, selector_hex, param_types_vec)
        let mut errors: BTreeMap<String, (String, String, Vec<String>)> = BTreeMap::new();

        for (_id, node) in self.ast.iter() {
            if let ASTNode::ErrorDefinition(err) = node {
                // Build the signature from parameter types
                let param_types: Vec<String> = if let Some(ASTNode::ParameterList(pl)) = self.ast.locate(err.parameters) {
                    pl.parameters.iter().filter_map(|&pid| {
                        if let Some(ASTNode::VariableDeclaration(var)) = self.ast.locate(pid) {
                            // Use the canonical type string for ABI encoding
                            let ty = var.type_string.clone();
                            // Strip "struct X." prefix for struct types — use tuple form
                            // For simple types, use as-is
                            Some(Self::abi_type_from_type_string(&ty))
                        } else {
                            None
                        }
                    }).collect()
                } else {
                    vec![]
                };

                let sig = format!("{}({})", err.name, param_types.join(","));

                // Compute selector via keccak256
                let hash = alloy_primitives::keccak256(sig.as_bytes());
                let selector_hex = format!("{:02x}{:02x}{:02x}{:02x}",
                    hash[0], hash[1], hash[2], hash[3]);

                errors.entry(sig.clone()).or_insert_with(|| {
                    (err.name.clone(), selector_hex, param_types)
                });
            }
        }

        if errors.is_empty() {
            return String::new();
        }

        // Generate the file content
        let mut lines = Vec::new();
        lines.push("//! Auto-generated custom error definitions.".to_string());
        lines.push("//! Contains all custom errors from the Solidity project, deduplicated by signature.".to_string());
        lines.push(String::new());

        // Built-in Error(string) support
        lines.push("use recon_transpile::ctx::RevertMatcher;".to_string());
        lines.push(String::new());
        lines.push("/// `Error(string)` selector — matches Solidity `require(cond, \"message\")` reverts.".to_string());
        lines.push("pub const ERROR: [u8; 4] = [0x08, 0xc3, 0x79, 0xa0];".to_string());
        lines.push(String::new());
        lines.push("/// Match a specific `Error(string)` revert message.".to_string());
        lines.push("/// Use in `allowed_reverts`: `errors::error(\"message\")` matches only that string.".to_string());
        lines.push("pub fn error(msg: &str) -> RevertMatcher {".to_string());
        lines.push("    RevertMatcher::ErrorString(Some(msg.to_string()))".to_string());
        lines.push("}".to_string());
        lines.push(String::new());
        lines.push("/// Match any `Error(string)` revert (regardless of message).".to_string());
        lines.push("pub fn error_any() -> RevertMatcher {".to_string());
        lines.push("    RevertMatcher::ErrorString(None)".to_string());
        lines.push("}".to_string());
        lines.push(String::new());

        for (sig, (name, selector, _param_types)) in &errors {
            lines.push(format!("/// `{}`", sig));
            lines.push(format!("pub const {}: [u8; 4] = [0x{}, 0x{}, 0x{}, 0x{}];",
                Self::error_const_name(name, &errors, sig),
                &selector[0..2], &selector[2..4], &selector[4..6], &selector[6..8],
            ));
            lines.push(String::new());
        }

        // Also generate a lookup function
        lines.push("/// Look up an error name by its 4-byte selector.".to_string());
        lines.push("pub fn error_name(selector: [u8; 4]) -> Option<&'static str> {".to_string());
        lines.push("    match selector {".to_string());
        for (sig, (name, _selector, _param_types)) in &errors {
            let const_name = Self::error_const_name(name, &errors, sig);
            lines.push(format!("        {} => Some(\"{}\"),", const_name, sig));
        }
        lines.push("        _ => None,".to_string());
        lines.push("    }".to_string());
        lines.push("}".to_string());

        lines.join("\n")
    }

    /// Convert a Solidity type_string to ABI-canonical form for error signature.
    fn abi_type_from_type_string(type_str: &str) -> String {
        let s = type_str.trim();
        // Strip storage/memory/calldata location qualifiers
        let s = s.replace(" storage", "").replace(" memory", "").replace(" calldata", "");
        let s = s.trim();
        // Strip "struct X.Y" prefix → just the inner type
        if let Some(rest) = s.strip_prefix("struct ") {
            // For struct types in error signatures, solc uses the tuple form
            // but we don't have easy access to the struct fields here.
            // Use the raw type identifier which is already in ABI form in error_selector.
            // Fallback: just use the struct name (won't match ABI, but useful for display)
            return rest.split_whitespace().next().unwrap_or(rest).to_string();
        }
        // Handle contract types → address
        if s.starts_with("contract ") || s.starts_with("interface ") {
            return "address".to_string();
        }
        // Handle enum types → uint8
        if s.starts_with("enum ") {
            return "uint8".to_string();
        }
        s.to_string()
    }

    /// Generate a unique const name for an error. If multiple errors share the same name
    /// (different signatures), disambiguate with a suffix.
    fn error_const_name(name: &str, all_errors: &std::collections::BTreeMap<String, (String, String, Vec<String>)>, sig: &str) -> String {
        // Count how many errors share this name
        let same_name_count = all_errors.values().filter(|(n, _, _)| n == name).count();
        let const_base = heck::ToShoutySnakeCase::to_shouty_snake_case(name);
        if same_name_count <= 1 {
            const_base
        } else {
            // Disambiguate by appending param count
            let param_count = sig.split(',').count();
            format!("{}_{}", const_base, param_count)
        }
    }

    /// Collect excluded source units referenced via ImportDirective from included SUs.
    /// Returns a list of (su_id, absolute_path) for excluded SUs that need stubs.
    /// Follows ImportDirective chains transitively (excluded SU A imports excluded SU B).
    fn collect_excluded_deps(&self, included_su_ids: &HashSet<NodeId>) -> Vec<(NodeId, String)> {
        let mut excluded_deps: HashMap<NodeId, String> = HashMap::new();
        let mut queue: Vec<NodeId> = Vec::new();

        // Seed: find all excluded SUs directly imported by included SUs
        for &su_id in included_su_ids {
            if let Some(ASTNode::SourceUnit(su)) = self.ast.locate(su_id) {
                for &child_id in &su.children {
                    if let Some(ASTNode::ImportDirective(imp)) = self.ast.locate(child_id) {
                        let imported_su_id = imp.source_unit;
                        if !included_su_ids.contains(&imported_su_id) && !excluded_deps.contains_key(&imported_su_id) {
                            if let Some(ASTNode::SourceUnit(imported_su)) = self.ast.locate(imported_su_id) {
                                excluded_deps.insert(imported_su_id, imported_su.absolute_path.clone());
                                queue.push(imported_su_id);
                            }
                        }
                    }
                }
            }
        }

        // Transitive: follow ImportDirectives in excluded SUs
        while let Some(su_id) = queue.pop() {
            if let Some(ASTNode::SourceUnit(su)) = self.ast.locate(su_id) {
                for &child_id in &su.children {
                    if let Some(ASTNode::ImportDirective(imp)) = self.ast.locate(child_id) {
                        let imported_su_id = imp.source_unit;
                        if !included_su_ids.contains(&imported_su_id) && !excluded_deps.contains_key(&imported_su_id) {
                            if let Some(ASTNode::SourceUnit(imported_su)) = self.ast.locate(imported_su_id) {
                                excluded_deps.insert(imported_su_id, imported_su.absolute_path.clone());
                                queue.push(imported_su_id);
                            }
                        }
                    }
                }
            }
        }

        excluded_deps.into_iter().collect()
    }

    /// Generate stub code for an excluded source unit.
    /// Produces minimal struct + impl blocks that define the same public names
    /// with trivial implementations (Value::Default returns).
    fn generate_stub_for_su(&self, su_id: NodeId) -> TokenStream {
        let su = match self.ast.locate(su_id) {
            Some(ASTNode::SourceUnit(su)) => su,
            _ => return TokenStream::new(),
        };

        let mut tokens = TokenStream::new();

        for &child_id in &su.children {
            match self.ast.locate(child_id) {
                Some(ASTNode::ContractDefinition(cd)) => {
                    tokens.extend(self.generate_stub_for_contract(cd));
                }
                Some(ASTNode::StructDefinition(sd)) => {
                    // File-level struct — generate as a function returning Value::Default
                    let fn_name = format_ident!("{}", crate::names::to_rust_fn_name(&sd.name));
                    tokens.extend(quote! {
                        pub fn #fn_name() -> Value { Value::Default }
                    });
                }
                Some(ASTNode::EnumDefinition(ed)) => {
                    let fn_name = format_ident!("{}", crate::names::to_rust_fn_name(&ed.name));
                    tokens.extend(quote! {
                        pub fn #fn_name() -> Value { Value::Default }
                    });
                }
                Some(ASTNode::VariableDeclaration(var)) => {
                    if var.constant {
                        let const_name = format_ident!("{}", &var.name);
                        tokens.extend(quote! {
                            #[allow(non_snake_case)]
                            pub fn #const_name() -> Value { Value::Default }
                        });
                    }
                }
                Some(ASTNode::ErrorDefinition(ed)) => {
                    tokens.extend(self.generate_stub_error(ed));
                }
                _ => {}
            }
        }

        tokens
    }

    /// Generate a stub for a contract/library/interface definition.
    fn generate_stub_for_contract(&self, cd: &ContractDefinition) -> TokenStream {
        let is_library = cd.kind == solc_ast_rs::ContractKind::Library;

        if is_library {
            self.generate_stub_library(cd)
        } else {
            self.generate_stub_contract_or_interface(cd)
        }
    }

    /// Generate a stub module for a library.
    fn generate_stub_library(&self, cd: &ContractDefinition) -> TokenStream {
        let mod_name = format_ident!("{}", crate::names::to_rust_struct_name(&cd.name));
        let mut items = Vec::new();

        // Use selector-based overload naming (same as contract stubs)
        let overload_names = resolve_overload_names(self.ast, &cd.children);
        // Deduplicate: some libraries (e.g. stdStorage) re-declare identical functions
        let mut seen_fn_names = HashSet::new();

        for &child_id in &cd.children {
            match self.ast.locate(child_id) {
                Some(ASTNode::FunctionDefinition(fd)) => {
                    if fd.name.is_empty() || fd.is_constructor {
                        continue;
                    }
                    let fn_name_str = if let Some(mangled) = overload_names.get(&child_id) {
                        mangled.clone()
                    } else {
                        crate::names::to_rust_fn_name(&fd.name)
                    };
                    if !seen_fn_names.insert(fn_name_str.clone()) {
                        continue; // skip duplicate
                    }
                    items.push(self.generate_stub_library_function(fd, &fn_name_str));
                }
                Some(ASTNode::VariableDeclaration(var)) => {
                    if var.constant {
                        let const_name_str = var.name.clone();
                        if !seen_fn_names.insert(const_name_str.clone()) {
                            continue;
                        }
                        let const_name = format_ident!("{}", const_name_str);
                        items.push(quote! {
                            #[allow(non_snake_case)]
                            pub fn #const_name() -> Value { Value::Default }
                        });
                    }
                }
                Some(ASTNode::EnumDefinition(ed)) => {
                    let fn_name = format_ident!("{}", crate::names::to_rust_fn_name(&ed.name));
                    items.push(quote! {
                        pub fn #fn_name() -> Value { Value::Default }
                    });
                }
                Some(ASTNode::StructDefinition(sd)) => {
                    let fn_name = format_ident!("{}", crate::names::to_rust_fn_name(&sd.name));
                    items.push(quote! {
                        pub fn #fn_name() -> Value { Value::Default }
                    });
                }
                Some(ASTNode::ErrorDefinition(ed)) => {
                    items.push(self.generate_stub_error(ed));
                }
                Some(ASTNode::EventDefinition(ev)) => {
                    items.push(self.generate_stub_event(ev, child_id));
                }
                _ => {}
            }
        }

        quote! {
            pub mod #mod_name {
                use super::*;
                #(#items)*
            }
        }
    }

    /// Generate a stub struct + impl for a contract or interface.
    fn generate_stub_contract_or_interface(&self, cd: &ContractDefinition) -> TokenStream {
        let struct_name = format_ident!("{}", crate::names::to_rust_struct_name(&cd.name));
        let mut methods = Vec::new();
        let mut nested = Vec::new();

        // Detect overloads within this contract using type-aware disambiguation
        let overload_names = resolve_overload_names(self.ast, &cd.children);
        // Deduplicate: inherited contracts may bring duplicate constant/function names
        let mut seen_names = HashSet::new();

        for &child_id in &cd.children {
            match self.ast.locate(child_id) {
                Some(ASTNode::FunctionDefinition(fd)) => {
                    if fd.name.is_empty() || fd.is_constructor {
                        continue;
                    }

                    let fn_name_str = if let Some(mangled) = overload_names.get(&child_id) {
                        mangled.clone()
                    } else {
                        crate::names::to_rust_fn_name(&fd.name)
                    };
                    if !seen_names.insert(fn_name_str.clone()) {
                        continue; // skip duplicate
                    }
                    let fn_name = format_ident!("{}", fn_name_str);

                    // Generate param list
                    let params = self.generate_stub_params(fd.parameters);

                    let has_returns = if let Some(ASTNode::ParameterList(pl)) = self.ast.locate(fd.return_parameters) {
                        !pl.parameters.is_empty()
                    } else { false };

                    let (ret_type, ret_val) = if has_returns {
                        (quote! { EngineResult<Value> }, quote! { Ok(Value::Default) })
                    } else {
                        (quote! { EngineResult<()> }, quote! { Ok(()) })
                    };

                    methods.push(quote! {
                        pub fn #fn_name(&mut self, ctx: &mut ExecCtx, #(#params),*) -> #ret_type {
                            #ret_val
                        }
                    });
                }
                Some(ASTNode::VariableDeclaration(var)) => {
                    if var.state_variable && var.constant {
                        let const_name_str = var.name.clone();
                        if !seen_names.insert(const_name_str.clone()) {
                            continue;
                        }
                        let const_name = format_ident!("{}", const_name_str);
                        methods.push(quote! {
                            #[allow(non_snake_case)]
                            pub fn #const_name() -> Value { Value::Default }
                        });
                    }
                }
                Some(ASTNode::EnumDefinition(ed)) => {
                    let fn_name = format_ident!("{}", crate::names::to_rust_fn_name(&ed.name));
                    nested.push(quote! {
                        pub fn #fn_name() -> Value { Value::Default }
                    });
                }
                Some(ASTNode::StructDefinition(sd)) => {
                    let fn_name = format_ident!("{}", crate::names::to_rust_fn_name(&sd.name));
                    nested.push(quote! {
                        pub fn #fn_name() -> Value { Value::Default }
                    });
                }
                Some(ASTNode::ErrorDefinition(ed)) => {
                    nested.push(self.generate_stub_error(ed));
                }
                Some(ASTNode::EventDefinition(ev)) => {
                    methods.push(self.generate_stub_event(ev, child_id));
                }
                _ => {}
            }
        }

        quote! {
            #(#nested)*

            #[derive(Clone, serde::Serialize, serde::Deserialize)]
            pub struct #struct_name;

            impl #struct_name {
                pub fn new() -> Self { Self }
                #(#methods)*
            }
        }
    }

    /// Generate stub parameters from a ParameterList node.
    fn generate_stub_params(&self, params_id: NodeId) -> Vec<TokenStream> {
        let mut params = Vec::new();
        if let Some(ASTNode::ParameterList(pl)) = self.ast.locate(params_id) {
            for (i, &param_id) in pl.parameters.iter().enumerate() {
                let (param_name, is_storage) = if let Some(ASTNode::VariableDeclaration(var)) = self.ast.locate(param_id) {
                    let name = if var.name.is_empty() {
                        format_ident!("_p{}", i)
                    } else {
                        format_ident!("{}", crate::names::to_rust_ident(&var.name))
                    };
                    let storage = var.storage_location == solc_ast_rs::ast::constants::DataLocation::Storage;
                    (name, storage)
                } else {
                    (format_ident!("_p{}", i), false)
                };
                if is_storage {
                    params.push(quote! { #param_name: &mut Value });
                } else {
                    params.push(quote! { #param_name: Value });
                }
            }
        }
        params
    }

    /// Generate a stub for a library function, with optional overload suffix.
    fn generate_stub_library_function(&self, fd: &FunctionDefinition, fn_name_str: &str) -> TokenStream {
        let fn_name = format_ident!("{}", fn_name_str);
        let params = self.generate_stub_params(fd.parameters);

        let has_returns = if let Some(ASTNode::ParameterList(pl)) = self.ast.locate(fd.return_parameters) {
            !pl.parameters.is_empty()
        } else { false };

        let (ret_type, ret_val) = if has_returns {
            (quote! { EngineResult<Value> }, quote! { Ok(Value::Default) })
        } else {
            (quote! { EngineResult<()> }, quote! { Ok(()) })
        };

        quote! {
            pub fn #fn_name(ctx: &mut ExecCtx, #(#params),*) -> #ret_type {
                #ret_val
            }
        }
    }

    /// Generate a stub error constant.
    fn generate_stub_error(&self, ed: &ErrorDefinition) -> TokenStream {
        let error_name = format!("ERROR_{}", ed.name.to_uppercase());
        let error_ident = format_ident!("{}", error_name);
        // Compute the 4-byte selector from the error signature
        let param_types = self.resolve_param_abi_types(ed.parameters);
        let sig = format!("{}({})", ed.name, param_types.join(","));
        let hash = alloy_primitives::keccak256(sig.as_bytes());
        let b0 = hash[0];
        let b1 = hash[1];
        let b2 = hash[2];
        let b3 = hash[3];
        quote! {
            pub const #error_ident: [u8; 4] = [#b0, #b1, #b2, #b3];
        }
    }

    /// Generate a stub event function.
    fn generate_stub_event(&self, ev: &EventDefinition, event_node_id: NodeId) -> TokenStream {
        // Use nodeId-based naming to avoid duplicates for overloaded events
        let emit_name = format!("emit_{}_{}", crate::names::to_rust_fn_name(&ev.name), event_node_id);
        let fn_name = format_ident!("{}", emit_name);
        let params = self.generate_stub_params(ev.parameters);
        quote! {
            pub fn #fn_name(ctx: &mut ExecCtx, #(#params),*) -> EngineResult<()> { Ok(()) }
        }
    }

    /// Generate flat file output for single-source-unit projects (backward compatible).
    fn generate_files_flat(&mut self, source_units: &[(NodeId, String)]) -> Vec<(String, String)> {
        let su_mod_map: HashMap<NodeId, String> = source_units.iter()
            .map(|(id, path)| (*id, source_unit_mod_name(path)))
            .collect();

        let preamble = self.generate_preamble();
        let mut files: Vec<(String, String)> = Vec::new();

        let mod_decls: Vec<TokenStream> = source_units.iter().map(|(id, _)| {
            let mod_ident = format_ident!("{}", su_mod_map[id]);
            quote! { pub mod #mod_ident; }
        }).collect();

        let lib_rs = quote! {
            #preamble
            #(#mod_decls)*
        };
        files.push(("lib.rs".to_string(), lib_rs.to_string()));

        for (su_id, _path) in source_units {
            let mod_name = &su_mod_map[su_id];
            let imports = self.codegen_import_uses(*su_id, &su_mod_map);
            let body = self.codegen_source_unit(*su_id);

            let file_content = quote! {
                use super::*;
                #imports
                #body
            };

            files.push((format!("{}.rs", mod_name), file_content.to_string()));
        }

        files
    }

    /// Generate `use super::<mod>::{...}` statements from ImportDirective nodes.
    fn codegen_import_uses(&self, su_id: NodeId, su_mod_map: &HashMap<NodeId, String>) -> TokenStream {
        let su = match self.ast.locate(su_id) {
            Some(ASTNode::SourceUnit(su)) => su,
            _ => return TokenStream::new(),
        };

        let mut uses = TokenStream::new();

        for &child_id in &su.children {
            if let Some(ASTNode::ImportDirective(imp)) = self.ast.locate(child_id) {
                let imported_su_id = imp.source_unit;
                let mod_name = match su_mod_map.get(&imported_su_id) {
                    Some(n) => n,
                    None => continue,
                };
                let mod_ident = format_ident!("{}", mod_name);

                if imp.symbol_aliases.is_empty() {
                    // Wildcard import: `import "file.sol"` → `use super::mod::*;`
                    uses.extend(quote! { use super::#mod_ident::*; });
                } else {
                    // Selective import: `import { A, B as C } from "file.sol"`
                    let mut symbols: Vec<TokenStream> = Vec::new();
                    for sa in &imp.symbol_aliases {
                        let foreign_name = match self.ast.locate(sa.foreign) {
                            Some(ASTNode::Identifier(id)) => id.name.clone(),
                            _ => continue,
                        };
                        let foreign_ident = format_ident!("{}", foreign_name);
                        if let Some(ref local) = sa.local {
                            let local_ident = format_ident!("{}", local);
                            symbols.push(quote! { #foreign_ident as #local_ident });
                        } else {
                            symbols.push(quote! { #foreign_ident });
                        }
                    }
                    if symbols.is_empty() {
                        // Fallback to wildcard if we couldn't resolve any aliases
                        uses.extend(quote! { use super::#mod_ident::*; });
                    } else {
                        uses.extend(quote! { use super::#mod_ident::{#(#symbols),*}; });
                    }
                }
            }
        }

        uses
    }

    /// Generate `use crate::path::to::module::{...}` statements for nested file layout.
    fn codegen_import_uses_nested(&self, su_id: NodeId, su_path_map: &HashMap<NodeId, (String, String)>) -> TokenStream {
        let su = match self.ast.locate(su_id) {
            Some(ASTNode::SourceUnit(su)) => su,
            _ => return TokenStream::new(),
        };

        let mut uses = TokenStream::new();

        for &child_id in &su.children {
            if let Some(ASTNode::ImportDirective(imp)) = self.ast.locate(child_id) {
                let imported_su_id = imp.source_unit;
                // Skip self-imports (a source unit importing itself)
                if imported_su_id == su_id {
                    continue;
                }
                let (dir, mod_name) = match su_path_map.get(&imported_su_id) {
                    Some(p) => p,
                    None => continue, // Excluded source unit — skip
                };

                // Build the module path as a TokenStream: crate::[prefix]::dir1::dir2::mod_name
                let mod_path = build_crate_path_with_prefix(dir, mod_name, self.config.module_prefix.as_deref());

                if imp.symbol_aliases.is_empty() {
                    // Wildcard import — pub use so downstream modules can access imported symbols
                    uses.extend(quote! { pub use #mod_path::*; });
                } else {
                    // Group symbols by their actual source unit.
                    // Some named imports re-export symbols from other source units
                    // (e.g., `import {Script, console} from "Script.sol"` where console
                    // is defined in console.sol but re-exported through Script.sol).
                    let mut target_symbols: Vec<TokenStream> = Vec::new();
                    for sa in &imp.symbol_aliases {
                        let (foreign_name, ref_decl) = match self.ast.locate(sa.foreign) {
                            Some(ASTNode::Identifier(id)) => (id.name.clone(), id.referenced_declaration),
                            _ => continue,
                        };
                        // Check if the symbol is actually defined in the imported source unit
                        let symbol_in_target = if ref_decl > 0 {
                            if let Some(node) = self.ast.locate(ref_decl) {
                                let parent_su = node.parent_id().and_then(|pid| {
                                    self.ast.locate(pid).and_then(|p| match p {
                                        ASTNode::SourceUnit(_) => Some(pid),
                                        _ => p.parent_id().and_then(|gid| {
                                            if matches!(self.ast.locate(gid), Some(ASTNode::SourceUnit(_))) { Some(gid) } else { None }
                                        }),
                                    })
                                });
                                parent_su == Some(imported_su_id)
                            } else { true }
                        } else { true };

                        if !symbol_in_target && ref_decl > 0 {
                            // Symbol is from a different source unit — find its actual location
                            if let Some(_node) = self.ast.locate(ref_decl) {
                                // Find the source unit containing this symbol
                                let mut cur = Some(ref_decl);
                                let mut actual_su_id = None;
                                while let Some(cid) = cur {
                                    if let Some(n) = self.ast.locate(cid) {
                                        if matches!(n, ASTNode::SourceUnit(_)) {
                                            actual_su_id = Some(cid);
                                            break;
                                        }
                                        cur = n.parent_id();
                                    } else {
                                        break;
                                    }
                                }
                                if let Some(actual_id) = actual_su_id {
                                    if let Some((actual_dir, actual_mod)) = su_path_map.get(&actual_id) {
                                        let actual_path = build_crate_path_with_prefix(actual_dir, actual_mod, self.config.module_prefix.as_deref());
                                        let foreign_ident = format_ident!("{}", foreign_name);
                                        if let Some(ref local) = sa.local {
                                            let local_ident = format_ident!("{}", local);
                                            uses.extend(quote! { pub use #actual_path::{#foreign_ident as #local_ident}; });
                                        } else {
                                            uses.extend(quote! { pub use #actual_path::{#foreign_ident}; });
                                        }
                                        continue;
                                    }
                                }
                            }
                        }

                        let foreign_ident = format_ident!("{}", foreign_name);
                        if let Some(ref local) = sa.local {
                            let local_ident = format_ident!("{}", local);
                            target_symbols.push(quote! { #foreign_ident as #local_ident });
                        } else {
                            target_symbols.push(quote! { #foreign_ident });
                        }
                    }
                    if target_symbols.is_empty() {
                        // All symbols were re-routed to their actual source units
                    } else {
                        uses.extend(quote! { pub use #mod_path::{#(#target_symbols),*}; });
                    }
                }
            }
        }

        // Also import modules for base contracts in the inheritance chain
        // that may not be directly imported by ImportDirective (transitive bases).
        let mut imported_su_ids: std::collections::HashSet<NodeId> = std::collections::HashSet::new();
        // Collect already-imported source unit IDs
        for &child_id in &su.children {
            if let Some(ASTNode::ImportDirective(imp)) = self.ast.locate(child_id) {
                imported_su_ids.insert(imp.source_unit);
            }
        }
        // For each contract in this source unit, walk linearized base contracts
        // and their using-for libraries to import all transitive dependencies
        for &child_id in &su.children {
            if let Some(ASTNode::ContractDefinition(cd)) = self.ast.locate(child_id) {
                for &base_id in &cd.linearized_base_contracts {
                    if base_id == child_id { continue; }
                    if let Some(ASTNode::ContractDefinition(base_cd)) = self.ast.locate(base_id) {
                        // Import the base contract's source unit
                        let base_scope = base_cd.scope;
                        if base_scope > 0 && base_scope != su_id && !imported_su_ids.contains(&base_scope) {
                            if let Some((dir, mod_name)) = su_path_map.get(&base_scope) {
                                let mod_path = build_crate_path_with_prefix(dir, mod_name, self.config.module_prefix.as_deref());
                                uses.extend(quote! { use #mod_path::*; });
                                imported_su_ids.insert(base_scope);
                            }
                        }
                        // Import source units of libraries used via using-for in base contracts
                        // and any ImportDirective in base contract's source unit
                        if base_scope > 0 && !imported_su_ids.contains(&base_scope) {
                            // already handled above
                        }
                        let base_cd = base_cd.clone();
                        for &base_child_id in &base_cd.children {
                            if let Some(ASTNode::UsingForDirective(ufd)) = self.ast.locate(base_child_id) {
                                // Resolve library name from UsingForDirective
                                let lib_ref_id = ufd.library_name.or_else(|| {
                                    // function_list style — check if there are function entries
                                    None
                                });
                                if let Some(lib_name_id) = lib_ref_id {
                                    let lib_contract_id = match self.ast.locate(lib_name_id) {
                                        Some(ASTNode::UserDefinedTypeName(udtn)) => Some(udtn.referenced_declaration),
                                        Some(ASTNode::IdentifierPath(ip)) => Some(ip.referenced_declaration),
                                        _ => None,
                                    };
                                    if let Some(lib_id) = lib_contract_id {
                                        if let Some(ASTNode::ContractDefinition(lib_cd)) = self.ast.locate(lib_id) {
                                            let lib_scope = lib_cd.scope;
                                            if lib_scope > 0 && lib_scope != su_id && !imported_su_ids.contains(&lib_scope) {
                                                if let Some((dir, mod_name)) = su_path_map.get(&lib_scope) {
                                                    let mod_path = build_crate_path_with_prefix(dir, mod_name, self.config.module_prefix.as_deref());
                                                    uses.extend(quote! { use #mod_path::*; });
                                                    imported_su_ids.insert(lib_scope);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        // Also follow ImportDirectives in the base contract's source unit
                        if base_scope > 0 {
                            if let Some(ASTNode::SourceUnit(base_su)) = self.ast.locate(base_scope) {
                                for &import_child_id in &base_su.children {
                                    if let Some(ASTNode::ImportDirective(imp)) = self.ast.locate(import_child_id) {
                                        let dep_su_id = imp.source_unit;
                                        if dep_su_id != su_id && !imported_su_ids.contains(&dep_su_id) {
                                            if let Some((dir, mod_name)) = su_path_map.get(&dep_su_id) {
                                                let mod_path = build_crate_path_with_prefix(dir, mod_name, self.config.module_prefix.as_deref());
                                                uses.extend(quote! { use #mod_path::*; });
                                                imported_su_ids.insert(dep_su_id);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        uses
    }

    /// Generate import preamble for lib.rs.
    /// Uses `pub use` so child modules can access via `use crate::*;`.
    fn generate_preamble(&self) -> TokenStream {
        let dsl_imports = if self.config.emit_dispatch_table {
            quote! {
                pub use recon_transpile::dsl::{
                    deploy, rt_contract, AddressExt, CallBuilder, Constructable,
                    ContractApi, CreateBuilder, DeployBuilder, DeployTarget,
                    ExecCtxDeploy, TypedCallBuilder,
                };
            }
        } else {
            quote! {}
        };

        quote! {
            #![allow(
                unused_variables,
                unused_mut,
                unused_imports,
                unused_assignments,
                unused_must_use,
                unreachable_code,
                non_snake_case,
                dead_code,
                non_camel_case_types,
                non_upper_case_globals,
                ambiguous_glob_reexports
            )]
            pub use sol_sym_engine::value::{Value, IntoValue};
            pub use sol_sym_engine::context::{ExecCtx, ArithMode, ArithGuard};
            pub use sol_sym_engine::errors::{Revert, EngineResult};
            pub use sol_sym_engine::arithmetic;
            pub use sol_sym_engine::comparison;
            pub use sol_sym_engine::bitwise;
            pub use sol_sym_engine::cast;
            pub use sol_sym_engine::events;
            pub use sol_sym_engine::calls;
            pub use sol_sym_engine::abi;
            pub use sol_sym_engine::array;
            pub use sol_sym_engine::mapping;
            pub use sol_sym_engine::yul_ops;
            pub use alloy_primitives::{U256, I256, keccak256};
            pub use indexmap::IndexMap;
            pub use sol_sym_engine::{fn_guard, unchecked, yul_hex, sol_struct, revert};
            #dsl_imports
        }
    }

    /// Generate code for a source unit (top-level file).
    fn codegen_source_unit(&mut self, node_id: NodeId) -> TokenStream {
        let node = match self.ast.locate(node_id) {
            Some(ASTNode::SourceUnit(su)) => su,
            _ => return TokenStream::new(),
        };

        let mut tokens = TokenStream::new();

        for &child_id in &node.children {
            // Handle file-level constant declarations
            if let Some(ASTNode::VariableDeclaration(var)) = self.ast.locate(child_id) {
                if var.constant {
                    if let Some(init_id) = var.value {
                        // Keep original name for file-level constants so imports match
                        let const_name = format_ident!("{}", &var.name);
                        self.in_constant = true;
                        let init_expr = crate::expressions::codegen_expr(self, init_id);
                        self.in_constant = false;
                        let final_expr = if let Some(size) = crate::type_mapping::parse_bytes_fixed(&var.type_string) {
                            let s = size as u8;
                            quote! {
                                {
                                    let __v = #init_expr;
                                    match &__v {
                                        Value::FixedBytes { .. } => __v,
                                        _ => {
                                            let __b = __v.to_u256().to_be_bytes::<32>();
                                            Value::fixed_bytes(#s, &__b[..#size as usize])
                                        }
                                    }
                                }
                            }
                        } else {
                            init_expr
                        };
                        tokens.extend(quote! {
                            #[allow(non_snake_case)]
                            pub fn #const_name() -> Value { #final_expr }
                        });
                    }
                }
                continue;
            }
            // Handle file-level free function definitions
            if let Some(ASTNode::FunctionDefinition(fd)) = self.ast.locate(child_id) {
                if fd.scope == node_id {
                    // Free function — generate as module-level function
                    tokens.extend(crate::declarations::codegen_free_function(self, child_id));
                    continue;
                }
            }
            // Only emit code for valid source-unit-level nodes (contracts, errors, events, etc.)
            // Skip any statement nodes that might appear (e.g. from inheritance resolution)
            match self.ast.locate(child_id) {
                Some(ASTNode::ContractDefinition(_))
                | Some(ASTNode::ErrorDefinition(_))
                | Some(ASTNode::EventDefinition(_))
                | Some(ASTNode::StructDefinition(_))
                | Some(ASTNode::EnumDefinition(_))
                | Some(ASTNode::UserDefinedValueTypeDefinition(_)) => {
                    tokens.extend(self.codegen_node(child_id));
                }
                Some(ASTNode::ImportDirective(_)) | Some(ASTNode::PragmaDirective(_)) => {
                    // Skip — already handled
                }
                _ => {
                    // Skip statement/expression nodes at module scope
                }
            }
        }

        tokens
    }

    /// Main dispatch: generate code for any AST node.
    pub fn codegen_node(&mut self, node_id: NodeId) -> TokenStream {
        let node = match self.ast.locate(node_id) {
            Some(n) => n.clone(),
            None => return TokenStream::new(),
        };

        match &node {
            // Declarations
            ASTNode::ContractDefinition(_) => {
                crate::declarations::codegen_contract(self, node_id)
            }
            ASTNode::FunctionDefinition(_) => {
                crate::declarations::codegen_function(self, node_id)
            }
            ASTNode::StructDefinition(_) => {
                crate::declarations::codegen_struct(self, node_id)
            }
            ASTNode::EnumDefinition(_) => {
                crate::declarations::codegen_enum(self, node_id)
            }
            ASTNode::EventDefinition(_) => {
                crate::declarations::codegen_event(self, node_id)
            }
            ASTNode::ErrorDefinition(_) => {
                crate::declarations::codegen_error(self, node_id)
            }
            ASTNode::UserDefinedValueTypeDefinition(_) => {
                crate::declarations::codegen_udvt(self, node_id)
            }

            // Statements
            ASTNode::Block(_) => crate::statements::codegen_block(self, node_id),
            ASTNode::UncheckedBlock(_) => crate::statements::codegen_unchecked_block(self, node_id),
            ASTNode::ExpressionStatement(_) => crate::statements::codegen_expression_stmt(self, node_id),
            ASTNode::IfStatement(_) => crate::statements::codegen_if(self, node_id),
            ASTNode::WhileStatement(_) => crate::statements::codegen_while(self, node_id),
            ASTNode::DoWhileStatement(_) => crate::statements::codegen_do_while(self, node_id),
            ASTNode::ForStatement(_) => crate::statements::codegen_for(self, node_id),
            ASTNode::Return(_) => crate::statements::codegen_return(self, node_id),
            ASTNode::EmitStatement(_) => crate::statements::codegen_emit(self, node_id),
            ASTNode::RevertStatement(_) => crate::statements::codegen_revert(self, node_id),
            ASTNode::VariableDeclarationStatement(_) => {
                crate::statements::codegen_var_decl_stmt(self, node_id)
            }
            ASTNode::TryStatement(_) => crate::statements::codegen_try(self, node_id),
            ASTNode::InlineAssembly(_) => crate::statements::codegen_inline_assembly(self, node_id),
            ASTNode::Break(_) => {
                // If innermost loop is a for-loop, we need a labeled break
                // because the body is wrapped in a labeled block '__for_body_N
                match self.loop_kind_stack.last() {
                    Some(&1) => {
                        // for-loop: break the labeled loop
                        let depth = self.loop_kind_stack.iter().filter(|&&k| k == 1).count() - 1;
                        let label = syn::Lifetime::new(
                            &format!("'__for_loop_{}", depth),
                            proc_macro2::Span::call_site(),
                        );
                        quote! { break #label; }
                    }
                    _ => quote! { break; }
                }
            }
            ASTNode::Continue(_) => {
                match self.loop_kind_stack.last() {
                    Some(&1) => {
                        // for-loop: break from body block so increment still runs
                        let depth = self.loop_kind_stack.iter().filter(|&&k| k == 1).count() - 1;
                        let label = syn::Lifetime::new(
                            &format!("'__for_body_{}", depth),
                            proc_macro2::Span::call_site(),
                        );
                        quote! { break #label; }
                    }
                    Some(&2) => {
                        // do-while: break from body block so condition check still runs
                        let depth = self.loop_kind_stack.iter().filter(|&&k| k == 2).count() - 1;
                        let label = syn::Lifetime::new(
                            &format!("'__dowhile_body_{}", depth),
                            proc_macro2::Span::call_site(),
                        );
                        quote! { break #label; }
                    }
                    _ => {
                        // while-loop: plain continue
                        quote! { continue; }
                    }
                }
            }
            ASTNode::PlaceholderStatement(_) => {
                // Placeholder is expanded during modifier inlining
                quote! { /* _; placeholder */ }
            }
            ASTNode::Throw(_) => {
                quote! { return Err(Revert::error("throw")); }
            }

            // Expressions (delegate to expressions module)
            ASTNode::BinaryOperation(_)
            | ASTNode::UnaryOperation(_)
            | ASTNode::Assignment(_)
            | ASTNode::Identifier(_)
            | ASTNode::Literal(_)
            | ASTNode::FunctionCall(_)
            | ASTNode::FunctionCallOptions(_)
            | ASTNode::MemberAccess(_)
            | ASTNode::IndexAccess(_)
            | ASTNode::IndexRangeAccess(_)
            | ASTNode::Conditional(_)
            | ASTNode::TupleExpression(_)
            | ASTNode::NewExpression(_)
            | ASTNode::ElementaryTypeNameExpression(_) => {
                crate::expressions::codegen_expr(self, node_id)
            }

            // Yul nodes
            ASTNode::YulBlock(_) => crate::yul::codegen_yul_block(self, node_id),
            ASTNode::YulVariableDeclaration(_) => crate::yul::codegen_yul_var_decl(self, node_id),
            ASTNode::YulAssignment(_) => crate::yul::codegen_yul_assignment(self, node_id),
            ASTNode::YulExpressionStatement(_) => crate::yul::codegen_yul_expr_stmt(self, node_id),
            ASTNode::YulIf(_) => crate::yul::codegen_yul_if(self, node_id),
            ASTNode::YulSwitch(_) => crate::yul::codegen_yul_switch(self, node_id),
            ASTNode::YulForLoop(_) => crate::yul::codegen_yul_for(self, node_id),
            ASTNode::YulFunctionDefinition(_) => crate::yul::codegen_yul_fn_def(self, node_id),
            ASTNode::YulFunctionCall(_) => crate::yul::codegen_yul_fn_call(self, node_id),
            ASTNode::YulLiteral(_) => crate::yul::codegen_yul_literal(self, node_id),
            ASTNode::YulIdentifier(_) => crate::yul::codegen_yul_identifier(self, node_id),
            ASTNode::YulBreak(_) => quote! { break; },
            ASTNode::YulContinue(_) => {
                // In a Yul for-loop, continue must execute the post block.
                // We break out of the labeled body block, which falls through to the post block.
                if let Some(label) = self.yul_for_labels.last() {
                    quote! { break #label; }
                } else {
                    // Fallback: plain continue (shouldn't happen in valid Yul)
                    quote! { continue; }
                }
            },
            ASTNode::YulLeave(_) => quote! { return; },

            // Skip non-code nodes
            ASTNode::PragmaDirective(_)
            | ASTNode::ImportDirective(_)
            | ASTNode::UsingForDirective(_)
            | ASTNode::StructuredDocumentation(_)
            | ASTNode::InheritanceSpecifier(_)
            | ASTNode::ModifierInvocation(_)
            | ASTNode::OverrideSpecifier(_)
            | ASTNode::ParameterList(_)
            | ASTNode::IdentifierPath(_)
            | ASTNode::VariableDeclaration(_)
            | ASTNode::ModifierDefinition(_)
            | ASTNode::EnumValue(_)
            | ASTNode::SourceUnit(_)
            | ASTNode::ElementaryTypeName(_)
            | ASTNode::ArrayTypeName(_)
            | ASTNode::FunctionTypeName(_)
            | ASTNode::Mapping(_)
            | ASTNode::UserDefinedTypeName(_)
            | ASTNode::TryCatchClause(_)
            | ASTNode::YulTypedName(_)
            | ASTNode::YulCase(_) => TokenStream::new(),
        }
    }
}

/// Compute `{name}_{nodeId}` function names for ALL named functions.
/// Every function gets a unique name based on its AST node ID, which is
/// guaranteed unique and trivially resolvable at call sites via `referenced_declaration`.
pub fn resolve_overload_names(ast: &ASTContext, children: &[NodeId]) -> HashMap<NodeId, String> {
    let mut result = HashMap::new();
    for &child_id in children {
        if let Some(ASTNode::FunctionDefinition(fd)) = ast.locate(child_id) {
            if fd.name.is_empty() || fd.is_constructor {
                continue;
            }
            let mangled = format!("{}_{}", crate::names::to_rust_fn_name(&fd.name), child_id);
            result.insert(child_id, mangled);
        }
    }
    result
}

/// Convert a Solidity type_string to its ABI canonical form.
/// Strips data location qualifiers and maps contract/enum/struct types.
pub fn type_string_to_abi_canonical(type_string: &str) -> String {
    let s = type_string.trim();

    // Strip data location qualifiers
    let s = s
        .replace(" memory", "")
        .replace(" storage ref", "")
        .replace(" storage pointer", "")
        .replace(" storage", "")
        .replace(" calldata", "");
    let s = s.trim();

    // Handle array types: strip suffix, canonicalize base, re-add suffix
    if s.ends_with("[]") {
        let base = &s[..s.len() - 2];
        return format!("{}[]", type_string_to_abi_canonical(base));
    }
    if s.ends_with(']') {
        if let Some(bracket_pos) = s.rfind('[') {
            let base = &s[..bracket_pos];
            let size = &s[bracket_pos..];
            return format!("{}{}", type_string_to_abi_canonical(base), size);
        }
    }

    // Handle "contract X" -> "address"
    if s.starts_with("contract ") {
        return "address".to_string();
    }

    // Handle "enum X" -> "uint8"
    if s.starts_with("enum ") {
        return "uint8".to_string();
    }

    // Handle "struct X" -> "tuple" (ABI encoding)
    if s.starts_with("struct ") {
        return "tuple".to_string();
    }

    s.to_string()
}
