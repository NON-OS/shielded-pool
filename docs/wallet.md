# Wallet

`core/` is the wallet core, the crate `shielded-pool-core`. It builds bytes and request bodies;
it opens no connection.

## Keys

The seed is a BIP-39 phrase. The hardened BIP-32 path `m/1314082892'/account'` and
HKDF-SHA256 give the spend key `sk` (four Goldilocks words), the X-Wing receiving key and the
outgoing key (`core/src/keys`). An address is `nox1` followed by base32 of the version, `pk`
and the X-Wing encapsulation key, with a four-byte checksum. Secrets are zeroized on drop.

## Receiving

A payer draws a fresh three-lane `r`, computes `t = compress(pk, [r0, r1, r2, 6])` and seals `r`
and `v` to the encapsulation key of the recipient in the 1,186-byte payment ciphertext. Its view
tag comes from the shared secret, so a wallet rejects the payment of another with one key
agreement and a byte comparison, and keeps a note only if it recomputes to its commitment
(`core/src/payment`).

| Offset | Bytes | Field |
|---|---|---|
| 0 | 1 | version, `0x01` |
| 1 | 1 | view tag |
| 2 | 1,120 | X-Wing ciphertext: ML-KEM-768 (1,088), then X25519 (32) |
| 1,122 | 48 | the sealed opening: `r0`, `r1`, `r2` (8 bytes each), the value (8), 16 zero bytes |
| 1,170 | 16 | the Poly1305 tag |

Every lane and the value are big-endian. An opening reads only with every lane of `r` below p,
the value below `2^61` and the padding zero. The two change outputs of a transfer carry no
ciphertext: their three-lane blindings are the 48 bytes that HKDF-SHA256 expands from the
outgoing key over `nf0 || nf1 || cm0`, each 8-byte lane reduced mod p (`core/src/keys`).

## Discovery and recovery

`core/src/scan` reads `Pay` and `Transfer` events, which carry the payment and the record whole
(no transaction input is read, so a call made through another contract reads the same), opens the
payments and notes blocks addressed to the wallet, follows its nullifiers and rebuilds the tree.
The same scan from the seed alone recovers every note, the change, and the sent history from the
outgoing seal.

## Inserting and spending a payment

A paid note waits in the queue of the pool until a transfer names its queue index. By default
(`Speed::Private`) the planner of `core/src/transfer`:

- names the pending notes of the wallet, lowest queue index first, and fills the insert with
  the pending notes of others with the lowest indices as cover, up to four indices in all, in
  ascending order, so the place of a leaf says nothing of whose note it is (`cover`);
- never spends a note in the transfer that inserts it: its inputs are notes already in the tree,
  proved against the root of the index of the transfer, a root that every note inserted before
  it shares. A wallet whose only notes are pending first inserts them with `Action::Insert`,
  which moves no value, and spends them in a later transfer.

`Speed::Fast` spends a pending note in the transfer that inserts it, against the root R' of
that transfer (root index `n + 1`). It saves a transfer and links the payment to the spend: only
a transfer that spends a note it inserts names that root, so everyone learns that the spender
owns one of the notes it inserts, among at most four ([protocol.md](protocol.md)).
`plan_inserting` takes the queue indices to insert from the caller.

## Proving

`core/src/transfer` plans a transfer, builds the witness and proves it at the T1 set with
`stark8`, then verifies its own proof before returning the record and the proof. Progress is
reported per stage through a callback, and `spawn` proves on its own thread, so a user interface
never waits on it.

| Measure | Value |
|---|---|
| median, p99, min, max over 20 proofs | 445.5 ms, 677.8 ms, 366.7 ms, 677.8 ms |
| peak resident memory | 219.7 MB (219,652 kB) |
| proof size | 51,551 bytes (the last run; it varies by a few hundred bytes with the entropy) |

`cargo run --release --example prove_bench -- 20` on an Intel Xeon at 2.30 GHz with AVX-512, 4 threads, 16 GB (a cloud container), at tree depth 26.

## A transfer for another prover

`Built::npw` writes a built transfer as NPW1 (`vendor/air8/src/shield/input.rs`), the input of
the browser prover (`np_prove_witness` of NON-OS/STARKs `nox_prove_wasm`) and of the shield device
API (`shield_kit`). It names the roots of its own public words, so a prover refuses it before any
proving if a path or the key does not rebuild them, and it names the nullifiers the caller knows
are spent. The bytes carry the spending key and every blinding: the caller zeroes them when done
(`core/tests/npw.rs`).

## Gasless submission

A withdrawal is an ERC-4337 operation that pays its gas from the note. Any public bundler, or the
holder calling the EntryPoint, submits it; no party is trusted or required.
`core/src/account` builds the PackedUserOperation v0.7 for a withdrawal, its relay sized to cover
the maximum cost of the operation at the fee cap of the user, and the JSON-RPC bodies for
`eth_estimateUserOperationGas` and `eth_sendUserOperation`. The bundler is the one the user names;
the core holds no default.
