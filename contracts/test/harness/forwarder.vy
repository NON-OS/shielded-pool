# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""An account that is a contract: it passes a call and its value on, as a
multisig or a smart account does. The call arrives in two pieces, so the
input of the transaction that reaches the pool through it holds neither a
record nor a payment as one run of bytes."""

MAX: constant(uint256) = 70000


@external
@payable
def forward(to: address, head: Bytes[MAX], tail: Bytes[MAX]):
    raw_call(to, concat(head, tail), value=msg.value)
