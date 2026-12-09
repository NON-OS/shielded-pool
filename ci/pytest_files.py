#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Runs every contracts/test/test_*.py in its own pytest process.

One process for the whole suite carries the state titanoboa builds for each
file into the next, and its memory only grows; one process a file starts
clean. Each file runs under an RSS cap: a file whose resident set passes it
is stopped and fails. The peak RSS of every file is printed.

Usage: python3 ci/pytest_files.py [--cap-mib N] [-- pytest arguments]
Exits 1 when a file fails or passes the cap.
"""

import os
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

TESTS = Path(__file__).resolve().parent.parent / "contracts" / "test"
CAP_MIB = 2048


def rss_mib(pid):
    try:
        for line in Path(f"/proc/{pid}/status").read_text().splitlines():
            if line.startswith("VmRSS:"):
                return int(line.split()[1]) // 1024
    except OSError:
        pass
    return 0


def run(name, cap, extra):
    cmd = [sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", name, *extra]
    start, over = time.monotonic(), False
    with tempfile.TemporaryFile() as log:
        proc = subprocess.Popen(cmd, cwd=TESTS, stdout=log, stderr=subprocess.STDOUT)
        while True:
            pid, status, usage = os.wait4(proc.pid, os.WNOHANG)
            if pid:
                break
            if not over and rss_mib(proc.pid) > cap:
                over = True
                os.kill(proc.pid, signal.SIGKILL)
            time.sleep(0.2)
        proc.returncode = os.waitstatus_to_exitcode(status)
        log.seek(0)
        out = log.read().decode(errors="replace")
    return proc.returncode, over, usage.ru_maxrss // 1024, time.monotonic() - start, out


def main(argv):
    cap, extra = CAP_MIB, []
    if "--" in argv:
        extra = argv[argv.index("--") + 1:]
        argv = argv[:argv.index("--")]
    if argv[1:3] and argv[1] == "--cap-mib":
        cap = int(argv[2])
    failed = []
    for f in sorted(TESTS.glob("test_*.py")):
        code, over, peak, secs, out = run(f.name, cap, extra)
        last = [l for l in out.splitlines() if l.strip()][-1:] or ["?"]
        print(f"{peak:>7,} MiB {secs:7.1f} s  {f.name}  {last[0].strip()}", flush=True)
        if over or code not in (0, 5):
            failed.append(f.name)
            print(out if not over else f"{f.name}: over the {cap} MiB cap, stopped", flush=True)
    print(f"pytest files: {len(failed)} failed or over {cap} MiB" + (f": {', '.join(failed)}" if failed else ""))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
