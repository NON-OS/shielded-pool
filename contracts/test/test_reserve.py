# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The reserve (NKA-2026-173): the last eighth of the subtrees serves exits.
At a lowered tree depth (8: 32 subtrees, a reserve of 4), the pool built from
the same sources with only tree.DEPTH changed: before the reserve everything
settles; in it, a payment, a deposit, a private transfer and a payout to the
pool itself are refused and a withdrawal to an outside account settles,
through settle and through the EntryPoint; at the limit nothing settles."""

import os
import re
import shutil
import tempfile

import boa
import pytest

import kit as K
from conftest import SRC, load, load_path
from test_account import handle, user_op, withdrawal

DEPTH = 8
LIMIT = 2 ** (DEPTH - 3)
RESERVE = LIMIT // 8


@pytest.fixture
def shallow():
    with tempfile.TemporaryDirectory() as d:
        src = os.path.join(d, "src")
        shutil.copytree(SRC, src)
        tree = os.path.join(src, "tree.vy")
        text = open(tree).read()
        assert "DEPTH: constant(uint256) = 26" in text
        open(tree, "w").write(text.replace("DEPTH: constant(uint256) = 26", f"DEPTH: constant(uint256) = {DEPTH}"))
        pool = load_path(os.path.join(src, "ShieldedPool.vy"), *K.pool_args(load("verifier_stub.vy")))
    boa.env.set_balance(boa.env.eoa, 10**30)
    K.settle(pool, K.record(pool, amount_in=10**6, to=bytes.fromhex(boa.env.eoa[2:])), value=K.base(10**6))
    K.new_tx()
    boa.env.set_balance(pool.address, 10**24)
    return pool


def at(pool, count):
    boa.env.set_storage(pool.address, 1, count)
    assert pool.count() == count


def me():
    return bytes.fromhex(boa.env.eoa[2:])


def test_the_real_reserve_is_an_eighth():
    text = open(os.path.join(SRC, "tree.vy")).read()
    assert re.search(r"^RESERVE: constant\(uint256\) = INDEX_LIMIT // 8$", text, re.M)
    assert 2 ** (26 - 3) // 8 == 2**20


def test_before_the_reserve_everything_settles(shallow):
    at(shallow, LIMIT - RESERVE - 1)
    shallow.pay(K.EMPTY, 2, [1, 2, 3, 4], os.urandom(1186), value=K.base(2))
    K.settle(shallow, K.record(shallow, amount_in=3, to=me()), value=K.base(3))
    assert shallow.count() == LIMIT - RESERVE


def test_in_the_reserve_only_a_withdrawal_out_settles(shallow):
    at(shallow, LIMIT - RESERVE)
    with boa.reverts("reserve"):
        shallow.pay(K.EMPTY, 2, [1, 2, 3, 4], os.urandom(1186), value=K.base(2))
    with boa.reverts("reserve"):
        K.settle(shallow, K.record(shallow, amount_in=3, to=me()), value=K.base(3))
    with boa.reverts("reserve"):
        K.settle(shallow, K.record(shallow))
    with boa.reverts("payout to pool"):
        K.settle(shallow, K.record(shallow, amount_out=3, to=bytes.fromhex(shallow.address[2:])))
    to = os.urandom(20)
    K.settle(shallow, K.record(shallow, amount_out=3, to=to))
    K.new_tx()
    assert boa.env.get_balance("0x" + to.hex()) == K.base(3)
    to = os.urandom(20)
    assert not handle([user_op(shallow, withdrawal(shallow, units=4, to=to))]).is_error
    K.new_tx()
    assert boa.env.get_balance("0x" + to.hex()) >= K.base(4)
    assert shallow.count() == LIMIT - RESERVE + 2


def test_at_the_limit_nothing_settles(shallow):
    at(shallow, LIMIT - 1)
    K.settle(shallow, K.record(shallow, amount_out=1, to=os.urandom(20)))
    K.new_tx()
    assert shallow.count() == LIMIT
    with pytest.raises(Exception):
        K.settle(shallow, K.record(shallow, amount_out=1, to=os.urandom(20)))
