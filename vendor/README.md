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
| `stark8`, `air8`, and `spec/attest8/poseidon.txt` that `air8` includes | tarball `prover8-src-ab04a9d.tar.gz`, SHA-256 `ed528e2da857bc5000f4e801eee61fcc5d6c4c018b090560363d6aa636c2eb19`, from `git archive --format=tar --prefix=prover8-src-ab04a9d/ ab04a9d stark8 air8 spec/attest8/poseidon.txt \| gzip -n` in NON-OS/STARKs | `ab04a9d` | format 8, tree depth 26; the T2 set the pool proves and verifies at (`stark8::stark::T2`: rate 2^-9, 27 queries, every grind 24 bits, final degree below 2^8, 2q + 7 random trace rows, 141.4 summed bits at the Johnson radius) and its hash, `stark8::hash::Keccak35`: 35-byte digests and transcript state from two Keccak-256 calls (`hash/wide.rs`, `transcript_wide/`). From `543dafe` it keeps: the trace height counts the random-row margin (`layout::log_rows_for`); the prover clears its zero-knowledge seed, salt seed, masks, salt messages and the sponges and lanes that hashed them (NKA-2026-176); `prove_with_progress` calls a hook between the six phases of a proof, the proof bytes the same with and without it; the prover takes no branch on a position bit or a dummy flag, clears every secret of a witness and its trace buffers, and refuses a public word out of range before proving, code 11. The engine (`stark8`, built with `--features parallel`) and the transfer statement (`air8::shield`, 80 public words; the owner tag and the commitment are one Poseidon2 compression each). Neither crate has a registry dependency. `stark8` holds `unsafe` blocks in `simd.rs` and `keccak.rs`: AVX-512 and AVX2 intrinsics on x86-64 only (the row butterflies and the Keccak rounds), each entered only after a run-time check that the processor has the feature, with portable code otherwise and on every other architecture. `NONOS_PROVER_SIMD` set to `avx2` or `scalar` lowers the level the prover uses; the proof bytes are the same at every level |
| `nonos_hd` | `userland/nonos_hd` of NON-OS/kernel-full at `90efe0f4ac` (`git archive 90efe0f4ac userland/nonos_hd`), with the change of request R22 in six files (pool commit `0f4ab2f`) | `90efe0f4ac` | BIP-39 words and seed, BIP-32 derivation. 18 of its 24 files are byte for byte that commit; before `0f4ab2f` all 24 were. The six files of the R22 change, key derivation with no branch on the key or the phrase: `bip32/scalar.rs`, `bip39/word_index.rs`, `bip39/seed.rs`, `wordlist.rs`, `lib.rs`, `tests/constant_paths.rs`. kernel-full main has the same scalar add and word lookup since `9b630196b0` and `ddd4b098fa`, in a tree that moved the hashing and `wipe` to `userland/nonos_hash`, so its bytes differ from these; `wipe` here is byte for byte the `wipe` of `nonos_hash` there (volatile writes, then a compiler fence) |
| `nonos_seal` | `userland/nonos_seal` of NON-OS/kernel-full main, `git archive 5878f6a9ae userland/nonos_seal`; its last change is `6df39ac44e` (the tag compare: each byte difference through `black_box`, so the compare does not stop at the first differing byte) | `5878f6a9ae` | ChaCha20-Poly1305. Byte for byte the source at that commit, its `README.md` left out; the SHA-256 of `find . -type f \| sort \| xargs sha256sum \| sha256sum` in its directory is `bfb43e81f4505c11f838b4fc730f3586471649d6c7521eb78d32240ec728fbfe` |

`spec/attest8/poseidon.txt` has SHA-256
`b902874d4a39136ac82026e15f2a7009ffb9c78c5c3a055668c021d6201dbfb1`.

The crates are dependencies, not workspace members, so `cargo fmt`, `cargo clippy` and `cargo test`
at the root run over the core alone.
