# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A transfer from the far side of the root ring.

The pool keeps the last 8,192 roots in a ring. The note of dana entered the tree
in transfer 1 and her wallet kept the tree as it was after three transfers.
The count is then moved to 8,191 past that root, where the ring has turned
over once: the wallets take the transfers between as records that move no
value (the `fill` of the driver), and the count and the root of the pool are
written on the local node with anvil_setStorageAt, at the slots the compiler
reports, as that many transfers would have left them. This one step is a
devnet shortcut, in place of eight thousand proofs; the code of the pool is
untouched. Dana then withdraws her note against the oldest root the ring
still holds, with a real proof; the same transfer naming the root before it
is refused."""

import json
import os
import subprocess
import sys

from eth_abi import encode
from eth_utils import keccak

from chain import Surprise, calldata
from world import ETH, base

RING = 8192
SRC = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "src")


def slots():
    """The storage slots of the ring and the count, from the compiler."""
    out = subprocess.run([sys.executable, "-m", "vyper", "-p", SRC, "-f", "layout", os.path.join(SRC, "ShieldedPool.vy")],
                         capture_output=True, text=True, check=True).stdout
    ring = json.loads(out)["storage_layout"]["ring"]
    return ring["ring"]["slot"], ring["count"]["slot"]


def word(n):
    return "0x" + n.to_bytes(32, "big").hex()


def far_side(w):
    """A withdrawal against the oldest root of the ring, 8,191 transfers back."""
    oldest = w.oldest
    if oldest != 3 or w.audit() >= RING:
        raise Surprise("dana did not keep the tree after three transfers")
    n = oldest + RING - 1
    filled = w.sync.fill(n)
    ring, count = slots()
    w.chain.rpc("anvil_setStorageAt", w.pool, word(count), word(n))
    # A Vyper HashMap keeps the value of a key at keccak256(slot . key).
    at = keccak(encode(["uint256", "uint256"], [ring, n % RING]))
    w.chain.rpc("anvil_setStorageAt", w.pool, "0x" + at.hex(), filled["root"])
    if w.audit() != n:
        raise Surprise("the pool was not moved to the far side of the ring")
    print(f"  ok       count moved to {n:,} on the local node: root {oldest} is the oldest of the {RING:,} the ring holds")
    out, relay, sub = w.fresh("dana"), 1_000_000, w.who["submitter"].address
    far = w.driver.ask("far", name="dana", relay=relay, to=out, payee=sub)
    record = bytes.fromhex(far["record"][2:])
    older = record[:4] + (oldest - 1).to_bytes(4, "big") + record[8:]
    call, idx = bytes.fromhex(far["call"][2:]), []
    bad = calldata("settle(bytes,bytes,address,uint256[])", [older, call, sub, idx])
    w.refuse(f"the same transfer naming root {oldest - 1}, one past the ring", "submitter", bad, "root window")
    w.settle(f"withdraw the note of dana against root {oldest}, the oldest in the ring", "submitter", far)
    if w.chain.balance(out) != base(60_000_000 - relay, 10**9):
        raise Surprise(f"the recipient of dana holds {w.chain.balance(out):,} wei")
    w.audit()
    w.has("dana", ETH, 0)
    still = calldata("root(uint256)", [oldest])
    if w.chain.why(sub, w.pool, still) != "root window":
        raise Surprise(f"root {oldest} is still readable after the ring moved past it")
