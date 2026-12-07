# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A recipient that refuses ETH until `open` is called."""

accept: public(bool)


@external
def open():
    self.accept = True


@external
@payable
def __default__():
    assert self.accept
