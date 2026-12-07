# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The gas of one private transfer on ShieldedPool. The pool's own
execution E is pinned in total and by part, in steady state: the ring slot
already written, a stand-in verifier that accepts anything, its own cost
subtracted. Each part is measured by compiling the pool without it. The
whole transaction, by the EIP-7623 formula, is measured for a range of proof
sizes and verifier costs with a stand-in that burns the modelled execution.

With real proofs, a settle (vectors/settle) and a withdrawal by handleOps
(vectors/withdraw) are measured with the pool verifier, the Yul verifier
behind its entry, and with the Vyper reference beside it: the settle and
validateUserOp execution, the own execution of the pool without the verifier
call, held to TRANSFER_CAP, and the whole transaction. The whole Yul settle
is held to PIN_TRANSFER_GAS, a regression bound just above its measured
cost, not a target. The real settle is also measured in steady state: the
root ring slot and the queue head already written and the payee an existing
account, beside the first writes of the fixture as it is. Run with -s to
print."""

import os
import shutil
import tempfile

import boa
import pytest
from eth_abi import encode
from eth_hash.auto import keccak

import kit as K
import ref_record as sr
import verifiers
from conftest import load

ANY = """
# pragma version 0.4.3
@external
@view
def verify(proof: Bytes[16384], pub: uint256[80]) -> bool:
    return True
"""
C0 = 100_000
# part name -> (patches that remove it, cap in gas)
PARTS = {
    "nullifier writes": ([("spend.vy", "    self.spent[nf] = True", "    pass")], 41_000),
    "root ring write and count": ([("ring.vy", "    self.ring[(n + 1) % RING] = new_root\n    self.count = n + 1",
                                    "    pass")], 3_000),
    "public words and their check against the call": ([("ShieldedPool.vy",
                       "    pub: uint256[st.PUB] = st.words(payee, o.r_old, o.r_mem, o.w, c, queue.take(k))",
                       "    q: bytes32[4] = queue.take(k)\n    pub: uint256[st.PUB] = empty(uint256[st.PUB])"),
                      ("check.vy", '    assert keccak256(slice(head, WORDS_AT, 32 * st.PUB)) == keccak256(abi_encode(pub)), "words"',
                       "    pass")], 22_000),
    "queue read": ([("ShieldedPool.vy", "queue.take(k))", "empty(bytes32[4]))")], 4_000),
    "verifier call": ([("ShieldedPool.vy", """    assert len(call) >= check.HEAD, "shape"
    last: uint256 = len(call) - 32
    check.shape(slice(call, 0, check.HEAD), len(call), extract32(call, last), pub)
    assert check.accepted(raw_call(check.VERIFIER, call, max_outsize=check.ANSWER, gas=check.VERIFY_GAS,
                                   is_static_call=True)), "proof"
