# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""contracts/script/plan.py, on the local EVM only: the 18
deployments (the 14 Yul parts, the Yul verifier, the entry, the Poseidon2,
the pool) land at the predicted addresses with the planned code, the entry
holds the planned Yul verifier, the pool pins the entry and the Poseidon2
and carries the configured fee receiver, the planned Poseidon2 hashes as
the reference does, the planned entry verifies the pinned proof, a changed
code anywhere fails the self-check, and a configuration that could not be
what it claims is refused. Nothing is sent anywhere."""

import os
import sys

import boa
import pytest
from eth_hash.auto import keccak

import kit as K
from conftest import HERE

sys.path.insert(0, os.path.join(HERE, "..", "script"))
import plan  # noqa: E402


def config(**kw):
    cfg = {"chain_id": 1, "deployer": "0x" + "ab" * 20, "nonce": 3, "fee_receiver": "0x" + "fe" * 20}
    cfg.update(kw)
    return cfg


@pytest.fixture(scope="module")
def planned():
    cfg = config()
    return cfg, plan.plan(cfg)


def test_the_plan_deploys_what_it_predicts(planned):
    cfg, p = planned
    txs = p["transactions"]
    assert len(txs) == 18 and [t["nonce"] for t in txs] == list(range(3, 21))
    assert [t["name"] for t in txs][-4:] == ["T1VerifierYul", "entry", "Poseidon2", "ShieldedPool"]
    assert all(t["to"] is None and t["value"] == 0 for t in txs)
    assert p["entry_point"] == K.ENTRY_POINT and p["after"][0]["name"] == "stake"
    with boa.env.anchor():
        K.entry_point()
        for tx in txs:
            boa.env.evm.vm.state.set_nonce(bytes.fromhex(tx["from"][2:]), tx["nonce"])
            addr, c = boa.env.deploy(sender=tx["from"], bytecode=bytes.fromhex(tx["data"][2:]))
            assert not c.is_error and str(addr).lower() == p["contracts"][tx["name"]]["address"].lower()
        assert plan.self_check(p, boa.env.get_code)
        pool = boa.load_partial(os.path.join(K.SRC, "ShieldedPool.vy")).at(p["pool"])
        assert pool.VERIFIER() == p["verifier"] == p["contracts"]["T1VerifierYul"]["address"]
        assert pool.POSEIDON() == p["poseidon"]
        entry = boa.load_partial(os.path.join(K.ROOT, "verifier", "entry.vy")).at(p["entry"])
        assert entry.VERIFIER() == p["verifier"]
        assert len(set(p["yul_parts"])) == 14
        from test_verifier import pinned
        assert entry.verify(*reversed(pinned()))
        assert keccak(boa.env.get_code(p["poseidon"])) == K.POSEIDON_CODEHASH
        assert pool.FEE_RECEIVER().lower() == cfg["fee_receiver"] and pool.FEE_BPS() == 30
        t = [11, 12, 13, 14]
        boa.env.set_balance(boa.env.eoa, K.gross(3))
        pool.pay(K.EMPTY, 3, t, b"\0" * 1186, value=K.gross(3))
        assert pool.queued(0) == K.word(K.commit(t, 3, bytes(20)))
        assert pool.EMPTY_ROOT() == K.EMPTY_ROOT and pool.count() == 0
        part = p["contracts"]["T1Fri"]["address"]
        boa.env.set_code(part, boa.env.get_code(part) + b"\0")
        assert not plan.self_check(p, boa.env.get_code)


def test_the_creation_code_is_the_committed_code(planned):
    """contracts/deploy/hashes.json: the 18 creation codes this tree builds,
    and those of the plan, are the committed ones; a changed byte is seen."""
    sys.path.insert(0, os.path.join(HERE, "..", "deploy"))
    import hashes
    _, p = planned
    assert hashes.differences(p) == []
    assert len(hashes.committed()["creation"]) == 18
    assert hashes.committed()["vyper_settings"] == plan.VYPER_SETTINGS == ["--evm-version", "prague", "-O", "gas"]
    tx = dict(p["transactions"][17])
    tx["data"] = tx["data"][:200] + ("0" if tx["data"][200] != "0" else "1") + tx["data"][201:]
    bad = hashes.differences({"transactions": p["transactions"][:17] + [tx]})
    assert bad == ["ShieldedPool: the planned creation code is not the committed code"]


@pytest.mark.parametrize("bad,reason", [
    ({"deployer": "0x12"}, "20 bytes"),
    ({"nonce": -1}, "nonce"),
    ({"fee_receiver": "0x" + "00" * 20}, "zero address"),
    ({"fee_receiver": "0x12"}, "20 bytes"),
])
def test_refused_configurations(bad, reason):
    with pytest.raises(plan.PlanError, match=reason):
        plan.plan(config(**bad))
