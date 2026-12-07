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
    0x03c4e3d763614c222d55571b52e32926133204526c71a466fa659530caf6ca4e,
    0x4f9e6f52f4ad0d39499f96877d7b273498e7f20e4d7a6cfeb2d0dff97191f6f5,
    0x03c4e3d763614c222d55571b52e32926133204526c71a466fa659530caf6ca4e,
    0x7f4f0a2c50f805e9cb8b4d3be535045cb528311ea2ddfc3f7ec846e52e6912e4,
    0x95f48d9125c64bbc230e415e9848532246c5d8417a42a7ff9eb8537a3a977c5e,
    0x8ecd48dce0d372f4e18c2147f1f60094cd5ddd270555b392ca0b327f26cebeb3,
    0x1acaa8497f129614f11ffee37f9593dca7d15289980e08ddbdbd2336336bfcd7,
    0x1df09f8b634da9c9520065d931140845aa9825ef1e8c4f79ad57246b12e920eb,
    0x6e502ed2793f8429cc36b9497933e8bb771f60a037d2e23fa702a5f1ad44220b,
    0x2869f91a5493f2595c389d55e4e5db00b8e89b5d382fc23eb83eae9d1a96e893,
    0x5d81dbb6fe3f62458b2c2c06500c5eeb00864ba24b9aa0c2b549758ea98c7674,
    0x5fa212890ae2f560ad0d022e779610b982c1f969fb50632863ce8ac015dde32a,
    0xd41e89fdb671b1ca21617fd4c57b25633f027d25e6eb9cec3257e6b7bb97e826,
    0x91ae0db0a623762cb43d235cb8dd94e457cebd413d53b991e23630d879b8293e,
    0xd162bfa4de30a47f3e5bf41e94d1cccea64b9530a19d4092bd2b0c778835675e,
]
# The runtime code hash of the verifier with its 15 part addresses zeroed.
VERIFIER_HASH: constant(bytes32) = 0x7bc1169ab193d47ec3a60874d03fc7dc7597c3b6c4e019118d143e4c7cb4e9f0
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
