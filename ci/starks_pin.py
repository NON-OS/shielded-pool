#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The verifier the pool deploys is the one NON-OS/STARKs generates at the
pinned commit, shown against a checkout of that repository.

    python3 ci/starks_pin.py STARKS_DIR [--stride N]

STARKS_DIR is a clean checkout of NON-OS/STARKs at COMMIT. In order:

1. the checkout is at COMMIT, with no change under evm/, ci/ or spec/;
2. every generator of the verifier there (ci/gen_vyper_*.py, ci/gen_yul_*.py)
   passes --check at the T1 set and every one of the T2 set at NONOS_SET=t2,
   so evm/src and evm/vyper are what the generators write;
3. the 18 T2 Yul sources and the entry of this repository equal the files of
   the same name there (evm/src, evm/vyper/t2_entry.vy), byte for byte, and
   the pinned proof, its words and shape are those of spec/t2;
4. evm/src/Poseidon2.sol there compiles to the Poseidon2 runtime of this
   repository;
5. the deployment contracts/script/plan.py plans (the parts, the verifier and
   the entry, run on a local EVM) accepts the proof of spec/t2 for its words,
   refuses it for a changed word, and refuses every proof with one bit of
   spec/t2/proof.bin flipped, at every N-th bit (default 4096).

Exit 0 when every step holds, 1 otherwise. Nothing is written to either
repository."""

import argparse
import glob
import os
import subprocess
import sys

COMMIT = "875988ce2773b1d77d0414ff522c551ce10044f1"
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
VERIFIER = os.path.join(ROOT, "contracts", "verifier")
TEST = os.path.join(ROOT, "contracts", "test")


def fail(why):
    print(f"FAIL: {why}", file=sys.stderr)
    sys.exit(1)


def git(starks, *args):
    return subprocess.run(["git", "-C", starks, *args], capture_output=True, text=True, check=True).stdout.strip()


def checkout(starks):
    head = git(starks, "rev-parse", "HEAD")
    if head != COMMIT:
        fail(f"{starks} is at {head}, not {COMMIT}")
    dirty = git(starks, "status", "--porcelain", "--", "evm", "ci", "spec")
    if dirty:
        fail(f"{starks} has changes under evm/, ci/ or spec/:\n{dirty}")
    print(f"1. NON-OS/STARKs at {COMMIT[:7]}, evm/, ci/ and spec/ unchanged")


T1_ONLY = {"gen_vyper_divisors.py", "gen_vyper_queries.py", "gen_vyper_sort.py"}
T2_ONLY = {"gen_yul_last.py"}


def generators(starks):
    gens = sorted(glob.glob(os.path.join(starks, "ci", "gen_vyper_*.py")) + glob.glob(os.path.join(starks, "ci", "gen_yul_*.py")))
    runs = 0
    for g in gens:
        n = os.path.basename(g)
        for s in [x for x, skip in (("t1", T2_ONLY), ("t2", T1_ONLY)) if n not in skip]:
            r = subprocess.run([sys.executable, g, "--check"], cwd=starks, capture_output=True, text=True,
                               env={**os.environ, "NONOS_SET": s})
            if r.returncode:
                fail(f"NONOS_SET={s} {n} --check: {(r.stdout + r.stderr).strip()[-400:]}")
            runs += 1
    if (len(gens), runs) != (19, 34):
        fail(f"{len(gens)} generators and {runs} checks, expected 19 and 34")
    print(f"2. {len(gens)} generators pass {runs} checks at T1 and T2: evm/src and evm/vyper are their output")


def same(mine, theirs):
    with open(mine, "rb") as a, open(theirs, "rb") as b:
        if a.read() != b.read():
            fail(f"{os.path.relpath(mine, ROOT)} differs from {theirs}")


def sources(starks):
    yul = sorted(glob.glob(os.path.join(VERIFIER, "yul", "src", "*.sol")))
    if len(yul) != 18 or not all(os.path.basename(f).startswith("T2") for f in yul):
        fail(f"{len(yul)} Yul sources, expected the 18 of T2")
    for f in yul:
        same(f, os.path.join(starks, "evm", "src", os.path.basename(f)))
    same(os.path.join(VERIFIER, "entry.vy"), os.path.join(starks, "evm", "vyper", "t2_entry.vy"))
    for name in ("proof.bin", "words.json", "shape.txt"):
        same(os.path.join(TEST, "vectors", "t2_pin", name), os.path.join(starks, "spec", "t2", name))
    print("3. 18 Yul sources, the entry and the pinned T2 proof equal those of the checkout")


def poseidon(starks):
    import solcx
    here = os.getcwd()
    os.chdir(os.path.join(starks, "evm"))  # the source unit is named from evm/, as the tests there name it
    try:
        out = solcx.compile_files(["src/Poseidon2.sol"], output_values=["bin-runtime"], solc_version="0.8.28",
                                  via_ir=True, optimize=True, optimize_runs=200, base_path=".", allow_paths=["."])
    finally:
        os.chdir(here)
    built = "0x" + out["src/Poseidon2.sol:Poseidon2"]["bin-runtime"]
    with open(os.path.join(ROOT, "contracts", "src", "poseidon2", "runtime.hex")) as f:
        if f.read().strip() != built:
            fail("evm/src/Poseidon2.sol of the checkout does not compile to contracts/src/poseidon2/runtime.hex")
    print(f"4. Poseidon2.sol of the checkout compiles to the {len(built) // 2 - 1:,} bytes of runtime.hex")


def planned_entry():
    """The entry of the deployment plan.py plans, deployed on a local EVM."""
    sys.path[:0] = [TEST, os.path.join(ROOT, "contracts", "script")]
    import boa
    import plan
    p = plan.plan({"chain_id": 1, "deployer": "0x" + "d0" * 20, "nonce": 0})
    head = [t for t in p["transactions"] if t["name"] not in ("Poseidon2", "ShieldedPool")]
    for tx in head:  # the parts, the verifier, the entry
        boa.env.evm.vm.state.set_nonce(bytes.fromhex(tx["from"][2:]), tx["nonce"])
        boa.env.deploy(sender=tx["from"], bytecode=bytes.fromhex(tx["data"][2:]))
    if not plan.self_check({"contracts": {t["name"]: p["contracts"][t["name"]] for t in head}}, boa.env.get_code):
        fail("the planned verifier did not deploy as planned")
    return boa.load_partial(os.path.join(VERIFIER, "entry.vy")).at(p["entry"])


def answers(entry, proof, words):
    try:
        return bool(entry.verify(proof, words))
    except Exception:
        return False


def chain(starks, stride):
    import json
    entry = planned_entry()
    with open(os.path.join(starks, "spec", "t2", "proof.bin"), "rb") as f:
        proof = f.read()
    with open(os.path.join(starks, "spec", "t2", "words.json")) as f:
        words = [int(x) for x in json.load(f)["words"]]
    if not answers(entry, proof, words):
        fail("the planned deployment refuses the proof of spec/t2")
    if answers(entry, proof, [words[0] ^ 1] + words[1:]):
        fail("the planned deployment accepts spec/t2 for a changed word")
    flips = range(0, 8 * len(proof), stride)
    for bit in flips:
        bad = bytearray(proof)
        bad[bit // 8] ^= 1 << (bit % 8)
        if answers(entry, bytes(bad), words):
            fail(f"the planned deployment accepts spec/t2 with bit {bit} flipped")
    print(f"5. the planned deployment accepts spec/t2, refuses a changed word and {len(flips):,} one-bit forgeries")


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("starks")
    a.add_argument("--stride", type=int, default=4096)
    args = a.parse_args()
    starks = os.path.abspath(args.starks)
    checkout(starks)
    generators(starks)
    sources(starks)
    poseidon(starks)
    chain(starks, max(1, args.stride))
    return 0


if __name__ == "__main__":
    sys.exit(main())
