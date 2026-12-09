# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The ghost ledger test_conservation.py checks the pool against: a
pool with the stand-in verifier, the notes, the pending payments (a set,
by queue index), spent nullifiers and fees the model holds, and the steps
that keep it in line with each settlement, which inserts the pending notes
it names. REJECTER refuses every ETH payment, so a payout to it
is credited."""

import boa
from hypothesis.stateful import RuleBasedStateMachine, initialize

import kit as K
import ref_record as sr
from conftest import load, load_source

U = 10**9
ETH = bytes(20)
REJECT = """
# pragma version 0.4.3
@external
@payable
def __default__():
    raise "no"
"""
NOX = load("token.vy", 0)
REJECTER = load_source(REJECT)


class Ledger(RuleBasedStateMachine):
    @initialize()
    def deploy(self):
        self.anchor = boa.env.anchor()
        self.anchor.__enter__()
        self.pool, _ = K.deploy()
        self.tok = bytes.fromhex(NOX.address[2:])
        self.me = boa.env.eoa
        boa.env.set_balance(self.me, 10**24)
        NOX.mint(self.me, 10**30)
        NOX.approve(self.pool.address, 2**256 - 1)
        self.notes = {ETH: [], self.tok: []}  # unspent: (nf, value in units)
        self.spent = set()
        self.out_eth = 0  # ETH that left the pool to anyone, by record or claim
        self.fees = {ETH: 0, self.tok: 0}  # fees the pool holds, by the model
        self.sent = {ETH: 0, self.tok: 0}  # fees the receiver has been sent
        self.queue = {}  # paid notes not yet in the tree: queue index -> (asset, value in units)
        self.paid = 0  # payments made: the tail of the pool

    def teardown(self):
        self.anchor.__exit__(None, None, None)

    def _nf(self):
        return K.word()

    def _record(self, ins, outs, asset, relay=0, tip=0, a_in=0, a_out=0, to=bytes(20)):
        nfs = [n for n, _ in ins] + [self._nf() for _ in range(2 - len(ins))]
        raw = bytearray(K.record(self.pool, relay=relay, tip=tip, amount_in=a_in, amount_out=a_out, asset=asset, to=to))
        raw[sr.span("nf0")], raw[sr.span("nf1")] = nfs[0], nfs[1]
        return bytes(raw), nfs

    def _settle(self, raw, value=0, payee=None, idx=None):
        """Settles `raw` inserting the pending notes at `idx`; by default the
        pending ones with the highest indices, up to four, highest first."""
        idx = sorted(self.queue, reverse=True)[:4] if idx is None else idx
        K.settle(self.pool, raw, idx=idx, payee=payee or self.me, value=value)
        K.new_tx()
        for i in idx:
            asset, v = self.queue.pop(i)
            self.notes[asset].append((self._nf(), v))
    def _apply(self, nfs, ins, asset, outs):
        for n, _ in ins:
            self.notes[asset].remove((n, _))
        self.spent.update(nfs)
        for v in outs:
            self.notes[asset].append((self._nf(), v))

    def _pending(self, asset):
        """Value paid into the pool and not yet an unspent note."""
        return sum(v for a, v in self.queue.values() if a == asset)
