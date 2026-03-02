# solc-ast-rs

A Rust port of [solc-typed-ast](https://github.com/ConsenSys/solc-typed-ast) - a normalized typed Solidity AST library.

## Goal
100% functional parity with the TypeScript `solc-typed-ast` library, optimized for Rust and WASM compilation.
Target use case: Load huge build-info JSON files (500MB+) in a web app via WASM for static analysis.

## Key Design Decisions

### Architecture
- **Arena-based AST storage**: Use `slotmap` or index-based arena for nodes (no Rc/RefCell).
  Each node is stored in a central arena and referenced by `NodeId` (a typed index).
- **Enum-based node types**: Single `ASTNode` enum with variants for all 61+ Solidity node types + 16 Yul node types.
- **Yul nodes are first-class**: Unlike the TS version where Yul is a raw JSON object, our Yul nodes
  share the same `NodeId` system, have parent/children relationships, and full cross-referencing.
- **ASTContext**: Maps `NodeId` -> node data. Central registry for all nodes in a compilation unit.
- **Serde-driven JSON parsing**: Use serde_json for reading Solc compiler output.
- **WASM-first**: No filesystem ops in core lib. All I/O through traits/interfaces.

### Module Structure (mirrors TypeScript)
- `ast/` - Core AST nodes, reader, writer, context
  - `ast/nodes/` - All node type definitions
  - `ast/reader/` - JSON -> AST conversion (modern + legacy processors)
  - `ast/writer/` - AST -> source code generation
  - `ast/postprocessing/` - Post-processing normalizers
- `types/` - Type system (TypeNode, inference, builtins, ABI)
- `type_identifiers/` - TypeIdentifier parser and utilities
- `misc/` - Utilities (source location, pretty printing)

### Reference: TypeScript Project
Located at: `./solc-typed-ast/src/`
Always compare implementation against this reference for functional parity.

### Solidity AST Node Types (61 Solidity + 16 Yul = 77 total)

**Meta**: SourceUnit, PragmaDirective, ImportDirective, InheritanceSpecifier, ModifierInvocation,
  OverrideSpecifier, ParameterList, StructuredDocumentation, UsingForDirective, IdentifierPath

**Declarations**: ContractDefinition, FunctionDefinition, ModifierDefinition, VariableDeclaration,
  StructDefinition, EnumDefinition, EnumValue, ErrorDefinition, EventDefinition, UserDefinedValueTypeDefinition

**Expressions**: Identifier, Literal, BinaryOperation, UnaryOperation, Assignment, Conditional,
  FunctionCall, FunctionCallOptions, MemberAccess, IndexAccess, IndexRangeAccess, NewExpression,
  TupleExpression, ElementaryTypeNameExpression

**Statements**: Block, ExpressionStatement, IfStatement, WhileStatement, DoWhileStatement, ForStatement,
  Break, Continue, Return, Throw, EmitStatement, RevertStatement, TryStatement, TryCatchClause,
  VariableDeclarationStatement, InlineAssembly, PlaceholderStatement, UncheckedBlock

**Types**: ElementaryTypeName, ArrayTypeName, FunctionTypeName, Mapping, UserDefinedTypeName

**Yul (first-class)**: YulBlock, YulLiteral, YulIdentifier, YulTypedName, YulFunctionCall,
  YulVariableDeclaration, YulExpressionStatement, YulAssignment, YulIf, YulCase, YulSwitch,
  YulContinue, YulBreak, YulLeave, YulForLoop, YulFunctionDefinition

### Key Cross-Reference Patterns
- `referencedDeclaration: i64` fields resolve to other nodes via ASTContext (-1 = builtin)
- `scope: i64` fields reference the containing scope (SourceUnit or ContractDefinition)
- `linearizedBaseContracts: Vec<i64>` for C3 linearization
- Virtual getters (v-prefixed in TS) resolve IDs to actual node references

### Enums (from constants.ts)
ExternalReferenceType, DataLocation, FunctionVisibility, FunctionStateMutability,
StateVariableVisibility, Mutability, ContractKind, FunctionKind, FunctionCallKind,
ModifierInvocationKind, LiteralKind, EtherUnit, TimeUnit

### Dependencies
- serde + serde_json: JSON parsing
- semver: Compiler version handling
- alloy-primitives: Ethereum types (keccak256, Address, etc.)
- num-bigint: Arbitrary precision integers (for type inference)
- wasm-bindgen: WASM target support (behind `wasm` feature flag)

### WASM Support
- Feature flag: `cargo build --features wasm --target wasm32-unknown-unknown`
- `src/wasm.rs`: Exposes `WasmAST` class to JavaScript via wasm-bindgen
- API: `new WasmAST(jsonStr)`, `getSourceUnits()`, `getNodeType(id)`, `getNodeJSON(id)`,
  `getChildren(id)`, `getParent(id)`, `writeNode(id)`, `nodeCount()`, `hasNode(id)`
- Release profile optimized for size: opt-level="z", lto=true, codegen-units=1, strip=true

### Implementation Status
All 11 tasks COMPLETE:
1. Project structure, CLAUDE.md, Cargo.toml
2. Core AST types: constants, enums, source location
3. ASTNode base, ASTContext, node hierarchy
4. All 77 node types (declarations, expressions, statements, types, meta, yul)
5. AST Reader with Modern + Legacy processor support
6. Post-processing pipeline (BuiltinNormalizer, TypeIdentifierNormalizer)
7. Type system (TypeNode, inference, builtins, ABI encoding)
8. TypeIdentifier parser and system
9. AST Writer with source mapping (Solidity + Yul)
10. Dispatch, definitions, and cross-reference resolution
11. WASM target support
