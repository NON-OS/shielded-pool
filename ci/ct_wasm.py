# SPDX-License-Identifier: AGPL-3.0-or-later
"""The wallet paths in the wasm build, run and compared: ct_probe built for
wasm32 runs under wasmtime with fuel metering, a fresh instance for every
input, with the entropy the wallet draws written by the host. For each
path, ct_prepare does the public setup and ct_run is measured:

    0 a phrase to its seed       1 a seed to its keys and address
    2 a payment of a value       3 an open of a payment to the key
    4, 5 an open refused: a flipped tag, a payment to another wallet
    6, 7 a build of an insert and of a send, key and value from the input

Before the measure the module is rewritten (from `wasm-tools print` or
`wasm2wat`) so every br_if keeps two 64-bit counters past the heap, how
often it ran and how often it was taken, and every br_table one per
target. A path passes when the fuel and every counter are the same for
every seed (4 and 5 together: one path to refusal). Before that, a module
with a branch between two arms of equal fuel is run both ways: it must
burn the same fuel and leave different counters, or the check refuses
to run.

    python3 ci/ct_wasm.py WASM [--seeds N]

WASM is ct_probe/target/wasm32-unknown-unknown/release/ct_probe.wasm.
Needs the wasmtime package (pip install wasmtime==51.0.0)."""
import argparse
import random
import re
import shutil
import subprocess
import sys

import wasmtime

TANK = 10**13
PAGES = 4096
GROUPS = {"0 phrase to seed": [0], "1 seed to keys": [1], "2 pay": [2], "3 open": [3],
          "4, 5 open refused": [4, 5], "6 build insert": [6], "7 build send": [7]}


def instrument(wat):
    """The module with a 64-bit counter of calls at the entry of every
    function (so of every target of call_indirect), a pair (executed,
    taken) at every br_if and one per target at every br_table, kept in
    memory at the exported global ct_base, with loads, adds and stores
    only. Each site is listed with the function it lies in."""
    out, sites, size, locals_at, func = [], [], 0, None, "?"
    for line in wat.split("\n"):
        stripped = line.strip()
        ind = line[: len(line) - len(line.lstrip())]
        if stripped.startswith("(func "):
            func = stripped.split(" ")[1]
            out.append(line)
            locals_at = len(out)
            continue
        if locals_at is not None and stripped.startswith("(local "):
            out.append(line)
            locals_at = len(out)
            continue
        if locals_at is not None:
            entry = [ind + x for x in (
                "global.get $ct_base", "global.get $ct_base", f"i64.load offset={size}",
                "i64.const 1", "i64.add", f"i64.store offset={size}")]
            out[locals_at:locals_at] = [ind + "(local $ct_s i32) (local $ct_a i32)"] + entry
            sites.append((size, "call", func))
            size += 8
            locals_at = None
        op = stripped.split(" ")[0]
        if op == "br_if":
            k = size
            size += 16
            sites.append((k, "br_if", func))
            out += [ind + x for x in (
                "local.set $ct_s", "global.get $ct_base", "global.get $ct_base",
                f"i64.load offset={k}", "i64.const 1", "i64.add", f"i64.store offset={k}",
                "global.get $ct_base", "global.get $ct_base", f"i64.load offset={k + 8}",
                "local.get $ct_s", "i32.const 0", "i32.ne", "i64.extend_i32_u", "i64.add",
                f"i64.store offset={k + 8}", "local.get $ct_s")]
        elif op == "br_table":
            n = len(re.findall(r"(?<![;@])\b\d+\b(?![;])", re.sub(r"\(;.*?;\)", "", stripped))) - 1
            k = size
            size += 8 * (n + 1)
            sites.append((k, "br_table", func))
            out += [ind + x for x in (
                "local.set $ct_s", "global.get $ct_base", "local.get $ct_s", f"i32.const {n}",
                "local.get $ct_s", f"i32.const {n}", "i32.lt_u", "select", "i32.const 3", "i32.shl",
                "i32.add", "local.tee $ct_a", "local.get $ct_a", f"i64.load offset={k}", "i64.const 1",
                "i64.add", f"i64.store offset={k}", "local.get $ct_s")]
        elif stripped.startswith("(memory ") and "ct_base" not in wat:
            out.append(line)
            out.append(ind + "(global $ct_base (mut i32) i32.const 0)")
            out.append(ind + '(export "ct_base" (global $ct_base))')
            continue
        out.append(line)
    return "\n".join(out), sites, size


def wat_of(path):
    tool = ["wasm-tools", "print"] if shutil.which("wasm-tools") else ["wasm2wat"]
    return subprocess.run(tool + [path], capture_output=True, text=True, check=True).stdout


