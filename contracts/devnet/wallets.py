# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The wallets of the devnet and their view of the pool.

The wallets live in the driver, the `devnet` example of the wallet core
(core/examples/devnet): it holds the keys, plans, builds and proves. This
module is the shell around it, as a wallet application is around the core:
it reads the `Pay` and `Transfer` logs of the pool from the node and hands
them to the driver in chain order. The logs carry every byte: no transaction
is fetched, so a call that reached the pool through another contract reads
the same. The wallets learn of the pool from the chain alone."""

import json
import subprocess

from eth_abi import decode
from eth_utils import keccak

from chain import Surprise, sel

PAY = keccak(b"Pay(uint256,bytes32,address,bytes)")
TRANSFER = keccak(b"Transfer(uint256,bytes,uint256[])")
# The calls the flows and the refusals send.
PERMIT = "(uint256,uint8,bytes32,bytes32)"
PAYS = {sel("pay(address,uint256,uint256[4],bytes)"): ["address", "uint256", "uint256[4]", "bytes"],
        sel(f"pay(address,uint256,uint256[4],bytes,{PERMIT})"): ["address", "uint256", "uint256[4]", "bytes", PERMIT]}
OP = "(address,uint256,bytes,bytes,bytes32,uint256,bytes32,bytes,bytes)"

# Published BIP-39 test phrases: wallets of the devnet only.
PHRASES = {
    "alice": "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
    "bob": "legal winner thank year wave sausage worth useful legal winner thank yellow",
    "carol": "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong",
}


class Driver:
    """The wallet driver: one JSON request a line, one reply a line."""

    def __init__(self, binary):
        self.proc = subprocess.Popen([binary], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)

    def ask(self, cmd, **fields):
        self.proc.stdin.write(json.dumps({"cmd": cmd, **fields}) + "\n")
        self.proc.stdin.flush()
        line = self.proc.stdout.readline()
        if not line:
            raise Surprise(f"the wallet driver stopped at {cmd}")
        reply = json.loads(line)
        if "error" in reply:
            raise DriverError(reply["error"])
        return reply["ok"]

    def stop(self):
        self.proc.stdin.close()
        self.proc.wait()


class DriverError(Exception):
    """The wallet core refused a request."""


class Sync:
    """The pool history, read from the node into the driver."""

    def __init__(self, chain, pool, entry_point, driver, start, page=None):
        self.chain, self.pool, self.ep, self.driver, self.next = chain, pool, entry_point, driver, start
        self.paid, self.settled = 0, 0
        # The most blocks one eth_getLogs asks for: None asks for every block
        # to the head at once; a node that caps the range needs its cap here.
        self.page = page

    def pull(self):
        """Hands the driver every log of the pool since the last pull."""
        head = int(self.chain.rpc("eth_blockNumber"), 16)
        if head < self.next:
            return
        logs, start = [], self.next
        while start <= head:
            end = head if self.page is None else min(head, start + self.page - 1)
            logs += self.chain.rpc("eth_getLogs", {"address": self.pool, "fromBlock": hex(start), "toBlock": hex(end)})
            start = end + 1
        for log in sorted(logs, key=lambda x: (int(x["blockNumber"], 16), int(x["logIndex"], 16))):
            topic, body = bytes.fromhex(log["topics"][0][2:]), bytes.fromhex(log["data"][2:])
            index = int(log["topics"][1], 16) if len(log["topics"]) > 1 else None
            if topic == PAY:
                self.pay(index, body)
            elif topic == TRANSFER:
                self.transfer(index, body)
        self.next = head + 1

    def pay(self, index, body):
        cm, asset, payment = decode(["bytes32", "address", "bytes"], body)
        if index != self.paid:
            raise Surprise(f"payment {index} arrived out of order")
        self.driver.ask("paid", index=index, cm="0x" + cm.hex(), asset=asset, payment="0x" + payment.hex())
        self.paid += 1

    def transfer(self, index, body):
        record, idx = decode(["bytes", "uint256[]"], body)
        if index != self.settled:
            raise Surprise(f"transfer {index} arrived out of order")
        self.driver.ask("settled", record="0x" + record.hex(), idx=list(idx))
        self.settled += 1

    def fill(self, to):
        """Moves every wallet to the count `to` with transfers that move no
        value (the `fill` of the driver); the caller sets the pool to match."""
        self.pull()
        out = self.driver.ask("fill", to=to)
        self.settled = to
        return out
