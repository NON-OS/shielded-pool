# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A token whose balance at the pool shrank with no transfer (a negative
rebase, a burn by its issuer, a fee turned on): the pool counts what it owes
in each token (`due`), takes no deposit or payment into a token it holds
less of than it owes, and refuses a payout it cannot cover, so the note stays
unspent and no later payer pays for an earlier holder. Once the balance is
made whole again, every refused step goes through."""

import os

import boa

import kit as K
from conftest import load

UNIT = 10**9


def world():
    tok = load("token.vy", 0)
    pool, _ = K.deploy()
    asset = bytes.fromhex(tok.address[2:])
    people = [boa.env.generate_address(n) for n in ("alice", "bob", "carol")]
    for p in people:
        tok.mint(p, 1000 * UNIT)
        tok.approve(pool.address, 1000 * UNIT, sender=p)
    return tok, pool, asset, people


def deposit(pool, asset, who, units=1000):
    K.settle(pool, K.record(pool, amount_in=units, asset=asset, to=bytes.fromhex(who[2:])), sender=who)
    K.new_tx()


def withdraw(pool, asset, units=1000):
    out = os.urandom(20)
    K.settle(pool, K.record(pool, amount_out=units, asset=asset, to=out))
    K.new_tx()
    return "0x" + out.hex()


def test_a_shrunk_balance_is_never_paid_from_a_later_payer():
    tok, pool, asset, (alice, bob, carol) = world()
    deposit(pool, asset, alice)
    deposit(pool, asset, bob)
    assert pool.due(tok.address) == 2000 * UNIT == tok.balanceOf(pool.address)
    tok.rebase_down(pool.address, 200 * UNIT)
    to = withdraw(pool, asset)
    assert tok.balanceOf(to) == 1000 * UNIT and pool.due(tok.address) == 1000 * UNIT
    n = pool.count()
    with boa.reverts("short"):
        withdraw(pool, asset)
    assert pool.count() == n
    rec = K.record(pool, amount_in=1000, asset=asset, to=bytes.fromhex(carol[2:]))
    with boa.reverts("short"):
        K.settle(pool, rec, sender=carol)
    with boa.reverts("short"):
        pool.pay(tok.address, 10, [1, 2, 3, 4], os.urandom(1186), sender=carol)
    assert tok.balanceOf(carol) == 1000 * UNIT
    tok.mint(pool.address, 200 * UNIT)
    to = withdraw(pool, asset)
    assert tok.balanceOf(to) == 1000 * UNIT and pool.due(tok.address) == 0
    deposit(pool, asset, carol)
    assert pool.due(tok.address) == 1000 * UNIT == tok.balanceOf(pool.address)

