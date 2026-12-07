# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The note hashes of the wallet against the pinned vectors of NON-OS/STARKs,
the commitment of the Poseidon2 runtime the pool calls against both, and
the roots of the real proof fixtures rebuilt from their leaves."""

import json
import os
import random

import boa
import pytest

import kit as K
import ref_notes as sn
import ref_poseidon as pos
from conftest import HERE
from test_verifier import load_fixture, word

COMMIT_ABI = json.dumps([{"type": "function", "name": "commit", "stateMutability": "pure", "inputs": [
    {"type": "uint256[4]", "name": "t"}, {"type": "uint256", "name": "v"}, {"type": "uint256[3]", "name": "a"}],
    "outputs": [{"type": "uint256[4]", "name": ""}]}])


def vectors():
    with open(os.path.join(HERE, "vectors", "notes", "vectors.json")) as f:
        return json.load(f)


def test_the_note_hashes_match_the_transfer_air():
    """nk, pk, the owner tag, the commitment, nf and a dummy nf, as the
    transfer AIR computes them; the hashes of the wallet give the same."""
    v = vectors()
    for c in v["notes"]:
        nk, pk = sn.keys(c["sk"])
        t = sn.owner_tag(pk, c["r"])
        cm = sn.commit_limbs(t, c["v"], c["asset"])
        assert [nk, pk, t, cm] == [c["nk"], c["pk"], c["t"], c["cm"]]
        assert pos.from_word(sn.nullifier(nk, pos.to_word(cm), c["pos"])) == c["nf"]
    for c in v["dummies"]:
        assert pos.from_word(sn.dummy_nullifier(c["seed"])) == c["nf"]
    assert len(v["notes"]) >= 3 and any(c["asset"] != [0, 0, 0] for c in v["notes"])


def test_an_address_commits_as_its_three_limbs():
    """A 20-byte asset is the limbs the vectors give: 56, 56 and 48 bits,
    low first, the top limb under the commitment tag in lane 7."""
    t = [1, 2, 3, 4]
    a = bytes.fromhex("ffffffffffff" + "00" * 7 + "01" + "00" * 6)
    limbs = [1 << 48, 0, (1 << 48) - 1]
    assert sn.note_commit(t, 9, a) == sn.commit_limbs(t, 9, limbs) == pos.node(t, [9, 1 << 48, 0, (1 << 49) - 1])
    with pytest.raises(AssertionError):
        sn.commit_limbs(t, 9, [0, 0, 1 << 48])


def test_the_poseidon2_commit_is_the_reference_and_refuses_a_wide_input():
    """commit(t, v, asset) of the pinned runtime gives every vector and random
    inputs as the reference does, and refuses a lane of t at or above p, a
    value at or above 2^61 and a limb past its width."""
    p2 = boa.loads_abi(COMMIT_ABI, name="Poseidon2").at(K.poseidon())
    cases = [(c["t"], c["v"], c["asset"]) for c in vectors()["notes"]]
    rng = random.Random(7)
    cases += [([rng.randrange(pos.P) for _ in range(4)], rng.randrange(1 << 61),
               [rng.randrange(1 << 56), rng.randrange(1 << 56), rng.randrange(1 << 48)]) for _ in range(8)]
    for t, v, a in cases:
        assert list(p2.commit(t, v, a)) == sn.commit_limbs(t, v, a)
    print(f"\nPoseidon2 commit: {p2._computation.get_gas_used():,} execution")
    for t, v, a in [([0, 0, 0, pos.P], 0, [0, 0, 0]), ([0] * 4, 1 << 61, [0, 0, 0]), ([0] * 4, 0, [1 << 56, 0, 0]),
                    ([0] * 4, 0, [0, 1 << 56, 0]), ([0] * 4, 0, [0, 0, 1 << 48])]:
        with boa.reverts():
            p2.commit(t, v, a)


@pytest.mark.parametrize("name,inputs,outputs", [
    ("settle", (500, 300), (200, 300, 285)),
    ("withdraw", (100_000_000, 1_000), (200, 300, 500)),
])
def test_the_tree_model_gives_the_proofs_roots(name, inputs, outputs):
    """The tree of the wallet (ref_poseidon.Tree) rebuilds R_old and R' of
    both fixtures from their leaves: the two spent notes at positions 5 and 9 (owner
    tags of sk [1, 2, 3, 4] with the three-lane r [pos, 1, 2]), then the
    subtree of the transfer: its queued leaves and its outputs."""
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


def test_the_tree_model_gives_the_self_insert_roots():
    """vectors/self_insert: the empty tree, then one subtree whose first leaf
    is the paid note and whose outputs are those of the transfer."""
    fx, _ = load_fixture(os.path.join(HERE, "vectors", "self_insert"))
    w, p = fx["words"], fx["pays"][0]
    tree = pos.Tree()
    assert tree.root() == word(w, 11) == K.EMPTY_ROOT
    q = K.word(K.commit(p["t"], p["units"], bytes(20)))
    assert q == word(w, 64)
    assert tree.insert(*(word(w, 32 + 4 * j) for j in range(3)), q=[q]) == word(w, 19) == word(w, 15)
