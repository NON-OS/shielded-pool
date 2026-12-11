# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Devnet only: a token that calls back into the pool, `stake()` with
        one wei, whenever the pool moves it, and counts the calls the pool
        accepted and the calls it refused. `poke` makes the same call from
        outside any call of the pool, where it is accepted. Never deployed
        anywhere else.
"""

decimals: public(constant(uint8)) = 18
balanceOf: public(HashMap[address, uint256])
allowance: public(HashMap[address, HashMap[address, uint256]])
entered: public(uint256)
refused: public(uint256)
POOL: immutable(address)


@deploy
@payable
def __init__(pool: address):
    POOL = pool


@internal
def _enter():
    ok: bool = raw_call(POOL, method_id("stake()"), value=1, revert_on_failure=False)
    if ok:
        self.entered += 1
    else:
        self.refused += 1


@external
def poke():
    self._enter()


@external
def mint(to: address, amount: uint256):
    self.balanceOf[to] += amount


@external
def approve(spender: address, amount: uint256) -> bool:
    self.allowance[msg.sender][spender] = amount
    return True


@external
def transfer(to: address, amount: uint256) -> bool:
    self._enter()
    self.balanceOf[msg.sender] -= amount
    self.balanceOf[to] += amount
    return True


@external
def transferFrom(owner: address, to: address, amount: uint256) -> bool:
    self._enter()
    self.allowance[owner][msg.sender] -= amount
    self.balanceOf[owner] -= amount
    self.balanceOf[to] += amount
    return True
