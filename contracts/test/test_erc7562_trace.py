# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The gate for the pool as an ERC-4337 account: a real withdrawal, built
and proved by the wallet core (vectors/withdraw), settled through the
mainnet code of the EntryPoint v0.7 and the T2 verifier of the pool (the Yul verifier
behind its entry), with every opcode of its validation traced against
ERC-7562 at the verification gas limit the relay of the proof was sized for. The opcode scan
(test_erc7562.py) is the first layer; this is the exact path."""

import os

import boa
import pytest
from eth_abi import encode
from eth_utils import keccak

import kit as K
import ref_record as sr
import verifiers
from tracer import tracing
from test_account import OP, deposit, operation, refund
from test_verifier import load_fixture, place, record
from conftest import load_path, load_source

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = os.path.join(HERE, "vectors", "withdraw")
# The strictest public bundler's default verification cap: Rundler's
# max_verification_gas. The gate fails if validation needs more, whichever
# verifier the pool is built with.
BUNDLER_CAP = 5_000_000
# The limits of the real withdrawal (test_account_real.py), within the cap.
VGL, CGL, PVG, FEE = 4_400_000, 100_000, 3_300_000, 8 * 10**9
assert VGL <= BUNDLER_CAP


@pytest.fixture(scope="module", params=[verifiers.yul], ids=["yul"])
def world(request):
    fx, proof = load_fixture(FIX)
    boa.env.evm.patch.chain_id = fx["chain_id"]
    with boa.env.anchor():
        pool, _ = K.deploy(verifier=request.param(), override_address="0x" + fx["pool"])
        place(pool, fx)
        boa.env.set_balance(pool.address, 10**18)
        yield fx, proof, pool, request.param.__name__


def op_for(fx, proof, pool):
    return operation(pool.address, record(fx), K.call(proof, fx["words"]), [], vgl=VGL, cgl=CGL, pvg=PVG, fee=FEE)


def test_the_selector_is_validate_user_op():
    assert keccak(f"validateUserOp({OP},bytes32,uint256)".encode())[:4].hex() == "19822f7c"


def test_a_real_withdrawal_passes_erc7562_at_its_verification_limit(world):
    fx, proof, pool, name = world
    w = fx["words"]
    to = "0x" + sr.decode(record(fx))["counterparty"].hex()
    assert w[44] * sr.UNIT >= (VGL + CGL + PVG) * FEE
    op = op_for(fx, proof, pool)
    bundler = boa.env.generate_address("bundler")
    boa.env.set_balance(bundler, 10**20)
    data = keccak(f"handleOps({OP}[],address)".encode())[:4] + encode([f"{OP}[]", "address"], [[op], bundler])
    before = deposit(pool)
    with tracing(pool.address, K.ENTRY_POINT) as t:
        c = boa.env.raw_call(K.ENTRY_POINT, sender=bundler, data=data, gas=30_000_000)
    assert not c.is_error and t.ran
    used = t.gas_start - t.gas_end
    print(f"\nvalidateUserOp ({name} verifier): {used:,} gas of the {BUNDLER_CAP:,} cap ({used * 100 // BUNDLER_CAP}%), "
          f"{t.ops:,} opcodes, {len(t.storage)} storage slots, all in the account")
    assert t.findings == [], t.findings[:10]
    assert used < BUNDLER_CAP
    prefund = (VGL + CGL + PVG) * FEE
    assert boa.env.get_balance(to) == K.base(w[47]) + refund(w[44], prefund, before)
    assert deposit(pool) <= prefund


def test_a_failed_proof_returns_sig_validation_failed_within_erc7562(world):
    """The real withdrawal with one bit of its proof flipped: validation
    returns SIG_VALIDATION_FAILED, not a revert, so the EntryPoint refuses
    with AA24; its traced opcodes keep to ERC-7562, and the pool is left as
    it was."""
    fx, proof, pool, name = world
    bad = bytearray(proof)
    bad[30000] ^= 1
    op = op_for(fx, bytes(bad), pool)
    bundler = boa.env.generate_address("bundler")
    boa.env.set_balance(bundler, 10**20)
    data = keccak(f"handleOps({OP}[],address)".encode())[:4] + encode([f"{OP}[]", "address"], [[op], bundler])
    nf = sr.decode(record(fx))["nf0"]
    before = (pool.count(), pool.spent(nf), boa.env.get_balance(pool.address), deposit(pool))
    with tracing(pool.address, K.ENTRY_POINT) as t, pytest.raises(Exception) as refused:
        boa.env.raw_call(K.ENTRY_POINT, sender=bundler, data=data, gas=30_000_000)
    assert b"AA24 signature error" in bytes(refused.value.args[0]) and t.ran
    used = t.gas_start - t.gas_end
    print(f"\nfailed validateUserOp ({name} verifier): {used:,} gas, {t.ops:,} opcodes, "
          f"{len(t.storage)} storage slots, all in the account")
    assert t.findings == [], t.findings[:10]
    assert (pool.count(), pool.spent(nf), boa.env.get_balance(pool.address), deposit(pool)) == before


def test_the_tracer_catches_a_validation_that_breaks_the_rules():
    """A control: an account that reads TIMESTAMP and another contract's
    storage in its validation is reported on both counts."""
    other = load_source("count: public(uint256)")
    bad = load_path(os.path.join(HERE, "harness", "bad_account.vy"), other.address)
    K.entry_point()
    boa.env.set_balance(boa.env.eoa, 10**20)
    boa.env.raw_call(K.ENTRY_POINT, value=10**18,
                     data=keccak(b"depositTo(address)")[:4] + encode(["address"], [bad.address]))
    op = (bad.address, 0, b"", keccak(b"ping()")[:4], ((200_000 << 128) | 50_000).to_bytes(32, "big"), 50_000,
          ((10**9 << 128) | 10**9).to_bytes(32, "big"), b"", b"")
    data = keccak(f"handleOps({OP}[],address)".encode())[:4] + encode([f"{OP}[]", "address"], [[op], boa.env.eoa])
    with tracing(bad.address, K.ENTRY_POINT) as t:
        boa.env.raw_call(K.ENTRY_POINT, data=data, gas=5_000_000)
    assert t.ran
    assert any("TIMESTAMP" in f for f in t.findings)
    assert any(f.startswith("SLOAD of " + other.address.lower()) for f in t.findings)

