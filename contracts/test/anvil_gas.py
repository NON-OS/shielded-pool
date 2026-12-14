# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The gas figures of docs/gas.md against real transactions on anvil (Osaka).

For the real transfer, first writes and steady state, and the real
withdrawal by handleOps: the state titanoboa built for the call (every
account and slot written since start, as it is just before the call) is set
on a fresh anvil chain, and the same calldata is sent there as a transaction
from the same sender. The gas anvil charges must equal the figure of
as_tx.py: 21,000, the calldata, the execution and the refund (EIP-3529), or
the EIP-7623 floor. Any difference fails.

    python3 anvil_gas.py [--anvil PATH]

Run from contracts/test. Nothing leaves the machine: anvil listens on
127.0.0.1 and forks nothing."""

import argparse
import json
import os
import subprocess
import sys
import time
import urllib.request

import conftest  # noqa: F401  (search paths and as_tx.py)
import boa
from eth.vm.state import BaseState

TOUCHED = {}
GAS = 16_000_000  # under the Osaka cap of 2^24 a transaction (EIP-7825)
PORT = 8547


def _touch(name):
    real = getattr(BaseState, name)

    def hooked(self, address, *args, **kw):
        slots = TOUCHED.setdefault(bytes(address), set())
        if name == "set_storage":
            slots.add(kw["slot"] if "slot" in kw else args[0])
        return real(self, address, *args, **kw)
    setattr(BaseState, name, hooked)


for _name in ("set_storage", "set_code", "set_balance", "set_nonce"):
    _touch(_name)

import kit as K  # noqa: E402
import verifiers  # noqa: E402
from test_account import BENEFICIARY, BUNDLER, OP, operation  # noqa: E402
from test_account_real import REAL, REAL_CGL, REAL_FEE, REAL_PVG, REAL_VGL  # noqa: E402
from test_gas import tx_gas  # noqa: E402
from test_verifier import FIX, load_fixture, place, record  # noqa: E402
from eth_abi import encode  # noqa: E402
from eth_hash.auto import keccak  # noqa: E402


def transfer(steady):
    fx, proof = load_fixture(FIX)
    boa.env.evm.patch.chain_id = fx["chain_id"]
    pool, _ = K.deploy(verifier=verifiers.yul(), override_address="0x" + fx["pool"])
    place(pool, fx)
    boa.env.set_balance(boa.env.eoa, 10**24)
    boa.env.set_balance(pool.address, 10**18)
    if steady:
        at = (fx["count"] + 1) % 8192
        boa.env.set_storage(pool.address, int.from_bytes(keccak(bytes(32) + at.to_bytes(32, "big")), "big"), 1)
    for p in fx["pays"]:
        pool.pay(K.EMPTY, p["units"], p["t"], os.urandom(1186), value=K.base(p["units"]))
    # Relay and tip go only to the caller: the relayer that is paid sends it.
    payee, idx = "0x" + fx["payee"], list(range(len(fx["pays"])))
    boa.env.set_balance(payee, 10**18)
    data = pool.settle.prepare_calldata(record(fx), K.call(proof, fx["words"]), payee, idx)
    return fx["chain_id"], payee, pool.address, data


def withdrawal():
    fx, proof = load_fixture(REAL)
    boa.env.evm.patch.chain_id = fx["chain_id"]
    pool, _ = K.deploy(verifier=verifiers.yul(), override_address="0x" + fx["pool"])
    place(pool, fx)
    boa.env.set_balance(pool.address, 10**18)
    boa.env.set_balance(BUNDLER, 10**20)
    op = operation(pool.address, record(fx), K.call(proof, fx["words"]), [],
                   vgl=REAL_VGL, cgl=REAL_CGL, pvg=REAL_PVG, fee=REAL_FEE)
    data = keccak(f"handleOps({OP}[],address)".encode())[:4] + encode([f"{OP}[]", "address"], [[op], BENEFICIARY])
    return fx["chain_id"], BUNDLER, K.ENTRY_POINT, data


def snapshot():
    """Every touched account as it is now, precompiles aside."""
    st = boa.env.evm.vm.state
    out = {}
    for a, slots in TOUCHED.items():
        if int.from_bytes(a, "big") <= 0x11:
            continue
        out["0x" + a.hex()] = {"code": st.get_code(a), "balance": st.get_balance(a), "nonce": st.get_nonce(a),
                               "storage": {s: st.get_storage(a, s) for s in slots}}
    return out


def rpc(method, *params):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": list(params)}).encode()
    req = urllib.request.Request(f"http://127.0.0.1:{PORT}", body, {"Content-Type": "application/json"})
    reply = json.load(urllib.request.urlopen(req, timeout=120))
    if "error" in reply:
        raise RuntimeError(f"{method}: {reply['error']}")
    return reply["result"]


def on_anvil(anvil, chain, state, sender, to, data):
    node = subprocess.Popen([anvil, "--port", str(PORT), "--silent", "--hardfork", "osaka", "--chain-id", str(chain),
                             "--gas-limit", str(2 * GAS)],
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        for _ in range(100):
            try:
                rpc("eth_chainId")
                break
            except OSError:
                time.sleep(0.1)
        for a, acc in state.items():
            rpc("anvil_setCode", a, "0x" + acc["code"].hex())
            rpc("anvil_setBalance", a, hex(acc["balance"]))
            rpc("anvil_setNonce", a, hex(acc["nonce"]))
            for s, v in acc["storage"].items():
                rpc("anvil_setStorageAt", a, "0x" + s.to_bytes(32, "big").hex(), "0x" + v.to_bytes(32, "big").hex())
        who = str(sender).lower()
        rpc("anvil_impersonateAccount", who)
        # Anvil sets the fee: the price changes what the sender pays, not the gas used.
        h = rpc("eth_sendTransaction", {"from": who, "to": str(to).lower(), "data": "0x" + data.hex(),
                                        "gas": hex(GAS)})
        for _ in range(300):
            r = rpc("eth_getTransactionReceipt", h)
            if r is not None:
                return int(r["status"], 16), int(r["gasUsed"], 16)
            rpc("evm_mine")
            time.sleep(0.1)
        raise RuntimeError(f"no receipt for {h}; pending: {rpc('txpool_status')}")
    finally:
        node.terminate()
        node.wait()


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--anvil", default="anvil")
    args = a.parse_args()
    bad = 0
    for name, build in (("transfer, first writes", lambda: transfer(False)),
                        ("transfer, steady state", lambda: transfer(True)), ("withdrawal, handleOps", withdrawal)):
        saved = boa.env.evm.patch.chain_id
        with boa.env.anchor():
            chain, sender, to, data = build()
            state = snapshot()
            c = boa.env.raw_call(to, sender=sender, data=data, gas=GAS)
            assert not c.is_error, name
            want = tx_gas(data, c.get_gas_used(), c.get_gas_refund())
        boa.env.evm.patch.chain_id = saved
        status, got = on_anvil(args.anvil, chain, state, sender, to, data)
        same = status == 1 and got == want
        bad += not same
        print(f"{name}: titanoboa E {c.get_gas_used():,}, refund {c.get_gas_refund():,}, transaction {want:,}; "
              f"anvil {'accepted' if status == 1 else 'REVERTED'}, {got:,}: {'equal' if same else 'DIFFERENT'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
