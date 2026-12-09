# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""ERC-7562 opcode rules over every contract a validateUserOp of the pool
would run: the pool, the entry, the Yul verifier and its 14 parts (solc
0.8.28 runtime code, deployed from t1_yul.json), and the Vyper reference
verifier and its parts.

The public bundler mempool drops a UserOperation whose validation uses an
environment opcode (ORIGIN, GASPRICE, BLOCKHASH, COINBASE, TIMESTAMP, NUMBER,
PREVRANDAO, GASLIMIT, BASEFEE, BLOBHASH, BLOBBASEFEE, BALANCE, SELFBALANCE),
creates or destroys code, or reads GAS other than immediately before a call.
The verifier parts must also hold no storage: the storage of the pool itself
is the only storage its validation may touch. The scan is over the whole runtime,
so it is stricter than the rule, which applies to the validation path
only. Each Vyper opcode is traced to its source file, so a finding names
it; a Yul finding names its contract and pc. A Yul runtime is walked up to
the solc metadata, whose length is its last 2 bytes; the walk must end exactly
there, and every instruction the verification of the pinned proof executes in
each Yul contract must be one the walk saw, so no executable byte is
skipped or misaligned."""

import glob
import json
import os
import re
import subprocess
import sys

import boa
import pytest

import kit as K
import verifiers
from test_privilege import opcodes
from conftest import load_path

BANNED = {0x32: "ORIGIN", 0x3A: "GASPRICE", 0x40: "BLOCKHASH", 0x41: "COINBASE", 0x42: "TIMESTAMP",
          0x43: "NUMBER", 0x44: "PREVRANDAO", 0x45: "GASLIMIT", 0x48: "BASEFEE", 0x49: "BLOBHASH",
          0x4A: "BLOBBASEFEE", 0x31: "BALANCE", 0x47: "SELFBALANCE", 0xF0: "CREATE", 0xF5: "CREATE2",
          0xFF: "SELFDESTRUCT"}
CALLS = {0xF1, 0xF2, 0xF4, 0xFA}
STORAGE = {0x54: "SLOAD", 0x55: "SSTORE", 0x5C: "TLOAD", 0x5D: "TSTORE"}


def contracts():
    parts = [p for p in sorted(glob.glob(os.path.join(K.ROOT, "verifier", "vyper", "*.vy"))) if "@external" in open(p).read()]
    return [os.path.join(K.SRC, "ShieldedPool.vy"), verifiers.ENTRY] + parts


YUL = sorted(set(verifiers.yul_build()["order"])) + ["T1VerifierYul"]


HALT = {0x00, 0xF3, 0xFD, 0xFE}


def compiled(path):
    """The runtime's (pc, opcode, source file) triples, without the selector
    table Vyper appends after the code: code ends at the first halting
    opcode past the last mapped pc."""
    out = subprocess.run([sys.executable, "-m", "vyper", "-p", os.path.dirname(path), "-f",
                          "bytecode_runtime,source_map_runtime,annotated_ast", path], capture_output=True, text=True,
                         check=True).stdout.strip().split("\n")
    code, smap = bytes.fromhex(out[0].removeprefix("0x")), json.loads(out[1])
    files = {0: os.path.basename(path)}
    files.update({int(i): os.path.basename(f) for i, f in re.findall(r'"source_id": (\d+), "path": "([^"]+)"', out[2])})
    where = {int(pc): files.get(v[0]) for pc, v in smap["pc_ast_map"].items()}
    last = max(int(pc) for key in ("pc_pos_map", "pc_jump_map", "error_map") for pc in smap[key])
    found, pc = [], 0
    for op in opcodes(code):
        found.append((pc, op, where.get(pc)))
        if pc >= last and op in HALT:
            break
        pc += 1 + (op - 0x5F if 0x60 <= op <= 0x7F else 0)
    return found


def ops(path):
    return [op for _, op, _ in compiled(path)]


@pytest.mark.parametrize("path", contracts(), ids=os.path.basename)
def test_no_banned_opcode_and_gas_only_before_a_call(path):
    code = compiled(path)
    flagged = [(pc, BANNED.get(op, "GAS"), f) for i, (pc, op, f) in enumerate(code)
               if op in BANNED or (op == 0x5A and (i + 1 == len(code) or code[i + 1][1] not in CALLS))]
    assert not flagged


@pytest.mark.parametrize("path", contracts()[1:], ids=os.path.basename)
def test_no_verifier_part_touches_storage(path):
    assert not sorted({STORAGE[o] for o in ops(path) if o in STORAGE})


@pytest.fixture(scope="module")
def yul():
    return {n: verifiers.instructions(c) for n, c in verifiers.yul_runtimes().items()}


@pytest.mark.parametrize("name", YUL)
def test_no_yul_contract_breaks_a_rule(yul, name):
    code = yul[name]
    flagged = [(pc, BANNED.get(op, STORAGE.get(op, "GAS"))) for i, (pc, op) in enumerate(code)
               if op in BANNED or op in STORAGE or (op == 0x5A and code[i + 1][1] not in CALLS)]
    assert not flagged, (name, flagged[:10])


def test_the_yul_scan_sees_every_executed_instruction(yul):
    """The pinned proof verified through the entry: each Yul contract runs,
    and every pc it executes starts an instruction of the walk."""
    from test_verifier import pinned
    words, proof = pinned()
    parts, v = verifiers.yul_parts()
    entry = load_path(verifiers.ENTRY, v, parts)
    names = {a.lower(): n for n, a in zip(verifiers.yul_build()["order"], parts)}
    names[v.lower()] = "T1VerifierYul"
    ran = {n: set() for n in YUL}
    cls = boa.env.evm.vm.state.computation_class
    original = cls.opcodes

    def wrap(fn):
        def g(computation):
            n = names.get("0x" + computation.msg.code_address.hex())
            if n:
                ran[n].add(computation.code.program_counter - 1)
            return fn(computation=computation)
        g.mnemonic = getattr(fn, "mnemonic", "")
        return g

    cls.opcodes = {code: wrap(fn) for code, fn in original.items()}
    try:
        assert entry.verify(proof, words)
    finally:
        cls.opcodes = original
    for n in YUL:
        starts = {pc for pc, _ in yul[n]}
        assert ran[n] and ran[n] <= starts, (n, sorted(ran[n] - starts)[:10])
    print("\nYul instructions executed by the pinned proof: "
          + ", ".join(f"{n} {len(ran[n]):,}/{len(yul[n]):,}" for n in YUL))


def test_every_part_is_scanned():
    assert len(contracts()) == 20 and len(YUL) == 15
