# Vendored source

The core builds against these crates, copied here unchanged as source, so every machine, a CI
runner included, builds the code the tests ran against, and nothing is fetched but pinned
crates.io releases. Nothing here is edited by hand; a crate moves forward only by replacing its
directory with a newer published source whose hash has been checked, and recording it below.

| Crate | Source | Commit | Notes |
|---|---|---|---|
| `stark8`, `air8`, and `spec/attest8/poseidon.txt` that `air8` includes | tarball `prover8-src-472ebd1.tar.gz`, SHA-256 `9c71c03d39046450d409a58178350d5dddcb047645d0bd1ffc84ccd9fcd14ec9`, from `git archive --format=tar --prefix=prover8-src-472ebd1/ 472ebd1 stark8 air8 spec/attest8/poseidon.txt \| gzip -n` in NON-OS/STARKs | `472ebd1` | format 8: the engine (`stark8`, built with `--features parallel`) and the transfer statement the pool verifies at T1 (`air8::shield`, 80 public words; the owner tag and the commitment are one Poseidon2 compression each). Neither crate has a registry dependency. `stark8` holds `unsafe` blocks in `simd.rs` and `keccak.rs`: AVX-512 and AVX2 intrinsics, each entered only after a run-time check that the processor has the feature, with portable code otherwise |
| `nonos_hd`, `nonos_seal` | the `userland/` tree of the NØNOS source | `51ceb73b7` | BIP-39 words and seed, BIP-32 derivation, and ChaCha20-Poly1305. `nonos_hd` carries one uncommitted change to a doc comment and no change to code |

`spec/attest8/poseidon.txt` has SHA-256
`b902874d4a39136ac82026e15f2a7009ffb9c78c5c3a055668c021d6201dbfb1`.

The crates are dependencies, not workspace members, so `cargo fmt`, `cargo clippy` and `cargo test`
at the root run over the core alone.
