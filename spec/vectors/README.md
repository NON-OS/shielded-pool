# Vectors

Copied unchanged from the pool's tests (`contracts/`), except `pay.json`, which `pay.py` writes
from the Python reference of the pool, and the three settlements, which the core writes:
`cargo run --release --example fixtures -- <settle|withdraw|self_insert> <dir>...` writes
`settle.json` and `proof.bin` of `settle_t1`, `withdraw_t1` and `self_insert_t1` into every
directory named, the same bytes as `contracts/test/vectors/settle`, `withdraw` and
`self_insert`. `core/tests` holds the core to each, byte for byte.

| File | What it pins | SHA-256 |
|---|---|---|
| `record.json` | four 1,506-byte records and their 80 public words, as the pool builds them | `31f8814b5cc05ce3e3a37e9b5ab879f59cf273784e943064846030a0d5d5d61e` |
| `keys.json` | nk, pk, owner tags (three-lane r), commitments, nullifiers and dummy nullifiers of the transfer statement (NON-OS/STARKs `spec/shield/vectors.json` at `4d61402`) | `707506e8b0a0102dc4d206ac2a268a97fd68d869496ae6d2158b7562a3350c49` |
| `poseidon2.json` | Poseidon2 permutations, compressions, the zero subtrees and the empty root | `58b80e9e491def264d9de1005b1ed77ecd133da81408ab61002f41d8dec03bd6` |
| `seal.json` | the outgoing key, change blindings, seal keys and outgoing seals | `1de9d66346966f4a33904cf976b5efb2ff928571c72385f696193f19aeaceec0` |
| `pay.json` | owner tags and the commitments `pay` queues, ETH and tokens | `881d3f1368540a062f28f7141450d373c29ad9da6cbf18a3b9c18e1025e80d1a` |
| `settle_t1/settle.json`, `proof.bin` | a T1 settlement with two queued payments, accepted by the real pool | `8c1c4f4d96ff8c5142a1ab88f06bffb0e3be899750072203470e79a6b50ecb2a`, `5dc5f4190232a64cdd8da53e8affcce5fbca3776d2052273e5d09446d893d283` |
| `withdraw_t1/settle.json`, `proof.bin` | a T1 ERC-4337 withdrawal, settled through the EntryPoint v0.7 | `9dc0ecd42ec5299da116c6ef5743f456940b7605ba8d9864e2fcecfc47551da5`, `695ad963a5dd0d1125d4b2a39c8213718532e5ace5ba7ea7742151458cd5c39d` |
| `self_insert_t1/settle.json`, `proof.bin` | a T1 transfer on an empty pool that inserts its one pending payment and spends it against its own root R' | `adb970e6939e0b2a0a598dba86a9492892dd9e9266b51cf6cf23db93e4a17753`, `3a91108c19c0bd871c5236cbc7a4b5ccf5c45a9a9deefe2a39c759d618ab7a38` |
