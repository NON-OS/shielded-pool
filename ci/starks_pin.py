#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The verifier the pool deploys is the one NON-OS/STARKs generates at the
pinned commit, shown against a checkout of that repository.

    python3 ci/starks_pin.py STARKS_DIR [RUST_BIN WASM [--node node]]

STARKS_DIR is a clean checkout of NON-OS/STARKs at COMMIT. In order:

1. the checkout is at COMMIT, with no change under evm/, ci/ or spec/;
2. every generator of the verifier there (ci/gen_vyper_*.py, ci/gen_yul_*.py)
   passes --check, so evm/src and evm/vyper are what the generators write;
3. the 16 Yul sources, the 22 reference Vyper files and the entry of this
   repository equal the files of the same name there, byte for byte, and
   the pinned proof and its words are those of spec/t1;
4. evm/src/Poseidon2.sol there compiles to the Poseidon2 runtime of this
   repository;
5. with RUST_BIN (target/release/t1_verify_dir) and WASM (the nox_verify_wasm
   module) built from that checkout: its ci/cross_verify.py, the cases
   unchanged, on spec/t1 and spec/t1-user, with the EVM side replaced by this
   repository: "yul" is the deployment contracts/script/plan.py plans (the
   18 creation transactions, run on a local EVM, asked through the deployed
   entry) and "vyper" the reference set of contracts/verifier/vyper. All
   four verifiers must accept the proof and refuse every forgery.

Exit 0 when every step holds, 1 otherwise. Nothing is written to either
repository."""

import argparse
import glob
import importlib.util
import os
import subprocess
import sys

COMMIT = "d3997a706a49f8dddbea4369460d07e9b16ab4f5"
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


def generators(starks):
    gens = sorted(glob.glob(os.path.join(starks, "ci", "gen_vyper_*.py")) + glob.glob(os.path.join(starks, "ci", "gen_yul_*.py")))
    for g in gens:
        r = subprocess.run([sys.executable, g, "--check"], cwd=starks, capture_output=True, text=True)
        if r.returncode:
            fail(f"{os.path.basename(g)} --check: {(r.stdout + r.stderr).strip()[-400:]}")
    if len(gens) != 18:
        fail(f"{len(gens)} generators, expected 18")
    print(f"2. {len(gens)} generators pass --check: evm/src and evm/vyper are their output")


def same(mine, theirs):
    with open(mine, "rb") as a, open(theirs, "rb") as b:
        if a.read() != b.read():
            fail(f"{os.path.relpath(mine, ROOT)} differs from {theirs}")


def sources(starks):
    yul = sorted(glob.glob(os.path.join(VERIFIER, "yul", "src", "*.sol")))
    vy = sorted(glob.glob(os.path.join(VERIFIER, "vyper", "*.vy")))
    if (len(yul), len(vy)) != (16, 22):
        fail(f"{len(yul)} Yul sources and {len(vy)} Vyper files, expected 16 and 22")
    for f in yul:
        same(f, os.path.join(starks, "evm", "src", os.path.basename(f)))
    for f in vy:
        same(f, os.path.join(starks, "evm", "vyper", os.path.basename(f)))
    same(os.path.join(VERIFIER, "entry.vy"), os.path.join(starks, "evm", "vyper", "t1_entry.vy"))
    for name in ("proof.bin", "words.json"):
        same(os.path.join(TEST, "vectors", "t1_pin", name), os.path.join(starks, "spec", "t1", name))
    print("3. 16 Yul sources, 22 Vyper files, the entry and the pinned proof equal those of the checkout")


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


def pool_evm(all_cases):
    """The EVM side of cross_verify.py, on this repository: the planned
    deployment through its entry, and the reference Vyper set."""
    sys.path[:0] = [TEST, os.path.join(ROOT, "contracts", "script")]
    import boa
    import plan
    import verifiers
    p = plan.plan({"chain_id": 1, "deployer": "0x" + "d0" * 20, "nonce": 0, "fee_receiver": "0x" + "fe" * 20})
    for tx in p["transactions"][:16]:  # the 14 parts, the verifier, the entry
        boa.env.evm.vm.state.set_nonce(bytes.fromhex(tx["from"][2:]), tx["nonce"])
        boa.env.deploy(sender=tx["from"], bytecode=bytes.fromhex(tx["data"][2:]))
    if not plan.self_check({"contracts": {t["name"]: p["contracts"][t["name"]] for t in p["transactions"][:16]}},
                           boa.env.get_code):
        fail("the planned verifier did not deploy as planned")
    entry = boa.load_partial(os.path.join(VERIFIER, "entry.vy")).at(p["entry"])
    res = {"vyper": {}, "yul": {}}
    for name, proof, words in all_cases:
        for label, c in (("vyper", verifiers.vyper()), ("yul", entry)):
            try:
                ok = bool(c.verify(proof, words))
            except Exception:
                ok = False
            res[label][name] = "accept" if ok else "refuse"
    return res


def cross(starks, rust, wasm, node):
    spec = importlib.util.spec_from_file_location("cross_verify", os.path.join(starks, "ci", "cross_verify.py"))
    cv = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(cv)
    cv.evm = pool_evm
    for statement in ("t1", "t1-user"):
        sys.argv = ["cross_verify.py", rust, wasm, "--node", node, "--spec", os.path.join(starks, "spec", statement)]
        if cv.main():
            fail(f"cross_verify.py on spec/{statement} with the deployment of the pool")
    print("5. cross_verify.py of the checkout, on the planned deployment of the pool: all four verifiers agree")


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("starks")
    a.add_argument("rust", nargs="?")
    a.add_argument("wasm", nargs="?")
    a.add_argument("--node", default="node")
    args = a.parse_args()
    starks = os.path.abspath(args.starks)
    checkout(starks)
    generators(starks)
    sources(starks)
    poseidon(starks)
    if args.rust and args.wasm:
        cross(starks, os.path.abspath(args.rust), os.path.abspath(args.wasm), args.node)
    else:
        print("5. skipped: no RUST_BIN and WASM given")
    return 0


if __name__ == "__main__":
    sys.exit(main())
