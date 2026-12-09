#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
"""No test compiles a contract on each deploy.

boa.load and boa.loads compile again on every call and keep what they built
past any anchor (about 34 MiB for the pool), so a test that deploys in a loop
grows without bound. contracts/test/conftest.py holds the only calls: its
cached deployers compile each source once a process. This check reads every
Python file under contracts/test and fails on any other call of boa.load or
boa.loads, and on any import of either name from boa.

Usage: python3 ci/no_boa_load.py
"""

import ast
import sys
from pathlib import Path

TESTS = Path(__file__).resolve().parent.parent / "contracts" / "test"
NAMES = {"load", "loads"}
ALLOWED = {"conftest.py"}


def offences(path):
    tree = ast.parse(path.read_text(), filename=str(path))
    for node in ast.walk(tree):
        if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute):
            f = node.func
            if f.attr in NAMES and isinstance(f.value, ast.Name) and f.value.id == "boa":
                yield node.lineno, f"boa.{f.attr}"
        elif isinstance(node, ast.ImportFrom) and node.module == "boa":
            for a in node.names:
                if a.name in NAMES:
                    yield node.lineno, f"from boa import {a.name}"


def main():
    found = []
    for path in sorted(TESTS.rglob("*.py")):
        if path.name in ALLOWED:
            continue
        for line, what in offences(path):
            found.append(f"{path.relative_to(TESTS.parent.parent)}:{line}: {what}; deploy through conftest.load_path or load_source")
    for f in found:
        print(f, file=sys.stderr)
    print(f"no boa.load: {len(found)} calls outside conftest.py")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
