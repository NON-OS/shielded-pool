# Wallet

`core/` is the wallet core, the crate `shielded-pool-core`. It builds bytes and request bodies;
it opens no connection.

## Keys

The seed is a BIP-39 phrase. The hardened BIP-32 path `m/1314082892'/account'` (1314082892 is
"NSPL" in ASCII) and HKDF-SHA256 give the spend key `sk` (four Goldilocks words) and the X-Wing
receiving key; the outgoing key is HKDF-SHA256 of the nullifier key `nk` (`core/src/keys`). An
address is `nox1` followed by base32 of the version, `pk` and the X-Wing encapsulation key, with
a four-byte checksum. Secrets are zeroized on drop.

```mermaid
flowchart TD
    PH["BIP-39 phrase"] -->|"PBKDF2, BIP-39"| SEED["seed"]
    SEED -->|"BIP-32, hardened<br/>m/1314082892'/account'"| NODE["account node<br/>key and chain code"]
    NODE -->|"HKDF-SHA256 extract<br/>salt: nonos shielded pool keys v1"| PRK["account key material"]
    PRK -->|"expand 64 bytes: spend key v1<br/>first four 8-byte chunks below p"| SK["sk<br/>four Goldilocks words, never leaves the device"]
    PRK -->|"expand 32 bytes: receive key v1"| XS["X-Wing seed"]
    SK -->|"H_NK"| NK["nk<br/>computes nullifiers"]
    NK -->|"H_PK"| PK["pk"]
    NK -->|"HKDF-SHA256<br/>NONOS shield ovk v1"| OVK["ovk, the outgoing key"]
    XS --> XK["X-Wing key pair<br/>ML-KEM-768 and X25519"]
    OVK -->|"over nf0, nf1, cm0"| CB["blindings of the two change outputs"]
    OVK -->|"over the 272-byte header"| SEAL["seal key of the record"]
    PK --> ADDR["address: nox1 and base32 of<br/>version, pk, encapsulation key, checksum"]
    XK --> ADDR
```

`sk` proves ownership inside a transfer and never leaves the device; `nk` computes nullifiers;
`pk` and the X-Wing encapsulation key form the address; `ovk` reopens the change and the sent
history. A restored phrase restores every key
(`core/src/keys/mod.rs`, `derive.rs`, `outgoing.rs`, `address.rs`).

## Receiving

A payer draws a fresh three-lane `r`, computes `t = compress(pk, [r0, r1, r2, 6])` and seals `r`
and `v` to the encapsulation key of the recipient in the 1,186-byte payment ciphertext. Its view
tag comes from the shared secret. A wallet decapsulates every payment and opens its seal whatever
the view tag, then refuses on one branch over both results, so the time of a refusal does not say
whether the tag matched; it keeps a note only if it recomputes to its commitment
(`core/src/payment/xwing.rs`, [security.md](security.md#timing-on-secret-values)).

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

```mermaid
flowchart LR
    LOGS["eth_getLogs on the pool<br/>Pay and Transfer"] --> PAYS["each Pay:<br/>open the 1,186-byte payment"]
    LOGS --> RECS["each Transfer:<br/>the 1,506-byte record and idx"]
    PAYS -->|"X-Wing, AEAD, view tag,<br/>commitment recomputed"| MINE["pending notes of the wallet"]
    RECS --> TREE["the tree rebuilt:<br/>4 inserted leaves, 3 outputs"]
    RECS -->|"notes block, outgoing seal"| CHANGE["outputs and change of the wallet"]
    RECS -->|"nf0, nf1"| SPENT["notes of the wallet now spent"]
    MINE --> PLAN["planner: insert, then spend<br/>(Speed::Private)"]
    TREE --> PLAN
    CHANGE --> PLAN
    SPENT --> PLAN
    PLAN --> PROVE["witness, proof at T2,<br/>own verification"]
    PROVE --> OUT["the record and the proof, for settle,<br/>or a PackedUserOperation v0.7"]
```

## Inserting and spending a payment

A paid note waits in the queue of the pool until a transfer names its queue index. By default
(`Speed::Private`) the planner of `core/src/transfer`:

- names the four oldest pending notes, whoever they belong to, in ascending order: every wallet
  makes the same choice, so an insert says nothing of whose notes it moves (`cover`);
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

`core/src/transfer` plans a transfer, builds the witness and proves it at the T2 set with
`stark8`, then verifies its own proof before returning the record and the proof. Progress is
reported per stage through a callback, and `spawn` proves on its own thread, so a user interface
never waits on it.

| Measure | Value |
|---|---|
| proving one T2 transfer and verifying it, median and p99 over 20 proofs | 1.78 s, 2.23 s |
| peak resident memory | 848 MiB |
| proof size | 70,536 bytes for the pinned proof (`contracts/test/vectors/t2_pin`); 68,331 to 70,956 bytes for the six settlement fixtures of `contracts/test/vectors` |

`cargo run --release --example prove_bench -- 20` on a 4-vCPU Xeon at 2.1 GHz with AVX-512, 4
threads, at tree depth 26, as in the [README](../README.md#cost). The proof size varies by a few
hundred bytes with the entropy.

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
the core holds no default. The proof names `Gas::payee` as its payee, a hash of the EntryPoint
and the gas fields, so the operation is built with the gas it was proved for and no other.

Measured with a real bundler on a local chain (Pimlico Alto 0.0.18 in safe mode, the full
ERC-7562 rules, geth 1.16.7 `--dev`, the EntryPoint v0.7 at its canonical address, the pool
unstaked): `eth_sendUserOperation` accepted the withdrawal, the bundle included it (3,791,724 gas
used), the recipient received the amount and the relay less the prefund to the wei, and the
bundler was paid. No rule was broken: no banned opcode, storage only in the pool and its own
deposit at the EntryPoint. Six copies with other gas fields were refused (AA23, `words` or
`relay below cost`), and the included operation sent again was refused (AA25).
`eth_estimateUserOperationGas` refuses the operation (AA23 `words`): estimation replaces the gas
fields the proof binds, so a wallet sends the fixed fields of `Gas::withdrawal` and does not
estimate. The validation trace is long: a bundler that traces with the JavaScript rule tracer
took about 70 s for it and refuses it at the default trace timeout; the native ERC-7562 tracer
of geth took 0.54 s. The holder can always send `handleOps` itself, with no bundler.
