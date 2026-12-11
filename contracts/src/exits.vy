# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The pool's public exit: credited payouts
@notice Anyone may call `claim`. It pays a payout that was credited because
        its recipient refused it or because it settled inside an ERC-4337
        validation. It shares the pool's single reentrancy lock.
"""

import payout as payout

uses: payout

interface Token:
    def transfer(receiver: address, amount: uint256) -> bool: nonpayable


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
