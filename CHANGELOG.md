# Changelog

The pool, its verifier and the wallet core. Git holds the detail; each line names the commit its
figures come from.

## Unreleased

- **The challenge is Season 1: six notes in six wallets.** A Vault note tests the proof system,
  a Ghost note a private send, and four Ladder notes the vault seal with 2, 3, 4 and 6 secret
  words. Each note is won by spending it, read by anyone with `spent(bytes32)` on its published
  nullifier; a privacy round of twenty committed bits tests the send. The season runs 30 days,
  then every unspent note is withdrawn in public and Season 2 opens.
- **`deploy.py --verify` checks a pool in use (NS-06).** It asked the pool to hold no transfer
  yet, so the documented self-check aborted on the live pool after its first use. That check now
  runs only right after a deployment; `--verify` checks the 20 codes, the pins and the pinned
  proof. Measured read only against mainnet: `DEPLOYED AND CHECKED` at block 26,630,407.
- **docs/review.md.** The adversarial review of December 2026: 23 findings, what each means for
  this pool and what was done. No change to the deployed contracts is needed.

## 2026-12-14

- **A withdrawal by operation binds its gas.** The payee a gasless withdrawal is proved for is
  the low 20 bytes of `keccak256(abi.encode(EntryPoint, accountGasLimits, preVerificationGas,
  gasFees))` (`account.vy`, `core::account::Gas::payee`), so a bundler that wraps the proof in
  an operation with other gas fields fails at `words` (AA23). Before, the same proof could be
  sent with gas fields that took the whole relay or starved the payout.
- **A token unit is fixed only by a deposit.** `decimals()` must answer exactly one word, or
  the asset is refused (`decimals`); there is no fallback figure. A transfer that moves no
  value fixes nothing, and a payout reads the figure already fixed.
- **No payout to the pool itself** (`payout to pool`): such ETH would be frozen.
- **The insert cover is the four oldest waiting notes**, whoever owns them, so an insert no
  longer shows which pending notes belong to the sender.
- **STARKs `875988c`.** DEEP draws a second coefficient for each column at gz, so the T2 bound
  needs no assumption beyond BCIKS20 Theorem 1.6; the wide Merkle part refuses a salt at or
  above p; the AIR refuses two equal nullifiers. The six settlements are proved again.
- `settle` pays relay and tip only to its caller. A gasless withdrawal copied out of the
  mempool into `settle` named as payee the gas word of the operation, an address no one
  holds, and sent its whole relay there (`test_op_copy.py`). A proof tied to the count can be
  made stale by one transfer a block; the cost and the way out are in docs/security.md.
- `Phrase::text` writes into one buffer sized once, so no copy of the words is left in freed
  memory. `serde_json` 1.0.157 clears three advisories; `cargo deny` runs in CI.
- Measured on a local EVM and held to anvil (`test_gas_real.py`, `test_account_real.py`,
  `anvil_gas.py`): a real transfer 3,529,811 gas with its first writes and 3,512,711 in
  steady state; a gasless withdrawal 3,826,636 for the whole `handleOps`, its
  `validateUserOp` 2,501,506 of the 5,000,000 bundler cap. The deployment is 21 transactions
  and 63,942,611 gas, rehearsed on anvil on 127.0.0.1. The pool at
  `0x5a9f8258047e7A328A11B324f7B8f990FC6249DF` runs the code before these changes.
- **Deployed again on mainnet** from `714ac3c`, without the stake:
  `0xaFd32F7b0E40844257853473602F8Cb6570E21E2`, blocks 26,627,829 to 26,627,896, 20
  transactions, 63,884,567 gas. Every contract is in docs/mainnet.md.
- `deploy.py` reads the code of a new contract at the block of its receipt and asks again while
  a node answers with no code: on mainnet a node one block behind stopped the first run after
  the last transaction; the same command finished it, sending nothing.
- **First use on mainnet.** LØNEWOLF ran one full cycle against the new pool over Tor: two
  deposits, an insert, two private payments and two withdrawals, every receipt status 1,
  0.00162018 ETH in fees; an insert 3,562,686 gas, a private payment 3,523,373 to 3,555,193, a
  withdrawal 3,577,285 to 3,599,631, proofs of 69,626 to 71,096 bytes in calls of 74,052 to 75,524 bytes. The transactions are in
  docs/mainnet.md.

