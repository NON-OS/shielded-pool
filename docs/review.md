# Adversarial review, December 2026

In December 2026 the proof system (NON-OS/STARKs), this pool and the LØNEWOLF wallet were
reviewed as an attacker would review them. The review was read-only: it sent no transaction to
any public chain. It worked against the live contracts, local builds, anvil on 127.0.0.1 and a
read-only fork of mainnet. It is not an external audit by a firm. It found 23 issues, NS-01 to
NS-23. This page lists every one and sets out those of the pool.

No issue let anyone take funds from the pool. The pool at
`0xaFd32F7b0E40844257853473602F8Cb6570E21E2` stays as deployed: it has no owner and cannot be
changed, and nothing found requires a new one.

## All findings

| ID | What | Where | Severity | Status |
|---|---|---|---|---|
| NS-01 | The verifier accepts a proof that spends one note twice | STARKs | Critical | The pool refuses it, below |
| NS-02 | A JSON parser differential defeats the two-node check | wallet | High | Fixed in the wallet |
| NS-03 | `balance` asks both accounts of a wallet at the same node first | wallet | High | Fixed in the wallet |
| NS-04 | The published mainnet cycle is linkable on chain | operations | Medium | Stated, below |
| NS-05 | A changelog line said the AIR refuses equal nullifiers | STARKs | Medium | Corrected in STARKs |
| NS-06 | The documented mainnet self-check aborted on the live pool | here | Low | Fixed, below |
| NS-07 | With the hash terms the bound is 139.5 to 139.6 bits, not 140.2 | STARKs | Info | Corrected and proved in Lean |
| NS-08 | The one-bit-flip count is 564,288, not 560,928 | STARKs | Info | Corrected and measured |
| NS-09 | Verification gas differs by Foundry version | STARKs | Info | Both stated |
| NS-10 | The out-of-domain degree is 16,438, not 16,384 | STARKs | Info | Corrected in Lean |
| NS-11 | The superseded pool still holds funds | operations | Info | Stated, below |
| NS-12 | 111 DEEP coefficients, not 110 | STARKs | Info | Corrected |
| NS-13 | A README listed the superseded deployment as live | STARKs | Info | Corrected |
| NS-14 | Soundness prose said m = 6; the code uses m = 5 | STARKs | Info | Corrected |
| NS-15 | Wallet hardening: memory, Tor probe, commit signatures | wallet | Info | Partly fixed in the wallet |
| NS-16 | The wallet log parser reads past the result array | wallet | Info | Closed in the wallet |
| NS-17 | Receipt, fee and nonce reads have no second opinion | wallet | Info | Answered in the wallet |
| NS-18 | Single-node mode turns off the integrity checks | wallet | Info | Fixed in the wallet |
| NS-19 | Anyone can keep pending transfers stale for gas alone | here | Low | Stated, below |
| NS-20 | An operation naming a queue slot can be front-run | here | Info | Liveness only, below |
| NS-21 | Fixed 4,000,000 verifier gas; 1.80 times headroom | here | Info | Stated, below |
| NS-22 | A token issuer can freeze the pool balance of its token | here | Info | Stated, below |
| NS-23 | The note binding floor is about 128 bits | STARKs | Info | Stated in STARKs |

NON-OS/STARKs `docs/11-review.md` and NON-OS/lonewolf-wallet `docs/review.md` set out the
others.

## NS-01 · One note spent twice

The transfer AIR proves each nullifier from its note but not that the two differ, so the
verifier generated from STARKs `875988c`, deployed at
`0x1917056E12E6864B514f40D82d3c653c537A652A`, accepts a proof that spends one note in both
inputs. The pool refuses such a transfer before anything moves:
`assert w[sr.NF0] != w[sr.NF1], "spent"` (`contracts/src/transfer.vy`), and it refuses any
nullifier already spent. The proof `spec/t2-same-note` of STARKs is such a transfer, and the
verifiers STARKs now generates refuse it on their own. The pool needs no change.

## NS-04 · The first mainnet cycle is linkable

The three accounts of the filmed first run were funded by the deployer in nearby blocks, and both
withdrawals were direct `settle` calls paid by the withdrawing account. The run shows that the
pool works on mainnet; it does not show a private withdrawal. For privacy, fund a withdrawal
account from no account linked to the deposit, or withdraw through ERC-4337, where the relay fee
pays the gas ([wallet.md](wallet.md)).

## NS-06 · The self-check aborted

`deploy.py --verify` asked the live pool to hold no transfer yet, a check meant only for the
moment right after a deployment. After the first use it aborted. The check after deployment and
`--verify` are now apart: `--verify` checks the 20 codes, the pins and the pinned proof, and not a
count. Held by `test_a_rehearsal_that_stopped_is_finished_and_verified`, which runs `--verify`
from a state shaped like `contracts/deploy/mainnet.json` after the pool was used: it fails on the
old script and passes now. Measured on mainnet, read only:

```bash
python3 contracts/deploy/deploy.py --rpc https://ethereum-rpc.publicnode.com --state contracts/deploy/mainnet.json --verify --no-stake
```

printed `self check: 20 codes equal the plan; the pinned proof (70,536 bytes) verifies on chain`
and `DEPLOYED AND CHECKED` at block 26,630,407.

## NS-11 · The superseded pool

The pool before this one, `0x5a9f8258…49DF`, still held 0.0015 ETH and 850 NOX at the time of
the review. It has the two bugs this pool fixed ([../CHANGELOG.md](../CHANGELOG.md)). Anyone with
notes there should withdraw them with LØNEWOLF `v1.0.0`, which names that pool, and no one should deposit there.

## NS-19 · Stale transfers

Each transfer proves an insert at index `n` and the pool requires `n == count`, so a proof is
valid for one pool state. A transfer that moves nothing costs only its gas, so anyone can land
one ahead of each pending transfer and make it stale. The review measured about 0.00114 ETH for
each one at a base fee of 0.33 gwei, about 8.23 ETH to do it in every block for a day. Nothing is
lost: the nullifiers stay unspent, and the owner proves again. LØNEWOLF names the case before
signing and says to run the command again. A design that accepts any recent root is a new
statement version, not a change to this pool.

## NS-20 · A queue slot can be front-run

A withdrawal that also inserts a pending queue slot fails with `queue` or `stale` if someone
takes the slot first. Nothing is lost (`test_queue_frontrun_only_griefs_liveness_no_loss`).

## NS-21 · Fixed verifier gas

The pool forwards exactly 4,000,000 gas to the verifier and nothing can change it. Over 300
honest proofs the review measured 2,188,842 to 2,228,333 gas on a local build, and 2,193,582 to
2,223,226 through the live verifier (read-only `eth_call`, block 26,630,293): 1.80 times
headroom. A future fork that raised the cost of this opcode mix by 80 % would stop every
transfer, withdrawals included. No such proposal is known; each upcoming fork should be measured
against this ratio before it lands.

## NS-22 · Token freeze

A note is worth what its token contract lets the pool move. USDC can be frozen by its issuer, and
a frozen pool would make every USDC note unspendable. NOX cannot be frozen: its last
implementation ends upgrades, roles and pause for good (read on chain and set out in the
LØNEWOLF review). ETH notes carry no such risk. The pool itself has no switch of any kind.

## How to check

```bash
cargo test --release
```

```bash
cd contracts/test && python3 -m pytest -q
```
