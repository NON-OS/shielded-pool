# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The queue of paid notes
@notice A public `pay` appends its note commitment here; each proved
        transfer inserts up to four queued commitments, in order, as the
        first four leaves of its 8-leaf subtree. The proof binds the four
        leaf words, which the pool reads from this queue, so no transfer can
        skip, reorder or invent a queued note.
"""

K: constant(uint256) = 4

queued: public(HashMap[uint256, bytes32])
head: public(uint256)
tail: public(uint256)


@internal
def push(cm: bytes32) -> uint256:
    """Appends a commitment; returns its index."""
    i: uint256 = self.tail
    self.queued[i] = cm
    self.tail = i + 1
    return i


@internal
def take(k: uint256) -> bytes32[K]:
    """The next `k` commitments, zero past `k`, and advances the head. An
    empty leaf is the zero word."""
    h: uint256 = self.head
    assert k <= K and h + k <= self.tail, "queue"
    q: bytes32[K] = empty(bytes32[K])
    for i: uint256 in range(K):
        if i < k:
            q[i] = self.queued[h + i]
    self.head = h + k
    return q
