# Security

## Threat model

The pool holds funds against anyone: every caller, every bundler, every block builder. Nothing
in the contracts answers to an account. The privacy of a user holds against anyone who reads the
chain; against the network, it holds to the extent the connection of the user hides their
address.

```mermaid
flowchart LR
    subgraph ADV["who may act against a user"]
        C["any caller<br/>forged records, proofs and calls"]
        B["a bundler or block builder<br/>copies, reorders, alters operations"]
        O["a reader of the chain<br/>every log and every input"]
        N["the network<br/>who sends what, from where"]
        L["a process on the same device<br/>time and instruction counts"]
    end
    subgraph DEF["what stands against it"]
        D1["the proof, checked against the 80 words<br/>the pool computes itself, by the pinned verifier;<br/>the nullifier set; no privileged entry"]
        D2["the proof binds the payee, the counterparty,<br/>the amounts and the queue indices,<br/>so a copy pays the same accounts;<br/>relay and tip go only to the caller,<br/>so a gasless withdrawal copied into settle is refused;<br/>the nonce of an operation comes from its nullifiers"]
        D3["commitments, nullifiers unlinkable to their notes,<br/>sealed payments and notes blocks"]
        D4["the pool as the ERC-4337 sender;<br/>the route the shell of the wallet chooses"]
        D5["the timing job: static reads,<br/>callgrind, wasm fuel and counters"]
    end
    C --> D1
    B --> D2
    O --> D3
    N --> D4
    L --> D5
```

