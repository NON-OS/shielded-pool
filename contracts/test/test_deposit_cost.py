# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""What a deposit without a proof would cost (docs/v3/gas.md, "Deposits").

A v3 deposit is a settle with two dummy inputs and a proof, because every
insert into the note tree is proved, not hashed by the pool. The
alternative is for the pool to hash a deposit's commitment into the tree
itself. That costs Poseidon2 permutations in the EVM: this test measures one,
generated as straight-line Vyper with mulmod and addmod
(gen_poseidon2_vyper.py) and checked against NON-OS/STARKs' vectors, and
prints the counts an on-chain insert needs. Its runtime exceeds the 24,576-
byte limit, so it is placed at an address directly for the measurement."""

import json
import os
import subprocess
import sys
import tempfile

import boa

HERE = os.path.dirname(os.path.abspath(__file__))


def test_one_poseidon2_permutation_in_the_evm():
    gen = subprocess.run([sys.executable, os.path.join(HERE, "gen_poseidon2_vyper.py")], cwd=HERE,
                         capture_output=True, text=True, check=True).stdout
    path = os.path.join(tempfile.mkdtemp(), "poseidon2_perm.vy")
    with open(path, "w") as f:
        f.write(gen)
    out = subprocess.run([sys.executable, "-m", "vyper", "-f", "bytecode_runtime", path],
                         capture_output=True, text=True, check=True).stdout.strip()
    addr = boa.env.generate_address("poseidon2")
    boa.env.set_code(addr, bytes.fromhex(out.removeprefix("0x")))
    perm = boa.load_partial(path).at(addr)
    with open(os.path.join(HERE, "vectors", "poseidon2", "vectors.json")) as f:
        for t in json.load(f)["permute"]:
            assert list(perm.permute(t["in"])) == t["out"]
    perm.permute(list(range(1, 9)))
    gas = perm._computation.get_gas_used()
    # A deposit's commitment (3 permutations), its subtree (3) and the 30 levels above it.
    with_frontier = 36
    # Without a stored frontier the pool must also walk the old root up the same siblings.
    without = 3 + 3 + 30 + 30
    print(f"\nPoseidon2 in the EVM: {gas:,} gas a permutation; an insert with a frontier "
          f"{with_frontier * gas:,}, without {without * gas:,}")
    assert 40_000 < gas < 120_000
