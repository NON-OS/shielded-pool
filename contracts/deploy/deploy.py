#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The deployment of the pool, sent by its owner. See MAINNET.md.

    deploy.py --rpc http://127.0.0.1:8545 --deployer 0x...
        a rehearsal on a local anvil (a fork of mainnet), with no key
    deploy.py --rpc URL --keystore FILE --max-fee-gwei G --mainnet
        the deployment to Ethereum mainnet, after the phrase is typed
    deploy.py --rpc URL --verify
        the checks of a finished deployment, reading only

It sends the 20 transactions of contracts/script/plan.py from the deployer
at consecutive nonces, then the one-time EntryPoint stake of 1 ETH. Before
anything is sent it rebuilds the Yul verifier from source, compares the
creation code of all 20 contracts with hashes.json, plans and dry-runs the
deployment on a local EVM, and prints every address, the expected gas and
the cost at the fee cap. After each transaction it compares the code at the
planned address with the plan, and at the end it runs the checks of
`self_check` and verifies the pinned proof through the deployed verifier.

The state of a run is kept in a file (--state, deployment.json): the chain,
the deployer and its first nonce. Run again with the same
file, the script goes on where the chain is: what is deployed is checked and
skipped, what is pending is waited for. It refuses every chain but a local
anvil and, with --mainnet and the typed phrase, Ethereum mainnet."""

import argparse
import json
import os
import subprocess
import sys

from eth_utils import to_checksum_address

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hashes  # noqa: E402
import live  # noqa: E402
from live import GWEI, Refused  # noqa: E402

from chain import RpcError, Surprise  # noqa: E402  (contracts/devnet, on the path by live)
import rollout  # noqa: E402

planner = hashes.planner
GAS = os.path.join(HERE, "gas.json")
BUILD = os.path.join(HERE, "..", "verifier", "yul", "build.py")
STAKE = 10**18


def preflight():
    """The tree builds the committed code, or nothing goes on."""
    if subprocess.run([sys.executable, BUILD, "--check"]).returncode:
        raise Refused("contracts/verifier/yul/build.py --check failed: the Yul verifier is not its source")
    bad = hashes.differences()
    if bad:
        raise Refused("this tree does not build the code of hashes.json:\n  " + "\n  ".join(bad))
    print("  the Yul verifier rebuilds from source; 20 creation codes equal hashes.json")


def state(args, node, who):
    """The configuration of this deployment: read from the state file, or begun now."""
    if who is not None and node.code(who):
        raise Refused("the deployer has code (an EIP-7702 delegation): anyone could move its nonce and take a "
                      "planned address; deploy from an account with no code")
    if os.path.exists(args.state):
        with open(args.state) as f:
            s = json.load(f)
        same = s["chain_id"] == node.chain_id and (who is None or s["deployer"].lower() == who.lower())
        if not same:
            raise Refused(f"{args.state} holds another deployment (chain or deployer); name another --state")
        return s
    if args.verify:
        raise Refused("--verify needs the state file of a deployment")
    if node.nonce(who, "pending") != node.nonce(who):
        raise Refused("the deployer has a pending transaction; wait for it")
    return {"chain_id": node.chain_id, "deployer": to_checksum_address(who), "nonce": node.nonce(who), "sent": {}}


def expected():
    """The measured gas of each transaction (gas.json); empty before the first rehearsal writes it."""
    if not os.path.exists(GAS):
        return {}
    with open(GAS) as f:
        return json.load(f)["gas"]


def summary(node, s, p, where, stake):
    gas, caps = expected(), node.fees()
    cap, tip, base = caps["maxFeePerGas"], caps["maxPriorityFeePerGas"], node.base_fee()
    print(f"\n  chain      {where}, block {int(node.rpc('eth_blockNumber'), 16):,}")
    print(f"  deployer   {s['deployer']}, first nonce {s['nonce']}, balance {node.balance(s['deployer']) / 1e18:.6f} ETH")
    print("  fee        none: the pool takes no fee and names no receiver")
    print(f"  EntryPoint {p['entry_point']}, code hash {p['entry_point_codehash']}\n")
    for tx in p["transactions"]:
        c = p["contracts"][tx["name"]]
        print(f"  {tx['nonce']:>6}  {tx['name']:14s} {c['address']}  {gas.get(tx['name'], 0):>10,} gas")
    total = sum(gas.get(t["name"], 0) for t in p["transactions"]) + (gas.get("stake", 0) if stake else 0)
    need = total * 11 // 10 * cap + (STAKE if stake else 0)
    print(f"\n  expected   {total:,} gas in {len(p['transactions']) + bool(stake)} transactions"
          f"{', and the stake of 1 ETH' if stake else ''}")
    print(f"  fee cap    {cap / GWEI:g} gwei: at most {total * cap / 1e18:.6f} ETH of gas at the expected gas")
    print(f"  now        base fee {base / GWEI:g} gwei, priority fee {tip / GWEI:g} gwei: "
          f"{total * min(cap, base + tip) / 1e18:.6f} ETH at this price")
    if base > cap:
        print("  NOTE       the fee cap is under the base fee: transactions will wait until it falls")
    print(f"  pool       {p['pool']}")
    return need


def entry_point(node, p):
    from eth_utils import keccak
    if keccak(node.code(p["entry_point"])) != planner.ENTRY_POINT_CODEHASH:
        raise Refused("the EntryPoint v0.7 is not on this chain with its pinned code (a rehearsal runs on a fork of mainnet)")


def deploy_one(node, who, s, p, tx, args):
    """One planned transaction: skipped when the chain holds it, waited for
    when it is pending, sent otherwise; then its code against the plan."""
    name, c, gas = tx["name"], p["contracts"][tx["name"]], expected().get(tx["name"])
    at, data, mined = node.nonce(who.address), bytes.fromhex(tx["data"][2:]), None
    if at < tx["nonce"]:
        raise Refused(f"{name}: the deployer is at nonce {at}, before the planned {tx['nonce']}")
    if at == tx["nonce"]:
        if node.nonce(who.address, "pending") > at and not args.replace:
            print(f"  pending  {name}: waiting", flush=True)
            node.mined(who.address, at)
        else:
            est = node.estimate(who.address, None, data)
            if gas is None and not args.write_gas:
                raise Refused("gas.json holds no measured gas; a rehearsal with --write-gas records it")
            gas = gas or est
            if abs(est - gas) * 20 > gas and not args.accept_gas:
                raise Refused(f"{name}: the node estimates {est:,} gas, the measured figure is {gas:,}. Read "
                              "MAINNET.md (gas) before going on with --accept-gas.")
            limit = min(max(est, gas) * 6 // 5, live.TX_GAS_CAP)
            s["sent"][name] = {"nonce": tx["nonce"], "address": c["address"]}
            r = node.send(f"deploy {name}", who, None, data, gas=limit, nonce=tx["nonce"])
            mined = int(r["blockNumber"], 16)
            s["sent"][name].update(hash=r["transactionHash"], block=mined, gas=int(r["gasUsed"], 16))
            save(args.state, s)
    else:
        print(f"  have     {name} at {c['address']}")
    # Read at the block of the receipt: a node one block behind it answers
    # with no code, which is not a wrong deployment.
    if node.code_at(c["address"], mined) != bytes.fromhex(c["code"][2:]):
        raise Refused(f"{name}: the code at {c['address']} is not the planned code. Stop: this deployment "
                      "cannot be finished from this nonce; nothing further is sent.")


def staked(node, p):
    """The pool holds at least 1 ETH of stake, none of it set to be withdrawn:
    anyone may add to the stake, so more is not refused, and a re-run never
    sends it twice."""
    info = node.read(p["entry_point"], "getDepositInfo(address)", [p["pool"]], ["(uint256,bool,uint112,uint32,uint48)"])
    return info[1] and info[2] >= STAKE and info[4] == 0


def verify(node, s, p, stake, fresh):
    """The checks after deployment; True when every one holds. Right after it
    sends, the pool must be fresh; a later check (`--verify`) reads a pool
    anyone may have used since, so it does not ask that."""
    rollout.check(node, p, fresh=fresh)
    if stake and not staked(node, p):
        raise Refused("the pool is not staked with at least 1 ETH at the EntryPoint")
    print(f"  stake: {'at least 1 ETH at the EntryPoint' if staked(node, p) else 'not sent (--no-stake)'}")
    s.update(pool=p["pool"], entry=p["entry"], verifier=p["verifier"], poseidon=p["poseidon"],
             entry_point=p["entry_point"], verified_at_block=int(node.rpc("eth_blockNumber"), 16),
             codehash={n: c["codehash"] for n, c in p["contracts"].items()})
    print(f"\n  DEPLOYED AND CHECKED: the pool is {p['pool']}")


def save(path, s):
    with open(path + ".tmp", "w") as f:
        json.dump(s, f, indent=1)
        f.write("\n")
    os.replace(path + ".tmp", path)


def run(args):
    fee = None if args.max_fee_gwei is None else int(args.max_fee_gwei * GWEI)
    node = live.Node(args.rpc, fee, None if args.priority_gwei is None else int(args.priority_gwei * GWEI), args.wait)
    if args.verify:
        preflight()
        s = state(args, node, None)
        p = planner.plan(s)
        verify(node, s, p, not args.no_stake, fresh=False)
        return
    where = live.guard(node, args.mainnet)
    if args.mainnet and fee is None:
        raise Refused("--mainnet needs --max-fee-gwei, the most a unit of gas may cost")
    print(f"== deployment to {where} ==")
    preflight()
    who = live.signer(node, args.mainnet, args.keystore, args.deployer and to_checksum_address(args.deployer))
    s = state(args, node, who.address)
    p = planner.plan(s)
    bad = hashes.differences(p)
    if bad or len(p["transactions"]) != 20:
        raise Refused("the plan is not the committed code:\n  " + "\n  ".join(bad))
    entry_point(node, p)
    need = summary(node, s, p, where, not args.no_stake)
    left = [t for t in p["transactions"] if node.nonce(who.address) <= t["nonce"]]
    if len(left) == 20 and node.balance(who.address) < need:
        raise Refused(f"the deployer holds less than {need / 1e18:.6f} ETH: the expected gas and a tenth at the fee "
                      "cap, and the stake")
    if args.mainnet:
        live.confirm(f"deploy {p['pool']}", f"This sends {len(left)} deployment transactions from {who.address} "
                     f"to {where}. They cannot be undone, and the pool has no owner to fix it after.")
    save(args.state, s)
    for tx in p["transactions"]:
        deploy_one(node, who, s, p, tx, args)
    if not args.no_stake and not staked(node, p):
        step = p["after"][0]
        r = node.send("stake, 1 ETH to the EntryPoint", who, step["to"], bytes.fromhex(step["data"][2:]), step["value"])
        s["sent"]["stake"] = {"hash": r["transactionHash"], "block": int(r["blockNumber"], 16), "gas": int(r["gasUsed"], 16)}
    verify(node, s, p, not args.no_stake, fresh="pool" not in s)
    save(args.state, s)
    used = sum(v["gas"] for v in s["sent"].values() if "gas" in v)
    print(f"  {len(s['sent'])} transactions, {used:,} gas; the state is in {args.state}")
    if args.write_gas:
        if not node.local or args.mainnet:
            raise Refused("--write-gas records a rehearsal on a local anvil")
        with open(GAS, "w") as f:
            json.dump({"measured": "anvil 1.10.1, --hardfork osaka, on 127.0.0.1; contracts/deploy/deploy.py "
                       "--write-gas", "gas": {k: v["gas"] for k, v in s["sent"].items()}}, f, indent=1)
            f.write("\n")


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("--rpc", required=True)
    a.add_argument("--mainnet", action="store_true", help="send to Ethereum mainnet, after the typed phrase")
    a.add_argument("--keystore", help="the encrypted keystore of the deployer (with --mainnet)")
    a.add_argument("--deployer", help="the address of the deployer (a rehearsal on a local anvil)")
    a.add_argument("--max-fee-gwei", type=float, help="the cap on the fee of a unit of gas")
    a.add_argument("--priority-gwei", type=float, help="the priority fee (default: what the node suggests, under the cap)")
    a.add_argument("--state", default="deployment.json")
    a.add_argument("--no-stake", action="store_true", help="leave the EntryPoint stake to another account")
    a.add_argument("--verify", action="store_true", help="check a finished deployment; sends nothing")
    a.add_argument("--replace", action="store_true", help="send a pending transaction again, at the fee caps given")
    a.add_argument("--accept-gas", action="store_true", help="go on where the estimate is not the measured gas")
    a.add_argument("--write-gas", action="store_true", help="record the gas of this rehearsal in gas.json")
    a.add_argument("--wait", type=int, default=1800, help="seconds to wait for a transaction (default 1800)")
    args = a.parse_args()
    try:
        run(args)
    except (Surprise, RpcError, planner.PlanError) as e:
        print(f"\nSTOPPED: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
