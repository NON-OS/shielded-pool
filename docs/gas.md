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
| transfer, real proof, 61,700 bytes of calldata | 1,854,516 | 2,856,452 | `pytest -s contracts/test/test_gas.py` |
| gasless withdrawal, `handleOps`, 63,044 bytes of calldata | 2,191,845 | 3,208,829 | `pytest -s contracts/test/test_account_real.py` |
| `validateUserOp` of that withdrawal, traced | 2,040,358 of the 5,000,000 bundler cap (40%) | | `pytest -s contracts/test/test_erc7562_trace.py` |
| `pay` in ETH, first payment of a fresh pool | 88,772 | | `pytest -s contracts/test/test_pay.py` |
| `pay` in ETH on a ring slot used before | 39,972 | | same |
| `pay` in ETH on a fresh ring slot, steady state | 57,072 | | same |
| the Poseidon2 `commit` inside `pay` | 15,784 | | `pytest -s contracts/test/test_notes.py -k poseidon2` |

## The pool alone

The execution of the pool without the verifier call (`pytest -s contracts/test/test_gas.py`):
225,899 for a real transfer and 399,783 for the `validateUserOp` of a real withdrawal. With a
stand-in verifier, a transfer costs 137,879 and a withdrawal to an account that holds nothing
174,631. The parts of a transfer:

| Part | Gas |
|---|---|
| two nullifier writes | 40,140 |
| root ring write and count | 2,467 |
| the 80 public words | 18,082 |
| reading the queue | 2,935 |
| the verifier call, its calldata copy | 40,296 |
| the `Transfer` event | 1,729 |

## The cap

A transfer is held to 1,000,000 gas for the whole transaction. The execution of the pool
without its verifier is asserted under the cap in `test_gas.py`; the whole transaction, verifier
included, is asserted against the measured figure, so any regression fails. At the proof
parameters pinned in this tree the verifier alone takes the transfer over the cap. `test_gas.py`
models the whole transaction for a given proof size and verifier cost: 587,193 gas for an 8 KB
proof and a 250,000-gas verifier, 921,086 for 16 KB and 450,000.
