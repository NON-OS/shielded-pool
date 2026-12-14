# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The vendored verifier is the one NON-OS/STARKs pins, byte for byte: the
18 T2 Yul sources of contracts/verifier/yul/src and the entry, each set
hashed as `sha256sum * | sha256sum` gives it, equal the digests of the same
files in NON-OS/STARKs (evm/src/T2*.sol, evm/vyper/t2_entry.vy) at 875988c
(ci/starks_pin.py compares them with a checkout); and the entry, which holds
the runtime code hash of each part and of the verifier, accepts the compiled
Yul of t2_yul.json, so a build that differs in one byte from the pinned one
is refused. A drift in any source or in the build fails here."""

import hashlib
import os

import boa

import verifiers

HERE = os.path.dirname(os.path.abspath(__file__))
VERIFIER = os.path.join(HERE, "..", "verifier")
# Digests of the same files in NON-OS/STARKs at 875988c.
YUL = "55537df48173ebe548cf1afd0055f58c1f64272dede5a02e9abca7d364809cc1"
ENTRY = "1516a5a7a7ad350f2df7e7140a3be2e9e5c0ed7d65565c4a3077b2b2085985ba"


def digest(d, ext):
    """`sha256sum *.ext | sha256sum` in directory d."""
    lines = "".join(f"{hashlib.sha256(open(os.path.join(d, n), 'rb').read()).hexdigest()}  {n}\n"
                    for n in sorted(os.listdir(d)) if n.endswith(ext))
    return hashlib.sha256(lines.encode()).hexdigest()


def test_the_sources_are_the_pinned_ones():
    assert digest(os.path.join(VERIFIER, "yul", "src"), ".sol") == YUL
    assert hashlib.sha256(open(os.path.join(VERIFIER, "entry.vy"), "rb").read()).hexdigest() == ENTRY


def test_the_entry_accepts_the_pinned_build():
    with boa.env.anchor():
        e = verifiers.yul()
        assert e.VERIFIER() != "0x" + "00" * 20
