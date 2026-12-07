# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The public words a transfer's proof is checked against
@notice 80 Goldilocks words: chain id (1), pool (5), payee (5), R_old (4),
        R_mem (4), R' (4), the subtree index n (1), nf0, nf1, cm0, cm1, cm2
        (4 each), relay, tip, amount in, amount out (1 each), the asset in
        three limbs of 56, 56 and 48 bits (3), counterparty (5), c (8), and
        the four queued leaves q0..q3 (4 each). Field words are four 64-bit
        limbs, low first, each checked below the modulus; addresses and c
        are 32-bit limbs, low first.
"""

import record as sr

PUB: constant(uint256) = 80
MASK_56: constant(uint256) = 2**56 - 1


@internal
@view
def words(payee: address, r_old: bytes32, r_mem: bytes32, rec: bytes32[14], c: bytes32,
          q: bytes32[4]) -> uint256[PUB]:
    """The 80 public words, filled in place."""
    o: uint256[PUB] = empty(uint256[PUB])
    o[0] = chain.id
    me: uint256 = convert(self, uint256)
    pay: uint256 = convert(payee, uint256)
    who: uint256 = convert(rec[sr.COUNTERPARTY], uint256)
    for i: uint256 in range(5):
        o[1 + i] = (me >> (32 * i)) & (2**32 - 1)
        o[6 + i] = (pay >> (32 * i)) & (2**32 - 1)
        o[51 + i] = (who >> (32 * i)) & (2**32 - 1)
    old: uint256 = convert(r_old, uint256)
    mem: uint256 = convert(r_mem, uint256)
    new: uint256 = convert(rec[sr.NEW_ROOT], uint256)
    for i: uint256 in range(4):
        o[11 + i] = (old >> (64 * i)) & (2**64 - 1)
        o[15 + i] = (mem >> (64 * i)) & (2**64 - 1)
        o[19 + i] = (new >> (64 * i)) & (2**64 - 1)
    o[23] = convert(rec[sr.INSERT_INDEX], uint256)
    for j: uint256 in range(5):
        x: uint256 = convert(rec[sr.NF0 + j], uint256)
        for i: uint256 in range(4):
            o[24 + 4 * j + i] = (x >> (64 * i)) & (2**64 - 1)
    o[44] = convert(rec[sr.RELAY], uint256)
    o[45] = convert(rec[sr.TIP], uint256)
    o[46] = convert(rec[sr.AMOUNT_IN], uint256)
    o[47] = convert(rec[sr.AMOUNT_OUT], uint256)
    asset: uint256 = convert(rec[sr.ASSET], uint256)
    o[48] = asset & MASK_56
    o[49] = (asset >> 56) & MASK_56
    o[50] = asset >> 112
    h: uint256 = convert(c, uint256)
    for i: uint256 in range(8):
        o[56 + i] = (h >> (32 * i)) & (2**32 - 1)
    for j: uint256 in range(4):
        x: uint256 = convert(q[j], uint256)
        for i: uint256 in range(4):
            o[64 + 4 * j + i] = (x >> (64 * i)) & (2**64 - 1)
    return o
