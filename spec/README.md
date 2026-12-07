# Specification

The transfer statement and its proof parameters, as this tree pins them.

| Item | Value | Where it is fixed |
|---|---|---|
| statement | `air8::shield`, 80 public words, domain `NONOS-TRANSFER-8-V4` | `vendor/air8/src/shield`, [docs/protocol.md](../docs/protocol.md) |
| field | Goldilocks, `p = 2^64 - 2^32 + 1`; queries in `F_p^3` | `vendor/stark8` |
| hash for commitments | Keccak, 25-byte digests (`Keccak25`) | `vendor/stark8/src/hash` |
| hash for notes and the tree | Poseidon2, width 8, `x^7` | `vendor/air8/src/shield/hash.rs`, `contracts/src/poseidon2` |
| T1 set | rate `2^-6`, 27 queries, 20-bit query, commit and DEEP grinds, final degree `2^6`, binary trees | `contracts/src/verifier/t1_consts.vy` |
| soundness | 100.69 summed bits | [formal/soundness/t1.md](../formal/soundness/t1.md) |
| proof | compact wire, version 2, 61,282 bytes for the pinned transfer | `contracts/test/vectors/t1_pin` |
| record | 1,506 bytes: a 272-byte header and a 1,234-byte notes block | `contracts/src/record.vy` |
| payment ciphertext | 1,186 bytes, X-Wing | `core/src/payment` |

`vectors/` holds the values both the pool and the wallet core are tested against
([vectors/README.md](vectors/README.md)).
