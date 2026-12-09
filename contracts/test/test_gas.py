# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The gas of one private transfer on ShieldedPool. The pool's own
execution E is pinned in total and by part, in steady state: the ring slot
already written, one pending note inserted, a stand-in verifier that
accepts anything, its own cost subtracted. Each part is measured by
compiling the pool without it. The whole transaction, by the EIP-7623
formula, is measured for a range of proof sizes and verifier costs with a
stand-in that burns the modelled execution. test_gas_real.py measures the
real proofs. Run with -s to print."""

import os
import shutil
import tempfile

import boa
import pytest
from eth_hash.auto import keccak

import kit as K
import ref_record as sr
from conftest import load, load_path, load_source

ANY = """
# pragma version 0.4.3
@external
@view
def verify(proof: Bytes[16384], pub: uint256[80]) -> bool:
    return True
"""
C0, Q0 = 100_000, 5_000
# part name -> (patches that remove it, cap in gas)
PARTS = {
    "nullifier writes": ([("spend.vy", "    self.spent[nf] = True", "    pass")], 41_000),
    "root ring write and count": ([("ring.vy", "    self.ring[(n + 1) % RING] = new_root\n    self.count = n + 1",
                                    "    pass")], 8_500),
    "public words and their check against the call": ([("ShieldedPool.vy",
                       "    pub: uint256[st.PUB] = st.words(payee, o.r_old, o.r_mem, o.w, c, queue.take(idx))",
                       "    q: bytes32[4] = queue.take(idx)\n    pub: uint256[st.PUB] = empty(uint256[st.PUB])"),
                      ("check.vy", '    assert keccak256(slice(head, WORDS_AT, 32 * st.PUB)) == keccak256(abi_encode(pub)), "words"',
                       "    pass")], 22_000),
    # The same pool, settling with no note named: the words then bind zero leaves.
    "queue read and clear, one note": (None, 6_000),
    "verifier call": ([("ShieldedPool.vy", """    assert len(call) >= check.HEAD, "shape"
    last: uint256 = len(call) - 32
    check.shape(slice(call, 0, check.HEAD), len(call), extract32(call, last), pub)
    # A refusing verifier may revert: the call does not pass that on, so a
    # proof that fails is refused here as "proof", whatever the verifier did.
    ok: bool = False
    answer: Bytes[check.ANSWER] = b""
    ok, answer = raw_call(check.VERIFIER, call, max_outsize=check.ANSWER, gas=check.VERIFY_GAS,
                          is_static_call=True, revert_on_failure=False)
    assert ok and check.accepted(answer), "proof"
""", "")], 12_000),
    "event": ([("ShieldedPool.vy", "    log Transfer(index=o.n, record=keccak256(record))\n", "")], 2_000),
}
E_TRANSFER, E_WITHDRAWAL = 126_500, 166_500


def build(patches):
    d = tempfile.mkdtemp()
    shutil.copytree(K.SRC, os.path.join(d, "src"))
    for f, a, b in patches:
        p = os.path.join(d, "src", f)
        s = open(p).read()
        assert a in s, (f, a)
        open(p, "w").write(s.replace(a, b))
    return os.path.join(d, "src", "ShieldedPool.vy")


def steady_execution(path, withdraw=False, insert=True):
    """The settle on a pool built from `path`, with a stand-in verifier of
    its own: the local EVM keeps an account warm from one top-level call to
    the next, and on chain the verifier is cold in every transaction."""
    nox = load("token.vy", 0)
    pool = load_path(path, *K.pool_args(load_source(ANY)))
    boa.env.set_balance(boa.env.eoa, 10**24)
    boa.env.set_balance(pool.address, 10**24)
    boa.env.set_storage(pool.address, 1, C0)
    # Fees already accrued in both assets, as on any pool after its first payout.
    for asset in (bytes(32), bytes(12) + bytes.fromhex(nox.address[2:])):
        boa.env.set_storage(pool.address, int.from_bytes(keccak((4).to_bytes(32, "big") + asset), "big"), 1)
    for k in (C0, C0 + 1, C0 - 5):
        slot = int.from_bytes(keccak((0).to_bytes(32, "big") + (k % 8192).to_bytes(32, "big")), "big")
        boa.env.set_storage(pool.address, slot, int.from_bytes(K.word(), "big"))
    # One pending note, paid earlier: queued[Q0] (slot 5) and the tail (slot 6).
    boa.env.set_storage(pool.address, int.from_bytes(keccak((5).to_bytes(32, "big") + Q0.to_bytes(32, "big")), "big"),
                        int.from_bytes(K.word(), "big"))
    boa.env.set_storage(pool.address, 6, Q0 + 1)
    kw = {"amount_out": 10**6, "to": os.urandom(20)} if withdraw else {}
    K.settle(pool, K.record(pool, root_index=C0 - 5, **kw), idx=[Q0] if insert else [])
    return pool._computation.get_gas_used()


def test_pool_execution_in_total_and_by_part():
    v = load_source(ANY)
    v.verify(b"\0" * 32, [0] * 80)
    stand_in = v._computation.get_gas_used()
    full = steady_execution(build([]))
    e = full - stand_in
    w = steady_execution(build([]), withdraw=True) - stand_in
    print(f"\nE transfer {e:,}, withdrawal to a new account {w:,}")
    assert e <= E_TRANSFER and w <= E_WITHDRAWAL
    for name, (patches, cap) in PARTS.items():
        part = full - (steady_execution(build(patches)) if patches else steady_execution(build([]), insert=False))
        print(f"  {name:46s} {part:>7,}")
        assert 0 < part <= cap, f"{name}: {part:,} over {cap:,}"


def tx_gas(data, execution, refund=0):
    """The gas a transaction pays: the standard price less the refund, at
    most a fifth of it (EIP-3529), or the EIP-7623 floor if that is more."""
    nz = sum(1 for b in data if b)
    z = len(data) - nz
    used = 21_000 + 16 * nz + 4 * z + execution
    return max(used - min(refund, used // 5), 21_000 + 10 * (z + 4 * nz))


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
    data = pool.settle.prepare_calldata(rec, call, boa.env.eoa, [])
    pool.settle(rec, call, boa.env.eoa, [])
    total = tx_gas(data, pool._computation.get_gas_used())
    print(f"\nproof {size:,} B, verifier {burn:,}: {total:,}")
    if size == 8192 and burn == 250_000:
        assert total < 600_000, "the single-transfer budget is reachable at 8 KB and 250k"
    if size == 16384 and burn == 450_000:
        assert total > 600_000, "a 16 KB proof at 450k is over the budget"
