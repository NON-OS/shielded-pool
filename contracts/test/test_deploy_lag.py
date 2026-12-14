# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The code check after a deployment holds when the node lags.

On mainnet, publicnode answered a code read from a node one block behind the
receipt it had just given: no code at the address, so deploy.py stopped a
correct deployment. code_at reads at the block of the receipt and asks again
while a node answers with no code or an error; code that differs comes back
at once, so a wrong deployment still stops the run."""

import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "deploy"))
import live  # noqa: E402
from chain import RpcError  # noqa: E402

CODE = "0x6001"


class Lagging(live.Node):
    """A node that answers `answers` in turn, then CODE."""

    def __init__(self, answers):
        self.local, self.answers, self.asked = True, list(answers), []

    def rpc(self, method, *params):
        assert method == "eth_getCode"
        self.asked.append(params[1])
        a = self.answers.pop(0) if self.answers else CODE
        if isinstance(a, Exception):
            raise a
        return a


def test_no_code_then_the_code():
    node = Lagging(["0x", RpcError({"code": -32000, "message": "header not found"}), "0x"])
    assert node.code_at("0x" + "11" * 20, 26_627_896) == bytes.fromhex("6001")
    assert node.asked == [hex(26_627_896)] * 4


def test_other_code_comes_back_at_once():
    node = Lagging(["0x6002"])
    assert node.code_at("0x" + "11" * 20, 7) == bytes.fromhex("6002")
    assert len(node.asked) == 1


def test_no_code_for_good_is_no_code():
    node = Lagging(["0x"] * 10**6)
    assert node.code_at("0x" + "11" * 20, None, patience=0.2) == b""
    assert node.asked[0] == "latest"
