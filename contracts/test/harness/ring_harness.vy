# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# Test harness: the root ring of the pool, pushed directly.

import ring

initializes: ring

exports: (ring.count, ring.root)


@external
def push(n: uint256, new_root: bytes32):
    ring.push(n, new_root)
