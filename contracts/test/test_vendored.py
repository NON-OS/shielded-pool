# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The vendored verifier is the one NON-OS/STARKs pins, byte for byte: the
22 Vyper files of contracts/verifier/vyper, the 16 Yul sources of
contracts/verifier/yul/src and the entry, each set hashed as
`sha256sum * | sha256sum` gives it, equal the digests of the same files in
NON-OS/STARKs (evm/vyper, evm/src, evm/vyper/t1_entry.vy) at d3997a7, where
they are as they were at 6bee549 (ci/starks_pin.py compares them with a
checkout); the
digest in the Vyper README is the same; and the entry, which holds the
runtime code hash of each part and of the verifier, accepts the compiled
Yul of t1_yul.json, so a build that differs in one byte from the pinned one
is refused. A drift in any source or in the build fails here."""

import hashlib
import os
import re

import boa

import verifiers

HERE = os.path.dirname(os.path.abspath(__file__))
VERIFIER = os.path.join(HERE, "..", "verifier")
# Digests of the same files in NON-OS/STARKs at d3997a7 (unchanged since 6bee549).
VYPER = "354743a47186b14e53f45c0edefbc623ab4934411835efdb270de873b5e0ba51"
YUL = "e3d1098159a217fc80f30c550eab4a1b681c9143a7f6d0e178f03eabee9cc319"
ENTRY = "e5f5134d1d22971778655e1ea4ddc48a93df0ce45116b40f66af786eaec425ac"


def digest(d, ext):
    """`sha256sum *.ext | sha256sum` in directory d."""
    lines = "".join(f"{hashlib.sha256(open(os.path.join(d, n), 'rb').read()).hexdigest()}  {n}\n"
                    for n in sorted(os.listdir(d)) if n.endswith(ext))
    return hashlib.sha256(lines.encode()).hexdigest()


def test_the_sources_are_the_pinned_ones():
    assert digest(os.path.join(VERIFIER, "vyper"), ".vy") == VYPER
    assert digest(os.path.join(VERIFIER, "yul", "src"), ".sol") == YUL
    assert hashlib.sha256(open(os.path.join(VERIFIER, "entry.vy"), "rb").read()).hexdigest() == ENTRY


def test_the_vyper_readme_names_the_same_digest():
    readme = open(os.path.join(VERIFIER, "vyper", "README.md")).read()
    assert VYPER in re.findall(r"`([0-9a-f]{64})`", readme)


def test_the_entry_accepts_the_pinned_build():
    with boa.env.anchor():
        e = verifiers.yul()
        assert e.VERIFIER() != "0x" + "00" * 20
