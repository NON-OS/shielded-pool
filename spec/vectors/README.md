# Vectors

Copied unchanged from the pool's tests (`contracts/`), except `pay.json`, which `pay.py` writes
from the pool's Python reference. `core/tests` holds the core to each, byte for byte.

| File | What it pins | SHA-256 |
|---|---|---|
| `record.json` | four 1,506-byte records and their 80 public words, as the pool builds them | `31f8814b5cc05ce3e3a37e9b5ab879f59cf273784e943064846030a0d5d5d61e` |
| `keys.json` | nk, pk, nullifiers and dummy nullifiers of the transfer statement | `2f3dd127eb8b9bddb6851f7a4745589ba87ee4920291b2b6594aa5a5b2b86684` |
| `poseidon2.json` | Poseidon2 permutations, compressions, the zero subtrees and the empty root | `58b80e9e491def264d9de1005b1ed77ecd133da81408ab61002f41d8dec03bd6` |
| `seal.json` | the outgoing key, change blindings, seal keys and outgoing seals | `6a5ce561eb184c3d2fe2b415a0be36fd87c7f96687134ed2be192e4f3e84442f` |
| `pay.json` | owner tags and the commitments `pay` queues, ETH and tokens | `58f0c32b5b59e09009bfaf29fe9b45972a46fd80ff0153edf2bd5653b9996093` |
| `settle_t1/settle.json`, `proof.bin` | a T1 settlement with two queued payments, accepted by the real pool | `8ec2dafba4bbb2f6f643dd11767bd986c364ab64820edfedc0112378b99dc2ac`, `f7e562bca48c167468bd35c0c3a68cdab584788b23896f8abcce2105fafc05c2` |
| `withdraw_t1/settle.json`, `proof.bin` | a T1 ERC-4337 withdrawal, settled through the EntryPoint v0.7 | `5c617a4ff1a3455f8244a763904523ae1862779b361fc220ed710af76c5f8832`, `9e2a3b5bd0932a44cd85f98d86d3394103bf4bff9f3b3efbdd50c817ad9f8f93` |
