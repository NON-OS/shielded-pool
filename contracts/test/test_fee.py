# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The protocol fee (contracts/src/fee.vy): exactly 0.3% of every
public deposit, payment and withdrawal, nothing on a private transfer, paid
to a receiver fixed at construction. Nothing can change the rate or the
receiver: neither has a storage slot, no entry writes either, and the code
is the same after any sequence of calls. A receiver that refuses its fees
cannot stop anyone else."""

import json
import os
import sys
import subprocess

import boa
from hypothesis import given, settings, strategies as st

import kit as K
import ref_record as sr
from conftest import load, load_source

U = sr.UNIT
REJECT = """
# pragma version 0.4.3
@external
@payable
def __default__():
    raise "no"
"""


def me():
    return bytes.fromhex(boa.env.eoa[2:])


def fresh(receiver=None):
    nox = load("token.vy", 0)
    pool, _ = K.deploy(receiver=receiver)
    boa.env.set_balance(boa.env.eoa, 10**30)
    nox.mint(boa.env.eoa, 10**30)
    nox.approve(pool.address, 2**256 - 1)
    return nox, pool


def test_the_rate_is_three_per_thousand_with_no_rounding():
    assert K.FEE_PER_UNIT * 1000 == 3 * U
    _, pool = fresh()
    assert pool.FEE_BPS() == 30


@settings(max_examples=40, deadline=None)
@given(units=st.integers(1, sr.VALUE_LIMIT - 1), token=st.booleans())
def test_deposit_and_withdrawal_each_pay_exactly_their_fee(units, token):
    with boa.env.anchor():
        nox, pool = fresh()
        asset = bytes.fromhex(nox.address[2:]) if token else bytes(20)
        key = nox.address if token else K.EMPTY
        balance = (lambda a: nox.balanceOf(a)) if token else boa.env.get_balance
        before = balance(boa.env.eoa)
        K.settle(pool, K.record(pool, amount_in=units, asset=asset, to=me()), value=0 if token else K.gross(units))
        K.new_tx()
        if token:
            assert before - balance(boa.env.eoa) == K.gross(units)
        assert pool.fees(key) == units * K.FEE_PER_UNIT
        out = os.urandom(20)
        K.settle(pool, K.record(pool, amount_out=units, asset=asset, to=out))
        K.new_tx()
        assert balance("0x" + out.hex()) == K.net(units)
        assert pool.fees(key) == 2 * units * K.FEE_PER_UNIT == balance(pool.address)


def test_a_private_transfer_pays_no_protocol_fee():
    _, pool = fresh()
    K.settle(pool, K.record(pool, amount_in=10, to=me()), value=K.gross(10))
    K.new_tx()
    before = pool.fees(K.EMPTY)
    K.settle(pool, K.record(pool))
    assert pool.fees(K.EMPTY) == before


def test_anyone_sends_the_fees_to_the_receiver_and_one_unit_stays():
    nox, pool = fresh()
    K.settle(pool, K.record(pool, amount_in=10, to=me()), value=K.gross(10))
    K.new_tx()
    stranger = boa.env.generate_address("stranger")
    with boa.env.prank(stranger):
        pool.send_fees(K.EMPTY)
    assert boa.env.get_balance(K.RECEIVER) == 10 * K.FEE_PER_UNIT - 1
    assert pool.fees(K.EMPTY) == 1
    with boa.reverts("no fees"):
        pool.send_fees(K.EMPTY)
    with boa.reverts("no fees"):
        pool.send_fees(nox.address)


def test_a_refusing_receiver_stops_only_its_own_fees():
    rejecter = load_source(REJECT)
    _, pool = fresh(receiver=rejecter.address)
    K.settle(pool, K.record(pool, amount_in=10, to=me()), value=K.gross(10))
    K.new_tx()
    with boa.reverts():
        pool.send_fees(K.EMPTY)
    K.new_tx()
    out = os.urandom(20)
    K.settle(pool, K.record(pool, amount_out=4, to=out))
    assert boa.env.get_balance("0x" + out.hex()) == K.net(4)
    assert pool.fees(K.EMPTY) == 14 * K.FEE_PER_UNIT


def test_the_receiver_must_be_named():
    with boa.reverts("fee receiver"):
        K.deploy(receiver=K.EMPTY)


def test_neither_the_rate_nor_the_receiver_has_a_slot():
    out = subprocess.run([sys.executable, "-m", "vyper", "-p", K.SRC, "-f", "layout", os.path.join(K.SRC, "ShieldedPool.vy")],
                         capture_output=True, text=True, check=True).stdout
    layout = json.loads(out)
    slots = {m: set(names) for m, names in layout["storage_layout"].items()}
    assert slots == {"ring": {"ring", "count"}, "spend": {"spent"}, "payout": {"owed"}, "fee_mod": {"fees"},
                     "queue": {"queued", "tail"}, "scale": {"unit_of"}}

    def names(d):
        return {k for k, v in d.items() if "type" in v} | {n for v in d.values() if "type" not in v for n in names(v)}

    assert names(layout["code_layout"]) == {"VERIFIER", "POSEIDON", "FEE_RECEIVER", "ENTRY_POINT"}


def test_the_code_rate_and_receiver_survive_every_entry():
    nox, pool = fresh()
    code = boa.env.get_code(pool.address)
    asset = bytes.fromhex(nox.address[2:])
    for k in range(30):
        kw = [{"amount_in": 3, "to": me()}, {"amount_in": 2, "asset": asset, "to": me()}, {},
              {"amount_out": 1, "to": os.urandom(20)}, {"amount_out": 1, "asset": asset, "to": os.urandom(20)}][k % 5]
        value = K.gross(3) if k % 5 == 0 else 0
        K.settle(pool, K.record(pool, **kw), value=value)
        K.new_tx()
        if k % 4 == 3:
            pool.pay(nox.address if k % 8 == 3 else K.EMPTY, 2, [k, 1, 2, 3], os.urandom(1186),
                     value=0 if k % 8 == 3 else K.gross(2))
        if k % 7 == 6:
            pool.send_fees(K.EMPTY)
            pool.send_fees(nox.address)
            K.new_tx()
    assert boa.env.get_code(pool.address) == code
    assert pool.FEE_BPS() == 30 and pool.FEE_RECEIVER() == K.RECEIVER