EQUAL_ARMS = """(module
  (func (export "f") (param i32)
    (local i32)
    block
      local.get 0
      br_if 0
      i32.const 7
      local.set 1
      return
    end
    i32.const 9
    local.set 1)
  (memory (;0;) 1)
  (export "memory" (memory 0)))"""


def self_test(engine):
    """True when the equal-arm module burns the same fuel both ways and
    the counters tell the two ways apart."""
    text, _, size = instrument(EQUAL_ARMS)
    seen = []
    for wat, inst in ((EQUAL_ARMS, False), (text, True)):
        for x in (0, 1):
            store = wasmtime.Store(engine)
            store.set_fuel(TANK)
            ex = wasmtime.Instance(store, wasmtime.Module(engine, wasmtime.wat2wasm(wat)),
                                   []).exports(store)
            if inst:
                ex["ct_base"].set_value(store, wasmtime.Val.i32(1024))
            before = store.get_fuel()
            ex["f"](store, x)
            mem = bytes(ex["memory"].read(store, 1024, 1024 + size)) if inst else b""
            seen.append((before - store.get_fuel(), mem))
    plain, counted = seen[:2], seen[2:]
    return (plain[0][0] == plain[1][0] and counted[0][0] == counted[1][0]
            and counted[0][1] != counted[1][1])


def counts(module, engine, size, kind, seed):
    """The fuel path `kind` burns on the input of `seed`, and its counters."""
    rng = random.Random(seed * 8 + kind)
    store = wasmtime.Store(engine)
    store.set_fuel(TANK)
    ex = wasmtime.Instance(store, module, []).exports(store)
    mem = ex["memory"]
    base = mem.size(store) * 65536
    mem.grow(store, size // 65536 + 1)
    ex["ct_base"].set_value(store, wasmtime.Val.i32(base))
    ex["ct_reserve"](store, PAGES)
    mem.write(store, rng.randbytes(8), ex["ct_input"](store, 8))
    mem.write(store, rng.randbytes(1 << 16), ex["ct_entropy"](store, 1 << 16))
    length = ex["ct_prepare"](store, kind)
    out = []
    for run in ("ct_run", "ct_public")[: 2 if kind == 1 else 1]:
        mem.write(store, bytes(size), base)
        before = store.get_fuel()
        ex[run](store)
        out.append((before - store.get_fuel(), bytes(mem.read(store, base, base + size))))
    if kind == 1:
        (f, c), (g, d) = out
        less = b"".join(((int.from_bytes(c[i:i + 8], "little") - int.from_bytes(d[i:i + 8], "little"))
                         % (1 << 64)).to_bytes(8, "little") for i in range(0, size, 8))
        return f - g, less, length
    return out[0][0], out[0][1], length


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("wasm")
    ap.add_argument("--seeds", type=int, default=4)
    a = ap.parse_args()
    config = wasmtime.Config()
    config.consume_fuel = True
    engine = wasmtime.Engine(config)
    if not self_test(engine):
        print("the branch counters do not tell two arms of equal fuel apart")
        return 2
    text, sites, size = instrument(wat_of(a.wasm))
    module = wasmtime.Module(engine, wasmtime.wat2wasm(text))
    bad = 0
    for name, kinds in GROUPS.items():
        runs = [counts(module, engine, size, k, s) for k in kinds for s in range(1, a.seeds + 1)]
        fuel = [f for f, _, _ in runs]
        seen = {c for _, c, _ in runs}
        lengths = {n for _, _, n in runs}
        # Path 0: the fuel of the PBKDF2 rounds follows the length of the
        # phrase text (memory.copy is charged by the byte), so the fuel is
        # compared among phrases of one length, the counters across all.
        by_len = {n: {f for f, _, m in runs if m == n} for n in lengths}
        fuel_same = all(len(v) == 1 for v in by_len.values())
        c = runs[0][1]
        note = f"{sum(1 for i in range(0, len(c), 8) if c[i:i + 8] != bytes(8))} counters set"
        if len(seen) != 1:
            at = [i for i in range(0, len(c), 8) if len({r[1][i:i + 8] for r in runs}) > 1]
            names = sorted({f for k, _, f in sites for o in at if k <= o < k + 16})
            note = f"COUNTERS DIFFER at {len(at)} offsets, in {names[:6]}"
        same = fuel_same and len(seen) == 1
        bad += not same
        if kinds == [0]:
            shown = ", ".join(f"{n} bytes: {sorted(v)}" for n, v in sorted(by_len.items()))
            fuel_note = f"fuel by phrase length {shown}"
        else:
            fuel_note = f"{fuel[0]:,} fuel" + (" (less the payment to it)" if kinds == [1] else "") + ("" if len(set(fuel)) == 1 else f" DIFFERS: {fuel}")
        print(f"{name}: {fuel_note}, {note}, {len(runs)} runs")
    print(f"{len(sites)} branch sites")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
