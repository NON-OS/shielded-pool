# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The pool's two public exits: credited payouts and accrued fees
@notice Anyone may call either. `claim` pays a payout that was credited
        because its recipient refused it or because it settled inside an
        ERC-4337 validation; `send_fees` sends the accrued fees to the fixed
        receiver. Both share the pool's single reentrancy lock.
"""

import payout as payout
import fee as fee_mod

uses: payout
uses: fee_mod

interface Token:
    def transfer(receiver: address, amount: uint256) -> bool: nonpayable

event FeesSent:
    asset: indexed(address)
    amount: uint256

FEE_RECEIVER: public(immutable(address))


@deploy
def __init__(fee_receiver: address):
    assert fee_receiver != empty(address), "fee receiver"
    FEE_RECEIVER = fee_receiver


@internal
def _send(asset: address, to: address, amount: uint256):
    if asset == empty(address):
        # All the gas left: a wallet that is a contract takes more than the
        # 2,300 a bounded payout forwards. The credit is cleared before this
        # call and every function that changes the pool is locked.
        send(to, amount, gas=msg.gas)
    else:
        assert extcall Token(asset).transfer(to, amount, default_return_value=True), "transfer"


@external
@nonreentrant
def claim(to: address, asset: address):
    """
    @notice Pays a credited payout to its recipient.
    @param to The recipient of the credit.
    @param asset ETH (the zero address) or a token.
    """
    self._send(asset, to, payout.take(to, asset))


@external
@nonreentrant
def send_fees(asset: address):
    """
    @notice Sends the fees accrued in `asset` to the fixed receiver, keeping
            one base unit.
    @dev A receiver that refuses delays only its own fees.
    @param asset ETH (the zero address) or a token.
    """
    amount: uint256 = fee_mod.take_all(asset)
    self._send(asset, FEE_RECEIVER, amount)
    log FeesSent(asset=asset, amount=amount)
