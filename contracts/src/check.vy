# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The transfer verifier, pinned through its entry
@notice One verifier for every proof the pool checks: a transfer and an
        ERC-4337 withdrawal. The pool takes the thin entry
        (contracts/verifier/entry.vy), checks its code hash, and reads the
        verifier address from it; the constructor of the entry refused any
        part or verifier code but the pinned build, and code never changes
        after deployment, so the pinning carries over.
        A transfer carries the complete calldata of the verifier call,
        verify(bytes,uint256[80]): the selector, the offset 2592, the 80
        public words, the proof length n and the proof padded with zeros to
        32 bytes. The pool checks that shape exactly and that the words are
        the ones it computes, then forwards the bytes as they are, with
        VERIFY_GAS: one copy of the proof, no second encoding.
"""

import account as aa
import statement as st

interface Entry:
    def VERIFIER() -> address: view

SELECTOR: constant(bytes4) = 0xe23272e3  # bytes4(keccak256("verify(bytes,uint256[80])"))
OFFSET: constant(uint256) = 32 * (1 + st.PUB)  # 2592: the proof follows the offset and the words
WORDS_AT: constant(uint256) = 36
LENGTH_AT: constant(uint256) = 4 + OFFSET  # 2596
HEAD: constant(uint256) = LENGTH_AT + 32  # 2628: the proof bytes start here
# Gas for the verifier, a constant so GAS is never read (ERC-7562 OP-012),
# above the cost of both the Yul verifier and the Vyper reference.
VERIFY_GAS: constant(uint256) = 4000000
# The answer is read up to 33 bytes, so one longer than 32 shows in its length.
ANSWER: constant(uint256) = 33

VERIFIER: public(immutable(address))


@deploy
def __init__(entry: address, entry_codehash: bytes32):
    assert entry.codehash == entry_codehash, "entry code"
    VERIFIER = staticcall Entry(entry).VERIFIER()


@internal
@view
def shape(head: Bytes[HEAD], size: uint256, last: bytes32, pub: uint256[st.PUB]):
    """
    Refuses a verifier calldata of `size` bytes, starting with `head` and
    ending with the word `last`, unless it is exactly verify(proof, pub)
    for a proof of at most PROOF_MAX bytes: the selector, the offset, the
    words of the pool, the length, zero padding and no byte more. The pool
    passes these parts and keeps the call itself in its own frame, so the
    proof is copied once: an internal argument would be copied again.
    """
    assert convert(slice(head, 0, 4), bytes4) == SELECTOR, "shape"
    assert convert(extract32(head, 4), uint256) == OFFSET, "shape"
    n: uint256 = convert(extract32(head, LENGTH_AT), uint256)
    assert n <= aa.PROOF_MAX, "shape"
    padded: uint256 = (n + 31) // 32 * 32
    assert size == HEAD + padded, "shape"
    if padded > n:
        assert convert(last, uint256) << (256 - 8 * (padded - n)) == 0, "shape"
    assert keccak256(slice(head, WORDS_AT, 32 * st.PUB)) == keccak256(abi_encode(pub)), "words"


@internal
@pure
def accepted(answer: Bytes[ANSWER]) -> bool:
    """Only exactly 32 bytes holding 1, the ABI true, is an acceptance."""
    return len(answer) == 32 and convert(extract32(answer, 0), uint256) == 1
