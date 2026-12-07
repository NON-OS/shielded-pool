# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""An ERC-7562 tracer for the local EVM: every opcode an ERC-4337 account's
validation runs, checked against the rules the public bundler mempool
applies to an unstaked account with no paymaster.

The validation is the call from the EntryPoint into the account with the
validateUserOp selector, and every call it makes, until the EntryPoint
runs again. Within it: no environment opcode, no code creation or
destruction, GAS only directly before a call, storage (persistent or
transient) only the account's own, and value sent only to the EntryPoint.
The EntryPoint's own storage, written when it credits the value the account
sends it, is the one exception, as ERC-7562 allows (OP-053: the account may
call the EntryPoint's fallback with any value)."""

from contextlib import contextmanager

import boa

BANNED = {0x32: "ORIGIN", 0x3A: "GASPRICE", 0x40: "BLOCKHASH", 0x41: "COINBASE", 0x42: "TIMESTAMP",
          0x43: "NUMBER", 0x44: "PREVRANDAO", 0x45: "GASLIMIT", 0x48: "BASEFEE", 0x49: "BLOBHASH",
          0x4A: "BLOBBASEFEE", 0x31: "BALANCE", 0x47: "SELFBALANCE", 0xF0: "CREATE", 0xF5: "CREATE2",
          0xFF: "SELFDESTRUCT"}
CALLS = {0xF1, 0xF2, 0xF4, 0xFA}
STORAGE = {0x54: "SLOAD", 0x55: "SSTORE", 0x5C: "TLOAD", 0x5D: "TSTORE"}
VALIDATE = bytes.fromhex("19822f7c")


def _int(v):
    return int.from_bytes(v, "big") if isinstance(v, bytes) else v


class Trace:
    def __init__(self, account, entry_point):
        self.account, self.entry_point = account.lower(), entry_point.lower()
        self.depth = None
        self.last = {}
        self.ops = 0
        self.storage = set()
        self.findings = []
        self.gas_start = self.gas_end = None
        self.ran = False

    def step(self, op, c):
        msg = c.msg
        d = msg.depth
        if self.depth is None:
            if (op is not None and "0x" + msg.storage_address.hex() == self.account
                    and "0x" + msg.sender.hex() == self.entry_point and bytes(msg.data[:4]) == VALIDATE):
                self.depth, self.gas_start, self.ran = d, c.get_gas_remaining(), True
            else:
                return
        if d < self.depth:
            self.depth = None
            return
        self.ops += 1
        self.gas_end = c.get_gas_remaining() if d == self.depth else self.gas_end
        where = "0x" + msg.storage_address.hex()
        if self.last.get(d) == 0x5A and op not in CALLS:
            self.findings.append(f"GAS not before a call in {where}")
        self.last[d] = op
        if op in BANNED:
            self.findings.append(f"{BANNED[op]} in {where}")
        if op in STORAGE:
            key = _int(c._stack.values[-1])
            self.storage.add((where, STORAGE[op], key))
            if where not in (self.account, self.entry_point):
                self.findings.append(f"{STORAGE[op]} of {where}, not the account's storage")
        if op == 0xF1 or op == 0xF2:
            target, value = _int(c._stack.values[-2]), _int(c._stack.values[-3])
            if value and f"0x{target:040x}" != self.entry_point:
                self.findings.append(f"value sent to 0x{target:040x}")


@contextmanager
def tracing(account, entry_point):
    """Traces every opcode run inside the block; yields the Trace."""
    t = Trace(account, entry_point)
    cls = boa.env.evm.vm.state.computation_class
    original = cls.opcodes
    wrapped = {}
    for code, fn in original.items():
        def g(computation, _fn=fn, _op=code):
            t.step(_op, computation)
            return _fn(computation=computation)
        g.mnemonic = getattr(fn, "mnemonic", "")
        wrapped[code] = g
    cls.opcodes = wrapped
    try:
        yield t
    finally:
        cls.opcodes = original
