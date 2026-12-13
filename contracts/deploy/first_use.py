#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The first use of a deployed pool, by its owner: one small deposit and one
withdrawal, with real proofs. See MAINNET.md.

    first_use.py --rpc http://127.0.0.1:8545 --as 0x...            a rehearsal on a local anvil
    first_use.py --rpc URL --keystore FILE --max-fee-gwei G --mainnet
    first_use.py ... --asset NOX --units 1000000000                 the same with a token

It reads the pool from the state file of deploy.py (--state), checks the
code hash of the pool, and sends three transactions from the account:

  1. `pay`: a deposit of ETH with no proof to a fresh wallet. The amount is
     the withdrawal (--units, default 1,000,000 units: 0.001 ETH) and the
     relay that covers the most the withdrawal operation can cost at the
     fee cap. The pool takes no fee.
  2. `settle`: a transfer that moves the payment from the queue into the
     tree.
  3. `handleOps`: the withdrawal, as an ERC-4337 operation the account
     hands to the EntryPoint itself. No bundler and no relayer.

With --send UNITS the run also pays privately: after the insert the
first wallet pays UNITS to a second fresh wallet inside the pool, with its
change back to itself; the second wallet withdraws what it received to
--send-to (default the account) and the first withdraws its change to --to.
Every withdrawal is then a `settle` the account sends. The transfer is
checked from its log: no amount in or out and no counterparty, so the
chain shows no sender, receiver or amount; the asset it moved is public.

With --asset a token (NOX, or the address of one) the deposit is an
`approve` of exactly the amount and then the `pay`, and the withdrawal is
a `settle` the account sends itself: the relay of an operation is always
ETH, which a token note cannot pay, so no operation is used. --units then
counts units of the token in the pool (for NOX, 10^9 base units each).

After each it reads the chain and stops on any difference: the commitment
the pool queued, the count, the amount the recipient received to the base
unit, and a wallet that holds nothing at the end. The secret of the wallet is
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
from wallets import OP, TRANSFER, Driver, DriverError, Sync  # noqa: E402

ETH = "0x" + "00" * 20
NAMES = {"ETH": ETH, "NOX": "0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA"}
UNIT = 10**9
OP_GAS = 5_000_000 + 100_000 + 2_500_000  # core/src/account/mod.rs, Gas::withdrawal
USER_OP_EVENT = keccak(b"UserOperationEvent(bytes32,address,address,uint256,bool,uint256,uint256)")


def secret_pair():
    return [secrets.randbits(63) for _ in range(4)], "0x" + secrets.token_bytes(32).hex()


def wallet(path):
    """The secrets of the wallets of this run: read from their file, or made
    now. The second wallet is used only by --send."""
    if not os.path.exists(path):
        (sk, seed), (sk_b, seed_b) = secret_pair(), secret_pair()
        made = {"sk": sk, "seed": seed, "sk_b": sk_b, "seed_b": seed_b, "step": 0}
        with open(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), "w") as f:
            json.dump(made, f)
    with open(path) as f:
        return json.load(f)


def step(path, w, n):
    w["step"] = n
    with open(path, "w") as f:
        json.dump(w, f)


def asset_of(text):
    """The asset named: ETH, NOX or the 0x address of a token."""
    named = NAMES.get(text.upper(), text)
    return ETH if named == ETH else to_checksum_address(named)


