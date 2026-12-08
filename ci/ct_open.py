# SPDX-License-Identifier: AGPL-3.0-or-later
"""The receive path on secrets, run and compared: the example open_paths
writes payments with one process and opens each in another (so the heap is
laid out alike), under callgrind, collecting in the open alone with every
instruction, call and conditional jump counted.

- For each of three receive keys, every payment sealed to it (random
  values, fresh blindings and encapsulations) runs the same instructions,
  calls and jumps.
- For each key, a payment whose Poly1305 tag is flipped and a payment
  sealed to another wallet run the same instructions to their refusal:
  the seal is opened whatever the view tag, and one branch on the result
  picks the refusal. Their jump records must match too, but inside glibc
  memcpy, memmove and memset, whose branches follow sizes and addresses.
- Across the keys the instruction counts differ only where ML-KEM samples
  its matrix from the public key bytes (ml_kem::algebra::sample_ntt, a
  rejection sampler on public data), as addr2line places each differing
  address (one that addr2line gives no inline frames, by the function it
  lies in, when other differing addresses there resolve to the sampler).

    python3 ci/ct_open.py BIN

BIN is the example built with symbols (CARGO_PROFILE_RELEASE_STRIP=none,
CARGO_PROFILE_RELEASE_DEBUG=1). Needs valgrind and addr2line."""
import os
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ct_build import load  # noqa: E402

KEYS = (1, 2, 3)
PUBLIC = "ml_kem::algebra::sample_ntt"


def opened(binary, d, key, kind, seed):
    # One path for every input: the arguments shift the stack, and glibc
    # memset and memcpy branch on the alignment of their pointers.
    path = os.path.join(d, "input")
    subprocess.run([binary, "gen", str(key), kind, str(seed), path], check=True, capture_output=True)
    out = os.path.join(d, f"cg.{key}.{kind}.{seed}")
    subprocess.run(["valgrind", "--tool=callgrind", f"--callgrind-out-file={out}",
                    "--collect-jumps=yes", "--dump-instr=yes",
                    "--toggle-collect=open_paths::measure*", binary, path],
                   check=True, capture_output=True)
    return load(out)[0]


def where(binary, addrs):
    """address -> the names of its frames, innermost first (addr2line -a)."""
    out = subprocess.run(["addr2line", "-a", "-f", "-i", "-C", "-e", binary] + [hex(a) for a in addrs],
                         capture_output=True, text=True, check=True).stdout.split("\n")
    frames, cur = {}, None
    for line in out:
        if line.startswith("0x"):
            cur = int(line, 16)
            frames[cur] = []
        elif cur is not None and line and not line.startswith(("/", "?")) and ":" not in line.split("::")[-1]:
            frames[cur].append(line)
    return frames


def symbols(binary):
    """Sorted (start, name) of the functions of the binary (nm -n)."""
    out = subprocess.run(["nm", "-n", binary], capture_output=True, text=True, check=True).stdout
    return [(int(p[0], 16), p[2]) for p in (l.split() for l in out.splitlines())
            if len(p) == 3 and p[1] in "tT"]


def home(syms, addr):
    """The function an address is in."""
    found = None
    for start, name in syms:
        if start > addr:
            break
        found = name
    return found


def diff(a, b, skip=lambda key: False):
    return [k for k in set(a) | set(b) if a.get(k) != b.get(k) and not skip(k)]


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    binary, bad = sys.argv[1], []
    with tempfile.TemporaryDirectory() as d:
        first = {}
        for key in KEYS:
            ok = [opened(binary, d, key, "ok", s) for s in (1, 2, 3)]
            refused = [opened(binary, d, key, k, s) for k in ("seal", "other") for s in (1, 2)]
            first[key] = ok[0]
            bad += [f"key {key}: payment {i + 1} differs" for i, p in enumerate(ok) if diff(ok[0], p)]
            mem = lambda k: k[1] == "jcnd" and k[0].startswith(("__memcpy", "__memmove", "__memset"))
            bad += [f"key {key}: refusal {i + 1} differs at {diff(refused[0], p, mem)[:3]}"
                    for i, p in enumerate(refused) if diff(refused[0], p, mem)]
        for key in KEYS[1:]:
            # Instruction counts only: a call site carries the inclusive cost of
            # its callee, so the sampler shows at every caller up the chain.
            addrs = sorted({k[2] for k in diff(first[KEYS[0]], first[key]) if k[1] == "ir"})
            frames = where(binary, addrs)
            # An address with no inline frames names only the function it is
            # in; it counts when that is the function the sampler is inlined in.
            syms = symbols(binary)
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
    print(f"{len(KEYS)} receive keys: each key opens its payments with the same instructions ({ir:,} "
          f"for the first), "
          f"calls and jumps, refuses a flipped seal tag and a payment to another wallet on one path, "
          f"and differs from another key only in {PUBLIC} (public key bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
