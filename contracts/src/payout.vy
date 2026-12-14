# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The pool's payouts
@notice A payout forwards bounded gas, 2,300 for ETH and TOKEN_GAS for the
        token; one that fails is credited to its recipient, so no recipient
        can make a transfer revert or spend the transaction's gas. Credits
        are paid out by `take`. `due` is what the pool owes in each token,
        notes and credits together: a token payout the pool cannot cover
        from its balance is refused, so a holder never takes what a later
        payer paid in.
"""

interface Token:
    def balanceOf(owner: address) -> uint256: view

TOKEN_GAS: constant(uint256) = 100000

owed: public(HashMap[address, HashMap[address, uint256]])
due: public(HashMap[address, uint256])


@internal
def owe(asset: address, amount: uint256):
    """Counts `amount` of a token taken in as owed."""
    if asset != empty(address):
        self.due[asset] += amount


@internal
def pay(asset: address, to: address, amount: uint256):
    """Pays `amount` base units with bounded gas, crediting `to` if refused."""
    if amount == 0:
        return
    ok: bool = False
    res: Bytes[32] = b""
    if asset == empty(address):
        ok = raw_call(to, b"", value=amount, gas=2300, revert_on_failure=False)
    else:
        assert staticcall Token(asset).balanceOf(self) >= amount, "short"
        ok, res = raw_call(
            asset,
            abi_encode(to, amount, method_id=method_id("transfer(address,uint256)")),
            max_outsize=32,
            gas=TOKEN_GAS,
            revert_on_failure=False,
        )
        if ok and len(res) > 0:
            ok = convert(res, bool)
    if not ok:
        self.owed[to][asset] += amount
    elif asset != empty(address):
        self.due[asset] -= amount


@internal
def credit(asset: address, to: address, amount: uint256):
    """Credits `amount` to `to` without sending it."""
    if amount > 0:
        self.owed[to][asset] += amount


@internal
def take(to: address, asset: address) -> uint256:
    """Clears a credit and returns it for the caller to send."""
    amount: uint256 = self.owed[to][asset]
    assert amount > 0, "nothing owed"
    self.owed[to][asset] = 0
    if asset != empty(address):
        self.due[asset] -= amount
    return amount
