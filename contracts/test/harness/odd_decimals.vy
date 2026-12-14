# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test token only: a token whose `decimals()` the pool must refuse, by
        mode: 0 has none (the call reverts), 1 answers in 64 bytes, 2 runs
        past the gas the pool gives the call. Never deployed.
"""

mode: public(uint256)
balanceOf: public(HashMap[address, uint256])


@deploy
def __init__(mode_: uint256):
    self.mode = mode_


@external
@view
def decimals() -> Bytes[64]:
    assert self.mode != 0
    if self.mode == 2:
        x: uint256 = 0
        for i: uint256 in range(100000):
            x = x + self.balanceOf[convert(i, address)]
    return b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x06"
