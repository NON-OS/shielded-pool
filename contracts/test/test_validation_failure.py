# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A proof that fails leaves the pool as it was (contracts/src/ShieldedPool.vy):
the real withdrawal of vectors/withdraw with one proof bit flipped returns
SIG_VALIDATION_FAILED from validateUserOp with every storage slot it touched
and the balance of the pool unchanged; a record naming one nullifier twice is
refused at open, before the proof; and a bundle of a failing and a good
operation is refused with AA24 on the failing one, after which the good one
alone settles. Found by the settle fuzz (fuzz_settle.py) in the draft that
made a failed proof return rather than revert, fixed before release."""

import os

import boa
import pytest
from eth_abi import encode
from eth_utils import keccak

import kit as K
import ref_record as sr
from test_account import OP, operation
from test_verifier import load_fixture, place, record, verifier
from tracer import tracing

FIX = os.path.join(os.path.dirname(os.path.abspath(__file__)), "vectors", "withdraw")
VGL, CGL, PVG, FEE = 5_000_000, 100_000, 2_500_000, 8 * 10**9


@pytest.fixture
def world():
    fx, proof = load_fixture(FIX)
    boa.env.evm.patch.chain_id = fx["chain_id"]
    with boa.env.anchor():
        pool, _ = K.deploy(verifier=verifier(), override_address="0x" + fx["pool"])
        place(pool, fx)
        boa.env.set_balance(pool.address, 10**18)
        yield fx, proof, pool


def flipped(proof):
    bad = bytearray(proof)
    bad[30000] ^= 1
    return bytes(bad)


def op_of(pool, fx, proof, raw=None):
    return operation(pool.address, raw or record(fx), K.call(proof, fx["words"]), [], vgl=VGL, cgl=CGL, pvg=PVG, fee=FEE)


def handle_ops(ops, bundler):
    data = keccak(f"handleOps({OP}[],address)".encode())[:4] + encode([f"{OP}[]", "address"], [ops, bundler])
    return boa.env.raw_call(K.ENTRY_POINT, sender=bundler, data=data, gas=30_000_000)


def test_a_failed_proof_leaves_every_slot_and_the_balance_as_they_were(world):
    """No SSTORE at all in the pool: _reserve and transfer.open are @view (the
    compiler refuses a write in either), queue.read and check.shape are views,
    and the verifier call is static; the slots touched and the balance are
    compared too."""
    fx, proof, pool = world
    op = op_of(pool, fx, flipped(proof))
    with boa.env.anchor(), tracing(pool.address, K.ENTRY_POINT) as t:
        assert pool.validateUserOp(op, bytes(32), 0, sender=K.ENTRY_POINT) == 1
    slots = {key for where, _, key in t.storage if where == pool.address.lower()}
    assert t.ran and slots
    before = {k: boa.env.evm.get_storage(pool.address, k) for k in slots}
    balance = boa.env.get_balance(pool.address)
    assert pool.validateUserOp(op, bytes(32), 0, sender=K.ENTRY_POINT) == 1
    assert {k: boa.env.evm.get_storage(pool.address, k) for k in slots} == before
    assert boa.env.get_balance(pool.address) == balance
    assert not any(o == "SSTORE" and w == pool.address.lower() for w, o, _ in t.storage)


def test_one_nullifier_named_twice_is_refused_at_open(world):
    fx, proof, pool = world
    r = sr.decode(record(fx))
    r["nf1"] = r["nf0"]
    raw = sr.encode(r)
    with boa.reverts("spent"):
        pool.validateUserOp(op_of(pool, fx, proof, raw), bytes(32), 0, sender=K.ENTRY_POINT)
    with boa.reverts("spent"):
        pool.settle(raw, K.call(proof, fx["words"]), "0x" + fx["payee"], [])


def test_a_bundle_with_a_failing_op_is_refused_and_the_good_op_then_settles(world):
    fx, proof, pool = world
    bundler = boa.env.generate_address("bundler")
    boa.env.set_balance(bundler, 10**20)
    nf = sr.decode(record(fx))["nf0"]
    with pytest.raises(Exception) as refused:
        handle_ops([op_of(pool, fx, flipped(proof)), op_of(pool, fx, proof)], bundler)
    out = bytes(refused.value.args[0])
    # FailedOp(opIndex 0, "AA24 signature error"): the failing op, first.
    assert out[4:36] == bytes(32) and b"AA24 signature error" in out
    assert pool.count() == fx["count"] and not pool.spent(nf)
    handle_ops([op_of(pool, fx, proof)], bundler)
    assert pool.count() == fx["count"] + 1 and pool.spent(nf)
