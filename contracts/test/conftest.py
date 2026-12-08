# SPDX-License-Identifier: AGPL-3.0-or-later
"""Fixtures for the Vyper pool's suite: titanoboa's local EVM, with
contracts/src and the test harnesses on the search path."""

import os

import boa
import boa.util.abi
import pytest
from eth.vm.state import BaseState

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, "..", "src")
ROOT = os.path.join(HERE, "..")
boa.interpret.set_search_paths([SRC, os.path.join(HERE, "harness")])


# Gas as a transaction pays it (EIP-2929): titanoboa keeps every account and
# slot a deployment touched warm, and the entry constructor touches the
# verifier and each part, so a measured call paid 100 where a transaction
# pays 2,600. While a top-level call runs, warmth is read from a set that
# starts with its sender and target alone; py-evm still journals every
# access, so snapshots and reverts are as before. A subcall that reverts
# keeps what it warmed here, which no measured path does.
_TX = {"warm": None}
_is_addr, _mark_addr = BaseState.is_address_warm, BaseState.mark_address_warm
_is_slot, _mark_slot = BaseState.is_storage_warm, BaseState.mark_storage_warm


def _is_address_warm(self, address):
    warm = _TX["warm"]
    if warm is None:
        return _is_addr(self, address)
    return address in warm or address in self.computation_class.get_precompiles()


def _mark_address_warm(self, address):
    if _TX["warm"] is not None:
        _TX["warm"].add(address)
    _mark_addr(self, address)


def _is_storage_warm(self, address, slot):
    warm = _TX["warm"]
    return _is_slot(self, address, slot) if warm is None else (address, slot) in warm


def _mark_storage_warm(self, address, slot):
    if _TX["warm"] is not None:
        _TX["warm"].add((address, slot))
    _mark_slot(self, address, slot)


BaseState.is_address_warm, BaseState.mark_address_warm = _is_address_warm, _mark_address_warm
BaseState.is_storage_warm, BaseState.mark_storage_warm = _is_storage_warm, _mark_storage_warm
_execute = boa.environment.Env.execute_code


def _as_a_transaction(self, to_address=b"\x00" * 20, sender=None, *args, **kwargs):
    who = [boa.util.abi.Address(a).canonical_address for a in (to_address, sender or self.eoa)]
    _TX["warm"] = set(who)
    try:
        return _execute(self, to_address, sender, *args, **kwargs)
    finally:
        _TX["warm"] = None


boa.environment.Env.execute_code = _as_a_transaction


def load(name, *args):
    return boa.load(os.path.join(HERE, "harness", name), *args)


@pytest.fixture(autouse=True)
def _fresh_traces():
    """titanoboa keeps every storage write and keccak preimage of the run,
    keyed by address; each test starts with empty traces so a contract at a
    reused address never inherits another's."""
    boa.env.sha3_trace = {}
    boa.env.sstore_trace = {}
