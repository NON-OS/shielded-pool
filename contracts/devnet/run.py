#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The devnet of the pool: one command, from a clean clone.

    python3 contracts/devnet/run.py            a fresh local chain
    NOX_FORK_RPC=<mainnet rpc> python3 contracts/devnet/run.py
                                               the same, then again on a
                                               fork of mainnet, read only

It builds the wallet driver, starts anvil on 127.0.0.1, deploys the 18
transactions of the mainnet plan (contracts/script/plan.py: the same creation
code, constructor arguments and order), checks every deployed code against
the plan, stakes, and runs every flow and every refusal with real proofs
through the deployed verifier. On the fork the tokens are the USDC, USDT,
DAI and WETH of mainnet. Then, on a second node, it rehearses the deploy
package of the owner (contracts/deploy): deploy.py, its --verify, and
first_use.py. It prints every transaction with its gas and exits nonzero on
any surprise. Nothing is sent to a public chain: a fork reads
mainnet through the RPC and every transaction goes to the local node.

Needs anvil (Foundry 1.10.1), the pinned Vyper and the test tools
(contracts/src/compiler.lock, contracts/test/requirements.txt), and cargo."""

import argparse
import os
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
sys.path.insert(0, HERE)

import chain as chain_mod  # noqa: E402
import far  # noqa: E402
import flows  # noqa: E402
import refusals  # noqa: E402
import rollout  # noqa: E402
from world import World  # noqa: E402


def driver():
    subprocess.run(["cargo", "build", "--release", "--locked", "--example", "devnet"], cwd=ROOT, check=True)
    return os.path.join(ROOT, "target", "release", "examples", "devnet")


def run(binary, anvil, fork):
    where = "a fork of mainnet, read only" if fork else "a fresh local chain"
    print(f"\n== devnet on {where} ==", flush=True)
    chain, world, start = chain_mod.spawn(anvil, fork), None, time.time()
    try:
        head = int(chain.rpc("eth_blockNumber"), 16)
        print(f"  anvil on {chain.url}, chain id {chain.chain_id}, block {head:,}")
        world = World(chain, binary)
        for step in (flows.payments, flows.deposits_and_sends, flows.withdrawals, far.far_side,
                     refusals.proofs, refusals.calls, refusals.reentry, flows.fees_and_recovery):
            print(f"-- {step.__doc__.strip().splitlines()[0] if step.__doc__ else step.__name__}", flush=True)
            step(world)
        count = world.audit()
        sent = [t for t in chain.txs if t[2] == 1]
        print(f"== done in {time.time() - start:.0f} s: {len(sent)} transactions accepted, "
              f"{len(chain.txs) - len(sent)} refused as expected, count {count:,}, every balance exact ==")
    finally:
        if world:
            world.driver.stop()
        chain.stop()


def owner(anvil, fork):
    """The deploy package of the owner, rehearsed on a node of its own: the
    deployment from an address with no key, the checks of a finished
    deployment, and the first deposit and withdrawal."""
    print(f"\n== the deploy package, rehearsed on {'a fork of mainnet, read only' if fork else 'a fresh local chain'} ==",
          flush=True)
    chain, package = chain_mod.spawn(anvil, fork), os.path.join(HERE, "..", "deploy")
    try:
        rollout.entry_point(chain)
        who, receiver = chain.account("owner").address, chain.account("owner, fees").address
        with tempfile.TemporaryDirectory() as tmp:
            at = ["--rpc", chain.url, "--state", os.path.join(tmp, "deployment.json")]
            for script, more in (("deploy.py", ["--deployer", who, "--fee-receiver", receiver]),
                                 ("deploy.py", ["--verify"]), ("first_use.py", ["--as", who])):
                if subprocess.run([sys.executable, os.path.join(package, script), *at, *more]).returncode:
                    raise chain_mod.Surprise(f"{script} {' '.join(more)} failed in the rehearsal")
    finally:
        chain.stop()


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("--anvil", default=os.environ.get("NOX_ANVIL"))
    a.add_argument("--fork", default=os.environ.get("NOX_FORK_RPC"), help="a mainnet RPC to fork, read only")
    a.add_argument("--fork-only", action="store_true", help="skip the fresh local chain")
    args = a.parse_args()
    binary = driver()
    try:
        if args.fork_only and not args.fork:
            raise chain_mod.Surprise("--fork-only needs --fork or NOX_FORK_RPC")
        for fork in ([] if args.fork_only else [None]) + ([args.fork] if args.fork else []):
            run(binary, args.anvil, fork)
            owner(args.anvil, fork)
    except (chain_mod.Surprise, chain_mod.RpcError) as e:
        print(f"\nSURPRISE: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
