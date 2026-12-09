# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Shared set-up for the tests of the pool: the pool with the stand-in
verifier and the Yul Poseidon2, records, their 80 public words, the
stand-in proofs the pool accepts and the verifier calldata that carries a
proof, the owner tag and the note commitment."""

import os

import boa
from eth_hash.auto import keccak

import ref_poseidon as pos
import ref_record as sr
from conftest import HERE, ROOT, SRC, deployer, load
from ref_notes import note_commit, owner_tag

EMPTY = "0x" + "00" * 20
P = sr.P
# The Poseidon2 empty tree's root, from the reference: the pool's constant.
EMPTY_ROOT = pos.to_word(pos.ZEROS[pos.DEPTH])
# The protocol fee: 0.3% of a public amount, 3,000,000 base units per unit.
FEE_PER_UNIT = sr.UNIT * 30 // 10000
RECEIVER = boa.env.generate_address("fee receiver")
# The canonical ERC-4337 EntryPoint v0.7 and its mainnet runtime code
# (vectors/entrypoint_v07).
ENTRY_POINT = "0x0000000071727De22E5E9d8BAf0edAc6f37da032"
ENTRY_POINT_CODE = bytes.fromhex(open(os.path.join(HERE, "vectors", "entrypoint_v07", "runtime.hex")).read().strip()[2:])
ENTRY_POINT_CODEHASH = keccak(ENTRY_POINT_CODE)
# The Poseidon2 contract the pool hashes a payment's commitment with.
POSEIDON = os.path.join(SRC, "poseidon2", "runtime.hex")
POSEIDON_CODE = bytes.fromhex(open(POSEIDON).read().strip()[2:])
POSEIDON_CODEHASH = bytes.fromhex("8448c55df8272940a050d80b4b7b1d72f951a41bf48e699a657cbeff2bd70cc1")
assert keccak(POSEIDON_CODE) == POSEIDON_CODEHASH, "the Poseidon2 runtime is not the pinned one"
# Where a local node or a genesis places the Poseidon2 runtime.
POSEIDON_AT = "0x00000000000000000000000000000000005e1d02"
# The pool's constructor, as a node deploys it.
POOL_TYPES = ["address", "bytes32", "address", "bytes32", "address", "address", "bytes32"]
asset_limbs = sr.asset_limbs


def entry_point():
    """Installs the EntryPoint's mainnet code at its mainnet address."""
    if boa.env.get_code(ENTRY_POINT) != ENTRY_POINT_CODE:
        boa.env.set_code(ENTRY_POINT, ENTRY_POINT_CODE)
    return ENTRY_POINT


def poseidon():
    """Installs the Poseidon2 runtime at a fresh address."""
    addr = boa.env.generate_address("poseidon2")
    boa.env.set_code(addr, POSEIDON_CODE)
    return addr


def entry(verifier):
    """The entry the pool takes for `verifier`: the thin entry itself, or
    harness/pin.vy naming a test verifier."""
    if any(f.get("name") == "VERIFIER" for f in getattr(verifier, "abi", [])):
        return verifier
    return load("pin.vy", verifier.address)


def pool_args(verifier, receiver=None):
    """The constructor arguments of the pool for a verifier."""
    e = entry(verifier)
    return (e.address, keccak(boa.env.get_code(e.address)), poseidon(), POSEIDON_CODEHASH,
            receiver or RECEIVER, entry_point(), ENTRY_POINT_CODEHASH)


def node_pool_args(entry, entry_codehash, poseidon, receiver, entry_point):
    """The constructor arguments for a pool a node deploys, by POOL_TYPES."""
    return [entry, entry_codehash, poseidon, POSEIDON_CODEHASH, receiver, entry_point, ENTRY_POINT_CODEHASH]


def deploy(receiver=None, verifier=None, **kw):
    v = verifier or load("verifier_stub.vy")
    pool = deployer(os.path.join(SRC, "ShieldedPool.vy")).deploy(*pool_args(v, receiver), **kw)
    return pool, v


def gross(units):
    """What a deposit or payment of `units` costs its payer: the amount and 0.3%."""
    return units * (sr.UNIT + FEE_PER_UNIT)


def net(units):
    """What a withdrawal of `units` pays its counterparty: the amount less 0.3%."""
    return units * (sr.UNIT - FEE_PER_UNIT)


