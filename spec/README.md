# Specification

The transfer statement and its proof parameters, as this tree pins them.

| Item | Value | Where it is fixed |
|---|---|---|
| statement | `air8::shield` of NON-OS/STARKs `c142107` (the statement of `63d9cbd`), tree depth 26, 80 public words, 251 row rules in 37 sets, domain `NONOS-TRANSFER-8-V4` | `vendor/air8/src/shield`, [docs/protocol.md](../docs/protocol.md) |
| field | Goldilocks, `p = 2^64 - 2^32 + 1`; queries in `F_p^3` | `vendor/stark8` |
| hash for commitments | Keccak, 25-byte digests (`Keccak25`) | `vendor/stark8/src/hash` |
| hash for notes and the tree | Poseidon2, width 8, `x^7`; the owner tag `compress(pk, [r0, r1, r2, 6])` and the commitment `compress(t, [v, a0, a1, a2 + 2^48])` one permutation each | `vendor/air8/src/shield/hash.rs`, `contracts/src/poseidon2` |
| T1 set | rate `2^-7`, 23 queries, 20-bit query, commit and DEEP grinds, final degree `2^6`, binary trees, 295 constraints (245 row rules in 38 sets, 49 transitions, one boundary) | `contracts/verifier/vyper/t1_consts.vy` |
| soundness | 100.24 summed bits, proved in Lean (`Shield.T1.t1_summed_bits`, NON-OS/STARKs `63d9cbd`) | [formal/soundness/t1.md](../formal/soundness/t1.md) |
| proof | compact wire, version 2, 52,226 bytes for the pinned transfer, keccak256 `4ac01ff9ebd6525a01b6f3957c60073028d022cbdbea499466edd5d165957b4f` | `contracts/test/vectors/t1_pin` |
| record | 1,506 bytes: a 272-byte header and a 1,234-byte notes block | `contracts/src/record.vy` |
| payment ciphertext | 1,186 bytes, X-Wing; the sealed opening is the three lanes of r and the value | `core/src/payment` |

`vectors/` holds the values both the pool and the wallet core are tested against
([vectors/README.md](vectors/README.md)).
