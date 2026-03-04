use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IERC20Errors {}
impl IERC20Errors {
    pub fn new() -> Self {
        Self {}
    }
    pub fn ERROR_ERC20INSUFFICIENTBALANCE() -> [u8; 4] {
        abi::function_selector("ERC20InsufficientBalance(address,uint256,uint256)")
    }
    pub fn ERROR_ERC20INVALIDSENDER() -> [u8; 4] {
        abi::function_selector("ERC20InvalidSender(address)")
    }
    pub fn ERROR_ERC20INVALIDRECEIVER() -> [u8; 4] {
        abi::function_selector("ERC20InvalidReceiver(address)")
    }
    pub fn ERROR_ERC20INSUFFICIENTALLOWANCE() -> [u8; 4] {
        abi::function_selector("ERC20InsufficientAllowance(address,uint256,uint256)")
    }
    pub fn ERROR_ERC20INVALIDAPPROVER() -> [u8; 4] {
        abi::function_selector("ERC20InvalidApprover(address)")
    }
    pub fn ERROR_ERC20INVALIDSPENDER() -> [u8; 4] {
        abi::function_selector("ERC20InvalidSpender(address)")
    }
}
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IERC721Errors {}
impl IERC721Errors {
    pub fn new() -> Self {
        Self {}
    }
    pub fn ERROR_ERC721INVALIDOWNER() -> [u8; 4] {
        abi::function_selector("ERC721InvalidOwner(address)")
    }
    pub fn ERROR_ERC721NONEXISTENTTOKEN() -> [u8; 4] {
        abi::function_selector("ERC721NonexistentToken(uint256)")
    }
    pub fn ERROR_ERC721INCORRECTOWNER() -> [u8; 4] {
        abi::function_selector("ERC721IncorrectOwner(address,uint256,address)")
    }
    pub fn ERROR_ERC721INVALIDSENDER() -> [u8; 4] {
        abi::function_selector("ERC721InvalidSender(address)")
    }
    pub fn ERROR_ERC721INVALIDRECEIVER() -> [u8; 4] {
        abi::function_selector("ERC721InvalidReceiver(address)")
    }
    pub fn ERROR_ERC721INSUFFICIENTAPPROVAL() -> [u8; 4] {
        abi::function_selector("ERC721InsufficientApproval(address,uint256)")
    }
    pub fn ERROR_ERC721INVALIDAPPROVER() -> [u8; 4] {
        abi::function_selector("ERC721InvalidApprover(address)")
    }
    pub fn ERROR_ERC721INVALIDOPERATOR() -> [u8; 4] {
        abi::function_selector("ERC721InvalidOperator(address)")
    }
}
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IERC1155Errors {}
impl IERC1155Errors {
    pub fn new() -> Self {
        Self {}
    }
    pub fn ERROR_ERC1155INSUFFICIENTBALANCE() -> [u8; 4] {
        abi::function_selector("ERC1155InsufficientBalance(address,uint256,uint256,uint256)")
    }
    pub fn ERROR_ERC1155INVALIDSENDER() -> [u8; 4] {
        abi::function_selector("ERC1155InvalidSender(address)")
    }
    pub fn ERROR_ERC1155INVALIDRECEIVER() -> [u8; 4] {
        abi::function_selector("ERC1155InvalidReceiver(address)")
    }
    pub fn ERROR_ERC1155MISSINGAPPROVALFORALL() -> [u8; 4] {
        abi::function_selector("ERC1155MissingApprovalForAll(address,address)")
    }
    pub fn ERROR_ERC1155INVALIDAPPROVER() -> [u8; 4] {
        abi::function_selector("ERC1155InvalidApprover(address)")
    }
    pub fn ERROR_ERC1155INVALIDOPERATOR() -> [u8; 4] {
        abi::function_selector("ERC1155InvalidOperator(address)")
    }
    pub fn ERROR_ERC1155INVALIDARRAYLENGTH() -> [u8; 4] {
        abi::function_selector("ERC1155InvalidArrayLength(uint256,uint256)")
    }
}