## 2026-12-13

- **The pool proves and verifies at T2: 141.4 proven bits.** The wallet core proves at
  `stark8::stark::T2` with Keccak35 (rate 2^-9, 27 queries, every grind 24 bits, 280-bit digests
  and transcript), vendored from NON-OS/STARKs `ab04a9d` and checked file by file against its
  `git archive`. The verifier is the T2 Yul verifier and its 16 parts behind the T2 entry; the
  six pinned settlements are proved again at T2 (`spec/vectors/*_t2`), and the proof bound is
  100,000 bytes. A withdrawal asks 4,400,000 verification, 100,000 call and 3,300,000
  pre-verification gas: its 75,524 bytes of calldata need about 3.0 million at the EIP-7623
  floor. The T1 Vyper reference is removed: it cannot read a T2 proof. `ci/starks_pin.py` holds
  the verifier to a checkout of `ab04a9d` and runs in CI. Soundness: `formal/soundness/t2.md`.
  The T2 verifier at `ab04a9d` reads no GAS opcode, so `validateUserOp` keeps the ERC-7562
  rules (`test_erc7562.py`). Measured on a local EVM (`test_gas_real.py`,
  `test_account_real.py`, `test_erc7562_trace.py`): a real transfer 3,421,304 gas with its
  first writes and 3,379,204 in steady state; a gasless withdrawal 3,680,544 for the whole
  `handleOps`, its `validateUserOp` 2,352,980 of the 5,000,000 bundler cap. The deployment is 21
  transactions and 63,118,451 gas, rehearsed on anvil on 127.0.0.1 (`contracts/deploy/gas.json`).

- **A first use with a token, and a node that caps the log range.** `first_use.py --asset NOX`
  (or a token address) deposits with an `approve` of exactly the amount and a `pay`, inserts
  by a `settle`, and withdraws by a `settle` the account sends: an operation pays its relay in
  ETH, which a token note cannot. After each step it reads the chain: the allowance, the
  commitment queued, the balance of the pool grown by exactly the amount, the count, and the
  recipient paid to the base unit. `--log-blocks N` reads the logs in pages of at most N
  blocks (`Sync` in `devnet/wallets.py`), for a node that refuses a wider range. On an anvil
  fork of mainnet with the deployed pool and the live NOX token: approve 51,068 gas, pay
  176,556, insert 2,377,921, withdrawal 2,416,647, FIRST USE DONE.
- **A private payment in the first use.** `first_use.py --send UNITS` pays UNITS from the first
  wallet to a second fresh wallet inside the pool, then each withdraws by a `settle`. The
  payment is checked from its log: one `Transfer` whose record moves nothing in or out and
  names no counterparty. On the same fork, with NOX: the payment 2,378,838 gas, the two
  withdrawals 2,408,820 and 2,393,727, both wallets empty at the end.

## 2026-12-11

- **The pool takes no fee.** It took 0.3% of every deposit and withdrawal for a receiver fixed
  at deployment. The rate, the receiver, the accrued fees and `send_fees` are removed
  (`fee.vy` is deleted): a deposit and a payment cost exactly their amount, a withdrawal pays
  exactly its amount, and the pool holds exactly the value of its notes and what it owes. The
  constructor takes no receiver, so the deployment names nobody. No entry, no storage slot and
  no immutable could start a fee: `contracts/test/test_no_fee.py`, 4 tests, reads the ABI, the
  constructor and the storage layout, and refuses a deposit one wei over or under. The Lean
  model drops the fee state and proves `money`: the pool holds `UNIT * value of the notes +
  owed`, with no third term. The wallet core has `base` where it had `gross` and `net`. A
  transfer costs 571 gas less (2,418,976 whole, first writes), a gasless withdrawal 22,763
  less (2,628,275), a `pay` in ETH 62,182 (79,282 for the first), the deployment 187,857 less
  (60,997,303). The earlier entry below describes `send_fees` as it was.
