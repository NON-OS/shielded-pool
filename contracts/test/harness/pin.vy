# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""An entry for a test verifier: it names the verifier, as the thin entry
does, without checking its code."""

VERIFIER: public(immutable(address))


@deploy
def __init__(verifier: address):
    VERIFIER = verifier
