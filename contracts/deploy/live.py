# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The node the deploy scripts talk to, the account that signs, and the
guard on which chain a transaction may reach.

Two chains are served and no other. A local anvil on a loopback address, for
a rehearsal: there the node signs for the address of the deployer by
impersonation, so a rehearsal needs no key and lands at the addresses mainnet
will give. Ethereum mainnet, chain id 1, only when the command line carries
--mainnet and the phrase the script asks for is typed at a terminal: there
the account is an encrypted keystore file, its password asked at the
terminal, the key held in memory for the run and written nowhere. A keystore
is refused without --mainnet, so no transaction valid on mainnet is ever
signed in a rehearsal."""

import getpass
import json
import os
import sys
import time
from urllib.parse import urlparse

from eth_account import Account

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "devnet"))
from chain import Chain, RpcError, Surprise  # noqa: E402

TX_GAS_CAP = 1 << 24  # EIP-7825
GWEI = 10**9


class Refused(Surprise):
    """The script will not go on; nothing more is sent."""


class Node(Chain):
    """A JSON-RPC node, with the fee caps and the patience of this run."""

    def __init__(self, url, max_fee=None, priority=None, wait=1800):
        super().__init__(url, None, False)
        self.max_fee, self.priority, self.wait = max_fee, priority, wait
        self.local = urlparse(url).hostname in ("127.0.0.1", "localhost", "::1") and self.anvil()

    def anvil(self):
        try:
            return bool(self.rpc("anvil_nodeInfo"))
        except (RpcError, OSError):
            return False

    def fees(self):
        """The fee caps of a transaction: those of the command line; the
        priority fee, when none is given, the one the node suggests, under
        the cap. With no cap (a rehearsal), twice the base fee and 1 gwei."""
        if self.max_fee is None:
            return super().fees()
        if self.priority is None:
            self.priority = int(self.rpc("eth_maxPriorityFeePerGas"), 16)
        return {"maxFeePerGas": self.max_fee, "maxPriorityFeePerGas": min(self.priority, self.max_fee)}

    def base_fee(self):
        return int(self.rpc("eth_getBlockByNumber", "latest", False)["baseFeePerGas"], 16)

    def nonce(self, who, block="latest"):
        return int(self.rpc("eth_getTransactionCount", who, block), 16)

    def estimate(self, sender, to, data, value=0):
        tx = {"from": sender, "data": "0x" + data.hex(), "value": hex(value)}
        return int(self.rpc("eth_estimateGas", {**tx, "to": to} if to else tx), 16)

    def send(self, name, signer, to, data=b"", value=0, expect=1, gas=None, nonce=None):
        """Sends one transaction and waits for it; its receipt. The gas limit
        is the estimate of the node and a fifth, under the cap of a
        transaction."""
        if gas is None:
            gas = min(self.estimate(signer.address, to, data, value) * 6 // 5, TX_GAS_CAP)
        tx = {"chainId": self.chain_id, "nonce": self.nonce(signer.address) if nonce is None else nonce, "to": to,
              "data": data, "value": value, "gas": gas, "type": 2, **self.fees()}
        h = signer.submit(self, tx)
        print(f"  sent     {name}: {h}", flush=True)
        r = self.receipt(h)
        status, used = int(r["status"], 16), int(r["gasUsed"], 16)
        self.txs.append((name, used, status))
        print(f"  {'tx' if status else 'reverted':8s}{used:>11,} gas  {name}, block {int(r['blockNumber'], 16):,}", flush=True)
        if status != expect:
            raise Refused(f"{name}: mined with status {status}")
        return r

    def mined(self, who, nonce):
        """Waits until the transaction of `who` at `nonce` is mined."""
        end = time.time() + self.wait
        while self.nonce(who) <= nonce:
            if time.time() > end:
                raise Refused(f"the transaction of {who} at nonce {nonce} is not mined after {self.wait} s. Run the "
                              "same command again to wait longer, or with --replace and higher fee caps.")
            time.sleep(0.05 if self.local else 3)

    def code_at(self, who, block=None, patience=120):
        """The code of `who` at `block` (latest when None). A node behind
        that block may answer with no code or an error, as a load balancer
        does right after a receipt: asked again until the block is there or
        `patience` seconds pass. Code that differs is returned at once."""
        tag = "latest" if block is None else hex(block)
        end = time.time() + patience
        while True:
            try:
                code = bytes.fromhex(self.rpc("eth_getCode", who, tag)[2:])
            except RpcError:
                code = None
            if code or time.time() > end:
                return code or b""
            time.sleep(0.05 if self.local else 3)

    def receipt(self, h):
        end = time.time() + self.wait
        while time.time() < end:
            r = self.rpc("eth_getTransactionReceipt", h)
            if r:
                return r
            time.sleep(0.05 if self.local else 3)
        raise Refused(f"{h} is not mined after {self.wait} s. Nothing is lost: run the same command again; it "
                      "waits for the pending transaction, or with --replace sends it again at higher fee caps.")


class Impersonated:
    """The address of the deployer on a local anvil, which signs for it."""

    def __init__(self, node, address):
        if not node.local:
            raise Refused("an address without its key signs on a local anvil only")
        self.address = address
        node.rpc("anvil_impersonateAccount", address)

    def submit(self, node, tx):
        wire = {"from": self.address, "data": "0x" + tx["data"].hex(), "type": "0x2"}
        if tx["to"]:
            wire["to"] = tx["to"]
        for k in ("nonce", "value", "gas", "maxFeePerGas", "maxPriorityFeePerGas"):
            wire[k] = hex(tx[k])
        return node.rpc("eth_sendTransaction", wire)


class Keystore:
    """An encrypted keystore file (Web3 Secret Storage), unlocked at the terminal."""

    def __init__(self, path):
        with open(path) as f:
            blob = json.load(f)
        self.account = Account.from_key(Account.decrypt(blob, getpass.getpass(f"password of {path}: ")))
        self.address = self.account.address

    def submit(self, node, tx):
        return node.rpc("eth_sendRawTransaction", "0x" + self.account.sign_transaction(tx).raw_transaction.hex())


def guard(node, mainnet):
    """Where this run sends; refused for any chain but a local anvil and mainnet."""
    if mainnet and node.chain_id != 1:
        raise Refused(f"--mainnet, and the node is on chain id {node.chain_id}: not Ethereum mainnet")
    if node.local:
        return "a local anvil" + (", rehearsing --mainnet" if mainnet else "") + f" (chain id {node.chain_id})"
    if not mainnet:
        raise Refused("this node is not a local anvil. A rehearsal runs on a local anvil; sending to Ethereum "
                      "mainnet takes --mainnet. No other chain is served.")
    return "ETHEREUM MAINNET"


def signer(node, mainnet, keystore, address):
    if keystore and not mainnet:
        raise Refused("a keystore signs with --mainnet only; a rehearsal takes --deployer, an address, and no key")
    if mainnet and not keystore and not node.local:
        raise Refused("--mainnet needs --keystore")
    if keystore:
        return Keystore(keystore)
    if not address:
        raise Refused("name the account: --deployer ADDRESS on a local anvil, --keystore FILE with --mainnet")
    return Impersonated(node, address)


def confirm(phrase, what):
    """The phrase, typed at a terminal, or nothing is sent."""
    if not sys.stdin.isatty():
        raise Refused("the confirmation is typed at a terminal; standard input is not one")
    print(f"\n{what}\nType exactly:  {phrase}")
    if input("> ").strip() != phrase:
        raise Refused("the phrase typed is not the confirmation; nothing was sent")