def word(limbs=None):
    """Four 64-bit limbs, low first, as a 32-byte word; with none, a random
    canonical Goldilocks word."""
    if limbs is None:
        return b"".join((int.from_bytes(os.urandom(8), "big") % P).to_bytes(8, "big") for _ in range(4))
    return sum(x << (64 * i) for i, x in enumerate(limbs)).to_bytes(32, "big")


commit = note_commit


def record(pool, relay=0, tip=0, amount_in=0, amount_out=0, asset=bytes(20), to=bytes(20), root_index=None,
           insert_index=None):
    n = pool.count() if insert_index is None else insert_index
    return sr.encode({"insert_index": n, "root_index": n if root_index is None else root_index,
                      "new_root": word(), "nf0": word(), "nf1": word(),
                      "cm0": word(), "cm1": word(), "cm2": word(),
                      "relay": relay, "tip": tip, "amount_in": amount_in, "amount_out": amount_out,
                      "asset": asset, "counterparty": to, "notes": os.urandom(sr.NOTES)})


def public_words(raw, chain_id, pool, payee, r_old, r_mem, q):
    """The 80 words (contracts/src/statement.vy)."""
    return sr.public_words(raw, chain_id, pool, payee, r_old, r_mem, q)


def queued(pool, idx=()):
    """The four leaves a transfer that names the queue indices `idx` inserts:
    the pending commitments in the order named, zero past the last."""
    assert len(idx) <= 4
    return [pool.queued(i) for i in idx] + [sr.EMPTY_LEAF] * (4 - len(idx))


def pending(pool):
    """Every queue index whose note is paid and not yet inserted."""
    return [i for i in range(pool.tail()) if pool.queued(i) != sr.EMPTY_LEAF]


# The selector of verify(bytes,uint256[80]) and the offset of its proof.
VERIFY = keccak(b"verify(bytes,uint256[80])")[:4]
OFFSET = 32 * (1 + sr.PUB)


def call(proof, words):
    """The calldata of the verifier call that the pool forwards
    (contracts/src/check.vy): the selector, the offset 2592, the 80 words,
    the proof length and the proof padded with zeros to 32 bytes."""
    pad = -len(proof) % 32
    return (VERIFY + OFFSET.to_bytes(32, "big") + b"".join(w.to_bytes(32, "big") for w in words)
            + len(proof).to_bytes(32, "big") + proof + bytes(pad))


def words(pool, raw, payee, idx=(), r_mem=None, r_old=None, chain_id=None):
    """The 80 words of `raw` settled by this pool at its count, inserting the pending
    notes at the queue indices `idx`, relay and tip to `payee`. The roots are read from the pool unless
    given: R_mem is the own R' of the transfer when its root index is n + 1."""
    rec = sr.decode(raw)
    r_old = pool.root(pool.count()) if r_old is None else r_old
    if r_mem is None:
        r_mem = rec["new_root"] if rec["root_index"] == pool.count() + 1 else pool.root(rec["root_index"])
    return public_words(raw, chain_id or boa.env.evm.patch.chain_id, bytes.fromhex(pool.address[2:]),
                        bytes.fromhex(str(payee)[2:]), r_old, r_mem, queued(pool, idx))


def proof(pool, raw, payee, idx=(), **kw):
    """The verifier calldata that carries the stand-in proof of `raw`, its
    words as `words` gives them."""
    w = words(pool, raw, payee, idx, **kw)
    return call(sr.stand_in_proof(w), w)


def settle(pool, raw, idx=(), payee=None, value=0, sender=None, proof_bytes=None):
    """A settle of `raw` that inserts the pending notes at the queue indices
    `idx`; `proof_bytes`, when given, is the whole verifier calldata in place
    of the stand-in one."""
    payee = payee or boa.env.eoa
    p = proof(pool, raw, payee, idx) if proof_bytes is None else proof_bytes
    pool.settle(raw, p, payee, list(idx), value=value, sender=sender or boa.env.eoa)


def settle_with(pool, raw, payee, sender, permit, idx=()):
    """A settle with an EIP-2612 permit for its token deposit."""
    pool.settle(raw, proof(pool, raw, payee, idx), payee, list(idx), permit, sender=sender)


def new_tx():
    """Ethereum clears transient storage at the end of every transaction; the
    local EVM does not between top-level calls, so tests that step from one
    transaction to the next say so."""
    boa.env.evm.vm.state.clear_transient_storage()
