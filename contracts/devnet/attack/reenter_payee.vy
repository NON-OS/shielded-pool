# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Devnet only: an account that, paid ETH while `armed`, calls back
        into the pool to claim again. The pool pays with 2,300 gas, which no
        call fits in, so the payment fails and the pool credits it; once
        `calm`, the account takes its credit by `claim` like any other. Never
        deployed anywhere else.
"""

interface Pool:
    def claim(to: address, asset: address): nonpayable

armed: public(bool)
POOL: immutable(address)


@deploy
def __init__(pool: address):
    POOL = pool
    self.armed = True


@external
def calm():
    self.armed = False


@external
@payable
def __default__():
    if self.armed:
        extcall Pool(POOL).claim(self, empty(address))
