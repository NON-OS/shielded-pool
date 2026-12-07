# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The T1 entry
@notice A thin verify in front of the Yul verifier
        (contracts/verifier/yul/src/T1VerifierYul.sol, built by
        contracts/verifier/yul/build.py). It is constructed only on a
        verifier whose code, and the code of its 15 parts, is the output of the pinned solc
        for the sources of this tree, so a contract that answers true to
        anything cannot stand in for any of them. Contract code cannot change
        once deployed, and none of these contracts can self-destruct; the
        check is made once. Nothing here holds or changes state.
"""

# The runtime code hash of each part, in the order of the verifier:
#    0 T1Replay
#    1 T1Merkle
#    2 T1Deep
#    3 T1Fri
#    4 T1Periodic
#    5 T1Lane0
#    6 T1Lane1
#    7 T1Transitions
#    8 T1Rules1
#    9 T1Rules2
#   10 T1Rules3
#   11 T1Rules4
#   12 T1Inverses1
#   13 T1Inverses2
#   14 T1Rest
PART_HASH: constant(bytes32[15]) = [
    0x4747ab18e7d496a0d48895da68b3a240f3842b2f33c48d9b0f384240e5cd5d9e,
    0x4f9e6f52f4ad0d39499f96877d7b273498e7f20e4d7a6cfeb2d0dff97191f6f5,
    0x4747ab18e7d496a0d48895da68b3a240f3842b2f33c48d9b0f384240e5cd5d9e,
    0x7f4f0a2c50f805e9cb8b4d3be535045cb528311ea2ddfc3f7ec846e52e6912e4,
    0x95f48d9125c64bbc230e415e9848532246c5d8417a42a7ff9eb8537a3a977c5e,
    0x8ecd48dce0d372f4e18c2147f1f60094cd5ddd270555b392ca0b327f26cebeb3,
    0x1acaa8497f129614f11ffee37f9593dca7d15289980e08ddbdbd2336336bfcd7,
    0x1df09f8b634da9c9520065d931140845aa9825ef1e8c4f79ad57246b12e920eb,
    0x56fac6cca6f129f5f35a6c384e7407509a228195e70cc293879b2e08d625120a,
    0x9b1d4fd0ebbe877e663489a97d14765bec403d42234bdce58d8f837d88345273,
    0x03381536723ade6b2ef7c57a9dd6f63582a373ab511720f92a88429ba67cf579,
    0xce6fd650296a7f8bb858a83cd4c2237ecfc218c6afb143eaddd0cb3f56efc221,
    0x70bb2afe28ef639d63719994313be63178b8496ab27a82ab0a6bf934a0adc4e4,
    0x52054eb843133388487811dd91e79ab3e70a24fdba8bf20400cb8f3105687f6b,
    0x8089c4df615213056306b9db3c106b861fccd4946a5cc7901670c9de10190aa0,
]
# The runtime code hash of the verifier with its 15 part addresses zeroed.
VERIFIER_HASH: constant(bytes32) = 0x565696fd7ec19c74bf2ac0851f50da00c16e688a2ee70fea89ff95ba7600a3f1
SIZE: constant(uint256) = 6212

interface Yul:
    def verify(proof: Bytes[70000], words: uint256[80]) -> bool: view

VERIFIER: public(immutable(address))


@deploy
def __init__(verifier: address, parts: address[15]):
    for i: uint256 in range(15):
        assert parts[i].codehash == PART_HASH[i], "part code"
    assert verifier.codesize == SIZE, "verifier size"
    code: Bytes[SIZE] = slice(verifier.code, 0, SIZE)
    assert extract32(code, 168) == convert(parts[0], bytes32), "part 0"
    assert extract32(code, 205) == convert(parts[1], bytes32), "part 1"
    assert extract32(code, 247) == convert(parts[2], bytes32), "part 2"
    assert extract32(code, 289) == convert(parts[3], bytes32), "part 3"
    assert extract32(code, 331) == convert(parts[4], bytes32), "part 4"
    assert extract32(code, 373) == convert(parts[5], bytes32), "part 5"
    assert extract32(code, 415) == convert(parts[6], bytes32), "part 6"
    assert extract32(code, 457) == convert(parts[7], bytes32), "part 7"
    assert extract32(code, 499) == convert(parts[8], bytes32), "part 8"
    assert extract32(code, 540) == convert(parts[9], bytes32), "part 9"
    assert extract32(code, 581) == convert(parts[10], bytes32), "part 10"
    assert extract32(code, 622) == convert(parts[11], bytes32), "part 11"
    assert extract32(code, 663) == convert(parts[12], bytes32), "part 12"
    assert extract32(code, 706) == convert(parts[13], bytes32), "part 13"
    assert extract32(code, 749) == convert(parts[14], bytes32), "part 14"
    assert keccak256(concat(slice(code, 0, 168), empty(bytes32), slice(code, 200, 5), empty(bytes32), slice(code, 237, 10), empty(bytes32), slice(code, 279, 10), empty(bytes32), slice(code, 321, 10), empty(bytes32), slice(code, 363, 10), empty(bytes32), slice(code, 405, 10), empty(bytes32), slice(code, 447, 10), empty(bytes32), slice(code, 489, 10), empty(bytes32), slice(code, 531, 9), empty(bytes32), slice(code, 572, 9), empty(bytes32), slice(code, 613, 9), empty(bytes32), slice(code, 654, 9), empty(bytes32), slice(code, 695, 11), empty(bytes32), slice(code, 738, 11), empty(bytes32), slice(code, 781, 5431))) == VERIFIER_HASH, "verifier code"
    VERIFIER = verifier


@external
@view
def verify(proof: Bytes[70000], words: uint256[80]) -> bool:
    """
    @notice Whether `proof` is a valid T1 transfer proof of `words`.
    @param proof The format 8 proof.
    @param words The 80 public words of the statement.
    @return The answer of the Yul verifier: true only for the word 1; a return
            that is not a 32-byte boolean reverts.
    @dev An interface call, so GAS is read directly before the STATICCALL,
         as ERC-7562 requires of validation code.
    """
    return staticcall Yul(VERIFIER).verify(proof, words)