Each line on the right is stated exactly below: the guarantees of a settled transfer, the
assumptions, the privacy an observer of the chain is left with, privacy on the network, and
timing on secret values. Inclusion itself is Ethereum: the pool cannot make a builder include a
transaction, but any account may send one, and no order between pending notes lets one user hold
up another ([Liveness](#liveness)).

## What a settled transfer guarantees

A transfer settles only if the verifier accepts its proof for the 80 words the pool computes
([protocol.md](protocol.md)). Then:

- each input is a note of the tree, owned by the key of the spender, or a dummy of value zero;
- each nullifier belongs to that input and is marked spent; a second use is refused;
- the values balance in the asset of the transfer and in ETH, and every value is below `2^61`,
  so no sum wraps;
- the new root is the old root with exactly this subtree inserted at index `n`, the count of the
  pool;
- the leaves `q0..q3` are the commitments of the pending notes at the queue indices `idx` the
  transfer names, in that order, each slot cleared as it is read, so each paid note enters the
  tree at most once and no transfer inserts a note that was never paid;
- a deposit comes from its counterparty, in exactly the amount bound, and the pool takes no fee.

## Assumptions, stated exactly

- **Soundness of the proof.** 141.4 summed bits at the T2 parameters (rate `2^-9`, 27
  queries, 24-bit grinds, 280-bit digests and transcript), proved in Lean with no axioms
  (`Shield.T2.t2_summed_bits` at NON-OS/STARKs `875988c`, between `2^-141.5` and `2^-141.4`):
  proven bits only, no conjecture, conditional on the Johnson-radius proximity gaps of BCIKS20
  for Reed-Solomon codes and on Keccak as a random oracle for Fiat-Shamir; DEEP draws its
  coefficients apart for z and gz, so it needs no further assumption
  ([formal/soundness/t2.md](../formal/soundness/t2.md)).
- **Poseidon2 over Goldilocks**, width 8, is collision resistant at the 2^128 level the tree and
  the commitments use.
- **X-Wing** (ML-KEM-768 with X25519) keeps the opening of a payment private; ChaCha20-Poly1305
  keeps the notes block private.
- **The EntryPoint v0.7** at `0x0000000071727De22E5E9d8BAf0edAc6f37da032` behaves as its audited
  code does; the pool pins its code hash.

## What the Lean model proves

Over every state a run of the pool reaches ([formal/](../formal/)):

| Theorem | Statement |
|---|---|
| `ShieldedPool.Contract.money` | each asset held is the value of the notes not spent, plus credits |
| `ShieldedPool.Contract.no_double_spend` | no nullifier is marked twice |
| `ShieldedPool.Contract.pending_exact` | an index is pending exactly while it is paid and not inserted |
| `ShieldedPool.Contract.inserted_once` | no index is inserted twice |
| `ShieldedPool.Contract.leaves_paid` | the leaves a settlement inserts are paid commitments it names, at most four |
| `ShieldedPool.Contract.count_in_range` | the count of inserted subtrees is at most the subtrees of the tree |
| `ShieldedPool.Contract.no_privilege` | no call of the model takes a caller, and a step reads only the state and the call (the contract side: the bytecode scan of [No privilege](#no-privilege)) |
| `ShieldedPool.Contract.liveness` | a settlement naming one pending index inserts it, whatever else is pending, given the tree not full, two fresh distinct nullifiers and a proof that holds at that state |

Each depends only on the Lean axioms `propext` and `Quot.sound`. The model reads the queue as
the indexed map of [protocol.md](protocol.md#the-queue), with no order and no bound; its
empirical counterparts are `contracts/test/test_queue.py`, `contracts/test/test_liveness.py`
and `contracts/test/test_conservation.py`.

## Privacy, stated exactly

What an observer of the chain learns, and nothing more:

- **A pay** shows the paying account, the amount, the asset, the commitment and its queue index,
  and the payment ciphertext, which the `Pay` event logs whole, sealed to the recipient. It never
  shows the recipient.
- **An insert** shows which queue indices a transfer inserts, so the link from a pay to the
  transfer that inserts it is public. The inserting transfer itself hides its spender, the
  values of its notes and its recipients; its relay, tip, deposit or withdrawal are public as in
  every transfer.
- **A spend** shows a nullifier, unlinkable to the note it spends among all notes of its
  membership root. A transfer that spends a note against its own root R' (root index `n + 1`)
  is the exception: it reveals that its spender owns one of the notes it inserts, among at most
  four. The wallet never does it by default: it inserts the four oldest pending notes, whoever
  owns them, and spends its own in a later transfer, against a root that every note
  inserted before that transfer shares (`core/src/transfer`). The same-transfer spend is the
  explicit `Speed::Fast`, whose documentation states the link.

## Liveness

Any recipient alone inserts its own pending note in one call, whatever else is pending: the
pool imposes no order between pending notes, so a transfer that names only its index inserts it
(`contracts/test/test_liveness.py`: 4,096 spam payments from another account delay a victim by
no transfer). Spam costs the attacker gas and locks its own funds in its own notes; it delays no
one, and no number of pending notes stops a `pay`. A transfer that names an index another
transfer inserted first is refused, as a stale transfer is; the note is then in the tree.

A proof is tied to the exact count of the tree, so one transfer in a block makes every other
transfer proved against the same count stale. An account that lands one transfer of its own at
the head of every block, with no value in it, refuses every other transfer for as long as it
pays (`contracts/test/test_liveness.py::test_a_head_of_block_transfer_makes_others_stale`). It
cannot take or freeze a note: a stale transfer is proved again against the new count and sent
again, and a higher priority fee puts it ahead. The attacker pays one transfer of gas a block,
3,512,711 gas measured (`contracts/test/anvil_gas.py`); at a base fee of 1 gwei that is about
0.0035 ETH a block and 25 ETH a day (arithmetic, not measured). Removing the tie to the count
would change the statement and the circuit; it is not part of this deployment.

A gasless withdrawal pays the EntryPoint its largest cost from its relay; the EntryPoint keeps
what the operation did not use in the deposit of the pool, and the next gasless withdrawal is
charged that much less, so its credit is larger. The wallet sets fixed limits
(`Gas::withdrawal` in `core/src/account`: 4,400,000 verification, 100,000 call, 3,300,000
before verification) above the measured gas of a withdrawal (`docs/gas.md`), so part of the
relay of one withdrawal can go to the next.

## No privilege

No contract has an owner, setter, pause, upgrade, self-destruct or delegate call.
`contracts/test/check_no_privilege.py` fails on any such name in the sources, and
`contracts/test/test_privilege.py` scans the bytecode of every compiled contract for state
writes in the verifier, caller checks and non-static calls. The one caller check is in
`validateUserOp`: `msg.sender == ENTRY_POINT`, which ERC-4337 requires.

## Privacy on the network

A transfer submitted through the public ERC-4337 mempool has the pool as its sender, so no
account of the user appears on chain. The wallet core opens no connection; the shell that sends
its requests chooses the route.

## Timing on secret values

The wallet core derives keys and builds a transfer on the device of the user; a process sharing
that device may measure it. The prover side (the field, the hash, the path of a spent note, the
trace) is reviewed in the STARKs repository, `docs/09-constant-time.md`: the field, the hash and
the walk up the path of a spent note compile with no branch on a value (a CI job reads the
compiled code), while a dummy input takes a shorter path. The core vendors that prover at its
pinned version; the walk without a branch reaches it with the next pin. The key derivation of this repository, read in
its source:

- **HKDF and SHA-2** (`core/src/keys/derive.rs`) are the RustCrypto `hkdf` and `sha2` crates,
  fixed rounds with no index on a value.
- **The BIP-32 scalar** (`vendor/nonos_hd/src/bip32/scalar.rs`): `is_valid_scalar` reads the
  borrow of the key minus the group order and an OR of its limbs, and `add_mod_n` always
  subtracts the order and keeps the result under a mask, so neither returns early or branches on
  the key. Before, an early-return compare and a subtraction under an `if` could leak whether the
  sum of the parent key and the tweak reached the order, about one bit for each hardened step.
- **The recovery phrase** (`vendor/nonos_hd/src/bip39/word_index.rs`): the typed word is packed
  once into eight bytes and compared with every entry of a table built at compile time, bytes and
  length, the match kept under a mask. Before, a binary search stopped at the first differing
  byte, so the time depended on the word. What still shows in the time is the length of the typed word (the
  copy of its first eight bytes) and whether it is in the list at all, neither of which depends
  on which word it is.
- **The check.** The CI job `timing` builds `ct_probe` (the three functions above) for x86-64 and
  wasm32 and runs `ci/ct_check.py`: no conditional branch in the scalar check or the sum, and in
  the word lookup only its loop and a test of the length before the word is read. On the code
  before the change it reports 66 branches. The BIP-32 and BIP-39 vectors of `nonos_hd` pass
  unchanged, and `tests/constant_paths.rs` holds the new code to 256-bit integers and to every
  word of the list.
- **The spend key** (`core/src/field.rs`, `limbs_from_bytes`) keeps the first four 8-byte chunks
  below p of a 64-byte expansion; a chunk is dropped with probability 2^-32, and the time then
  says which, which is not the value of any chunk kept.

The build of a transfer is checked by running it. The example `build_paths` makes two builds of
one public shape (an ETH payment inserted, then a send of part of it to a fixed recipient with a
fixed relay and tip) with the spend key and the amounts drawn from a seed and every blinding and
encapsulation fresh; `ci/ct_build.py` runs it under callgrind for six seeds and fails unless every
instruction, call and conditional jump of the builds counts the same: 10,080,098 instructions for
each seed on this container. It found the check of the 80 public words against the witness made
with a slice compare, which glibc runs with branches; the words are public, and they are now
compared to the end (`words::same`) so the check needs no exception. The one difference it allows
is public by design: `x_wing` compares the re-encoding of a public key with `memcmp`, whose
branches follow the alignment of its pointers. The receive keys stay fixed across the seeds,
because ML-KEM samples its matrix from the bytes of the public key. `prove_witness` now also
clears the trace columns after proving (`wipe_trace`), and the vendored prover clears what it
derives from the entropy when it drops it: the zero-knowledge stream and its seed, the salt seed
and each salt message, the masks of the composition, and the hash states that held the seeds, the
lanes of the eight-way salt draws included.

The receive path runs on every incoming payment with the long-term X-Wing key
(`core/src/payment/xwing.rs`, `open`):

- **Decapsulation** is the `x-wing` crate 0.1.0 over `ml-kem` 0.3.4 and `x25519-dalek` 3.0.0 on
  `curve25519-dalek` 5.1.0, as `Cargo.lock` pins them. ML-KEM implicit rejection selects between
  the real and the rejection key with `ct_select` on a `ct_eq` of the re-encrypted ciphertext
  (`ctutils`); `curve25519-dalek` states constant-time logic with no secret-dependent branch or
  memory access, behind `subtle` barriers. The `x-wing` and `ml-kem` READMEs state that neither
  has been independently audited. None of this is local code.
- **The view tag** (one byte) is compared with a branch: by design a scan learns which payments
  may be its own, and a mismatch ends the work.
- **The AEAD** is the vendored `nonos_seal` (local code). Its Poly1305 tag compare is written to
  never stop early, but the release build turned the OR of the byte differences into sixteen
  compares that stop at the first differing byte, so the time said how many tag bytes matched.
  Each difference now passes through `black_box` and the compare runs to the end. ChaCha20 and the
  Poly1305 blocks branch only on their loop counters; the final reduction is a mask.
- **The check.** `ct_probe` exports `nonos_seal::open` at the payment size, and `ci/ct_check.py`
  allows it only branches on lengths and one on the result of the tag compare: none after a
  compare with a memory operand on x86-64, and at most the reviewed count (5 on x86-64, 13 in
  wasm). On the code before the change it reports the sixteen compares (21 and 28 branches).
- **The run.** The example `open_paths` writes payments with one process and opens each in
  another under callgrind (`ci/ct_open.py`, in the `timing` job), for three receive keys: each
  key opens its payments, random values with fresh blindings and encapsulations, with the same
  instructions, calls and jumps. Before, a payment to another wallet stopped at the view tag,
  ahead of the AEAD, while one with a bad seal ran the AEAD: the time said which. `open` now opens the seal
  whatever the view tag and picks the refusal with one branch on the result, so the two take one
  path (their only differing records are jumps inside glibc memcpy and memset, which branch on
  sizes and addresses). The view tag was there so a scan skips the AEAD for payments to other wallets; opening
  every seal costs a scan little, as decapsulation dominates: 10,000 payments, 1 in 100 to the
  wallet, read by `View::recover` on one thread of this container, three reads in each of two
  runs, 3,874 payments a second before and 3,755 after on average (3%, the reads overlapping:
  3,533 to 4,076 and 3,340 to 4,004). The trade: about that much scan time for a refusal whose
  time does not say whether the view tag matched. Across the keys the counts differ only where ML-KEM samples its matrix
  from the bytes of the public key, a rejection sampler on public data.
- **The scan.** `View::read` (`core/src/scan/read.rs`, `slots.rs`) works out every note a
  settled transfer may hold for the wallet (the payment output, two change outputs, four inserted
  notes) whether or not it is there: each costs a commitment and a nullifier, `find` computes the
  commitment whether the payment opens, and the tree writes one kept slot for every insert. One
  wallet reading its own transfer ran 205,743 more instructions than a foreign one, so the time
  said which transfers were of the wallet; now about 2,950 (`ci/ct_scan.py`, in the `timing`
  job, bound 3,500): the outgoing seal of an own transfer is decrypted after its tag verifies
  (`nonos_seal::open`, one ChaCha20 block, 2,517) and what is found is kept. A foreign
  transfer costs 16% more instructions to read than before.
- **The pay side.** The example `pay_paths` makes a payment to the address of a key seed, its
  value from the command line and its secrets (the note blinding, the X25519 ephemeral scalar,
  the ML-KEM randomness) drawn fresh, under callgrind (`ci/ct_pay.py`): for each of three
  recipients, four values from 1 to 2^61 - 1 run the same instructions, calls and jumps (2,095,243
  instructions for the first recipient), and across recipients the counts differ only in the
  ML-KEM matrix sampled from the public key. Each value goes in as 20 digits, as the length of
  the arguments shifts the stack and glibc memset and memcpy branch on alignment. A branch planted
  on the value shows.
- **The wasm build.** `ct_probe` built for wasm32 runs the wallet paths under wasmtime with fuel
  metering (`ci/ct_wasm.py`, in the `timing` job), a fresh instance for each input and the
  entropy written by the host: a phrase to its seed, a seed to its keys and address, a payment, an
  open (and the two refusals, together), a build of an insert and of a send. The module is
  rewritten first so every function entry, every `br_if` (run and taken) and every `br_table`
  target keeps a counter; for every path the fuel and the 2,469 counters are the same for every
  seed (CI runs four). The keys are held to the counts of a payment to them, which samples the same ML-KEM
  matrix from the public key. A branch planted on the view tag match between the two refusals
  shows. What it found: `nonos_hd` PBKDF2 keys HMAC with the phrase text in each of its 2,048
  rounds, and wasmtime charges a copy by the byte: the fuel grows by 2,049 for each byte of the
  text, so the time says the length of the phrase (69 to 78 bytes over eight phrases). The fix
  (the pads keyed once) belongs to the vendored crate and waits for its next pin.
- **The opening** is parsed only after the tag verifies; a malformed one is refused with a branch
  on plaintext the payer chose.

### What each check covers

Each secret path of the wallet against the checks of the `timing` job: static (`ct_check.py`,
the compiled export on x86-64 and wasm32), callgrind (the x86-64 build, instructions, calls and
jumps the same for each input), fuel and counters (`ct_wasm.py`, the wasm build, four seeds,
paths 0 to 7 as above). A dash: no check in CI runs it.

| secret path | static | callgrind | fuel | counters |
|---|---|---|---|---|
| BIP-39 word lookup | `ct_word_index`: its loop and a length test | - | - | - |
| phrase to seed (PBKDF2) | - | - | path 0, the same only among phrases of one length | path 0 |
| BIP-32 scalar check, sum mod n | no branch | - | path 1 | path 1 |
| seed to keys and address | - | - | path 1, less a payment to the keys | path 1, the same |
| a payment (value, blinding, ephemeral secrets) | - | `ct_pay.py`, 3 recipients, 4 values | path 2 | path 2 |
| an open of a payment to the key | AEAD open: 5 and 13 branches at most | `ct_open.py`, 3 keys | path 3 | path 3 |
| the two refusals (a bad seal, another wallet) | as above | `ct_open.py`, glibc copies set aside | paths 4 and 5 together | paths 4 and 5 |
| a build (an insert, a send) | - | `ct_build.py`, 6 seeds, the `x_wing` compare set aside | paths 6, 7 | paths 6, 7 |
| the prover | the STARKs repository, `docs/09-constant-time.md` 9.6 | | | |
| a spend key chunk at or above p | - | - | - | - |

The keys from a seed and the matrix of ML-KEM vary with the public key, so callgrind holds the
receive keys fixed and the wasm check takes the counts of a payment to the keys from those of
their derivation. A chunk dropped at or above p happens with probability 2^-32 (above).

What each method cannot see: static reads only the exports listed, and a jump, not a memory
index on a value nor an instruction whose latency follows its operand; callgrind runs one x86-64
build and the inputs it is given, counts no addresses read, and sets aside the glibc copies and
compare named above; fuel counts wasm operators (a bulk copy by the byte), so two paths of equal
length cost the same; the counters see every branch, table target and call, not the addresses
read, the time of one operator, or whether an engine lowers `select` to a branch.
