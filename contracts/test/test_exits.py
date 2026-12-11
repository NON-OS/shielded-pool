# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""`claim` pays ETH to a recipient that is a contract wallet: it forwards
the gas left, where a payout inside a settlement forwards 2,300.
A recipient that calls back into the pool while it is paid is refused at the
lock, and is paid once."""
import boa

import kit as K
from conftest import load
from test_no_fee import fresh


def balance(a):
    return boa.env.get_balance(a)


def me():
    return bytes.fromhex(boa.env.eoa[2:])


def paid_out_to(pool, wallet, units=4):
    K.settle(pool, K.record(pool, amount_in=10, to=me()), value=K.base(10))
    K.new_tx()
    K.settle(pool, K.record(pool, amount_out=units, to=bytes.fromhex(wallet.address[2:])))
    K.new_tx()


def test_a_contract_wallet_is_credited_by_the_settlement_and_paid_by_claim():
    _, pool = fresh()
    wallet = load("contract_wallet.vy")
    paid_out_to(pool, wallet)
    # 2,300 gas is not enough for it: the settlement stands and the payout is owed.
    assert (balance(wallet.address), pool.owed(wallet.address, K.EMPTY)) == (0, K.base(4))
    pool.claim(wallet.address, K.EMPTY)
    assert (balance(wallet.address), wallet.count()) == (K.base(4), 1)
    assert pool.owed(wallet.address, K.EMPTY) == 0
    with boa.reverts("nothing owed"):
        pool.claim(wallet.address, K.EMPTY)


def test_a_recipient_that_calls_back_is_refused_at_the_lock_and_paid_once():
    wallet = load("contract_wallet.vy")
    _, pool = fresh()
    paid_out_to(pool, wallet)
    wallet.aim(pool.address)
    held = balance(pool.address)
    assert pool.owed(wallet.address, K.EMPTY) == K.base(4)
    pool.claim(wallet.address, K.EMPTY)
    assert (wallet.count(), wallet.entered()) == (1, 0)
    assert balance(wallet.address) == K.base(4) and balance(pool.address) == held - K.base(4)
