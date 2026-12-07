# Protocol

## Notes

A note is a value `v` of one asset owned under an owner tag `t`.

| Object | Definition | Code |
|---|---|---|
| spend key `sk` | four Goldilocks words from the seed | `core/src/keys` |
| `nk`, `pk` | `nk = H_NK(sk)`, `pk = H_PK(nk)` | `air8::shield::hash` |
| owner tag | `t = compress(pk, [r0, r1, r2, 6])`, `r` three fresh words (192 bits) chosen by the payer | `air8::shield::hash`, `core/src/note` |
| asset | three limbs of 56, 56 and 48 bits of the token address, low first; ETH is `[0, 0, 0]` | `contracts/src/pay.vy` |
| value | units of 10^9 base units, `0 < v < 2^61` | `contracts/src/record.vy` |
| commitment | `cm = compress(t, [v, a0, a1, a2 + 2^48])`, one permutation | `air8::shield::hash`, `contracts/src/pay.vy` |
| nullifier | `nf = H_NF(nk, cm, position)`; a dummy input's is `H_NF_DUMMY(seed)` | `air8::shield::hash` |

Poseidon2 is over Goldilocks, width 8, `x^7`. `compress(l, r)` is the first four lanes of one
permutation of `l || r`, the node of the tree too. The owner tag and the commitment are one
compression each, kept apart by lane 7: the tag T = 6 for an owner tag, `a2 + 1 · 2^48` (the
tag CM = 1 above the 48-bit top limb) for a commitment; the statement refuses an asset limb at
or above its width, so the input of a commitment reads back as one value and one asset. Every
`H` is the Poseidon2 sponge, started from zero with lane 6 holding the domain tag (NF 2,
NF_DUMMY 3, NK 4, PK 5) and lane 7 the input length. The pool computes `cm` on chain with
`commit(t, v, asset)` of a Yul Poseidon2 (`contracts/src/poseidon2`): 15,784 gas of execution,
which refuses a lane of `t` at or above p, a value at or above `2^61` and a limb past its width
(`pytest -s contracts/test/test_notes.py -k poseidon2`).

## The tree

The note tree has height 32. Each transfer inserts one 8-leaf subtree at index `n`, the number
of transfers before it: `[q0, q1, q2, q3, o0, o1, o2, 0]`, the four queued leaves it takes from
the pool's queue (zero past `k`) and its three outputs. A tree holds `2^29` subtrees. The pool
keeps the root after each transfer in a ring of 8,192 slots and accepts a membership root from
the last 8,192, or the transfer's own new root when it spends a queued leaf it inserts.

## Paying a private address

`pay(asset, units, t, payment)` takes the value plus the 0.3% fee from any account, computes
`cm` and appends it to the queue. `payment` is the 1,186-byte X-Wing ciphertext that carries the
three lanes of `r` and `v` to the recipient (`core/src/payment`); the pool logs its hash.

## A transfer

A transfer spends two inputs (either may be a dummy) and creates three outputs. Input 0 and
outputs 0 and 1 are in the transfer's asset; input 1 and output 2 are in ETH and pay the relay
fee and the tip. It may take a public deposit into the asset or pay a public withdrawal out of
it, never both. Its record is 1,506 bytes (`contracts/src/record.vy`): a 272-byte header and the
1,234-byte notes block that carries the outputs to their owners.

## The statement

The proof shows, for the 80 public words below, a witness of two inputs that are notes of the
tree at `R_mem` (or dummies), owned under `sk`, whose nullifiers are the words given; three
outputs whose commitments are the words given; values that balance in each asset with the
deposit, withdrawal, fee and tip; every value below `2^61`; each input's position below
`8n + 4`; and the insert of the subtree at `n` taking `R_old` to `R'`.

| Words | Content |
|---|---|
| 0 | chain id |
| 1..5 | the pool's address, 32-bit limbs, low first |
| 6..10 | the payee of relay and tip |
| 11..14, 15..18, 19..22 | `R_old`, `R_mem`, `R'`, 64-bit limbs |
| 23 | the subtree index `n` |
| 24..31 | `nf0`, `nf1` |
| 32..43 | `cm0`, `cm1`, `cm2` |
| 44, 45, 46, 47 | relay, tip, amount in, amount out |
| 48..50 | the asset's limbs |
| 51..55 | the counterparty of a deposit or withdrawal |
| 56..63 | `keccak256` of the notes block, 32-bit limbs |
| 64..79 | the four queued leaves |

The pool builds these words from its own state and the record (`contracts/src/statement.vy`);
nothing in them is taken from the caller unchecked. The transcript is domain-separated by
`NONOS-TRANSFER-8-V4` followed by the 80 words as big-endian 64-bit integers.
