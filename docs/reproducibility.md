# Reproducibility

## Pins

| What | Pin | Check |
|---|---|---|
| Vyper | 0.4.3, installed only by the wheel hashes in `contracts/src/compiler.lock` | `pip install --require-hashes -r contracts/src/compiler.lock` |
| the pool verifier | NON-OS/STARKs `6bee549`, `evm/src`, built by solc 0.8.28 (optimizer runs 1,000,000, as NON-OS/STARKs) into `contracts/verifier/yul/t1_yul.json`; the entry pins every runtime code hash | `python3 contracts/verifier/yul/build.py --check` |
| the reference verifier | NON-OS/STARKs `6bee549`, `evm/vyper`, 22 files, SHA-256 of `sha256sum *.vy` `354743a47186b14e53f45c0edefbc623ab4934411835efdb270de873b5e0ba51` | `cd contracts/verifier/vyper && sha256sum *.vy \| sha256sum` |
| the pinned proof | `contracts/test/vectors/t1_pin/proof.bin`, 51,626 bytes, keccak256 `3206d96955764e3882da27d5cc33db7abec4ab84a3281f5b75672ab95e38ce03` | `pytest contracts/test/test_verifier.py -k pinned` |
| the prover | `vendor/stark8`, `vendor/air8` from NON-OS/STARKs `6bee549`, tarball SHA-256 `e8234456877ce9d334d73b76c233c3d5eaf23c59218b953034a625b565c6e851` | [vendor/README.md](../vendor/README.md) |
| Poseidon2 on chain | `contracts/src/poseidon2/runtime.hex`, `evm/src/Poseidon2.sol` of NON-OS/STARKs `472ebd1`, keccak256 `8448c55df8272940a050d80b4b7b1d72f951a41bf48e699a657cbeff2bd70cc1` | `pytest contracts/test/test_notes.py contracts/test/test_pay.py`; [contracts/src/poseidon2/README.md](../contracts/src/poseidon2/README.md) |
| the EntryPoint v0.7 | code hash `0x8db5ff695839d655407cc8490bb7a5d82337a86a6b39c3f0258aa6c3b582fc58` | `contracts/test/vectors/entrypoint_v07` |
| Rust | `rust-toolchain.toml`, every crate pinned in `Cargo.lock` | `cargo build --locked` |
| Lean | 4.34.0, core only | [formal/README.md](../formal/README.md) |

## The real proofs

The three settlements the tests of the pool run (`contracts/test/vectors/settle`, `withdraw`,
`self_insert`) are proved at the T1 set from fixed entropy. `cargo run --release --example
fixtures -- <settle|withdraw|self_insert> <dir>...` writes `settle.json` and `proof.bin` into
each directory named, the same bytes at any thread count, and `core/tests/fixtures.rs` holds the
copies in `spec/vectors` to them byte for byte. One command rewrites both copies of a fixture,
for example after a change of the proof parameters:

```
cargo run --release --example fixtures -- self_insert contracts/test/vectors/self_insert spec/vectors/self_insert_t1
```

## Vectors

`spec/vectors` holds the records, keys, Poseidon2 values, seals, payment commitments and the two
settlements, each with its SHA-256 ([spec/vectors/README.md](../spec/vectors/README.md)); the
the core tests hold it to each byte for byte, and the pool tests to the same values.

## CI

| Workflow | Runs |
|---|---|
| `contracts.yml` | the pinned Vyper, every suite in `contracts/test` |
| `core.yml` | `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test --release` |
| `formal.yml` | the Lean model, with no `sorry` and only the standard Lean axioms |
| `privilege.yml` | the no-privilege and reentrancy checks of the pool |
