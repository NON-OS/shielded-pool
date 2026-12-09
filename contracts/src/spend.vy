# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The pool's nullifiers
@notice A nullifier is accepted once: it must be unspent, and is marked
        spent in the same step, so a record naming one nullifier twice is
        refused at its second.
"""

spent: public(HashMap[bytes32, bool])


@internal
def spend(nf: bytes32):
    assert not self.spent[nf], "spent"
    self.spent[nf] = True


@internal
@view
def unspent(nf: bytes32):
    """Refused as `spend` refuses, with nothing written."""
    assert not self.spent[nf], "spent"

