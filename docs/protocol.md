# Protocol

## Notes

A note is a value `v` of one asset owned under an owner tag `t`.

| Object | Definition | Code |
|---|---|---|
| spend key `sk` | four Goldilocks words from the seed | `core/src/keys` |
| `nk`, `pk` | `nk = H_NK(sk)`, `pk = H_PK(nk)` | `air8::shield::hash` |
| owner tag | `t = compress(pk, [r0, r1, r2, 6])`, `r` three fresh words (192 bits) chosen by the payer | `air8::shield::hash`, `core/src/note` |
| asset | three limbs of 56, 56 and 48 bits of the token address, low first; ETH is `[0, 0, 0]` | `contracts/src/pay.vy` |
| value | units of the asset, `0 < v < 2^61`: 10^9 wei for ETH; for a token, 10^(decimals - 9) base units from 12 decimals up and 1,000 below, read once and fixed by the first deposit; a token whose `decimals()` fails or answers more than one word is refused | `contracts/src/record.vy`, `contracts/src/scale.vy` |
| commitment | `cm = compress(t, [v, a0, a1, a2 + 2^48])`, one permutation | `air8::shield::hash`, `contracts/src/pay.vy` |
| nullifier | `nf = H_NF(nk, cm, position)`; that of a dummy input is `H_NF_DUMMY(seed)` | `air8::shield::hash` |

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

The note tree has height 26. Each transfer inserts one 8-leaf subtree at index `n`, the number
of transfers before it: `[q0, q1, q2, q3, o0, o1, o2, 0]`, the commitments of the pending notes
it names by queue index, in the order named (zero past the last), and its three outputs. A tree
holds `2^23` subtrees. The pool keeps the root after each transfer in a ring of 8,192 slots and
accepts a membership root from the last 8,192, or the new root of the transfer itself when it
spends a queued leaf it inserts.

## Capacity

The tree holds `2^23` = 8,388,608 subtrees, one a transfer, and every transfer, a withdrawal
included, inserts one: after the last no transfer settles, and a note still unspent then can
never leave the pool. Each transfer proves against the current count, so about one settles a
block: filling the tree takes 3.19 years at one a block (12 seconds), 22.97 years at 1,000 a
day, 229.67 years at 100 a day. Someone could fill it on purpose with transfers of dummy notes
at the cost of their gas: 2^23 transfers, each close to a real transfer, 3,512,711 gas in
steady state ([gas.md](gas.md)), and at most one a block over years.

The last eighth, `tree.RESERVE` = 2^20 subtrees, is kept for exits. Once the count reaches
`2^23 - 2^20` the pool takes no payment and settles only a withdrawal to an outside account:
no deposit, a payout, not to the pool itself, by `settle` or through the EntryPoint
(`contracts/test/test_reserve.py`, at a tree of depth 8). What is left: a withdrawal spends at
most two notes, so 2^20 withdrawals free at most 2^21 notes; notes beyond that, a payment
pending when the reserve begins and any note held at the last subtree stay in the pool.

A later statement can lift the limit with epochs: when a tree fills, anyone starts the next,
the final root of the full one stays a membership root for good, and each nullifier binds its
epoch with its position, so notes of a full tree are spent into the next. That needs a new
transfer statement and its verifiers, so it is not part of this pool.

## Paying a private address

