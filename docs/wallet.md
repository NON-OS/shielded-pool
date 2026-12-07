# Wallet

`core/` is the wallet core, the crate `shielded-pool-core`. It builds bytes and request bodies;
it opens no connection.

## Keys

The seed is a BIP-39 phrase. The hardened BIP-32 path `m/1314082892'/account'` and
HKDF-SHA256 give the spend key `sk` (four Goldilocks words), the X-Wing receiving key and the
outgoing key (`core/src/keys`). An address is `nonos1` followed by base32 of the version, `pk`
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

`core/src/scan` reads `Pay` and `Transfer` events with the bytes of their calls, opens the
payments and notes blocks addressed to the wallet, follows its nullifiers and rebuilds the tree.
The same scan from the seed alone recovers every note, the change, and the sent history from the
outgoing seal.

## Proving

`core/src/transfer` plans a transfer, builds the witness and proves it at the T1 set with
`stark8`, then verifies its own proof before returning the record and the proof. Progress is
reported per stage through a callback, and `spawn` proves on its own thread, so a user interface
never waits on it.

| Measure | Value |
|---|---|
| median, p99, min, max over 20 proofs | 417.7 ms, 526.5 ms, 369.8 ms, 526.5 ms |
| peak resident memory | 230.0 MB (230,020 kB) |
| proof size | 60,757 bytes (the last run; it varies by a few hundred bytes with the entropy) |

`cargo run --release --example prove_bench -- 20` on an Intel Xeon at 2.30 GHz with AVX-512, 4 threads, 16 GB.

## Gasless submission

A withdrawal is an ERC-4337 operation that pays its gas from the note. Any public bundler, or the
holder's own call to the EntryPoint, submits it; no party is trusted or required.
`core/src/account` builds the PackedUserOperation v0.7 for a withdrawal, its relay sized to cover
the operation's maximum cost at the user's fee cap, and the JSON-RPC bodies for
`eth_estimateUserOperationGas` and `eth_sendUserOperation`. The bundler is the one the user names;
the core holds no default.
