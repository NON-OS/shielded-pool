# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
"""
@title Goldilocks and its cubic extension F_p[X]/(X^3 - 2)
@notice Elements of F_p are uint256 below p; elements of F_p^3 are three of
        them, (c0, c1, c2) for c0 + c1 X + c2 X^2. Every product of two
        canonical elements is below 2^128, so a few are summed before the
        single reduction, and no step can overflow 256 bits: the arithmetic is
        unchecked, every input being canonical.
"""

P: constant(uint256) = 18446744069414584321


@internal
@pure
def mul3(a0: uint256, a1: uint256, a2: uint256, b0: uint256, b1: uint256, b2: uint256) -> (uint256, uint256, uint256):
    # Bound: inputs below p, so each product is at most (p-1)^2 < 2^128 and
    # the widest sum, a0 b0 + 2 (a1 b2 + a2 b1), at most 5 (p-1)^2 < 2^131.
    return (unsafe_add(unsafe_mul(a0, b0), unsafe_mul(2, unsafe_add(unsafe_mul(a1, b2), unsafe_mul(a2, b1)))) % P,
            unsafe_add(unsafe_add(unsafe_mul(a0, b1), unsafe_mul(a1, b0)), unsafe_mul(2, unsafe_mul(a2, b2))) % P,
            unsafe_add(unsafe_add(unsafe_mul(a0, b2), unsafe_mul(a1, b1)), unsafe_mul(a2, b0)) % P)


@internal
@pure
def add3(a0: uint256, a1: uint256, a2: uint256, b0: uint256, b1: uint256, b2: uint256) -> (uint256, uint256, uint256):
    # Bound: inputs below p, so each sum is below 2p < 2^65.
    return (unsafe_add(a0, b0) % P, unsafe_add(a1, b1) % P, unsafe_add(a2, b2) % P)


@internal
@pure
def sub3(a0: uint256, a1: uint256, a2: uint256, b0: uint256, b1: uint256, b2: uint256) -> (uint256, uint256, uint256):
    # Bound: inputs below p, so a + p - b lies in [1, 2p - 1]: no underflow.
    return (unsafe_sub(unsafe_add(a0, P), b0) % P, unsafe_sub(unsafe_add(a1, P), b1) % P, unsafe_sub(unsafe_add(a2, P), b2) % P)


@internal
@view
def pow_p(b: uint256, e: uint256) -> uint256:
    """b^e mod p by the modexp precompile, with a fixed gas stipend: three
    32-byte operands cost at most 336 gas (EIP-2565), and a constant stipend
    keeps the call clear of the GAS opcode, which ERC-7562 restricts during
    validation."""
    out: Bytes[32] = raw_call(
        0x0000000000000000000000000000000000000005,
        concat(convert(32, bytes32), convert(32, bytes32), convert(32, bytes32),
               convert(b, bytes32), convert(e, bytes32), convert(P, bytes32)),
        max_outsize=32, gas=20000, is_static_call=True)
    return convert(out, uint256)


@internal
@view
def inv3(a0: uint256, a1: uint256, a2: uint256) -> (uint256, uint256, uint256):
    """The inverse of a nonzero element: its adjugate over its norm. With
    w = 2, (a0, a1, a2) times (a0^2 - w a1 a2, w a2^2 - a0 a1, a1^2 - a0 a2)
    is the norm a0^3 + w a1^3 + w^2 a2^3 - 3 w a0 a1 a2, in F_p."""
    c0: uint256 = (a0 * a0 + 2 * (P - a1 * a2 % P)) % P
    c1: uint256 = (2 * (a2 * a2 % P) + P - a0 * a1 % P) % P
    c2: uint256 = (a1 * a1 + P - a0 * a2 % P) % P
    n: uint256 = (a0 * c0 + 2 * (a1 * c2 + a2 * c1)) % P
    ni: uint256 = self.pow_p(n, P - 2)
    return (c0 * ni % P, c1 * ni % P, c2 * ni % P)
