# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The pool with the real format 8 transfer verifier (contracts/verifier,
from NON-OS/STARKs 472ebd1) and real proofs.

The pinned proof (vectors/t1_pin, NON-OS/STARKs spec/t1) verifies through
the Yul verifier behind the entry and through the Vyper reference against
its 80 words, and a changed word is refused by both.

A full settlement (vectors/settle, built and proved by the wallet core): an
ETH transfer for a pool at a fixed address on chain 1 that spends two notes of a two-subtree tree and inserts
two queued payments with its three outputs. The pool's ring is set to the
tree's root at count 2; the two payments are made with `pay`, so the pool's
own Poseidon2 commitments are the queued leaves the proof binds. The
reference model's 80 words for the record are the proof's."""

import json
import os

import boa
import pytest
from eth_abi import encode
from eth_hash.auto import keccak

import kit as K
import ref_record as sr
import verifiers

HERE = os.path.dirname(os.path.abspath(__file__))
PIN = os.path.join(HERE, "vectors", "t1_pin")
FIX = os.path.join(HERE, "vectors", "settle")


def verifier():
    """The pool verifier: the Yul verifier behind the thin entry."""
    return verifiers.yul()


def pinned():
    """The 80 words of the pinned proof and its bytes."""
    with open(os.path.join(PIN, "words.json")) as f:
        words = [int(x) for x in json.load(f)["words"]]
    with open(os.path.join(PIN, "proof.bin"), "rb") as f:
        return words, f.read()


def word(words, at):
    return K.word(words[at:at + 4])


def address(words, at):
    return sum(w << (32 * i) for i, w in enumerate(words[at:at + 5])).to_bytes(20, "big")


def record(fx):
    """The 1,506-byte record whose fields are the fixture's words."""
    w = fx["words"]
    asset = (w[48] | w[49] << 56 | w[50] << 112).to_bytes(20, "big")
    return sr.encode({"insert_index": w[23], "root_index": fx["root_index"], "new_root": word(w, 19),
                      "nf0": word(w, 24), "nf1": word(w, 28), "cm0": word(w, 32), "cm1": word(w, 36),
                      "cm2": word(w, 40), "relay": w[44], "tip": w[45], "amount_in": w[46], "amount_out": w[47],
                      "asset": asset, "counterparty": address(w, 51), "notes": bytes.fromhex(fx["notes"])})


def load_fixture(path):
    """A fixture's json and proof bytes."""
    with open(os.path.join(path, "settle.json")) as f:
        fx = json.load(f)
    with open(os.path.join(path, "proof.bin"), "rb") as f:
        return fx, f.read()


def place(pool, fx):
    """The pool's ring at the fixture's count, its root R_old (words 11..14)."""
    boa.env.set_storage(pool.address, 1, fx["count"])
    slot = int.from_bytes(keccak((0).to_bytes(32, "big") + fx["count"].to_bytes(32, "big")), "big")
    boa.env.set_storage(pool.address, slot, int.from_bytes(word(fx["words"], 11), "big"))


@pytest.fixture(scope="module")
def world():
    fx, proof = load_fixture(FIX)
    boa.env.evm.patch.chain_id = fx["chain_id"]
    v = verifier()
    pool, _ = K.deploy(verifier=v, override_address="0x" + fx["pool"])
    place(pool, fx)
    boa.env.set_balance(boa.env.eoa, 10**24)
    for p in fx["pays"]:
        pool.pay(K.EMPTY, p["units"], p["t"], os.urandom(1186), value=K.gross(p["units"]))
    return fx, proof, pool, v


@pytest.mark.parametrize("make", [verifiers.yul, verifiers.vyper], ids=["yul", "vyper"])
def test_the_pinned_proof_verifies_and_a_changed_word_does_not(make):
    words, proof = pinned()
    v = make()
    assert v.verify(proof, words)
    print(f"\nT1 verify ({make.__name__}), {len(proof):,}-byte proof: E {v._computation.get_gas_used():,}")
    words[46] += 1
    with boa.reverts():
        assert not v.verify(proof, words)


