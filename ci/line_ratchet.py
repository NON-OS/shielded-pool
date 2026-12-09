#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Line ratchet for Rust sources: no .rs file grows past the limit.

ci/line_ratchet.txt lists every .rs file over LIMIT lines, one per row as
`count path`. The check fails when
  - a listed file has more lines than its row,
  - a file over LIMIT is not listed,
  - a listed file is at LIMIT or under, or gone (the row is stale),
  - a listed file has fewer lines than its row (lower the row, so the slack
    cannot be grown back into),
  - a row is malformed or repeated.
Files come from git: tracked plus untracked ones not ignored, as they are in
the working tree.

Usage: python3 ci/line_ratchet.py [--print]
  --print  writes the list the tree would need, for review, and exits 0.
"""

import subprocess
import sys
from pathlib import Path

LIMIT = 125
ROOT = Path(__file__).resolve().parent.parent
LIST = ROOT / "ci" / "line_ratchet.txt"


def sources():
    out = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", "*.rs"],
        cwd=ROOT, check=True, capture_output=True,
    ).stdout
    names = sorted({n for n in out.decode().split("\0") if n})
    return [n for n in names if (ROOT / n).is_file()]


def lines(path):
    return len((ROOT / path).read_bytes().splitlines())


def over():
    return {p: n for p in sources() if (n := lines(p)) > LIMIT}


def listed(errors):
    rows = {}
    for i, raw in enumerate(LIST.read_text().splitlines(), 1):
        text = raw.strip()
        if not text or text.startswith("#"):
            continue
        parts = text.split(None, 1)
        if len(parts) != 2 or not parts[0].isdigit():
            errors.append(f"{LIST.name}:{i}: not `count path`: {raw}")
        elif parts[1] in rows:
            errors.append(f"{LIST.name}:{i}: {parts[1]} listed twice")
        else:
            rows[parts[1]] = int(parts[0])
    return rows


def main(argv):
    found = over()
    if argv[1:] == ["--print"]:
        print(f"# .rs files over {LIMIT} lines, frozen at these counts; see ci/line_ratchet.py")
        for p, n in found.items():
            print(f"{n} {p}")
        return 0
    errors = []
    rows = listed(errors)
    for p, n in found.items():
        if p not in rows:
            errors.append(f"{p}: {n} lines, over {LIMIT} and not listed")
        elif n > rows[p]:
            errors.append(f"{p}: {n} lines, grew past its listed {rows[p]}")
        elif n < rows[p]:
            errors.append(f"{p}: {n} lines, shrank from its listed {rows[p]}; lower the row")
    for p, cap in rows.items():
        if p not in found:
            now = lines(p) if (ROOT / p).is_file() else None
            state = "gone" if now is None else f"{now} lines, at or under {LIMIT}"
            errors.append(f"{p}: {state}; remove its row (listed {cap})")
    for e in errors:
        print(e, file=sys.stderr)
    print(f"line ratchet: {len(found)} files over {LIMIT}, {len(errors)} problems")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
