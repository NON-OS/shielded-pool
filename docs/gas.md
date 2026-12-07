# Gas

Every figure is measured on the local EVM at the commit it appears in. A whole transaction counts
execution and calldata at the larger of the standard price and the EIP-7623 floor (10 gas per zero
byte and 40 per other byte).

## Paths

| Path | Execution | Whole transaction | Command |
|---|---|---|---|
| verify the pinned 61,282-byte proof | 3,209,699 | | `pytest -s contracts/test/test_verifier.py -k pinned` |
| transfer, real proof, 62,916 bytes of calldata | 3,436,350 | 4,457,346 | `pytest -s contracts/test/test_verifier.py -k real` |
| gasless withdrawal, `handleOps`, 63,524 bytes of calldata | 3,758,238 | 4,783,070 | `pytest -s contracts/test/test_account_real.py` |
| `validateUserOp` of that withdrawal, traced | 3,606,543 of the 5,000,000 bundler cap | | `pytest -s contracts/test/test_erc7562_trace.py` |
| `pay` in ETH, first payment of a fresh pool | 104,286 | | `pytest -s contracts/test/test_pay.py` |

## The pool's own execution

The pool's execution per settlement, with the verifier's cost left out (`pytest -s
contracts/test/test_gas.py`): a transfer 137,879, a withdrawal to an account that holds nothing
174,631. Its parts:

| Part | Gas |
|---|---|
| two nullifier writes | 40,140 |
| root ring write and count | 2,467 |
| the 80 public words | 18,082 |
| reading the queue | 2,935 |
| the verifier call, its calldata copy | 40,296 |
| the `Transfer` event | 1,729 |

## The cap

A transfer is held to 1,000,000 gas for the whole transaction. At the proof parameters pinned in
this tree the verifier alone costs more than that, so the transfer and withdrawal figures above
are over the cap. `test_gas.py` models the whole transaction for a given proof size and verifier
cost: 587,313 gas for an 8 KB proof and a 250,000-gas verifier, 921,302 for 16 KB and 450,000.
