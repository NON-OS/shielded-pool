# Contracts

`contracts/src/ShieldedPool.vy` (Vyper 0.4.3) and its modules. Every external entry below works
from any account.

## Entries

| Function | Effect |
|---|---|
| `settle(record, call, payee, idx[, permit])` | checks that `call` is exactly `verify(proof, words)` with the 80 words the pool computes and forwards it to the verifier, marks both nullifiers, records the root R', inserts the pending notes at the queue indices `idx` (`uint256[]`, at most four, in the order of the leaves `q0..q3`), takes a deposit (with an optional EIP-2612 permit) or pays a withdrawal, pays relay and tip to `payee`; in the last `tree.RESERVE` subtrees, only a withdrawal to an outside account |
| `pay(asset, units, t, payment[, permit])` | takes exactly `units` of `asset`, computes the commitment of the note and writes it at queue index `tail`; refused once the count reaches the last `tree.RESERVE` subtrees ([protocol.md](protocol.md#capacity)) |
| `validateUserOp(op, op_hash, missing)` | ERC-4337 validation of a withdrawal: the same checks as `settle`, the payout credited, a tip refused, only `missing` paid to the EntryPoint and the rest of the relay credited to the counterparty in ETH; a proof that does not verify returns SIG_VALIDATION_FAILED (1) with only `missing` paid and nothing written, every other error reverts |
| `claim(to, asset)` | pays a credited payout to `to` |
| `stake()` | adds the value sent to the EntryPoint stake of the pool, which nothing can unlock |

Views: `count`, `root(i)`, `EMPTY_ROOT`, `spent(nf)`, `owed(to, asset)`,
`queued(i)`, `tail`, `unit_of(asset)` (the base units of a note unit, fixed on first use,
`scale.vy`), `VERIFIER`, `POSEIDON`, `ENTRY_POINT`.

The pool takes no fee: a deposit and a payment cost exactly their amount, a withdrawal pays
exactly its amount, and for every asset the pool holds the notes and the credits and nothing
more. It has no rate, no receiver and no entry that could start one
(`contracts/test/test_no_fee.py`).

## Modules

`ShieldedPool.vy` holds the entries and the events; each piece of state and each check lives in
one module, compiled into the one contract. An arrow is an import; `initializes` and `uses` are
the Vyper 0.4 declarations of `ShieldedPool.vy`, `transfer.vy` and `exits.vy`.

```mermaid
flowchart LR
    SP["ShieldedPool.vy<br/>entries, events, lock"]

    subgraph INIT["initialized by the pool"]
        ring["ring.vy<br/>count, root ring of 8,192"]
        spend["spend.vy<br/>spent"]
        queue["queue.vy<br/>queued, tail"]
        payout["payout.vy<br/>owed, payouts"]
        scale["scale.vy<br/>unit_of"]
        check["check.vy<br/>VERIFIER, call shape"]
        transfer["transfer.vy<br/>open, spend_both"]
        exits["exits.vy<br/>claim"]
    end
    subgraph LIB["imported only"]
        record["record.vy<br/>the 1,506-byte record"]
        statement["statement.vy<br/>the 80 words"]
        account["account.vy<br/>ERC-4337 layout, nonce"]
        pay["pay.vy<br/>commit through Poseidon2"]
        intake["intake.vy<br/>tokens in"]
        tree["tree.vy<br/>DEPTH, RESERVE, ZEROS"]
    end

    SP --> ring & spend & queue & payout & scale & check & transfer & exits
    SP --> record & statement & account & pay & intake & tree
    transfer -->|"uses"| ring
    transfer -->|"uses"| spend
    exits -->|"uses"| payout
    transfer --> record
    check --> statement & account
    statement --> record
    account --> record
    pay --> record
    record --> tree
    ring --> tree
```

| Module | Holds or does |
|---|---|
| `record.vy` | the layout of the record and its field checks: values below `2^61`, field elements below p, `one_way` |
| `statement.vy` | the 80 public words, built from the state of the pool and the record |
| `transfer.vy` | `open`: the record read, `n == count` (`"stale"`), both roots in the window, both nullifiers unspent and distinct; `spend_both` once the proof is accepted |
| `ring.vy` | the count and the last 8,192 roots; `root(i)` refuses outside the window |
| `spend.vy` | the nullifier set |
| `queue.vy` | the queue of paid commitments, below |
| `check.vy` | the verifier address, read from the pinned entry, the exact shape of the verifier call, and the one accepted answer, 32 bytes holding 1 |
| `account.vy` | the ERC-4337 signature layout, the nonce key, the maximum cost of an operation |
| `pay.vy` | the commitment of a paid note through the Yul Poseidon2 |
| `intake.vy`, `payout.vy`, `exits.vy` | tokens in, payouts and credits, `claim` |
| `scale.vy` | the base units of a note unit for each asset |
| `tree.vy` | the depth of the tree and every constant that follows from it |

## A settlement, step by step

The order of `settle` in `ShieldedPool.vy`. A refusal at any step reverts the whole call, so it
leaves the pool as it was (`contracts/test/test_binding.py`).

```mermaid
flowchart TD
    A["settle(record, call, payee, idx, permit)"] --> B["transfer.open<br/>shape, n == count, roots in the window,<br/>values and fields in range, one way,<br/>a depositor is the sender, nullifiers unspent and distinct"]
    B --> C["scale.fix: amounts in base units"]
    C --> D["reserve: in the last eighth only<br/>a withdrawal to an outside account"]
    D --> E["msg.value is the ETH deposit, else zero"]
    E --> F["the 80 words: statement.words,<br/>with queue.take(idx) for words 64..79"]
    F --> G["check.shape: selector, offset 2592, length,<br/>zero padding, nothing after, the words"]
    G --> H{"staticcall the verifier,<br/>4,000,000 gas, answer 1?"}
    H -->|"no"| X["revert: proof"]
    H -->|"yes"| I["mark nf0 and nf1, push the new root,<br/>log Transfer"]
    I --> J["take a token deposit (intake.take)"]
    J --> K["pay the withdrawal or credit it"]
    K --> L["send relay and tip to payee"]
```

`queue.take` clears the slots it reads before the proof is checked; a revert undoes it.
`validateUserOp` runs the same checks with `queue.read` in place of `take`, so that a refused
proof, which returns rather than reverts, leaves no write; it takes the slots only after the
proof is accepted.

## The queue

`queue.vy` is a map `queued: HashMap[uint256, bytes32]` and a counter `tail`. `pay` writes
`queued[tail]` and increments `tail`; the `Pay` event logs the index. `settle` and
`validateUserOp` read `queued[i]` for each `i` of `idx` into words 64..79, in that order, zero
past the last, and clear the slot; each must be non-zero, so an unpaid, inserted or repeated
index is refused (`"queue"`). There is no head, no order between pending notes and no bound on
their number: `queued(i)` is the commitment while note `i` is pending and zero before and after.
The Lean model in `formal/` reads the queue as this map (`ShieldedPool/Queue.lean`: `take_ok`,
`take_some`), and `contracts/test/test_queue.py` and `test_conservation.py` check it on the
contract.

## Events

| Event | Fields |
|---|---|
| `Transfer` | `index` (indexed), `record`, `idx`: the subtree index, the 1,506-byte record and the queue indices it inserted |
| `Pay` | `index` (indexed), `cm`, `asset`, `payment`: the queue index, the commitment, the asset and the 1,186-byte ciphertext |

The two events carry the bytes themselves and not a hash of them. A wallet rebuilds the tree
from every record and finds its notes in every payment, so it must be able to read each one. A
hash would send it to the input of the transaction, and a call that reaches the pool through
another contract (a multisig, a smart account, a bundler contract) has no input a wallet can
parse: one such transfer would stop every wallet at that leaf until it found a node that
traces calls. With the bytes in the log, `eth_getLogs` on the pool address is the whole
history (`contracts/test/test_events.py`).

## Immutables and constants

| Name | Value |
|---|---|
| `VERIFIER` | the Yul transfer verifier, read at construction from the thin entry, whose code hash the pool checks |
| `POSEIDON` | the Yul Poseidon2 (`contracts/src/poseidon2`), its code hash checked at construction |
| `ENTRY_POINT` | the ERC-4337 EntryPoint v0.7, its code hash checked at construction |
| `EMPTY_ROOT` | `0x0a20974d92799973f6cc1400b912444a022bf6f44a35002634d503eccc221251`, the root of the empty tree: `ZEROS[DEPTH]` of `tree.vy` |

`contracts/src/tree.vy` is the one place the depth of the note tree is set: `DEPTH` (26, that
of the transfer statement), `SUB_HEIGHT` (3), the subtree index bound `INDEX_LIMIT =
2 ** (DEPTH - SUB_HEIGHT)` (the bound on every transfer count), and the table `ZEROS` of the
empty node at every height 0 to 26, from which `EMPTY_ROOT` is read. Vyper folds each to a
literal. The Python reference reads the same constants from that file, and the wallet core takes
its depth from the transfer statement (`air8::shield::layout`) and checks it against the file.

## Payouts

A payout forwards 2,300 gas for ETH and 100,000 for a token; one that fails is credited to its
recipient and paid by `claim`, so no recipient can make a transfer revert.

`claim` forwards all the gas left with the ETH it sends, so a recipient that is a
contract (a multisig, a smart account) is paid by a plain call. The credit is cleared
before the call, and every function that changes the pool holds the one lock, so a recipient that
calls back is refused. One that reverts stops only its own payment, which stays owed.

A token call that returns nothing counts as done: `transferFrom` on the way in (`intake.vy`),
`transfer` in a payout (`payout.vy`) and in `claim` (`exits.vy`), as the USDT of
mainnet answers. One that returns false is refused. On the way in the pool also requires that its
balance rose by exactly the amount, so a token that delivers less is refused, and an account with
no code is not a token (`contracts/test/test_token.py`).

## ERC-4337

The pool is the account. The operation of a withdrawal carries `abi.encode(record, call, idx)`, in
that one layout, as its signature, `call` the verifier calldata as in `settle` and `idx` a
`uint256[]` of at most four queue indices, and `claim(who, asset)` as its call. The layout: the
three offsets 96, 1664 and `1696 + ceil32(len(call))`; the record length 1506 at 96, the record
padded to 1,536 bytes; the call length at 1664 and the call padded to 32; the length of `idx` at
its offset and its words; nothing after. `SIGNATURE_MAX` is `96 + 32 + 1536 + 32 + CALL_MAX
rounded up to 32 + 32 + 128`, 104,512 bytes, with `CALL_MAX` 102,628 for a proof of at most
`PROOF_MAX` 100,000 bytes (`contracts/src/account.vy`). Its nonce key is the low 192
bits of `keccak256(nf0 || nf1)`.
Validation refuses a deposit, any init code or paymaster, and a relay below the maximum cost of
the operation, and a tip: the bundler is paid through the priority fee inside the gas price the
EntryPoint reimburses. The pool sends the EntryPoint only `missing` (ERC-4337 v0.7
`missingAccountFunds`) and credits the rest of the relay to the counterparty, the withdrawal
recipient the record names, so the EntryPoint deposit of the pool never holds more than one
prefund and no relay is left there (NKA-2026-172). Validation uses no
environment opcode, calls the verifier and the EntryPoint each with a fixed gas, reads GAS only
directly before a call, and touches only the storage of the pool, as ERC-7562 requires:
`contracts/test/test_erc7562.py` scans the opcodes of every contract, and
`contracts/test/test_erc7562_trace.py` traces the validation of a real withdrawal through the
code of the EntryPoint itself.

## The verifier

The pool verifier is the T2 Yul transfer verifier of NON-OS/STARKs `ab04a9d`
(`ci/starks_pin.py` holds every file to a checkout of that commit) behind the thin entry
`contracts/verifier/entry.vy`. The 16 Yul parts and the verifier are the creation code that solc
0.8.28 builds from `contracts/verifier/yul/src` (`contracts/verifier/yul/build.py`); the verifier
holds 17 part addresses, as `T2Deep` serves two calls. The entry holds the runtime code hash of
every part and of the verifier, so its constructor refuses any code that is not that build, and
the pool pins the code hash of the entry. The entry answers true only when the verifier returns
the word 1 ([reproducibility.md](reproducibility.md)).
