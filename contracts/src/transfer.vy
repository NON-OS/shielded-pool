# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title A transfer record, opened and checked
@notice Decodes a record's packed header, checks every field the pool reads
        and spends both nullifiers. Shared by `settle` and `validateUserOp`.
        The asset is ETH or any token. The membership root is a root in the
        ring's window, or, when the record names root index n + 1, the
        transfer's own new root R': a transfer may spend a note it inserts
        from the queue, and the proof bounds every input below the
        subtree's fifth leaf, so never one of its own outputs.
"""

import record as sr
import ring as ring
import spend as spend
import fee as fee_mod

uses: ring
uses: spend


struct Opened:
    w: bytes32[sr.WORDS]
    n: uint256
    r_mem: bytes32
    r_old: bytes32
    relay: uint256
    tip: uint256
    a_in: uint256
    a_out: uint256
    asset: address
    who: address
    cut_in: uint256
    cut_out: uint256


@internal
@view
def open(record: Bytes[sr.RECORD], sender: address) -> Opened:
    """
    @notice The record's checked fields, both nullifiers unspent and
            distinct, its public amounts in units and no fee yet (`priced`
            turns them into base units); nothing is written, so a proof that fails after it
            leaves no write behind. `spend_both` spends them once the proof
            is accepted.
    @param sender The account a deposit must come from.
    """
    assert len(record) == sr.RECORD, "record shape"
    w: bytes32[sr.WORDS] = empty(bytes32[sr.WORDS])
    w[0] = convert(convert(extract32(record, 0), uint256) >> 224, bytes32)
    w[1] = convert(convert(extract32(record, 4), uint256) >> 224, bytes32)
    w[2] = extract32(record, 8)
    w[3] = extract32(record, 40)
    w[4] = extract32(record, 72)
    w[5] = extract32(record, 104)
    w[6] = extract32(record, 136)
    w[7] = extract32(record, 168)
    w[8] = convert(convert(extract32(record, 200), uint256) >> 192, bytes32)
    w[9] = convert(convert(extract32(record, 208), uint256) >> 192, bytes32)
    w[10] = convert(convert(extract32(record, 216), uint256) >> 96, bytes32)
    w[11] = convert(convert(extract32(record, 236), uint256) >> 192, bytes32)
    w[12] = convert(convert(extract32(record, 244), uint256) >> 192, bytes32)
    w[13] = convert(convert(extract32(record, 252), uint256) >> 96, bytes32)
    n: uint256 = sr.index_ok(w[sr.INSERT_INDEX])
    assert n == ring.count, "stale"
    i: uint256 = sr.index_ok(w[sr.ROOT_INDEX])
    r_mem: bytes32 = w[sr.NEW_ROOT] if i == n + 1 else ring.root_at(i)
    r_old: bytes32 = ring.root_at(n)
    for k: uint256 in range(sr.NEW_ROOT, sr.CM2 + 1):
        sr.field_ok(w[k])
    a_in: uint256 = sr.value_ok(w[sr.AMOUNT_IN])
    a_out: uint256 = sr.value_ok(w[sr.AMOUNT_OUT])
    sr.one_way(a_in, a_out)
    asset: address = sr.address_of(w[sr.ASSET])
    who: address = sr.address_of(w[sr.COUNTERPARTY])
    if a_in > 0:
        assert who == sender, "depositor"
    spend.unspent(w[sr.NF0])
    spend.unspent(w[sr.NF1])
    assert w[sr.NF0] != w[sr.NF1], "spent"
    return Opened(
        w=w, n=n, r_mem=r_mem, r_old=r_old,
        relay=sr.value_ok(w[sr.RELAY]), tip=sr.value_ok(w[sr.TIP]),
        a_in=a_in, a_out=a_out, asset=asset, who=who,
        cut_in=0, cut_out=0,
    )


@internal
@pure
def priced(o: Opened, unit: uint256) -> Opened:
    """
    @notice The amounts `open` read in units, in base units of the asset
            (`unit` base units a unit, scale.vy) with the fee on each side.
    """
    p: Opened = o
    p.a_in = o.a_in * unit
    p.a_out = o.a_out * unit
    p.cut_in = fee_mod.of(p.a_in)
    p.cut_out = fee_mod.of(p.a_out)
    return p


@internal
def spend_both(o: Opened):
    """Spends the two nullifiers `open` checked."""
    spend.spend(o.w[sr.NF0])
    spend.spend(o.w[sr.NF1])
