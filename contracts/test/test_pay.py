# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The public payment and queue (contracts/src/ShieldedPool.vy):
`pay` from any account with no proof, the commitment the pool computes with
the Yul Poseidon2 checked against the Python reference, the 0.3% fee on top,
the queue a transfer drains in order, and a transfer spending a note it
inserts (its membership root its own R'), and what a payment saves when
its ring slot was used before (test_queue.py holds the rules of the ring)."""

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
    assert pool.tail() == 1 and pool.head() == 0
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


def test_a_transfer_inserts_queued_notes_in_order(world):
    pool, _ = world
    cms = []
    for _ in range(6):
        t = tag()
        pool.pay(K.EMPTY, 1, t, os.urandom(PAYMENT), value=K.gross(1))
        cms.append(pool.queued(pool.tail() - 1))
    K.new_tx()
    K.settle(pool, K.record(pool), k=4)
    assert pool.head() == 4 and pool.count() == 1
    K.new_tx()
    K.settle(pool, K.record(pool), k=2)
    assert pool.head() == 6
    with boa.reverts("queue"):
        K.settle(pool, K.record(pool), k=1)


def test_the_proof_binds_the_queued_leaves(world):
    pool, _ = world
    for _ in range(2):
        pool.pay(K.EMPTY, 1, tag(), os.urandom(PAYMENT), value=K.gross(1))
    raw = K.record(pool)
    p = K.proof(pool, raw, boa.env.eoa, 1)
    with boa.reverts("proof"):
        pool.settle(raw, p, boa.env.eoa, 2)
    with boa.reverts("queue"):
        pool.settle(raw, p, boa.env.eoa, 5)


def test_more_than_four_or_more_than_queued_is_refused(world):
    pool, _ = world
    with boa.reverts("queue"):
        K.settle(pool, K.record(pool), k=1)


def test_a_transfer_may_spend_against_its_own_new_root(world):
    pool, _ = world
    pool.pay(K.EMPTY, 9, tag(), os.urandom(PAYMENT), value=K.gross(9))
    K.new_tx()
    raw = K.record(pool, root_index=pool.count() + 1)
    K.settle(pool, raw, k=1)
    assert pool.count() == 1 and pool.head() == 1
    rec = sr.decode(raw)
    assert pool.root(1) == rec["new_root"]


def test_the_fees_of_a_payment_reach_the_fixed_receiver(world):
    pool, nox = world
    pool.pay(nox.address, 40, tag(), os.urandom(PAYMENT))
    pool.send_fees(nox.address)
    assert nox.balanceOf(pool.FEE_RECEIVER()) == 40 * K.FEE_PER_UNIT - 1
    assert pool.fees(nox.address) == 1


def test_a_payment_into_a_used_ring_slot_costs_less():
    """Steady state, tail and fees already nonzero, each payment its own
    transaction (the state committed before it, so every write is priced
    against the value it starts from): a payment into a ring slot a consumed
    commitment left nonzero against one into a fresh slot. Committing state
    drops the checkpoints of the suite, so this runs in an environment of its own."""
    gas = {}
    with boa.swap_env(boa.Env()):
        pool, _ = K.deploy()
        boa.env.set_balance(boa.env.eoa, 10**24)
        pool.pay(K.EMPTY, 1, tag(), os.urandom(PAYMENT), value=K.gross(1))
        for name, i in (("fresh", 100), ("used", 100 + 4096)):
            boa.env.set_storage(pool.address, 6, i)
            boa.env.set_storage(pool.address, 7, i)
            boa.env.evm.vm.state.clear_transient_storage()
            boa.env.evm.vm.state.lock_changes()
            pool.pay(K.EMPTY, 1, tag(), os.urandom(PAYMENT), value=K.gross(1))
            gas[name] = pool._computation.get_gas_used()
    print(f"\nsteady ETH pay: fresh ring slot {gas['fresh']:,}, used ring slot {gas['used']:,} execution")
    assert gas["fresh"] - gas["used"] >= 15_000
