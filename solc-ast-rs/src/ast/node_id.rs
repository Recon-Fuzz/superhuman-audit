/// Unique identifier for an AST node within a context.
/// Corresponds to the `id` field in Solc JSON output.
/// A value of -1 indicates a builtin reference.
pub type NodeId = i64;

/// Sentinel value indicating a builtin reference (e.g., msg.sender, block.number).
pub const BUILTIN_ID: NodeId = -1;
