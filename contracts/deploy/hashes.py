#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The creation code of every contract of the deployment, by hash.

hashes.json holds, for each of the 20 contracts in the order they are
deployed, the keccak256 and the length of its creation code as the pinned
compilers build it, before any constructor argument: the 14 Yul parts and
the Yul verifier (solc 0.8.28, contracts/verifier/yul/build.py), the entry
and the pool (Vyper 0.4.3 at the settings of contracts/script/plan.py), and
the Poseidon2 runtime behind its 12-byte constructor. It also names the
compilers, the settings, and the two codes the pool pins by hash. The
constructor arguments are addresses, so they differ from one deployer to
the next; the creation code does not, on any machine.

    python3 contracts/deploy/hashes.py            build and compare (exit 1 on any difference)
    python3 contracts/deploy/hashes.py --write    build and rewrite hashes.json

The deploy script refuses a plan whose creation code is not the code listed
here, and the suite runs the comparison (contracts/test/test_plan.py)."""

import json
import os
import sys

from eth_utils import keccak

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "script"))
import plan as planner  # noqa: E402

FILE = os.path.join(HERE, "hashes.json")
POOL = os.path.join(planner.SRC, "ShieldedPool.vy")


def creation():
    """The creation code of each contract, in deployment order, without arguments."""
    with open(planner.YUL) as f:
        yul = json.load(f)
    out = {name: bytes.fromhex(code) for name, code in yul["parts"].items()}
    out["T2VerifierYul"] = bytes.fromhex(yul["verifier"])
    out["entry"] = planner.compiled(planner.ENTRY, "bytecode")
    out["Poseidon2"] = planner.returning(planner.poseidon_runtime())
    out["ShieldedPool"] = planner.compiled(POOL, "bytecode")
    return yul["solc"], out


def build():
    import vyper
    solc, codes = creation()
    return {
        "vyper": vyper.__version__,
        "vyper_settings": planner.VYPER_SETTINGS,
        "solc": solc,
        "creation": {n: {"keccak256": "0x" + keccak(c).hex(), "bytes": len(c)} for n, c in codes.items()},
        "pinned": {"Poseidon2 runtime": "0x" + planner.POSEIDON_CODEHASH.hex(),
                   "EntryPoint v0.7 runtime": "0x" + planner.ENTRY_POINT_CODEHASH.hex()},
    }


def committed():
    with open(FILE) as f:
        return json.load(f)


def differences(plan=None):
    """Every difference between this tree and hashes.json; with a plan, also
    between the creation code of each planned transaction and hashes.json."""
    want, got, out = committed(), build(), []
    for key in ("vyper", "vyper_settings", "solc", "pinned"):
        if want.get(key) != got[key]:
            out.append(f"{key}: built {got[key]}, committed {want.get(key)}")
    if list(want["creation"]) != list(got["creation"]):
        out.append("the contracts or their order differ")
    for name, c in got["creation"].items():
        if want["creation"].get(name) != c:
            out.append(f"{name}: built {c}, committed {want['creation'].get(name)}")
    for tx in (plan or {}).get("transactions", []):
        pin = want["creation"].get(tx["name"])
        data = bytes.fromhex(tx["data"][2:])
        if not pin or "0x" + keccak(data[:pin["bytes"]]).hex() != pin["keccak256"]:
            out.append(f"{tx['name']}: the planned creation code is not the committed code")
    return out


def main(argv):
    if "--write" in argv:
        with open(FILE, "w") as f:
            json.dump(build(), f, indent=1)
            f.write("\n")
        print(f"wrote {FILE}")
        return 0
    bad = differences()
    for line in bad:
        print(line, file=sys.stderr)
    print(f"hashes: {len(committed()["creation"])} creation codes, {len(bad)} differences")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
