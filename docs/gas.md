# Gas

Every figure is measured on the local EVM at the commit it appears in. A whole transaction counts
execution and calldata at the larger of the standard price and the EIP-7623 floor (10 gas per zero
byte and 40 per other byte).

## Paths

The pool verifier is the Yul verifier behind the thin entry (`contracts/verifier`); the Vyper
verifier beside it is a reference.

| Path | Execution | Whole transaction | Command |
|---|---|---|---|
| verify the pinned 61,282-byte proof, Yul | 1,654,460 | | `pytest -s contracts/test/test_verifier.py -k pinned` |
| verify the pinned proof, Vyper reference | 3,209,699 | | same |
| transfer, real proof, 62,916 bytes of calldata | 1,880,314 | 2,901,310 | `pytest -s contracts/test/test_gas.py` |
| gasless withdrawal, `handleOps`, 63,524 bytes of calldata | 2,205,109 | 3,229,941 | `pytest -s contracts/test/test_account_real.py` |
| `validateUserOp` of that withdrawal, traced | 2,053,414 of the 5,000,000 bundler cap (41%) | | `pytest -s contracts/test/test_erc7562_trace.py` |
| `pay` in ETH, first payment of a fresh pool | 106,462 | | `pytest -s contracts/test/test_pay.py` |
| `pay` in ETH on a ring slot used before | 57,662 | | same |

## The pool alone

The execution of the pool without the verifier call (`pytest -s contracts/test/test_gas.py`):
226,127 for a real transfer and 400,008 for the `validateUserOp` of a real withdrawal. With a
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
models the whole transaction for a given proof size and verifier cost: 587,313 gas for an 8 KB
proof and a 250,000-gas verifier, 921,302 for 16 KB and 450,000.
