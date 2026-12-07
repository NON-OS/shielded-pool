# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The payment queue as a ring of SIZE slots (contracts/src/queue.vy):
commitment i lives in slot i mod SIZE, a push is refused while SIZE
commitments wait, so no waiting commitment is ever overwritten, a slot is
written again only after a transfer consumed it, `queued(i)` answers for
the last SIZE indices and zero elsewhere, and a transfer takes queued notes
in order across the wrap."""

import os
import random

import boa
import pytest
from eth_hash.auto import keccak

import kit as K
import ref_record as sr

SIZE = 4096
# The queue storage (the layout test in test_fee): its ring map, head and tail.
RING, HEAD, TAIL = 5, 6, 7
PAYMENT = 1186


def slot(i):
    """The storage slot of ring[i mod SIZE]."""
    return int.from_bytes(keccak(RING.to_bytes(32, "big") + (i % SIZE).to_bytes(32, "big")), "big")


def tag():
    return [random.randrange(sr.P) for _ in range(4)]


def pay(pool, t=None, units=1):
    t = t or tag()
    pool.pay(K.EMPTY, units, t, os.urandom(PAYMENT), value=K.gross(units))
    return K.word(K.commit(t, units, bytes(20)))


def at(pool, head, tail):
    boa.env.set_storage(pool.address, HEAD, head)
    boa.env.set_storage(pool.address, TAIL, tail)


@pytest.fixture
def pool():
    p, _ = K.deploy()
    boa.env.set_balance(boa.env.eoa, 10**30)
    return p


def test_a_full_ring_refuses_a_push_and_overwrites_nothing(pool):
    cm = pay(pool)
    at(pool, 0, SIZE)
    with boa.reverts("queue full"):
        pay(pool)
    assert pool.tail() == SIZE and pool.queued(0) == cm
    assert boa.env.get_storage(pool.address, slot(0)) == int.from_bytes(cm, "big")
    at(pool, 7, SIZE + 7)
    with boa.reverts("queue full"):
        pay(pool)


def test_a_slot_is_rewritten_only_after_a_transfer_took_it(pool):
    first = pay(pool)
    at(pool, 0, SIZE)
    K.new_tx()
    K.settle(pool, K.record(pool), k=1)
    assert pool.head() == 1
    K.new_tx()
    again = pay(pool)
    assert again != first and pool.tail() == SIZE + 1
    assert pool.queued(SIZE) == again and pool.queued(0) == bytes(32)
    with boa.reverts("queue full"):
        pay(pool)


def test_queued_answers_for_the_last_size_indices_only(pool):
    cms = [pay(pool) for _ in range(3)]
    assert [pool.queued(i) for i in range(4)] == cms + [bytes(32)]
    at(pool, 3, SIZE + 1)
    assert pool.queued(0) == bytes(32) and pool.queued(1) == cms[1] and pool.queued(SIZE) == cms[0]
    assert pool.queued(SIZE + 1) == bytes(32) and pool.queued(2**256 - 1) == bytes(32)


def test_a_transfer_takes_queued_notes_in_order_across_the_wrap(pool):
    at(pool, SIZE - 2, SIZE - 2)
    cms = [pay(pool) for _ in range(4)]
    assert [pool.queued(SIZE - 2 + j) for j in range(4)] == cms
    assert [boa.env.get_storage(pool.address, slot(SIZE - 2 + j)) for j in range(4)] == [
        int.from_bytes(c, "big") for c in cms]
    K.new_tx()
    assert K.queued(pool, 4) == cms
    K.settle(pool, K.record(pool), k=4)
    assert pool.head() == pool.tail() == SIZE + 2
