#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Pins every vendored file by SHA-256 against its upstream commit.

ci/vendor_digests.txt holds one block per vendored source:

    # source <dir> <upstream> <commit>
    <sha256>  <path under vendor/>

The check fails when a file under a listed directory is missing from the
list, when a listed file is gone, or when a digest differs: any edit by
hand, and any re-vendor that did not also rewrite the list, fails.

Usage:
  python3 ci/vendor_digests.py              check the tree against the list
  python3 ci/vendor_digests.py --print      the list the tree would need
  python3 ci/vendor_digests.py --against DIR SUB
      compare vendor/SUB file by file with DIR/SUB, an upstream export
      (git archive <commit> SUB of the upstream repository): the proof
      that the vendored bytes are the upstream bytes at that commit.
"""

import hashlib
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VENDOR = ROOT / "vendor"
LIST = ROOT / "ci" / "vendor_digests.txt"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def files(base):
    """The files under `base` as git sees them: tracked, and untracked but not
    ignored, so a build directory a vendored test leaves is not counted."""
    out = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", str(base)],
        cwd=VENDOR, check=True, capture_output=True,
    ).stdout.decode().split("\0")
    return {(VENDOR / n).relative_to(VENDOR).as_posix() for n in out if n and (VENDOR / n).is_file()}


def read_list(errors):
    blocks, current = {}, None
    for i, raw in enumerate(LIST.read_text().splitlines(), 1):
        parts = raw.split()
        if not parts:
            continue
        if parts[:2] == ["#", "source"] and len(parts) == 5:
            current = parts[2]
            blocks[current] = {"head": parts[3:], "files": {}}
        elif raw.startswith("#"):
            continue
        elif current is None or len(parts) != 2 or len(parts[0]) != 64:
            errors.append(f"{LIST.name}:{i}: not `<sha256>  <path>` in a source block")
        elif not parts[1].startswith(current + "/"):
            errors.append(f"{LIST.name}:{i}: {parts[1]} outside {current}/")
        else:
            blocks[current]["files"][parts[1]] = parts[0]
    return blocks


def check():
    errors = []
    blocks = read_list(errors)
    for sub, block in blocks.items():
        listed, present = block["files"], files(VENDOR / sub)
        for p in sorted(present - listed.keys()):
            errors.append(f"vendor/{p}: present, not pinned")
        for p in sorted(listed.keys() - present):
            errors.append(f"vendor/{p}: pinned, gone")
        for p in sorted(listed.keys() & present):
            if digest(VENDOR / p) != listed[p]:
                errors.append(f"vendor/{p}: differs from its pin at {block['head'][1]}")
    for e in errors:
        print(e, file=sys.stderr)
    total = sum(len(b["files"]) for b in blocks.values())
    print(f"vendor digests: {len(blocks)} sources, {total} files, {len(errors)} problems")
    return 1 if errors else 0


def show():
    errors = []
    blocks = read_list(errors)
    for sub, block in blocks.items():
        print(f"# source {sub} {' '.join(block['head'])}")
        for p in sorted(files(VENDOR / sub)):
            print(f"{digest(VENDOR / p)}  {p}")
    return 1 if errors else 0


def against(upstream, sub):
    ours, theirs = files(VENDOR / sub), set(files_in(Path(upstream), sub))
    bad = sorted(ours ^ theirs)
    bad += [p for p in sorted(ours & theirs) if digest(VENDOR / p) != digest(Path(upstream) / p)]
    for p in bad:
        print(f"{p}: differs from {upstream}", file=sys.stderr)
    print(f"vendor/{sub} against {upstream}: {len(ours)} files, {len(bad)} differ")
    return 1 if bad else 0


def files_in(base, sub):
    return [p.relative_to(base).as_posix() for p in (base / sub).rglob("*") if p.is_file()]


def main(argv):
    if argv[1:] == ["--print"]:
        return show()
    if len(argv) == 4 and argv[1] == "--against":
        return against(argv[2], argv[3])
    if len(argv) == 1:
        return check()
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
