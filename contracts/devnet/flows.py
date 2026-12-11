# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The flows of the devnet, each a real transaction with a real proof.

Payments with no proof in ETH and in every token; a deposit by proof; an
insert with cover notes; private sends in ETH and in a 6-decimal token,
submitted by a third account for the relay; withdrawals through the
EntryPoint with no relayer, in ETH and in a token; withdrawals by `settle`;
the fees sent to their receiver; and a wallet restored from its phrase.
Amounts are in units: 10^9 wei for ETH, the unit of each token for a token."""

from chain import Surprise, calldata
from world import ETH, OP_GAS, gross, net

E = 10**9  # units in one ETH, and in one whole 18-decimal token


def payments(w):
    """Nine payments with no proof, from three public accounts to four wallets."""
    t = w.tokens
    w.pay("pay 2 ETH to alice", "alice", "alice", ETH, 2 * E)
    w.pay(f"pay 1.5 {t['six'].name} to alice", "alice", "alice", t["six"].address, 1500)
    w.pay(f"pay 2 {t['eighteen'].name} to alice", "alice", "alice", t["eighteen"].address, 2 * E)
    w.pay(f"pay 2.5 {t['mute'].name} to alice (transferFrom returns nothing)", "alice", "alice", t["mute"].address, 2500)
    w.pay("pay 0.06 ETH to dana", "carol", "dana", ETH, 60_000_000)
    w.pay("pay 0.03 ETH to carol", "carol", "carol", ETH, 30_000_000)
    w.pay("pay 0.02 ETH to carol", "carol", "carol", ETH, 20_000_000)
    w.pay(f"pay 700 units of {t['permit'].name} to bob, by EIP-2612 permit", "bob", "bob", t["permit"].address, 700,
          permit=True)
    if "wrapped" in t:
        w.pay("pay 0.01 WETH to carol", "carol", "carol", t["wrapped"].address, 10_000_000)
    w.has("alice", ETH, 2 * E)
    w.has("alice", t["six"].address, 1500)
    w.has("alice", t["mute"].address, 2500)
    w.has("bob", t["permit"].address, 700)
    w.has("dana", ETH, 60_000_000)


def deposits_and_sends(w):
    """A deposit by proof, an insert under cover notes, and private sends in ETH and a token."""
    t, alice, sub = w.tokens, w.who["alice"].address, w.who["submitter"].address
    # Transfer 0: a deposit by proof, which inserts the four payments of alice.
    dep = w.prove("alice", ETH, "deposit", units=E // 2, **{"from": alice}, payee=alice)
    if dep["idx"] != [0, 1, 2, 3]:
        raise Surprise(f"the deposit inserts {dep['idx']}, not the four payments of alice")
    data = bytes.fromhex(dep["settle"][2:])
    w.refuse("deposit priced at the unit of a 6-decimal token", "alice", data, "value", gross(E // 2, 1000))
    w.refuse("deposit sent by an account that is not its counterparty", "attacker", data, "depositor", gross(E // 2, E))
    w.settle("deposit 0.5 ETH by proof, inserting 4 payments", "alice", dep, gross(E // 2, E))
    w.audit()
    w.has("alice", ETH, 2 * E + E // 2)
    # Transfer 1: bob inserts his payment with three payments of others as cover.
    ins = w.prove("bob", ETH, "insert", payee=w.who["bob"].address)
    if ins["idx"] != [4, 5, 6, 7]:
        raise Surprise(f"the insert names {ins['idx']}, not the payment of bob under three cover notes")
    w.settle("insert the payment of bob with 3 cover notes", "bob", ins)
    w.audit()
    # Transfer 2: a private send, submitted by a third account for the relay and tip.
    relay, tip = 2_000_000, 500_000
    send = w.prove("alice", ETH, "send", to=w.address["bob"], units=E, relay=relay, tip=tip, payee=sub)
    before = w.chain.balance(sub)
    r = w.settle("private send of 1 ETH, alice to bob, by a third account", "submitter", send)
    if w.chain.balance(sub) - before != (relay + tip) * E - w.chain.cost(r):
        raise Surprise("the submitter was not paid the relay and the tip")
    w.audit()
    w.has("bob", ETH, E)
    w.has("alice", ETH, 2 * E + E // 2 - E - relay - tip)
    w.oldest = w.driver.ask("save", name="dana")["count"]  # the tree after three transfers, for the far side of the ring
    # Transfer 3: a private send of a 6-decimal token, its relay paid from an ETH note.
    six = t["six"].address
    send = w.prove("alice", six, "send", to=w.address["bob"], units=500, relay=1_000_000, payee=sub)
    w.settle(f"private send of 0.5 {t['six'].name}, alice to bob", "submitter", send)
    w.audit()
    # On a fork the permit token is the 6-decimal token: bob holds that payment too.
    w.has("bob", six, 500 + (700 if t["permit"] is t["six"] else 0))
    w.has("alice", six, 1000)
    # Transfer 4: a token deposit by proof, of the token that returns nothing.
    mute = t["mute"]
    cost = gross(1000, mute.unit)
    mute.give(w.who["alice"], cost)
    mute.approve(w.who["alice"], w.pool, cost)
    dep = w.prove("alice", mute.address, "deposit", units=1000, **{"from": alice}, payee=alice)
    before = mute.balance(alice)
    w.settle(f"deposit 1 {mute.name} by proof", "alice", dep)
    if before - mute.balance(alice) != cost:
        raise Surprise(f"the {mute.name} deposit did not cost {cost}")
    w.audit()
    w.has("alice", mute.address, 3500)


def op_withdrawal(w, what, asset, units, label, first=None):
    """A withdrawal of bob through the EntryPoint; the recipient and the ETH
    it is owed past the payout: the relay the prefund did not take. `first`
    is called with the proved operation before it is sent."""
    out, fees = w.fresh(label), w.chain.fees()
    proved = w.prove("bob", asset, "withdraw", to=out, units=units,
                     op={"max_fee": fees["maxFeePerGas"], "max_priority_fee": fees["maxPriorityFeePerGas"],
                         "sender": w.who["holder"].address})
    if first:
        first(proved)
    deposit = w.chain.read(w.ep, "balanceOf(address)", [w.pool])
    missing = max(0, OP_GAS * fees["maxFeePerGas"] - deposit)
    holder, before = w.who["holder"].address, w.chain.balance(w.who["holder"].address)
    r = w.handle_ops(what, proved)
    left = proved["op"]["relay"] * E - missing
    paid = w.chain.balance(holder) - before + w.chain.cost(r)
    after = w.chain.read(w.ep, "balanceOf(address)", [w.pool])
    if paid <= 0 or deposit + missing - after != paid:
        raise Surprise(f"{what}: the EntryPoint paid the sender {paid:,} wei and kept {after:,}")
    print(f"           the note paid the gas: relay {proved['op']['relay'] * E:,} wei, prefund {missing:,}, "
          f"{left:,} back to the recipient, {paid:,} to the account that sent handleOps")
    return out, left, proved


def withdrawals(w):
    """Withdrawals through the EntryPoint with no relayer, and by settle, in ETH and three tokens."""
    t = w.tokens
    # Transfer 5: ETH through the EntryPoint; the payout and the relay left over arrive together.
    out, left, _ = op_withdrawal(w, "withdraw 0.25 ETH through handleOps, no relayer", ETH, E // 4, "bob, ETH")
    if w.chain.balance(out) != net(E // 4, E) + left:
        raise Surprise(f"the recipient holds {w.chain.balance(out):,} wei, expected {net(E // 4, E) + left:,}")
    w.audit()
    # Transfer 6: a token through the EntryPoint; the relay left over is an ETH credit anyone sends on.
    six = t["six"]
    out, left, proved = op_withdrawal(w, f"withdraw 0.3 {six.name} through handleOps", six.address, 300, "bob, token")
    if six.balance(out) != net(300, six.unit) or w.chain.read(w.pool, "owed(address,address)", [out, ETH]) != left:
        raise Surprise("the token withdrawal paid the wrong amount or credited the wrong relay")
    w.owed[(out, ETH)] = left
    w.audit()
    w.chain.send("claim the relay left over, for the recipient, from any account", w.who["attacker"], w.pool,
                 calldata("claim(address,address)", [out, ETH]))
    del w.owed[(out, ETH)]
    if w.chain.balance(out) != left:
        raise Surprise("the claim did not pay the relay left over")
    w.handle_ops("the same operation again", proved, expect=0, want="AA23 reverted: stale")
    w.audit()
    # Transfer 7: an 18-decimal token by settle, sent by its owner.
    big = t["eighteen"]
    out = w.fresh("alice, eighteen")
    wd = w.prove("alice", big.address, "withdraw", to=out, units=E // 2, payee=w.who["alice"].address)
    w.settle(f"withdraw 0.5 {big.name} by settle", "alice", wd)
    if big.balance(out) != net(E // 2, big.unit):
        raise Surprise(f"the {big.name} withdrawal paid {big.balance(out):,}")
    w.audit()
    # Transfer 8: the token that returns nothing, by settle, through a third account.
    mute = t["mute"]
    out = w.fresh("alice, mute")
    wd = w.prove("alice", mute.address, "withdraw", to=out, units=1200, relay=1_000_000, payee=w.who["submitter"].address)
    w.settle(f"withdraw 1.2 {mute.name} by settle (transfer returns nothing)", "submitter", wd)
    if mute.balance(out) != net(1200, mute.unit):
        raise Surprise(f"the {mute.name} withdrawal paid {mute.balance(out):,}")
    w.audit()
    w.has("alice", mute.address, 2300)


def fees_and_recovery(w):
    """The fees of every asset sent to their receiver, and a wallet restored from its phrase."""
    names = {x.address: x.name for x in w.tokens.values()}
    for asset in [ETH] + sorted(names):
        accrued = w.chain.read(w.pool, "fees(address)", [asset])
        before = w.holds(asset, w.receiver)
        w.chain.send(f"send the fees in {names.get(asset, 'ETH')} to the receiver, from any account", w.who["attacker"],
                     w.pool, calldata("send_fees(address)", [asset]))
        if w.holds(asset, w.receiver) - before != accrued - 1 or w.chain.read(w.pool, "fees(address)", [asset]) != 1:
            raise Surprise(f"the fees in {asset} did not reach the receiver")
    w.audit()
    # A wallet restored from the phrase alone reads the same history and holds the same notes.
    from wallets import PHRASES
    w.driver.ask("wallet", name="alice restored", phrase=PHRASES["alice"])
    if w.view("alice restored") != w.view("alice"):
        raise Surprise("the wallet restored from the phrase differs from the wallet that lived the history")
    print("  ok       a wallet restored from its phrase holds the same notes and the same history")
