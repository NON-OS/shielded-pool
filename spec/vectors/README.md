# Vectors

Copied unchanged from the pool tests (`contracts/`), except `pay.json`, which `pay.py` writes
from the Python reference of the pool, and the six settlements, which the core writes:
`cargo run --release --example fixtures -- <settle|withdraw|self_insert|deposit|window|reserve> <dir>...`
writes `settle.json` and `proof.bin` of `settle_t2`, `withdraw_t2`, `self_insert_t2`,
`deposit_t2`, `window_t2` and `reserve_t2` into every directory named, the same bytes as
`contracts/test/vectors/settle`, `withdraw`, `self_insert`, `deposit`, `window` and `reserve`.
`reserve` first builds a tree of 2^23 - 2^20 subtrees (504 s and 449 MiB on a 4-vCPU Xeon at 2.10 GHz); `core/tests` holds it to the SHA-256 below instead of building it. `core/tests` holds the core to each, byte for byte.

| File | What it pins | SHA-256 |
|---|---|---|
| `record.json` | four 1,506-byte records and their 80 public words, as the pool builds them | `e14e7f90e8412b690ba0a197adc2beab222de175d6c166b9c25a876e5ab014a1` |
| `keys.json` | nk, pk, owner tags (three-lane r), commitments, nullifiers and dummy nullifiers of the transfer statement (NON-OS/STARKs `spec/shield/vectors.json` at `4d61402`, unchanged at `63d9cbd`) | `707506e8b0a0102dc4d206ac2a268a97fd68d869496ae6d2158b7562a3350c49` |
| `poseidon2.json` | Poseidon2 permutations, compressions, the zero subtrees and the empty root | `58b80e9e491def264d9de1005b1ed77ecd133da81408ab61002f41d8dec03bd6` |
| `seal.json` | the outgoing key, change blindings, seal keys and outgoing seals | `1de9d66346966f4a33904cf976b5efb2ff928571c72385f696193f19aeaceec0` |
| `pay.json` | owner tags and the commitments `pay` queues, ETH and tokens | `881d3f1368540a062f28f7141450d373c29ad9da6cbf18a3b9c18e1025e80d1a` |
| `settle_t2/settle.json`, `proof.bin` | a T2 settlement with two queued payments, accepted by the real pool | `e592e674a4fe8b1ea1290dfdcf74401017f67f76ed93240ed084d9815663cdfc`, `447759ecd33b1c8d384c69c3f1810208f7318cbf1e2248402dc9e29802915f22` |
| `withdraw_t2/settle.json`, `proof.bin` | a T2 ERC-4337 withdrawal, settled through the EntryPoint v0.7 | `5dc4116a2b886cda5699975bb3c652eecdded51ef6141ac070d943e925c7cc14`, `f8b806ea68a3a5442c5a713c3d4e3eb4b06bd059355a82560e09252d72f8a5e2` |
| `self_insert_t2/settle.json`, `proof.bin` | a T2 transfer on an empty pool that inserts its one pending payment and spends it against its own root R' | `019b8bd7edfd70dafba8edcf3eb52c6838b6ceb94182261c45658345be143582`, `6536f68ce103587f2901602cd31debbe09faf5455a653e7d2b272956000a1fa0` |
| `deposit_t2/settle.json`, `proof.bin` | the settlement with a deposit of 100 units from its counterparty | `403dbf053e696bd6c7ab6bd78a47f5344a9259b41ea166f660daf99d393fda72`, `bc4805e8de3798a2b4fe84a5e8278ecbc108fb3813d1ef87dd2535671fc2b3b8` |
| `window_t2/settle.json`, `proof.bin` | two notes spent at n = 8,194 against the root at index 3, the oldest in the ring window | `3fd92fddfb1391444017de8e78a28fdf412d5068a78154cd84d55700bcc2666c`, `4a44e8fad04455cf4f8d77eb63a3fec2659056d1083c048a092a224fec29e99f` |
| `reserve_t2/settle.json`, `proof.bin` | a withdrawal of 100 units at n = 2^23 - 2^20, the first count of the reserve band | `077b3dc2349553b7f446f73f6cd88c421874d1b2066339858a21c5dbc7146f98`, `524d5f4870e1d1f0de85e9f195d62cad62ca8d3e8831c365d2b7f5ac37af2eba` |
