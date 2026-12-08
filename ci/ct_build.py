# SPDX-License-Identifier: AGPL-3.0-or-later
"""The wallet core building transfers on secrets, run and compared: the
example build_paths makes two builds of one public shape (an insert, then a
send) with secrets drawn from different seeds, each under callgrind,
collecting in the builds alone with every instruction, call and conditional
jump counted (executed and taken). The builds take no branch, and no
different number of steps, on a secret when the counts are the same for
every seed.

One difference is public by design and allowed: x_wing parses the
recipient key and compares its re-encoding with a slice compare, and glibc
memcmp branches on the alignment of its pointers, which moves with the heap
from run to run; the key is public. Differences inside memcmp are allowed
only while every memcmp called in the builds is that one.

    python3 ci/ct_build.py BIN [--seeds N]

BIN is the example built with symbols (CARGO_PROFILE_RELEASE_STRIP=none,
CARGO_PROFILE_RELEASE_DEBUG=1). Needs valgrind. Exit 0 when every run
equals the first."""
import argparse
import collections
import os
import re
import subprocess
import sys
import tempfile

ALLOWED_MEMCMP_CALLERS = ("x_wing::EncapsulationKey as core::convert::TryFrom",)
POS = re.compile(r"^(0x[0-9a-f]+|[+-]\d+|\*)$")


def load(path):
    """Per instruction: Ir, calls and conditional jumps; and memcmp call sites."""
    names, cur, last, call, memcmp = {}, None, 0, None, set()
    counts = collections.Counter()
    for line in open(path):
        line = line.rstrip("\n")
        m = re.match(r"(c?fn)=\((\d+)\)(?: (.*))?", line)
        if m:
            if m.group(3):
                names[m.group(2)] = m.group(3)
            name = names.get(m.group(2), m.group(2))
            if m.group(1) == "fn":
                cur = name
            else:
                call = name
            continue
        if line.startswith("calls="):
            continue
        m = re.match(r"^jcnd=(\d+)/(\d+) (\S+) (\S+)", line)
        if m:
            counts[(cur, "jcnd", last, m.group(3), m.group(1), m.group(2))] += 1
            continue
        t = line.split()
        if len(t) >= 3 and POS.match(t[0]):
            tok = t[0]
            last = last if tok == "*" else last + int(tok) if tok[0] in "+-" else int(tok, 16)
            if call is not None:
                counts[(cur, "call", last, call)] += int(t[2])
                if "memcmp" in call or "bcmp" in call:
                    memcmp.add(cur)
                call = None
            else:
                counts[(cur, "ir", last)] += int(t[2])
    return counts, memcmp


def run(binary, seed, d):
    out = os.path.join(d, f"cg.{seed}")
    subprocess.run(["valgrind", "--tool=callgrind", f"--callgrind-out-file={out}",
                    "--collect-jumps=yes", "--dump-instr=yes",
                    "--toggle-collect=build_paths::measure*", binary, str(seed)],
                   capture_output=True, check=True)
    return load(out)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("binary")
    ap.add_argument("--seeds", type=int, default=6)
    a = ap.parse_args()
    with tempfile.TemporaryDirectory() as d:
        runs = [run(a.binary, s, d) for s in range(1, a.seeds + 1)]
    first, callers = runs[0]
    if not first:
        print("nothing collected: the builds were not found")
        return 1
    allowed = all(any(c in k for c in ALLOWED_MEMCMP_CALLERS) for k in callers)
    bad = 0
    for seed, (counts, _) in enumerate(runs[1:], 2):
        for key in set(first) | set(counts):
            if first.get(key) == counts.get(key):
                continue
            if allowed and "memcmp" in key[0] and key[1] == "jcnd":
                continue
            bad += 1
            print(f"seed {seed}: {key[1]} in {key[0][:80]} at {key[2]:#x}: {first.get(key)} != {counts.get(key)}")
    ir = sum(v for k, v in first.items() if k[1] == "ir")
    jumps = sum(1 for k in first if k[1] == "jcnd")
    if bad:
        print(f"{bad} differences")
        return 1
    print(f"{a.seeds} seeds, one public shape: the same {ir:,} instructions, calls and counts in all "
          f"{jumps} conditional jump records of the builds (memcmp in the public key parse allowed)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
