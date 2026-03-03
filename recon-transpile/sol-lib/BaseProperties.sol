// SPDX-License-Identifier: MIT
pragma solidity >=0.6.0;

import "./BaseSetup.sol";
import "./CryticAsserts.sol";

abstract contract BaseProperties is BaseSetup, CryticAsserts {
    // Composition point for invariant properties.
    // Users extend this to add invariant_* functions.
}
