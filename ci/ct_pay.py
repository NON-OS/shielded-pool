# SPDX-License-Identifier: AGPL-3.0-or-later
"""The pay side on secrets, run and compared: the example pay_paths makes a
payment to the address of a key seed under callgrind, collecting in the
payment alone with every instruction, call and conditional jump counted;
its value comes from the command line and its secrets (the note blinding,
the X25519 ephemeral scalar, the ML-KEM randomness) are drawn fresh.

- For each of three recipients, payments of different values, each with
  fresh secrets, run the same instructions, calls and jumps.
- Across the recipients the instruction counts differ only where ML-KEM
  samples its matrix from the bytes of the public key
  (ml_kem::algebra::sample_ntt), as ct_open.py places them.

    python3 ci/ct_pay.py BIN

BIN is the example built with symbols (CARGO_PROFILE_RELEASE_STRIP=none,
CARGO_PROFILE_RELEASE_DEBUG=1). Needs valgrind, addr2line and nm."""
import os
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ct_build import load  # noqa: E402
from ct_open import PUBLIC, diff, home, symbols, where  # noqa: E402

KEYS = (1, 2, 3)
UNITS = (1, 999_999, 123_456_789_012, (1 << 61) - 1)


def paid(binary, d, key, units):
    # Every value is written in 20 digits: the arguments shift the stack, and
    # glibc memset and memcpy branch on the alignment of their pointers.
    out = os.path.join(d, "cg")
    subprocess.run(["valgrind", "--tool=callgrind", f"--callgrind-out-file={out}",
                    "--collect-jumps=yes", "--dump-instr=yes",
                    "--toggle-collect=pay_paths::measure*", binary, str(key), f"{units:020d}"],
                   check=True, capture_output=True)
    return load(out)[0]


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    binary, bad, first = sys.argv[1], [], {}
    with tempfile.TemporaryDirectory() as d:
        for key in KEYS:
            runs = [paid(binary, d, key, u) for u in UNITS]
            first[key] = runs[0]
            bad += [f"key {key}: the payment of {u} differs at {diff(runs[0], r)[:3]}"
                    for u, r in zip(UNITS, runs) if diff(runs[0], r)]
    syms = symbols(binary)
    for key in KEYS[1:]:
        addrs = sorted({k[2] for k in diff(first[KEYS[0]], first[key]) if k[1] == "ir"})
        frames = where(binary, addrs) if addrs else {}
        homes = {home(syms, a) for a, f in frames.items() if any(PUBLIC in x for x in f)}
        outside = [hex(a) for a, f in frames.items()
                   if not any(PUBLIC in x for x in f) and home(syms, a) not in homes]
        if outside:
            bad.append(f"key {key}: {len(outside)} differing addresses outside {PUBLIC}: {outside[:5]}")
    for b in bad:
        print(b)
    if bad:
        return 1
    ir = sum(v for k, v in first[KEYS[0]].items() if k[1] == "ir")
    print(f"{len(KEYS)} recipients, {len(UNITS)} values each with fresh secrets: the same instructions "
          f"({ir:,} for the first), calls and jumps per recipient, and across recipients a "
          f"difference only in {PUBLIC} (public key bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
