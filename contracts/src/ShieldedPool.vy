# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The NØNOS Shielded Pool
@notice Private balances in ETH and any ERC-20, in one pool. Anyone pays a
        private address with `pay`, from any wallet, with no proof: the pool
        computes the note's commitment and queues it. A transfer is one
        record, one transparent proof and one transaction, sent by anyone who
        holds the proof; it inserts up to four pending notes, named by queue
        index, and its three outputs. The pool is also an ERC-4337 account, so
        a withdrawal can be submitted by any bundler with no ETH anywhere. No
        owner, pause, upgrade or setter, and no fee: every base unit paid in
        is paid out. The verifier, the Poseidon2 contract and the EntryPoint
        (each pinned by code hash) are fixed at deployment, the empty tree's
        root in the source.
"""

import record as sr
import statement as st
import ring as ring
import spend as spend
import payout as payout
import transfer as op_mod
import account as aa
import queue as queue
import pay as pay_mod
import intake as intake
import exits as exits
import check as check
import tree as tree
import scale as scale

initializes: ring
initializes: spend
initializes: payout
initializes: op_mod[ring := ring, spend := spend]
initializes: queue
initializes: exits[payout := payout]
initializes: check
initializes: scale

exports: (ring.count, ring.root, ring.EMPTY_ROOT, spend.spent, payout.owed, payout.due, queue.queued,
          queue.tail, exits.claim, check.VERIFIER, scale.unit_of)

CALL_MAX: constant(uint256) = aa.CALL_MAX
# An X-Wing payment ciphertext: one shape for every payment.
PAYMENT: constant(uint256) = 1186

# The two events carry every byte a wallet reads, not a hash of it: a call
# that reaches the pool through another contract (a multisig, a smart
# account, a bundler of its own) hides nothing, and a wallet rebuilds the
# tree and finds its notes from the logs of the pool alone.
event Transfer:
    index: indexed(uint256)
    record: Bytes[sr.RECORD]
    idx: DynArray[uint256, aa.IDX]

event Pay:
    index: indexed(uint256)
    cm: bytes32
    asset: address
    payment: Bytes[PAYMENT]

POSEIDON: public(immutable(address))
ENTRY_POINT: public(immutable(address))  # paired: the ERC-4337 EntryPoint, pinned by code hash, not an account


@deploy
def __init__(entry: address, entry_codehash: bytes32, poseidon: address, poseidon_codehash: bytes32,
             entry_point: address, entry_point_codehash: bytes32):
    check.__init__(entry, entry_codehash)
    assert poseidon.codehash == poseidon_codehash, "poseidon code"
    assert entry_point.codehash == entry_point_codehash, "entry point code"
    POSEIDON = poseidon
    ENTRY_POINT = entry_point


@internal
@view
def _reserve(n: uint256, a_in: uint256, a_out: uint256, who: address):
    """A payout never goes to the pool, where nothing could claim it. In the
    reserve (tree.RESERVE, the last subtrees), only a withdrawal settles: no
    deposit, and a payout."""
    assert a_out == 0 or who != self, "payout to pool"
    if n + tree.RESERVE >= tree.INDEX_LIMIT:
        assert a_in == 0 and a_out > 0, "reserve"


@internal
def _unit(asset: address, a_in: uint256, a_out: uint256) -> uint256:
    """The figure of the asset: fixed only by a deposit, read for a payout,
    and none for a transfer that moves no value in or out, so a transfer
    with no deposit never fixes the figure of an asset."""
    if a_in > 0:
        return scale.fix(asset)
    if a_out > 0:
        return scale.known(asset)
    return 0


@external
@payable
@nonreentrant
def settle(record: Bytes[sr.RECORD], call: Bytes[CALL_MAX], payee: address, idx: DynArray[uint256, aa.IDX],
           permit: intake.Permit = empty(intake.Permit)):
    """
    @notice Settles one proven transfer.
    @dev A deposit is taken from the sender, who must be its counterparty; the
         pool must receive exactly the amount. A payout goes whole to the
         counterparty or is credited to it if refused. The pool takes no fee.
    @param record The 1,506-byte transfer record.
    @param call The calldata of the verifier call, verify(proof, words): its
           selector, the offset 2592, the 80 public words of the record, the
           length of the format 8 proof and the proof padded to 32 bytes.
    @param payee Receives relay and tip; bound in the proof; the caller
           when either is paid.
    @param idx The queue indices of the pending notes this transfer inserts,
           at most four, in the order of its leaves q0..q3.
    @param permit An optional EIP-2612 permit for a token deposit.
    """
    o: op_mod.Opened = op_mod.open(record, msg.sender)
    # Relay and tip go only to the caller: a gasless withdrawal lifted out of
    # the mempool pays an address no one holds, so its copy is refused here.
    assert o.relay + o.tip == 0 or payee == msg.sender, "payee"
    o = op_mod.priced(o, self._unit(o.asset, o.a_in, o.a_out))
    self._reserve(o.n, o.a_in, o.a_out, o.who)
    assert msg.value == (o.a_in if o.asset == empty(address) else 0), "value"
    c: bytes32 = keccak256(slice(record, sr.CIPHER, sr.NOTES))
    pub: uint256[st.PUB] = st.words(payee, o.r_old, o.r_mem, o.w, c, queue.take(idx))
    assert len(call) >= check.HEAD, "shape"
    last: uint256 = len(call) - 32
    check.shape(slice(call, 0, check.HEAD), len(call), extract32(call, last), pub)
    # A refusing verifier may revert: the call does not pass that on, so a
    # proof that fails is refused here as "proof", whatever the verifier did.
    ok: bool = False
    answer: Bytes[check.ANSWER] = b""
    ok, answer = raw_call(check.VERIFIER, call, max_outsize=check.ANSWER, gas=check.VERIFY_GAS,
                          is_static_call=True, revert_on_failure=False)
    assert ok and check.accepted(answer), "proof"
    op_mod.spend_both(o)
    ring.push(o.n, o.w[sr.NEW_ROOT])
    log Transfer(index=o.n, record=record, idx=idx)
    if o.a_in > 0 and o.asset != empty(address):
        intake.take(o.asset, msg.sender, o.a_in, permit, payout.due[o.asset])
        payout.owe(o.asset, o.a_in)
    payout.pay(o.asset, o.who, o.a_out)
    if o.relay + o.tip > 0:
        send(payee, (o.relay + o.tip) * sr.UNIT)


@external
@nonreentrant
def validateUserOp(op: aa.PackedUserOperation, op_hash: bytes32, missing: uint256) -> uint256:
    """
    @notice ERC-4337 validation of a withdrawal. The proof is the authorisation,
            carried in `op.signature`, and the whole settlement happens here, so
            an operation whose execution later fails has still paid for itself.
    @dev Only instant settlements: no deposit, a payout credited here and sent
         by the operation's call, `claim(who, asset)`. The relay must cover
         the operation's maximum cost; only `missing` goes to the EntryPoint
         (ERC-4337 v0.7 missingAccountFunds) and the rest of the relay is
         credited to the counterparty in ETH, so the deposit never holds more
         than one prefund. The tip is zero: a bundler is paid through the
         priority fee the EntryPoint already reimburses.
    @param op The operation; `op.signature` is abi_encode(record, call, idx),
           with `call` the verifier calldata and `idx` the queue indices, as
           in `settle`.
    @param op_hash Unused: every field the pool acts on is bound in the proof,
           the gas fields through the payee word (account.vy `payee`).
    @param missing The prefund the EntryPoint asks for.
    @return 0 when valid, with no time range; SIG_VALIDATION_FAILED (1) when
            the proof is refused; any other failure reverts.
    """
    assert msg.sender == ENTRY_POINT, "entry point"
    assert len(op.initCode) == 0 and len(op.paymasterAndData) == 0, "account only"
    # op.signature is read in place, its call sliced out once, for the verifier.
    n: uint256 = convert(extract32(op.signature, aa.SIG_CALL), uint256)
    at: uint256 = aa.layout(extract32(op.signature, 0), extract32(op.signature, 32), extract32(op.signature, 64),
                            extract32(op.signature, aa.SIG_RECORD), n)
    idx: DynArray[uint256, aa.IDX] = []
    for j: uint256 in range(aa.count(extract32(op.signature, at), at, len(op.signature)), bound=aa.IDX):
        idx.append(convert(extract32(op.signature, at + 32 + 32 * j), uint256))
    record: Bytes[sr.RECORD] = slice(op.signature, aa.SIG_RECORD + 32, sr.RECORD)
    o: op_mod.Opened = op_mod.open(record, ENTRY_POINT)
    o = op_mod.priced(o, scale.known(o.asset))
    assert o.a_in == 0 and o.a_out > 0, "withdrawals only"
    self._reserve(o.n, o.a_in, o.a_out, o.who)
    assert o.tip == 0, "tip"
    # A replay fails at the EntryPoint's nonce and again at the spent nullifiers.
    assert op.nonce == aa.nonce(o.w[sr.NF0], o.w[sr.NF1]), "nonce"
    assert op.callData == aa.claim_call(o.who, o.asset), "call"
    assert o.relay * sr.UNIT >= aa.max_cost(op.accountGasLimits, op.preVerificationGas, op.gasFees), "relay below cost"
    c: bytes32 = keccak256(slice(record, sr.CIPHER, sr.NOTES))
    # Read, not taken: a proof that fails must leave no write behind.
    # The payee word binds the gas fields: an operation re-wrapped with other
    # limits or fee caps is a statement the proof does not prove.
    payee: address = aa.payee(ENTRY_POINT, op.accountGasLimits, op.preVerificationGas, op.gasFees)
    pub: uint256[st.PUB] = st.words(payee, o.r_old, o.r_mem, o.w, c, queue.read(idx))
    assert n >= check.HEAD, "shape"
    check.shape(slice(op.signature, aa.SIG_CALL + 32, check.HEAD), n, extract32(op.signature, aa.SIG_CALL + n), pub)
    # The proof is the signature: one that fails returns SIG_VALIDATION_FAILED
    # (ERC-4337), after paying the prefund the EntryPoint asks for, which
    # persists nowhere, as handleOps reverts on it and a simulation is a call.
    # A shape or words error above, and every other error, still reverts.
    ok: bool = False
    answer: Bytes[check.ANSWER] = b""
    ok, answer = raw_call(check.VERIFIER, slice(op.signature, aa.SIG_CALL + 32, n), max_outsize=check.ANSWER,
                          gas=check.VERIFY_GAS, is_static_call=True, revert_on_failure=False)
    if not (ok and check.accepted(answer)):
        if missing > 0:
            raw_call(ENTRY_POINT, b"", value=missing, gas=aa.DEPOSIT_GAS)
        return aa.SIG_VALIDATION_FAILED
    # take clears exactly what read returned: the same indices, and nothing
    # between them writes (_reserve and open are @view, shape is a view,
    # the verifier call is static), so the queued words are those of `pub`.
    queue.take(idx)
    op_mod.spend_both(o)
    ring.push(o.n, o.w[sr.NEW_ROOT])
    log Transfer(index=o.n, record=record, idx=idx)
    payout.credit(o.asset, o.who, o.a_out)
    # missing <= the maximum cost <= relay, checked above.
    payout.credit(empty(address), o.who, o.relay * sr.UNIT - missing)
    if missing > 0:
        raw_call(ENTRY_POINT, b"", value=missing, gas=aa.DEPOSIT_GAS)
    return 0


@external
@payable
@nonreentrant
def pay(asset: address, units: uint256, t: uint256[4], payment: Bytes[PAYMENT], permit: intake.Permit = empty(intake.Permit)):
    """
    @notice Pays `units` of `asset` into a private note, from any account,
            with no proof. The pool takes exactly the amount,
            computes the commitment of the note and queues it; any later
            transfer that names its queue index inserts it into the tree.
    @param asset ETH (the zero address) or a token.
    @param units The value of the note, in units of the asset (scale.vy: 10**9 wei
           for ETH, 10**9 base units for an 18-decimal token, 1,000 for USDC).
    @param t The owner tag of the recipient, compress(pk, [r0, r1, r2, 6]),
             four limbs below p.
    @param payment The X-Wing ciphertext that carries r to the recipient.
    @param permit An optional EIP-2612 permit for a token payment.
    """
    assert len(payment) == PAYMENT, "payment shape"
    assert ring.count + tree.RESERVE < tree.INDEX_LIMIT, "reserve"
    cm: bytes32 = pay_mod.commit(POSEIDON, t, units, asset)
    a: uint256 = units * scale.fix(asset)
    if asset == empty(address):
        assert msg.value == a, "value"
    else:
        assert msg.value == 0, "value"
        intake.take(asset, msg.sender, a, permit, payout.due[asset])
        payout.owe(asset, a)
    log Pay(index=queue.push(cm), cm=cm, asset=asset, payment=payment)


@external
@payable
@nonreentrant
def stake():
    """
    @notice Adds the value sent to the pool's EntryPoint stake. Anyone may call
            it. The pool can never unlock the stake.
    """
    raw_call(ENTRY_POINT, abi_encode(aa.UNSTAKE_DELAY, method_id=method_id("addStake(uint32)")), value=msg.value,
             gas=aa.STAKE_GAS)

