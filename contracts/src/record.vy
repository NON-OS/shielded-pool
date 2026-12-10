# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title A transfer's record and its checks
@notice A transfer is a fixed 1,506-byte record: a 272-byte packed header of
        fourteen big-endian fields, then 1,234 bytes of note ciphertext.
        Fields, with their sizes: the insert index n (4), the index of the
        root its memberships use (4), the new root R' its insert yields
        (32), two nullifiers and three commitments (32 each), relay and tip
        (8 each), asset (20), amount in and amount out (8 each),
        counterparty (20). No byte is
        padding, so the header has one encoding. Values are in units, each
        below 2**61: 10**9 wei for relay and tip, and for the amounts the
        figure of the asset (scale.vy); a record moves value in (a
        deposit from its counterparty) or out (a payout to it), never both.
        Roots, nullifiers and commitments are Goldilocks words: four 64-bit
        limbs, each below the modulus, so no value has two encodings.
"""

import tree as tree

WORDS: constant(uint256) = 14
NOTES: constant(uint256) = 1234
RECORD: constant(uint256) = 1506
VALUE_LIMIT: constant(uint256) = 2**61
# Wei per unit of relay and tip, which are always ETH.
UNIT: constant(uint256) = 10**9
P: constant(uint256) = 18446744069414584321

INSERT_INDEX: constant(uint256) = 0
ROOT_INDEX: constant(uint256) = 1
NEW_ROOT: constant(uint256) = 2
NF0: constant(uint256) = 3
NF1: constant(uint256) = 4
CM0: constant(uint256) = 5
CM1: constant(uint256) = 6
CM2: constant(uint256) = 7
RELAY: constant(uint256) = 8
TIP: constant(uint256) = 9
ASSET: constant(uint256) = 10
AMOUNT_IN: constant(uint256) = 11
AMOUNT_OUT: constant(uint256) = 12
COUNTERPARTY: constant(uint256) = 13
CIPHER: constant(uint256) = 272
# Each field's offset in the header and its size in bytes, in field order.
OFFSET: constant(uint256[WORDS]) = [0, 4, 8, 40, 72, 104, 136, 168, 200, 208, 216, 236, 244, 252]
SIZE: constant(uint256[WORDS]) = [4, 4, 32, 32, 32, 32, 32, 32, 8, 8, 20, 8, 8, 20]


@internal
@pure
def value_ok(v: bytes32) -> uint256:
    """A relay, tip or amount, refused at or above 2**61 units."""
    x: uint256 = convert(v, uint256)
    assert x < VALUE_LIMIT, "value range"
    return x


@internal
@pure
def index_ok(v: bytes32) -> uint256:
    """A transfer index, the 8-leaf subtree it inserts: below
    tree.INDEX_LIMIT, the number of subtrees in the tree."""
    x: uint256 = convert(v, uint256)
    assert x < tree.INDEX_LIMIT, "index range"
    return x


@internal
@pure
def field_ok(w: bytes32):
    """A Goldilocks word: four 64-bit limbs, each below the modulus."""
    x: uint256 = convert(w, uint256)
    for i: uint256 in range(4):
        assert (x >> (64 * i)) & (2**64 - 1) < P, "field word"


@internal
@pure
def address_of(w: bytes32) -> address:
    """An address field: 20 bytes, so every value is an address."""
    return convert(convert(w, uint256), address)


@internal
@pure
def one_way(amount_in: uint256, amount_out: uint256):
    """A record deposits or pays out, never both."""
    assert amount_in == 0 or amount_out == 0, "both ways"
