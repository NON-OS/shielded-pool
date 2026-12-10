# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The protocol fee: 0.3% of every deposit and withdrawal
@notice The rate is a compile-time constant and the receiver an immutable of
        the pool; neither has a setter. A deposit or withdrawal of `a` base
        units, always a multiple of 1,000 (scale.vy), owes a * 30 / 10,000,
        an integer with no rounding. A private transfer owes nothing.
        Fees accrue per asset in `fees`, and `take_all` hands all but one
        base unit to the pool to send to its receiver: the slot never returns
        to zero, so the next accrual costs a warm write, not a fresh one.
"""

FEE_BPS: constant(uint256) = 30
BPS: constant(uint256) = 10000

fees: public(HashMap[address, uint256])


@internal
@pure
def of(amount: uint256) -> uint256:
    """The fee on a public amount of base units: exact, as the amount is a
    whole number of units of at least 1,000 base units (scale.vy)."""
    return amount * FEE_BPS // BPS


@internal
def accrue(asset: address, amount: uint256):
    if amount > 0:
        self.fees[asset] += amount


@internal
def take_all(asset: address) -> uint256:
    """Returns the fees accrued in `asset` but one base unit, which stays."""
    amount: uint256 = self.fees[asset]
    assert amount > 1, "no fees"
    self.fees[asset] = 1
    return amount - 1
