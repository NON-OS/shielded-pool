# Specification

The transfer statement and its proof parameters, as this tree pins them.

| Item | Value | Where it is fixed |
|---|---|---|
| statement | `air8::shield` of NON-OS/STARKs `472ebd1`, 80 public words, 245 row rules in 38 sets, domain `NONOS-TRANSFER-8-V4` | `vendor/air8/src/shield`, [docs/protocol.md](../docs/protocol.md) |
| field | Goldilocks, `p = 2^64 - 2^32 + 1`; queries in `F_p^3` | `vendor/stark8` |
| hash for commitments | Keccak, 25-byte digests (`Keccak25`) | `vendor/stark8/src/hash` |
| hash for notes and the tree | Poseidon2, width 8, `x^7`; the owner tag `compress(pk, [r0, r1, r2, 6])` and the commitment `compress(t, [v, a0, a1, a2 + 2^48])` one permutation each | `vendor/air8/src/shield/hash.rs`, `contracts/src/poseidon2` |
| T1 set | rate `2^-6`, 27 queries, 20-bit query, commit and DEEP grinds, final degree `2^6`, binary trees | `contracts/verifier/vyper/t1_consts.vy` |
| soundness | 100.69 summed bits | [formal/soundness/t1.md](../formal/soundness/t1.md) |
| proof | compact wire, version 2, 60,032 bytes for the pinned transfer, keccak256 `130698d78dda28c6ade4c361bc4c97b96d947f9915ea6db3e148adbac782152f` | `contracts/test/vectors/t1_pin` |
| record | 1,506 bytes: a 272-byte header and a 1,234-byte notes block | `contracts/src/record.vy` |
| payment ciphertext | 1,186 bytes, X-Wing; the sealed opening is the three lanes of r and the value | `core/src/payment` |

`vectors/` holds the values both the pool and the wallet core are tested against
([vectors/README.md](vectors/README.md)).
