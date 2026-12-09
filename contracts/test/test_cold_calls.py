# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Gas measured as a transaction pays it (as_tx.py): the verifier call the
pool forwards and a verify through the entry each cost the same on their first
and second call, every part cold both times. Where titanoboa keeps what a call
warmed, the second call reads 2,500 lower for each part."""

import boa

import kit as K
import verifiers
from test_verifier import VERIFY_GAS, pinned
from conftest import load_path


def test_a_measured_call_costs_the_same_twice():
    words, proof = pinned()
    parts, v = verifiers.yul_parts()
    forwarded = []
    for _ in range(2):
        c = boa.env.raw_call(v, data=K.call(proof, words), gas=VERIFY_GAS)
        assert not c.is_error and c.output == (1).to_bytes(32, "big")
        forwarded.append(c.get_gas_used())
    entry = load_path(verifiers.ENTRY, v, parts)
    through = []
    for _ in range(2):
        assert entry.verify(proof, words)
        through.append(entry._computation.get_gas_used())
    print(f"\nthe forwarded call twice: {forwarded}; through the entry twice: {through}")
    assert forwarded[0] == forwarded[1]
    assert through[0] == through[1]
