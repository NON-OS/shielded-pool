# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A real withdrawal through the EntryPoint v0.7's own mainnet code
(vectors/withdraw, built and proved by the wallet core): settled in
validation with the T2 verifier of the pool, the Yul verifier behind its entry,
paid out in execution, the deposit at most one prefund."""

import os

import boa
from eth_abi import encode
from eth_utils import keccak

import kit as K
import ref_record as sr
from conftest import HERE
from test_account import BENEFICIARY, OP, deposit, handle, op_payee, operation, refund
from test_gas import tx_gas
from test_verifier import load_fixture, place, record, verifier

REAL = os.path.join(HERE, "vectors", "withdraw")
# The real withdrawal's relay was sized for this operation.
REAL_VGL, REAL_CGL, REAL_PVG, REAL_FEE = 4_400_000, 100_000, 3_300_000, 8 * 10**9


def test_a_real_withdrawal_settles_through_the_entry_point():
    """The real fixture: an ETH withdrawal of 37,000,000 units to an address
    with no ETH, its relay sized for the operation it is sent in, settled by
    the EntryPoint with the Yul verifier in validation."""
    fx, proof = load_fixture(REAL)
    saved = boa.env.evm.patch.chain_id
    with boa.env.anchor():
        boa.env.evm.patch.chain_id = fx["chain_id"]
        try:
            pool, _ = K.deploy(verifier=verifier(), override_address="0x" + fx["pool"])
            place(pool, fx)
            boa.env.set_balance(pool.address, 10**18)
            raw, w = record(fx), fx["words"]
            to = "0x" + sr.decode(raw)["counterparty"].hex()
            assert "0x" + fx["payee"] == op_payee(REAL_VGL, REAL_CGL, REAL_PVG, REAL_FEE) and fx["pays"] == [] and boa.env.get_balance(to) == 0
            assert w[44] * sr.UNIT >= (REAL_VGL + REAL_CGL + REAL_PVG) * REAL_FEE
            op = operation(pool.address, raw, K.call(proof, w), [], vgl=REAL_VGL, cgl=REAL_CGL, pvg=REAL_PVG, fee=REAL_FEE)
            before = deposit(pool)
            c = handle([op])
            assert not c.is_error
            prefund = (REAL_VGL + REAL_CGL + REAL_PVG) * REAL_FEE
            got = K.base(w[47]) + refund(w[44], prefund, before)
            assert boa.env.get_balance(to) == got and pool.owed(to, K.EMPTY) == 0
            assert pool.count() == fx["count"] + 1 and pool.spent(sr.decode(raw)["nf0"])
            assert deposit(pool) <= prefund
            data = keccak(f"handleOps({OP}[],address)".encode())[:4] + encode([f"{OP}[]", "address"], [[op], BENEFICIARY])
            e = c.get_gas_used()
            total = tx_gas(data, e, c.get_gas_refund())
            print(f"\nhandleOps of the real withdrawal: E {e:,}, calldata {len(data):,} B, EIP-7623 total {total:,}")
        finally:
            boa.env.evm.patch.chain_id = saved
