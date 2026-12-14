# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title Taking a token from its payer
@notice A token deposit or payment is taken by transferFrom, after an
        optional EIP-2612 permit, and refused unless the pool's balance rose
        by exactly the amount: a token that delivers less (a fee on
        transfer, a rebase) is refused rather than credited. A token the
        pool holds less of than it owes takes no more deposits: a balance
        that shrank (a negative rebase, a burn, a fee turned on) is never
        made up from a later payer.
"""

interface Token:
    def transferFrom(sender: address, receiver: address, amount: uint256) -> bool: nonpayable
    def balanceOf(owner: address) -> uint256: view

# A permit front-run by a copy fails here without stopping the transfer, which
# then rests on the allowance alone.
PERMIT_GAS: constant(uint256) = 100000


# EIP-2612 permit; a zero deadline means none.
struct Permit:
    deadline: uint256
    v: uint8
    r: bytes32
    s: bytes32


@internal
def take(asset: address, payer: address, gross: uint256, permit: Permit, due: uint256):
    """Takes `gross` of `asset` from `payer`, after its permit if given,
    while the pool holds at least the `due` it owes in that token."""
    if permit.deadline != 0:
        tried: bool = raw_call(
            asset,
            abi_encode(payer, self, gross, permit.deadline, permit.v, permit.r, permit.s,
                       method_id=method_id("permit(address,address,uint256,uint256,uint8,bytes32,bytes32)")),
            gas=PERMIT_GAS,
            revert_on_failure=False,
        )
    held: uint256 = staticcall Token(asset).balanceOf(self)
    assert held >= due, "short"
    assert extcall Token(asset).transferFrom(payer, self, gross, default_return_value=True), "deposit"
    assert staticcall Token(asset).balanceOf(self) == held + gross, "received"
