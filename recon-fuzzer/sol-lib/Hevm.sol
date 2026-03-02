// SPDX-License-Identifier: MIT
pragma solidity >=0.6.0;

interface IHevm {
    function warp(uint256) external;
    function roll(uint256) external;
    function prank(address) external;
    function startPrank(address) external;
    function stopPrank() external;
    function deal(address, uint256) external;
    function assume(bool) external;
    function store(address, bytes32, bytes32) external;
    function load(address, bytes32) external returns (bytes32);
    function label(address, string calldata) external;
    function fee(uint256) external;
    function chainId(uint256) external;
    function coinbase(address) external;
}

IHevm constant vm = IHevm(0x7109709ECfa91a80626fF3989D68f67F5b1DD12D);
