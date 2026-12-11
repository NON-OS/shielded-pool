#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The deployment of the pool, its verifier and its Poseidon2, planned for
the deployer to send.

Run by the deployer only. This tool prints; it never signs, sends or
deploys, and holds no key. From a configuration:

  {"chain_id": 1, "deployer": "0x...", "nonce": 7, "fee_receiver": "0x..."}

it plans 18 unsigned transactions from the deployer at consecutive nonces:
the 14 Yul verifier parts and the Yul verifier holding their 15 predicted
addresses, from the solc 0.8.28 creation code of
contracts/verifier/yul/t1_yul.json (reproduced by its build.py --check);
the entry (contracts/verifier/entry.vy, compiled with the pinned vyper)
taking the verifier and the 15 part addresses, which it refuses unless every
one holds exactly the code of that build; the Poseidon2 runtime
(contracts/src/poseidon2) behind a 12-byte constructor that returns it
unchanged; then the pool holding the entry address and the hash of its
exact code, the Poseidon2's address and code hash, the fee receiver, and
the ERC-4337 EntryPoint v0.7's address and code hash. It predicts every
address and every runtime code (that of a Yul contract by running its creation
code on a scratch local EVM), then dry-runs all 18 on a local EVM, so a
constructor that would refuse is caught and every deployed code is compared
with the plan before anything is sent. `self_check(plan, code_at)` checks a
deployed code of a deployment, contract by contract, against the plan. The plan also
prints, under "after", the one step that follows deployment and is not
planned as a deployer transaction: a one-time stake of 1 ETH, by
`stake()`, which the pool can never unlock. Usage:
  plan.py CONFIG.json > PLAN.json"""

import json
import os
import subprocess
import sys

import boa
import rlp
from eth_abi import encode
from eth_utils import keccak, to_checksum_address

SRC = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "src")
YUL = os.path.join(SRC, "..", "verifier", "yul", "t1_yul.json")
ENTRY = os.path.join(SRC, "..", "verifier", "entry.vy")


class PlanError(ValueError):
    pass


# The settings every deployed Vyper contract is compiled with, given to the
# pinned compiler by name so that no default decides a byte of the code.
VYPER_SETTINGS = ["--evm-version", "prague", "-O", "gas"]


def compiled(path, fmt):
    cmd = [sys.executable, "-m", "vyper", *VYPER_SETTINGS, "-p", os.path.dirname(path), "-f", fmt, path]
    return bytes.fromhex(subprocess.run(cmd, capture_output=True, text=True, check=True).stdout.strip().removeprefix("0x"))


def address_at(deployer, nonce):
    return to_checksum_address(keccak(rlp.encode([bytes.fromhex(deployer[2:]), nonce]))[12:])


def _bytes(hexstr, n, what):
    b = bytes.fromhex(hexstr.removeprefix("0x"))
    if len(b) != n:
        raise PlanError(f"{what} must be {n} bytes")
    return b


def check(cfg):
    """The configuration, refused where it could not be what it claims."""
    for k in ("deployer", "fee_receiver"):
        _bytes(cfg[k], 20, k)
    if not any(_bytes(cfg["fee_receiver"], 20, "fee_receiver")):
        raise PlanError("fee_receiver is the zero address")
    if not isinstance(cfg["nonce"], int) or cfg["nonce"] < 0:
        raise PlanError("nonce must be a non-negative integer")


# The canonical EntryPoint v0.7 and the keccak256 of its mainnet runtime code
# (contracts/test/vectors/entrypoint_v07, read with eth_getCode).
ENTRY_POINT = "0x0000000071727De22E5E9d8BAf0edAc6f37da032"
ENTRY_POINT_CODEHASH = bytes.fromhex("8db5ff695839d655407cc8490bb7a5d82337a86a6b39c3f0258aa6c3b582fc58")
ENTRY_POINT_CODE = os.path.join(SRC, "..", "test", "vectors", "entrypoint_v07", "runtime.hex")
STAKE_WEI = 10**18
# The Poseidon2 runtime and its keccak256 (contracts/src/poseidon2/README.md).
POSEIDON_RUNTIME = os.path.join(SRC, "poseidon2", "runtime.hex")
POSEIDON_CODEHASH = bytes.fromhex("8448c55df8272940a050d80b4b7b1d72f951a41bf48e699a657cbeff2bd70cc1")


def poseidon_runtime():
    code = bytes.fromhex(open(POSEIDON_RUNTIME).read().strip().removeprefix("0x"))
    if keccak(code) != POSEIDON_CODEHASH:
        raise PlanError("the Poseidon2 runtime does not match its pinned hash")
    return code


def returning(runtime):
    """Initcode that deploys `runtime` unchanged: PUSH2 len, DUP1, PUSH1 12,
    PUSH1 0, CODECOPY, PUSH1 0, RETURN, then the runtime."""
    return bytes.fromhex("61") + len(runtime).to_bytes(2, "big") + bytes.fromhex("80600c6000396000f3") + runtime


def word(addr):
    return bytes(12) + bytes.fromhex(addr[2:])


def yul_runtime(initcode):
    """The runtime code `initcode` deploys, run on a scratch local EVM."""
    with boa.env.anchor():
        addr, _ = boa.env.deploy_code(bytecode=initcode)
        return boa.env.get_code(addr)


def plan(cfg):
    check(cfg)
    me, n0 = to_checksum_address(cfg["deployer"]), cfg["nonce"]
    receiver = to_checksum_address(cfg["fee_receiver"])
    txs, contracts = [], {}

    def add(name, initcode, runtime):
        nonce = n0 + len(txs)
        addr = address_at(me, nonce)
        txs.append({"name": name, "from": me, "nonce": nonce, "to": None, "value": 0, "data": "0x" + initcode.hex()})
        contracts[name] = {"address": addr, "code": "0x" + runtime.hex(), "codehash": "0x" + keccak(runtime).hex()}
        return addr

    with open(YUL) as f:
        yul = json.load(f)
    made = {}
    for name, code in yul["parts"].items():
        initcode = bytes.fromhex(code)
        made[name] = add(name, initcode, yul_runtime(initcode))
    parts = [made[n] for n in yul["order"]]
    initcode = bytes.fromhex(yul["verifier"]) + encode(["address[15]"], [parts])
    verifier = add("T1VerifierYul", initcode, yul_runtime(initcode))
    entry = add("entry", compiled(ENTRY, "bytecode") + encode(["address", "address[15]"], [verifier, parts]),
                compiled(ENTRY, "bytecode_runtime") + word(verifier))
    ehash = bytes.fromhex(contracts["entry"]["codehash"][2:])
    code = poseidon_runtime()
    poseidon = add("Poseidon2", returning(code), code)
    # The immutables of the pool, in the order the compiler lays them out:
    # those of each module (exits, check), then those of the pool itself.
    pool = os.path.join(SRC, "ShieldedPool.vy")
    add("ShieldedPool", compiled(pool, "bytecode") + encode(
        ["address", "bytes32", "address", "bytes32", "address", "address", "bytes32"],
        [entry, ehash, poseidon, POSEIDON_CODEHASH, receiver, ENTRY_POINT, ENTRY_POINT_CODEHASH]),
        compiled(pool, "bytecode_runtime") + word(receiver) + word(verifier) + word(poseidon) + word(ENTRY_POINT))
    out = {"chain_id": cfg["chain_id"], "transactions": txs, "contracts": contracts,
           "pool": contracts["ShieldedPool"]["address"], "entry": entry, "entry_codehash": "0x" + ehash.hex(),
           "verifier": verifier, "yul_parts": parts, "poseidon": poseidon,
           "poseidon_codehash": "0x" + POSEIDON_CODEHASH.hex(), "fee_receiver": receiver,
           "entry_point": ENTRY_POINT, "entry_point_codehash": "0x" + ENTRY_POINT_CODEHASH.hex()}
    out["after"] = [{"name": "stake", "from": "any account, once", "to": out["pool"], "value": STAKE_WEI,
                     "data": "0x" + keccak(b"stake()")[:4].hex(),
                     "why": "1 ETH EntryPoint stake for the pool as an ERC-4337 account; never unlockable"}]
    dry_run(out)
    return out


def dry_run(out):
    """Every transaction on a local EVM, in order, from the deployer at its
    nonce: what the chain runs, nothing sent."""
    with boa.env.anchor():
        code = bytes.fromhex(open(ENTRY_POINT_CODE).read().strip()[2:])
        if keccak(code) != ENTRY_POINT_CODEHASH:
            raise PlanError("the EntryPoint code vector does not match its pinned hash")
        boa.env.set_code(ENTRY_POINT, code)
        for tx in out["transactions"]:
            boa.env.evm.vm.state.set_nonce(bytes.fromhex(tx["from"][2:]), tx["nonce"])
            addr, computation = boa.env.deploy(sender=tx["from"], bytecode=bytes.fromhex(tx["data"][2:]))
            if computation.is_error:
                raise PlanError(f"{tx['name']}: the constructor refuses this configuration in the dry run")
            if to_checksum_address(str(addr)) != out["contracts"][tx["name"]]["address"]:
                raise PlanError(f"{tx['name']}: the dry run deployed at an unexpected address")
        if not self_check(out, boa.env.get_code):
            raise PlanError("the dry run's code differs from the plan's")


def self_check(p, code_at):
    """True when every planned address holds exactly its planned code,
    immutables included; `code_at(address)` reads a chain's code."""
    return all(code_at(c["address"]) == bytes.fromhex(c["code"][2:]) for c in p["contracts"].values())


if __name__ == "__main__":
    with open(sys.argv[1]) as f:
        json.dump(plan(json.load(f)), sys.stdout, indent=1)
        print()
