# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The two transfer verifiers, deployed on the local EVM.

`yul()` is the pool verifier: the 16 distinct Yul parts and the verifier from
contracts/verifier/yul/t2_yul.json (solc 0.8.28 creation code, rebuilt by
its build.py), behind contracts/verifier/entry.vy, which refuses any part or
verifier whose code is not the output of that build. It answers
verify(bytes, uint256[80])."""

import json
import os

import boa
from eth_abi import encode
from conftest import load_path

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "verifier")
YUL = os.path.join(ROOT, "yul", "t2_yul.json")
ENTRY = os.path.join(ROOT, "entry.vy")


def yul_build():
    with open(YUL) as f:
        return json.load(f)


def _create(code_hex, args=b""):
    addr, _ = boa.env.deploy_code(bytecode=bytes.fromhex(code_hex) + args)
    return str(addr)


def yul_parts():
    """The deployed parts in the order of the verifier, and the verifier."""
    b = yul_build()
    made = {n: _create(c) for n, c in b["parts"].items()}
    parts = [made[n] for n in b["order"]]
    return parts, _create(b["verifier"], encode(["address"] * len(parts), parts))


def yul():
    """The pool verifier: the thin entry in front of the Yul verifier."""
    parts, v = yul_parts()
    return load_path(ENTRY, v, parts)


def yul_runtimes():
    """The deployed runtime code of each Yul contract, by contract name: the 16
    distinct parts and T2VerifierYul."""
    parts, v = yul_parts()
    out = {n: boa.env.get_code(a) for n, a in zip(yul_build()["order"], parts)}
    out["T2VerifierYul"] = boa.env.get_code(v)
    return out


# solc 0.8.28's CBOR metadata: {"ipfs": 34-byte multihash, "solc": 0.8.28},
# then its own length in 2 bytes.
CBOR_HEAD, CBOR_TAIL = bytes.fromhex("a2646970667358221220"), bytes.fromhex("64736f6c634300081c0033")


def instructions(code):
    """(pc, opcode) of every instruction of a solc runtime, PUSH data
    skipped, without the metadata. Refused unless the metadata is exactly
    solc 0.8.28's, the walk ends exactly where it starts (no PUSH runs into
    it, so no bytes past the code are left out or misread), and the last
    instruction is INVALID, the end of code solc writes."""
    n = int.from_bytes(code[-2:], "big")
    body, meta = code[:-2 - n], code[-2 - n:]
    assert n == 51 and meta.startswith(CBOR_HEAD) and meta.endswith(CBOR_TAIL), "not solc 0.8.28 metadata"
    out, pc = [], 0
    while pc < len(body):
        op = body[pc]
        out.append((pc, op))
        pc += 1 + (op - 0x5F if 0x60 <= op <= 0x7F else 0)
    assert pc == len(body) and out[-1][1] == 0xFE, "the walk does not end at the metadata"
    return out