- **A fee receiver or a recipient that is a contract could not be paid ETH by a plain call.**
  `claim` and `send_fees` sent ETH with the 2,300 gas stipend. A multisig behind a proxy needs
  more to take ETH, so `send_fees` to such a receiver reverted, and so did the `claim` of a
  withdrawal to a contract wallet; each went through only with an access list that names the
  wallet. The fee receiver is fixed for ever, so the fees in ETH would have depended on that
  for ever. Both now forward all the gas left (`exits.vy`). The amount is cleared before the
  call and all six functions that change the pool hold one lock. Found on a local fork of
  mainnet with a 3 of 5 Safe 1.4.1 as the receiver: the plain `send_fees` failed, the same call
  with an access list paid. A payout inside a settlement still forwards 2,300 and credits what
  is refused. `contracts/test/test_exits.py`, 3 tests, with `harness/contract_wallet.vy`: a
  contract wallet is credited by the settlement and paid by `claim`; the fees reach a receiver
  that is one; a recipient that calls `claim`, `send_fees` and `stake` while it is paid is
  refused each time and paid once.
- **A call through another contract hid the record from every wallet.** The `Transfer` and
  `Pay` events logged the keccak256 of the record and of the payment, and a wallet read the bytes
  from the input of the transaction. A `settle` or a `pay` sent through another contract (a
  multisig, a smart account, a contract that bundles) has no such input: every wallet would have
  stopped at that leaf, unable to rebuild the tree, until it found a node that traces calls. The
  events now carry the bytes: `Transfer(index, record, idx)` and `Pay(index, cm, asset, payment)`.
  A wallet reads the pool from `eth_getLogs` on the pool address alone and fetches no
  transaction. Found while writing the sync of the NONOS wallet. A transfer costs 14,532 gas
  more (2,419,547 whole, first writes), a `pay` 10,471 more, the deployment 72,903 more
  (61,185,160). Runtime 16,818 to 17,155 bytes. `contracts/test/test_events.py`, 3 tests: a
  payment and a transfer sent in two pieces through `harness/forwarder.vy` read whole from their
  logs, and the logs of fixed calls are pinned in `test/vectors/events.json` for a second reader.
- **A token whose calls return nothing was refused.** `pay` and a deposit by proof reverted on a
  token whose `transferFrom` returns no value, and `claim` and `send_fees` on one whose `transfer`
  returns none: the USDT of mainnet is such a token. `intake.vy` and `exits.vy` now take an empty
  answer as done (`default_return_value=True`); a token that answers false is still refused, the
  pool still requires its balance to rise by exactly the amount, and an account with no code is
  still not a token. Found by the devnet on a fork of mainnet. Runtime 16,770 to 16,818 bytes.
  `contracts/test/test_token.py`, 3 tests, with `contracts/test/harness/mute_token.vy`.
- The devnet, one command (`contracts/devnet/run.py`): anvil on 127.0.0.1, the 18 transactions of
  the mainnet plan, then every flow and every refusal as real transactions with real proofs, each
  balance checked to the base unit after every step. On a fresh chain: 72 transactions accepted,
  28 refused as expected. On a local fork of mainnet, read only, with the USDC, USDT, DAI and
  WETH of mainnet: 66 accepted, 28 refused. The wallet side is `core/examples/devnet`.
- The deploy package (`contracts/deploy`): `hashes.json`, the keccak256 of the creation code of
  all 18 contracts; `deploy.py`, which serves a local anvil, and mainnet only with `--mainnet`
  and a typed phrase, compares each deployed code with the plan and resumes where it stopped;
  `first_use.py`, one deposit and one withdrawal by the owner; `MAINNET.md`. The deployment is
  61,112,257 gas in 19 transactions (anvil 1.10.1, Osaka, a fork of mainnet). Vyper is now given
  its settings by name (`--evm-version prague -O gas`); the code is the code of the defaults.
- The verifier is held to NON-OS/STARKs `d3997a7` (`ci/starks_pin.py`): its 18 generators pass
  `--check`, every vendored verifier file equals its file there, and its `ci/cross_verify.py`
  agrees across the Rust, wasm, Vyper and Yul verifiers on 73 cases of `spec/t1` and 73 of
  `spec/t1-user`, the Yul side being the deployment `plan.py` plans.
