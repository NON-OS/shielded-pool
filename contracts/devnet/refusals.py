# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Every refusal path, each tried as a real transaction against the deployed pool.

Each call is first asked of the node with eth_call, for the reason the pool
gives, then sent: it must be mined, revert, and leave the count, the queue
and the balance of the pool as they were. A forged proof is a true proof
with one bit flipped, and the true proof is settled right after, so the
flip is the only difference."""

import os

from eth_abi import decode, encode

import assets
from chain import Surprise, calldata, sel
from flows import E, op_withdrawal
from wallets import OP, PAYS
from world import ETH, gross, net

SETTLE = "settle(bytes,bytes,address,uint256[])"
PAY = "pay(address,uint256,uint256[4],bytes)"
P = 2**64 - 2**32 + 1  # the Goldilocks prime
# Where the proof starts in the verifier calldata: the selector, the offset
# word, the 80 public words and the length word.
PROOF_AT = 4 + 32 * 82


def flip(data, at):
    return data[:at] + bytes([data[at] ^ 1]) + data[at + 1:]


def proofs(w):
    """Forged proofs, changed words, a replay and a second spend, around one true transfer."""
    sub, bob = w.who["submitter"].address, w.address["bob"]
    w.driver.ask("save", name="alice")
    send = w.prove("alice", ETH, "send", to=bob, units=10_000_000, relay=1_000_000, payee=sub)
    record, call, idx = bytes.fromhex(send["record"][2:]), bytes.fromhex(send["call"][2:]), send["idx"]
    settle = lambda rec, c, i: calldata(SETTLE, [rec, c, sub, i])  # noqa: E731
    w.refuse("a proof with one bit flipped", "submitter", settle(record, flip(call, PROOF_AT + 1000), idx), "proof")
    w.refuse("a proof cut short by a word", "submitter", settle(record, call[:-32], idx), "shape")
    w.refuse("a true proof with one public word changed", "submitter", settle(record, flip(call, 4 + 32 * 47 + 31), idx),
             "words")
    richer = record[:200] + (int.from_bytes(record[200:208], "big") + 1).to_bytes(8, "big") + record[208:]
    w.refuse("a true proof under a record that pays the submitter more", "submitter", settle(richer, call, idx), "words")
    thief = calldata(SETTLE, [record, call, w.who["attacker"].address, idx])
    w.refuse("a true proof sent by another account for the relay", "attacker", thief, "words")
    w.refuse("a transfer naming a queue index nobody paid", "submitter", settle(record, call, [999_999]), "queue")
    w.settle("private send of 0.01 ETH, after the ring has turned over", "submitter", send)
    w.audit()
    w.refuse("the settled transfer sent again", "submitter", settle(record, call, idx), "stale")
    twice = w.prove("alice", ETH, "send", to=bob, units=10_000_000, relay=1_000_000, payee=sub, stale=True, idx=[])
    again = bytes.fromhex(twice["record"][2:])
    if again[40:72] != record[40:72] or again[:4] == record[:4]:
        raise Surprise("the second spend does not spend the same note at the new count")
    w.refuse("a second spend of the same note, with a true proof", "submitter", bytes.fromhex(twice["settle"][2:]), "spent")

    def forged(proved):
        op = dict(proved["op"])
        sig = bytes.fromhex(op["signature"][2:])
        # The signature is abi.encode(record, call, idx): the call starts at 1,696.
        op["signature"] = "0x" + flip(sig, 1696 + PROOF_AT + 1000).hex()
        w.handle_ops("a withdrawal operation with one bit of its proof flipped", {**proved, "op": op}, expect=0,
                     want="AA24 signature error")
        direct = calldata(f"validateUserOp({OP},bytes32,uint256)", [
            (op["sender"], int(op["nonce"], 16), b"", bytes.fromhex(op["call_data"][2:]),
             bytes.fromhex(op["account_gas_limits"][2:]), op["pre_verification_gas"],
             bytes.fromhex(op["gas_fees"][2:]), b"", sig), bytes(32), 0])
        w.refuse("the validation of a true operation called by an account that is not the EntryPoint", "attacker",
                 direct, "entry point")

    out, left, _ = op_withdrawal(w, "withdraw 0.005 ETH through handleOps, the true operation", ETH, 5_000_000,
                                 "bob, after the forgery", first=forged)
    if w.chain.balance(out) != net(5_000_000, E) + left:
        raise Surprise("the true operation paid the wrong amount")
    w.audit()


def calls(w):
    """Calls refused before any proof is read: amounts, units, shapes and tokens."""
    made = w.driver.ask("pay", to=w.address["alice"], asset=ETH, units=1000)
    data = bytes.fromhex(made["call"][2:])
    asset, units, t, payment = decode(PAYS[data[:4]], data[4:])
    w.refuse("an ETH payment priced at the unit of a 6-decimal token", "attacker", data, "value", gross(1000, 1000))
    w.refuse("an ETH payment one wei short", "attacker", data, "value", gross(1000, E) - 1)
    six = w.tokens["six"].address
    w.refuse("a token payment that also sends ETH", "attacker", calldata(PAY, [six, units, t, payment]), "value", 1)
    w.refuse("a payment with a ciphertext one byte short", "attacker", calldata(PAY, [asset, units, t, payment[:-1]]),
             "payment shape", gross(1000, E))
    w.refuse("a payment whose owner tag is not a field element", "attacker",
             calldata(PAY, [asset, units, [P, t[1], t[2], t[3]], payment]), "tag", gross(1000, E))
    w.refuse("a payment of zero", "attacker", calldata(PAY, [asset, 0, t, payment]), "value range")
    w.refuse("a payment of 2^61 units", "attacker", calldata(PAY, [asset, 2**61, t, payment]), "value range")
    attacker = w.who["attacker"]
    harness = lambda name, args: assets.compiled(os.path.join(assets.HARNESS, name), args)  # noqa: E731
    wide = w.chain.deploy("deploy a test token of 37 decimals", attacker, harness("decimals_token.vy", encode(["uint256"], [37])))
    w.refuse("a payment in a token of 37 decimals", "attacker", calldata(PAY, [wide, units, t, payment]), "decimals")
    taxed = w.chain.deploy("deploy a test token that keeps 1% of every transfer", attacker,
                           harness("token.vy", encode(["uint256"], [100])))
    cost = gross(1000, E)
    w.chain.send("mint the taxed token", attacker, taxed, calldata("mint(address,uint256)", [attacker.address, cost]))
    w.chain.send("approve the taxed token", attacker, taxed, calldata("approve(address,uint256)", [w.pool, cost]))
    w.refuse("a payment in a token that delivers less than it was sent", "attacker",
             calldata(PAY, [taxed, units, t, payment]), "received")
    w.refuse("a payment in a token that is an account with no code", "attacker",
             calldata(PAY, [w.fresh("no token"), units, t, payment]), "0x")
    w.refuse("a claim for an account the pool owes nothing", "attacker",
             calldata("claim(address,address)", [w.fresh("nothing owed"), ETH]), "nothing owed")
    w.refuse("the fees of an asset that accrued none", "attacker", calldata("send_fees(address)", [wide]), "no fees")


def reentry(w):
    """Reentrancy: a token and a recipient that call back into the pool."""
    attacker, pool = w.who["attacker"], w.pool
    here = lambda name: assets.compiled(os.path.join(assets.HERE, "attack", name), encode(["address"], [pool]))  # noqa: E731
    tok = w.chain.send("deploy a token that calls back into the pool", attacker, None, here("reenter_token.vy"), 10)["contractAddress"]
    counts = lambda: (w.chain.read(tok, "entered()"), w.chain.read(tok, "refused()"))  # noqa: E731
    w.chain.send("the token calls the pool from outside any call: accepted", attacker, tok, calldata("poke()"))
    if counts() != (1, 0):
        raise Surprise(f"the call of the token outside the pool: {counts()}")
    cost = gross(5, E)
    w.chain.send("mint the token", attacker, tok, calldata("mint(address,uint256)", [attacker.address, cost]))
    w.chain.send("approve the token", attacker, tok, calldata("approve(address,uint256)", [pool, cost]))
    w.chain.send("pay in the token: its call back into the pool is refused, the payment stands", attacker, pool,
                 calldata(PAY, [tok, 5, [1, 2, 3, 4], os.urandom(1186)]))
    if counts() != (1, 1):
        raise Surprise(f"the pool let the token back in during pay: {counts()}")
    w.chain.send("send its fees: its call back into the pool is refused again", attacker, pool,
                 calldata("send_fees(address)", [tok]))
    if counts() != (1, 2):
        raise Surprise(f"the pool let the token back in during send_fees: {counts()}")
    payee = w.chain.deploy("deploy an account that calls back when it is paid", attacker, here("reenter_payee.vy"))
    alice = w.who["alice"].address
    wd = w.prove("alice", ETH, "withdraw", to=payee, units=10_000_000, payee=alice)
    w.settle("withdraw 0.01 ETH to that account: the transfer settles, the payout is credited", "alice", wd)
    owed = w.chain.read(pool, "owed(address,address)", [payee, ETH])
    if owed != net(10_000_000, E) or w.chain.balance(payee) != 0:
        raise Surprise(f"the account that calls back holds {w.chain.balance(payee):,} wei and is owed {owed:,}")
    w.owed[(payee, ETH)] = owed
    w.audit()
    claim = calldata("claim(address,address)", [payee, ETH])
    w.refuse("a claim while the account still calls back", "attacker", claim, "0x")
    w.chain.send("the account stops calling back", attacker, payee, calldata("calm()"))
    w.chain.send("the claim pays it, once", attacker, pool, claim)
    del w.owed[(payee, ETH)]
    if w.chain.balance(payee) != owed:
        raise Surprise("the claim did not pay the credit")
    w.refuse("a second claim", "attacker", claim, "nothing owed")
    w.audit()
