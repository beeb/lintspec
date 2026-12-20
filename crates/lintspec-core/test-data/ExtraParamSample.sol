// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

contract ExtraParamSample {
    /// @notice Two single-line comments
    /// @param a Does not exist
    function singleLine() external {}

    /**
     * @notice A blank line before the param
     *
     * @param b Does not exist
     */
    function blankLine() external {}

    /**
     * @notice Unicode text: déjà vu
     * @param c Does not exist
     */
    function unicode() external {}
}
