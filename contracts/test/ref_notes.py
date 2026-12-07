# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The hashes of the note scheme, as a wallet computes them: NON-OS/STARKs
layouts (ref/shield.py; air8/src/shield/hash.rs), held to its vectors in
vectors/notes. Keys and nullifiers are a tagged Poseidon2 sponge: lane 6 the
tag, lane 7 the input length, lanes 0..3 overwritten by each chunk of four
and a permutation after each, the output lanes 0..3. The owner tag and the
commitment are one compression each, the first four lanes of one
permutation of eight inputs (ref_poseidon.node):

  t  = compress(pk, [r0, r1, r2, 6])            r three lanes below p
  cm = compress(t, [v, a0, a1, a2 + 1 * 2^48])  the asset limbs below 2^56, 2^56, 2^48

Lane 7 keeps the two apart: 6 for an owner tag, at least 2^48 for a
commitment. `pay` computes cm on chain the same way."""

import ref_poseidon as pos
import ref_record as sr

CM, NF, NF_DUMMY, NK, PK, T = 1, 2, 3, 4, 5, 6
LIMB_BITS = (56, 56, 48)


def sponge(tag, x):
    """Lane 6 the tag, lane 7 the input length; chunks of four into lanes 0..3."""
    s = [0] * 6 + [tag, len(x)]
    for i in range(0, len(x), 4):
        chunk = list(x[i : i + 4]) + [0] * (4 - len(x[i : i + 4]))
        s = pos.permute(chunk + s[4:])
    return s[:4]


def keys(sk):
    nk = sponge(NK, sk)
    return nk, sponge(PK, nk)


def owner_tag(pk, r):
    """t = compress(pk, [r0, r1, r2, T]): four lanes from a three-lane r."""
    assert len(r) == 3 and all(0 <= x < pos.P for x in r)
    return pos.node(pk, list(r) + [T])


def commit_limbs(t, v, limbs):
    """cm = compress(t, [v, a0, a1, a2 + CM 2^48]) over an asset given as its
    three limbs, each below its width."""
    assert all(0 <= a < 1 << b for a, b in zip(limbs, LIMB_BITS)) and 0 <= v < sr.VALUE_LIMIT
    a0, a1, a2 = limbs
    return pos.node(t, [v, a0, a1, a2 + (CM << LIMB_BITS[2])])


def note_commit(t, v, asset):
    """cm of `v` units of the 20-byte `asset` (zero for ETH) under the tag t."""
    return commit_limbs(t, v, sr.asset_limbs(asset))


def nullifier(nk, cm, position):
    return pos.to_word(sponge(NF, list(nk) + pos.from_word(cm) + [position]))


def dummy_nullifier(seed):
    return pos.to_word(sponge(NF_DUMMY, list(seed) + [0] * 5))
