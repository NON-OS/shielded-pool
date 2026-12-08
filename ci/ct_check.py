# SPDX-License-Identifier: AGPL-3.0-or-later
"""The secret paths of the key derivation in the compiled code: ct_probe
built for x86-64 and wasm32, each function of it read for a conditional
branch.

- The scalar check and the sum mod n of a hardened BIP-32 step have none:
  no `jcc` on x86-64; no `if`, `br_if` or `br_table` in wasm.
- The BIP-39 word lookup has loop control and length only: on x86-64 each
  `jcc` follows a `cmp` of a register with a constant (a counter or the
  length against 8); in wasm there is no `if` or `br_table`, and each
  `br_if` closes a loop or comes before the first load from memory, so
  it tests the length and not a byte of the word.
- The AEAD open of a payment (`nonos_seal::open` at the payment size)
  branches on lengths and once on the result of the tag compare, a
  reviewed number of times (BUDGET): on x86-64 no `jcc` follows a compare
  with a memory operand (a byte of the tag), and neither target has more
  branches outside loop control than the budget.

    python3 ci/ct_check.py SO WASM

SO is ct_probe/target/release/libct_probe.so, WASM
ct_probe/target/wasm32-unknown-unknown/release/ct_probe.wasm. Reads them
with objdump and with wasm-tools print (or wasm2wat). Exit 0 when all hold."""
import re
import shutil
import subprocess
import sys

NONE = ["ct_is_valid_scalar", "ct_add_mod_n"]
LOOPS = ["ct_word_index"]
# name: (x86-64 jcc not after a compare with a constant, wasm branches
# outside loop control after the first load), each reviewed.
BUDGET = {"ct_open": (5, 13)}


def bodies(lines, start):
    """name -> lines of each function, by the header pattern `start`."""
    out, cur = {}, None
    for line in lines:
        m = re.match(start, line)
        if m:
            cur = m.group(1)
            out[cur] = []
        elif cur is not None:
            out[cur].append(line.strip())
    return out


def find(funcs, key):
    hits = [n for n in funcs if n == key or (key.startswith("4") and key in n)]
    if len(hits) != 1:
        sys.exit(f"{key}: {len(hits)} functions match")
    return funcs[hits[0]]


def x86(path):
    text = subprocess.run(["objdump", "-d", "--no-show-raw-insn", "-M", "intel", path],
                          check=True, capture_output=True, text=True).stdout.splitlines()
    funcs = bodies(text, r"[0-9a-f]+ <(.+)>:")
    ops = {n: [l.split("\t", 1)[1].strip() for l in b if "\t" in l] for n, b in funcs.items()}
    bad = []
    for key, (most, _) in BUDGET.items():
        code = find(ops, key)
        jumps = [(code[i - 1], c) for i, c in enumerate(code) if re.match(r"j(?!mp)[a-z]+\s", c)]
        other = [(p, c) for p, c in jumps if not re.match(r"cmp\s+[a-z0-9]+,0x[0-9a-f]+$", p)]
        bad += [f"x86-64 {key}: {p} / {c}" for p, c in other if "PTR" in p and re.match(r"(cmp|test)\s", p)]
        if len(other) > most:
            bad.append(f"x86-64 {key}: {len(other)} branches past loop control, budget {most}")
    for key in NONE + LOOPS:
        code = find(ops, key)
        for i, ins in enumerate(code):
            if not re.match(r"j(?!mp)[a-z]+\s", ins):
                continue
            prev = code[i - 1] if i else ""
            if key in NONE or not re.match(r"cmp\s+[a-z0-9]+,0x[0-9a-f]+$", prev):
                bad.append(f"x86-64 {key}: {prev} / {ins}")
    return bad


def wasm(path):
    tool = ["wasm-tools", "print"] if shutil.which("wasm-tools") else ["wasm2wat"]
    text = subprocess.run(tool + [path], check=True, capture_output=True, text=True).stdout.splitlines()
    funcs = bodies(text, r"\s*\(func \$(\S+)")
    bad = []
    for key, (_, most) in BUDGET.items():
        loops, loaded, n = set(), False, 0
        for ins in find(funcs, key):
            op = ins.split()[0] if ins else ""
            loaded = loaded or ".load" in op
            m = re.match(r"loop\b.*label = @(\d+)", ins)
            if m:
                loops.add(m.group(1))
            target = re.search(r"@(\d+)", ins)
            n += op in ("if", "br_table") or (op == "br_if" and loaded and not (target and target.group(1) in loops))
        if n > most:
            bad.append(f"wasm {key}: {n} branches past loop control, budget {most}")
    for key in NONE + LOOPS:
        loops, loaded = set(), False
        for ins in find(funcs, key):
            op = ins.split()[0] if ins else ""
            loaded = loaded or ".load" in op
            m = re.match(r"loop\b.*label = @(\d+)", ins)
            if m:
                loops.add(m.group(1))
            if op in ("if", "br_table") or (op == "br_if" and key in NONE):
                bad.append(f"wasm {key}: {ins}")
            elif op == "br_if":
                target = re.search(r"@(\d+)", ins)
                if (not target or target.group(1) not in loops) and loaded:
                    bad.append(f"wasm {key}: {ins} leaves no loop")
    return bad


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    bad = x86(sys.argv[1]) + wasm(sys.argv[2])
    for b in bad:
        print("BRANCH", b)
    names = ", ".join(NONE + LOOPS + list(BUDGET))
    print(f"{names}: " + ("no branch on a key or a word, x86-64 and wasm32" if not bad else f"{len(bad)} branches"))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