""", "")], 12_000),
    "event": ([("ShieldedPool.vy", "    log Transfer(index=o.n, record=keccak256(record))\n", "")], 2_000),
}
E_TRANSFER, E_WITHDRAWAL = 110_500, 147_500
TRANSFER_CAP = 1_000_000
# A regression bound just above the measured whole real Yul settle, not a target.
PIN_TRANSFER_GAS = 2_572_000


def build(patches):
    d = tempfile.mkdtemp()
    shutil.copytree(K.SRC, os.path.join(d, "src"))
    for f, a, b in patches:
        p = os.path.join(d, "src", f)
        s = open(p).read()
        assert a in s, (f, a)
        open(p, "w").write(s.replace(a, b))
    return os.path.join(d, "src", "ShieldedPool.vy")


def steady_execution(path, withdraw=False):
    """The settle on a pool built from `path`, with a stand-in verifier of
    its own: the local EVM keeps an account warm from one top-level call to
    the next, and on chain the verifier is cold in every transaction."""
    nox = load("token.vy", 0)
    pool = boa.load(path, *K.pool_args(boa.loads(ANY)))
    boa.env.set_balance(boa.env.eoa, 10**24)
    boa.env.set_balance(pool.address, 10**24)
    boa.env.set_storage(pool.address, 1, C0)
    # Fees already accrued in both assets, as on any pool after its first payout.
    for asset in (bytes(32), bytes(12) + bytes.fromhex(nox.address[2:])):
        boa.env.set_storage(pool.address, int.from_bytes(keccak((4).to_bytes(32, "big") + asset), "big"), 1)
    for k in (C0, C0 + 1, C0 - 5):
        slot = int.from_bytes(keccak((0).to_bytes(32, "big") + (k % 8192).to_bytes(32, "big")), "big")
        boa.env.set_storage(pool.address, slot, int.from_bytes(K.word(), "big"))
    kw = {"amount_out": 10**6, "to": os.urandom(20)} if withdraw else {}
    K.settle(pool, K.record(pool, root_index=C0 - 5, **kw))
    return pool._computation.get_gas_used()


def test_pool_execution_in_total_and_by_part():
    v = boa.loads(ANY)
    v.verify(b"\0" * 32, [0] * 80)
    stand_in = v._computation.get_gas_used()
    full = steady_execution(build([]))
    e = full - stand_in
    w = steady_execution(build([]), withdraw=True) - stand_in
    print(f"\nE transfer {e:,}, withdrawal to a new account {w:,}")
    assert e <= E_TRANSFER and w <= E_WITHDRAWAL
    for name, (patches, cap) in PARTS.items():
        part = full - steady_execution(build(patches))
        print(f"  {name:46s} {part:>7,}")
        assert 0 < part <= cap, f"{name}: {part:,} over {cap:,}"


def tx_gas(data, execution):
    nz = sum(1 for b in data if b)
    z = len(data) - nz
    return max(21_000 + 16 * nz + 4 * z + execution, 21_000 + 10 * (z + 4 * nz))


@pytest.mark.parametrize("size", [8192, 12288, 16384])
@pytest.mark.parametrize("burn", [250_000, 350_000, 450_000])
def test_whole_transaction(size, burn):
    """One transfer as a whole transaction, by proof size and verifier cost."""
    pool, _ = K.deploy(verifier=load("verifier_burn.vy", burn))
    boa.env.set_balance(boa.env.eoa, 10**24)
    K.settle(pool, K.record(pool))
    K.new_tx()
    rec = K.record(pool)
    w = K.words(pool, rec, boa.env.eoa)
    call = K.call(sr.stand_in_proof(w) + os.urandom(size - 32), w)
    data = pool.settle.prepare_calldata(rec, call, boa.env.eoa, 0)
    pool.settle(rec, call, boa.env.eoa, 0)
    total = tx_gas(data, pool._computation.get_gas_used())
    print(f"\nproof {size:,} B, verifier {burn:,}: {total:,}")
    if size == 8192 and burn == 250_000:
        assert total < 600_000, "the single-transfer budget is reachable at 8 KB and 250k"
    if size == 16384 and burn == 450_000:
        assert total > 600_000, "a 16 KB proof at 450k is over the budget"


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
    slot it writes and the queue head already non-zero, the payee an existing
    account."""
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
                    for slot in (6, 7):  # queue head and tail: earlier payments already inserted
                        boa.env.set_storage(pool.address, slot, 1000)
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
                    data = pool.settle.prepare_calldata(raw, call, payee, len(fx["pays"]))
                    pool.settle(raw, call, payee, len(fx["pays"]))
                    c = pool._computation
                    out["settle", "settle"] = (c.get_gas_used(), own(c, pool.VERIFIER()), tx_gas(data, c.get_gas_used()))
                    continue
                op = operation(pool.address, raw, call, 0, vgl=REAL_VGL, cgl=REAL_CGL, pvg=REAL_PVG, fee=REAL_FEE)
                c = handle([op])
                assert not c.is_error
                at = pool.address.lower()
                val = next(x for x in tree(c) if "0x" + x.msg.code_address.hex() == at
                           and bytes(x.msg.data[:4]) == bytes.fromhex("19822f7c"))
                data = keccak(f"handleOps({OP}[],address)".encode())[:4] + encode(
                    [f"{OP}[]", "address"], [[op], boa.env.generate_address("beneficiary")])
                out["handleOps", "validateUserOp"] = (val.get_gas_used(), own(val, pool.VERIFIER()), tx_gas(data, c.get_gas_used()))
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
    root ring slot, queue head and payee written for the first time, and in
    steady state, where each of those is already non-zero. The steady state
    costs less and both stay within the regression bound."""
    first = real(verifiers.yul)["settle", "settle"]
    steady = real(verifiers.yul, steady=True)["settle", "settle"]
    print()
    for name, (e, mine, total) in (("steady state", steady), ("first writes", first)):
        print(f"real transfer, {name:12s}: E {e:,}, the pool alone {mine:,}, whole transaction (EIP-7623) {total:,}")
    assert steady[0] < first[0] and steady[2] < first[2] <= PIN_TRANSFER_GAS
    assert 0 < steady[1] < first[1] <= TRANSFER_CAP
