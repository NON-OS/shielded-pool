# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The note scheme's hashes, as a wallet computes them: NON-OS/STARKs'
layouts (ref/shield.py; air8/src/shield/hash.rs), held to its vectors in
vectors/notes. Each is a tagged Poseidon2 sponge: lane 6 the tag, lane 7 the
input length, lanes 0..3 overwritten by each chunk of four and a permutation
after each, the output lanes 0..3. `commit` is the layout of the pinned
vectors, the asset as one element (0 for ETH, the zero address); the pool's
note commitment is `note_commit`, over an owner tag t = H_T(pk, r), the
value and the asset's three limbs, as `pay` computes it."""

import ref_poseidon as pos
import ref_record as sr

CM, NF, NF_DUMMY, NK, PK, T = 1, 2, 3, 4, 5, 6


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


def asset_id(asset):
    """A record's 20-byte asset as the commitment's element: 0 for ETH."""
    return int(asset != bytes(20))


def commit(pk, v, asset, rho):
    return pos.to_word(sponge(CM, list(pk) + [v, asset_id(asset)] + list(rho)))


def owner_tag(pk, r):
    """t = H_T(pk, r): four lanes."""
    return sponge(T, list(pk) + list(r))


def note_commit(t, v, asset):
    """cm = H_CM(t, v, asset): four lanes, from eight inputs."""
    return sponge(CM, list(t) + [v] + sr.asset_limbs(asset))


def nullifier(nk, cm, position):
    return pos.to_word(sponge(NF, list(nk) + pos.from_word(cm) + [position]))


def dummy_nullifier(seed):
    return pos.to_word(sponge(NF_DUMMY, list(seed) + [0] * 5))
