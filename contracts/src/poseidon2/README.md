# Poseidon2 in Yul

`runtime.hex` is the runtime code of NON-OS/STARKs' `evm/src/Poseidon2.sol` at `61d2e22` (SHA-256 of
the source `c943ff3effcc26c380fab240a4188e069e12639bfd0935239d506fd6d86be18d`), generated there by `ci/gen_yul_poseidon2.py`: the Goldilocks Poseidon2
permutation of width 8 and the tagged sponge `hash(tag, x)`. It is compiled as NON-OS/STARKs
compiles it: solc 0.8.28, via-IR, optimizer at 200 runs. Its keccak256 is `0x317d445a73dcd4953f0a51a8a0f1e26919307dc139578e633c649801499e8325`, the code hash the
pool pins at construction (`POSEIDON`). `pay` calls `hash(1, ...)` for a note's commitment;
`contracts/test/test_pay.py` checks it against the Python reference sponge.

    forge build --use 0.8.28 --via-ir --optimize --optimizer-runs 200
