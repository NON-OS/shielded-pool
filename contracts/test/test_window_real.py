# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The real transfer of vectors/window, built and proved by the core: two
notes spent at n = 8,194 against the root at index 3, the oldest of the 8,192
roots the ring keeps at that count. It settles; the same record and proof
naming root index 2, one root older and out of the window, is refused as
"root window" with nothing moved. The pool holds R_old at ring slot
8,194 mod 8,192 and R_mem at slot 3, as 8,194 transfers would have left them.

The reserve band (the last eighth of 2^26 leaves) stays covered by the stand-in
proofs of test_reserve.py: the count is a public word, so a real proof there
needs a tree of 7 * 2^20 subtrees, minutes and about half a gigabyte for every
run of the core fixture test."""

import os

import boa
import pytest
from eth_utils import keccak

import kit as K
import ref_record as sr
import test_verifier as tv

FIX = os.path.join(tv.HERE, "vectors", "window")
RING = 8192


def slot(i):
    return int.from_bytes(keccak((0).to_bytes(32, "big") + (i % RING).to_bytes(32, "big")), "big")


def deploy_at(fx):
    """The real pool at the address of `fx`, its count and ring as `count`
    transfers would have left them: R_old at the count, R_mem at the root
    index, and ETH to pay out."""
    boa.env.evm.patch.chain_id = fx["chain_id"]
    pool, _ = K.deploy(verifier=tv.verifier(), override_address="0x" + fx["pool"])
    boa.env.set_storage(pool.address, 1, fx["count"])
    boa.env.set_balance(pool.address, 10**20)
    for i, at in ((fx["count"], 11), (fx["root_index"], 15)):
        boa.env.set_storage(pool.address, slot(i), int.from_bytes(tv.word(fx["words"], at), "big"))
    return pool


@pytest.fixture
def world():
    fx, proof = tv.load_fixture(FIX)
    assert (fx["count"], fx["root_index"]) == (8194, 3)
    with boa.env.anchor():
        yield fx, proof, deploy_at(fx)


def state(pool, fx):
    r = sr.decode(tv.record(fx))
    return (boa.env.get_balance(pool.address), boa.env.get_balance("0x" + fx["payee"]), pool.count(),
            pool.spent(r["nf0"]), pool.spent(r["nf1"]))


def test_the_oldest_root_in_the_window_settles(world):
    fx, proof, pool = world
    assert pool.root(fx["root_index"]) == tv.word(fx["words"], 15)
    assert tv.word(fx["words"], 11) != tv.word(fx["words"], 15)
    pool.settle(tv.record(fx), K.call(proof, fx["words"]), "0x" + fx["payee"], [], sender="0x" + fx["payee"])
    assert pool.count() == fx["count"] + 1
    r = sr.decode(tv.record(fx))
    assert pool.spent(r["nf0"]) and pool.spent(r["nf1"])


def test_one_root_older_is_refused_with_nothing_moved(world):
    fx, proof, pool = world
    r = sr.decode(tv.record(fx))
    r["root_index"] = fx["count"] - RING
    before = state(pool, fx)
    with boa.reverts("root window"):
        pool.settle(sr.encode(r), K.call(proof, fx["words"]), "0x" + fx["payee"], [], sender="0x" + fx["payee"])
    assert state(pool, fx) == before
