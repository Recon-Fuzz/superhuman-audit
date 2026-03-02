// SPDX-License-Identifier: MIT
pragma solidity >=0.6.0;

library Panic {
    string constant ASSERTION = "Panic: assertion";
    string constant ARITHMETIC = "Panic: arithmetic";
    string constant DIVISION_BY_ZERO = "Panic: division by zero";
    string constant ENUM_CONVERSION = "Panic: enum conversion";
    string constant STORAGE_ENCODING = "Panic: storage encoding";
    string constant EMPTY_ARRAY_POP = "Panic: empty array pop";
    string constant ARRAY_OUT_OF_BOUNDS = "Panic: array out of bounds";
    string constant MEMORY_TOO_LARGE = "Panic: memory too large";
    string constant ZERO_INIT_VARIABLE = "Panic: zero init variable";

    function panicCodeToString(uint256 code) internal pure returns (string memory) {
        if (code == 0x01) return ASSERTION;
        if (code == 0x11) return ARITHMETIC;
        if (code == 0x12) return DIVISION_BY_ZERO;
        if (code == 0x21) return ENUM_CONVERSION;
        if (code == 0x22) return STORAGE_ENCODING;
        if (code == 0x31) return EMPTY_ARRAY_POP;
        if (code == 0x32) return ARRAY_OUT_OF_BOUNDS;
        if (code == 0x41) return MEMORY_TOO_LARGE;
        if (code == 0x51) return ZERO_INIT_VARIABLE;
        return "Panic: unknown";
    }
}
