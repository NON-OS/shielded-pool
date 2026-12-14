# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title Base units per note unit, one figure per asset, fixed on first use
@notice A note holds a value in units below 2**61; the pool turns units
        into base units with the figure of the asset. ETH is 10**9 wei. The
        figure of a token is read once, from its `decimals()`, the first time
        the pool takes it, and stored: 10**(decimals - 9) from 12 decimals
        up, so an 18-decimal token keeps 10**9; 1,000 base units below 12.
        A USDC unit is 0.001 USDC and a WBTC unit 0.00001 WBTC.
        A token with no code, or whose `decimals()` fails or answers in
        another shape, is refused: no figure is guessed. The figure never
        changes after it is stored, whatever the token later reports, so a
        note is always worth what it was paid in.
"""

ETH_UNIT: constant(uint256) = 10**9
# The least figure, for a token of fewer than 12 decimals.
MIN_UNIT: constant(uint256) = 10**3
# Above this the figure would pass 10**27 and the base units of a note could pass 2**256.
MAX_DECIMALS: constant(uint256) = 36
DECIMALS_GAS: constant(uint256) = 30000

unit_of: public(HashMap[address, uint256])


@internal
@view
def known(asset: address) -> uint256:
    """The figure of an asset the pool already holds; refused for one it never took."""
    if asset == empty(address):
        return ETH_UNIT
    u: uint256 = self.unit_of[asset]
    assert u != 0, "asset unknown"
    return u


@internal
def fix(asset: address) -> uint256:
    """The figure of `asset`, read from the token and stored on first use."""
    if asset == empty(address):
        return ETH_UNIT
    u: uint256 = self.unit_of[asset]
    if u != 0:
        return u
    assert asset.is_contract, "asset code"
    ok: bool = False
    # Read up to 64 bytes, so an answer longer than one word is seen and refused.
    out: Bytes[64] = b""
    ok, out = raw_call(asset, method_id("decimals()"), max_outsize=64, gas=DECIMALS_GAS,
                       is_static_call=True, revert_on_failure=False)
    assert ok and len(out) == 32, "decimals"
    d: uint256 = convert(slice(out, 0, 32), uint256)
    assert d <= MAX_DECIMALS, "decimals"
    u = MIN_UNIT
    if d >= 12:
        u = pow_mod256(10, d - 9)
    self.unit_of[asset] = u
    return u
