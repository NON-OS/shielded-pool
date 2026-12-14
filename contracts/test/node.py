# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A local anvil node (Prague) spawned on localhost for the pool's
end-to-end tests, and a client that signs with anvil's published development
key and talks raw JSON-RPC to it. Nothing leaves the machine."""

import json
import os
import shutil
import socket
import subprocess
import time
import urllib.request

import boa
from eth_abi import decode, encode
from eth_account import Account
from eth_hash.auto import keccak
from eth_utils import to_checksum_address

ANVIL = os.environ.get("NOX_ANVIL") or shutil.which("anvil")
# anvil's published development key (its default mnemonic), never funded anywhere real.
DEV_KEY = "0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80"


class Node:
    def __init__(self, url, key):
        self.url, self.acct, self.id = url, Account.from_key(key), 0
        self.chain_id = int(self.rpc("eth_chainId"), 16)

    def rpc(self, method, *params):
        self.id += 1
        body = json.dumps({"jsonrpc": "2.0", "id": self.id, "method": method, "params": list(params)}).encode()
        req = urllib.request.Request(self.url, body, {"Content-Type": "application/json"})
        out = json.loads(urllib.request.urlopen(req).read())
        if "error" in out:
            raise RuntimeError(out["error"])
        return out["result"]

    def send(self, to, data, value=0, sender=None):
        """A transaction from the key of this client, or from `sender` with no
        key (anvil impersonates it and gives it gas)."""
        if sender is not None:
            self.rpc("anvil_setBalance", sender, hex(10**18))
            self.rpc("anvil_impersonateAccount", sender)
            h = self.rpc("eth_sendTransaction", {"from": to_checksum_address(sender), "to": to_checksum_address(to),
                                                 "data": data, "value": hex(value), "gas": hex(10_000_000)})
        else:
            nonce = int(self.rpc("eth_getTransactionCount", self.acct.address, "pending"), 16)
            tx = {"chainId": self.chain_id, "nonce": nonce, "to": to and to_checksum_address(to), "data": data, "value": value,
                  "gas": 10_000_000, "maxFeePerGas": 10**10, "maxPriorityFeePerGas": 10**9, "type": 2}
            h = self.rpc("eth_sendRawTransaction", "0x" + self.acct.sign_transaction(tx).raw_transaction.hex())
        receipt = None
        for _ in range(200):  # the local node mines at once; its receipt lands within milliseconds
            receipt = self.rpc("eth_getTransactionReceipt", h)
            if receipt:
                break
            time.sleep(0.01)
        assert receipt and receipt["status"] == "0x1", receipt
        return receipt

    def entry_point(self):
        """Installs the EntryPoint's mainnet code at its address; a mainnet fork
        already holds the same code there."""
        import kit as K
        self.rpc("anvil_setCode", K.ENTRY_POINT, "0x" + K.ENTRY_POINT_CODE.hex())
        return K.ENTRY_POINT

    def poseidon(self):
        """Installs the Poseidon2 runtime at its fixed local address."""
        import kit as K
        self.rpc("anvil_setCode", K.POSEIDON_AT, "0x" + K.POSEIDON_CODE.hex())
        return K.POSEIDON_AT

    def pool(self, entry):
        """The pool taking `entry` (the thin entry, or harness/pin.vy for a
        test verifier), with the Poseidon2 and the EntryPoint installed."""
        import kit as K
        codehash = keccak(bytes.fromhex(self.rpc("eth_getCode", entry, "latest")[2:]))
        return self.deploy(os.path.join(K.SRC, "ShieldedPool.vy"), K.POOL_TYPES,
                           K.node_pool_args(entry, codehash, self.poseidon(), self.entry_point()))

    def deploy(self, path, types, args):
        c = boa.load_partial(path)
        return self.create(c.compiler_data.bytecode + encode(types, args))

    def create(self, initcode):
        """Deploys raw creation code (constructor arguments appended); its address."""
        return self.send(None, "0x" + initcode.hex())["contractAddress"]

    def yul_verifier(self):
        """The pool verifier, as verifiers.yul() builds it: the 17 Yul part addresses (16 parts, T2Deep twice)
        and the Yul verifier from their solc creation code, then the entry
        pinning them. The entry address, and every contract it runs."""
        import verifiers
        b = verifiers.yul_build()
        made = {n: self.create(bytes.fromhex(c)) for n, c in b["parts"].items()}
        parts = [made[n] for n in b["order"]]
        v = self.create(bytes.fromhex(b["verifier"]) + encode([f"address[{len(parts)}]"], [parts]))
        return self.deploy(verifiers.ENTRY, ["address", f"address[{len(parts)}]"], [v, parts]), list(made.values()) + [v]

    def pool_at(self, verifier, fx):
        """The pool pinning `verifier`, its code placed at a proof fixture
        address with the fixture storage (fixture_storage) and 1 ETH."""
        at = "0x" + fx["pool"]
        self.rpc("anvil_setCode", at, self.rpc("eth_getCode", self.pool(verifier), "latest"))
        for slot, value in fixture_storage(fx).items():
            self.rpc("anvil_setStorageAt", at, slot, value)
        self.rpc("anvil_setBalance", at, hex(10**18))
        return at

    def call(self, to, sig, types, args, out):
        data = "0x" + keccak(sig.encode())[:4].hex() + encode(types, args).hex()
        return decode(out, bytes.fromhex(self.rpc("eth_call", {"to": to, "data": data}, "latest")[2:]))

    def tx(self, to, sig, types, args, value=0, sender=None):
        return self.send(to, "0x" + keccak(sig.encode())[:4].hex() + encode(types, args).hex(), value, sender)


def fixture_storage(fx):
    """The pool storage of a proof fixture: its count (slot 1) and R_old (words
    11..14) in the slot of the root ring keccak(0 . count)."""
    from test_verifier import word
    slot = "0x" + keccak((0).to_bytes(32, "big") + fx["count"].to_bytes(32, "big")).hex()
    return {"0x" + "00" * 31 + "01": "0x" + fx["count"].to_bytes(32, "big").hex(),
            slot: "0x" + word(fx["words"], 11).hex()}


def spawn(*extra):
    """An anvil node on a free local port, and the client for it; `extra` are
    further anvil arguments, such as a fork's."""
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    proc = subprocess.Popen([ANVIL, "--port", str(port), "--hardfork", "prague", "--silent", *extra])
    for _ in range(600):
        try:
            socket.create_connection(("127.0.0.1", port), timeout=0.1).close()
            break
        except OSError:
            time.sleep(0.1)
    return proc, Node(f"http://127.0.0.1:{port}", DEV_KEY)
