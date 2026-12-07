# Gas

Every figure is measured on the local EVM at the commit it appears in. A whole transaction counts
execution and calldata at the larger of the standard price and the EIP-7623 floor (10 gas per zero
byte and 40 per other byte).

## Paths

The pool verifier is the Yul verifier behind the thin entry (`contracts/verifier`); the Vyper
verifier beside it is a reference.

| Path | Execution | Whole transaction | Command |
|---|---|---|---|
| verify the pinned 55,594-byte proof, Yul | 1,507,896 | | `pytest -s contracts/test/test_verifier.py -k pinned` |
| verify the pinned proof, Vyper reference | 2,951,009 | | same |
| the verifier call the pool forwards, Yul, of its fixed 4,000,000 gas | 1,444,339 | | same |
| the verifier call the pool forwards, Vyper reference | 2,908,509 | | same |
| transfer, real proof, two notes inserted, steady state | 1,564,639 | 2,506,795 | `pytest -s contracts/test/test_gas_real.py -k steady` |
| transfer, real proof, two notes inserted, first writes, 59,748 bytes of calldata | 1,609,539 | 2,551,695 | same |
| transfer, real proof, a recipient alone inserting its one note and spending it (`self_insert`) | 1,621,140 | | `pytest -s contracts/test/test_verifier.py -k recipient_alone` |
| gasless withdrawal, `handleOps`, 60,676 bytes of calldata | 1,853,519 | 2,804,583 | `pytest -s contracts/test/test_account_real.py` |
| `validateUserOp` of that withdrawal, traced, Yul | 1,703,045 of the 5,000,000 bundler cap (34%) | | `pytest -s contracts/test/test_erc7562_trace.py` |
| `validateUserOp` of that withdrawal, traced, Vyper reference | 3,212,414 of the 5,000,000 bundler cap (64%) | | same |
| `pay` in ETH, first payment of a fresh pool | 89,096 | | `pytest -s contracts/test/test_pay.py -k fresh_slot` |
| `pay` in ETH, steady state: a fresh queue slot, as every payment writes | 54,896 | | same |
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
125,075 for a real transfer in steady state, 169,975 with its first writes, and 258,735 for the
`validateUserOp` of a real withdrawal. With a stand-in verifier (`pytest -s
contracts/test/test_gas.py -k total`), a transfer that inserts one pending note costs 108,272
and a withdrawal to an account that holds nothing 145,024. The parts of a transfer:

| Part | Gas |
|---|---|
| two nullifier writes | 40,140 |
| root ring write and count | 2,467 |
| the 80 public words and their check against the call | 21,734 |
| reading and clearing one pending note, its slot warm as measured | 538 |
| the verifier call: the shape checks and the forward | 11,352 |
| the `Transfer` event | 1,729 |

The local EVM keeps a slot warm from one call to the next, and here the slot was written in the
same uncommitted state, so the read and the clear cost 100 each. On chain the slot is cold and
was written by an earlier transaction: the read costs 2,100 and the clear 2,900, about 5,340 of
execution per inserted note, and the clear refunds 4,800 at the end of the transaction (EIP-3529,
within its cap of a fifth of the gas used), about 540 net. The real transfers above insert two
notes paid in the same test, so on chain their execution is about 9,600 higher and their refund
9,600.

## Bounds

The execution of the pool without its verifier is asserted under 1,000,000 gas in
`test_gas_real.py`. The whole real Yul settle is asserted under `PIN_TRANSFER_GAS`, a regression bound
just above its measured cost, so any increase fails; it is not a target. `test_gas.py` models the
whole transaction for a given proof size and verifier cost: about 570,500 gas for an 8 KB proof
and a 250,000-gas verifier, about 904,000 for 16 KB and 450,000 (random proof bytes move each by a
few dozen gas from run to run).
