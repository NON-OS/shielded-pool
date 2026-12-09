# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The paid notes waiting to enter the tree
@notice A public `pay` writes its note commitment at the next index; each
        proved transfer names up to four pending indices and inserts their
        commitments, in the order named, as the first four leaves of its
        8-leaf subtree. The proof binds the four leaf words, which the pool
        reads from this map, so no transfer can invent a leaf, insert a note
        twice or insert one that was never paid.
@dev No order is imposed between pending notes: a transfer names any pending
     index, so no number of other payments delays a note. A take clears each
     slot it reads, so a slot is written once by `push` and once by `take`,
     and an index is pending exactly while its slot is non-zero. A
     commitment of the zero word would be a Poseidon2 preimage of zero, which
     no payer can find.
"""

K: constant(uint256) = 4

# queued(i): the commitment of note i while it is pending; the zero word
# before its payment and after its insert.
queued: public(HashMap[uint256, bytes32])
# tail: the queue index the next payment takes, the number of payments made.
tail: public(uint256)


@internal
def push(cm: bytes32) -> uint256:
    """Writes a commitment at the next index; returns that index."""
    i: uint256 = self.tail
    self.queued[i] = cm
    self.tail = i + 1
    return i


@internal
@view
def read(idx: DynArray[uint256, K]) -> bytes32[K]:
    """The commitments `take` returns for `idx`, refused as it refuses, with
    no slot cleared: for a check that must leave no write if it fails."""
    q: bytes32[K] = empty(bytes32[K])
    for j: uint256 in range(K):
        if j >= len(idx):
            break
        q[j] = self.queued[idx[j]]
        assert q[j] != empty(bytes32), "queue"
        for i: uint256 in range(K):
            if i >= j:
                break
            assert idx[i] != idx[j], "queue"
    return q


@internal
def take(idx: DynArray[uint256, K]) -> bytes32[K]:
    """The commitments at the named indices, in the order named, zero past
    len(idx), each slot cleared as it is read. Refused unless every index is
    pending: an unpaid index, an inserted one and a repeated one all read
    the zero word."""
    q: bytes32[K] = empty(bytes32[K])
    for j: uint256 in range(K):
        if j >= len(idx):
            break
        i: uint256 = idx[j]
        cm: bytes32 = self.queued[i]
        assert cm != empty(bytes32), "queue"
        q[j] = cm
        self.queued[i] = empty(bytes32)
    return q
