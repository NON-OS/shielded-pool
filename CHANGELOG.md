# Changelog

The pool, its verifier and the wallet core. Git holds the detail; each line names the commit its
figures come from.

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
  `ci/pytest_files.py`, the pool suite one pytest process a file under a 6 GiB cap, the peak of
  each printed (`f582d0f`): 294 tests. Each test contract is compiled once a process, no
  longer on every deploy, which held about 34 MiB a pool past every anchor: the largest file
  went from 5,027 MiB to 849 MiB and the whole suite in one process peaks at 1,999 MiB.
