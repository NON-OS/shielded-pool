# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The pool takes no fee. A deposit, a payment and a withdrawal move exactly
their amount, so the pool holds exactly what its notes are worth and not one
base unit more. Nothing in the pool can start a fee: it has no rate, no
receiver, no entry that pays anyone but a counterparty, a payee or a credited
recipient, and its code is the same after any sequence of calls."""

import json
import os
import subprocess
import sys

import boa
from hypothesis import given, settings, strategies as st

import kit as K
import ref_record as sr
from conftest import load


def me():
    return bytes.fromhex(boa.env.eoa[2:])


def fresh():
    nox = load("token.vy", 0)
    pool, _ = K.deploy()
    boa.env.set_balance(boa.env.eoa, 10**30)
    nox.mint(boa.env.eoa, 10**30)
    nox.approve(pool.address, 2**256 - 1)
    return nox, pool


@settings(max_examples=40, deadline=None)
@given(units=st.integers(1, sr.VALUE_LIMIT - 1), token=st.booleans())
def test_a_deposit_costs_its_amount_and_a_withdrawal_pays_it_whole(units, token):
    with boa.env.anchor():
        nox, pool = fresh()
        asset = bytes.fromhex(nox.address[2:]) if token else bytes(20)
        balance = (lambda a: nox.balanceOf(a)) if token else boa.env.get_balance
        before = balance(boa.env.eoa)
        K.settle(pool, K.record(pool, amount_in=units, asset=asset, to=me()), value=0 if token else K.base(units))
        K.new_tx()
        if token:
            assert before - balance(boa.env.eoa) == units * sr.UNIT
        assert balance(pool.address) == units * sr.UNIT
        out = os.urandom(20)
        K.settle(pool, K.record(pool, amount_out=units, asset=asset, to=out))
        K.new_tx()
        assert balance("0x" + out.hex()) == units * sr.UNIT
        assert balance(pool.address) == 0


@settings(max_examples=20, deadline=None)
@given(units=st.integers(1, sr.VALUE_LIMIT - 1), token=st.booleans())
def test_a_payment_costs_its_amount_and_one_base_unit_more_or_less_is_refused(units, token):
    with boa.env.anchor():
        nox, pool = fresh()
        if token:
            before = nox.balanceOf(boa.env.eoa)
            pool.pay(nox.address, units, [1, 2, 3, 4], os.urandom(1186))
            assert before - nox.balanceOf(boa.env.eoa) == units * sr.UNIT == nox.balanceOf(pool.address)
            return
        for wrong in (units * sr.UNIT - 1, units * sr.UNIT + 1):
            with boa.reverts("value"):
                pool.pay(K.EMPTY, units, [1, 2, 3, 4], os.urandom(1186), value=wrong)
        pool.pay(K.EMPTY, units, [1, 2, 3, 4], os.urandom(1186), value=units * sr.UNIT)
        assert boa.env.get_balance(pool.address) == units * sr.UNIT


def test_the_pool_has_no_rate_no_receiver_and_no_slot_for_either():
    out = subprocess.run([sys.executable, "-m", "vyper", "-p", K.SRC, "-f", "layout,abi",
                          os.path.join(K.SRC, "ShieldedPool.vy")], capture_output=True, text=True, check=True).stdout
    layout, abi = (json.loads(line) for line in out.strip().splitlines())
    slots = {m: set(names) for m, names in layout["storage_layout"].items()}
    assert slots == {"ring": {"ring", "count"}, "spend": {"spent"}, "payout": {"owed", "due"},
                     "queue": {"queued", "tail"}, "scale": {"unit_of"}}

    def names(d):
        return {k for k, v in d.items() if "type" in v} | {n for v in d.values() if "type" not in v for n in names(v)}

    assert names(layout["code_layout"]) == {"VERIFIER", "POSEIDON", "ENTRY_POINT"}
    entries = {f["name"] for f in abi if f["type"] == "function"}
    assert not {n for n in entries if "fee" in n.lower() or "receiver" in n.lower()}
    assert [i["type"] for f in abi if f["type"] == "constructor" for i in f["inputs"]] == K.POOL_TYPES


def test_the_code_survives_every_entry_and_the_pool_holds_what_its_notes_hold():
    nox, pool = fresh()
    code = boa.env.get_code(pool.address)
    asset = bytes.fromhex(nox.address[2:])
    held = {"eth": 0, "nox": 0}
    for k in range(30):
        kw = [{"amount_in": 3, "to": me()}, {"amount_in": 2, "asset": asset, "to": me()}, {},
              {"amount_out": 1, "to": os.urandom(20)}, {"amount_out": 1, "asset": asset, "to": os.urandom(20)}][k % 5]
        value = K.base(3) if k % 5 == 0 else 0
        K.settle(pool, K.record(pool, **kw), value=value)
        K.new_tx()
        held["eth"] += [3, 0, 0, -1, 0][k % 5]
        held["nox"] += [0, 2, 0, 0, -1][k % 5]
        if k % 4 == 3:
            token = k % 8 == 3
            pool.pay(nox.address if token else K.EMPTY, 2, [k, 1, 2, 3], os.urandom(1186),
                     value=0 if token else K.base(2))
            held["nox" if token else "eth"] += 2
    assert boa.env.get_code(pool.address) == code
    assert boa.env.get_balance(pool.address) == held["eth"] * sr.UNIT
    assert nox.balanceOf(pool.address) == held["nox"] * sr.UNIT
