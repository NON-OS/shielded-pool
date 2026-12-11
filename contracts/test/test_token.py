# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The pool's token deposits and payments: a public token balance is
shielded in one transaction with an EIP-2612 permit and no separate
approval, by a proven deposit or by a `pay` with no proof; a permit someone
else sent first does not stop the deposit; a bad permit without an
allowance is refused; the pool measures what it receives and refuses a
deposit or payment whose token kept part of it; and a token whose `transfer`
and `transferFrom` return nothing, as USDT on mainnet, is taken, paid out,
claimed and its fees sent like any other, while an account with no code is
not a token."""

import os

import boa
from eth_account import Account
from eth_account.messages import encode_typed_data

import kit as K
import ref_record as sr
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


def mute():
    """The pool, and a token that returns nothing from transfer and transferFrom."""
    tok = load("mute_token.vy")
    pool, _ = K.deploy()
    tok.mint(boa.env.eoa, 10**12)
    tok.approve(pool.address, 10**12)
    return tok, pool, bytes.fromhex(tok.address[2:])


def test_a_token_that_returns_nothing_is_paid_deposited_and_withdrawn():
    tok, pool, asset = mute()
    me, unit = boa.env.eoa, 10**3
    t = [1, 2, 3, 4]
    pool.pay(tok.address, 1500, t, os.urandom(1186))
    K.new_tx()
    assert pool.unit_of(tok.address) == unit and pool.queued(0) == K.word(K.commit(t, 1500, asset))
    assert tok.balanceOf(pool.address) == 1500 * unit * 10030 // 10000 == 1_504_500
    K.settle(pool, K.record(pool, amount_in=1000, asset=asset, to=bytes.fromhex(me[2:])))
    K.new_tx()
    out = os.urandom(20)
    K.settle(pool, K.record(pool, amount_out=400, asset=asset, to=out))
    K.new_tx()
    assert tok.balanceOf("0x" + out.hex()) == 400 * unit * 9970 // 10000 == 398_800
    assert pool.fees(tok.address) == (1500 + 1000 + 400) * unit * 30 // 10000
    assert tok.balanceOf(pool.address) == (1500 + 1000 - 400) * unit + pool.fees(tok.address)


def test_a_credit_and_the_fees_in_a_token_that_returns_nothing_are_sent():
    tok, pool, asset = mute()
    K.settle(pool, K.record(pool, amount_in=1000, asset=asset, to=bytes.fromhex(boa.env.eoa[2:])))
    K.new_tx()
    out = os.urandom(20)
    who = "0x" + out.hex()
    tok.refuse(who)
    rec = K.record(pool, amount_out=400, asset=asset, to=out)
    K.settle(pool, rec)
    K.new_tx()
    assert pool.spent(rec[sr.span("nf0")]) and tok.balanceOf(who) == 0
    assert pool.owed(who, tok.address) == 398_800
    tok.refuse(K.EMPTY)
    pool.claim(who, tok.address)
    K.new_tx()
    assert tok.balanceOf(who) == 398_800 and pool.owed(who, tok.address) == 0
    fees = pool.fees(tok.address)
    pool.send_fees(tok.address)
    assert tok.balanceOf(K.RECEIVER) == fees - 1 and pool.fees(tok.address) == 1


def test_an_account_with_no_code_is_not_a_token():
    pool, _ = K.deploy()
    nothing = boa.env.generate_address("no code")
    with boa.reverts():
        pool.pay(nothing, 1000, [1, 2, 3, 4], os.urandom(1186))
    assert pool.tail() == 0 and pool.unit_of(nothing) == 0
