# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The real deposit of vectors/deposit (the settlement with 100 units in from
its counterparty 0xde..de, built and proved by the core): it settles when
sent by the counterparty with the amount and 0.3% on top, and is refused,
with nothing moved, when sent by another account ("depositor"), with any
other value ("value"), with the amount changed against the proof ("words")
or with one bit of its proof flipped ("proof")."""

import os

import boa
import pytest

import kit as K
import ref_record as sr
import test_verifier as tv

FIX = os.path.join(tv.HERE, "vectors", "deposit")


@pytest.fixture
def world():
    fx, proof = tv.load_fixture(FIX)
    boa.env.evm.patch.chain_id = fx["chain_id"]
    with boa.env.anchor():
        pool, _ = K.deploy(verifier=tv.verifier(), override_address="0x" + fx["pool"])
        tv.place(pool, fx)
        boa.env.set_balance(boa.env.eoa, 10**24)
        for p in fx["pays"]:
            pool.pay(K.EMPTY, p["units"], p["t"], os.urandom(1186), value=K.gross(p["units"]))
        who = "0x" + sr.decode(tv.record(fx))["counterparty"].hex()
        boa.env.set_balance(who, 10**24)
        yield fx, proof, pool, who


def state(pool, who, fx):
    r = sr.decode(tv.record(fx))
    return (boa.env.get_balance(pool.address), boa.env.get_balance(who), pool.count(),
            pool.spent(r["nf0"]), pool.spent(r["nf1"]), pool.queued(0), pool.queued(1))


def settle(pool, fx, proof, who, value, raw=None):
    pool.settle(raw or tv.record(fx), K.call(proof, fx["words"]), "0x" + fx["payee"], [0, 1], sender=who, value=value)


def test_the_real_deposit_settles(world):
    fx, proof, pool, who = world
    units = sr.decode(tv.record(fx))["amount_in"]
    assert units == 100
    before = boa.env.get_balance(pool.address)
    settle(pool, fx, proof, who, K.gross(units))
    assert pool.count() == fx["count"] + 1
    # The deposit and its fee stay in the pool; relay and tip go to the payee.
    w = fx["words"]
    assert boa.env.get_balance(pool.address) == before + K.gross(units) - (w[44] + w[45]) * sr.UNIT


@pytest.mark.parametrize("case,reason", [("sender", "depositor"), ("less", "value"), ("more", "value"),
                                         ("amount", "words"), ("proof", "proof")])
def test_a_changed_deposit_is_refused_with_nothing_moved(world, case, reason):
    fx, proof, pool, who = world
    units = sr.decode(tv.record(fx))["amount_in"]
    value, sender, raw = K.gross(units), who, None
    if case == "sender":
        sender = boa.env.eoa
    elif case == "less":
        value -= 1
    elif case == "more":
        value += 1
    elif case == "amount":
        r = sr.decode(tv.record(fx))
        r["amount_in"] = units + 1
        raw = sr.encode(r)
        value = K.gross(units + 1)
    else:
        bad = bytearray(proof)
        bad[30000] ^= 1
        proof = bytes(bad)
    before = state(pool, who, fx)
    with boa.reverts(reason):
        settle(pool, fx, proof, sender, value, raw)
    assert state(pool, who, fx) == before
