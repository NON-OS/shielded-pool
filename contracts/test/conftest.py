# SPDX-License-Identifier: AGPL-3.0-or-later
"""Fixtures for the Vyper pool's suite: titanoboa's local EVM, with
contracts/src and the test harnesses on the search path."""

import functools
import os

import boa
import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, "..", "src")
ROOT = os.path.join(HERE, "..")
boa.interpret.set_search_paths([SRC, os.path.join(HERE, "harness")])


# Every top-level call is priced as a transaction on Osaka (as_tx.py).
import as_tx  # noqa: E402,F401


@functools.cache
def deployer(path):
    """The compiled contract at `path`, compiled once a process: boa.load
    compiles again on each call and keeps what it built (about 34 MiB for the
    pool) past any anchor."""
    return boa.load_partial(path)


@functools.cache
def source_deployer(source):
    """The contract compiled from `source`, once a process, as `deployer`."""
    return boa.loads_partial(source)


def load_path(path, *args, **kw):
    """Deploys the contract at `path`, compiled once a process."""
    return deployer(path).deploy(*args, **kw)


def load_source(source, *args, **kw):
    """Deploys the contract compiled from `source`, compiled once a process."""
    return source_deployer(source).deploy(*args, **kw)


def load(name, *args):
    return load_path(os.path.join(HERE, "harness", name), *args)


@pytest.fixture(autouse=True)
def _fresh_traces():
    """titanoboa keeps every storage write and keccak preimage of the run,
    keyed by address; each test starts with empty traces so a contract at a
    reused address never inherits another's."""
    boa.env.sha3_trace = {}
    boa.env.sstore_trace = {}
