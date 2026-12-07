# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""End to end on a local anvil node (Prague): NOX v2 at its real snapshot
supply, the pool, and a user who deposits ETH and NOX, pays a private note
with no proof, transfers privately inserting it, and withdraws both assets
to addresses that hold nothing. Every step is a real
signed transaction sent over JSON-RPC to the node, and each receipt's gas
is recorded. Nothing leaves the machine: the node is spawned here, on
localhost, with anvil's published development accounts. Skipped unless
anvil is found (NOX_ANVIL, or anvil on PATH). These flows use the stand-in
verifier that accepts keccak256 of the 80 public words; the pool verifier,
the Yul verifier behind its entry, is deployed by raw creation
code and settles the real proof of vectors/settle on a second node with
chain id 1. Run with -s to print the gas."""

import os

import pytest
from eth_abi import decode
from eth_hash.auto import keccak

import ref_change as ch
import kit as K
import ref_poseidon as pos
import ref_record as sr
from conftest import HERE
from node import ANVIL, spawn
from test_verifier import load_fixture, pinned, record

SUPPLY = 795_461_437_198_953_677_663_408_004  # the old token's supply at the snapshot block
U = sr.UNIT

pytestmark = pytest.mark.skipif(not ANVIL, reason="anvil not installed")


@pytest.fixture(scope="module")
def node():
    proc, client = spawn()
    try:
        yield client
    finally:
        proc.terminate()
        proc.wait()


def test_lone_transfer_end_to_end(node):
    me = node.acct.address
    stub = node.deploy(os.path.join(HERE, "harness", "verifier_stub.vy"), [], [])
    v = node.deploy(os.path.join(HERE, "harness", "pin.vy"), ["address"], [stub])
    nox = node.deploy(os.path.join(HERE, "harness", "NoxToken.vy"), ["string", "string", "uint8", "uint256", "address"],
                      ["NOX", "NOX", 18, SUPPLY, me])
    pool = node.pool(v, K.RECEIVER)
    assert node.call(nox, "totalSupply()", [], [], ["uint256"])[0] == SUPPLY
    roots = [K.EMPTY_ROOT]
    pool_b, me_b, tok = bytes.fromhex(pool[2:]), bytes.fromhex(me[2:]), bytes.fromhex(nox[2:])

    def settle(value=0, root_index=None, k=0, **kw):
        n = len(roots) - 1
        i = n if root_index is None else root_index
        rec = sr.encode({"insert_index": n, "root_index": i, "new_root": K.word(), "nf0": K.word(), "nf1": K.word(),
                         "cm0": K.word(), "cm1": K.word(), "cm2": K.word(), "relay": 0, "tip": 0, "amount_in": 0,
                         "amount_out": 0, "asset": bytes(20), "counterparty": bytes(20),
                         "notes": os.urandom(sr.NOTES), **kw})
        head = node.call(pool, "head()", [], [], ["uint256"])[0]
        q = [node.call(pool, "queued(uint256)", ["uint256"], [head + j], ["bytes32"])[0] if j < k else bytes(32)
             for j in range(4)]
        words = sr.public_words(rec, node.chain_id, pool_b, me_b, roots[n], roots[i], q)
        receipt = node.tx(pool, "settle(bytes,bytes,address,uint256)", ["bytes", "bytes", "address", "uint256"],
                          [rec, K.call(sr.stand_in_proof(words), words), me, k], value)
        roots.append(rec[sr.span("new_root")])
        return int(receipt["gasUsed"], 16)

    table = {}
    table["deposit ETH"] = settle(value=K.gross(2 * 10**9), amount_in=2 * 10**9, counterparty=me_b)
    node.tx(nox, "approve(address,uint256)", ["address", "uint256"], [pool, K.gross(2 * 10**9)])
    table["deposit NOX"] = settle(amount_in=10**9, asset=tok, counterparty=me_b)
    t = [21, 22, 23, 24]
    paid = node.tx(pool, "pay(address,uint256,uint256[4],bytes)", ["address", "uint256", "uint256[4]", "bytes"],
                   [K.EMPTY, 10**8, t, os.urandom(1186)], K.gross(10**8))
    table["pay ETH, no proof"] = int(paid["gasUsed"], 16)
    paid = node.tx(pool, "pay(address,uint256,uint256[4],bytes)", ["address", "uint256", "uint256[4]", "bytes"],
                   [nox, 10**8, t, os.urandom(1186)])
    table["pay NOX, no proof"] = int(paid["gasUsed"], 16)
    assert node.call(pool, "queued(uint256)", ["uint256"], [0], ["bytes32"])[0] == K.word(K.commit(t, 10**8, bytes(20)))
    table["private transfer"] = settle(root_index=1)
    table["private transfer inserting 2 payments"] = settle(root_index=1, k=2)
    assert node.call(pool, "head()", [], [], ["uint256"])[0] == 2
    empty_eth, empty_nox = os.urandom(20), os.urandom(20)
    table["withdraw ETH to an empty address"] = settle(amount_out=10**9, counterparty=empty_eth)
    table["withdraw NOX to an empty address"] = settle(amount_out=4 * 10**8, asset=tok, counterparty=empty_nox)
    assert node.call(pool, "count()", [], [], ["uint256"])[0] == 6
    assert int(node.rpc("eth_getBalance", "0x" + empty_eth.hex(), "latest"), 16) == K.net(10**9)
    assert node.call(nox, "balanceOf(address)", ["address"], ["0x" + empty_nox.hex()], ["uint256"])[0] == K.net(4 * 10**8)
    assert node.call(pool, "fees(address)", ["address"], [nox], ["uint256"])[0] == (10**9 + 10**8 + 4 * 10**8) * K.FEE_PER_UNIT
    print("\nlocal anvil, whole transactions (stand-in verifier, 32-byte proof in the verifier calldata):")
    for k, g in table.items():
        print(f"  {k:36s} {g:>9,}")


def test_fresh_sync_from_chain_data_alone(node):
    """A wallet with nothing but the node rebuilds every record, the spent set
    and the Poseidon2 note tree itself from the pool's logs and the
    transactions' calldata, each record checked against the hash its event
    carries, and every root it computes equal to the pool's; and the sender,
    holding only its spending secret, finds every change note it made."""
    me = node.acct.address
    stub = node.deploy(os.path.join(HERE, "harness", "verifier_stub.vy"), [], [])
    v = node.deploy(os.path.join(HERE, "harness", "pin.vy"), ["address"], [stub])
    pool = node.pool(v, K.RECEIVER)
    pool_b, me_b, roots, sent = bytes.fromhex(pool[2:]), bytes.fromhex(me[2:]), [K.EMPTY_ROOT], []
    honest, sk = pos.Tree(), [int.from_bytes(os.urandom(8), "big") % sr.P for _ in range(4)]
    nk, pk = ch.keys(sk)
    for k in range(6):
        n = len(roots) - 1
        kw = {"amount_in": 10**9, "counterparty": me_b} if k == 0 else {}
        nf0, nf1, rho0 = K.word(), K.word(), [k + 1] * 3
        cms = ch.outputs(nk, pk, [9] * 4, nf0, nf1, [k, 100 + k, 200 + k], bytes(20), rho0)
        rec = sr.encode({"insert_index": n, "root_index": max(0, n - 2), "new_root": honest.insert(*cms),
                         "nf0": nf0, "nf1": nf1, "cm0": cms[0], "cm1": cms[1], "cm2": cms[2],
                         "relay": 0, "tip": 0,
                         "amount_in": 0, "amount_out": 0, "asset": bytes(20), "counterparty": bytes(20),
                         "notes": bytes(sr.NOTES), **kw})
        rec = rec[: sr.HEADER] + os.urandom(sr.PAYMENT) + ch.sealed(nk, rec[: sr.HEADER], [k, 100 + k, 200 + k])
        words = sr.public_words(rec, node.chain_id, pool_b, me_b, roots[n], roots[max(0, n - 2)])
        node.tx(pool, "settle(bytes,bytes,address,uint256)", ["bytes", "bytes", "address", "uint256"],
                [rec, K.call(sr.stand_in_proof(words), words), me, 0], K.gross(10**9) if k == 0 else 0)
        roots.append(rec[sr.span("new_root")])
        sent.append(rec)

    # A fresh wallet: only the node's logs and transactions from here on.
    topic = "0x" + keccak(b"Transfer(uint256,bytes32)").hex()
    logs = node.rpc("eth_getLogs", {"address": pool, "fromBlock": "0x0", "toBlock": "latest", "topics": [topic]})
    rebuilt, rebuilt_roots = [], [node.call(pool, "root(uint256)", ["uint256"], [0], ["bytes32"])[0]]
    for log in logs:
        tx = node.rpc("eth_getTransactionByHash", log["transactionHash"])
        record, _, _, _ = decode(["bytes", "bytes", "address", "uint256"], bytes.fromhex(tx["input"][10:]))
        assert int(log["topics"][1], 16) == len(rebuilt), "events arrive in index order"
        assert keccak(record) == bytes.fromhex(log["data"][2:]), "calldata is the record the pool accepted"
        rebuilt.append(record)
        rebuilt_roots.append(record[sr.span("new_root")])
    assert rebuilt == sent
    tree = pos.Tree()
    assert tree.root() == rebuilt_roots[0]
    for i, record in enumerate(rebuilt):
        assert tree.insert(*(record[sr.span(f"cm{j}")] for j in range(3))) == rebuilt_roots[i + 1]
    count = node.call(pool, "count()", [], [], ["uint256"])[0]
    assert count == len(rebuilt)
    for i in range(count + 1):
        assert node.call(pool, "root(uint256)", ["uint256"], [i], ["bytes32"])[0] == rebuilt_roots[i]
    for record in rebuilt:
        for nf in (record[sr.span("nf0")], record[sr.span("nf1")]):
            assert node.call(pool, "spent(bytes32)", ["bytes32"], [nf], ["bool"])[0]
    found = ch.scan(sk, rebuilt)
    assert [f["value"] for f in found] == [v for k in range(6) for v in (100 + k, 200 + k)]
    assert [f["position"] for f in found] == [8 * k + 4 + j for k in range(6) for j in (1, 2)]


def test_a_real_settlement_through_the_yul_verifier():
    """The 14 Yul parts and the Yul verifier sent as raw creation code, the
    entry pinning them and the pool pinning the code hash of the entry: the
    pinned proof verifies by eth_call and a changed word reverts, and the
    real settlement, its two payments made with `pay`, settles in one signed
    transaction."""
    fx, proof = load_fixture(os.path.join(HERE, "vectors", "settle"))
    proc, node = spawn("--chain-id", str(fx["chain_id"]))
    try:
        entry, _ = node.yul_verifier()
        words, pin = pinned()
        assert node.call(entry, "verify(bytes,uint256[80])", ["bytes", "uint256[80]"], [pin, words], ["bool"])[0]
        words[46] += 1
        with pytest.raises(RuntimeError):
            node.call(entry, "verify(bytes,uint256[80])", ["bytes", "uint256[80]"], [pin, words], ["bool"])
        pool = node.pool_at(entry, fx, K.RECEIVER)
        for p in fx["pays"]:
            node.tx(pool, "pay(address,uint256,uint256[4],bytes)", ["address", "uint256", "uint256[4]", "bytes"],
                    [K.EMPTY, p["units"], p["t"], os.urandom(1186)], K.gross(p["units"]))
        r = node.tx(pool, "settle(bytes,bytes,address,uint256)", ["bytes", "bytes", "address", "uint256"],
                    [record(fx), K.call(proof, fx["words"]), "0x" + fx["payee"], 2])
        assert node.call(pool, "count()", [], [], ["uint256"])[0] == fx["count"] + 1
        assert int(node.rpc("eth_getBalance", "0x" + fx["payee"], "latest"), 16) == 15 * sr.UNIT
        print(f"\nlocal anvil, real settle through the Yul verifier: {int(r['gasUsed'], 16):,} gas")
    finally:
        proc.terminate()
        proc.wait()
