# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""contracts/deploy/deploy.py, against nodes on 127.0.0.1 only.

Against a scripted JSON-RPC node that answers as a node of a public chain
does: without --mainnet nothing is sent; --mainnet on another chain than
chain id 1 is refused; a keystore without --mainnet is refused; and with
--mainnet, a keystore and every check passed, nothing is sent unless the
phrase is typed at a terminal, and nothing when another phrase is typed.

Against a local anvil (skipped where anvil is not installed): a rehearsal
that stopped after three contracts is finished by the same command, the
finished deployment passes --verify and fails it once a code is changed,
the gas is the measured gas of gas.json, and the --mainnet path, with a
keystore and the typed phrase, deploys on an anvil that carries chain id 1."""

import argparse
import http.server
import json
import os
import pty
import shutil
import subprocess
import sys
import threading

import pytest
from eth_account import Account

from conftest import HERE

DEPLOY = os.path.join(HERE, "..", "deploy")
SCRIPT = os.path.join(DEPLOY, "deploy.py")
sys.path.insert(0, DEPLOY)
import live  # noqa: E402
from deploy import deploy_one, expected, planner, save, state  # noqa: E402  (contracts/deploy)
import chain as devnet_chain  # noqa: E402  (contracts/devnet, on the path by live)

KEY = "0x" + "11" * 32


class Scripted(http.server.BaseHTTPRequestHandler):
    """A node of a public chain, as far as the script can tell: no anvil
    method, an unused deployer, the EntryPoint in place."""

    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        m, srv = req["method"], self.server
        srv.seen.append(m)
        answers = {"eth_chainId": hex(srv.chain_id), "eth_getTransactionCount": "0x0", "eth_blockNumber": "0x10",
                   "eth_getBalance": hex(10**21), "eth_maxPriorityFeePerGas": hex(10**7),
                   "eth_getBlockByNumber": {"baseFeePerGas": hex(77 * 10**6)}}
        out = {"jsonrpc": "2.0", "id": req["id"]}
        if m == "eth_getCode":
            is_ep = req["params"][0].lower() == planner.ENTRY_POINT.lower()
            out["result"] = open(planner.ENTRY_POINT_CODE).read().strip() if is_ep else "0x"
        elif m in answers:
            out["result"] = answers[m]
        else:
            out["error"] = {"code": -32601, "message": "the method does not exist"}
        body = json.dumps(out).encode()
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *a):
        pass


@pytest.fixture
def public(request):
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Scripted)
    srv.chain_id, srv.seen = getattr(request, "param", 1), []
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    yield srv, f"http://127.0.0.1:{srv.server_address[1]}"
    srv.shutdown()


@pytest.fixture(scope="module")
def keystore(tmp_path_factory):
    path = tmp_path_factory.mktemp("keys") / "deployer.json"
    path.write_text(json.dumps(Account.encrypt(KEY, "a password", kdf="pbkdf2", iterations=1000)))
    return str(path)


def script(*args, stdin=""):
    r = subprocess.run([sys.executable, SCRIPT, *args], input=stdin, capture_output=True, text=True)
    return r.returncode, r.stdout + r.stderr


def typed(args, answers):
    """Runs the script on a terminal of its own and types `answers`, each
    when its prompt appears; the exit code and what the terminal showed."""
    master, slave = pty.openpty()
    proc = subprocess.Popen([sys.executable, SCRIPT, *args], stdin=slave, stdout=slave, stderr=slave,
                            start_new_session=True)
    os.close(slave)
    out, todo = b"", list(answers)
    while True:
        try:
            chunk = os.read(master, 4096)
        except OSError:
            break
        if not chunk:
            break
        out += chunk
        if todo and todo[0][0].encode() in out:
            os.write(master, todo.pop(0)[1].encode() + b"\n")
    os.close(master)
    return proc.wait(), out.decode(errors="replace")


def sends(srv):
    return [m for m in srv.seen if "send" in m.lower() or m.startswith("anvil_impersonate")]


def test_nothing_is_sent_to_a_public_chain_without_mainnet(public, keystore, tmp_path):
    srv, url = public
    st = str(tmp_path / "d.json")
    code, out = script("--rpc", url, "--deployer", "0x" + "d0" * 20, "--state", st)
    assert code == 1 and "not a local anvil" in out
    code, out = script("--rpc", url, "--keystore", keystore, "--state", st)
    assert code == 1 and "not a local anvil" in out
    assert not sends(srv) and not os.path.exists(st)


@pytest.mark.parametrize("public", [11155111, 17000, 8453], indirect=True)
def test_mainnet_is_chain_id_1_only(public, keystore, tmp_path):
    srv, url = public
    code, out = script("--rpc", url, "--mainnet", "--keystore", keystore,
                       "--max-fee-gwei", "1", "--state", str(tmp_path / "d.json"))
    assert code == 1 and "not Ethereum mainnet" in out and not sends(srv)


def test_mainnet_needs_a_fee_cap_and_a_keystore(public, tmp_path):
    srv, url = public
    st = ["--state", str(tmp_path / "d.json"), "--rpc", url, "--mainnet"]
    code, out = script(*st, "--deployer", "0x" + "d0" * 20)
    assert code == 1 and "--max-fee-gwei" in out
    code, out = script(*st, "--deployer", "0x" + "d0" * 20, "--max-fee-gwei", "1")
    assert code == 1 and "needs --keystore" in out and not sends(srv)


def test_mainnet_sends_nothing_until_the_phrase_is_typed_at_a_terminal(public, keystore, tmp_path):
    srv, url = public
    args = ["--rpc", url, "--mainnet", "--keystore", keystore, "--max-fee-gwei", "1",
            "--state", str(tmp_path / "d.json")]
    code, out = script(*args, stdin="a password\ndeploy\n")
    assert code == 1 and "ETHEREUM MAINNET" in out and "typed at a terminal" in out
    assert not sends(srv)
    code, out = typed(args, [("password of", "a password"), ("Type exactly", "yes")])
    assert code == 1 and "is not the confirmation" in out
    assert "base fee 0.077 gwei, priority fee 0.01 gwei" in out
    assert "eth_getCode" in srv.seen and not sends(srv) and not os.path.exists(tmp_path / "d.json")


needs_anvil = pytest.mark.skipif(not shutil.which("anvil"), reason="anvil is not installed")


@pytest.fixture
def anvil(request):
    c = devnet_chain.spawn(chain_id=getattr(request, "param", None))
    c.rpc("anvil_setCode", planner.ENTRY_POINT, open(planner.ENTRY_POINT_CODE).read().strip())
    yield c
    c.stop()


@needs_anvil
def test_a_rehearsal_that_stopped_is_finished_and_verified(anvil, tmp_path):
    who, st = "0x" + "d0" * 19 + "01", str(tmp_path / "d.json")
    anvil.rpc("anvil_setBalance", who, hex(3 * 10**18))
    args = argparse.Namespace(state=st, verify=False, replace=False, accept_gas=False,
                              write_gas=False)
    node = live.Node(anvil.url)
    signer = live.Impersonated(node, who)
    s = state(args, node, who)
    p = planner.plan(s)
    save(st, s)
    for tx in p["transactions"][:3]:
        deploy_one(node, signer, s, p, tx, args)
    base = ["--rpc", anvil.url, "--state", st]
    code, out = script(*base, "--deployer", who)
    assert code == 0, out
    assert out.count("  have ") == 3 and "have     T2Fri" in out and "DEPLOYED AND CHECKED" in out
    done = json.load(open(st))
    assert done["pool"] == p["pool"] and len(done["sent"]) == 21
    assert {k: v["gas"] for k, v in done["sent"].items()} == expected()
    code, out = script(*base, "--verify")
    assert code == 0 and "20 codes equal the plan" in out, out
    # Anyone may use the pool between two checks: a later check holds the
    # code and the pins, not a count of 0.
    anvil.rpc("anvil_setStorageAt", p["pool"], "0x" + "00" * 31 + "01", "0x" + "00" * 31 + "01")
    code, out = script(*base, "--verify")
    assert code == 0 and "20 codes equal the plan" in out, out
    # The state as contracts/deploy/mainnet.json holds it: no "pool" key,
    # only the deployer, its nonce and the last block (NS-06).
    bare = str(tmp_path / "bare.json")
    json.dump({k: v for k, v in json.load(open(st)).items() if k != "pool"}, open(bare, "w"))
    code, out = script("--rpc", anvil.url, "--state", bare, "--verify")
    assert code == 0 and "20 codes equal the plan" in out, out
    code, out = script(*base, "--deployer", "0x" + "ab" * 20)
    assert code == 1 and "another deployment" in out
    part = p["contracts"]["T2Fri"]["address"]
    anvil.rpc("anvil_setCode", part, "0x" + (anvil.code(part) + b"\0").hex())
    assert script(*base, "--verify")[0] == 1
    code, out = script(*base, "--deployer", who)
    assert code == 1 and "is not the planned code" in out


@needs_anvil
def test_a_keystore_is_refused_in_a_rehearsal(anvil, keystore, tmp_path):
    code, out = script("--rpc", anvil.url, "--keystore", keystore,
                       "--state", str(tmp_path / "d.json"))
    assert code == 1 and "a keystore signs with --mainnet only" in out
    code, out = script("--rpc", anvil.url, "--mainnet", "--keystore", keystore,
                       "--max-fee-gwei", "3", "--state", str(tmp_path / "d.json"))
    assert code == 1 and "not Ethereum mainnet" in out


@needs_anvil
@pytest.mark.parametrize("anvil", [1], indirect=True)
def test_the_mainnet_path_deploys_after_the_typed_phrase(anvil, keystore, tmp_path):
    who, st = Account.from_key(KEY).address, str(tmp_path / "d.json")
    anvil.rpc("anvil_setBalance", who, hex(3 * 10**18))
    pool = planner.address_at(who, 19)
    args = ["--rpc", anvil.url, "--mainnet", "--keystore", keystore,
            "--max-fee-gwei", "3", "--state", st]
    code, out = typed(args, [("password of", "a password"), ("Type exactly", f"deploy {pool.lower()}")])
    assert code == 1 and "is not the confirmation" in out and anvil.rpc("eth_getTransactionCount", who, "latest") == "0x0"
    code, out = typed(args, [("password of", "a password"), ("Type exactly", f"deploy {pool}")])
    assert code == 0 and "rehearsing --mainnet" in out and f"the pool is {pool}" in out, out
    assert anvil.rpc("eth_getTransactionCount", who, "latest") == hex(21)
    assert script("--rpc", anvil.url, "--state", st, "--verify")[0] == 0
