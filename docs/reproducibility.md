# Reproducibility

## Pins

| What | Pin | Check |
|---|---|---|
| Vyper | 0.4.3, installed only by the wheel hashes in `contracts/src/compiler.lock` | `pip install --require-hashes -r contracts/src/compiler.lock` |
| the pool verifier | NON-OS/STARKs `d3997a7`, `evm/src` (unchanged since `6bee549`), built by solc 0.8.28 (the binary checked against the SHA-256 of its release: `9a0fb7e0db2c0641dbae1c5cc645dc686820c83af516226abb1c0a2f76636f25` on linux-amd64, `81515b0e53deaa266d549545ccaac0a5a96e6d4e8201c77f673b2c710976d9ea` on macosx-amd64, before it runs; optimizer runs 1,000,000, as NON-OS/STARKs) into `contracts/verifier/yul/t1_yul.json`; the entry pins every runtime code hash | `python3 contracts/verifier/yul/build.py --check` |
| the reference verifier | NON-OS/STARKs `d3997a7`, `evm/vyper` (unchanged since `6bee549`), 22 files, SHA-256 of `sha256sum *.vy` `354743a47186b14e53f45c0edefbc623ab4934411835efdb270de873b5e0ba51` | `cd contracts/verifier/vyper && sha256sum *.vy \| sha256sum` |
| the verifier against its source repository | a checkout of NON-OS/STARKs at `d3997a7`: its 18 generators pass `--check`; the 16 Yul sources, the 22 Vyper files, the entry and the pinned proof equal its files byte for byte; its `Poseidon2.sol` compiles to `runtime.hex`; its `ci/cross_verify.py` (73 cases on `spec/t1`, 73 on `spec/t1-user`) agrees across the Rust, wasm, Vyper and Yul verifiers with the Yul side the deployment `plan.py` plans | `python3 ci/starks_pin.py STARKS_DIR RUST_BIN WASM` |
| the deployed creation code | the keccak256 and length of the creation code of all 18 contracts, in `contracts/deploy/hashes.json`; Vyper at `--evm-version prague -O gas`, given by name (`contracts/script/plan.py`) | `python3 contracts/deploy/hashes.py`; `pytest contracts/test/test_plan.py -k committed` |
| the pinned proof | `contracts/test/vectors/t1_pin/proof.bin`, 51,626 bytes, keccak256 `3206d96955764e3882da27d5cc33db7abec4ab84a3281f5b75672ab95e38ce03` | `pytest contracts/test/test_verifier.py -k pinned` |
| the prover | `vendor/stark8`, `vendor/air8` from NON-OS/STARKs `543dafe`, tarball SHA-256 `835fb2b06816449f2b49f08c5998af6d42803320ce4029810a14735562195ac6` | `python3 ci/vendor_digests.py`; [vendor/README.md](../vendor/README.md) |
| key derivation | `vendor/nonos_hd`: `userland/nonos_hd` of NON-OS/kernel-full `90efe0f4ac`, with the change of request R22 in six files | `python3 ci/vendor_digests.py` |
| the AEAD | `vendor/nonos_seal`: `userland/nonos_seal` of NON-OS/kernel-full `5878f6a9ae`, its `README.md` left out | `python3 ci/vendor_digests.py` |
| Poseidon2 on chain | `contracts/src/poseidon2/runtime.hex`, `evm/src/Poseidon2.sol` of NON-OS/STARKs `472ebd1`, keccak256 `8448c55df8272940a050d80b4b7b1d72f951a41bf48e699a657cbeff2bd70cc1` | `pytest contracts/test/test_notes.py contracts/test/test_pay.py`; [contracts/src/poseidon2/README.md](../contracts/src/poseidon2/README.md) |
| the EntryPoint v0.7 | code hash `0x8db5ff695839d655407cc8490bb7a5d82337a86a6b39c3f0258aa6c3b582fc58` | `contracts/test/vectors/entrypoint_v07` |
| Rust | `rust-toolchain.toml`, every crate pinned in `Cargo.lock` | `cargo build --locked` |
| Lean | 4.34.0, core only | [formal/README.md](../formal/README.md) |

## The real proofs

The six settlements the tests of the pool run (`contracts/test/vectors/settle`, `withdraw`,
`self_insert`, `deposit`, `window`, `reserve`) are proved at the T1 set from fixed entropy. `cargo
run --release --example fixtures -- <settle|withdraw|self_insert|deposit|window|reserve> <dir>...`
writes `settle.json` and `proof.bin` into each directory named, the same bytes at any thread count,
and `core/tests/fixtures.rs` holds the copies in `spec/vectors` to them byte for byte. `reserve`
builds a tree of 2^23 - 2^20 subtrees first (352 s, 449 MiB), so the core tests hold its bytes to
their pinned SHA-256 instead; the same command writes them again bit for bit. One command rewrites
both copies of a fixture, for example after a change of the proof parameters:

```
cargo run --release --example fixtures -- self_insert contracts/test/vectors/self_insert spec/vectors/self_insert_t1
```

## Vectors

`spec/vectors` holds the records, keys, Poseidon2 values, seals, payment commitments and the
six settlements, each with its SHA-256 ([spec/vectors/README.md](../spec/vectors/README.md)); the
core tests hold it to each byte for byte, and the pool tests to the same values.

## CI

| Workflow | Runs |
|---|---|
| `contracts.yml` | the pinned Vyper, the creation code hashes (`contracts/deploy/hashes.py`), every suite in `contracts/test`, one pytest process a file under a 2 GiB resident cap (`ci/pytest_files.py`), the gas of `docs/gas.md` on anvil, and the devnet on a fresh local chain (`contracts/devnet/run.py`) |
| `core.yml` | `cargo fmt --check`, the line ratchet (`ci/line_ratchet.py`), the vendored file digests (`ci/vendor_digests.py`), `cargo clippy -- -D warnings`, `cargo test --release`; the timing job (`ci/ct_check.py`, `ci/ct_build.py` and the other timing checks) |
| `formal.yml` | the Lean model, with no `sorry` and only the standard Lean axioms |
| `privilege.yml` | the no-privilege and reentrancy checks of the pool |
