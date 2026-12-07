# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The geth development node bundler_check.py runs a bundler against: the
node both public bundlers' rule tracers are written for. It only ever
listens on localhost."""

import json
import os
import subprocess
import tempfile
import time

from eth_account import Account

import kit as K
from node import DEV_KEY, Node, spawn


def geth_node(fx, geth, deploy_pool, storage, keys):
    """A geth development node whose genesis holds the EntryPoint at its
    canonical address, the Poseidon2 at its fixed address, the verifier
    contracts and the pool at the fixture address (placed by
    `deploy_pool`, the pool storage by `storage`), and the deterministic
    CREATE2 deployer, copied from a local anvil, with the development
    accounts of `keys` funded."""
    proc, node = spawn("--chain-id", "1")
    try:
        node.entry_point()
        at, contracts = deploy_pool(node, fx)
        alloc = {}
        # The deterministic CREATE2 deployer, which a bundler uses for its own simulation contract.
        create2 = "0x4e59b44847b379578588920ca78fbf26c0b4956c"
        for a in [K.ENTRY_POINT, K.POSEIDON_AT, at, create2] + contracts:
            entry = {"code": node.rpc("eth_getCode", a, "latest"), "balance": node.rpc("eth_getBalance", a, "latest")}
            if a == at:
                entry["storage"] = storage(fx)
            alloc[a.lower()] = entry
    finally:
        proc.terminate()
    for key in keys:
        alloc[Account.from_key(key).address.lower()] = {"balance": hex(10**24)}
    forks = ["homestead", "eip150", "eip155", "eip158", "byzantium", "constantinople", "petersburg", "istanbul",
             "berlin", "london", "mergeNetsplit"]
    config = {"chainId": 1, **{f"{f}Block": 0 for f in forks}, "shanghaiTime": 0, "cancunTime": 0,
              "pragueTime": 0, "terminalTotalDifficulty": 0,
              "blobSchedule": {"cancun": {"target": 3, "max": 6, "baseFeeUpdateFraction": 3338477},
                               "prague": {"target": 6, "max": 9, "baseFeeUpdateFraction": 5007716}}}
    d = tempfile.mkdtemp()
    with open(os.path.join(d, "genesis.json"), "w") as f:
        json.dump({"config": config, "difficulty": "0x0", "gasLimit": hex(36_000_000),
                   "baseFeePerGas": hex(10**9), "alloc": alloc}, f)
    subprocess.run([geth, "init", "--datadir", os.path.join(d, "data"), os.path.join(d, "genesis.json")],
                   check=True, capture_output=True)
    port = 8645
    g = subprocess.Popen([geth, "--dev", "--datadir", os.path.join(d, "data"), "--http", "--http.port", str(port),
                          "--http.api", "eth,debug,net,web3", "--dev.gaslimit", "36000000", "--verbosity", "1"],
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    for _ in range(100):
        try:
            return g, Node(f"http://127.0.0.1:{port}", DEV_KEY), at
        except OSError:
            time.sleep(0.2)
    raise RuntimeError("geth did not start")
