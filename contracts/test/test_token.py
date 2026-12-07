# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The pool's token deposits and payments: a public token balance is
shielded in one transaction with an EIP-2612 permit and no separate
approval, by a proven deposit or by a `pay` with no proof; a permit someone
else sent first does not stop the deposit; a bad permit without an
allowance is refused; and the pool measures what it receives and refuses a
deposit or payment whose token kept part of it."""

import os

import boa
from eth_account import Account
from eth_account.messages import encode_typed_data

import kit as K
from conftest import load

OWNER = Account.from_key(b"\x11" * 32)


def permit_sig(token, owner, spender, value, deadline, nonce):
    msg = encode_typed_data(full_message={
        "types": {"EIP712Domain": [{"name": "name", "type": "string"}, {"name": "version", "type": "string"},
                                   {"name": "chainId", "type": "uint256"},
                                   {"name": "verifyingContract", "type": "address"}],
                  "Permit": [{"name": "owner", "type": "address"}, {"name": "spender", "type": "address"},
                             {"name": "value", "type": "uint256"}, {"name": "nonce", "type": "uint256"},
                             {"name": "deadline", "type": "uint256"}]},
        "primaryType": "Permit",
        "domain": {"name": "NONOS", "version": "1", "chainId": boa.env.evm.patch.chain_id,
                   "verifyingContract": token.address},
        "message": {"owner": owner.address, "spender": spender, "value": value, "nonce": nonce, "deadline": deadline}})
    sig = owner.sign_message(msg)
    return (deadline, sig.v, sig.r.to_bytes(32, "big"), sig.s.to_bytes(32, "big"))


def world():
    tok = load("permit_token.vy")
    pool, _ = K.deploy()
    tok.mint(OWNER.address, K.gross(1000))
    boa.env.set_balance(OWNER.address, 10**20)
    return tok, pool


def deposit(pool, tok, units, permit):
    rec = K.record(pool, amount_in=units, asset=bytes.fromhex(tok.address[2:]), to=bytes.fromhex(OWNER.address[2:]))
    K.settle_with(pool, rec, payee=OWNER.address, sender=OWNER.address, permit=permit)


def test_a_permit_shields_a_public_balance_in_one_transaction():
    tok, pool = world()
    deposit(pool, tok, 1000, permit_sig(tok, OWNER, pool.address, K.gross(1000), 2**40, 0))
    assert tok.balanceOf(pool.address) == K.gross(1000) and tok.balanceOf(OWNER.address) == 0
    assert pool.fees(tok.address) == 1000 * K.FEE_PER_UNIT and pool.count() == 1


def test_a_permit_sent_first_by_another_does_not_stop_the_deposit():
    tok, pool = world()
    p = permit_sig(tok, OWNER, pool.address, K.gross(1000), 2**40, 0)
    tok.permit(OWNER.address, pool.address, K.gross(1000), *p)
    deposit(pool, tok, 1000, p)
    assert tok.balanceOf(pool.address) == K.gross(1000)


def test_a_bad_permit_without_an_allowance_is_refused():
    tok, pool = world()
    p = permit_sig(tok, OWNER, pool.address, K.gross(1000), 2**40, 7)
    with boa.reverts():
        deposit(pool, tok, 1000, p)
    assert pool.count() == 0


def test_a_token_that_keeps_part_of_a_deposit_is_refused():
    taxed = load("token.vy", 100)
    pool, _ = K.deploy()
    me = boa.env.eoa
    taxed.mint(me, K.gross(1000))
    taxed.approve(pool.address, K.gross(1000))
    rec = K.record(pool, amount_in=1000, asset=bytes.fromhex(taxed.address[2:]), to=bytes.fromhex(me[2:]))
    with boa.reverts("received"):
        K.settle(pool, rec)
    assert pool.count() == 0 and taxed.balanceOf(pool.address) == 0


def test_a_permit_pays_a_private_note_in_one_transaction():
    tok, pool = world()
    t = [1, 2, 3, 4]
    p = permit_sig(tok, OWNER, pool.address, K.gross(1000), 2**40, 0)
    pool.pay(tok.address, 1000, t, os.urandom(1186), p, sender=OWNER.address)
    assert tok.balanceOf(pool.address) == K.gross(1000) and tok.balanceOf(OWNER.address) == 0
    assert pool.queued(0) == K.word(K.commit(t, 1000, bytes.fromhex(tok.address[2:])))
    assert pool.fees(tok.address) == 1000 * K.FEE_PER_UNIT and pool.tail() == 1


def test_a_token_that_keeps_part_of_a_payment_is_refused():
    taxed = load("token.vy", 100)
    pool, _ = K.deploy()
    taxed.mint(boa.env.eoa, K.gross(1000))
    taxed.approve(pool.address, K.gross(1000))
    with boa.reverts("received"):
        pool.pay(taxed.address, 1000, [1, 2, 3, 4], os.urandom(1186))
    assert pool.tail() == 0 and taxed.balanceOf(pool.address) == 0
