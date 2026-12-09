# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The settle path of the pool on mutated proofs: the real settlement of
vectors/settle, its proof or its whole verifier calldata mutated (one bit,
2 to 16 bits, truncated, extended; in the proof, or anywhere in the call,
head and words included), each sent through ShieldedPool.settle with the
real Yul verifier behind the pinned entry. Each mutant must revert with one
of the reasons of the pool, "shape", "words" or "proof" (a refusing Yul
verifier reverts; the pool does not pass that on but refuses as "proof"),
and leave the ring as it was; the real call, sent every hundred cases, must settle. Any other
outcome is printed and counted. Then the validation path: the real
withdrawal of vectors/withdraw, its proof mutated, sent to validateUserOp
as the EntryPoint; each must return SIG_VALIDATION_FAILED (1) and leave the
ring, the nullifiers and the balances as they were, and the real operation,
every hundred cases, must return 0.

    python3 contracts/test/fuzz_settle.py [count] [seed] [settle|self_insert|deposit]

The third argument picks the settlement vector: vectors/settle (two
payments, on a placed pool), vectors/self_insert (one payment of an
empty pool, inserted and spent by the transfer that names it) or
vectors/deposit (the settlement with 100 units in, sent by its
counterparty with the amount and 0.3% on top)."""

import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import boa  # noqa: E402

import kit as K  # noqa: E402
import ref_record as sr  # noqa: E402
import test_account as ta  # noqa: E402
import test_verifier as tv  # noqa: E402

REASONS = ("shape", "words", "proof")


def mutate(cls, b, rng):
    b = bytearray(b)
    if cls in ("flip1", "flipk"):
        for _ in range(1 if cls == "flip1" else rng.randint(2, 16)):
            i = rng.randrange(8 * len(b))
            b[i // 8] ^= 1 << (i % 8)
    elif cls == "truncate":
        b = b[:rng.randrange(len(b))]
    else:
        b += bytes(rng.randrange(256) for _ in range(rng.randint(1, 64)))
    return bytes(b)


def main():
    count = int(sys.argv[1]) if len(sys.argv) > 1 else 1000
    rng = random.Random(sys.argv[2] if len(sys.argv) > 2 else "settle")
    vector = sys.argv[3] if len(sys.argv) > 3 else "settle"
    fx, proof = tv.load_fixture(os.path.join(tv.HERE, "vectors", vector))
    boa.env.evm.patch.chain_id = fx["chain_id"]
    entry = tv.verifier()
    yul = str(entry.VERIFIER()).lower()
    pool, _ = K.deploy(verifier=entry, override_address="0x" + fx["pool"])
    if fx["count"] > 0:
        tv.place(pool, fx)
    boa.env.set_balance(boa.env.eoa, 10**24)
    for p in fx["pays"]:
        pool.pay(K.EMPTY, p["units"], p["t"], os.urandom(1186), value=K.gross(p["units"]))
    K.new_tx()
    idx = list(range(len(fx["pays"])))
    raw, payee, call = tv.record(fx), "0x" + fx["payee"], K.call(proof, fx["words"])
    # A deposit is sent by its counterparty with the amount and 0.3% on top.
    units = sr.decode(raw)["amount_in"]
    who = "0x" + sr.decode(raw)["counterparty"].hex() if units else boa.env.eoa
    boa.env.set_balance(who, 10**24)
    pay = {"sender": who, "value": K.gross(units) if units else 0}
    seen, bad = {}, 0
    for k in range(count):
        if k % 100 == 0:
            with boa.env.anchor():
                pool.settle(raw, call, payee, idx, **pay)
                ok = pool.count() == fx["count"] + 1
            seen[("valid", "settled" if ok else "NOT SETTLED")] = seen.get(("valid", "settled" if ok else "NOT SETTLED"), 0) + 1
            bad += not ok
        cls = ("flip1", "flipk", "truncate", "extend")[k % 4]
        where = "proof" if k % 8 < 4 else "call"
        c = K.call(mutate(cls, proof, rng), fx["words"]) if where == "proof" else mutate(cls, call, rng)
        with boa.env.anchor():
            try:
                pool.settle(raw, c, payee, idx, **pay)
                why = "SETTLED"
            except boa.BoaError as e:
                # The revert reason of the frame that failed, not text of the message.
                why = str(e.stack_trace.last_frame.pretty_vm_reason)
                if why == "Revert(b'')" and any(yul in str(f).lower() for f in list(e.stack_trace)[:-1]):
                    why = "verifier revert"
                why = why if why in REASONS else "OTHER " + why
            moved = pool.count() != fx["count"]
        key = (f"{where} {cls}", why + (" ring moved" if moved else ""))
        seen[key] = seen.get(key, 0) + 1
        if why not in REASONS or moved:
            bad += 1
            print(f"FINDING case {k}: {where} {cls}: {why}, ring moved {moved}", flush=True)
    bad += validation(count, rng, seen)
    for (what, why), n in sorted(seen.items()):
        print(f"{what:16s} {why:12s} {n}")
    print(f"{2 * count} mutants: " + ("every one refused by the pool" if not bad else f"{bad} findings"))
    return 1 if bad else 0


def validation(count, rng, seen):
    """The withdrawal path: validateUserOp called as the EntryPoint."""
    fx, proof = tv.load_fixture(os.path.join(tv.HERE, "vectors", "withdraw"))
    boa.env.evm.patch.chain_id = fx["chain_id"]
    pool, _ = K.deploy(verifier=tv.verifier(), override_address="0x" + fx["pool"])
    tv.place(pool, fx)
    boa.env.set_balance(pool.address, 10**18)
    raw, w = tv.record(fx), fx["words"]
    nf = sr.decode(raw)["nf0"]
    who = "0x" + sr.decode(raw)["counterparty"].hex()

    def state():
        return (pool.count(), pool.spent(nf), boa.env.get_balance(pool.address), pool.owed(who, K.EMPTY))

    def validate(p):
        op = ta.operation(pool.address, raw, K.call(p, w), [])
        with boa.env.anchor():
            before = state()
            r = pool.validateUserOp(op, bytes(32), 0, sender=K.ENTRY_POINT)
            return r, state() == before

    bad = 0
    for k in range(count):
        if k % 100 == 0:
            r, _ = validate(proof)
            seen[("valid op", f"returns {r}")] = seen.get(("valid op", f"returns {r}"), 0) + 1
            bad += r != 0
        cls = ("flip1", "flipk", "truncate", "extend")[k % 4]
        try:
            r, same = validate(mutate(cls, proof, rng))
            why = f"returns {r}" + ("" if same else " state moved")
        except boa.BoaError as e:
            why = "reverts " + str(e.stack_trace.last_frame.pretty_vm_reason)
        seen[(f"op {cls}", why)] = seen.get((f"op {cls}", why), 0) + 1
        if why != "returns 1":
            bad += 1
            print(f"FINDING validation case {k}: {cls}: {why}", flush=True)
    return bad


if __name__ == "__main__":
    sys.exit(main())
