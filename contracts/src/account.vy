# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The pool as an ERC-4337 account: the operation and its checks
@notice The EntryPoint v0.7 operation the pool validates, and the pure checks
        `validateUserOp` applies to it.
"""

import record as sr

PROOF_MAX: constant(uint256) = 70000
# abi_encode(record, proof, k): two offsets, k, two lengths, both padded to 32 bytes.
SIGNATURE_MAX: constant(uint256) = 160 + 1536 + PROOF_MAX + 16
CLAIM_CALL: constant(uint256) = 68
MASK_128: constant(uint256) = 2**128 - 1
MASK_192: constant(uint256) = 2**192 - 1
# Fixed gas for the calls into the EntryPoint, so GAS is read only directly
# before a call (ERC-7562 OP-012). A deposit or stake that runs short reverts.
DEPOSIT_GAS: constant(uint256) = 60000
STAKE_GAS: constant(uint256) = 100000
# The pool has no unlockStake, so the stake is never released.
UNSTAKE_DELAY: constant(uint32) = 2592000


struct PackedUserOperation:
    sender: address
    nonce: uint256
    initCode: Bytes[1]
    callData: Bytes[CLAIM_CALL]
    accountGasLimits: bytes32
    preVerificationGas: uint256
    gasFees: bytes32
    paymasterAndData: Bytes[1]
    signature: Bytes[SIGNATURE_MAX]


@internal
@pure
def nonce(nf0: bytes32, nf1: bytes32) -> uint256:
    """One nonce key per nullifier pair, at sequence 0."""
    return (convert(keccak256(concat(nf0, nf1)), uint256) & MASK_192) << 64


@internal
@pure
def max_cost(op: PackedUserOperation) -> uint256:
    """The most the operation can be charged, with no paymaster."""
    limits: uint256 = convert(op.accountGasLimits, uint256)
    gas: uint256 = (limits >> 128) + (limits & MASK_128) + op.preVerificationGas
    return gas * (convert(op.gasFees, uint256) & MASK_128)


@internal
@pure
def claim_call(who: address, asset: address) -> Bytes[CLAIM_CALL]:
    """The one call an operation may make: the payout of its own credit."""
    return abi_encode(who, asset, method_id=method_id("claim(address,address)"))