`pay(asset, units, t, payment)` takes exactly the value from any account, computes
`cm` and writes it at the next queue index, which the `Pay` event logs. `payment` is the
1,186-byte X-Wing ciphertext that carries the three lanes of `r` and `v` to the recipient
(`core/src/payment`); the `Pay` event logs it whole, so a wallet finds its payments in the logs
of the pool alone ([contracts.md](contracts.md#events)).

## The queue

The queue is a map from queue index to commitment (`contracts/src/queue.vy`). `pay` writes at
index `tail` and increments it. A transfer names up to four queue indices, `idx`; the pool reads
their commitments into words 64..79 in the order named and clears each slot. An index is pending
while its slot holds a commitment, so each paid note enters the tree once, and a repeated,
unpaid or inserted index is refused. No order holds between pending notes: any transfer inserts
any of them.

Liveness: any recipient alone inserts its own pending note in one call, whatever else is
pending, with a transfer that names its index; that transfer may have two dummy inputs and move
no value. Spam costs the attacker the gas of each payment and locks the value it pays
in notes of its own until it inserts and spends them; it delays no one, since no transfer
has to name a spam note.

## The life of a note

A note has three states on chain, and the pool keeps each in its own storage: the queue slot of
a paid note (`queue.vy`), its leaf in the tree (the root ring of `ring.vy`), and the nullifier
that spends it (`spend.vy`). A paid note starts pending; an output of a transfer starts in the
tree.

```mermaid
stateDiagram-v2
    state "pending: queued[i] = cm" as Pending
    state "in the tree: a leaf of subtree n" as InTree
    state "spent: spent[nf] = True" as Spent

    [*] --> Pending: pay writes queued[tail], tail + 1
    Pending --> InTree: a transfer names i in idx, slot cleared to zero
    [*] --> InTree: an output of a transfer, inserted with it
    InTree --> Spent: a transfer proves nf for it and marks it
    Spent --> [*]

    note right of Pending
        any transfer may name any pending index
        an unpaid, inserted or repeated index is refused
    end note
    note right of Spent
        a second use of nf is refused
        the nullifier does not say which leaf it spends
    end note
```

`queued(i)` is zero before the payment and zero after the insert, so each index is pending once
(Lean `pending_exact`, `inserted_once`). A nullifier goes from unseen to spent and never back
(Lean `no_double_spend`). The one shortcut is a transfer that spends a leaf it inserts, against
its own root R': legal, and public ([What an observer learns](#what-an-observer-learns)).

## What an observer learns

- **From a pay:** the paying account, the amount, the asset, the commitment and its queue index
  (and the payment ciphertext itself, sealed to the recipient). Never the recipient: the owner tag is a compression
  of the recipient key with a fresh 192-bit `r`, and only the recipient opens the X-Wing
  ciphertext.
- **From an insert:** which queue indices a transfer inserts, in which order, so the link from
  each pay to the transfer that inserts it is public. The inserting transfer itself hides its
  spender, the values of its notes and its recipients, as every transfer does; its public words
  (relay, tip, a deposit or withdrawal and its counterparty) are public as for every transfer.
  Any transfer may name any pending index, so naming one says nothing of who owns the note.
- **From a spend:** a nullifier, unlinkable to the note it spends among all notes of the
  membership root. The one exception is a transfer that spends a note against its own root R'
  (root index `n + 1`): only a spend of a note the transfer inserts uses that root, so it
  reveals that the spender owns one of the notes just inserted, and so which pay paid it, among
  at most four. The wallet default never does it ([wallet.md](wallet.md)).

## A transfer

A transfer spends two inputs (either may be a dummy) and creates three outputs. Input 0 and
outputs 0 and 1 are in the asset of the transfer; input 1 and output 2 are in ETH and pay the
relay fee and the tip. It may take a public deposit into the asset or pay a public withdrawal
out of it, never both. Its record is 1,506 bytes (`contracts/src/record.vy`): a 272-byte header
and the 1,234-byte notes block that carries the outputs to their owners.

```mermaid
flowchart LR
    subgraph A["in the asset of the transfer"]
        direction LR
        I0["input 0"] --> SA(("="))
        DEP["amount in<br/>(a deposit)"] --> SA
        SA --> O0["output 0"]
        SA --> O1["output 1"]
        SA --> WD["amount out<br/>(a withdrawal)"]
    end
    subgraph B["in ETH"]
        direction LR
        I1["input 1"] --> SB(("="))
        SB --> O2["output 2"]
        SB --> RL["relay"]
        SB --> TP["tip"]
    end
```

The two sums balance apart for a token; when the asset is ETH they are one asset and their total
balances (`vendor/air8/src/shield/values.rs`). Amount in and amount out are never both non-zero
(`one_way` in `contracts/src/record.vy`). By `settle`, relay and tip go to the payee bound in
words 6..10. Through the EntryPoint that payee is the low 20 bytes of
`keccak256(abi.encode(EntryPoint, accountGasLimits, preVerificationGas, gasFees))`, so the proof
binds the gas fields of the operation and a bundler cannot wrap it again with others; the tip is
zero, and the relay pays the prefund with the rest credited to the counterparty ([contracts.md](contracts.md#erc-4337)).

## The statement

The proof shows, for the 80 public words below, a witness of two inputs that are notes of the
tree at `R_mem` (or dummies), owned under `sk`, whose nullifiers are the words given; three
outputs whose commitments are the words given; values that balance in each asset with the
deposit, withdrawal, fee and tip; every value below `2^61`; the position of each input below
`8n + 4`; and the insert of the subtree at `n` taking `R_old` to `R'`.

| Words | Content |
|---|---|
| 0 | chain id |
| 1..5 | the address of the pool, 32-bit limbs, low first |
| 6..10 | the payee of relay and tip |
| 11..14, 15..18, 19..22 | `R_old`, `R_mem`, `R'`, 64-bit limbs |
| 23 | the subtree index `n` |
| 24..31 | `nf0`, `nf1` |
| 32..43 | `cm0`, `cm1`, `cm2` |
| 44, 45, 46, 47 | relay, tip, amount in, amount out |
| 48..50 | the limbs of the asset |
| 51..55 | the counterparty of a deposit or withdrawal |
| 56..63 | `keccak256` of the notes block, 32-bit limbs |
| 64..79 | the four leaves `q0..q3`: the pending notes named by `idx`, zero past the last |

The pool builds these words from its own state and the record (`contracts/src/statement.vy`);
nothing in them is taken from the caller unchecked. The transcript is domain-separated by
`NONOS-TRANSFER-8-V4` followed by the 80 words as big-endian 64-bit integers.
