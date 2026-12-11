# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The logs of the pool carry every byte a wallet reads.

A wallet rebuilds the tree from each record and finds its notes in each
payment. Were a log to carry only a hash, the bytes would have to come from
the input of the transaction, and a call that reaches the pool through
another contract has no such input: one such transfer would stop every
wallet at that leaf. Here a payment and a transfer reach the pool through a
contract that takes them in two pieces, and the logs alone still give a wallet the
commitment, the asset, the ciphertext, the record and the queue indices."""

import json
import os
import random
from hashlib import sha256

import boa
from eth_abi import decode
from eth_utils import keccak

import kit as K
import ref_record as sr
from conftest import load

PAYMENT = 1186
VECTORS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "vectors", "events.json")
PAY = keccak(b"Pay(uint256,bytes32,address,bytes)")
TRANSFER = keccak(b"Transfer(uint256,bytes,uint256[])")


def logs_of(pool, computation, topic):
    """The raw logs of the pool with `topic`, as a node returns them."""
    me = bytes.fromhex(pool.address[2:])
    out = []
    for address, topics, data in (e[-3:] for e in computation.get_raw_log_entries()):
        if address == me and topics[0].to_bytes(32, "big") == topic:
            out.append((topics[1], data))
    return out


def through(fwd, pool, name, args, whole, value=0):
    """Sends the pool call `name(args)` through the forwarder, cut in two
    in the middle of `whole`, the bytes a wallet reads."""
    data = getattr(pool, name).prepare_calldata(*args)
    cut = data.index(whole) + len(whole) // 2 + 7
    fwd.forward(pool.address, data[:cut], data[cut:], value=value)
    return fwd._computation


def test_a_payment_through_a_contract_is_whole_in_its_log():
    pool, _ = K.deploy()
    fwd = load("forwarder.vy")
    boa.env.set_balance(boa.env.eoa, 10**30)
    t, payment = [random.randrange(sr.P) for _ in range(4)], os.urandom(PAYMENT)
    computation = through(fwd, pool, "pay", [K.EMPTY, 7, t, payment], payment, K.gross(7))
    [(index, body)] = logs_of(pool, computation, PAY)
    cm, asset, logged = decode(["bytes32", "address", "bytes"], body)
    assert index == 0 and cm == K.word(K.commit(t, 7, bytes(20)))
    assert int(asset, 16) == 0 and logged == payment
    assert payment not in computation.msg.data, "the input of the transaction hides the payment"


def test_a_transfer_through_a_contract_is_whole_in_its_log():
    pool, _ = K.deploy()
    fwd = load("forwarder.vy")
    boa.env.set_balance(boa.env.eoa, 10**30)
    for _ in range(3):
        pool.pay(K.EMPTY, 1, [random.randrange(sr.P) for _ in range(4)], os.urandom(PAYMENT), value=K.gross(1))
    K.new_tx()
    raw, idx = K.record(pool), [2, 0]
    args = [raw, K.proof(pool, raw, boa.env.eoa, idx), boa.env.eoa, idx]
    computation = through(fwd, pool, "settle", args, raw)
    [(index, body)] = logs_of(pool, computation, TRANSFER)
    record, named = decode(["bytes", "uint256[]"], body)
    assert index == 0 and record == raw and list(named) == idx
    assert raw not in computation.msg.data, "the input of the transaction hides the record"
    assert K.pending(pool) == [1] and pool.count() == 1


def det(tag, n):
    return b"".join(sha256(f"{tag}/{i}".encode()).digest() for i in range(n // 32 + 1))[:n]


def event_cases():
    """The two logs of fixed calls, as the node returns them, with the
    fields a second reader (a wallet shell) must find in each."""
    pool, _ = K.deploy()
    boa.env.set_balance(boa.env.eoa, 10**30)
    asset, out = "0x" + bytes(20).hex(), {}
    for k in range(3):
        t = [int.from_bytes(det(f"t{k}/{i}", 8), "big") % sr.P for i in range(4)]
        payment = det(f"payment{k}", PAYMENT)
        pool.pay(K.EMPTY, 5 + k, t, payment, value=K.gross(5 + k))
        [(index, body)] = logs_of(pool, pool._computation, PAY)
        out[f"pay{k}"] = {"topics": [PAY.hex(), index.to_bytes(32, "big").hex()], "data": body.hex(),
                          "index": index, "cm": K.word(K.commit(t, 5 + k, bytes(20))).hex(), "asset": asset,
                          "payment": payment.hex()}
    K.new_tx()
    words = {k: det(k, 32) for k in ("new_root", "nf0", "nf1", "cm0", "cm1", "cm2")}
    raw = sr.encode({"insert_index": 0, "root_index": 0, "relay": 0, "tip": 0, "amount_in": 0, "amount_out": 0,
                     "asset": bytes(20), "counterparty": bytes(20), "notes": det("notes", sr.NOTES), **words})
    K.settle(pool, raw, idx=[2, 0])
    [(index, body)] = logs_of(pool, pool._computation, TRANSFER)
    out["transfer"] = {"topics": [TRANSFER.hex(), index.to_bytes(32, "big").hex()], "data": body.hex(),
                       "index": index, "record": raw.hex(), "idx": [2, 0]}
    return out


def test_the_logs_of_fixed_calls_are_pinned():
    with open(VECTORS) as f:
        assert json.load(f) == event_cases()
