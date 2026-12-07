# Reproducibility

## Pins

| What | Pin | Check |
|---|---|---|
| Vyper | 0.4.3, installed only by the wheel hashes in `contracts/src/compiler.lock` | `pip install --require-hashes -r contracts/src/compiler.lock` |
| the pool verifier | NON-OS/STARKs `472ebd1`, `evm/src`, built by solc 0.8.28 into `contracts/verifier/yul/t1_yul.json`; the entry pins every runtime code hash | `python3 contracts/verifier/yul/build.py --check` |
| the reference verifier | NON-OS/STARKs `472ebd1`, `evm/vyper`, 22 files, SHA-256 of `sha256sum *.vy` `94676e66f7344ac0bc5444fba7f50c8a31228e5bd6179d2a95ff32b91be53b54` | `cd contracts/verifier/vyper && sha256sum *.vy \| sha256sum` |
| the pinned proof | `contracts/test/vectors/t1_pin/proof.bin`, 60,032 bytes, keccak256 `130698d78dda28c6ade4c361bc4c97b96d947f9915ea6db3e148adbac782152f` | `pytest contracts/test/test_verifier.py -k pinned` |
| the prover | `vendor/stark8`, `vendor/air8` from NON-OS/STARKs `472ebd1`, tarball SHA-256 `9c71c03d39046450d409a58178350d5dddcb047645d0bd1ffc84ccd9fcd14ec9` | [vendor/README.md](../vendor/README.md) |
| Poseidon2 on chain | `contracts/src/poseidon2/runtime.hex`, `evm/src/Poseidon2.sol` of NON-OS/STARKs `472ebd1`, keccak256 `8448c55df8272940a050d80b4b7b1d72f951a41bf48e699a657cbeff2bd70cc1` | `pytest contracts/test/test_notes.py contracts/test/test_pay.py`; [contracts/src/poseidon2/README.md](../contracts/src/poseidon2/README.md) |
| the EntryPoint v0.7 | code hash `0x8db5ff695839d655407cc8490bb7a5d82337a86a6b39c3f0258aa6c3b582fc58` | `contracts/test/vectors/entrypoint_v07` |
| Rust | `rust-toolchain.toml`, every crate pinned in `Cargo.lock` | `cargo build --locked` |
| Lean | 4.34.0, core only | [formal/README.md](../formal/README.md) |

## The real proofs

The two settlements the pool's tests run (`contracts/test/vectors/settle`, `withdraw`) are
proved at the T1 set from fixed entropy. `cargo run --release --example fixtures -- <settle|withdraw>
<dir>` writes each `settle.json` and `proof.bin`, the same bytes at any thread count, and
`core/tests/fixtures.rs` holds the copies in `spec/vectors` to them byte for byte.

## Vectors

`spec/vectors` holds the records, keys, Poseidon2 values, seals, payment commitments and the two
settlements, each with its SHA-256 ([spec/vectors/README.md](../spec/vectors/README.md)); the
core's tests hold it to each byte for byte, and the pool's tests to the same values.

## CI

| Workflow | Runs |
|---|---|
| `contracts.yml` | the pinned Vyper, every suite in `contracts/test` |
| `core.yml` | `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test --release` |
| `formal.yml` | the Lean model, with no `sorry` and only Lean's standard axioms |
| `privilege.yml` | the pool's no-privilege and reentrancy checks |
