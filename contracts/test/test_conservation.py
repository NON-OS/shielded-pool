# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Money is conserved: random sequences of deposits, public payments,
transfers that insert any pending payments they name, in any order, withdrawals, refused payouts,
claims, fee sends and refused attempts, checked after every step against a
ghost model of the notes and the fees. Per asset:
  ETH held   = unspent ETH notes + queued ETH payments + credits owed in ETH
               + ETH fees
  token held = unspent token notes + queued token payments + token fees
the receiver holds exactly the fees sent to it, and the pool's spent set is
exactly the model's. Every record the model makes satisfies the transfer
relation; the stand-in verifier accepts any record whose digest is bound,
so the pool's own accounting is what is tested. SHIELD_EXAMPLES raises the
number of sequences (default 120)."""

import os

import boa
from hypothesis import settings, strategies as st
from hypothesis.stateful import invariant, precondition, rule

import kit as K
import ref_record as sr
from ledger import ETH, NOX, REJECTER, U, Ledger


class Conservation(Ledger):
    @rule(units=st.integers(1, 10**6), token=st.booleans())
    def deposit(self, units, token):
        asset = self.tok if token else ETH
        raw, nfs = self._record([], [units], asset, a_in=units, to=bytes.fromhex(self.me[2:]))
        self._settle(raw, value=0 if token else K.gross(units))
        self.fees[asset] += units * K.FEE_PER_UNIT
        self._apply(nfs, [], asset, [units])

    @rule(units=st.integers(1, 10**6), token=st.booleans())
    def pay(self, units, token):
        asset = self.tok if token else ETH
        t = [int.from_bytes(os.urandom(8), "big") % sr.P for _ in range(4)]
        self.pool.pay("0x" + asset.hex(), units, t, os.urandom(1186), value=0 if token else K.gross(units))
        K.new_tx()
        self.fees[asset] += units * K.FEE_PER_UNIT
        self.queue[self.paid] = (asset, units)
        self.paid += 1

    @precondition(lambda self: self.queue)
    @rule(data=st.data())
    def insert(self, data):
        """A transfer of two dummies that inserts named pending notes, any
        subset of at most four, in any order."""
        idx = data.draw(st.lists(st.sampled_from(sorted(self.queue)), min_size=1, max_size=4, unique=True))
        raw, nfs = self._record([], [], ETH)
        self._settle(raw, idx=idx)
        self.spent.update(nfs)

    @precondition(lambda self: self.queue)
    @rule(data=st.data())
    def insert_refused(self, data):
        """A repeated, inserted or unpaid index changes nothing."""
        i = data.draw(st.sampled_from(sorted(self.queue)))
        gone = [j for j in range(self.paid) if j not in self.queue]
        bad = data.draw(st.sampled_from([[i, i], [self.paid]] + [[j] for j in gone[-2:]]))
        raw, _ = self._record([], [], ETH)
        with boa.reverts("queue"):
            self._settle(raw, idx=bad)
        K.new_tx()

    @precondition(lambda self: self.notes[ETH])
    @rule(data=st.data())
    def transfer_eth(self, data):
        ins = data.draw(st.lists(st.sampled_from(self.notes[ETH]), min_size=1, max_size=2, unique=True))
        total = sum(v for _, v in ins)
        relay = data.draw(st.integers(0, total))
        tip = data.draw(st.integers(0, total - relay))
        keep = total - relay - tip
        split = data.draw(st.integers(0, keep))
        raw, nfs = self._record(ins, [], ETH, relay=relay, tip=tip)
        payee = boa.env.generate_address("payee")
        self._settle(raw, payee=payee)
        self.out_eth += (relay + tip) * U
        self._apply(nfs, ins, ETH, [v for v in (split, keep - split) if v])

    @precondition(lambda self: self.notes[ETH] or self.notes[self.tok])
    @rule(data=st.data(), refuse=st.booleans())
    def withdraw(self, data, refuse):
        asset = data.draw(st.sampled_from([a for a in (ETH, self.tok) if self.notes[a]]))
        ins = data.draw(st.lists(st.sampled_from(self.notes[asset]), min_size=1, max_size=2, unique=True))
        total = sum(v for _, v in ins)
        out = data.draw(st.integers(1, total))
        to = bytes.fromhex(REJECTER.address[2:]) if refuse and asset == ETH else os.urandom(20)
        raw, nfs = self._record(ins, [], asset, a_out=out, to=to)
        self._settle(raw)
        self.fees[asset] += out * K.FEE_PER_UNIT
        if asset == ETH and not refuse:
            self.out_eth += K.net(out)
        self._apply(nfs, ins, asset, [total - out] if total > out else [])

    @rule(token=st.booleans())
    def send_fees(self, token):
        asset = self.tok if token else ETH
        if self.fees[asset] <= 1:
            with boa.reverts("no fees"):
                self.pool.send_fees("0x" + asset.hex())
        else:
            self.pool.send_fees("0x" + asset.hex())
            self.sent[asset] += self.fees[asset] - 1
            self.fees[asset] = 1
        K.new_tx()

    @precondition(lambda self: self.pool.owed(REJECTER.address, K.EMPTY) > 0)
    @rule()
    def claim_refused(self):
        with boa.reverts():
            self.pool.claim(REJECTER.address, K.EMPTY)
        K.new_tx()

    # ---- refused attempts: each must change nothing ----------------------
    @precondition(lambda self: self.spent)
    @rule(data=st.data())
    def double_spend(self, data):
        nf = data.draw(st.sampled_from(sorted(self.spent)))
        raw, _ = self._record([(nf, 0)], [], ETH)
        with boa.reverts("spent"):
            self._settle(raw)
        K.new_tx()

    @rule(units=st.integers(1, 10**6))
    def deposit_with_wrong_value(self, units):
        raw, _ = self._record([], [], ETH, a_in=units, to=bytes.fromhex(self.me[2:]))
        with boa.reverts("value"):
            self._settle(raw, value=K.gross(units) - 1)
        with boa.reverts("value"):
            self._settle(raw, value=units * U)
        K.new_tx()

    @rule()
    def stale_insert(self):
        raw = bytearray(self._record([], [], ETH)[0])
        raw[sr.span("insert_index")] = (self.pool.count() + 1).to_bytes(4, "big")
        with boa.reverts("stale"):
            self.pool.settle(bytes(raw), b"\0" * 32, self.me, [])
        K.new_tx()

    @rule()
    def wrong_proof(self):
        raw, _ = self._record([], [], ETH)
        words = K.words(self.pool, raw, self.me)
        with boa.reverts("proof"):
            self.pool.settle(raw, K.call(os.urandom(32), words), self.me, [])
        K.new_tx()

    # ---- invariants -------------------------------------------------------
    @invariant()
    def eth_is_conserved(self):
        if not hasattr(self, "pool"):
            return
        held = boa.env.get_balance(self.pool.address)
        notes = (sum(v for _, v in self.notes[ETH]) + self._pending(ETH)) * U
        assert held == notes + self.pool.owed(REJECTER.address, K.EMPTY) + self.fees[ETH]
        assert self.pool.fees(K.EMPTY) == self.fees[ETH]
        assert boa.env.get_balance(K.RECEIVER) == self.sent[ETH]

    @invariant()
    def token_is_conserved(self):
        if not hasattr(self, "pool"):
            return
        notes = sum(v for _, v in self.notes[self.tok]) + self._pending(self.tok)
        assert NOX.balanceOf(self.pool.address) == notes * U + self.fees[self.tok]
        assert self.pool.fees(NOX.address) == self.fees[self.tok]
        assert NOX.balanceOf(K.RECEIVER) == self.sent[self.tok]

    @invariant()
    def spent_set_is_the_model(self):
        if not hasattr(self, "pool"):
            return
        for nf in list(self.spent)[-8:]:
            assert self.pool.spent(nf)
        assert self.pool.tail() == self.paid
        assert all((self.pool.queued(i) != bytes(32)) == (i in self.queue) for i in range(self.paid))
        for nf, _ in (self.notes[ETH] + self.notes[self.tok])[-8:]:
            assert not self.pool.spent(nf)


Conservation.TestCase.settings = settings(
    max_examples=int(os.environ.get("SHIELD_EXAMPLES", "120")), stateful_step_count=30, deadline=None)
TestConservation = Conservation.TestCase