def test_the_pools_words_are_the_proofs(world):
    fx, _, pool, _ = world
    w = fx["words"]
    assert [pool.queued(i) for i in range(2)] == [word(w, 64), word(w, 68)]
    assert pool.root(fx["count"]) == word(w, 11) == word(w, 15)
    q = K.queued(pool, len(fx["pays"]))
    assert K.public_words(record(fx), fx["chain_id"], bytes.fromhex(fx["pool"]), bytes.fromhex(fx["payee"]),
                          word(w, 11), word(w, 15), q) == w


@pytest.mark.parametrize("change", ["proof", "payee", "ciphertext", "k"])
def test_a_changed_input_is_refused(world, change):
    fx, proof, pool, _ = world
    raw, payee, k = bytearray(record(fx)), "0x" + fx["payee"], 2
    proof = bytearray(proof)
    if change == "proof":
        proof[30000] ^= 1
    elif change == "payee":
        payee = "0x" + "71" * 20
    elif change == "ciphertext":
        raw[-1] ^= 1
    else:
        k = 1
    with boa.env.anchor(), boa.reverts():
        pool.settle(bytes(raw), bytes(proof), payee, k)


def test_a_real_proof_settles(world):
    fx, proof, pool, _ = world
    raw, payee = record(fx), "0x" + fx["payee"]
    with boa.env.anchor():
        pool.settle(raw, proof, payee, 2)
        e = pool._computation.get_gas_used()
        assert pool.count() == fx["count"] + 1 and pool.root(fx["count"] + 1) == word(fx["words"], 19)
        assert pool.head() == 2
        assert pool.spent(word(fx["words"], 24)) and pool.spent(word(fx["words"], 28))
        assert boa.env.get_balance(payee) == 15 * sr.UNIT
        data = keccak(b"settle(bytes,bytes,address,uint256)")[:4] + encode(
            ["bytes", "bytes", "address", "uint256"], [raw, proof, payee, 2])
        z = data.count(0)
        total = 21000 + max(4 * z + 16 * (len(data) - z) + e, 10 * z + 40 * (len(data) - z))
        print(f"\nsettle with the Yul verifier: E {e:,}, calldata {len(data):,} B, EIP-7623 total {total:,}")
        K.new_tx()
        with boa.reverts("stale"):
            pool.settle(raw, proof, payee, 0)


@pytest.mark.parametrize("name,inputs,outputs", [
    ("settle", (500, 300), (200, 300, 285)),
    ("withdraw", (100_000_000, 1_000), (200, 300, 500)),
])
def test_the_tree_model_gives_the_proofs_roots(name, inputs, outputs):
    """The wallet's tree (ref_poseidon.Tree) rebuilds both fixtures' R_old
    and R' from their leaves: the two spent notes at positions 5 and 9 (owner
    tags of sk [1, 2, 3, 4] with the three-lane r [pos, 1, 2]), then the
    subtree of the transfer: its queued leaves and its outputs."""
    import ref_notes as sn
    import ref_poseidon as pos
    fx, _ = load_fixture(os.path.join(HERE, "vectors", name))
    w, zero = fx["words"], bytes(32)
    _, pk = sn.keys([1, 2, 3, 4])
    spent = [K.word(K.commit(sn.owner_tag(pk, [p, 1, 2]), v, bytes(20))) for p, v in zip((5, 9), inputs)]
    tree = pos.Tree()
    tree.insert(zero, spent[0], zero)
    tree.insert(zero, zero, zero, q=[zero, spent[1]])
    assert tree.root() == word(w, 11)
    outs = [K.word(K.commit([s, s + 1, s + 2, s + 3], v, bytes(20))) for s, v in zip((20, 40, 60), outputs)]
    assert outs == [word(w, 32 + 4 * j) for j in range(3)]
    assert tree.insert(*outs, q=[word(w, 64 + 4 * j) for j in range(4)]) == word(w, 19)
