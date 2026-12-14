# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""What a real proof binds, on the real settlement of vectors/settle: a call
changed against its proof is refused with its exact reason, and after each
refusal the pool is as it was (its ETH, the balances of the payee and the
counterparty, the count, both nullifiers, the queued notes). The proof of
the record is the real one throughout, so each refusal is the pool
refusing, never a stand-in verifier. The same classes with stand-in proofs,
and the reserve band (which needs a proof at an index in the band), are in
test_pool.py and test_reserve.py."""

import os

import boa
import pytest

import kit as K
import ref_record as sr
import test_verifier as tv
from conftest import load_source

P = 2**64 - 2**32 + 1


@pytest.fixture
def world():
    fx, proof = tv.load_fixture(tv.FIX)
    boa.env.evm.patch.chain_id = fx["chain_id"]
    with boa.env.anchor():
        pool, _ = K.deploy(verifier=tv.verifier(), override_address="0x" + fx["pool"])
        tv.place(pool, fx)
        boa.env.set_balance(boa.env.eoa, 10**24)
        for p in fx["pays"]:
            pool.pay(K.EMPTY, p["units"], p["t"], os.urandom(1186), value=K.base(p["units"]))
        yield fx, proof, pool


def state(pool, fx):
    r = sr.decode(tv.record(fx))
    return (boa.env.get_balance(pool.address), boa.env.get_balance("0x" + fx["payee"]),
            boa.env.get_balance("0x" + r["counterparty"].hex()), pool.count(),
            pool.spent(r["nf0"]), pool.spent(r["nf1"]), pool.queued(0), pool.queued(1))


def refused(pool, fx, reason, raw=None, call=None, payee=None, idx=(0, 1), sender=None):
    """settle with the given parts (the real ones by default), sent by the
    payee unless `sender` is given, is refused with `reason`, and nothing
    moved."""
    raw = raw if raw is not None else tv.record(fx)
    call = call if call is not None else K.call(fx["proof"], fx["words"])
    payee = payee or "0x" + fx["payee"]
    before = state(pool, fx)
    with boa.reverts(reason):
        pool.settle(raw, call, payee, list(idx), sender=sender or payee)
    assert state(pool, fx) == before


def changed(raw, name, value):
    r = sr.decode(raw)
    r[name] = value
    return sr.encode(r)


@pytest.fixture
def fx(world):
    fx, proof, _ = world
    fx["proof"] = proof
    return fx


def test_the_real_call_settles(world, fx):
    _, _, pool = world
    pool.settle(tv.record(fx), K.call(fx["proof"], fx["words"]), "0x" + fx["payee"], [0, 1],
                sender="0x" + fx["payee"])
    assert pool.count() == fx["count"] + 1


def test_the_real_call_from_another_caller(world, fx):
    _, _, pool = world
    refused(pool, fx, "payee", sender=boa.env.generate_address("copier"))


def test_a_nullifier_reused_in_a_later_transaction(world, fx):
    _, _, pool = world
    pool.settle(tv.record(fx), K.call(fx["proof"], fx["words"]), "0x" + fx["payee"], [0, 1],
                sender="0x" + fx["payee"])
    K.new_tx()
    refused(pool, fx, "stale")
    # Back at the count of the record, the nullifiers alone refuse it.
    tv.place(pool, fx)
    refused(pool, fx, "spent")


def test_a_nullifier_reused_in_the_same_transaction(world, fx):
    _, _, pool = world
    twice = load_source("""
interface Pool:
    def settle(record: Bytes[1506], call: Bytes[72756], payee: address, idx: DynArray[uint256, 4]): nonpayable
@external
def go(pool: address, record: Bytes[1506], call: Bytes[72756], payee: address, idx: DynArray[uint256, 4]):
    extcall Pool(pool).settle(record, call, payee, idx)
    extcall Pool(pool).settle(record, call, payee, idx)
""", override_address="0x" + fx["payee"])
    before = state(pool, fx)
    with boa.reverts():
        twice.go(pool.address, tv.record(fx), K.call(fx["proof"], fx["words"]), "0x" + fx["payee"], [0, 1])
    assert state(pool, fx) == before


def test_a_root_out_of_the_window(world, fx):
    _, _, pool = world
    n = fx["count"]
    refused(pool, fx, "root window", raw=changed(tv.record(fx), "root_index", n + 2))
    if n >= 8192:
        refused(pool, fx, "root window", raw=changed(tv.record(fx), "root_index", n - 8192))


@pytest.mark.parametrize("name", ["amount_out", "relay", "tip", "asset", "counterparty", "new_root"])
def test_a_field_changed_against_the_proof(world, fx, name):
    _, _, pool = world
    r = sr.decode(tv.record(fx))
    if name in sr.ADDRESSES:
        value = bytes(19) + b"\x07"
    elif name == "new_root":
        value = (int.from_bytes(r[name], "big") ^ 1).to_bytes(32, "big")
    else:
        value = r[name] + 1
    refused(pool, fx, "words", raw=changed(tv.record(fx), name, value))


def test_another_payee(world, fx):
    _, _, pool = world
    other = boa.env.generate_address("other")
    refused(pool, fx, "words", payee=other, sender=other)


def test_a_replay_on_another_pool(fx):
    boa.env.evm.patch.chain_id = fx["chain_id"]
    with boa.env.anchor():
        other, _ = K.deploy(verifier=tv.verifier())
        tv.place(other, fx)
        boa.env.set_balance(boa.env.eoa, 10**24)
        for p in fx["pays"]:
            other.pay(K.EMPTY, p["units"], p["t"], os.urandom(1186), value=K.base(p["units"]))
        refused(other, fx, "words")


def test_a_replay_on_another_chain(world, fx):
    _, _, pool = world
    boa.env.evm.patch.chain_id = fx["chain_id"] + 1
    refused(pool, fx, "words")


def test_trailing_bytes_and_a_word_written_plus_p(world, fx):
    _, _, pool = world
    call = K.call(fx["proof"], fx["words"])
    refused(pool, fx, "shape", call=call + bytes(32))
    w = list(fx["words"])
    j = next(i for i, x in enumerate(w) if x < 2**64 - P)
    w[j] += P
    refused(pool, fx, "words", call=K.call(fx["proof"], w))
    # A field word of the record past p, its four limbs each checked.
    raw = bytearray(tv.record(fx))
    raw[sr.span("cm0")] = (P).to_bytes(8, "big") * 4
    refused(pool, fx, "field word", raw=bytes(raw))
