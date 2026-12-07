# Reproducibility

## Pins

| What | Pin | Check |
|---|---|---|
| Vyper | 0.4.3, installed only by the wheel hashes in `contracts/src/compiler.lock` | `pip install --require-hashes -r contracts/src/compiler.lock` |
| the pool verifier | NON-OS/STARKs `1923604`, `evm/src`, built by solc 0.8.28 into `contracts/verifier/yul/t1_yul.json`; the entry pins every runtime code hash | `python3 contracts/verifier/yul/build.py --check` |
| the reference verifier | NON-OS/STARKs `1923604`, `evm/vyper`, 22 files, SHA-256 of `sha256sum *.vy` `d7c8b6fb6bfcad236cc16fedb95b0a783444be6b71ad90624b8e1edaec746f8b` | `cd contracts/verifier/vyper && sha256sum *.vy \| sha256sum` |
| the pinned proof | `contracts/test/vectors/t1_pin/proof.bin`, 61,282 bytes, keccak256 `878a37616c211eeaf6e51bad0de6283e6899342c6f0b55f679d193c8947bfe71` | `pytest contracts/test/test_verifier.py -k pinned` |
| the prover | `vendor/stark8`, `vendor/air8` from NON-OS/STARKs `1923604`, tarball SHA-256 `ffdb164c3f45c06a4542f85a7ca305a607cc2e39579123528d96ad326e065c75` | [vendor/README.md](../vendor/README.md) |
| Poseidon2 on chain | `contracts/src/poseidon2/runtime.hex`, keccak256 `317d445a73dcd4953f0a51a8a0f1e26919307dc139578e633c649801499e8325` | `pytest contracts/test/test_pay.py` |
| the EntryPoint v0.7 | code hash `0x8db5ff695839d655407cc8490bb7a5d82337a86a6b39c3f0258aa6c3b582fc58` | `contracts/test/vectors/entrypoint_v07` |
| Rust | `rust-toolchain.toml`, every crate pinned in `Cargo.lock` | `cargo build --locked` |
| Lean | 4.34.0, core only | [formal/README.md](../formal/README.md) |

## The real proofs

The two settlements the pool's tests run (`contracts/test/vectors/settle`, `withdraw`) are
proved at the T1 set from fixed entropy; `core/tests/fixtures.rs` reproduces their words exactly
and their proof bytes byte for byte.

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
