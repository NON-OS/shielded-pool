# The format 8 transfer verifier, Vyper reference

The reference verifier only: the pool verifier is the Yul verifier of `../yul` behind
`../entry.vy`. The tests verify the pinned proof through both and compare their gas.

Copied unchanged from NON-OS/STARKs, `evm/vyper`, at `1923604`: `t1_verifier.vy`, its seventeen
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

STARK's pinned proof, `spec/t1/proof.bin` at `1923604` (61,282 bytes, keccak256
`878a37616c211eeaf6e51bad0de6283e6899342c6f0b55f679d193c8947bfe71`), is copied to
`contracts/test/vectors/t1_pin` and verifies through this copy for 3,209,699 gas of execution,
and through the Yul verifier behind the entry for 1,654,460
(`pytest -s contracts/test/test_verifier.py -k pinned`).

The SHA-256 of the 22 files, `sha256sum *.vy | sha256sum` in this directory:
`d7c8b6fb6bfcad236cc16fedb95b0a783444be6b71ad90624b8e1edaec746f8b`.
