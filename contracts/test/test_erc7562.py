# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""ERC-7562 opcode rules over every contract a validateUserOp of the pool
would run: the pool and each verifier part.

The public bundler mempool drops a UserOperation whose validation uses an
environment opcode (ORIGIN, GASPRICE, BLOCKHASH, COINBASE, TIMESTAMP, NUMBER,
PREVRANDAO, GASLIMIT, BASEFEE, BLOBHASH, BLOBBASEFEE, BALANCE, SELFBALANCE),
creates or destroys code, or reads GAS other than immediately before a call.
The verifier parts must also hold no storage: the pool's own storage is the
only storage its validation may touch. The scan is over the whole runtime,
so it is stricter than the rule, which applies to the validation path
only. Each opcode is traced to its source file, so a finding names it."""

import glob
import json
import os
import re
import subprocess
import sys

import pytest

import kit as K
from test_privilege import opcodes

BANNED = {0x32: "ORIGIN", 0x3A: "GASPRICE", 0x40: "BLOCKHASH", 0x41: "COINBASE", 0x42: "TIMESTAMP",
          0x43: "NUMBER", 0x44: "PREVRANDAO", 0x45: "GASLIMIT", 0x48: "BASEFEE", 0x49: "BLOBHASH",
          0x4A: "BLOBBASEFEE", 0x31: "BALANCE", 0x47: "SELFBALANCE", 0xF0: "CREATE", 0xF5: "CREATE2",
          0xFF: "SELFDESTRUCT"}
CALLS = {0xF1, 0xF2, 0xF4, 0xFA}
STORAGE = {0x54: "SLOAD", 0x55: "SSTORE", 0x5C: "TLOAD", 0x5D: "TSTORE"}


def contracts():
    parts = [p for p in sorted(glob.glob(os.path.join(K.SRC, "verifier", "*.vy"))) if "@external" in open(p).read()]
    return [os.path.join(K.SRC, "ShieldedPool.vy")] + parts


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


def test_every_part_is_scanned():
    assert len(contracts()) == 19
