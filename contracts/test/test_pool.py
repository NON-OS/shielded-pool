# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""ShieldedPool: one transfer, one proof, one settle. Deposits, payouts,
fees and tips in ETH and in any token; every refusal; credits; the root
ring's window at exactly 8,191 and 8,192 later transfers; and a racing
transfer refused as stale. The stand-in verifier accepts only keccak256 of
the 80 public words, so every word the pool binds is tested to be bound."""

import os

import boa
import pytest
from eth_hash.auto import keccak

import kit as K
import ref_record as sr
from conftest import load, load_path

U = sr.UNIT


@pytest.fixture
def env():
    nox = load("token.vy", 0)
    pool, v = K.deploy()
    boa.env.set_balance(boa.env.eoa, 10**24)
    return nox, pool


def me():
    return bytes.fromhex(boa.env.eoa[2:])


def bad(pool, rec, reason, **kw):
    with boa.reverts(reason):
        K.settle(pool, rec, **kw)


def test_deployment(env):
    _, pool = env
    assert pool.count() == 0 and pool.tail() == 0 and pool.queued(0) == bytes(32)
    assert pool.root(0) == K.EMPTY_ROOT and pool.EMPTY_ROOT() == K.EMPTY_ROOT
    assert boa.env.get_code(pool.POSEIDON()) == K.POSEIDON_CODE and pool.ENTRY_POINT() == K.ENTRY_POINT
    names = {e["name"] for e in pool.abi if e.get("type") == "function"}
    assert "TOKEN" not in names, "no single pool token: every asset is a 20-byte address in the record"


@pytest.mark.parametrize("at,reason", [(1, "entry code"), (3, "poseidon code"), (5, "entry point code")])
def test_deployment_refuses_other_pinned_code(at, reason):
    args = list(K.pool_args(load("verifier_stub.vy")))
    args[at] = b"\x01" * 32
    with boa.reverts(reason):
        load_path(os.path.join(K.SRC, "ShieldedPool.vy"), *args)


def test_the_empty_root_is_the_poseidon2_reference():
    """root_0 is a constant: the Poseidon2 empty tree of NON-OS/STARKs at the
    height tree.DEPTH, and every entry of the zero table of tree.vy is the
    empty node of the reference at its height."""
    import re
    import ref_poseidon as pos
    pos.check_vectors()
    pool, _ = K.deploy()
    assert pool.EMPTY_ROOT() == pos.to_word(pos.ZEROS[pos.DEPTH]) == pool.root(0)
    table = re.findall(r"^    (0x[0-9a-f]{64}),  # (\d+)$", pos.TREE_VY, re.M)
    assert [(w, int(h)) for w, h in table] == [("0x" + pos.to_word(z).hex(), h) for h, z in enumerate(pos.ZEROS)]


def test_eth_deposit_transfer_withdrawal(env):
    _, pool = env
    K.settle(pool, K.record(pool, amount_in=7, to=me()), value=K.base(7))
    rec = K.record(pool, relay=2, tip=1)
    payee = boa.env.generate_address("payee")
    K.settle(pool, rec, payee=payee)
    assert boa.env.get_balance(payee) == 3 * U and pool.spent(rec[sr.span("nf0")]) and pool.spent(rec[sr.span("nf1")])
    out = os.urandom(20)
    K.settle(pool, K.record(pool, amount_out=4, to=out))
    assert boa.env.get_balance("0x" + out.hex()) == K.base(4) and pool.count() == 3
    assert boa.env.get_balance(pool.address) == 0


def test_token_deposit_and_withdrawal(env):
    nox, pool = env
    tok = bytes.fromhex(nox.address[2:])
    nox.mint(boa.env.eoa, 100 * U)
    nox.approve(pool.address, 100 * U)
    K.settle(pool, K.record(pool, amount_in=40, asset=tok, to=me()))
    assert nox.balanceOf(pool.address) == K.base(40)
    out = os.urandom(20)
    K.settle(pool, K.record(pool, amount_out=15, asset=tok, to=out))
    assert nox.balanceOf("0x" + out.hex()) == K.base(15)
    assert nox.balanceOf(pool.address) == 25 * U


def test_any_token_is_an_asset_with_its_own_balance(env):
    """No token is privileged: a second token deposits, transfers and
    withdraws as the first does, with its balance kept apart."""
    nox, pool = env
    other = load("token.vy", 0)
    for t in (nox, other):
        t.mint(boa.env.eoa, 100 * U)
        t.approve(pool.address, 100 * U)
    a, b = bytes.fromhex(nox.address[2:]), bytes.fromhex(other.address[2:])
    K.settle(pool, K.record(pool, amount_in=10, asset=a, to=me()))
    K.settle(pool, K.record(pool, amount_in=20, asset=b, to=me()))
    K.settle(pool, K.record(pool, asset=b))
    out = os.urandom(20)
    K.settle(pool, K.record(pool, amount_out=5, asset=b, to=out))
    assert other.balanceOf("0x" + out.hex()) == K.base(5) and nox.balanceOf("0x" + out.hex()) == 0
    assert nox.balanceOf(pool.address) == 10 * U and other.balanceOf(pool.address) == 15 * U
    assert boa.env.get_balance(pool.address) == 0


def test_new_root_is_recorded_and_used(env):
    _, pool = env
    rec = K.record(pool)
    K.settle(pool, rec)
    assert pool.root(1) == rec[sr.span("new_root")]
    K.settle(pool, K.record(pool, root_index=1))
    K.settle(pool, K.record(pool, root_index=0))


def test_refusals(env):
    nox, pool = env
    r = K.record(pool)
    K.settle(pool, r)
    again = bytearray(K.record(pool))
    again[sr.span("nf0")] = r[sr.span("nf0")]
    bad(pool, bytes(again), "spent")
    twin = bytearray(K.record(pool))
    twin[sr.span("nf1")] = twin[sr.span("nf0")]
    bad(pool, bytes(twin), "spent")
    bad(pool, K.record(pool, insert_index=0), "stale")
    bad(pool, K.record(pool, root_index=3), "root window", proof_bytes=b"\0" * 32)
    bad(pool, K.record(pool, amount_in=1, to=b"\x03" * 20), "depositor", value=K.base(1))
    bad(pool, K.record(pool, amount_in=1, to=me()), "value", value=K.base(1) - 1)
    bad(pool, K.record(pool, amount_in=1, to=me()), "value", value=K.base(1) + 1)
    bad(pool, K.record(pool, amount_out=1, to=me()), "value", value=1)
    tok = bytes.fromhex(nox.address[2:])
    nox.mint(boa.env.eoa, K.base(1))
    nox.approve(pool.address, K.base(1))
    bad(pool, K.record(pool, amount_in=1, asset=tok, to=me()), "value", value=K.base(1))
    bad(pool, K.record(pool, asset=tok), "value", value=1)
    good = K.record(pool)
    bad(pool, good, "words", payee=boa.env.generate_address("other"), proof_bytes=K.proof(pool, good, boa.env.eoa))
    tampered = good[:-1] + bytes([good[-1] ^ 1])
    bad(pool, tampered, "words", proof_bytes=K.proof(pool, good, boa.env.eoa))
    for name in ("new_root", "nf0", "relay", "counterparty"):
        t = bytearray(good)
        t[sr.span(name).stop - 1] ^= 1
        bad(pool, bytes(t), "words", proof_bytes=K.proof(pool, good, boa.env.eoa))
    bad(pool, good, "words", proof_bytes=K.proof(pool, good, boa.env.eoa, r_mem=K.word()))
    with boa.reverts("record shape"):
        pool.settle(good[:-1], K.proof(pool, good, boa.env.eoa), boa.env.eoa, [])
    assert pool.count() == 1
    K.settle(pool, K.record(pool, asset=b"\x02" * 20))
    assert pool.count() == 2


def test_a_racing_transfer_is_refused_as_stale(env):
    _, pool = env
    a, b = K.record(pool), K.record(pool)
    pa, pb = K.proof(pool, a, boa.env.eoa), K.proof(pool, b, boa.env.eoa)
    pool.settle(a, pa, boa.env.eoa, [])
    with boa.reverts("stale"):
        pool.settle(b, pb, boa.env.eoa, [])


@pytest.mark.parametrize("later,ok", [(8191, True), (8192, False)])
def test_root_window_boundary(env, later, ok):
    """root_i stays usable for exactly the next 8,191 transfers."""
    _, pool = env
    K.settle(pool, K.record(pool))
    boa.env.set_storage(pool.address, 1, 1 + later)  # count after `later` more transfers
    slot = int.from_bytes(keccak((0).to_bytes(32, "big") + ((1 + later) % 8192).to_bytes(32, "big")), "big")
    boa.env.set_storage(pool.address, slot, int.from_bytes(K.word(), "big"))
    rec = K.record(pool, root_index=1)
    if ok:
        K.settle(pool, rec)
    else:
        bad(pool, rec, "root window", proof_bytes=b"\0" * 32)


def test_refused_payout_is_credited_then_claimed(env):
    _, pool = env
    rejecter = load("rejecter.vy")
    K.settle(pool, K.record(pool, amount_in=10, to=me()), value=K.base(10))
    rec = K.record(pool, amount_out=4, to=bytes.fromhex(rejecter.address[2:]))
    K.settle(pool, rec)
    assert pool.spent(rec[sr.span("nf0")]) and pool.owed(rejecter.address, K.EMPTY) == K.base(4)
    rejecter.open()
    pool.claim(rejecter.address, K.EMPTY)
    assert boa.env.get_balance(rejecter.address) == K.base(4)
    with boa.reverts("nothing owed"):
        pool.claim(rejecter.address, K.EMPTY)


def test_a_payout_to_the_pool_itself_is_refused():
    """Nothing could claim a credit owed to the pool, so the payout is refused
    before any nullifier is spent."""
    pool, _ = K.deploy()
    boa.env.set_balance(pool.address, K.base(10))
    raw = K.record(pool, amount_out=3, to=bytes.fromhex(pool.address[2:]))
    with boa.reverts("payout to pool"):
        K.settle(pool, raw)
    assert pool.owed(pool.address, K.EMPTY) == 0
