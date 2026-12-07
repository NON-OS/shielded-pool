"""Writes pay.json: owner tags and the commitments `pay` queues, from the pool's
Python reference of Poseidon2 (its tests' shield_poseidon.py, held to the
Poseidon2 vectors).

    python3 -I pay.py <the pool's test directory> pay.json
"""
import json, sys
sys.path.insert(0, sys.argv[1])
import shield_poseidon as pos
P = pos.P
CM, T = 1, 6
def sponge(tag, x):
    s = [0] * 6 + [tag, len(x)]
    for i in range(0, len(x), 4):
        chunk = list(x[i:i + 4]) + [0] * (4 - len(x[i:i + 4]))
        s = pos.permute(chunk + s[4:])
    return s[:4]
def limbs(a):
    a = int.from_bytes(a, "big")
    return [a & (2**56 - 1), (a >> 56) & (2**56 - 1), a >> 112]
pos.check_vectors()
cases = []
inputs = [
    ([1, 2, 3, 4], [5, 6, 7, 8], 250, bytes(20)),
    ([P - 1, 0, 7, 2**40], [9, P - 1, 11, 12], 2**61 - 1, bytes([0xff]) * 20),
    ([42, 0, 0, 1], [0, 0, 0, 0], 1, bytes.fromhex("a0b86991c6218b36c1d19d4a2e9eb0ce3606eb48")),
    ([101, 102, 103, 104], [1, 1, 1, 1], 7, bytes(20)),
]
for pk, r, v, asset in inputs:
    t = sponge(T, pk + r)
    cm = pos.to_word(sponge(CM, t + [v] + limbs(asset)))
    cases.append({"pk": pk, "r": r, "t": t, "units": v, "asset": asset.hex(), "cm": cm.hex()})
json.dump({"source": "the pool's Python reference: t = H_T(pk, r), cm = H_CM(t, units, asset limbs)",
           "cases": cases}, open(sys.argv[2], "w"), indent=1)
