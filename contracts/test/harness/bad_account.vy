# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# Test stand-in: an ERC-4337 account whose validation breaks ERC-7562, reading
# the block's timestamp and another contract's storage, so the tracer is
# shown to catch both.

interface Counter:
    def count() -> uint256: view

struct PackedUserOperation:
    sender: address
    nonce: uint256
    initCode: Bytes[1]
    callData: Bytes[68]
    accountGasLimits: bytes32
    preVerificationGas: uint256
    gasFees: bytes32
    paymasterAndData: Bytes[1]
    signature: Bytes[32]

OTHER: immutable(address)


@deploy
def __init__(other: address):
    OTHER = other


@external
def validateUserOp(op: PackedUserOperation, op_hash: bytes32, missing: uint256) -> uint256:
    assert block.timestamp > 0
    assert staticcall Counter(OTHER).count() >= 0
    return 0


@external
def ping():
    pass
