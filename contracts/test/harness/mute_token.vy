# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test token only: an ERC-20 of 6 decimals whose `approve`, `transfer`
        and `transferFrom` return nothing, as USDT on mainnet does. A caller
        that requires a returned true refuses it. `refuse` makes a transfer
        to that one account revert, so a payout to it is credited. Never
        deployed.
"""

decimals: public(constant(uint8)) = 6
balanceOf: public(HashMap[address, uint256])
allowance: public(HashMap[address, HashMap[address, uint256]])
refused: public(address)


@external
def mint(to: address, amount: uint256):
    self.balanceOf[to] += amount


@external
def refuse(who: address):
    self.refused = who


@external
def approve(spender: address, amount: uint256):
    self.allowance[msg.sender][spender] = amount


@external
def transfer(to: address, amount: uint256):
    assert to != self.refused, "refused"
    self.balanceOf[msg.sender] -= amount
    self.balanceOf[to] += amount


@external
def transferFrom(owner: address, to: address, amount: uint256):
    self.allowance[owner][msg.sender] -= amount
    self.balanceOf[owner] -= amount
    self.balanceOf[to] += amount
