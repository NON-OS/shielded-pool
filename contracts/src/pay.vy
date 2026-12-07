# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title A public payment's note commitment
@notice `pay` takes the recipient's owner tag t = H_T(pk, r), which the
        payer's wallet derives from the recipient's address and a fresh r,
        and the pool computes the note's commitment itself:
        cm = H_CM(t, v, asset), the Poseidon2 sponge with tag 1 over the
        four lanes of t, the value v in units and the asset's three limbs
        (56, 56 and 48 bits of its address, low first; all zero for ETH).
        The amount is bound without a proof: the commitment can only open
        to the value the pool received.
"""

import record as sr

interface Poseidon2:
    def hash(tag: uint256, x: DynArray[uint256, 8]) -> uint256[4]: pure

TAG_CM: constant(uint256) = 1
MASK_56: constant(uint256) = 2**56 - 1


@internal
@view
def commit(poseidon: address, t: uint256[4], units: uint256, asset: address) -> bytes32:
    """The note commitment for `units` of `asset` owned under tag `t`."""
    for i: uint256 in range(4):
        assert t[i] < sr.P, "tag"
    assert units > 0 and units < sr.VALUE_LIMIT, "value range"
    a: uint256 = convert(asset, uint256)
    lanes: uint256[4] = staticcall Poseidon2(poseidon).hash(
        TAG_CM, [t[0], t[1], t[2], t[3], units, a & MASK_56, (a >> 56) & MASK_56, a >> 112])
    return convert(lanes[0] | (lanes[1] << 64) | (lanes[2] << 128) | (lanes[3] << 192), bytes32)
