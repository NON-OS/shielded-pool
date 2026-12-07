# Poseidon2 in Yul

`runtime.hex` is the runtime code of `evm/src/Poseidon2.sol` in NON-OS/STARKs at `472ebd1`
(SHA-256 of the source `56478fa45d5c2353673e74ab3b285f33e233f2b0bc117e508ecfe6a5f4816456`),
generated there by `ci/gen_yul_poseidon2.py`: the Goldilocks Poseidon2 permutation of width 8,
the note commitment `commit(t, v, asset)` = `compress(t, [v, a0, a1, a2 + 2^48])`, one
permutation, and the tagged sponge `hash(tag, x)`. `commit` refuses a lane of `t` at or above p,
a value at or above 2^61 and an asset limb at or above 2^56, 2^56 or 2^48.

It is compiled as the tests of NON-OS/STARKs compile it (`evm/tests/evm.py`): solc 0.8.28,
via-IR, optimizer at 200 runs, base path `evm/`, source unit `src/Poseidon2.sol`. Its 10,122
bytes have keccak256 `0x8448c55df8272940a050d80b4b7b1d72f951a41bf48e699a657cbeff2bd70cc1`, the code
hash the pool pins at construction (`POSEIDON`; `POSEIDON_CODEHASH` in `contracts/test/kit.py`
and `contracts/script/plan.py`). `pay` calls `commit` for the commitment of a note, 15,784 gas of
execution; `contracts/test/test_notes.py` holds it to the note vectors and the Python reference,
and `contracts/test/test_pay.py` holds `pay` to the same reference.

In `evm/` of NON-OS/STARKs at `472ebd1`, this prints `runtime.hex` byte for byte:

    python3 -c 'import solcx; o = solcx.compile_files(["src/Poseidon2.sol"], output_values=["bin-runtime"], solc_version="0.8.28", via_ir=True, optimize=True, optimize_runs=200, base_path=".", allow_paths=["."]); print("0x" + o["src/Poseidon2.sol:Poseidon2"]["bin-runtime"])'
