# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Base units per note unit, per asset (contracts/src/scale.vy): ETH and an
18-decimal token keep 10**9; a 6- or 8-decimal token moves in steps of 1,000
base units (0.001 USDC, 0.00001 WBTC); a 24-decimal token in 10**15; an
asset with no code, a decimals() that fails, runs out of gas or answers in
another shape, and a token past 36 decimals are refused, and only a deposit
fixes the figure. The figure is
read once and kept, whatever the token reports later, and every deposit,
payment and withdrawal moves exactly its base units."""

import os

import boa
import pytest

import kit as K
from conftest import load


def me():
    return bytes.fromhex(boa.env.eoa[2:])


def setup(decimals):
    tok = load("decimals_token.vy", decimals)
    pool, _ = K.deploy()
    tok.mint(boa.env.eoa, 10**60)
    tok.approve(pool.address, 2**256 - 1)
    return tok, pool


@pytest.mark.parametrize("decimals,unit", [(6, 10**3), (8, 10**3), (11, 10**3), (12, 10**3), (18, 10**9), (24, 10**15), (36, 10**27)])
def test_the_figure_follows_the_decimals(decimals, unit):
    tok, pool = setup(decimals)
    assert pool.unit_of(tok.address) == 0
    before = tok.balanceOf(boa.env.eoa)
    pool.pay(tok.address, 7, [1, 2, 3, 4], os.urandom(1186))
    assert pool.unit_of(tok.address) == unit
    paid = before - tok.balanceOf(boa.env.eoa)
    assert paid == 7 * unit == tok.balanceOf(pool.address)


def test_eth_keeps_ten_to_the_ninth_and_stores_nothing():
    pool, _ = K.deploy()
    boa.env.set_balance(boa.env.eoa, 10**30)
    pool.pay(K.EMPTY, 3, [1, 2, 3, 4], os.urandom(1186), value=K.base(3))
    assert pool.unit_of(K.EMPTY) == 0


@pytest.mark.parametrize("mode", [0, 1, 2])
def test_a_token_whose_decimals_cannot_be_read_is_refused(mode):
    """No guess: a figure of 10**9 for a 6-decimal token would make its unit
    a thousand tokens, for ever."""
    tok = load("odd_decimals.vy", mode)
    pool, _ = K.deploy()
    with boa.reverts("decimals"):
        pool.pay(tok.address, 1, [1, 2, 3, 4], os.urandom(1186))
    assert pool.unit_of(tok.address) == 0


def test_an_asset_with_no_code_is_refused():
    pool, _ = K.deploy()
    nobody = "0x" + os.urandom(20).hex()
    with boa.reverts("asset code"):
        pool.pay(nobody, 1, [1, 2, 3, 4], os.urandom(1186))
    assert pool.unit_of(nobody) == 0


def test_a_transfer_with_no_deposit_fixes_no_figure():
    """A send of an asset the pool never took leaves its figure unset, so a
    token deployed later at that address reads its own decimals."""
    pool, _ = K.deploy()
    later = os.urandom(20)
    K.settle(pool, K.record(pool, asset=later))
    assert pool.unit_of("0x" + later.hex()) == 0


def test_a_token_past_36_decimals_is_refused():
    tok, pool = setup(37)
    with boa.reverts("decimals"):
        pool.pay(tok.address, 1, [1, 2, 3, 4], os.urandom(1186))


def test_the_figure_never_changes_once_stored():
    tok, pool = setup(6)
    pool.pay(tok.address, 1, [1, 2, 3, 4], os.urandom(1186))
    tok.set_decimals(18)
    before = tok.balanceOf(boa.env.eoa)
    pool.pay(tok.address, 1, [1, 2, 3, 4], os.urandom(1186))
    assert before - tok.balanceOf(boa.env.eoa) == 1000
    assert pool.unit_of(tok.address) == 10**3


@pytest.mark.parametrize("decimals", [6, 8, 18])
def test_a_deposit_and_a_withdrawal_move_exact_base_units(decimals):
    tok, pool = setup(decimals)
    unit = 10**9 if decimals == 18 else 10**3
    asset = bytes.fromhex(tok.address[2:])
    before = tok.balanceOf(boa.env.eoa)
    K.settle(pool, K.record(pool, amount_in=1234, asset=asset, to=me()))
    K.new_tx()
    assert before - tok.balanceOf(boa.env.eoa) == 1234 * unit
    out = os.urandom(20)
    K.settle(pool, K.record(pool, amount_out=1000, asset=asset, to=out))
    K.new_tx()
    assert tok.balanceOf("0x" + out.hex()) == 1000 * unit
    assert tok.balanceOf(pool.address) == 234 * unit
