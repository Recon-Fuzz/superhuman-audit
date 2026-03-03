// SPDX-License-Identifier: MIT
pragma solidity >=0.6.0;

import "./Panic.sol";

library Utils {
    /// Check if a revert reason matches an expected error string.
    function checkError(bytes memory err, string memory expected) internal pure returns (bool) {
        if (err.length < 4) return false;

        // Check for Error(string) — selector 0x08c379a0
        bytes4 selector;
        assembly {
            selector := mload(add(err, 32))
        }

        if (selector == bytes4(0x08c379a0)) {
            // Decode the string from Error(string)
            if (err.length < 68) return false;
            string memory reason;
            assembly {
                reason := add(err, 68)
            }
            return keccak256(bytes(reason)) == keccak256(bytes(expected));
        }

        // Check for Panic(uint256) — selector 0x4e487b71
        if (selector == bytes4(0x4e487b71)) {
            if (err.length < 36) return false;
            uint256 code;
            assembly {
                code := mload(add(err, 36))
            }
            return keccak256(bytes(expected)) == keccak256(bytes(Panic.panicCodeToString(code)));
        }

        return false;
    }
}
