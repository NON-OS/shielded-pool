#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Fails on any privileged or upgrade path in the Vyper pool sources.

Each file is parsed by the pinned compiler's own parser and refused when:
- it calls selfdestruct, raw_call (the only route to a delegate call) other
  than a static call (is_static_call=True, which can neither delegate nor
  change state, as to a precompile) or a bounded payout (a literal
  revert_on_failure=False, a gas= bound of at most GAS_CAP written as an
  integer literal or as a module constant whose value is one, and no
  delegate or variable static flag: Vyper's only call that cannot make its
  caller revert), other than a call to a paired immutable (a partner contract
  fixed at deployment and pinned by code hash, such as the ERC-4337
  EntryPoint) with no delegate flag, or a builtin that deploys code (create_minimal_proxy_to,
  create_forwarder_to, create_copy_of, create_from_blueprint);
- it reads tx.origin;
- it compares msg.sender with a contract-wide value (a storage variable,
  immutable or constant, its own or a module's). Comparing msg.sender with a
  field of one stored object (the buyer of one order) is a role in that
  object, not a privilege, and passes;
- an external function or a contract-wide variable carries a governance
  name (owner, admin, guardian, timelock, pause, upgrade, set_..., ...).
Usage: check_no_privilege.py FILE.vy... ; exit 1 on any finding."""

import re
import sys

import vyper.ast as va
from vyper.ast import nodes

def _static(call):
    """A raw_call with is_static_call=True written as a literal and no
    is_delegate_call: a call that cannot delegate or write."""
    kw = {k.arg: k.value for k in call.keywords}
    static = kw.get("is_static_call")
    return (isinstance(static, nodes.NameConstant) and static.value is True
            and "is_delegate_call" not in kw)


GAS_CAP = 100_000


def _to_paired(call, paired):
    """A raw_call whose target is a paired immutable and that cannot delegate."""
    kw = {k.arg for k in call.keywords}
    target = call.args[0] if call.args else None
    return (isinstance(target, nodes.Name) and target.id in paired
            and "is_delegate_call" not in kw)


def _constants(tree):
    """Module constants whose value is an integer literal: name -> value."""
    out = {}
    for d in tree.get_children(nodes.VariableDecl):
        if d.is_constant and isinstance(d.value, nodes.Int):
            out[d.target.id] = d.value.value
    return out


def _bounded(call, constants):
    """A raw_call that cannot delegate and cannot revert its caller: a
    literal revert_on_failure=False, a gas= bound of at most GAS_CAP given as
    an integer literal or a module constant with a literal value (never a
    local, an argument or storage), no is_delegate_call, and no
    is_static_call other than True."""
    kw = {k.arg: k.value for k in call.keywords}
    rof = kw.get("revert_on_failure")
    if not (isinstance(rof, nodes.NameConstant) and rof.value is False):
        return False
    g = kw.get("gas")
    if isinstance(g, nodes.Int):
        bound = g.value
    elif isinstance(g, nodes.Name) and g.id in constants:
        bound = constants[g.id]
    else:
        return False
    if bound > GAS_CAP:
        return False
    if "is_delegate_call" in kw:
        return False
    static = kw.get("is_static_call")
    return static is None or (isinstance(static, nodes.NameConstant) and static.value is True)


BANNED_CALLS = {
    "selfdestruct", "raw_call", "create_minimal_proxy_to", "create_forwarder_to",
    "create_copy_of", "create_from_blueprint",
}
# The word list matches in any case; a setter is set_x or setX (an upper-case
# letter after "set"), so settle, setup and settled are not setters.
GOVERNANCE = re.compile(
    r"(?i:(^|_)(owner|admin|governor|governance|guardian|timelock|operator|pause|"
    r"unpause|paused|upgrade|implementation|migrate|kill|destroy|whitelist|"
    r"allowlist|blacklist|denylist)(_|$|s$))|(?i:^set_)|^set[A-Z]|^Set[A-Z]|"
    r"(?i:^renounce|^transfer_own)"
)
# A compile-time constant has no setter, so its name may start with "set" (a
# set of points); any other governance word in it is still refused.
SETTER = re.compile(r"(?i:^set_)|^set(?=[A-Z])|^Set(?=[A-Z])")


def _is_sender(n):
    return isinstance(n, nodes.Attribute) and n.attr == "sender" \
        and isinstance(n.value, nodes.Name) and n.value.id == "msg"


def _is_global(n, globals_, modules):
    """A contract-wide value: self.x, an immutable or constant name, or a
    module's variable (mod.x)."""
    if isinstance(n, nodes.Name):
        return n.id in globals_
    if isinstance(n, nodes.Attribute) and isinstance(n.value, nodes.Name):
        return n.value.id == "self" or n.value.id in modules
    return False


def findings(source, name="<source>"):
    """Every privileged or upgrade path in one Vyper source, as messages."""
    tree = va.parse_to_ast(source)
    out = []
    lines = source.splitlines()
    paired = {d.target.id for d in tree.get_children(nodes.VariableDecl)
              if d.is_immutable and "# paired:" in lines[d.lineno - 1]}
    globals_ = {d.target.id for d in tree.get_children(nodes.VariableDecl)} - paired
    modules = set()
    for imp in tree.get_children((nodes.Import, nodes.ImportFrom)):
        modules.add(imp.alias or imp.name.split(".")[-1])
    for d in tree.get_children(nodes.VariableDecl):
        if GOVERNANCE.search(d.target.id if not d.is_constant else SETTER.sub("", d.target.id, count=1)):
            out.append(f"{name}:{d.lineno}: governance variable {d.target.id}")
    for fn in tree.get_children(nodes.FunctionDef):
        external = any(isinstance(x, nodes.Name) and x.id == "external"
                       for x in fn.decorator_list)
        if external and GOVERNANCE.search(fn.name):
            out.append(f"{name}:{fn.lineno}: governance function {fn.name}")
    constants = _constants(tree)
    for c in tree.get_descendants(nodes.Call):
        if isinstance(c.func, nodes.Name) and c.func.id in BANNED_CALLS:
            if c.func.id == "raw_call" and (_static(c) or _bounded(c, constants) or _to_paired(c, paired)):
                continue
            out.append(f"{name}:{c.lineno}: banned call {c.func.id}")
    for a in tree.get_descendants(nodes.Attribute):
        if a.attr == "origin" and isinstance(a.value, nodes.Name) and a.value.id == "tx":
            out.append(f"{name}:{a.lineno}: tx.origin")
    for cmp in tree.get_descendants(nodes.Compare):
        pair = (cmp.left, cmp.right)
        for x, y in (pair, pair[::-1]):
            if _is_sender(x) and _is_global(y, globals_, modules):
                out.append(f"{name}:{cmp.lineno}: msg.sender compared with a contract-wide value")
    return out


def main(paths):
    if not paths:
        print("check_no_privilege: no files given; a check of nothing passes nothing", file=sys.stderr)
        return 2
    bad = []
    for p in paths:
        with open(p) as f:
            bad += findings(f.read(), p)
    for line in bad:
        print(line, file=sys.stderr)
    print(f"check_no_privilege: {len(paths)} files, {len(bad)} findings")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