- `docs/contracts.md` named a tree of depth 32 and its empty root; the tree is of depth 26 and
  the root is `0x0a20974d92799973f6cc1400b912444a022bf6f44a35002634d503eccc221251`, as `tree.vy`
  and the tests hold.

## 2026-12-09

- **NKA-2026-172.** A proof the verifier refused reached neither of its intended answers: the
  Yul verifier reverts on refusal and `raw_call` passed the revert on, so `settle` never gave its
  `"proof"` reason and `validateUserOp` reverted where ERC-4337 asks an account to return
  `SIG_VALIDATION_FAILED`. The nullifiers and the queue are now written only after the proof is
  accepted (`8e8f926`); both verifier calls take `revert_on_failure=False`, `settle` refuses with
  `"proof"` and `validateUserOp` returns 1 after paying the prefund asked for (`29ff428`);
  `transfer.open` is `@view`, so the compiler refuses a write before the proof (`0da069e`).
  Runtime 14,997 to 15,873 bytes; `settle` +664 gas, `validateUserOp` +998; a failing
  validation costs 404,780 gas and writes 8 slots, all in the account (`29ff428`).
- Fuzz of the pool on mutated proofs and calldata, seed 20261209, 20,000 mutants a vector, every
  one refused with nothing moved, the valid settlement and the valid withdrawal accepted 100 times
  each: `settle` (`3610985`), `self_insert` and `deposit` (`3500447`).
- What a real proof binds (`fb30fea`): a nullifier reused, a root out of the window, each public
  field changed against the proof, another payee, a replay on another pool or chain, trailing
  calldata and words past p, each refused with its exact reason and the pool unchanged; 14 tests.
- A real deposit vector (`ab88bfe`): 100 units in from the counterparty, proved by the core into
  `contracts/test/vectors/deposit` and `spec/vectors/deposit_t1`; settled on the real pool, and
  refused with nothing moved for another sender, a value one off, a changed amount or a flipped
  proof bit.
- A real proof at the edge of the root window: two notes spent at n = 8,194 against the root at
  index 3, the oldest of the 8,192 the ring keeps, settles; the same proof naming index 2 is
  refused as `"root window"` with nothing moved (`contracts/test/test_window_real.py`).
- A real proof in the reserve band: a withdrawal of 100 units at n = 2^23 - 2^20 settles; there a
  payment is refused, and the same proof with nothing out is refused as `"reserve"` before the
  verifier, with nothing moved (`contracts/test/test_reserve_real.py`).
- `formal/ShieldedPool/Validate.lean` (`0939aa9`): `validateUserOp` with the verifier answer as an
  argument; a refusal writes nothing and only the prefund leaves, an acceptance is the step of
  `Contract.lean`. On propext and Quot.sound; 120 declarations, all proved.
- The Yul verifier rebuilt from source by a solc 0.8.28 checked against SHA-256
  `9a0fb7e0…6f25` before it runs (`d7a7656`); the vendored Vyper, Yul and entry pinned byte for
  byte to NON-OS/STARKs `6bee549` (`e004ba7`).
- `vendor/stark8` and `vendor/air8` at NON-OS/STARKs `543dafe`: a progress hook between the
  phases of a proof and a scan of the blocks the prover frees; every pool proof byte-equal before
  and after (`3df7b3a`). `vendor/nonos_hd` named by its source, kernel-full `90efe0f4ac` with the
  R22 change in six files (`73a588e`).
- Gates: `ci/vendor_digests.py`, every vendored file at the SHA-256 of its upstream commit
  (`9f39b1a`), `ci/line_ratchet.py`, no Rust source over 125 lines grows (`70ded74`), and
  `ci/pytest_files.py`, the pool suite one pytest process a file under a 2 GiB cap, the peak of
  each printed (`f582d0f`): 294 tests. Each test contract is compiled once a process, no
  longer on every deploy, which held about 34 MiB a pool past every anchor: the largest file
  went from 5,027 MiB to 849 MiB and the whole suite in one process peaks at 1,999 MiB.
