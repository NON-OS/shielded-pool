# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""No privilege, at two levels, over every contract in contracts/src and
every verifier contract.

Source: check_no_privilege.py (no owner, guardian, pause, upgrade or setter
name, no tx.origin, no msg.sender compared with a contract-wide value, no
delegate call or code creation, every non-static raw_call a bounded payout)
and check_reentrancy.py (every entry that calls out holds the lock).

Bytecode: the pool's runtime code, walked opcode by opcode with PUSH data
skipped and without the data Vyper appends after the code, holds none of DELEGATECALL, CALLCODE, CREATE, CREATE2, SELFDESTRUCT
or ORIGIN, so no code path can run another contract's code as the pool,
deploy code or answer to the transaction's origin. The opcodes it does use
to change state (SSTORE, TSTORE for the lock, CALL for payouts, deposits
and the EntryPoint, STATICCALL for the verifier and Poseidon2) are
each accounted for, and the storage it can write is exactly the maps and
counters of the layout test of test_no_fee."""

import glob
import os
import subprocess
import sys

import kit as K
import verifiers

HERE = os.path.dirname(os.path.abspath(__file__))
FORBIDDEN = {0xF4: "DELEGATECALL", 0xF2: "CALLCODE", 0xF0: "CREATE", 0xF5: "CREATE2",
             0xFF: "SELFDESTRUCT", 0x32: "ORIGIN"}
NAMES = {0x55: "SSTORE", 0x5D: "TSTORE", 0xF1: "CALL", 0xFA: "STATICCALL", 0x33: "CALLER"}


def sources():
    return sorted(glob.glob(os.path.join(K.SRC, "*.vy")) + glob.glob(os.path.join(K.ROOT, "verifier", "vyper", "*.vy"))
                  + [verifiers.ENTRY])


def opcodes(code):
    i = 0
    while i < len(code):
        op = code[i]
        yield op
        i += 1 + (op - 0x5F if 0x60 <= op <= 0x7F else 0)


def runtime():
    out = subprocess.run([sys.executable, "-m", "vyper", "-p", K.SRC, "-f", "bytecode_runtime", os.path.join(K.SRC, "ShieldedPool.vy")],
                         capture_output=True, text=True, check=True).stdout.strip()
    return bytes.fromhex(out.removeprefix("0x"))


VERIFIER_FORBIDDEN = {0x55: "SSTORE", 0x5D: "TSTORE", 0x32: "ORIGIN", 0x33: "CALLER", 0xF0: "CREATE",
                      0xF1: "CALL", 0xF2: "CALLCODE", 0xF4: "DELEGATECALL", 0xF5: "CREATE2", 0xFF: "SELFDESTRUCT"}


def test_no_verifier_contract_can_write_state_or_answer_to_a_caller():
    """Each verifier contract, by its bytecode: the entry and the 18 of the
    Vyper reference (compiled, walked without the data Vyper appends), and
    the Yul verifier and its 14 distinct parts (deployed from t1_yul.json,
    walked up to the solc metadata). No
    storage write, no caller or origin read, no call but a static one, no
    code creation or destruction."""
    from test_erc7562 import compiled
    codes = {}
    for path in sorted(glob.glob(os.path.join(K.ROOT, "verifier", "vyper", "*.vy"))) + [verifiers.ENTRY]:
        if "@external" in open(path).read():
            codes[os.path.basename(path)] = {op for _, op, _ in compiled(path)}
    for name, code in verifiers.yul_runtimes().items():
        codes[name] = {op for _, op in verifiers.instructions(code)}
    for name, ops in codes.items():
        assert 0xF3 in ops, name
        bad = sorted({VERIFIER_FORBIDDEN[op] for op in ops if op in VERIFIER_FORBIDDEN})
        assert not bad, (name, bad)
    assert len(codes) == 19 + 15
    assert 0xFA in codes["entry.vy"] and 0xFA in codes["T1VerifierYul"]


def test_the_sources_hold_no_privilege():
    for tool in ("check_no_privilege.py", "check_reentrancy.py"):
        r = subprocess.run([sys.executable, os.path.join(HERE, tool), *sources()], capture_output=True, text=True)
        assert r.returncode == 0, r.stdout + r.stderr
        assert " 0 findings" in r.stdout


def test_the_pool_bytecode_holds_no_forbidden_opcode():
    from test_erc7562 import compiled
    ops = [op for _, op, _ in compiled(os.path.join(K.SRC, "ShieldedPool.vy"))]
    assert len(ops) < len(list(opcodes(runtime())))
    assert 0xF3 in ops, "the walk found no RETURN"
    bad = sorted({FORBIDDEN[op] for op in ops if op in FORBIDDEN})
    assert not bad, bad
    used = {NAMES[op] for op in ops if op in NAMES}
    assert used == {"SSTORE", "TSTORE", "CALL", "STATICCALL", "CALLER"}, used
