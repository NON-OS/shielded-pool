# Specification

The transfer statement and its proof parameters, as this tree pins them.

| Item | Value | Where it is fixed |
|---|---|---|
| statement | `air8::shield` of NON-OS/STARKs `875988c` (vendored), tree depth 26, 80 public words, 251 row rules in 37 sets, 2q + 7 = 61 random trace rows at T2, domain `NONOS-TRANSFER-8-V4` | `vendor/air8/src/shield`, [docs/protocol.md](../docs/protocol.md) |
| field | Goldilocks, `p = 2^64 - 2^32 + 1`; queries in `F_p^3` | `vendor/stark8` |
| hash for commitments | Keccak, 35-byte (280-bit) digests and transcript state, two Keccak-256 calls each (`Keccak35`) | `vendor/stark8/src/hash` |
| hash for notes and the tree | Poseidon2, width 8, `x^7`; the owner tag `compress(pk, [r0, r1, r2, 6])` and the commitment `compress(t, [v, a0, a1, a2 + 2^48])` one permutation each | `vendor/air8/src/shield/hash.rs`, `contracts/src/poseidon2` |
| T2 set | rate `2^-9`, 27 queries, 24-bit query, commit and DEEP grinds, one fold, final degree `2^8`, binary trees, trace `2^11`, domain `2^20` | `contracts/test/vectors/t2_pin/shape.txt` |
| soundness | 141.4 summed bits, proved in Lean (`Shield.T2.t2_summed_bits`, NON-OS/STARKs `875988c`) | [formal/soundness/t2.md](../formal/soundness/t2.md) |
| proof | compact wire, version 2, 70,536 bytes for the pinned transfer, keccak256 `2902338bff3c9d7ca9019374b2abfbf89a4dd11d2cc7e390a3e929689f339538` | `contracts/test/vectors/t2_pin` |
| record | 1,506 bytes: a 272-byte header and a 1,234-byte notes block | `contracts/src/record.vy` |
| payment ciphertext | 1,186 bytes, X-Wing; the sealed opening is the three lanes of r and the value | `core/src/payment` |

`vectors/` holds the values both the pool and the wallet core are tested against
([vectors/README.md](vectors/README.md)).
