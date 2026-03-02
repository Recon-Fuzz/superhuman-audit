// SPDX-License-Identifier: MIT
pragma solidity >=0.6.0;

import "./Hevm.sol";

abstract contract ActorManager {
    address internal _currentActor;
    address[] internal _actorList;

    function _addActor(address actor) internal {
        _actorList.push(actor);
        if (_currentActor == address(0)) {
            _currentActor = actor;
        }
    }

    function _getActor() internal view returns (address) {
        return _currentActor;
    }

    function _getActors() internal view returns (address[] memory) {
        return _actorList;
    }

    function _switchActor(uint256 entropy) internal {
        require(_actorList.length > 0, "ActorManager: no actors");
        uint256 idx = entropy % _actorList.length;
        _currentActor = _actorList[idx];
    }

    modifier asActor() {
        vm.prank(_currentActor);
        _;
    }
}
