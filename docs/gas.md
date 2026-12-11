# Gas

Every figure is gas on Osaka, the rules of Ethereum mainnet, measured on the local EVM at the
commit it appears in. Each measured call runs as a transaction on Osaka runs
(`contracts/test/as_tx.py`): every account and slot cold but its sender and target (EIP-2929),
SSTORE priced and refunded against the value of its slot when the call began (EIP-2200,
EIP-3529), transient storage cleared, and MODEXP priced by EIP-7883. A whole transaction is
21,000, the calldata (4 gas a zero byte, 16 any other) and the execution, less the refund (at most
a fifth of it), or the EIP-7623 floor (10 and 40 a byte) when that is more.

The figures are held to a real chain. In CI, after the suite, `contracts/test/anvil_gas.py` sets
the state the suite built for the real transfer (first writes and steady state) and the real
withdrawal on a fresh anvil chain (Foundry 1.10.1, `--hardfork osaka`), sends the same calldata
from the same sender as a transaction, and fails unless the gas anvil charges equals the whole
transaction below. `contracts/test/test_cold_calls.py` fails if one call measured twice costs two
figures.

Before this model the local EVM kept warm what a deployment touched (a verify through the entry
read 37,500 low), priced MODEXP by Prague (2,688 low a verify), and read each slot written in the
same test as never committed (each clear of a slot paid earlier read 2,800 low).

## Paths

The pool verifier is the Yul verifier behind the thin entry (`contracts/verifier`); the Vyper
verifier beside it is a reference.

| Path | Execution | Whole transaction | Command |
|---|---|---|---|
| verify the pinned 51,626-byte proof, Yul | 1,398,364 | | `pytest -s contracts/test/test_verifier.py -k pinned` |
| verify the pinned proof, Vyper reference | 2,739,304 | | same |
| the verifier call the pool forwards, Yul, of its fixed 4,000,000 gas | 1,332,412 | | same |
| the verifier call the pool forwards, Vyper reference | 2,739,304 | | same |
| transfer, real proof, two notes inserted, steady state | 1,496,519 | 2,377,447 | `pytest -s contracts/test/test_gas_real.py -k steady` |
| transfer, real proof, two notes inserted, first writes, 56,516 bytes of calldata | 1,538,619 | 2,419,547 | same |
| transfer, real proof, a recipient alone inserting its one note and spending it (`self_insert`) | 1,542,174 | | `pytest -s contracts/test/test_verifier.py -k recipient_alone` |
| gasless withdrawal, `handleOps`, 57,444 bytes of calldata | 1,791,006 | 2,651,038 | `pytest -s contracts/test/test_account_real.py` |
| `validateUserOp` of that withdrawal, traced, Yul | 1,619,980 of the 5,000,000 bundler cap (32%) | | `pytest -s contracts/test/test_erc7562_trace.py` |
| `validateUserOp` of that withdrawal, traced, Vyper reference | 3,039,585 of the 5,000,000 bundler cap (60%) | | same |
| `validateUserOp` of that withdrawal with one proof bit flipped, traced, Yul: returns SIG_VALIDATION_FAILED, the EntryPoint refuses with AA24 | 405,518 | | same |
| `pay` in ETH, first payment of a fresh pool | 101,729 | | `pytest -s contracts/test/test_pay.py -k fresh_slot` |
| `pay` in ETH, steady state: a fresh queue slot, as every payment writes | 67,529 | | same |
| the Poseidon2 `commit` inside `pay` | 15,784 | | `pytest -s contracts/test/test_notes.py -k poseidon2` |

A transfer carries the complete calldata of its verifier call, `verify(proof, words)`: the
selector, the offset 2592, the 80 public words, the proof length and the proof padded to 32
bytes. The pool checks the selector, the offset, the length, the zero padding, that no byte
follows, and that the words are the ones it computes, then forwards the bytes as they are with a
fixed 4,000,000 gas. The proof is copied into memory once and never encoded again.

The steady state is a transfer on a pool in use: the root ring slot it writes already non-zero
and the payee an existing account. First writes is the real fixture as it is, each of those
written for the first time (`test_gas_real.py::test_a_real_transfer_first_and_in_steady_state`).
Every `pay` writes a queue slot that was zero, and each transfer clears the slots it inserts, so
no slot is written twice by `pay`: its steady cost is the one figure above, whatever the number
of pending notes.

## The pool alone

The execution of the pool without the verifier call (`pytest -s contracts/test/test_gas_real.py`):
157,802 for a real transfer in steady state, 199,902 with its first writes, and 278,954 for the
`validateUserOp` of a real withdrawal. With a stand-in verifier (`pytest -s
contracts/test/test_gas.py -k total`), a transfer that inserts one pending note costs 139,675
and a withdrawal to an account that holds nothing 179,227. The parts of a transfer:

| Part | Gas |
|---|---|
| two nullifier writes | 40,140 |
| root ring write and count, each slot already non-zero | 8,067 |
| the 80 public words and their check against the call | 21,734 |
| reading and clearing one pending note, and naming it in the event | 5,668 |
| the verifier call: the shape checks and the forward | 11,436 |
| the `Transfer` event, with the 1,506-byte record | 15,196 |

The event carries the record and the queue indices themselves (`docs/contracts.md`, Events): 8 gas
a byte of log data, against 1,729 for a log of the hash alone. The `Pay` event carries the
1,186-byte payment the same way, 10,471 of the cost of a `pay`. That is 0.6% of a transfer, and
it is what lets a wallet read the pool from its logs whatever contract sent the call.

Reading a pending note costs 2,100 (cold) and clearing it 2,900, as it was written by an earlier
transaction; the clear refunds 4,800 at the end of the transaction (EIP-3529, within its cap of a
fifth of the gas used). The execution above counts no refund; the whole transaction does: 9,600
for the two notes of the real transfer, 19,900 for the real withdrawal.

## Bounds

The execution of the pool without its verifier is asserted under 1,000,000 gas in
`test_gas_real.py`. The whole real Yul settle is asserted under `PIN_TRANSFER_GAS`, a regression bound
just above its measured cost, so any increase fails; it is not a target. `test_gas.py` models the
whole transaction for a given proof size and verifier cost: about 580,000 gas for an 8 KB proof
and a 250,000-gas verifier, about 913,000 for 16 KB and 450,000 (random proof bytes move each by a
few dozen gas from run to run).
