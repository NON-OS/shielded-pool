# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The deployment of the devnet: the mainnet plan, sent to the local node.

`contracts/script/plan.py` plans the 20 transactions the deployer sends on
mainnet: the creation code, the constructor arguments and the order. This
module compares the creation code of each with the committed hashes
(contracts/deploy/hashes.json), sends exactly those 20, from the deployer at
its planned nonces, to the local node, then checks what the chain holds
against the plan: every
address, every runtime code, the code hashes the pool pins, the pinned proof
through the deployed verifier, and the root of the empty tree. The one-time
EntryPoint stake follows, from another account.

On a fresh local chain the EntryPoint v0.7 does not exist, so its mainnet
runtime code (contracts/test/vectors/entrypoint_v07) is placed at its
address first; a fork of mainnet already holds it, and the plan refuses any
other code there."""

import json
import os
import sys

from eth_utils import keccak, to_checksum_address

from chain import Surprise, calldata

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "deploy"))
import hashes  # noqa: E402  (contracts/deploy: the committed creation code hashes)

planner = hashes.planner

PIN = os.path.join(HERE, "..", "test", "vectors", "t2_pin")
VERIFY = "verify(bytes,uint256[80])"


def entry_point(chain):
    """The EntryPoint v0.7 at its address: placed on a fresh chain, checked on a fork."""
    at = planner.ENTRY_POINT
    if not chain.fork:
        chain.rpc("anvil_setCode", at, open(planner.ENTRY_POINT_CODE).read().strip())
    if keccak(chain.code(at)) != planner.ENTRY_POINT_CODEHASH:
        raise Surprise("the EntryPoint code is not the pinned v0.7 code")
    return at


def deploy(chain, deployer):
    """Sends the planned deployment; the plan, with the gas of each transaction."""
    entry_point(chain)
    nonce = int(chain.rpc("eth_getTransactionCount", deployer.address, "latest"), 16)
    p = planner.plan({"chain_id": chain.chain_id, "deployer": deployer.address, "nonce": nonce})
    if len(p["transactions"]) != 20:
        raise Surprise(f"the plan holds {len(p['transactions'])} transactions, not 20")
    bad = hashes.differences(p)
    if bad:
        raise Surprise("the devnet would not deploy the committed creation code: " + "; ".join(bad))
    print("  the 20 creation codes are those of contracts/deploy/hashes.json")
    total = 0
    for tx in p["transactions"]:
        if int(chain.rpc("eth_getTransactionCount", deployer.address, "latest"), 16) != tx["nonce"]:
            raise Surprise(f"{tx['name']}: the deployer is not at the planned nonce")
        r = chain.send(f"deploy {tx['name']}", deployer, None, bytes.fromhex(tx["data"][2:]))
        want = p["contracts"][tx["name"]]["address"]
        if to_checksum_address(r["contractAddress"]) != want:
            raise Surprise(f"{tx['name']} is at {r['contractAddress']}, planned at {want}")
        total += int(r["gasUsed"], 16)
    print(f"  deployment: 20 transactions, {total:,} gas")
    p["gas"] = total
    return p


def check(chain, p, fresh=True):
    """What the chain holds, against the plan and the pins; with `fresh`,
    also that no transfer has settled yet. Anyone may use the pool once it is
    deployed, and its code is checked here by hash, so a later check of a
    deployment does not ask for a fresh pool."""
    if not planner.self_check(p, chain.code):
        raise Surprise("a deployed code differs from the plan")
    for name, c in p["contracts"].items():
        if "0x" + keccak(chain.code(c["address"])).hex() != c["codehash"]:
            raise Surprise(f"{name}: code hash differs from the plan")
    pool = p["pool"]
    pins = {"VERIFIER()": p["verifier"], "POSEIDON()": p["poseidon"], "ENTRY_POINT()": p["entry_point"]}
    for getter, want in pins.items():
        got = chain.read(pool, getter, out=["address"])
        if to_checksum_address(got) != to_checksum_address(want):
            raise Surprise(f"the pool holds {got} as {getter}, the plan {want}")
    if fresh and chain.read(pool, "count()") != 0:
        raise Surprise("the pool is not a fresh pool")
    words = [int(x) for x in json.load(open(os.path.join(PIN, "words.json")))["words"]]
    proof = open(os.path.join(PIN, "proof.bin"), "rb").read()
    if not chain.read(p["entry"], VERIFY, [proof, words], ["bool"]):
        raise Surprise("the deployed verifier does not accept the pinned proof")
    words[46] += 1
    if chain.why(pool, p["entry"], calldata(VERIFY, [proof, words])) is None:
        raise Surprise("the deployed verifier accepts the pinned proof under a changed word")
    print(f"  self check: {len(p['transactions'])} codes equal the plan; the pinned proof ({len(proof):,} bytes) verifies on chain")


def stake(chain, anyone, p):
    """The one-time EntryPoint stake of the pool, 1 ETH, from any account."""
    step = p["after"][0]
    chain.send("stake, 1 ETH to the EntryPoint", anyone, step["to"], bytes.fromhex(step["data"][2:]), step["value"])
    info = chain.read(p["entry_point"], "getDepositInfo(address)", [p["pool"]],
                      ["(uint256,bool,uint112,uint32,uint48)"])
    deposit, staked, amount, delay, withdraw_time = info
    if not staked or amount != 10**18 or withdraw_time != 0:
        raise Surprise(f"the pool is not staked with 1 ETH: {info}")
    print(f"  stake: 1 ETH, unstake delay {delay:,} s, never unlocked (no unlock call exists in the pool)")
