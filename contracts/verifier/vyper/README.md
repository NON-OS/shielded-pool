# The format 8 transfer verifier, Vyper reference

The reference verifier only: the pool verifier is the Yul verifier of `../yul` behind
`../entry.vy`. The tests verify the pinned proof through both and compare their gas.

Copied unchanged from NON-OS/STARKs, `evm/vyper`, at `472ebd1`: `t1_verifier.vy`, its seventeen
parts, and the modules they import (`f3.vy`, `t1_consts.vy`, `t1_sort.vy`, `transfer_rules.vy`).
It verifies a compact transfer proof of the pool statement (80 public words) at the T1 set: rate
2^-6, 27 queries, grinds of 20 bits on the queries, the commitments and DEEP, final degree 2^6,
binary trees, 25-byte Keccak digests. Soundness is 100.69 summed bits, proved in Lean with no
axioms (`Shield.T1.t1_summed_bits` in NON-OS/STARKs). The modexp call of `f3.vy` has a fixed
20,000 gas, so the GAS opcode appears only directly before a call, as ERC-7562 requires.

The parts are separate contracts for the code-size limit. `t1_verifier` holds their 17 addresses
as immutables, so its code hash fixes them. No verifier contract, here or in `../yul`, can write
state, read its caller or call out except by a static call (`contracts/test/test_privilege.py`),
and each passes the ERC-7562 opcode scan (`contracts/test/test_erc7562.py`).

The pinned proof of NON-OS/STARKs, `spec/t1/proof.bin` at `472ebd1` (60,032 bytes, keccak256
`130698d78dda28c6ade4c361bc4c97b96d947f9915ea6db3e148adbac782152f`; 38 rule sets, 245 rules), is
copied to `contracts/test/vectors/t1_pin` with its `words.json` and `shape.txt`, and verifies
through this copy for 3,164,321 gas of execution, and through the Yul verifier behind the entry
for 1,630,453 (`pytest -s contracts/test/test_verifier.py -k pinned`).

The SHA-256 of the 22 files, `sha256sum *.vy | sha256sum` in this directory:
`94676e66f7344ac0bc5444fba7f50c8a31228e5bd6179d2a95ff32b91be53b54`.
