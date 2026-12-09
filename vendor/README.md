# Vendored source

The core builds against these crates, copied here unchanged as source, so every machine, a CI
runner included, builds the code the tests ran against, and nothing is fetched but pinned
crates.io releases. Nothing here is edited by hand; a crate moves forward only by replacing its
directory with a newer published source whose hash has been checked, and recording it below.
`ci/vendor_digests.txt` pins the SHA-256 of every file here under the upstream commit it came
from; `python3 ci/vendor_digests.py` fails on any file edited, added or removed without it, and
`--against` compares a directory with an upstream `git archive` file by file.

| Crate | Source | Commit | Notes |
|---|---|---|---|
| `stark8`, `air8`, and `spec/attest8/poseidon.txt` that `air8` includes | tarball `prover8-src-543dafe.tar.gz`, SHA-256 `835fb2b06816449f2b49f08c5998af6d42803320ce4029810a14735562195ac6`, from `git archive --format=tar --prefix=prover8-src-543dafe/ 543dafe stark8 air8 spec/attest8/poseidon.txt \| gzip -n` in NON-OS/STARKs | `543dafe` | format 8, tree depth 26, T1 at 2q + 7 random trace rows named in its identity (NKA-2026-168; format 8 keeps 2q + 2); the trace height counts that margin (`layout::log_rows_for`), and the prover clears its zero-knowledge seed, salt seed, masks, salt messages, the sponges that hashed the seeds and the lanes of the eight-way salt draws (NKA-2026-176); `prove_with_progress` calls a hook between the six phases of a proof and stops on a false return, the proof bytes the same with and without it (the statement, its proofs and the verifiers as at `63d9cbd`; since then the prover takes no branch on a position bit or a dummy flag, clears every secret of a witness and its trace buffers, and refuses a public word out of range before proving, code 11): the engine (`stark8`, built with `--features parallel`) and the transfer statement the pool verifies at T1 (`air8::shield`, 80 public words; the owner tag and the commitment are one Poseidon2 compression each). Neither crate has a registry dependency. `stark8` holds `unsafe` blocks in `simd.rs` and `keccak.rs`: AVX-512 and AVX2 intrinsics on x86-64 only (the row butterflies and the Keccak rounds), each entered only after a run-time check that the processor has the feature, with portable code otherwise and on every other architecture. `NONOS_PROVER_SIMD` set to `avx2` or `scalar` lowers the level the prover uses; the proof bytes are the same at every level |
| `nonos_hd` | the `userland/` tree of the NØNOS source | `51ceb73b7` | BIP-39 words and seed, BIP-32 derivation. It carries one uncommitted change to a doc comment, and the change the NØNOS source takes for key derivation with no branch on the key or the phrase (`bip32/scalar.rs`, `bip39/word_index.rs`, `wordlist.rs`, the list re-export in `lib.rs` and `bip39/seed.rs`, `tests/constant_paths.rs`), the same bytes as that change in the four files the two share |
| `nonos_seal` | `userland/nonos_seal` of NON-OS/kernel-full main, `git archive 5878f6a9ae userland/nonos_seal`; its last change is `6df39ac44e` (the tag compare: each byte difference through `black_box`, so the compare does not stop at the first differing byte) | `5878f6a9ae` | ChaCha20-Poly1305. Byte for byte the source at that commit, its `README.md` left out; the SHA-256 of `find . -type f \| sort \| xargs sha256sum \| sha256sum` in its directory is `bfb43e81f4505c11f838b4fc730f3586471649d6c7521eb78d32240ec728fbfe` |

`spec/attest8/poseidon.txt` has SHA-256
`b902874d4a39136ac82026e15f2a7009ffb9c78c5c3a055668c021d6201dbfb1`.

The crates are dependencies, not workspace members, so `cargo fmt`, `cargo clippy` and `cargo test`
at the root run over the core alone.
