# SPDX-License-Identifier: AGPL-3.0-or-later
"""The scan on secrets, run and compared: the example scan_paths reads, as one
wallet from one state, a settled transfer that is its own or one that is not,
under callgrind, collecting in the read alone (`View::read`).

- Each side, three runs with fresh payments, blindings and encapsulations,
  runs the same number of instructions within SPREAD (the layout of the heap
  moves glibc memcpy and memset by a few instructions from run to run).
- The own and the foreign read differ by at most BOUND instructions. Every
  open, commitment, nullifier and tree write runs for both
  (core/src/scan/slots.rs). What differs, 2,976 on this container: the
  outgoing seal of an own transfer is decrypted after its tag verifies
  (nonos_seal::open, one ChaCha20 block and the copy, 2,517), and the keeping
  of what is found (the push of a note, a kept subtree slot, the move of an
  Option, the pending entry it removes, about 460). Before, the own read ran
  205,743 more.

    python3 ci/ct_scan.py BIN

BIN is the example built with symbols (CARGO_PROFILE_RELEASE_STRIP=none,
CARGO_PROFILE_RELEASE_DEBUG=1). Needs valgrind."""
import os
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ct_build import load  # noqa: E402

BOUND = 3_500
SPREAD = 256


def read(binary, d, side, run):
    out = os.path.join(d, f"cg.{side}.{run}")
    subprocess.run(["valgrind", "--tool=callgrind", f"--callgrind-out-file={out}",
                    "--collect-jumps=yes", "--dump-instr=yes",
                    "--toggle-collect=scan_paths::measure*", binary, side],
                   check=True, capture_output=True)
    return sum(v for k, v in load(out)[0].items() if k[1] == "ir")


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    binary, bad = sys.argv[1], []
    with tempfile.TemporaryDirectory() as d:
        runs = {side: [read(binary, d, side, r) for r in range(3)] for side in ("own", "other")}
    for side, irs in runs.items():
        if max(irs) - min(irs) > SPREAD:
            bad.append(f"{side}: the runs differ: {irs}")
    own, other = runs["own"][0], runs["other"][0]
    if abs(own - other) > BOUND:
        bad.append(f"own {own:,} and other {other:,} differ by {abs(own - other):,}, above {BOUND:,}")
    for b in bad:
        print(b)
    if bad:
        return 1
    print(f"one wallet reads its own settled transfer and a foreign one: {own:,} and {other:,} instructions "
          f"in three runs each (spread at most {SPREAD}), {abs(own - other):,} apart (bound {BOUND:,})")
    return 0


sys.exit(main())
