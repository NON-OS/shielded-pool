# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The transfer verifier, pinned by code hash
@notice One verifier for every proof the pool checks: a transfer and an
        ERC-4337 withdrawal. The pool
        calls it directly, `staticcall Verifier(VERIFIER).verify(proof,
        pub)`, so the proof is never copied into an internal call's frame.
"""

import account as aa
import statement as st

interface Verifier:
    def verify(proof: Bytes[aa.PROOF_MAX], pub: uint256[st.PUB]) -> bool: view

VERIFIER: public(immutable(address))


@deploy
def __init__(verifier: address, verifier_codehash: bytes32):
    assert verifier.codehash == verifier_codehash, "verifier code"
    VERIFIER = verifier
