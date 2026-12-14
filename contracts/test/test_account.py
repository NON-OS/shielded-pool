# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The pool as an ERC-4337 account, run through the EntryPoint v0.7's own
mainnet code: a withdrawal to an address with no ETH, in ETH or any token,
submitted by any bundler, settles in validation and pays out in execution.
The proof is the authorisation, carried as abi(record, call, idx), `call`
the verifier calldata that holds the proof, `idx` the queue indices it
inserts; one nonce key per nullifier pair; relay alone covers the maximum
cost, only `missing` goes to the EntryPoint and the rest of the relay is
credited to the counterparty, so the deposit never holds more than one
prefund (NKA-2026-172).
test_account_real.py settles a real withdrawal the same way."""

import os
import random

import boa
import pytest
from eth_abi import decode, encode
from eth_utils import keccak

import kit as K
import ref_record as sr
from conftest import load

OP = "(address,uint256,bytes,bytes,bytes32,uint256,bytes32,bytes,bytes)"
VGL, CGL, PVG, FEE = 600_000, 100_000, 60_000, 10**9
BUNDLER = boa.env.generate_address("bundler")
BENEFICIARY = boa.env.generate_address("beneficiary")


@pytest.fixture
def pool():
    p, _ = K.deploy()
    boa.env.set_balance(boa.env.eoa, 10**30)
    # ETH notes to pay every operation's relay from, as a user's notes would.
    units = 50 * (max_cost() // sr.UNIT + 1)
    K.settle(p, K.record(p, amount_in=units, to=bytes.fromhex(boa.env.eoa[2:])), value=K.base(units))
    K.new_tx()
    return p


def max_cost():
    return (VGL + CGL + PVG) * FEE


def withdrawal(p, units=10, relay=None, to=None, **kw):
    """A withdrawal record whose relay covers the operation's maximum cost."""
    relay = -(-max_cost() // sr.UNIT) if relay is None else relay
    return K.record(p, amount_out=units, relay=relay, to=to or os.urandom(20), **kw)


def op_payee(vgl=VGL, cgl=CGL, pvg=PVG, fee=FEE):
    """The payee word a withdrawal by operation is proved with: the low 20
    bytes of keccak256(abi.encode(EntryPoint, accountGasLimits,
    preVerificationGas, gasFees)), so the proof binds the gas fields."""
    h = keccak(encode(["address", "bytes32", "uint256", "bytes32"],
                      [K.ENTRY_POINT, ((vgl << 128) | cgl).to_bytes(32, "big"), pvg,
                       ((fee << 128) | fee).to_bytes(32, "big")]))
    return "0x" + h[12:].hex()


def operation(pool, raw, vcall, idx, nonce=None, call=None, vgl=VGL, cgl=CGL, pvg=PVG, fee=FEE):
    """The PackedUserOperation that settles `raw`; its signature is
    abi(record, vcall, idx), `vcall` the verifier calldata (K.call)."""
    rec = sr.decode(raw)
    key = int.from_bytes(keccak(rec["nf0"] + rec["nf1"]), "big") & (2**192 - 1)
    who, asset = "0x" + rec["counterparty"].hex(), "0x" + rec["asset"].hex()
    call = keccak(b"claim(address,address)")[:4] + encode(["address", "address"], [who, asset]) if call is None else call
    sig = encode(["bytes", "bytes", "uint256[]"], [raw, vcall, list(idx)])
    return (pool, key << 64 if nonce is None else nonce, b"", call, ((vgl << 128) | cgl).to_bytes(32, "big"), pvg,
            ((fee << 128) | fee).to_bytes(32, "big"), b"", sig)


def user_op(p, raw, nonce=None, call=None, proof=None, vgl=VGL, idx=(), sig_idx=None):
    proof = K.proof(p, raw, op_payee(vgl=vgl), idx) if proof is None else proof
    return operation(p.address, raw, proof, idx if sig_idx is None else sig_idx, nonce=nonce, call=call, vgl=vgl)


def handle(ops):
    data = keccak(f"handleOps({OP}[],address)".encode())[:4] + encode([f"{OP}[]", "address"], [ops, BENEFICIARY])
    boa.env.set_balance(BUNDLER, 10**20)
    return boa.env.raw_call(K.ENTRY_POINT, sender=BUNDLER, data=data, gas=30_000_000)


def refund(relay, prefund, before):
    """The ETH credited to the counterparty: the relay less what the
    EntryPoint lacked of the prefund, given its deposit before."""
    return relay * sr.UNIT - max(0, prefund - before)


def deposit(p):
    out = boa.env.raw_call(K.ENTRY_POINT, data=keccak(b"balanceOf(address)")[:4] + encode(["address"], [p.address]))
    return decode(["uint256"], out.output)[0]


def test_a_withdrawal_to_an_empty_address_settles_through_the_entry_point(pool):
    to = os.urandom(20)
    raw = withdrawal(pool, units=10, to=to)
    n, before = pool.count(), deposit(pool)
    c = handle([user_op(pool, raw)])
    assert not c.is_error
    assert pool.count() == n + 1
    assert boa.env.get_balance("0x" + to.hex()) == K.base(10)
    rec = sr.decode(raw)
    assert pool.spent(rec["nf0"]) and pool.spent(rec["nf1"])
    assert pool.owed("0x" + to.hex(), K.EMPTY) == 0
    assert deposit(pool) <= max_cost()


def test_a_token_withdrawal_settles_through_the_entry_point(pool):
    """Any token: the payout is credited in it during validation and paid by
    the operation's own claim call."""
    tok = load("token.vy", 0)
    tok.mint(boa.env.eoa, K.base(50))
    tok.approve(pool.address, K.base(50))
    asset = bytes.fromhex(tok.address[2:])
    K.settle(pool, K.record(pool, amount_in=50, asset=asset, to=bytes.fromhex(boa.env.eoa[2:])))
    K.new_tx()
    to = os.urandom(20)
    raw = withdrawal(pool, units=20, to=to, asset=asset)
    before = deposit(pool)
    assert not handle([user_op(pool, raw)]).is_error
    assert tok.balanceOf("0x" + to.hex()) == K.base(20) and boa.env.get_balance("0x" + to.hex()) == 0
    assert pool.owed("0x" + to.hex(), tok.address) == 0
    # The rest of the relay waits in ETH for a claim(to, ETH) by anyone.
    assert pool.owed("0x" + to.hex(), K.EMPTY) == refund(sr.decode(raw)["relay"], max_cost(), before)
    assert deposit(pool) <= max_cost()


def test_a_withdrawal_inserts_the_named_payments(pool):
    for i in range(4):
        pool.pay(K.EMPTY, 2, [i, 1, 2, 3], os.urandom(1186), value=K.base(2))
    K.new_tx()
    n = pool.count()
    assert not handle([user_op(pool, withdrawal(pool, units=4), idx=[3, 0, 2])]).is_error
    assert K.pending(pool) == [1] and pool.count() == n + 1


def test_the_deposit_never_holds_more_than_one_prefund(pool):
    """NKA-2026-172: 100 operations of random amount, relay and gas price;
    only `missing` reaches the EntryPoint, so its deposit for the pool stays
    at most the largest prefund asked, and each counterparty gets the rest
    of its relay."""
    rng = random.Random(172)
    # The stand-in verifier checks no balance: ETH for 100 payouts, as notes would hold.
    boa.env.set_balance(pool.address, 10**21)
    top = 0
    for i in range(100):
        fee = rng.randrange(1, 3) * FEE
        prefund = (VGL + CGL + PVG) * fee
        top = max(top, prefund)
        relay = -(-prefund // sr.UNIT) + rng.randrange(0, 3) * rng.randrange(1, 10**6)
        to = os.urandom(20)
        raw = withdrawal(pool, units=rng.randrange(1, 4), relay=relay, to=to)
        before = deposit(pool)
        assert not handle([operation(pool.address, raw, K.proof(pool, raw, op_payee(fee=fee)), [], fee=fee)]).is_error, i
        K.new_tx()
        assert deposit(pool) <= top, (i, deposit(pool), top)
        assert boa.env.get_balance("0x" + to.hex()) == K.base(sr.decode(raw)["amount_out"]) + refund(relay, prefund, before)


def test_the_user_pays_exactly_what_the_counterparty_and_the_entry_point_receive(pool):
    """Conservation, to the wei: the notes pay relay and amount out; the
    counterparty and the EntryPoint (the beneficiary and the deposit)
    receive exactly that, and the pool keeps nothing."""
    for units, extra in [(1, 0), (7, 12_345), (3, 10**6)]:
        to = os.urandom(20)
        relay = -(-max_cost() // sr.UNIT) + extra
        raw = withdrawal(pool, units=units, relay=relay, to=to)
        d0, b0, p0 = deposit(pool), boa.env.get_balance(BENEFICIARY), boa.env.get_balance(pool.address)
        assert not handle([user_op(pool, raw)]).is_error
        K.new_tx()
        got = boa.env.get_balance("0x" + to.hex())
        entry = deposit(pool) - d0 + boa.env.get_balance(BENEFICIARY) - b0
        assert got + entry == relay * sr.UNIT + units * sr.UNIT
        assert p0 - boa.env.get_balance(pool.address) == got + entry


def refusal(ops):
    """The bytes the EntryPoint reverts with, which carry the pool's reason."""
    with pytest.raises(Exception) as e:
        handle(ops)
    return e.value.args[0] if isinstance(e.value.args[0], bytes) else b""


@pytest.mark.parametrize("bad,reason", [
    ("replay", b"stale"), ("reuse", b"spent"), ("nonce", b"nonce"), ("sequence", b"nonce"), ("call", b"call"),
    ("deposit", b"withdrawals only"), ("transfer", b"withdrawals only"), ("cost", b"relay below cost"),
    ("payee", b"words"), ("gas", b"relay below cost"), ("idx", b"words"), ("queue", b"queue"),
    ("twice", b"queue"), ("five", b"signature"), ("tip", b"tip"),
])
def test_every_operation_the_pool_does_not_settle_is_refused(pool, bad, reason):
    raw = withdrawal(pool, units=5)
    op = user_op(pool, raw)
    if bad == "replay":
        assert not handle([op]).is_error
        K.new_tx()
    elif bad == "reuse":
        assert not handle([op]).is_error
        K.new_tx()
        rec = sr.decode(raw)
        again = sr.decode(withdrawal(pool, units=5))
        again.update(nf0=rec["nf0"], nf1=rec["nf1"])
        raw = sr.encode(again)
        op = user_op(pool, raw)
    elif bad == "nonce":
        op = user_op(pool, raw, nonce=(op[1] ^ (1 << 64)))
    elif bad == "sequence":
        op = user_op(pool, raw, nonce=op[1] + 1)
    elif bad == "call":
        op = user_op(pool, raw, call=keccak(b"claim(address,address)")[:4] + encode(["address", "address"],
                                                                                 [BUNDLER, K.EMPTY]))
    elif bad == "deposit":
        raw = K.record(pool, amount_in=1, relay=max_cost() // sr.UNIT + 1, to=bytes.fromhex(K.ENTRY_POINT[2:]))
        op = user_op(pool, raw)
    elif bad == "transfer":
        op = user_op(pool, K.record(pool, relay=max_cost() // sr.UNIT + 1))
    elif bad == "cost":
        op = user_op(pool, withdrawal(pool, units=5, relay=1))
    elif bad == "payee":
        op = user_op(pool, raw, proof=K.proof(pool, raw, BUNDLER))
    elif bad == "gas":
        op = user_op(pool, raw, vgl=VGL * 10)
    elif bad in ("idx", "twice", "five"):
        for i in range(5):
            pool.pay(K.EMPTY, 2, [i, 2, 3, 4], os.urandom(1186), value=K.base(2))
        op = user_op(pool, raw, idx=[0], sig_idx={"idx": [1], "twice": [0, 0], "five": [0, 1, 2, 3, 4]}[bad])
    elif bad == "queue":
        op = user_op(pool, raw, proof=os.urandom(32), sig_idx=[0])
    elif bad == "tip":
        op = user_op(pool, withdrawal(pool, units=5, tip=1))
    before, n = deposit(pool), pool.count()
    out = refusal([op])
    assert b"AA23" in out and reason in out, out
    assert deposit(pool) == before and pool.count() == n


def test_only_the_entry_point_may_validate(pool):
    with boa.reverts("entry point"):
        pool.validateUserOp(user_op(pool, withdrawal(pool)), b"\0" * 32, 0)


def test_anyone_stakes_and_nothing_unstakes(pool):
    stranger = boa.env.generate_address("stranger")
    boa.env.set_balance(stranger, 10**18)
    pool.stake(value=10**18, sender=stranger)
    out = boa.env.raw_call(K.ENTRY_POINT, data=keccak(b"getDepositInfo(address)")[:4] + encode(["address"], [pool.address]))
    deposit_, staked, stake, delay, _ = decode(["(uint256,bool,uint112,uint32,uint48)"], out.output)[0]
    assert staked and stake == 10**18 and delay == 2_592_000
    names = {e["name"] for e in pool.abi if e.get("type") == "function"}
    assert not names & {"unlockStake", "withdrawStake", "withdrawTo", "execute"}


@pytest.mark.parametrize("field", ["vgl", "cgl", "pvg", "fee"])
def test_an_operation_rewrapped_with_other_gas_fields_is_refused(pool, field):  # noqa: F811
    """Whoever carries the operation cannot change its gas: the proof binds
    the four fields through its payee, so a copy that raises the cost against
    the relay, or starves the claim, carries a proof of another statement."""
    raw = withdrawal(pool, units=5, relay=-(-max_cost() * 2 // sr.UNIT))
    proof = K.proof(pool, raw, op_payee(), ())
    gas = {"vgl": VGL, "cgl": CGL, "pvg": PVG, "fee": FEE}
    gas[field] = gas[field] * 2 if field != "cgl" else 2_000
    got = refusal([operation(pool.address, raw, proof, [], **gas)])
    assert b"AA23" in got and b"words" in got, got
    assert not pool.spent(sr.decode(raw)["nf0"])
    assert not handle([operation(pool.address, raw, proof, [])]).is_error
    assert pool.spent(sr.decode(raw)["nf0"])
