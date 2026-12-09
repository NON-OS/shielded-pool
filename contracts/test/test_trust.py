# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""No one is needed. The pool has no role, keeper, oracle or upgrade path:
every state-changing entry is open to any account, and nothing it holds can
be changed after deployment, nor any verifier code but the pinned build
run. And one user alone, with every other user
gone, deposits, pays, transfers, withdraws and claims."""

import json
import os
import sys
import subprocess

import boa

import kit as K
import ref_record as sr
import verifiers
from conftest import load, load_path

U = sr.UNIT


def abi():
    out = subprocess.run([sys.executable, "-m", "vyper", "-p", K.SRC, "-f", "abi", os.path.join(K.SRC, "ShieldedPool.vy")],
                         capture_output=True, text=True, check=True).stdout
    return json.loads(out)


def test_only_the_open_entries_change_state():
    entries = abi()
    changing = {e["name"] for e in entries if e["type"] == "function" and e["stateMutability"] not in ("view", "pure")}
    assert changing == {"settle", "pay", "claim", "send_fees", "validateUserOp", "stake"}
    assert not any(e["type"] in ("fallback", "receive") for e in entries), "nothing receives ETH outside an entry"
    ctor = next(e for e in entries if e["type"] == "constructor")
    assert [i["name"] for i in ctor["inputs"]] == ["entry", "entry_codehash", "poseidon", "poseidon_codehash",
                                                   "fee_receiver", "entry_point", "entry_point_codehash"]


def test_no_entry_is_restricted_to_a_caller():
    """Every entry works from any account. The one msg.sender check is that
    validateUserOp is called by the EntryPoint, a contract pinned by code hash
    at deployment: ERC-4337 requires it, and no account holds that role."""
    read = lambda f: open(os.path.join(K.SRC, f)).read()
    modules = "".join(read(f) for f in os.listdir(K.SRC) if f.endswith(".vy") and f != "ShieldedPool.vy")
    assert "msg.sender ==" not in modules
    src = read("ShieldedPool.vy")
    assert src.count("msg.sender ==") == 1 and 'assert msg.sender == ENTRY_POINT, "entry point"' in src


def test_one_user_alone():
    nox = load("token.vy", 0)
    pool, _ = K.deploy()
    alone = boa.env.generate_address("alone")
    boa.env.set_balance(alone, 10**24)
    nox.mint(alone, K.gross(10**6))
    me = bytes.fromhex(alone[2:])
    with boa.env.prank(alone):
        nox.approve(pool.address, K.gross(10**6))
    tok = bytes.fromhex(nox.address[2:])

    def settle(value=0, **kw):
        K.settle(pool, K.record(pool, **kw), payee=alone, value=value, sender=alone)
        K.new_tx()

    settle(value=K.gross(5 * 10**6), amount_in=5 * 10**6, to=me)
    settle(amount_in=10**6, asset=tok, to=me)
    for _ in range(20):
        settle(relay=1, root_index=max(0, pool.count() - 8191))
    pool.pay(K.EMPTY, 3, [5, 6, 7, 8], os.urandom(1186), value=K.gross(3), sender=alone)
    K.settle(pool, K.record(pool), idx=[0], payee=alone, sender=alone)
    K.new_tx()
    assert pool.tail() == 1 and pool.queued(0) == bytes(32)
    out = os.urandom(20)
    settle(amount_out=4 * 10**6, to=out)
    settle(amount_out=10**6, asset=tok, to=out)
    assert boa.env.get_balance("0x" + out.hex()) == K.net(4 * 10**6)
    assert nox.balanceOf("0x" + out.hex()) == K.net(10**6)
    assert pool.count() == 25


def test_honest_roots_rebuild_from_the_records_alone():
    """Records whose new roots are the Poseidon2 inserts of their commitments,
    settled one by one; the tree recomputed from the records alone gives every
    root the pool holds, the empty root first."""
    import ref_poseidon as pos
    pool, _ = K.deploy()
    boa.env.set_balance(boa.env.eoa, 10**24)
    honest, sent = pos.Tree(), []
    for _ in range(5):
        cms = [K.word() for _ in range(3)]
        raw = bytearray(K.record(pool))
        for j in range(3):
            raw[sr.span(f"cm{j}")] = cms[j]
        raw[sr.span("new_root")] = honest.insert(*cms)
        K.settle(pool, bytes(raw))
        sent.append(bytes(raw))
    tree = pos.Tree()
    assert pool.root(0) == tree.root()
    for i, raw in enumerate(sent):
        assert pool.root(i + 1) == tree.insert(*(raw[sr.span(f"cm{j}")] for j in range(3)))


def test_no_pool_takes_another_entry_or_verifier_code():
    """The pool checks the code hash of the entry, and the entry refuses any
    part or verifier but the pinned build, so no pool runs other code."""
    parts, v = verifiers.yul_parts()
    entry = load_path(verifiers.ENTRY, v, parts)
    args = list(K.pool_args(entry))
    args[1] = b"\x01" * 32
    with boa.reverts("entry code"):
        load_path(os.path.join(K.SRC, "ShieldedPool.vy"), *args)
    swapped = list(parts)
    swapped[0], swapped[1] = swapped[1], swapped[0]
    with boa.reverts("part code"):
        load_path(verifiers.ENTRY, v, swapped)
    other = verifiers.yul_parts()[1]
    boa.env.set_code(other, boa.env.get_code(other) + b"\x00")
    with boa.reverts():
        load_path(verifiers.ENTRY, other, parts)
    pool, _ = K.deploy(verifier=entry)
    assert pool.VERIFIER() == v == entry.VERIFIER()
