// SPDX-License-Identifier: MIT
pragma solidity >=0.6.0;

import "./Asserts.sol";
import "./Hevm.sol";

contract CryticAsserts is Asserts {
    function t(bool b, string memory reason) internal override {
        if (!b) {
            emit AssertionFailed(reason);
            assert(false);
        }
    }

    function gt(uint256 a, uint256 b, string memory reason) internal override {
        if (!(a > b)) {
            emit AssertionFailed(reason);
            assert(false);
        }
    }

    function gte(uint256 a, uint256 b, string memory reason) internal override {
        if (!(a >= b)) {
            emit AssertionFailed(reason);
            assert(false);
        }
    }

    function lt(uint256 a, uint256 b, string memory reason) internal override {
        if (!(a < b)) {
            emit AssertionFailed(reason);
            assert(false);
        }
    }

    function lte(uint256 a, uint256 b, string memory reason) internal override {
        if (!(a <= b)) {
            emit AssertionFailed(reason);
            assert(false);
        }
    }

    function eq(uint256 a, uint256 b, string memory reason) internal override {
        if (!(a == b)) {
            emit AssertionFailed(reason);
            assert(false);
        }
    }

    function between(uint256 value, uint256 low, uint256 high) internal override returns (uint256) {
        if (value < low || value > high) {
            uint256 range = high - low + 1;
            return low + (value % range);
        }
        return value;
    }

    function precondition(bool p) internal override {
        vm.assume(p);
    }
}
