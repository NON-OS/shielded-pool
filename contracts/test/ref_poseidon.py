# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Poseidon2 over Goldilocks, width 8, x^7, and the pool's note tree
over it, as a wallet rebuilds it from chain data. The permutation is
NON-OS/STARKs' reference (ref/poseidon2.py), with its constants and vectors
copied into vectors/poseidon2 (see the README there). The tree is binary over
4-lane digests: node(l, r) = the first four lanes of perm(l || r), the zero
leaf [0, 0, 0, 0], height DEPTH; a transfer inserts the 8-leaf subtree of
its queued leaves q0..q3 and its outputs cm0, cm1, cm2 and a zero leaf at
position n of the 2**(DEPTH - SUB_HEIGHT) slots at height SUB_HEIGHT. DEPTH,
SUB_HEIGHT and ZERO_TOP are read from contracts/src/tree.vy, the one place
they are set."""

import json
import os
import re

P = 2**64 - 2**32 + 1
HERE = os.path.dirname(os.path.abspath(__file__))
VEC = os.path.join(HERE, "vectors", "poseidon2")
TREE_VY = open(os.path.join(HERE, "..", "src", "tree.vy")).read()


def tree_constant(name):
    """A constant of contracts/src/tree.vy, written there as a decimal."""
    return int(re.search(rf"^{name}: constant\(uint256\) = (\d+)$", TREE_VY, re.M).group(1))


DEPTH, SUB_HEIGHT, ZERO_TOP = (tree_constant(n) for n in ("DEPTH", "SUB_HEIGHT", "ZERO_TOP"))


def _constants():
    ext0, ext1, internal, diag = [[0] * 8 for _ in range(4)], [[0] * 8 for _ in range(4)], [0] * 22, [0] * 8
    for line in open(os.path.join(VEC, "constants.txt")):
        w = line.split()
        if w[0] in ("ext0", "ext1"):
            (ext0 if w[0] == "ext0" else ext1)[int(w[1])][int(w[2])] = int(w[3])
        elif w[0] == "int":
            internal[int(w[1])] = int(w[2])
        else:
            diag[int(w[1])] = int(w[2])
    return ext0, internal, ext1, diag


EXT0, INT, EXT1, DIAG = _constants()


def _m4(x):
    return [(2 * x[0] + 3 * x[1] + x[2] + x[3]) % P, (x[0] + 2 * x[1] + 3 * x[2] + x[3]) % P,
            (x[0] + x[1] + 2 * x[2] + 3 * x[3]) % P, (3 * x[0] + x[1] + x[2] + 2 * x[3]) % P]


def _external(s):
    a, b = _m4(s[:4]), _m4(s[4:])
    return [(2 * a[i] + b[i]) % P for i in range(4)] + [(a[i] + 2 * b[i]) % P for i in range(4)]


def _internal(s):
    t = sum(s) % P
    return [(x * d + t) % P for x, d in zip(s, DIAG)]


def permute(s):
    s = _external(list(s))
    for rc in EXT0:
        s = _external([pow((x + c) % P, 7, P) for x, c in zip(s, rc)])
    for rc in INT:
        s = _internal([pow((s[0] + rc) % P, 7, P)] + s[1:])
    for rc in EXT1:
        s = _external([pow((x + c) % P, 7, P) for x, c in zip(s, rc)])
    return s


def node(left, right):
    return permute(list(left) + list(right))[:4]


# ZEROS[h], the empty node at height h, for every height the table of tree.vy holds.
ZEROS = [[0, 0, 0, 0]]
for _ in range(ZERO_TOP):
    ZEROS.append(node(ZEROS[-1], ZEROS[-1]))


def to_word(limbs):
    """Four limbs, low first, as the 32-byte word the pool stores: BE64(l3)..BE64(l0)."""
    return b"".join(x.to_bytes(8, "big") for x in reversed(limbs))


def from_word(w):
    return [int.from_bytes(w[24 - 8 * i : 32 - 8 * i], "big") for i in range(4)]


# A transfer inserts one subtree of 8 leaves, [q0, q1, q2, q3, cm0, cm1, cm2, 0]:
# the queued leaves it takes, then its three outputs; DEPTH - SUB_HEIGHT levels
# above it.
OUTPUT_AT = 4


class Tree:
    """The note tree as a frontier of subtree roots at heights 3..31."""

    def __init__(self):
        self.count, self.branch = 0, {}

    def insert(self, cm0, cm1, cm2, q=()):
        """Inserts one transfer's subtree, its queued leaves `q` (at most
        four words, zero past the last) first; returns the new root."""
        q = list(q) + [bytes(32)] * (4 - len(q))
        leaves = [from_word(w) for w in q + [cm0, cm1, cm2]] + [ZEROS[0]]
        while len(leaves) > 1:
            leaves = [node(leaves[i], leaves[i + 1]) for i in range(0, len(leaves), 2)]
        n, x = self.count, leaves[0]
        for lvl in range(DEPTH - SUB_HEIGHT):
            if (n >> lvl) & 1 == 0:
                self.branch[lvl] = x
                break
            x = node(self.branch[lvl], x)
        self.count = n + 1
        return self.root()

    def root(self):
        n, r = self.count, ZEROS[SUB_HEIGHT]
        for lvl in range(DEPTH - SUB_HEIGHT):
            r = node(self.branch[lvl], r) if (n >> lvl) & 1 else node(r, ZEROS[SUB_HEIGHT + lvl])
        return to_word(r)


def check_vectors():
    v = json.load(open(os.path.join(VEC, "vectors.json")))
    assert all(permute(c["in"]) == c["out"] for c in v["permute"])
    assert all(node(c["l"], c["r"]) == c["out"] for c in v["compress"])
    assert ZEROS == v["zeros"] and ZEROS[-1] == v["empty_root_height_32"]
