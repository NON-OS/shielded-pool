# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The public payment and queue (contracts/src/ShieldedPool.vy):
`pay` from any account with no proof, the commitment the pool computes with
the Yul Poseidon2 checked against the Python reference, the 0.3% fee on top,
transfers that insert the notes they name, a transfer spending a note it
inserts (its membership root its own R'), and the gas of a payment, whose
slot is always fresh (test_queue.py holds the rules of the queue)."""

import os
import random

import boa
import pytest

import kit as K
import ref_record as sr
from conftest import load

U = sr.UNIT
PAYMENT = 1186


def tag():
    return [random.randrange(sr.P) for _ in range(4)]


@pytest.fixture
def world():
    pool, _ = K.deploy()
    nox = load("token.vy", 0)
    boa.env.set_balance(boa.env.eoa, 10**30)
    nox.mint(boa.env.eoa, 10**30)
    nox.approve(pool.address, 2**256 - 1)
    return pool, nox


def test_an_eth_payment_queues_the_reference_commitment_and_pays_the_fee(world):
    pool, _ = world
    t = tag()
    pool.pay(K.EMPTY, 250, t, os.urandom(PAYMENT), value=K.gross(250))
    print(f"\nETH pay: {pool._computation.get_gas_used():,} execution")
    assert pool.tail() == 1
    assert pool.queued(0) == K.word(K.commit(t, 250, bytes(20)))
    assert pool.fees(K.EMPTY) == 250 * K.FEE_PER_UNIT
    assert boa.env.get_balance(pool.address) == K.gross(250)


def test_a_token_payment_takes_exactly_the_amount_and_fee(world):
    pool, nox = world
    t = tag()
    before = nox.balanceOf(boa.env.eoa)
    pool.pay(nox.address, 40, t, os.urandom(PAYMENT))
    assert before - nox.balanceOf(boa.env.eoa) == K.gross(40)
    assert pool.queued(0) == K.word(K.commit(t, 40, bytes.fromhex(nox.address[2:])))
    assert pool.fees(nox.address) == 40 * K.FEE_PER_UNIT


@pytest.mark.parametrize("bad,reason", [
    ("tag", "tag"), ("zero", "value range"), ("large", "value range"), ("short", "payment shape"),
    ("value", "value"), ("token value", "value"),
])
def test_a_payment_the_pool_cannot_bind_is_refused(world, bad, reason):
    pool, nox = world
    t, units, asset, payment, value = tag(), 5, K.EMPTY, os.urandom(PAYMENT), K.gross(5)
    if bad == "tag":
        t[2] = sr.P
    elif bad == "zero":
        units, value = 0, 0
    elif bad == "large":
        units, value = sr.VALUE_LIMIT, 0
    elif bad == "short":
        payment = payment[:-1]
    elif bad == "value":
        value -= 1
    elif bad == "token value":
        asset = nox.address
    with boa.reverts(reason):
        pool.pay(asset, units, t, payment, value=value)
    assert pool.tail() == 0


def test_transfers_insert_the_notes_they_name(world):
    pool, _ = world
    for _ in range(6):
        pool.pay(K.EMPTY, 1, tag(), os.urandom(PAYMENT), value=K.gross(1))
    K.new_tx()
    K.settle(pool, K.record(pool), idx=[5, 1, 3, 0])
    assert K.pending(pool) == [2, 4] and pool.count() == 1
    K.new_tx()
    K.settle(pool, K.record(pool), idx=[2, 4])
    assert K.pending(pool) == []
    with boa.reverts("queue"):
        K.settle(pool, K.record(pool), idx=[1])


def test_a_transfer_may_spend_against_its_own_new_root(world):
    pool, _ = world
    pool.pay(K.EMPTY, 9, tag(), os.urandom(PAYMENT), value=K.gross(9))
    K.new_tx()
    raw = K.record(pool, root_index=pool.count() + 1)
    K.settle(pool, raw, idx=[0])
    assert pool.count() == 1 and K.pending(pool) == []
    rec = sr.decode(raw)
    assert pool.root(1) == rec["new_root"]


def test_the_fees_of_a_payment_reach_the_fixed_receiver(world):
    pool, nox = world
    pool.pay(nox.address, 40, tag(), os.urandom(PAYMENT))
    pool.send_fees(nox.address)
    assert nox.balanceOf(pool.FEE_RECEIVER()) == 40 * K.FEE_PER_UNIT - 1
    assert pool.fees(nox.address) == 1


def test_a_payment_writes_a_fresh_slot():
    """Each payment its own transaction (the state committed before it, so
    every write is priced against the value it starts from): the first
    payment of a fresh pool, then one in steady state, tail and fees already
    non-zero. Its slot is always fresh, zero to non-zero: no slot is written
    twice by `pay`, and a take clears what it reads. Committing state drops
    the checkpoints of the suite, so this runs in an environment of its own."""
    gas = {}
    with boa.swap_env(boa.Env()):
        pool, _ = K.deploy()
        boa.env.set_balance(boa.env.eoa, 10**24)
        for name in ("first", "steady", "after a take"):
            if name == "after a take":
                K.settle(pool, K.record(pool), idx=K.pending(pool))
            boa.env.evm.vm.state.clear_transient_storage()
            boa.env.evm.vm.state.lock_changes()
            pool.pay(K.EMPTY, 1, tag(), os.urandom(PAYMENT), value=K.gross(1))
            gas[name] = pool._computation.get_gas_used()
    print(f"\nETH pay: first payment of a fresh pool {gas['first']:,}, steady state, fresh slot {gas['steady']:,}, "
          f"after a take {gas['after a take']:,} execution")
    assert gas["first"] > gas["steady"] == gas["after a take"]
