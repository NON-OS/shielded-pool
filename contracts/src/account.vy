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

PROOF_MAX: constant(uint256) = 100000
# The calldata of the verifier call (check.vy): the selector, the offset, the
# 80 words, the proof length, and a proof of at most PROOF_MAX bytes padded to 32.
CALL_MAX: constant(uint256) = 4 + 32 + 2560 + 32 + (PROOF_MAX + 31) // 32 * 32
# The queue indices a transfer inserts, at most four (queue.vy).
IDX: constant(uint256) = 4
# abi_encode(record, call, idx): three offsets, then each part as its length
# word and its data padded to 32 bytes: the record, the call, and idx, at most
# IDX words.
SIGNATURE_MAX: constant(uint256) = 96 + 32 + 1536 + 32 + (CALL_MAX + 31) // 32 * 32 + 32 + 32 * IDX
# Its one layout: the length word of the record at 96, of the call at 1664,
# of idx right after the padded call.
SIG_RECORD: constant(uint256) = 96
SIG_CALL: constant(uint256) = SIG_RECORD + 32 + 1536
CLAIM_CALL: constant(uint256) = 68
MASK_128: constant(uint256) = 2**128 - 1
MASK_160: constant(uint256) = 2**160 - 1
MASK_192: constant(uint256) = 2**192 - 1
# Fixed gas for the calls into the EntryPoint, so GAS is read only directly
# before a call (ERC-7562 OP-012). A deposit or stake that runs short reverts.
DEPOSIT_GAS: constant(uint256) = 60000
# validateUserOp returns this when the proof, its signature, does not verify
# (ERC-4337 SIG_VALIDATION_FAILED).
SIG_VALIDATION_FAILED: constant(uint256) = 1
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
def max_cost(account_gas_limits: bytes32, pre_verification_gas: uint256, gas_fees: bytes32) -> uint256:
    """The most an operation with these gas fields can be charged, with no
    paymaster. The fields are passed alone: an internal argument is copied,
    and the operation carries the whole signature."""
    limits: uint256 = convert(account_gas_limits, uint256)
    gas: uint256 = (limits >> 128) + (limits & MASK_128) + pre_verification_gas
    return gas * (convert(gas_fees, uint256) & MASK_128)


@internal
@pure
def payee(entry_point: address, account_gas_limits: bytes32, pre_verification_gas: uint256,
          gas_fees: bytes32) -> address:
    """The payee word of a withdrawal by operation: the low 20 bytes of
    keccak256(abi.encode(entry point, accountGasLimits, preVerificationGas,
    gasFees)). The proof binds it, so it binds the gas fields: no one who
    carries the operation can raise its cost against the relay or cut the
    gas of its call."""
    h: bytes32 = keccak256(abi_encode(entry_point, account_gas_limits, pre_verification_gas, gas_fees))
    return convert(convert(h, uint256) & MASK_160, address)


@internal
@pure
def claim_call(who: address, asset: address) -> Bytes[CLAIM_CALL]:
    """The one call an operation may make: the payout of its own credit."""
    return abi_encode(who, asset, method_id=method_id("claim(address,address)"))


@internal
@pure
def layout(record_at: bytes32, call_at: bytes32, idx_at: bytes32, record_length: bytes32, n: uint256) -> uint256:
    """
    Where the length word of idx stands in a signature whose three offsets
    are `record_at`, `call_at` and `idx_at`, whose record length word is
    `record_length` and whose call is `n` bytes. Refused unless the offsets
    are those of abi_encode(record, call, idx) in its one layout. The pool
    reads the parts in place: decoding would copy the call twice.
    """
    assert convert(record_at, uint256) == SIG_RECORD and convert(call_at, uint256) == SIG_CALL, "signature"
    assert convert(record_length, uint256) == sr.RECORD and n <= CALL_MAX, "signature"
    at: uint256 = SIG_CALL + 32 + (n + 31) // 32 * 32
    assert convert(idx_at, uint256) == at, "signature"
    return at


@internal
@pure
def count(idx_length: bytes32, at: uint256, size: uint256) -> uint256:
    """The number of indices in a signature of `size` bytes whose idx length
    word `idx_length` stands at `at`; refused above IDX or unless idx ends the
    signature, nothing after it."""
    m: uint256 = convert(idx_length, uint256)
    assert m <= IDX and size == at + 32 + 32 * m, "signature"
    return m
