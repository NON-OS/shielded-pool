# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The verifier calldata a transfer carries (contracts/src/check.vy): the
pool forwards it to the verifier as it is, so it accepts only exactly
verify(proof, words) with the words it computes itself. A changed selector,
offset or length word, a short call, a byte past the padded proof or a
non-zero padding byte is refused as "shape", other words as "words", and an
answer of the verifier other than exactly the 32-byte true as "proof". An
ERC-4337 signature is read in place and accepted only in the one layout of
abi_encode(record, call, idx)."""

import os
from types import SimpleNamespace

import boa
import pytest
from eth_abi import encode

import kit as K
import ref_record as sr
from test_account import BUNDLER, handle, op_payee, operation, refusal, user_op, withdrawal
from test_account import pool as pool  # noqa: F401  (the funded pool fixture)

HEAD = 4 + 32 + 32 * sr.PUB + 32


def answering(out=None):
    """A verifier whose code returns `out` whatever it is asked, or reverts
    when `out` is None."""
    if out is None:
        code = bytes.fromhex("60006000fd")
    else:
        code = b""
        for i in range(0, len(out), 32):
            chunk = out[i:i + 32].ljust(32, b"\0")
            code += b"\x7f" + chunk + b"\x60" + bytes([i]) + b"\x52"
        code += b"\x60" + bytes([len(out)]) + b"\x60\x00\xf3"
    addr = boa.env.generate_address("verifier")
    boa.env.set_code(addr, code)
    return SimpleNamespace(address=addr)


def word(i):
    return i.to_bytes(32, "big")


def stand_in(pool, raw, extra=b""):
    """The 80 words of `raw` and its stand-in proof, `extra` bytes after it."""
    w = K.words(pool, raw, boa.env.eoa)
    return w, sr.stand_in_proof(w) + extra


def changed(call, at, data):
    return call[:at] + data + call[at + len(data):]


@pytest.fixture
def stub():
    p, _ = K.deploy()
    boa.env.set_balance(boa.env.eoa, 10**24)
    return p


def test_a_proof_of_any_length_settles_in_its_padded_call(stub):
    for extra in (b"", b"\x01", os.urandom(31), os.urandom(33)):
        raw = K.record(stub)
        w, proof = stand_in(stub, raw, extra)
        call = K.call(proof, w)
        assert len(call) == HEAD + -(-len(proof) // 32) * 32
        stub.settle(raw, call, boa.env.eoa, [])
        K.new_tx()


@pytest.mark.parametrize("bad", ["selector", "offset", "length up", "length down", "length over", "short",
                                 "trailing zero word", "trailing byte", "padding", "empty"])
def test_a_call_not_exactly_verify_proof_words_is_refused(stub, bad):
    raw = K.record(stub)
    w, proof = stand_in(stub, raw, b"\x07")  # 33 bytes, so 31 bytes of padding
    call = K.call(proof, w)
    n = len(proof)
    call = {
        "selector": lambda c: changed(c, 0, bytes.fromhex("e23272e4")),
        "offset": lambda c: changed(c, 4, word(2560)),
        "length up": lambda c: changed(c, HEAD - 32, word(n + 32)),
        "length down": lambda c: changed(c, HEAD - 32, word(n - 2)),
        "length over": lambda c: changed(c, HEAD - 32, word(70001)),
        "short": lambda c: c[:HEAD - 1],
        "trailing zero word": lambda c: c + bytes(32),
        "trailing byte": lambda c: c + b"\0",
        "padding": lambda c: c[:-1] + b"\x01",
        "empty": lambda c: b"",
    }[bad](call)
    with boa.reverts("shape"):
        stub.settle(raw, call, boa.env.eoa, [])


def test_a_call_with_other_words_is_refused(stub):
    """A proof the stand-in accepts, with its own words, for another payee:
    the words are not the words of the pool, so the verifier never sees it."""
    raw = K.record(stub)
    other = K.words(stub, raw, BUNDLER)
    with boa.reverts("words"):
        stub.settle(raw, K.call(sr.stand_in_proof(other), other), boa.env.eoa, [])
    w = K.words(stub, raw, boa.env.eoa)
    for i in (0, 23, 79):
        moved = list(w)
        moved[i] += 1
        with boa.reverts("words"):
            stub.settle(raw, K.call(sr.stand_in_proof(w), moved), boa.env.eoa, [])


@pytest.mark.parametrize("out,ok", [
    (word(1), True), (word(0), False), (word(2), False), (word(2**255 + 1), False), (word(1) + word(0), False),
    (word(1) + b"\0", False), (word(1)[1:], False), (b"", False), (None, False),
])
def test_only_exactly_true_from_the_verifier_is_an_acceptance(out, ok):
    pool, _ = K.deploy(verifier=answering(out))
    raw = K.record(pool)
    call = K.proof(pool, raw, boa.env.eoa)
    if ok:
        pool.settle(raw, call, boa.env.eoa, [])
        assert pool.count() == 1
        return
    with boa.reverts(*(() if out is None else ("proof",))):
        pool.settle(raw, call, boa.env.eoa, [])


def test_the_verifier_gets_the_call_byte_for_byte_and_no_more(stub):
    """The one call into the verifier carries exactly the bytes the pool was
    sent, with VERIFY_GAS and no more."""
    from test_verifier import VERIFY_GAS
    raw = K.record(stub)
    w, proof = stand_in(stub, raw, os.urandom(40))
    call = K.call(proof, w)
    stub.settle(raw, call, boa.env.eoa, [])
    done = stub._computation
    at = stub.VERIFIER().lower()
    sent = [c for c in done.children if "0x" + c.msg.code_address.hex() == at]
    assert len(sent) == 1 and bytes(sent[0].msg.data) == call and sent[0].msg.gas == VERIFY_GAS


@pytest.mark.parametrize("bad,reason", [("shape", b"shape"), ("words", b"words"), ("answer", b"proof"),
                                        ("record first", b"signature"), ("trailing", b"signature"),
                                        ("offset", b"signature")])
def test_validation_reads_the_same_call_from_the_signature(pool, bad, reason):  # noqa: F811
    raw = withdrawal(pool, units=5)
    w = K.words(pool, raw, op_payee())
    call = K.call(sr.stand_in_proof(w), w)
    if bad == "shape":
        call = call + b"\0"
    elif bad == "words":
        other = K.words(pool, raw, BUNDLER)
        call = K.call(sr.stand_in_proof(other), other)
    elif bad == "answer":
        call = K.call(os.urandom(32), w)
    op = list(operation(pool.address, raw, call, []))
    if bad == "record first":
        op[8] = encode(["bytes", "uint256", "bytes"], [raw, 0, call])
    elif bad == "trailing":
        op[8] = op[8] + bytes(32)
    elif bad == "offset":
        head, rest = op[8][:96], op[8][96:]
        op[8] = word(128) + head[32:64] + head[64:96] + bytes(32) + rest
    out = refusal([tuple(op)])
    if bad == "answer":
        # A proof that does not verify is a signature that does not: the pool
        # returns SIG_VALIDATION_FAILED and the EntryPoint refuses with AA24.
        assert b"AA24 signature error" in out, out
    else:
        assert b"AA23" in out and reason in out, out


def test_a_canonical_signature_settles_in_validation(pool):  # noqa: F811
    assert not handle([user_op(pool, withdrawal(pool, units=5))]).is_error
