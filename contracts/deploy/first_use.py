#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The first use of a deployed pool, by its owner: one small deposit and one
withdrawal, with real proofs. See MAINNET.md.

    first_use.py --rpc http://127.0.0.1:8545 --as 0x...            a rehearsal on a local anvil
    first_use.py --rpc URL --keystore FILE --max-fee-gwei G --mainnet

It reads the pool from the state file of deploy.py (--state), checks the
code hash of the pool, and sends three transactions from the account:

  1. `pay`: a deposit of ETH with no proof to a fresh wallet. The amount is
     the withdrawal (--units, default 1,000,000 units: 0.001 ETH) and the
     relay that covers the most the withdrawal operation can cost at the
     fee cap, plus the fee of 0.3%.
  2. `settle`: a transfer that moves the payment from the queue into the
     tree.
  3. `handleOps`: the withdrawal, as an ERC-4337 operation the account
     hands to the EntryPoint itself. No bundler and no relayer.

After each it reads the chain and stops on any difference: the commitment
the pool queued, the count, the amount the recipient received to the wei,
and a wallet that holds nothing at the end. The secret of the wallet is
kept in a file beside the state file until the run is finished, so a run
that stops is finished by running the command again."""

import argparse
import json
import os
import secrets
import subprocess
import sys

from eth_abi import decode, encode
from eth_utils import keccak, to_checksum_address

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
sys.path.insert(0, HERE)
import live  # noqa: E402
from live import GWEI, Refused  # noqa: E402
from chain import RpcError, Surprise, sel  # noqa: E402
from wallets import OP, Driver, DriverError, Sync  # noqa: E402

ETH = "0x" + "00" * 20
UNIT = 10**9
OP_GAS = 5_000_000 + 100_000 + 2_500_000  # core/src/account/mod.rs, Gas::withdrawal
USER_OP_EVENT = keccak(b"UserOperationEvent(bytes32,address,address,uint256,bool,uint256,uint256)")


def wallet(path):
    """The secret of the wallet of this run: read from its file, or made now."""
    if not os.path.exists(path):
        made = {"sk": [secrets.randbits(63) for _ in range(4)], "seed": "0x" + secrets.token_bytes(32).hex(), "step": 0}
        with open(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), "w") as f:
            json.dump(made, f)
    with open(path) as f:
        return json.load(f)


def step(path, w, n):
    w["step"] = n
    with open(path, "w") as f:
        json.dump(w, f)


def driver():
    subprocess.run(["cargo", "build", "--release", "--locked", "--example", "devnet"], cwd=ROOT, check=True)
    return Driver(os.path.join(ROOT, "target", "release", "examples", "devnet"))


def run(args):
    fee = None if args.max_fee_gwei is None else int(args.max_fee_gwei * GWEI)
    node = live.Node(args.rpc, fee, None if args.priority_gwei is None else int(args.priority_gwei * GWEI), args.wait)
    where = live.guard(node, args.mainnet)
    if args.mainnet and fee is None:
        raise Refused("--mainnet needs --max-fee-gwei, the most a unit of gas may cost")
    with open(args.state) as f:
        s = json.load(f)
    pool, ep = s.get("pool"), s.get("entry_point")
    if not pool or s["chain_id"] != node.chain_id:
        raise Refused(f"{args.state} is not a finished deployment on this chain; run deploy.py --verify first")
    if "0x" + keccak(node.code(pool)).hex() != s["codehash"]["ShieldedPool"]:
        raise Refused("the code at the pool address is not the deployed code")
    who = live.signer(node, args.mainnet, args.keystore, args.as_ and to_checksum_address(args.as_))
    to = to_checksum_address(args.to) if args.to else who.address
    caps = node.fees()
    relay = -(-OP_GAS * caps["maxFeePerGas"] // UNIT)
    units = args.units + relay
    cost = units * UNIT * 10030 // 10000
    secret = args.state + ".first_use_wallet"
    w = wallet(secret)
    print(f"== first use of the pool {pool} on {where} ==")
    print(f"  account    {who.address}, balance {node.balance(who.address) / 1e18:.6f} ETH")
    print(f"  deposit    {units:,} units of ETH ({cost / 1e18:.9f} ETH with the fee of 0.3%)")
    print(f"  withdrawal {args.units:,} units to {to}; relay {relay:,} units, the most the operation can cost "
          f"at {caps['maxFeePerGas'] / GWEI:g} gwei")
    if args.mainnet:
        live.confirm(f"use {pool}", f"This sends up to 3 transactions from {who.address} to {where} and deposits "
                     f"{cost / 1e18:.9f} ETH.")
    d = driver()
    try:
        d.ask("pool", chain_id=node.chain_id, address=pool)
        mine = d.ask("wallet", name="owner", sk=w["sk"], seed=w["seed"])["address"]
        sync = Sync(node, pool, ep, d, min(v["block"] for v in s["sent"].values() if "block" in v))
        sync.pull()
        read = lambda sig, a=(), out=("uint256",): node.read(pool, sig, a, out)
        if w["step"] < 1:
            made, index = d.ask("pay", to=mine, asset=ETH, units=units), read("tail()")
            node.send("pay: deposit to the wallet", who, pool, bytes.fromhex(made["call"][2:]), cost)
            if read("queued(uint256)", [index], ["bytes32"]) != bytes.fromhex(made["cm"][2:]):
                raise Surprise("the pool queued another commitment than the wallet computed")
            step(secret, w, 1)
        sync.pull()
        if w["step"] < 2:
            count = read("count()")
            ins = d.ask("transfer", name="owner", asset=ETH, action="insert", relay=0, tip=0, speed="private",
                        payee=who.address)
            node.send(f"settle: insert the payment ({ins['proof_bytes']:,}-byte proof, proved in "
                      f"{ins['prove_ms'] / 1000:.1f} s)", who, pool, bytes.fromhex(ins["settle"][2:]))
            if read("count()") != count + 1:
                raise Surprise("the insert did not move the count")
            step(secret, w, 2)
        sync.pull()
        if w["step"] < 3:
            withdraw(node, d, who, to, pool, ep, args.units, caps)
            step(secret, w, 3)
        sync.pull()
        v = d.ask("view", name="owner")
        root = read("root(uint256)", [read("count()")], ["bytes32"])
        if v["unspent"] or v["queued"] or bytes.fromhex(v["root"][2:]) != root:
            raise Surprise(f"the wallet does not end empty on the root of the pool: {v}")
        print(f"\n  FIRST USE DONE: deposit, insert and withdrawal accepted; the wallet holds nothing; count {v['count']:,}")
        os.remove(secret)
    finally:
        d.stop()


def withdraw(node, d, who, to, pool, ep, units, caps):
    """The withdrawal through the EntryPoint, and the recipient paid to the wei."""
    wd = d.ask("transfer", name="owner", asset=ETH, action="withdraw", to=to, units=units, relay=0, tip=0,
               speed="private", payee=ETH,
               op={"max_fee": caps["maxFeePerGas"], "max_priority_fee": caps["maxPriorityFeePerGas"],
                   "sender": who.address})
    op = wd["op"]
    packed = (op["sender"], int(op["nonce"], 16), b"", bytes.fromhex(op["call_data"][2:]),
              bytes.fromhex(op["account_gas_limits"][2:]), op["pre_verification_gas"],
              bytes.fromhex(op["gas_fees"][2:]), b"", bytes.fromhex(op["signature"][2:]))
    data = sel(f"handleOps({OP}[],address)") + encode([f"{OP}[]", "address"], [[packed], who.address])
    if bytes.fromhex(op["handle_ops"][2:]) != data:
        raise Surprise("the handleOps call of the wallet core is not the encoding of the operation")
    missing = max(0, OP_GAS * caps["maxFeePerGas"] - node.read(ep, "balanceOf(address)", [pool]))
    before = node.balance(to)
    r = node.send(f"handleOps: withdraw, no relayer ({wd['proof_bytes']:,}-byte proof, proved in "
                  f"{wd['prove_ms'] / 1000:.1f} s)", who, ep, data)
    event = next(x for x in r["logs"] if bytes.fromhex(x["topics"][0][2:]) == USER_OP_EVENT)
    _, ok, paid, _ = decode(["uint256", "bool", "uint256", "uint256"], bytes.fromhex(event["data"][2:]))
    want = units * UNIT * 9970 // 10000 + op["relay"] * UNIT - missing
    got = node.balance(to) - before
    if to == who.address:
        got += node.cost(r) - paid
    if not ok or got != want:
        raise Surprise(f"the recipient received {got:,} wei, expected {want:,}")
    print(f"           paid out {want:,} wei: the withdrawal less 0.3%, and the relay the prefund did not take; "
          f"the EntryPoint paid {paid:,} wei for the gas")


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("--rpc", required=True)
    a.add_argument("--mainnet", action="store_true", help="send to Ethereum mainnet, after the typed phrase")
    a.add_argument("--keystore", help="the encrypted keystore of the account (with --mainnet)")
    a.add_argument("--as", dest="as_", help="the address of the account (a rehearsal on a local anvil)")
    a.add_argument("--state", default="deployment.json", help="the state file of deploy.py")
    a.add_argument("--units", type=int, default=1_000_000, help="the withdrawal, in units of 10^9 wei")
    a.add_argument("--to", help="the recipient of the withdrawal (default: the account)")
    a.add_argument("--max-fee-gwei", type=float)
    a.add_argument("--priority-gwei", type=float, help="the priority fee (default: what the node suggests)")
    a.add_argument("--wait", type=int, default=1800)
    args = a.parse_args()
    try:
        run(args)
    except (Surprise, RpcError, DriverError) as e:
        print(f"\nSTOPPED: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
