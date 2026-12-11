# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The tokens of the devnet.

On a fresh chain: four test tokens deployed here, of 6 decimals, of 18, one
of 6 that returns nothing from `transfer` and `transferFrom` (as USDT does)
and one with an EIP-2612 permit and no `decimals()`. On a fork of mainnet:
the real USDC, DAI, USDT and WETH at their mainnet addresses, with USDC as
the permit token. An account is given a token balance on the local node
only: by `mint` on a test token, by `deposit` on WETH, and for the others by
writing its balance slot, found by trying slots until `balanceOf` reads the
value written."""

import os

from eth_abi import encode
from eth_utils import keccak

from chain import Surprise, calldata

HERE = os.path.dirname(os.path.abspath(__file__))
HARNESS = os.path.join(HERE, "..", "test", "harness")
ETH = "0x" + "00" * 20
MAINNET = {"six": ("USDC", "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48", 6),
           "eighteen": ("DAI", "0x6B175474E89094C44Da98b954EedeAC495271d0F", 18),
           "mute": ("USDT", "0xdAC17F958D2ee523a2206206994597C13D831ec7", 6),
           "wrapped": ("WETH", "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2", 18)}
PERMIT_TYPE = keccak(b"Permit(address owner,address spender,uint256 value,uint256 nonce,uint256 deadline)")


class Token:
    def __init__(self, chain, name, address, decimals, local):
        self.chain, self.name, self.address, self.decimals, self.local = chain, name, address, decimals, local
        # The figure the pool stores on first use (contracts/src/scale.vy).
        self.unit = 10**9 if decimals is None else 10**(decimals - 9) if decimals >= 12 else 10**3

    def balance(self, who):
        return self.chain.read(self.address, "balanceOf(address)", [who])

    def give(self, acct, amount):
        """Gives `acct` at least `amount` on the local node."""
        if self.local:
            self.chain.send(f"mint {self.name}", acct, self.address, calldata("mint(address,uint256)", [acct.address, amount]))
        elif self.name == "WETH":
            self.chain.send("wrap ETH as WETH", acct, self.address, calldata("deposit()"), amount)
        else:
            self.write_balance(acct.address, amount)
        if self.balance(acct.address) < amount:
            raise Surprise(f"{acct.address} was not given {amount} {self.name}")

    def write_balance(self, who, amount):
        value = "0x" + amount.to_bytes(32, "big").hex()
        for slot in range(64):
            for key in (encode(["address", "uint256"], [who, slot]), encode(["uint256", "address"], [slot, who])):
                at = "0x" + keccak(key).hex()
                old = self.chain.rpc("eth_getStorageAt", self.address, at, "latest")
                self.chain.rpc("anvil_setStorageAt", self.address, at, value)
                if self.balance(who) == amount:
                    return
                self.chain.rpc("anvil_setStorageAt", self.address, at, old)
        raise Surprise(f"no balance slot found for {self.name}")

    def approve(self, acct, spender, amount):
        self.chain.send(f"approve {self.name}", acct, self.address, calldata("approve(address,uint256)", [spender, amount]))

    def permit(self, acct, spender, amount, deadline):
        """An EIP-2612 permit of `acct` for `spender`, as the tuple the pool takes."""
        domain = self.chain.read(self.address, "DOMAIN_SEPARATOR()", out=["bytes32"])
        nonce = self.chain.read(self.address, "nonces(address)", [acct.address])
        body = keccak(encode(["bytes32", "address", "address", "uint256", "uint256", "uint256"],
                             [PERMIT_TYPE, acct.address, spender, amount, nonce, deadline]))
        sig = acct.unsafe_sign_hash(keccak(b"\x19\x01" + domain + body))
        return (deadline, sig.v, sig.r.to_bytes(32, "big"), sig.s.to_bytes(32, "big"))


def compiled(path, args=b""):
    import plan as planner
    return planner.compiled(path, "bytecode") + args


def tokens(chain, deployer):
    """The tokens by role: six, eighteen, mute, permit, and wrapped on a fork."""
    if chain.fork:
        out = {role: Token(chain, name, at, d, False) for role, (name, at, d) in MAINNET.items()}
        for t in out.values():
            if not chain.code(t.address) or chain.read(t.address, "decimals()") != t.decimals:
                raise Surprise(f"{t.name} is not at {t.address} on the forked chain")
        out["permit"] = out["six"]
        return out
    made = {}
    for role, name, source, d, args in (("six", "T6", "decimals_token.vy", 6, encode(["uint256"], [6])),
                                        ("eighteen", "T18", "decimals_token.vy", 18, encode(["uint256"], [18])),
                                        ("mute", "MUTE", "mute_token.vy", 6, b""),
                                        ("permit", "PERMIT", "permit_token.vy", None, b"")):
        at = chain.deploy(f"deploy the test token {name}", deployer, compiled(os.path.join(HARNESS, source), args))
        made[role] = Token(chain, name, at, d, True)
    return made
