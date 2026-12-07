# Gas

Every figure is measured on the local EVM at the commit it appears in. A whole transaction counts
execution and calldata at the larger of the standard price and the EIP-7623 floor (10 gas per zero
byte and 40 per other byte).

## Paths

The pool verifier is the Yul verifier behind the thin entry (`contracts/verifier`); the Vyper
verifier beside it is a reference.

| Path | Execution | Whole transaction | Command |
|---|---|---|---|
| verify the pinned 60,032-byte proof, Yul | 1,630,453 | | `pytest -s contracts/test/test_verifier.py -k pinned` |
| verify the pinned proof, Vyper reference | 3,164,321 | | same |
| the verifier call the pool forwards, Yul, of its fixed 4,000,000 gas | 1,566,071 | | same |
| the verifier call the pool forwards, Vyper reference | 3,121,821 | | same |
| transfer, real proof, steady state | 1,689,773 | 2,706,989 | `pytest -s contracts/test/test_gas.py -k steady` |
| transfer, real proof, first writes, 64,356 bytes of calldata | 1,754,573 | 2,771,789 | same |
| gasless withdrawal, `handleOps`, 65,700 bytes of calldata | 1,992,320 | 3,024,056 | `pytest -s contracts/test/test_account_real.py` |
| `validateUserOp` of that withdrawal, traced, Yul | 1,839,671 of the 5,000,000 bundler cap (36%) | | `pytest -s contracts/test/test_erc7562_trace.py` |
| `validateUserOp` of that withdrawal, traced, Vyper reference | 3,452,123 of the 5,000,000 bundler cap (69%) | | same |
| `pay` in ETH, first payment of a fresh pool | 88,772 | | `pytest -s contracts/test/test_pay.py` |
| `pay` in ETH on a ring slot used before | 39,972 | | same |
| `pay` in ETH on a fresh ring slot, steady state | 57,072 | | same |
| the Poseidon2 `commit` inside `pay` | 15,784 | | `pytest -s contracts/test/test_notes.py -k poseidon2` |

A transfer carries the complete calldata of its verifier call, `verify(proof, words)`: the
selector, the offset 2592, the 80 public words, the proof length and the proof padded to 32
bytes. The pool checks the selector, the offset, the length, the zero padding, that no byte
follows, and that the words are the ones it computes, then forwards the bytes as they are with a
fixed 4,000,000 gas. The proof is copied into memory once and never encoded again.

The steady state is a transfer on a pool in use: the root ring slot it writes and the queue head
already non-zero and the payee an existing account. First writes is the real fixture as it is,
each of those written for the first time (`test_gas.py::test_a_real_transfer_first_and_in_steady_state`).

## The pool alone

The execution of the pool without the verifier call (`pytest -s contracts/test/test_gas.py`):
125,529 for a real transfer in steady state, 190,329 with its first writes, and 263,607 for the
`validateUserOp` of a real withdrawal. With a stand-in verifier, a transfer costs 110,275 and a
withdrawal to an account that holds nothing 147,027. The parts of a transfer:

| Part | Gas |
|---|---|
| two nullifier writes | 40,140 |
| root ring write and count | 2,467 |
| the 80 public words and their check against the call | 21,731 |
| reading the queue | 3,234 |
| the verifier call: the shape checks and the forward | 11,348 |
| the `Transfer` event | 1,729 |

## Bounds

The execution of the pool without its verifier is asserted under 1,000,000 gas in
`test_gas.py`. The whole real Yul settle is asserted under `PIN_TRANSFER_GAS`, a regression bound
just above its measured cost, so any increase fails; it is not a target. `test_gas.py` models the
whole transaction for a given proof size and verifier cost: 570,944 gas for an 8 KB proof and a
250,000-gas verifier, 904,213 for 16 KB and 450,000.
