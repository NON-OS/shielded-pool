"""Writes pay.json: owner tags and the commitments `pay` queues, from the pool's
Python reference (its tests' ref_notes.py over ref_poseidon.py, held to the
Poseidon2 and note-scheme vectors): t = compress(pk, [r0, r1, r2, 6]),
cm = compress(t, [units, a0, a1, a2 + 2^48]).

    python3 -I pay.py <the pool's test directory> pay.json
"""
import json, sys
sys.path.insert(0, sys.argv[1])
import ref_notes as notes
import ref_poseidon as pos
P = pos.P
pos.check_vectors()
cases = []
inputs = [
    ([1, 2, 3, 4], [5, 6, 7], 250, bytes(20)),
    ([P - 1, 0, 7, 2**40], [9, P - 1, 11], 2**61 - 1, bytes([0xff]) * 20),
    ([42, 0, 0, 1], [0, 0, 0], 1, bytes.fromhex("a0b86991c6218b36c1d19d4a2e9eb0ce3606eb48")),
    ([101, 102, 103, 104], [1, 1, 1], 7, bytes(20)),
]
for pk, r, v, asset in inputs:
    t = notes.owner_tag(pk, r)
    cm = pos.to_word(notes.note_commit(t, v, asset))
    cases.append({"pk": pk, "r": r, "t": t, "units": v, "asset": asset.hex(), "cm": cm.hex()})
json.dump({"source": "the Python reference of the pool: t = compress(pk, [r0, r1, r2, 6]), "
           "cm = compress(t, [units, a0, a1, a2 + 2^48])", "cases": cases}, open(sys.argv[2], "w"), indent=1)
