# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The pool with the live NOX token, on a local anvil fork of Ethereum
mainnet: the token as deployed (an upgradeable proxy with
an EIP-2612 permit), not a model of it. A public balance is shielded in one
transaction with a permit, by a proven deposit and by a `pay` with no proof;
the pool measures exactly the amount and its 0.3% arriving, and a
withdrawal to an empty address arrives less 0.3%. Nothing is
sent to mainnet: the fork is local and only read from the node given by
NOX_FORK_RPC; without it, or without anvil, the test is skipped."""

import os

import pytest
from eth_abi import decode
from eth_account import Account
from eth_account.messages import encode_typed_data
from eth_hash.auto import keccak

import kit as K
import ref_record as sr
from conftest import HERE
from node import ANVIL, DEV_KEY, spawn

NOX = "0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA"
# The block to fork at: NOX_FORK_BLOCK, which needs an archive node, or the latest.
BLOCK = os.environ.get("NOX_FORK_BLOCK")
RPC = os.environ.get("NOX_FORK_RPC")
# OpenZeppelin's ERC-7201 storage of ERC20Upgradeable: balances at its first slot.
ERC20_BASE = 0x52C63247E1F47DB19D5CE0460030C497F067CA4CEBF71BA98EEADABE20BACE00

pytestmark = pytest.mark.skipif(not (ANVIL and RPC), reason="needs anvil and NOX_FORK_RPC")


@pytest.fixture(scope="module")
def node():
    at = ("--fork-block-number", BLOCK) if BLOCK else ()
    proc, client = spawn("--fork-url", RPC, *at, "--chain-id", "1")
    try:
        yield client
    finally:
        proc.terminate()
        proc.wait()


def give(node, who, amount):
    slot = keccak(bytes.fromhex(who[2:].rjust(64, "0")) + ERC20_BASE.to_bytes(32, "big"))
    node.rpc("anvil_setStorageAt", NOX, "0x" + slot.hex(), "0x" + amount.to_bytes(32, "big").hex())


def permit(node, owner, spender, value, deadline):
    (_, name, version, chain, contract, _, _) = decode(
        ["bytes1", "string", "string", "uint256", "address", "bytes32", "uint256[]"],
        bytes.fromhex(node.rpc("eth_call", {"to": NOX, "data": "0x84b0196e"}, "latest")[2:]))
    nonce = node.call(NOX, "nonces(address)", ["address"], [owner.address], ["uint256"])[0]
    msg = encode_typed_data(full_message={
        "types": {"EIP712Domain": [{"name": "name", "type": "string"}, {"name": "version", "type": "string"},
                                   {"name": "chainId", "type": "uint256"},
                                   {"name": "verifyingContract", "type": "address"}],
                  "Permit": [{"name": "owner", "type": "address"}, {"name": "spender", "type": "address"},
                             {"name": "value", "type": "uint256"}, {"name": "nonce", "type": "uint256"},
                             {"name": "deadline", "type": "uint256"}]},
        "primaryType": "Permit",
        "domain": {"name": name, "version": version, "chainId": chain, "verifyingContract": contract},
        "message": {"owner": owner.address, "spender": spender, "value": value, "nonce": nonce,
                    "deadline": deadline}})
    sig = owner.sign_message(msg)
    return (deadline, sig.v, sig.r.to_bytes(32, "big"), sig.s.to_bytes(32, "big"))


def test_the_live_token_shields_in_one_transaction_and_arrives_exactly(node):
    me = Account.from_key(DEV_KEY)
    v = node.deploy(os.path.join(HERE, "harness", "verifier_stub.vy"), [], [])
    pool = node.pool(v, K.RECEIVER)
    units = 10**6
    give(node, me.address, K.gross(units) + K.gross(units // 4))
    assert node.call(NOX, "balanceOf(address)", ["address"], [me.address], ["uint256"])[0] == K.gross(units) + K.gross(units // 4)
    pool_b, me_b, nox_b = bytes.fromhex(pool[2:]), bytes.fromhex(me.address[2:]), bytes.fromhex(NOX[2:])
    roots = [K.EMPTY_ROOT]

    def record(**kw):
        n = len(roots) - 1
        rec = sr.encode({"insert_index": n, "root_index": n, "new_root": K.word(), "nf0": K.word(), "nf1": K.word(),
                         "cm0": K.word(), "cm1": K.word(), "cm2": K.word(), "relay": 0, "tip": 0, "amount_in": 0,
                         "amount_out": 0, "asset": nox_b, "counterparty": bytes(20), "notes": os.urandom(sr.NOTES),
                         **kw})
        words = sr.public_words(rec, 1, pool_b, me_b, roots[n], roots[n])
        roots.append(rec[sr.span("new_root")])
        return rec, sr.stand_in_proof(words)

    rec, proof = record(amount_in=units, counterparty=me_b)
    p = permit(node, me, pool, K.gross(units), 2**40)
    node.tx(pool, "settle(bytes,bytes,address,uint256,(uint256,uint8,bytes32,bytes32))",
            ["bytes", "bytes", "address", "uint256", "(uint256,uint8,bytes32,bytes32)"], [rec, proof, me.address, 0, p])
    assert node.call(NOX, "balanceOf(address)", ["address"], [pool], ["uint256"])[0] == K.gross(units)
    assert node.call(pool, "fees(address)", ["address"], [NOX], ["uint256"])[0] == units * K.FEE_PER_UNIT
    t = [31, 32, 33, 34]
    p = permit(node, me, pool, K.gross(units // 4), 2**40)
    node.tx(pool, "pay(address,uint256,uint256[4],bytes,(uint256,uint8,bytes32,bytes32))",
            ["address", "uint256", "uint256[4]", "bytes", "(uint256,uint8,bytes32,bytes32)"],
            [NOX, units // 4, t, os.urandom(1186), p])
    assert node.call(NOX, "balanceOf(address)", ["address"], [pool], ["uint256"])[0] == K.gross(units) + K.gross(units // 4)
    assert node.call(pool, "queued(uint256)", ["uint256"], [0], ["bytes32"])[0] == K.word(K.commit(t, units // 4, nox_b))
    out = os.urandom(20)
    rec, proof = record(amount_out=units // 2, counterparty=out)
    node.tx(pool, "settle(bytes,bytes,address,uint256)", ["bytes", "bytes", "address", "uint256"],
            [rec, proof, me.address, 0])
    got = node.call(NOX, "balanceOf(address)", ["address"], ["0x" + out.hex()], ["uint256"])[0]
    assert got == K.net(units // 2)
