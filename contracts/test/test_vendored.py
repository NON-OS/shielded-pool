# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The vendored verifier is the one NON-OS/STARKs pins, byte for byte: the
18 T2 Yul sources of contracts/verifier/yul/src and the entry, each set
hashed as `sha256sum * | sha256sum` gives it, equal the digests of the same
files in NON-OS/STARKs (evm/src/T2*.sol, evm/vyper/t2_entry.vy) at ab04a9d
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
# Digests of the same files in NON-OS/STARKs at ab04a9d.
YUL = "cbc02cbf2eaed8d59dca63dabb7c6380c542622157dffe278a3e64823589c742"
ENTRY = "01edd4afa33a963af6c034a3ec333f3490d91f7fe31d9a3cdf2b3418a7e284f5"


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
