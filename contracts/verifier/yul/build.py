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
import platform
import subprocess
import sys
import tempfile
import urllib.request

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
# Where the binary of each platform is served: the path list.json of that platform
# names for 0.8.28. The binary is fetched to a file of its own, hashed, and
# only then made executable and run; it is never run before its hash is known.
SOLC_URL = "https://binaries.soliditylang.org/{0}/solc-{0}-v0.8.28+commit.7893614a"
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


def platform_name():
    """The binaries.soliditylang.org name of this machine, or a refusal."""
    if sys.platform.startswith("linux") and platform.machine() in ("x86_64", "AMD64"):
        return "solc-linux-amd64"
    if sys.platform == "darwin":
        return "solc-macosx-amd64"
    sys.exit(f"no pinned solc {SOLC} for {sys.platform} {platform.machine()}")


def sha256_of(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def pinned_solc():
    """The path of solc SOLC, fetched if absent, refused unless its bytes hash
    to the pin of this platform. Kept where py-solc-x looks for it
    (SOLCX_BINARY_PATH, else ~/.solcx), so the other scripts that compile with
    py-solc-x find this checked binary and fetch nothing."""
    name = platform_name()
    want = next(h for h, n in SOLC_SHA256.items() if n == name)
    folder = os.environ.get("SOLCX_BINARY_PATH") or os.path.join(os.path.expanduser("~"), ".solcx")
    os.makedirs(folder, exist_ok=True)
    path = os.path.join(folder, f"solc-v{SOLC}")
    url = SOLC_URL.format(name.removeprefix("solc-"))
    if not os.path.exists(path):
        fd, part = tempfile.mkstemp(prefix=f"solc-v{SOLC}.", dir=folder)
        try:
            # The default Python user agent is refused by the server.
            req = urllib.request.Request(url, headers={"User-Agent": "build.py"})
            with os.fdopen(fd, "wb") as f, urllib.request.urlopen(req, timeout=120) as r:
                f.write(r.read())
            got = sha256_of(part)
            if got != want:
                sys.exit(f"solc {SOLC} from {url} has SHA-256 {got}, not the pinned {want}")
            os.chmod(part, 0o755)
            os.replace(part, path)
        finally:
            if os.path.exists(part):
                os.remove(part)
    got = sha256_of(path)
    if got != want:
        sys.exit(f"solc {SOLC} at {path} has SHA-256 {got}, not the pinned {want}")
    return path


def creation(solc, name, via_ir, optimize):
    """The creation code of contract name, from the same command line py-solc-x
    gave solc: the combined JSON of bin, base and allowed path HERE."""
    cmd = [solc, os.path.join(HERE, "src", f"{name}.sol"), "--combined-json", "bin", "--base-path", HERE,
           "--allow-paths", HERE]
    if optimize:
        cmd += ["--optimize", "--optimize-runs", str(RUNS)]
    if via_ir:
        cmd.append("--via-ir")
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode:
        sys.exit(f"solc failed on {name}:\n{r.stderr}")
    out = json.loads(r.stdout)["contracts"]
    return out[next(k for k in out if k.endswith(":" + name))]["bin"]


def build():
    solc = pinned_solc()
    parts = {n: creation(solc, n, ir, opt) for n, ir, opt in PARTS if n not in SHARED}
    return {"solc": SOLC, "order": [SHARED.get(n, n) for n, _, _ in PARTS], "parts": parts,
            "verifier": creation(solc, "T2VerifierYul", True, True)}


if __name__ == "__main__":
    text = json.dumps(build(), indent=1) + "\n"
    if "--check" in sys.argv[1:]:
        with open(OUT) as f:
            sys.exit(0 if f.read() == text else 1)
    with open(OUT, "w") as f:
        f.write(text)
