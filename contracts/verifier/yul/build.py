#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Compiles the Yul transfer verifier (src/) with solc 0.8.28 at the
settings each part is pinned at and writes the creation code of every contract
to t2_yul.json, or with --check fails if the file differs from a fresh
build. contracts/verifier/entry.vy holds the runtime code hash of each part and
that of the verifier, so a build that differs in one byte is refused at
deployment.

    python3 build.py [--check]
"""

import hashlib
import json
import os
import sys

import solcx
import solcx.install

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "t2_yul.json")
SOLC = "0.8.28"
# SHA-256 of solc v0.8.28+commit.7893614a for each platform it is built on, as
# the release lists of binaries.soliditylang.org give them (linux-amd64 and
# macosx-amd64): a compiler with other bytes is refused. Whichever compiles,
# the bytes it makes must equal t2_yul.json and deploy/hashes.json.
SOLC_SHA256 = {
    "9a0fb7e0db2c0641dbae1c5cc645dc686820c83af516226abb1c0a2f76636f25": "solc-linux-amd64",
    "81515b0e53deaa266d549545ccaac0a5a96e6d4e8201c77f673b2c710976d9ea": "solc-macosx-amd64",
}
# The optimizer runs NON-OS/STARKs compiles the parts with (evm/tests/evm.py):
# the code tuned for call gas, not size. entry.vy pins the hashes of that code.
RUNS = 1_000_000
# Each part in the order of the verifier: (contract, via-IR, optimizer). T2Replay
# is carried by T2Deep, which holds both. T2Fri is compiled without the
# optimizer: it returns its last folds for T2Last1 and T2Last2, which evaluate
# the two halves of the 256-coefficient last layer.
PARTS = ([("T2Replay", False, True), ("T2Merkle", True, True), ("T2Deep", False, True), ("T2Fri", False, False),
          ("T2Periodic", False, False), ("T2Lane0", False, False), ("T2Lane1", False, False),
          ("T2Transitions", False, False)] + [(f"T2Rules{k}", False, False) for k in range(1, 5)]
         + [("T2Inverses1", False, False), ("T2Inverses2", False, False), ("T2Rest", False, False),
            ("T2Last1", False, True), ("T2Last2", False, True)])
SHARED = {"T2Replay": "T2Deep"}


def pinned_solc():
    """Installs solc SOLC if absent and refuses it unless its bytes hash to
    one of SOLC_SHA256."""
    solcx.install_solc(SOLC)
    path = str(solcx.install.get_executable(SOLC))
    with open(path, "rb") as f:
        got = hashlib.sha256(f.read()).hexdigest()
    if got not in SOLC_SHA256:
        sys.exit(f"solc {SOLC} at {path} has SHA-256 {got}, not one of the pinned {sorted(SOLC_SHA256)}")


def creation(name, via_ir, optimize):
    extra = {"optimize": True, "optimize_runs": RUNS} if optimize else {}
    out = solcx.compile_files([os.path.join(HERE, "src", f"{name}.sol")], output_values=["bin"], solc_version=SOLC,
                              via_ir=via_ir, base_path=HERE, allow_paths=[HERE], **extra)
    return out[next(k for k in out if k.endswith(":" + name))]["bin"]


def build():
    pinned_solc()
    parts = {n: creation(n, ir, opt) for n, ir, opt in PARTS if n not in SHARED}
    return {"solc": SOLC, "order": [SHARED.get(n, n) for n, _, _ in PARTS], "parts": parts,
            "verifier": creation("T2VerifierYul", True, True)}


if __name__ == "__main__":
    text = json.dumps(build(), indent=1) + "\n"
    if "--check" in sys.argv[1:]:
        with open(OUT) as f:
            sys.exit(0 if f.read() == text else 1)
    with open(OUT, "w") as f:
        f.write(text)
