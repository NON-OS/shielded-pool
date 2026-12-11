# Contracts

`contracts/src/ShieldedPool.vy` (Vyper 0.4.3) and its modules. Every external entry below works
from any account.

## Entries

| Function | Effect |
|---|---|
| `settle(record, call, payee, idx[, permit])` | checks that `call` is exactly `verify(proof, words)` with the 80 words the pool computes and forwards it to the verifier, marks both nullifiers, records the root R', inserts the pending notes at the queue indices `idx` (`uint256[]`, at most four, in the order of the leaves `q0..q3`), takes a deposit (with an optional EIP-2612 permit) or pays a withdrawal, pays relay and tip to `payee`; in the last `tree.RESERVE` subtrees, only a withdrawal to an outside account |
| `pay(asset, units, t, payment[, permit])` | takes `units` of `asset` plus 0.3%, computes the commitment of the note and writes it at queue index `tail`; refused once the count reaches the last `tree.RESERVE` subtrees ([protocol.md](protocol.md#capacity)) |
| `validateUserOp(op, op_hash, missing)` | ERC-4337 validation of a withdrawal: the same checks as `settle`, the payout credited, a tip refused, only `missing` paid to the EntryPoint and the rest of the relay credited to the counterparty in ETH; a proof that does not verify returns SIG_VALIDATION_FAILED (1) with only `missing` paid and nothing written, every other error reverts |
| `claim(to, asset)` | pays a credited payout to `to` |
| `send_fees(asset)` | sends the accrued fees in `asset`, but one base unit, to the fee receiver |
| `stake()` | adds the value sent to the EntryPoint stake of the pool, which nothing can unlock |

Views: `count`, `root(i)`, `EMPTY_ROOT`, `spent(nf)`, `owed(to, asset)`, `fees(asset)`,
`queued(i)`, `tail`, `VERIFIER`, `POSEIDON`, `ENTRY_POINT`, `FEE_RECEIVER`, `FEE_BPS`.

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
| `FeesSent` | `asset` (indexed), `amount` |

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
| `FEE_RECEIVER` | the account `send_fees` pays; not the zero address |
| `FEE_BPS` | 30, in the source |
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

`claim` and `send_fees` forward all the gas left with the ETH they send, so a recipient that is a
contract (a multisig, a smart account) is paid by a plain call. The credit or the fees are cleared
before the call, and every function that changes the pool holds the one lock, so a recipient that
calls back is refused. One that reverts stops only its own payment, which stays owed.

A token call that returns nothing counts as done: `transferFrom` on the way in (`intake.vy`),
`transfer` in a payout (`payout.vy`) and in `claim` and `send_fees` (`exits.vy`), as the USDT of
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
rounded up to 32 + 32 + 128`, 74,528 bytes (`CALL_MAX` 72,644). Its nonce key is the low 192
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

The pool verifier is the Yul transfer verifier of NON-OS/STARKs `d3997a7` (its files unchanged
since `6bee549`; `ci/starks_pin.py` holds them to a checkout of that commit) behind the thin entry
`contracts/verifier/entry.vy`. The 14 Yul parts and the verifier are the creation code that solc
0.8.28 builds from `contracts/verifier/yul/src` (`contracts/verifier/yul/build.py`). The entry
holds the runtime code hash of every part and of the verifier, so its constructor refuses any
code that is not that build, and the pool pins the code hash of the entry. The entry answers true
only when the verifier returns the word 1. `contracts/verifier/vyper` is the Vyper verifier of the
same commit, a reference the tests compare against ([reproducibility.md](reproducibility.md)).
