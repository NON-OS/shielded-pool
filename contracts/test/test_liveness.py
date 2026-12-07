# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""No payment waits on another. A backlog of 4,096 one-unit payments from an
attacker delays a victim not at all: the victim pays one note after it and
one transfer that names only its own queue index inserts it. And a recipient
alone, on an otherwise empty pool, inserts its own pending note and spends it
in the same transfer: input 0 the paid note at position 8n + 0 against the
root R' of that transfer (root index n + 1), input 1 a dummy. The stand-in
verifier accepts any record whose 80 words are bound; the roots and leaves
here are those of the Poseidon2 reference, so the record is the one a real proof
proves (test_verifier.py settles that proof)."""

import os

import boa

import kit as K
import ref_notes as sn
import ref_poseidon as pos
import ref_record as sr

SPAM = 4096


def test_a_spam_backlog_delays_no_one():
    pool, _ = K.deploy()
    attacker, victim = boa.env.generate_address("attacker"), boa.env.generate_address("victim")
    boa.env.set_balance(attacker, K.gross(1) * SPAM)
    boa.env.set_balance(victim, K.gross(5))
    for i in range(SPAM):
        pool.pay(K.EMPTY, 1, [i, 1, 2, 3], b"\x01" * sr.PAYMENT, value=K.gross(1), sender=attacker)
    assert boa.env.get_balance(attacker) == 0 and pool.tail() == SPAM
    t = [7, 8, 9, 10]
    pool.pay(K.EMPTY, 5, t, os.urandom(sr.PAYMENT), value=K.gross(5), sender=victim)
    K.new_tx()
    mine = pool.tail() - 1
    assert mine == SPAM and pool.queued(mine) == K.word(K.commit(t, 5, bytes(20)))
    raw = K.record(pool)
    w = K.words(pool, raw, victim, [mine])
    assert K.word(w[64:68]) == pool.queued(mine) and w[68:80] == [0] * 12
    K.settle(pool, raw, idx=[mine], payee=victim, sender=victim)
    assert pool.count() == 1 and pool.queued(mine) == bytes(32)
    # Every spam note is still pending; the victim inserted nothing but its own.
    assert all(pool.queued(i) != bytes(32) for i in (0, 1, SPAM // 2, SPAM - 1))


def test_a_recipient_alone_inserts_and_spends_its_note_in_one_transfer():
    pool, _ = K.deploy()
    me = boa.env.generate_address("recipient")
    boa.env.set_balance(me, K.gross(1000))
    sk = [11, 12, 13, 14]
    nk, pk = sn.keys(sk)
    t = sn.owner_tag(pk, [21, 22, 23])
    pool.pay(K.EMPTY, 1000, t, os.urandom(sr.PAYMENT), value=K.gross(1000), sender=me)
    K.new_tx()
    cm = K.word(K.commit(t, 1000, bytes(20)))
    assert pool.queued(0) == cm and pool.count() == 0
    n = pool.count()
    outs = [K.word(K.commit([s, s + 1, s + 2, s + 3], v, bytes(20))) for s, v in ((30, 600), (40, 385), (50, 0))]
    tree = pos.Tree()
    new_root = tree.insert(*outs, q=[cm])
    raw = sr.encode({"insert_index": n, "root_index": n + 1, "new_root": new_root,
                     "nf0": sn.nullifier(nk, cm, 8 * n + 0), "nf1": sn.dummy_nullifier([1, 2, 3, 4]),
                     "cm0": outs[0], "cm1": outs[1], "cm2": outs[2], "relay": 10, "tip": 5, "amount_in": 0,
                     "amount_out": 0, "asset": bytes(20), "counterparty": bytes(20), "notes": os.urandom(sr.NOTES)})
    w = K.words(pool, raw, me, [0])
    # R_mem (words 15..18) is R' (19..22): the spent note is a leaf of the tree this transfer makes.
    assert w[15:19] == w[19:23] and K.word(w[64:68]) == cm
    before = boa.env.get_balance(me)
    K.settle(pool, raw, idx=[0], payee=me, sender=me)
    assert pool.count() == 1 and pool.root(1) == new_root and pool.queued(0) == bytes(32)
    assert pool.spent(sn.nullifier(nk, cm, 0)) and boa.env.get_balance(me) == before + 15 * sr.UNIT
