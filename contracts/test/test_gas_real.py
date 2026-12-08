# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The gas of a transfer with real proofs. A settle (vectors/settle) and a
withdrawal by handleOps (vectors/withdraw) are measured with the pool
verifier, the Yul verifier behind its entry, and with the Vyper reference
beside it: the settle and validateUserOp execution, the own execution of the
pool without the verifier call, held to TRANSFER_CAP, and the whole
transaction. The whole Yul settle is held to PIN_TRANSFER_GAS, a regression
bound just above its measured cost, not a target. The real settle is also
measured in steady state: the root ring slot already written and the payee
an existing account, beside the first writes of the fixture as it is. Its
queue slots are the ones its payments wrote, cleared as it reads them; their
refund is not in the execution measured, and the whole transaction is less
it. Run with -s to print."""

import os

import boa
from eth_abi import encode
from eth_hash.auto import keccak

import kit as K
import verifiers
from test_gas import tx_gas

TRANSFER_CAP = 1_000_000
# A regression bound just above the measured whole real Yul settle, not a target.
PIN_TRANSFER_GAS = 2_552_000


def tree(c):
    yield c
    for child in c.children:
        yield from tree(child)


def own(c, verifier):
    """The execution of a call without its calls into `verifier`."""
    calls = [x for x in c.children if "0x" + x.msg.code_address.hex() == verifier.lower()]
    return c.get_gas_used() - sum(x.get_gas_used() for x in calls)


def real(make, steady=False):
    """(execution, the pool alone, whole transaction) for the real settle and
    the real withdrawal by handleOps, with the verifier `make` builds. With
    `steady`, the settle only, on a pool past its first writes: the root ring
    slot it writes already non-zero, the payee an existing account."""
    from test_account import OP, handle, operation
    from test_account_real import REAL, REAL_CGL, REAL_FEE, REAL_PVG, REAL_VGL
    from test_verifier import FIX, load_fixture, place, record
    out, saved = {}, boa.env.evm.patch.chain_id
    try:
        for path in (FIX,) if steady else (FIX, REAL):
            fx, proof = load_fixture(path)
            call = K.call(proof, fx["words"])
            with boa.env.anchor():
                boa.env.evm.patch.chain_id = fx["chain_id"]
                v = make()
                pool, _ = K.deploy(verifier=v, override_address="0x" + fx["pool"])
                place(pool, fx)
                boa.env.set_balance(boa.env.eoa, 10**24)
                boa.env.set_balance(pool.address, 10**18)
                if steady:
                    at = (fx["count"] + 1) % 8192
                    ring = int.from_bytes(keccak((0).to_bytes(32, "big") + at.to_bytes(32, "big")), "big")
                    boa.env.set_storage(pool.address, ring, 1)
                    boa.env.set_balance("0x" + fx["payee"], 1)
                for p in fx["pays"]:
                    pool.pay(K.EMPTY, p["units"], p["t"], os.urandom(1186), value=K.gross(p["units"]))
                K.new_tx()
                raw = record(fx)
                if path == FIX:
                    payee = "0x" + fx["payee"]
                    idx = list(range(len(fx["pays"])))
                    data = pool.settle.prepare_calldata(raw, call, payee, idx)
                    pool.settle(raw, call, payee, idx)
                    c = pool._computation
                    out["settle", "settle"] = (c.get_gas_used(), own(c, pool.VERIFIER()),
                                                  tx_gas(data, c.get_gas_used(), c.get_gas_refund()))
                    continue
                op = operation(pool.address, raw, call, [], vgl=REAL_VGL, cgl=REAL_CGL, pvg=REAL_PVG, fee=REAL_FEE)
                c = handle([op])
                assert not c.is_error
                at = pool.address.lower()
                val = next(x for x in tree(c) if "0x" + x.msg.code_address.hex() == at
                           and bytes(x.msg.data[:4]) == bytes.fromhex("19822f7c"))
                data = keccak(f"handleOps({OP}[],address)".encode())[:4] + encode(
                    [f"{OP}[]", "address"], [[op], boa.env.generate_address("beneficiary")])
                out["handleOps", "validateUserOp"] = (val.get_gas_used(), own(val, pool.VERIFIER()),
                                                    tx_gas(data, c.get_gas_used(), c.get_gas_refund()))
    finally:
        boa.env.evm.patch.chain_id = saved
    return out


def test_the_pools_own_execution_is_within_the_transfer_cap():
    """The own execution of the pool, the verifier call excluded, within
    TRANSFER_CAP for both verifiers; the whole Yul settle within the
    regression bound PIN_TRANSFER_GAS."""
    got = {"Yul": real(verifiers.yul), "Vyper": real(verifiers.vyper)}
    print()
    for name, m in got.items():
        for (tx, call), (e, mine, total) in m.items():
            print(f"{name:5s} {tx:9s} {call} E {e:,}, the pool alone {mine:,}, whole transaction (EIP-7623) {total:,}")
            assert 0 < mine <= TRANSFER_CAP
    assert got["Yul"]["settle", "settle"][2] <= PIN_TRANSFER_GAS


def test_a_real_transfer_first_and_in_steady_state():
    """The real settle with the Yul verifier, twice: as the fixture is, its
    root ring slot and payee written for the first time, and in
    steady state, where each of those is already non-zero. The steady state
    costs less and both stay within the regression bound."""
    first = real(verifiers.yul)["settle", "settle"]
    steady = real(verifiers.yul, steady=True)["settle", "settle"]
    print()
    for name, (e, mine, total) in (("steady state", steady), ("first writes", first)):
        print(f"real transfer, {name:12s}: E {e:,}, the pool alone {mine:,}, whole transaction (EIP-7623) {total:,}")
    assert steady[0] < first[0] and steady[2] < first[2] <= PIN_TRANSFER_GAS
    assert 0 < steady[1] < first[1] <= TRANSFER_CAP
