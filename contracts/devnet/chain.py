# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A local anvil node for the devnet, and the client that signs for it.

The node listens on 127.0.0.1 only. It is either a fresh chain or a fork of
mainnet: a fork reads the state of mainnet through the given RPC and writes
nothing back, and every transaction here is signed for and sent to the local
node alone. The keys are derived from fixed labels, so they are public and
must hold nothing anywhere real; on a fork each account is checked to be
unused on mainnet before it is funded locally.

Every transaction sent is kept with its name, its gas and its status, so the
run prints one line a transaction."""

import json
import shutil
import socket
import subprocess
import time
import urllib.request

from eth_abi import decode, encode
from eth_account import Account
from eth_utils import keccak, to_checksum_address

GAS = 16_000_000  # under the Osaka cap of 2^24 a transaction (EIP-7825)
ERROR = keccak(b"Error(string)")[:4]
FAILED_OP = keccak(b"FailedOp(uint256,string)")[:4]
FAILED_OP_WITH_REVERT = keccak(b"FailedOpWithRevert(uint256,string,bytes)")[:4]


class Surprise(Exception):
    """Anything the devnet did not expect; the run stops and exits nonzero."""


def sel(signature):
    return keccak(signature.encode())[:4]


def calldata(signature, args=()):
    """The calldata of `signature` with `args`, its types read from the signature."""
    types = signature[signature.index("(") + 1:-1]
    return sel(signature) + encode(split(types), list(args))


def split(types):
    """The top-level types of a comma list, tuples kept whole."""
    out, depth, cur = [], 0, ""
    for ch in types:
        depth += (ch == "(") - (ch == ")")
        if ch == "," and depth == 0:
            out.append(cur)
            cur = ""
        else:
            cur += ch
    return out + [cur] if cur else out


def reason(data):
    """The text of a revert: of Error(string), or of the FailedOp and
    FailedOpWithRevert of the EntryPoint (with the reason of the account inside);
    otherwise its bytes as hex."""
    raw = bytes.fromhex(data.removeprefix("0x")) if isinstance(data, str) else data
    if raw[:4] == ERROR:
        return decode(["string"], raw[4:])[0]
    if raw[:4] == FAILED_OP:
        return decode(["uint256", "string"], raw[4:])[1]
    if raw[:4] == FAILED_OP_WITH_REVERT:
        _, text, inner = decode(["uint256", "string", "bytes"], raw[4:])
        return f"{text}: {reason(inner)}"
    return "0x" + raw.hex()


class Chain:
    def __init__(self, url, proc, fork):
        self.url, self.proc, self.fork, self.id, self.txs = url, proc, fork, 0, []
        self.chain_id = int(self.rpc("eth_chainId"), 16)

    def rpc(self, method, *params):
        self.id += 1
        body = json.dumps({"jsonrpc": "2.0", "id": self.id, "method": method, "params": list(params)}).encode()
        req = urllib.request.Request(self.url, body, {"Content-Type": "application/json"})
        out = json.loads(urllib.request.urlopen(req, timeout=300).read())
        if "error" in out:
            raise RpcError(out["error"])
        return out["result"]

    def account(self, label):
        """The account of a label, funded with 100 ETH on the local node."""
        acct = Account.from_key(keccak(b"NOX devnet account: " + label.encode()))
        if int(self.rpc("eth_getTransactionCount", acct.address, "latest"), 16) or self.code(acct.address):
            raise Surprise(f"the devnet account {label} is in use on the forked chain")
        self.rpc("anvil_setBalance", acct.address, hex(100 * 10**18))
        return acct

    def fees(self):
        base = int(self.rpc("eth_getBlockByNumber", "latest", False)["baseFeePerGas"], 16)
        return {"maxFeePerGas": 2 * base + 10**9, "maxPriorityFeePerGas": 10**9}

    def send(self, name, acct, to, data=b"", value=0, expect=1):
        """Signs and sends one transaction; its receipt. `expect` is the status
        it must have: 1 mined and accepted, 0 mined and reverted."""
        nonce = int(self.rpc("eth_getTransactionCount", acct.address, "pending"), 16)
        tx = {"chainId": self.chain_id, "nonce": nonce, "to": to and to_checksum_address(to), "data": data,
              "value": value, "gas": GAS, "type": 2, **self.fees()}
        h = self.rpc("eth_sendRawTransaction", "0x" + acct.sign_transaction(tx).raw_transaction.hex())
        r = None
        for _ in range(3000):
            r = self.rpc("eth_getTransactionReceipt", h)
            if r:
                break
            time.sleep(0.01)
        if not r:
            raise Surprise(f"{name}: no receipt")
        status, gas = int(r["status"], 16), int(r["gasUsed"], 16)
        self.txs.append((name, gas, status))
        print(f"  {'tx' if status else 'refused':8s}{gas:>11,} gas  {name}", flush=True)
        if status != expect:
            raise Surprise(f"{name}: status {status}, expected {expect}: {self.why(acct.address, to, data, value)}")
        return r

    def cost(self, receipt):
        """The wei a receipt cost its sender in gas."""
        return int(receipt["gasUsed"], 16) * int(receipt["effectiveGasPrice"], 16)

    def why(self, sender, to, data, value=0):
        """The revert reason of a call from `sender`, or None when it is accepted."""
        try:
            self.rpc("eth_call", {"from": sender, "to": to, "data": "0x" + data.hex(), "value": hex(value),
                                  "gas": hex(GAS)}, "latest")
        except RpcError as e:
            return reason(e.data) if e.data else e.message
        return None

    def refused(self, name, acct, to, data, want, value=0):
        """A call that must be refused with the reason `want`: asked first
        with eth_call for the reason, then sent as a transaction that is mined
        and reverts."""
        got = self.why(acct.address, to, data, value)
        if got != want:
            raise Surprise(f"{name}: refused as {got!r}, expected {want!r}")
        return self.send(f"{name}: refused, \"{want}\"", acct, to, data, value, expect=0)

    def read(self, to, signature, args=(), out=("uint256",)):
        raw = self.rpc("eth_call", {"to": to, "data": "0x" + calldata(signature, args).hex()}, "latest")
        got = decode(list(out), bytes.fromhex(raw[2:]))
        return got[0] if len(out) == 1 else got

    def balance(self, who):
        return int(self.rpc("eth_getBalance", to_checksum_address(who), "latest"), 16)

    def code(self, who):
        return bytes.fromhex(self.rpc("eth_getCode", to_checksum_address(who), "latest")[2:])

    def deploy(self, name, acct, initcode):
        return self.send(name, acct, None, initcode)["contractAddress"]

    def stop(self):
        self.proc.terminate()
        self.proc.wait()


class RpcError(Exception):
    def __init__(self, error):
        super().__init__(str(error))
        self.message, self.data = error.get("message"), error.get("data")


def spawn(anvil=None, fork=None, chain_id=None):
    """An anvil node (Osaka) on a free local port: a fresh chain, or a fork
    of the chain behind the RPC `fork`, which is only read. A fork carries
    chain id 1; a fresh chain 31337, or `chain_id`."""
    anvil = anvil or shutil.which("anvil")
    if not anvil:
        raise Surprise("anvil is not installed (Foundry 1.10.1)")
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    args = [anvil, "--host", "127.0.0.1", "--port", str(port), "--hardfork", "osaka", "--silent"]
    if fork or chain_id:
        args += (["--fork-url", fork] if fork else []) + ["--chain-id", str(chain_id or 1)]
    proc = subprocess.Popen(args)
    for _ in range(600):
        try:
            socket.create_connection(("127.0.0.1", port), timeout=0.1).close()
            break
        except OSError:
            if proc.poll() is not None:
                raise Surprise("anvil stopped at start")
            time.sleep(0.1)
    return Chain(f"http://127.0.0.1:{port}", proc, bool(fork))
