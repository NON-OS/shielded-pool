# Vectors

Copied unchanged from the pool's tests (`contracts/`), except `pay.json`, which `pay.py` writes
from the Python reference of the pool, and the two settlements, which the core writes:
`cargo run --release --example fixtures -- <settle|withdraw> <dir>` writes `settle.json` and
`proof.bin` of `settle_t1` and `withdraw_t1`, the same bytes as `contracts/test/vectors/settle`
and `withdraw`. `core/tests` holds the core to each, byte for byte.

| File | What it pins | SHA-256 |
|---|---|---|
| `record.json` | four 1,506-byte records and their 80 public words, as the pool builds them | `31f8814b5cc05ce3e3a37e9b5ab879f59cf273784e943064846030a0d5d5d61e` |
| `keys.json` | nk, pk, owner tags (three-lane r), commitments, nullifiers and dummy nullifiers of the transfer statement (NON-OS/STARKs `spec/shield/vectors.json` at `472ebd1`) | `707506e8b0a0102dc4d206ac2a268a97fd68d869496ae6d2158b7562a3350c49` |
| `poseidon2.json` | Poseidon2 permutations, compressions, the zero subtrees and the empty root | `58b80e9e491def264d9de1005b1ed77ecd133da81408ab61002f41d8dec03bd6` |
| `seal.json` | the outgoing key, change blindings, seal keys and outgoing seals | `1de9d66346966f4a33904cf976b5efb2ff928571c72385f696193f19aeaceec0` |
| `pay.json` | owner tags and the commitments `pay` queues, ETH and tokens | `881d3f1368540a062f28f7141450d373c29ad9da6cbf18a3b9c18e1025e80d1a` |
| `settle_t1/settle.json`, `proof.bin` | a T1 settlement with two queued payments, accepted by the real pool | `8c1c4f4d96ff8c5142a1ab88f06bffb0e3be899750072203470e79a6b50ecb2a`, `6b82468af2112fa5b61f17dd5495dfab38004077b17cf1cbab4966cd1db40b7b` |
| `withdraw_t1/settle.json`, `proof.bin` | a T1 ERC-4337 withdrawal, settled through the EntryPoint v0.7 | `9dc0ecd42ec5299da116c6ef5743f456940b7605ba8d9864e2fcecfc47551da5`, `d1c7d12c5d543514fc1ba7a43497b0ba7aff70d4e7a42f5ad1924c01cbaa2fcd` |
