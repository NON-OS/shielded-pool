# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The devnet as one object: the node, the deployed pool, the public
accounts, the wallets, and the checks made after every step.

After each step the run checks, to the base unit, that for every asset the
pool holds exactly the notes of the wallets (those in the tree and those
still queued, as each wallet read them from the chain), plus the accrued
fees, plus what it owes in credits; and that every wallet rebuilt the root
the pool holds."""

import os

from eth_abi import decode, encode
from eth_utils import keccak, to_checksum_address

import assets
import rollout
from chain import Surprise, calldata, sel
from wallets import OP, PAYS, PERMIT, PHRASES, Driver, Sync

ETH = assets.ETH
PEOPLE = ("deployer", "alice", "bob", "carol", "submitter", "holder", "attacker")
WALLETS = ("alice", "bob", "carol", "dana")
# The limits of a withdrawal operation (core/src/account/mod.rs, Gas::withdrawal).
OP_GAS = 5_000_000 + 100_000 + 2_500_000


def gross(units, unit):
    """What a payment or deposit of `units` costs: the amount and 0.3%."""
    return units * unit * 10030 // 10000


def net(units, unit):
    """What a withdrawal of `units` pays: the amount less 0.3%."""
    return units * unit * 9970 // 10000


class World:
    def __init__(self, chain, driver_binary):
        self.chain = chain
        self.who = {name: chain.account(name) for name in PEOPLE}
        self.receiver = self.fresh("fee receiver")
        self.plan = rollout.deploy(chain, self.who["deployer"], self.receiver)
        rollout.check(chain, self.plan)
        rollout.stake(chain, self.who["holder"], self.plan)
        self.pool, self.ep = self.plan["pool"], self.plan["entry_point"]
        self.tokens = assets.tokens(chain, self.who["deployer"])
        self.driver = Driver(driver_binary)
        self.driver.ask("pool", chain_id=chain.chain_id, address=self.pool)
        self.address = {}
        for name in WALLETS:
            if name in PHRASES:
                made = self.driver.ask("wallet", name=name, phrase=PHRASES[name])
            else:  # a raw spend key, so the far spend can write its own witness
                made = self.driver.ask("wallet", name=name, sk=[11, 12, 13, 14], seed="0x" + "07" * 32)
            self.address[name] = made["address"]
        start = int(chain.rpc("eth_blockNumber"), 16)
        self.sync = Sync(chain, self.pool, self.ep, self.driver, start)
        self.owed = {}  # (account, asset) -> base units the pool has credited
        self.outside = set()  # assets whose notes no devnet wallet holds

    def fresh(self, label):
        """An account nobody holds the key of; unused on the forked chain."""
        at = to_checksum_address(keccak(b"NOX devnet recipient: " + label.encode())[12:])
        if self.chain.balance(at) or self.chain.code(at):
            raise Surprise(f"the recipient {label} is in use on the forked chain")
        return at

    def unit(self, asset):
        if asset == ETH:
            return 10**9
        return next(t.unit for t in self.tokens.values() if t.address.lower() == asset.lower())

    def holds(self, asset, who=None):
        who = who or self.pool
        if asset == ETH:
            return self.chain.balance(who)
        return self.chain.read(asset, "balanceOf(address)", [who])

    def view(self, name):
        return self.driver.ask("view", name=name)

    def notes(self, name):
        """The units of each asset a wallet holds, in the tree and queued."""
        v, out = self.view(name), {}
        for n in v["unspent"] + v["queued"]:
            out[n["asset"]] = out.get(n["asset"], 0) + n["value"]
        return out

    def has(self, name, asset, units):
        got = self.notes(name).get(asset.lower(), 0)
        if got != units:
            raise Surprise(f"{name} holds {got:,} units of {asset}, expected {units:,}")

    def audit(self):
        """Syncs the wallets from the chain, then checks every asset and every root."""
        self.sync.pull()
        count = self.chain.read(self.pool, "count()")
        root = self.chain.read(self.pool, "root(uint256)", [count], ["bytes32"])
        totals = {}
        for name in WALLETS:
            v = self.view(name)
            if v["count"] != count or bytes.fromhex(v["root"][2:]) != root:
                raise Surprise(f"{name} rebuilt count {v['count']} and root {v['root']}, the pool holds {count}, 0x{root.hex()}")
            for asset, units in self.notes(name).items():
                totals[asset] = totals.get(asset, 0) + units
        for asset in [ETH] + sorted({t.address for t in self.tokens.values()}):
            if asset in self.outside:
                continue
            fees = self.chain.read(self.pool, "fees(address)", [asset])
            owed = sum(v for (_, a), v in self.owed.items() if a == asset)
            want = totals.get(asset.lower(), 0) * self.unit(asset) + fees + owed
            if self.holds(asset) != want:
                raise Surprise(f"the pool holds {self.holds(asset):,} of {asset}; notes, fees and credits come to {want:,}")
        return count

    def pay(self, what, payer, to, asset, units, permit=False, value=None):
        """A `pay` from the public account `payer` to the wallet `to`; its
        queue index. The payer is charged the amount and 0.3%, exactly."""
        made = self.driver.ask("pay", to=self.address[to], asset=asset, units=units)
        data = bytes.fromhex(made["call"][2:])
        cost = gross(units, self.unit(asset))
        acct, token = self.who[payer], None
        if asset != ETH:
            token = next(t for t in self.tokens.values() if t.address.lower() == asset.lower())
            token.give(acct, cost)
            if permit:
                args = list(decode(PAYS[data[:4]], data[4:])) + [token.permit(acct, self.pool, cost, 2**40)]
                data = calldata(f"pay(address,uint256,uint256[4],bytes,{PERMIT})", args)
            else:
                token.approve(acct, self.pool, cost)
        before = (self.holds(asset, acct.address), self.holds(asset), self.chain.read(self.pool, "fees(address)", [asset]))
        index = self.chain.read(self.pool, "tail()")
        r = self.chain.send(what, acct, self.pool, data, cost if asset == ETH and value is None else value or 0)
        spent = before[0] - self.holds(asset, acct.address) - (self.chain.cost(r) if asset == ETH else 0)
        if spent != cost or self.holds(asset) - before[1] != cost:
            raise Surprise(f"{what}: charged {spent:,}, the pool received {self.holds(asset) - before[1]:,}, expected {cost:,}")
        if self.chain.read(self.pool, "fees(address)", [asset]) - before[2] != cost - units * self.unit(asset):
            raise Surprise(f"{what}: the fee is not 0.3%")
        if self.chain.read(self.pool, "queued(uint256)", [index], ["bytes32"]) != bytes.fromhex(made["cm"][2:]):
            raise Surprise(f"{what}: the pool queued another commitment than the wallet computed")
        if asset != ETH and self.chain.read(self.pool, "unit_of(address)", [asset]) != self.unit(asset):
            raise Surprise(f"{what}: the unit of {asset} is not {self.unit(asset)}")
        self.audit()
        return index

    def prove(self, name, asset, action, relay=0, tip=0, payee=None, speed="private", **more):
        """One transfer of a wallet, proved by the driver for this pool."""
        fields = {"name": name, "asset": asset, "action": action, "relay": relay, "tip": tip, "speed": speed,
                  "payee": payee or "0x" + "00" * 20, **more}
        return self.driver.ask("transfer", **fields)

    def settle(self, what, sender, proved, value=0, expect_count=None):
        """Sends a proved transfer as `settle`; the receipt."""
        count = self.chain.read(self.pool, "count()")
        r = self.chain.send(f"{what} ({proved['proof_bytes']:,}-byte proof)", self.who[sender], self.pool,
                            bytes.fromhex(proved["settle"][2:]), value)
        if self.chain.read(self.pool, "count()") != count + 1:
            raise Surprise(f"{what}: the count did not move")
        return r

    def handle_ops(self, what, proved, expect=1, want=None):
        """Sends the operation of a proved withdrawal to the EntryPoint, from
        the holder: no bundler and no relayer."""
        op = proved["op"]
        packed = (op["sender"], int(op["nonce"], 16), b"", bytes.fromhex(op["call_data"][2:]),
                  bytes.fromhex(op["account_gas_limits"][2:]), op["pre_verification_gas"],
                  bytes.fromhex(op["gas_fees"][2:]), b"", bytes.fromhex(op["signature"][2:]))
        holder = self.who["holder"]
        data = sel(f"handleOps({OP}[],address)") + encode([f"{OP}[]", "address"], [[packed], holder.address])
        if expect == 0:
            return self.chain.refused(what, holder, self.ep, data, want)
        if bytes.fromhex(op["handle_ops"][2:]) != data:
            raise Surprise(f"{what}: the handleOps call of the wallet core is not the encoding of the operation")
        return self.chain.send(f"{what} ({proved['proof_bytes']:,}-byte proof)", holder, self.ep, data)

    def refuse(self, what, sender, data, want, value=0, to=None):
        """A call the pool must refuse as `want`, leaving its count, queue and balance as they were."""
        state = lambda: (self.chain.read(self.pool, "count()"), self.chain.read(self.pool, "tail()"), self.holds(ETH))
        before = state()
        self.chain.refused(what, self.who[sender], to or self.pool, data, want, value)
        if state() != before:
            raise Surprise(f"{what}: a refused call changed the pool")
