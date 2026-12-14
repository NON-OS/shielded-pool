# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The real withdrawal of vectors/reserve, built and proved by the core at the
first count of the reserve band, 2^23 - 2^20 (the last eighth of the 2^26
leaves): 100 units out to 0xbe..be, spending the two notes of the settlement
against the oldest root in the window. It settles; in the band a payment is
refused, and the same record and proof turned into a transfer with nothing
out is refused as "reserve" before the verifier, with nothing moved. The core
holds the vector to its pinned SHA-256 (core/tests/fixtures.rs)."""

import os

import boa
import pytest

import kit as K
import ref_record as sr
import test_verifier as tv
from test_window_real import deploy_at

FIX = os.path.join(tv.HERE, "vectors", "reserve")
BAND = 2**23 - 2**20


@pytest.fixture
def world():
    fx, proof = tv.load_fixture(FIX)
    assert (fx["count"], fx["root_index"]) == (BAND, BAND - 8191)
    with boa.env.anchor():
        yield fx, proof, deploy_at(fx)


def settle(pool, fx, proof, raw=None):
    pool.settle(raw or tv.record(fx), K.call(proof, fx["words"]), "0x" + fx["payee"], [], sender="0x" + fx["payee"])


def test_a_real_withdrawal_in_the_reserve_settles(world):
    fx, proof, pool = world
    r = sr.decode(tv.record(fx))
    to = "0x" + r["counterparty"].hex()
    assert r["amount_out"] == 100 and boa.env.get_balance(to) == 0
    settle(pool, fx, proof)
    assert pool.count() == BAND + 1 and pool.spent(r["nf0"]) and pool.spent(r["nf1"])
    assert boa.env.get_balance(to) + pool.owed(to, K.EMPTY) == K.base(100)


def test_in_the_reserve_a_payment_is_refused(world):
    _, _, pool = world
    boa.env.set_balance(boa.env.eoa, 10**24)
    with boa.reverts("reserve"):
        pool.pay(K.EMPTY, 7, [1, 2, 3, 4], os.urandom(1186), value=K.base(7))


def test_the_same_proof_with_nothing_out_is_refused_with_nothing_moved(world):
    fx, proof, pool = world
    r = sr.decode(tv.record(fx))
    r["amount_out"] = 0
    before = (boa.env.get_balance(pool.address), pool.count(), pool.spent(r["nf0"]), pool.spent(r["nf1"]))
    with boa.reverts("reserve"):
        settle(pool, fx, proof, sr.encode(r))
    assert (boa.env.get_balance(pool.address), pool.count(), pool.spent(r["nf0"]), pool.spent(r["nf1"])) == before
