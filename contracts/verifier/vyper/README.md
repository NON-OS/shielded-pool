# The format 8 transfer verifier, Vyper reference

The reference verifier only: the pool verifier is the Yul verifier of `../yul` behind
`../entry.vy`. The tests verify the pinned proof through both and compare their gas.

Copied unchanged from NON-OS/STARKs, `evm/vyper`, at `d3997a7` (the files of `6bee549`; T1 at 2q + 7 random trace rows): `t1_verifier.vy`, its seventeen
parts, and the modules they import (`f3.vy`, `t1_consts.vy`, `t1_sort.vy`, `transfer_rules.vy`).
It verifies a compact transfer proof of the pool statement (80 public words) at the T1 set: rate
2^-7, 23 queries, grinds of 20 bits on the queries, the commitments and DEEP, final degree 2^6,
binary trees, 25-byte Keccak digests. Soundness is 100.24 summed bits, between 2^-100.3 and
2^-100.2, proved in Lean with no axioms (`Shield.T1.t1_summed_bits` in NON-OS/STARKs). The modexp call of `f3.vy` has a fixed
20,000 gas, so the GAS opcode appears only directly before a call, as ERC-7562 requires.

The parts are separate contracts for the code-size limit. `t1_verifier` holds their 17 addresses
as immutables, so its code hash fixes them. No verifier contract, here or in `../yul`, can write
state, read its caller or call out except by a static call (`contracts/test/test_privilege.py`),
and each passes the ERC-7562 opcode scan (`contracts/test/test_erc7562.py`).

The pinned proof of NON-OS/STARKs, `spec/t1/proof.bin` at `d3997a7` (51,626 bytes, keccak256
`3206d96955764e3882da27d5cc33db7abec4ab84a3281f5b75672ab95e38ce03`; tree depth 26, 37 rule sets, 251 rules), is
copied to `contracts/test/vectors/t1_pin` with its `words.json` and `shape.txt`, and verifies
through this copy for 2,739,304 gas of execution, and through the Yul verifier behind the entry
for 1,398,364 (`pytest -s contracts/test/test_verifier.py -k pinned`).

The SHA-256 of the 22 files, `sha256sum *.vy | sha256sum` in this directory:
`354743a47186b14e53f45c0edefbc623ab4934411835efdb270de873b5e0ba51`.
