# Note-scheme hash vectors, for tests only

`vectors.json` is copied unchanged from NON-OS/STARKs (`spec/shield/`, at
4d61402 and unchanged at 53a85e9, the layouts its transfer AIR proves: `air8/src/shield/hash.rs`,
and `ref/shield.py`). It fixes nk = H_NK(sk), pk = H_PK(nk), the owner tag
t = compress(pk, [r0, r1, r2, 6]) with a three-lane r, the commitment
cm = compress(t, [v, a0, a1, a2 + 2^48]) over the three limbs of the asset
(56, 56 and 48 bits, low first; zero for ETH), nf = H_NF(nk, cm, pos) and a
dummy nullifier H_NF_DUMMY(seed, 0, 0, 0, 0, 0). nk, pk and the nullifiers
are tagged Poseidon2 sponges; `compress(l, r)` is the first four lanes of
one permutation of `l || r`. `tests/ref_notes.py` computes the same hashes
and `tests/test_notes.py` holds it to these vectors.

| File | SHA-256 |
|---|---|
| `vectors.json` | `707506e8b0a0102dc4d206ac2a268a97fd68d869496ae6d2158b7562a3350c49` |
