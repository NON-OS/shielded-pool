#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A public bundler's own verdict on the pool's ERC-4337 withdrawal, on a
local fork. Nothing is sent to any real network.

It spawns anvil forking mainnet at its latest block (the EntryPoint v0.7 is
there), places the Poseidon2 runtime at a fixed address, deploys the real T1
verifier and the pool at the fixture's address
(contracts/test/vectors/withdraw), and starts the bundler against that
local node with anvil's development keys. It then submits the fixture's
operation through the bundler's own RPC: eth_estimateUserOperationGas, then
eth_sendUserOperation. It prints the bundler's verdict and its gas estimate,
and reads inclusion from the node: the recipient paid, the pool's count moved.

  NOX_FORK_RPC=<mainnet rpc> bundler_check.py alto <path to the alto binary>
  NOX_FORK_RPC=<mainnet rpc> bundler_check.py rundler <path to the rundler binary>
  NOX_GETH=<path to geth> bundler_check.py alto|rundler <path to the binary>

With NOX_GETH, the node is instead a geth development node whose genesis
holds the same state, the node both bundlers' rule tracers are written for.

The development keys are anvil's published ones, funded only on the fork."""

import json
import os
import subprocess
import sys
import time
import urllib.error
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
TEST = os.path.join(HERE, "..", "test")
sys.path.insert(0, TEST)

import boa  # noqa: E402
from eth_abi import encode  # noqa: E402
from eth_utils import keccak  # noqa: E402

import kit as K  # noqa: E402
import ref_record as sr  # noqa: E402
from node import DEV_KEY, spawn  # noqa: E402
from geth import geth_node  # noqa: E402
from test_verifier import PARTS, VER, load_fixture, record, word  # noqa: E402

FIX = os.path.join(TEST, "vectors", "withdraw")
UTILITY_KEY = "0x59c6995e998f97a5a0044966f0945389dc9e86dae88c7a8412f4603b6b78690d"
# Rundler prices pre-verification gas at the EIP-7623 floor for the 60 KB
# signature; 8 gwei keeps (VGL + CGL + PVG) x FEE within the fixture's relay.
VGL, CGL, PVG, FEE = 5_000_000, 100_000, 2_500_000, 8 * 10**9


def rpc(url, method, *params):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": list(params)}).encode()
    req = urllib.request.Request(url, body, {"Content-Type": "application/json"})
    try:
        return json.loads(urllib.request.urlopen(req, timeout=600).read())
    except urllib.error.HTTPError as e:
        return json.loads(e.read() or b"{}")


def ring(fx):
    """The pool's storage at the fixture: count (slot 1) and its root R_old
    (words 11..14) in the ring slot keccak(0 . count)."""
    slot = "0x" + keccak((0).to_bytes(32, "big") + fx["count"].to_bytes(32, "big")).hex()
    return {"0x" + "00" * 31 + "01": "0x" + fx["count"].to_bytes(32, "big").hex(),
            slot: "0x" + word(fx["words"], 11).hex()}


def deploy_pool(node, fx):
    """The real verifier, the Poseidon2 and the pool, the pool's code placed at
    the fixture's address."""
    parts = [node.deploy(os.path.join(VER, f"{n}.vy"), [], []) for n in PARTS]
    v = node.deploy(os.path.join(VER, "t1_verifier.vy"), ["address[17]"], [parts])
    pool = node.pool(v, node.acct.address)
    at = "0x" + fx["pool"]
    node.rpc("anvil_setCode", at, node.rpc("eth_getCode", pool, "latest"))
    for slot, value in ring(fx).items():
        node.rpc("anvil_setStorageAt", at, slot, value)
    node.rpc("anvil_setBalance", at, hex(10**18))
    return at, parts + [v]


def user_op(fx, proof, pool):
    """The fixture's operation; its signature is abi(record, proof, k), k = 0."""
    raw = record(fx)
    rec = sr.decode(raw)
    key = int.from_bytes(keccak(rec["nf0"] + rec["nf1"]), "big") & (2**192 - 1)
    call = keccak(b"claim(address,address)")[:4] + encode(["address", "address"],
                                                          ["0x" + rec["counterparty"].hex(), K.EMPTY])
    return {"sender": pool, "nonce": hex(key << 64), "callData": "0x" + call.hex(),
            "callGasLimit": hex(CGL), "verificationGasLimit": hex(VGL), "preVerificationGas": hex(PVG),
            "maxFeePerGas": hex(FEE), "maxPriorityFeePerGas": hex(FEE),
            "signature": "0x" + encode(["bytes", "bytes", "uint256"], [raw, proof, 0]).hex()}


