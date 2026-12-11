# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A recipient that is a contract wallet: taking ETH reads its storage, calls
out and logs, well over the 2,300 gas of a bounded payout. With `pool` set it
also tries each function that changes the pool while it is being paid, and
counts the tries the pool let through."""

event Received:
    sender: indexed(address)
    value: uint256

pool: public(address)
count: public(uint256)
entered: public(uint256)


@external
def aim(pool: address):
    self.pool = pool


@external
@payable
def __default__():
    self.count += 1
    log Received(sender=msg.sender, value=msg.value)
    if self.pool == empty(address):
        return
    me: address = self
    if raw_call(self.pool, abi_encode(me, empty(address), method_id=method_id("claim(address,address)")),
                revert_on_failure=False):
        self.entered += 1
    if raw_call(self.pool, abi_encode(empty(address), method_id=method_id("send_fees(address)")),
                revert_on_failure=False):
        self.entered += 1
    if raw_call(self.pool, method_id("stake()"), revert_on_failure=False):
        self.entered += 1