def unit_of(node, pool, token):
    """Base units of `token` in one unit of the pool: the figure the pool
    stored on its first deposit of it, or else the one it will store
    (`unit_for` in core/src/pool.rs)."""
    stored = node.read(pool, "unit_of(address)", [token])
    if stored:
        return stored
    decimals = node.read(token, "decimals()", (), ["uint8"])
    if decimals > 36:
        raise Refused(f"{token} has {decimals} decimals; the pool takes at most 36")
    return 10 ** (decimals - 9) if decimals >= 12 else 1_000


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
    asset = asset_of(args.asset)
    token = asset != ETH
    caps = node.fees()
    unit = unit_of(node, pool, asset) if token else UNIT
    relay = 0 if token else -(-OP_GAS * caps["maxFeePerGas"] // UNIT)
    if args.send is not None and not 0 < args.send < args.units + relay:
        raise Refused("--send is a part of the deposit: above zero and below it")
    units = args.units + relay
    cost = units * unit
    name = args.asset.upper() if args.asset.upper() in NAMES else asset
    decimals = node.read(asset, "decimals()", (), ["uint8"]) if token else 18
    shown = lambda base: f"{base / 10 ** decimals:.9f} {name}"
    secret = args.state + ".first_use_wallet"
    w = wallet(secret)
    print(f"== first use of the pool {pool} on {where} ==")
    print(f"  account    {who.address}, balance {node.balance(who.address) / 1e18:.6f} ETH")
    if token:
        held = node.read(asset, "balanceOf(address)", [who.address])
        print(f"             and {shown(held)} ({unit:,} base units a unit of the pool)")
        if held < cost and w["step"] < 1:
            raise Refused(f"the account holds {held:,} base units of {name}; the deposit needs {cost:,}")
    print(f"  deposit    {units:,} units of {name} ({shown(cost)})")
    if args.send is not None:
        send_to = to_checksum_address(args.send_to) if args.send_to else who.address
        print(f"  private    {args.send:,} units to a second fresh wallet, which withdraws them to {send_to}")
        print(f"  change     {units - args.send:,} units withdrawn to {to}; every withdrawal a settle, no relay")
    elif token:
        print(f"  withdrawal {args.units:,} units to {to}, by a settle the account sends: no relay")
    else:
        print(f"  withdrawal {args.units:,} units to {to}; relay {relay:,} units, the most the operation can cost "
              f"at {caps['maxFeePerGas'] / GWEI:g} gwei")
    if args.mainnet:
        sends = (1 if token else 0) + (5 if args.send is not None else 3)
        live.confirm(f"use {pool}", f"This sends up to {sends} transactions from {who.address} to {where} and "
                     f"deposits {shown(cost)}.")
    d = driver()
    try:
        d.ask("pool", chain_id=node.chain_id, address=pool)
        mine = d.ask("wallet", name="owner", sk=w["sk"], seed=w["seed"])["address"]
        other = d.ask("wallet", name="b", sk=w["sk_b"], seed=w["seed_b"])["address"]
        start = min(v["block"] for v in s["sent"].values() if "block" in v)
        sync = Sync(node, pool, ep, d, start, args.log_blocks)
        sync.pull()
        read = lambda sig, a=(), out=("uint256",): node.read(pool, sig, a, out)
        if w["step"] < 1:
            made, index = d.ask("pay", to=mine, asset=asset, units=units), read("tail()")
            if token:
                approve(node, who, asset, pool, cost)
            before = node.read(asset, "balanceOf(address)", [pool]) if token else None
            node.send("pay: deposit to the wallet", who, pool, bytes.fromhex(made["call"][2:]), 0 if token else cost)
            if read("queued(uint256)", [index], ["bytes32"]) != bytes.fromhex(made["cm"][2:]):
                raise Surprise("the pool queued another commitment than the wallet computed")
            if token and node.read(asset, "balanceOf(address)", [pool]) - before != cost:
                raise Surprise(f"the pool did not receive exactly {cost:,} base units of {name}")
            step(secret, w, 1)
        sync.pull()
        if w["step"] < 2:
            count = read("count()")
            ins = d.ask("transfer", name="owner", asset=asset, action="insert", relay=0, tip=0, speed="private",
                        payee=who.address)
            node.send(f"settle: insert the payment ({ins['proof_bytes']:,}-byte proof, proved in "
                      f"{ins['prove_ms'] / 1000:.1f} s)", who, pool, bytes.fromhex(ins["settle"][2:]))
            if read("count()") != count + 1:
                raise Surprise("the insert did not move the count")
            step(secret, w, 2)
        sync.pull()
        if args.send is not None:
            private(node, d, sync, who, pool, asset, unit, other, (args.send, units - args.send),
                    (send_to, to), secret, w)
        elif w["step"] < 3:
            if token:
                withdraw_token(node, d, who, to, pool, asset, args.units, unit)
            else:
                withdraw(node, d, who, to, pool, ep, args.units, caps)
            step(secret, w, 3)
        sync.pull()
        root = read("root(uint256)", [read("count()")], ["bytes32"])
        for name in ("owner", "b") if args.send is not None else ("owner",):
            v = d.ask("view", name=name)
            if v["unspent"] or v["queued"] or bytes.fromhex(v["root"][2:]) != root:
                raise Surprise(f"the wallet {name} does not end empty on the root of the pool: {v}")
        done = "deposit, insert, private payment and both withdrawals" if args.send is not None else \
            "deposit, insert and withdrawal"
        print(f"\n  FIRST USE DONE: {done} accepted; the wallets hold nothing; count {v['count']:,}")
        os.remove(secret)
    finally:
        d.stop()


def approve(node, who, token, pool, cost):
    """An approval of exactly `cost` to the pool, read back before the pay."""
    data = sel("approve(address,uint256)") + encode(["address", "uint256"], [pool, cost])
    node.send(f"approve: the pool may take {cost:,} base units", who, token, data)
    if node.read(token, "allowance(address,address)", [who.address, pool]) != cost:
        raise Surprise("the allowance of the pool is not the amount approved")


def private(node, d, sync, who, pool, asset, unit, other, amounts, recipients, secret, w):
    """The private payment from the first wallet to the second, then the
    withdrawal of each, each step kept in the secret file."""
    sent, change = amounts
    if w["step"] < 3:
        pay = d.ask("transfer", name="owner", asset=asset, action="send", to=other, units=sent, relay=0, tip=0,
                    speed="private", payee=who.address)
        r = node.send(f"settle: pay the second wallet privately ({pay['proof_bytes']:,}-byte proof, proved in "
                      f"{pay['prove_ms'] / 1000:.1f} s)", who, pool, bytes.fromhex(pay["settle"][2:]))
        seen(r, pool, asset)
        step(secret, w, 3)
    sync.pull()
    if w["step"] < 4:
        withdraw_token(node, d, who, recipients[0], pool, asset, sent, unit, "b")
        step(secret, w, 4)
    sync.pull()
    if w["step"] < 5:
        withdraw_token(node, d, who, recipients[1], pool, asset, change, unit, "owner")
        step(secret, w, 5)


def seen(receipt, pool, asset):
    """What the chain shows of a private payment: one Transfer log whose
    record moves nothing in or out and names no counterparty."""
    logs = [x for x in receipt["logs"] if x["address"].lower() == pool.lower()]
    if len(logs) != 1 or bytes.fromhex(logs[0]["topics"][0][2:]) != TRANSFER:
        raise Surprise(f"the payment left {len(logs)} logs of the pool, not one Transfer")
    record, idx = decode(["bytes", "uint256[]"], bytes.fromhex(logs[0]["data"][2:]))
    moved = int.from_bytes(record[236:244], "big"), int.from_bytes(record[244:252], "big")
    if moved != (0, 0) or record[252:272] != bytes(20) or record[216:236] != bytes.fromhex(asset[2:]):
        raise Surprise("the record of the payment names an amount or a counterparty")
    print(f"           seen on chain: one Transfer log, index {int(logs[0]['topics'][1], 16):,}, with "
          f"{len(record):,} bytes of record (nullifiers, commitments, sealed notes), the asset, amount in 0, "
          f"amount out 0, no counterparty; {len(idx)} queued payments inserted")


def withdraw_token(node, d, who, to, pool, token, units, unit, name="owner"):
    """A withdrawal by a settle the account sends, and the recipient paid to
    the base unit."""
    wd = d.ask("transfer", name=name, asset=token, action="withdraw", to=to, units=units, relay=0, tip=0,
               speed="private", payee=who.address)
    held = lambda: node.read(token, "balanceOf(address)", [to]) if token != ETH else node.balance(to)
    before = held()
    r = node.send(f"settle: withdraw ({wd['proof_bytes']:,}-byte proof, proved in {wd['prove_ms'] / 1000:.1f} s)",
              who, pool, bytes.fromhex(wd["settle"][2:]))
    got = held() - before + (node.cost(r) if token == ETH and to == who.address else 0)
    if got != units * unit:
        raise Surprise(f"the recipient received {got:,} base units, expected {units * unit:,}")
    print(f"           paid out {got:,} base units: the withdrawal whole")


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
    want = units * UNIT + op["relay"] * UNIT - missing
    got = node.balance(to) - before
    if to == who.address:
        got += node.cost(r) - paid
    if not ok or got != want:
        raise Surprise(f"the recipient received {got:,} wei, expected {want:,}")
    print(f"           paid out {want:,} wei: the withdrawal whole, and the relay the prefund did not take; "
          f"the EntryPoint paid {paid:,} wei for the gas")


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("--rpc", required=True)
    a.add_argument("--mainnet", action="store_true", help="send to Ethereum mainnet, after the typed phrase")
    a.add_argument("--keystore", help="the encrypted keystore of the account (with --mainnet)")
    a.add_argument("--as", dest="as_", help="the address of the account (a rehearsal on a local anvil)")
    a.add_argument("--state", default="deployment.json", help="the state file of deploy.py")
    a.add_argument("--asset", default="ETH", help="ETH, NOX or the 0x address of a token (default ETH)")
    a.add_argument("--units", type=int, default=1_000_000,
                   help="the withdrawal, in units of the pool: 10^9 wei for ETH; for a token see unit_of")
    a.add_argument("--send", type=int, help="also pay this many units privately to a second fresh wallet")
    a.add_argument("--send-to", help="where the second wallet withdraws to (default: the account)")
    a.add_argument("--log-blocks", type=int, help="the most blocks one eth_getLogs asks for (default: all)")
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