def alto(binary, node_url, port):
    return subprocess.Popen([binary, "--entrypoints", K.ENTRY_POINT, "--executor-private-keys", DEV_KEY,
                             "--utility-private-key", UTILITY_KEY, "--rpc-url", node_url, "--port", str(port),
                             "--safe-mode", os.environ.get("ALTO_SAFE_MODE", "true"),
                             "--code-override-support", os.environ.get("ALTO_CODE_OVERRIDE", "true"), "--log-level", os.environ.get("ALTO_LOG_LEVEL", "warn")],
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)


def rundler(binary, node_url, port):
    """Rundler with its own rule tracer, its bundles sent raw to the local node only."""
    args = [binary, "node", "--network", "ethereum", "--node_http", node_url, "--signer.private_keys", DEV_KEY,
            "--rpc.port", str(port), "--rpc.host", "127.0.0.1", "--enabled_entry_points", "v0.7",
            "--builder.sender", "raw", "--builder.submit_url", node_url,
            # Tracing a full verification on a local node takes longer than the 10 s defaults.
            "--tracer_timeout", "600s", "--provider_client_timeout_seconds", "600", "--rpc.timeout_seconds", "600"]
    if os.environ.get("RUNDLER_UNSAFE") == "1":
        args.append("--unsafe")
    return subprocess.Popen(args, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)


def main():
    which, binary = sys.argv[1], sys.argv[2]
    fx, proof = load_fixture(FIX)
    if os.environ.get("NOX_GETH"):
        proc, node, pool = geth_node(fx, os.environ["NOX_GETH"], deploy_pool, ring, (DEV_KEY, UTILITY_KEY))
    else:
        proc, node = spawn("--fork-url", os.environ["NOX_FORK_RPC"], "--chain-id", "1")
    bundler = None
    try:
        if not os.environ.get("NOX_GETH"):
            pool = deploy_pool(node, fx)[0]
        print(f"pool at {pool}, EntryPoint code hash pinned, chain id {node.chain_id}")
        port = 4337
        bundler = {"alto": alto, "rundler": rundler}[which](binary, node.url, port)
        url = f"http://127.0.0.1:{port}"
        for _ in range(300):
            try:
                if "result" in rpc(url, "eth_supportedEntryPoints"):
                    break
            except OSError:
                pass
            time.sleep(0.5)
        op = user_op(fx, proof, pool)
        est = rpc(url, "eth_estimateUserOperationGas", op, K.ENTRY_POINT)
        print(f"{which} eth_estimateUserOperationGas: {json.dumps(est.get('result') or est.get('error'))}")
        sent = rpc(url, "eth_sendUserOperation", op, K.ENTRY_POINT)
        print(f"{which} eth_sendUserOperation: {json.dumps(sent.get('result') or sent.get('error'))}")
        if "result" in sent:
            to = "0x" + sr.decode(record(fx))["counterparty"].hex()
            want = K.net(fx["words"][47])
            for _ in range(180):
                # Inclusion read from the node itself: the recipient paid, the pool's count moved.
                paid = int(node.rpc("eth_getBalance", to, "latest"), 16)
                if paid == want:
                    count = int(node.rpc("eth_call", {"to": pool, "data": "0x" + keccak(b"count()")[:4].hex()},
                                         "latest"), 16)
                    print(f"{which} included: recipient paid {paid:,} wei, pool count {fx['count']} -> {count}")
                    break
                time.sleep(1)
            else:
                print(f"{which} not included within 180 s")
    finally:
        if bundler:
            bundler.terminate()
            out = bundler.communicate(timeout=10)[0]
            tail = "\n".join(out.strip().splitlines()[-15:])
            if tail:
                print(f"--- {which} log tail ---\n{tail}")
        proc.terminate()


if __name__ == "__main__":
    boa.env  # the compiler's environment, for node.deploy
    main()
