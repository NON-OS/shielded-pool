# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title A public payment's note commitment
@notice `pay` takes the owner tag t = compress(pk, [r0, r1, r2, 6]) of the
        recipient, which the wallet of the payer derives from the address of
        the recipient and a fresh three-lane r, and the pool computes the
        commitment of the note itself: cm = compress(t, [v, a0, a1,
        a2 + 2^48]), one Poseidon2 permutation over the four lanes of t, the
        value v in units and the three limbs of the asset (56, 56 and 48 bits
        of its address, low first; all zero for ETH), the top limb in lane 7
        under the commitment tag 1. The Poseidon2 contract refuses a lane of
        t at or above p, a value at or above 2^61 and a limb past its width.
        The amount is bound without a proof: the commitment can only open to
        the value the pool received.
"""

import record as sr

interface Poseidon2:
    def commit(t: uint256[4], v: uint256, asset: uint256[3]) -> uint256[4]: pure

MASK_56: constant(uint256) = 2**56 - 1


@internal
@view
def commit(poseidon: address, t: uint256[4], units: uint256, asset: address) -> bytes32:
    """The note commitment for `units` of `asset` owned under tag `t`."""
    for i: uint256 in range(4):
        assert t[i] < sr.P, "tag"
    assert units > 0 and units < sr.VALUE_LIMIT, "value range"
    a: uint256 = convert(asset, uint256)
    lanes: uint256[4] = staticcall Poseidon2(poseidon).commit(t, units, [a & MASK_56, (a >> 56) & MASK_56, a >> 112])
    return convert(lanes[0] | (lanes[1] << 64) | (lanes[2] << 128) | (lanes[3] << 192), bytes32)
