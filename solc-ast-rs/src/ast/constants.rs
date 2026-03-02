use serde::{Deserialize, Serialize};

/// Whether a reference is to a user-defined or built-in entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExternalReferenceType {
    UserDefined,
    Builtin,
}

/// Data location for variables and parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DataLocation {
    Storage,
    Memory,
    #[serde(rename = "calldata")]
    CallData,
    Transient,
    Default,
}

impl std::fmt::Display for DataLocation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DataLocation::Storage => write!(f, "storage"),
            DataLocation::Memory => write!(f, "memory"),
            DataLocation::CallData => write!(f, "calldata"),
            DataLocation::Transient => write!(f, "transient"),
            DataLocation::Default => write!(f, "default"),
        }
    }
}

/// Function visibility levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FunctionVisibility {
    External,
    Public,
    Internal,
    Private,
    Default,
}

impl std::fmt::Display for FunctionVisibility {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FunctionVisibility::External => write!(f, "external"),
            FunctionVisibility::Public => write!(f, "public"),
            FunctionVisibility::Internal => write!(f, "internal"),
            FunctionVisibility::Private => write!(f, "private"),
            FunctionVisibility::Default => write!(f, "default"),
        }
    }
}

/// Function state mutability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FunctionStateMutability {
    Pure,
    View,
    Constant,
    Payable,
    #[serde(rename = "nonpayable")]
    NonPayable,
}

impl std::fmt::Display for FunctionStateMutability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FunctionStateMutability::Pure => write!(f, "pure"),
            FunctionStateMutability::View => write!(f, "view"),
            FunctionStateMutability::Constant => write!(f, "constant"),
            FunctionStateMutability::Payable => write!(f, "payable"),
            FunctionStateMutability::NonPayable => write!(f, "nonpayable"),
        }
    }
}

/// State variable visibility levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StateVariableVisibility {
    Public,
    Internal,
    Private,
    Default,
}

impl std::fmt::Display for StateVariableVisibility {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StateVariableVisibility::Public => write!(f, "public"),
            StateVariableVisibility::Internal => write!(f, "internal"),
            StateVariableVisibility::Private => write!(f, "private"),
            StateVariableVisibility::Default => write!(f, "default"),
        }
    }
}

/// Variable mutability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mutability {
    Mutable,
    Immutable,
    Constant,
}

impl std::fmt::Display for Mutability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Mutability::Mutable => write!(f, "mutable"),
            Mutability::Immutable => write!(f, "immutable"),
            Mutability::Constant => write!(f, "constant"),
        }
    }
}

/// Contract kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ContractKind {
    Contract,
    Library,
    Interface,
}

impl std::fmt::Display for ContractKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ContractKind::Contract => write!(f, "contract"),
            ContractKind::Library => write!(f, "library"),
            ContractKind::Interface => write!(f, "interface"),
        }
    }
}

/// Function kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FunctionKind {
    #[serde(rename = "constructor")]
    Constructor,
    #[serde(rename = "function")]
    Function,
    #[serde(rename = "receive")]
    Receive,
    #[serde(rename = "fallback")]
    Fallback,
    #[serde(rename = "freeFunction")]
    Free,
}

impl std::fmt::Display for FunctionKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FunctionKind::Constructor => write!(f, "constructor"),
            FunctionKind::Function => write!(f, "function"),
            FunctionKind::Receive => write!(f, "receive"),
            FunctionKind::Fallback => write!(f, "fallback"),
            FunctionKind::Free => write!(f, "freeFunction"),
        }
    }
}

/// Function call kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FunctionCallKind {
    FunctionCall,
    TypeConversion,
    StructConstructorCall,
}

impl std::fmt::Display for FunctionCallKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FunctionCallKind::FunctionCall => write!(f, "functionCall"),
            FunctionCallKind::TypeConversion => write!(f, "typeConversion"),
            FunctionCallKind::StructConstructorCall => write!(f, "structConstructorCall"),
        }
    }
}

/// Modifier invocation kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ModifierInvocationKind {
    ModifierInvocation,
    BaseConstructorSpecifier,
}

/// Literal kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LiteralKind {
    Number,
    Bool,
    String,
    HexString,
    UnicodeString,
}

impl std::fmt::Display for LiteralKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LiteralKind::Number => write!(f, "number"),
            LiteralKind::Bool => write!(f, "bool"),
            LiteralKind::String => write!(f, "string"),
            LiteralKind::HexString => write!(f, "hexString"),
            LiteralKind::UnicodeString => write!(f, "unicodeString"),
        }
    }
}

/// Ether denomination unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EtherUnit {
    Wei,
    #[serde(rename = "gwei")]
    GWei,
    Szabo,
    Finney,
    Ether,
}

impl std::fmt::Display for EtherUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EtherUnit::Wei => write!(f, "wei"),
            EtherUnit::GWei => write!(f, "gwei"),
            EtherUnit::Szabo => write!(f, "szabo"),
            EtherUnit::Finney => write!(f, "finney"),
            EtherUnit::Ether => write!(f, "ether"),
        }
    }
}

/// Time denomination unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TimeUnit {
    Seconds,
    Minutes,
    Hours,
    Days,
    Weeks,
    Years,
}

impl std::fmt::Display for TimeUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TimeUnit::Seconds => write!(f, "seconds"),
            TimeUnit::Minutes => write!(f, "minutes"),
            TimeUnit::Hours => write!(f, "hours"),
            TimeUnit::Days => write!(f, "days"),
            TimeUnit::Weeks => write!(f, "weeks"),
            TimeUnit::Years => write!(f, "years"),
        }
    }
}

/// Combined subdenomination (used by Literal).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Subdenomination {
    Ether(EtherUnit),
    Time(TimeUnit),
}

impl std::fmt::Display for Subdenomination {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Subdenomination::Ether(u) => write!(f, "{u}"),
            Subdenomination::Time(u) => write!(f, "{u}"),
        }
    }
}

/// Raw comment kind (used in comment parsing).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RawCommentKind {
    #[serde(rename = "single_line")]
    SingleLineComment,
    #[serde(rename = "block_comment")]
    BlockComment,
    #[serde(rename = "line_group_natspec")]
    LineGroupNatSpec,
    #[serde(rename = "block_natspec")]
    BlockNatSpec,
}

/// Address state mutability (payable vs nonpayable).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AddressPayability {
    #[serde(rename = "nonpayable")]
    NonPayable,
    #[serde(rename = "payable")]
    Payable,
}

impl Default for AddressPayability {
    fn default() -> Self {
        AddressPayability::NonPayable
    }
}

impl std::fmt::Display for AddressPayability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AddressPayability::NonPayable => write!(f, "nonpayable"),
            AddressPayability::Payable => write!(f, "payable"),
        }
    }
}
