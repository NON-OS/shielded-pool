# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Pinned vectors of the outgoing seal (ref_change.py): for fixed inputs,
the outgoing key, both change blindings, the seal key and the 48-byte seal.
The wallet core reproduces every one byte for byte."""

import json
import os
from hashlib import sha256

import ref_change as ch
import ref_poseidon as pos
import ref_record as sr


SEAL_VECTORS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "vectors", "seal.json")


def det(tag, n):
    return b"".join(sha256(f"{tag}/{i}".encode()).digest() for i in range(n // 32 + 1))[:n]


def seal_cases():
    """Fixed inputs, for a second implementation (the wallet core) to match:
    the outgoing key, both change blindings, the seal key and the seal."""
    out = []
    for k, values in enumerate(([0, 0, 0], [1, 2, 3], [sr.VALUE_LIMIT - 1, 7, 0], [10**9, 0, 2**40 + 5])):
        sk = [int.from_bytes(det(f"sk{k}/{i}", 8), "big") % ch.P for i in range(4)]
        nk, _ = ch.keys(sk)
        nf0, nf1, cm0 = (pos.to_word([int.from_bytes(det(f"{t}{k}/{i}", 8), "big") % ch.P for i in range(4)])
                         for t in ("nf0", "nf1", "cm0"))
        header = det(f"header{k}", sr.HEADER)
        o = ch.ovk(nk)
        rho1, rho2 = ch.blindings(o, nf0, nf1, cm0)
        key = ch.seal_key(o, header)
        out.append({"nk": nk, "nf0": nf0.hex(), "nf1": nf1.hex(), "cm0": cm0.hex(), "header": header.hex(),
                    "values": values, "ovk": o.hex(), "rho1": rho1, "rho2": rho2, "seal_key": key.hex(),
                    "seal": ch.seal(key, values).hex()})
    return {"seal_bytes": ch.SEAL, "cases": out}


def test_seal_vectors_are_pinned():
    with open(SEAL_VECTORS) as f:
        assert json.load(f) == seal_cases()
    for c in seal_cases()["cases"]:
        assert ch.open_seal(bytes.fromhex(c["seal_key"]), bytes.fromhex(c["seal"])) == c["values"]
