# Contracts

`contracts/src/ShieldedPool.vy` (Vyper 0.4.3) and its modules. Every external entry below works
from any account.

## Entries

| Function | Effect |
|---|---|
| `settle(record, proof, payee, k[, permit])` | verifies the proof for the 80 words, marks both nullifiers, records the new root, inserts `k` queued leaves, takes a deposit (with an optional EIP-2612 permit) or pays a withdrawal, pays relay and tip to `payee` |
| `pay(asset, units, t, payment[, permit])` | takes `units` of `asset` plus 0.3%, computes the note's commitment and queues it |
| `validateUserOp(op, op_hash, missing)` | ERC-4337 validation of a withdrawal: the same checks as `settle`, the payout credited, relay and tip paid to the EntryPoint as the prefund |
| `claim(to, asset)` | pays a credited payout to `to` |
| `send_fees(asset)` | sends the accrued fees in `asset`, but one base unit, to the fee receiver |
| `stake()` | adds the value sent to the pool's EntryPoint stake, which nothing can unlock |

Views: `count`, `root(i)`, `EMPTY_ROOT`, `spent(nf)`, `owed(to, asset)`, `fees(asset)`,
`queued(i)`, `head`, `tail`, `VERIFIER`, `POSEIDON`, `ENTRY_POINT`, `FEE_RECEIVER`, `FEE_BPS`.

## Events

| Event | Fields |
|---|---|
| `Transfer` | `index` (indexed), `record`: the subtree index and `keccak256` of the record |
| `Pay` | `index` (indexed), `cm`, `payment`: the queue index, the commitment, `keccak256` of the ciphertext |
| `FeesSent` | `asset` (indexed), `amount` |

## Immutables and constants

| Name | Value |
|---|---|
| `VERIFIER` | the transfer verifier, its code hash checked at construction |
| `POSEIDON` | the Yul Poseidon2 (`contracts/src/poseidon2`), its code hash checked at construction |
| `ENTRY_POINT` | the ERC-4337 EntryPoint v0.7, its code hash checked at construction |
| `FEE_RECEIVER` | the account `send_fees` pays; not the zero address |
| `FEE_BPS` | 30, in the source |
| `EMPTY_ROOT` | `0x199a78e0a50830836086c538cf06dc58d2af4010fc7b735abf8a09a5d8c129d0`, the empty tree's root |

## Payouts

A payout forwards 2,300 gas for ETH and 100,000 for a token; one that fails is credited to its
recipient and paid by `claim`, so no recipient can make a transfer revert.

## ERC-4337

The pool is the account. A withdrawal's operation carries `abi.encode(record, proof, k)` as its
signature and `claim(who, asset)` as its call; its nonce key is the low 192 bits of
`keccak256(nf0 || nf1)`. Validation refuses a deposit, any init code or paymaster, and a relay
below the operation's maximum cost, so the prefund never exceeds what the operation paid in.
Validation uses no environment opcode, reads GAS only directly before a call and touches only the
pool's own storage, as ERC-7562 requires: `contracts/test/test_erc7562.py` scans every contract's
opcodes, and `contracts/test/test_erc7562_trace.py` traces a real withdrawal's validation
through the EntryPoint's own code.

## The verifier

The pool verifier is the Yul transfer verifier of NON-OS/STARKs `1923604` behind the thin entry
`contracts/verifier/entry.vy`. The 14 Yul parts and the verifier are the creation code that solc
0.8.28 builds from `contracts/verifier/yul/src` (`contracts/verifier/yul/build.py`). The entry
holds the runtime code hash of every part and of the verifier, so its constructor refuses any
code that is not that build, and the pool pins the code hash of the entry. The entry answers true
only when the verifier returns the word 1. `contracts/verifier/vyper` is the Vyper verifier of the
same commit, a reference the tests compare against ([reproducibility.md](reproducibility.md)).
