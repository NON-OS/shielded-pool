# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""ring.vy against formal/ShieldedPool/Ring.lean: over 8,292 pushes, past the
first time a slot is reused, `root(i)` answers exactly for the last 8,192
counts (window_exact) and every answer is the root pushed after i transfers
(root_is_history); a push at another count is refused."""

import os

import boa

from conftest import load

RING = 8192


def test_the_ring_answers_its_window_with_the_history():
    r = load("ring_harness.vy")
    empty = r.root(0)
    hist = []
    for n in range(RING + 100):
        root = os.urandom(32)
        r.push(n, root)
        hist.append(root)
        count = n + 1
        probes = {0, 1, count, count - 1, count - RING, count - RING + 1, count - RING - 1, count + 1}
        if n % 997 == 0 or n >= RING - 2:
            probes |= set(range(max(0, count - RING - 2), count + 2, 97))
        for i in probes:
            if i < 0:
                continue
            inside = i <= count < i + RING
            if inside:
                assert r.root(i) == (empty if i == 0 else hist[i - 1]), (count, i)
            else:
                with boa.reverts("root window"):
                    r.root(i)
    with boa.reverts("stale"):
        r.push(r.count() + 1, os.urandom(32))
    with boa.reverts("stale"):
        r.push(r.count() - 1, os.urandom(32))
