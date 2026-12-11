# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The queue of paid notes as an indexed map (contracts/src/queue.vy):
`pay` writes its commitment at index `tail` and returns it; a transfer names
up to four pending indices, in the order of its leaves q0..q3. An index is
pending while its slot is non-zero; a take clears the slot, so each note is
inserted at most once; an unpaid, inserted or repeated index is refused, as
is a fifth one; no order is imposed between pending notes."""

import os
import random

import boa
import pytest
from eth_hash.auto import keccak

import kit as K
import ref_record as sr

# The queue storage (the layout test in test_no_fee): its map and its tail.
QUEUED, TAIL = 4, 5
PAYMENT = 1186


def slot(i):
    """The storage slot of queued[i]."""
    return int.from_bytes(keccak(QUEUED.to_bytes(32, "big") + i.to_bytes(32, "big")), "big")


def tag():
    return [random.randrange(sr.P) for _ in range(4)]


def pay(pool, units=1):
    t = tag()
    pool.pay(K.EMPTY, units, t, os.urandom(PAYMENT), value=K.base(units))
    return K.word(K.commit(t, units, bytes(20)))


@pytest.fixture
def pool():
    p, _ = K.deploy()
    boa.env.set_balance(boa.env.eoa, 10**30)
    return p


def test_a_payment_writes_its_commitment_at_the_next_index(pool):
    cms = [pay(pool) for _ in range(3)]
    assert pool.tail() == 3 and [pool.queued(i) for i in range(4)] == cms + [bytes(32)]
    assert [boa.env.get_storage(pool.address, slot(i)) for i in range(3)] == [int.from_bytes(c, "big") for c in cms]
    assert boa.env.get_storage(pool.address, TAIL) == 3 and K.pending(pool) == [0, 1, 2]


def test_the_order_of_idx_is_the_order_of_the_leaves(pool):
    cms = [pay(pool) for _ in range(6)]
    K.new_tx()
    idx = [4, 0, 5, 2]
    assert K.queued(pool, idx) == [cms[i] for i in idx]
    raw = K.record(pool)
    w = K.words(pool, raw, boa.env.eoa, idx)
    assert w[64:80] == [x for i in idx for x in sr.limbs(int.from_bytes(cms[i], "big"), 4)]
    K.settle(pool, raw, idx=idx)
    assert K.pending(pool) == [1, 3] and pool.count() == 1


def test_a_take_clears_each_slot_it_reads(pool):
    [pay(pool) for _ in range(3)]
    K.new_tx()
    K.settle(pool, K.record(pool), idx=[1])
    assert pool.queued(1) == bytes(32) and boa.env.get_storage(pool.address, slot(1)) == 0
    assert pool.tail() == 3 and K.pending(pool) == [0, 2]


def test_each_index_is_inserted_once(pool):
    pay(pool)
    K.new_tx()
    K.settle(pool, K.record(pool), idx=[0])
    K.new_tx()
    with boa.reverts("queue"):
        K.settle(pool, K.record(pool), idx=[0])
    assert pool.count() == 1


@pytest.mark.parametrize("idx", [[0, 0], [1, 2, 1], [2, 0, 1, 0]])
def test_a_repeated_index_is_refused(pool, idx):
    [pay(pool) for _ in range(3)]
    K.new_tx()
    raw = K.record(pool)
    with boa.reverts("queue"):
        pool.settle(raw, K.proof(pool, raw, boa.env.eoa), boa.env.eoa, idx)
    assert K.pending(pool) == [0, 1, 2] and pool.count() == 0


@pytest.mark.parametrize("idx", [[1], [0, 1], [2**256 - 1]])
def test_an_unpaid_index_is_refused(pool, idx):
    pay(pool)
    K.new_tx()
    raw = K.record(pool)
    with boa.reverts("queue"):
        pool.settle(raw, K.proof(pool, raw, boa.env.eoa), boa.env.eoa, idx)
    assert K.pending(pool) == [0]


def test_at_most_four_indices(pool):
    [pay(pool) for _ in range(5)]
    K.new_tx()
    raw = K.record(pool)
    with pytest.raises(Exception):
        pool.settle(raw, K.proof(pool, raw, boa.env.eoa, [0, 1, 2, 3]), boa.env.eoa, [0, 1, 2, 3, 4])
    K.settle(pool, raw, idx=[0, 1, 2, 3])
    assert K.pending(pool) == [4]


def test_the_proof_binds_the_named_leaves(pool):
    [pay(pool) for _ in range(3)]
    K.new_tx()
    raw = K.record(pool)
    p = K.proof(pool, raw, boa.env.eoa, [0, 2])
    for other in ([2, 0], [0, 1], [0], [0, 2, 1]):
        with boa.reverts("words"):
            pool.settle(raw, p, boa.env.eoa, other)
    pool.settle(raw, p, boa.env.eoa, [0, 2])
    assert K.pending(pool) == [1]


def test_any_pending_note_is_inserted_whatever_was_paid_before_it(pool):
    """No head: the last payment is inserted first, the first one last, and a
    transfer that names none leaves every note pending."""
    [pay(pool) for _ in range(9)]
    K.new_tx()
    for idx in ([8], [], [7, 6, 5, 4], [0, 3], [1, 2]):
        K.settle(pool, K.record(pool), idx=idx)
        K.new_tx()
    assert K.pending(pool) == [] and pool.count() == 5 and pool.tail() == 9
