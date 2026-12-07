# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
"""
@title The T1 transfer verifier's constants (generated)
@notice Written by ci/gen_vyper_t1.py from the reference: the transcript
        after its label, identity and shape; the digests it absorbs after
        the statement; the shape of spec/t1 and its head's offsets.
"""

PREFIX: constant(bytes32) = 0x942d4829c20adfae5076c38f1843257212f4401acffc75c1ef70bf15b777fa0c
PERIODIC_DIGEST: constant(bytes32) = 0xa79c920ecced3373c6505326ad64388ac6849ebb20717de96778ea72348760f2
ROWSETS_DIGEST: constant(bytes32) = 0x5df314a8ecc67b3742fcf03c1e07f0962c082daee1b90a7e4b6bff35abcae121
SHIFT_INV: constant(uint256) = 2635249152773512046
DIG: constant(uint256) = 25
WIDTH: constant(uint256) = 51
CHUNKS: constant(uint256) = 8
QUERIES: constant(uint256) = 27
LOG_L: constant(uint256) = 18
FOLDS: constant(uint256) = 2
LAST: constant(uint256) = 64
LOG_ARITY: constant(uint256) = 1
WORDS: constant(uint256) = 80
SETS: constant(uint256) = 38
RULES: constant(uint256) = 245
FEE_AT: constant(uint256) = 44
ASSET_AT: constant(uint256) = 48
QUERY_GRIND: constant(uint256) = 20
COMMIT_GRIND: constant(uint256) = 20
DEEP_GRIND: constant(uint256) = 20
GAMMAS: constant(uint256) = 60
INV1: constant(uint256) = 60
INV2: constant(uint256) = 60
STRIDE: constant(uint256) = 4068
AT_ROOTS: constant(uint256) = 5
AT_TRACE_Z: constant(uint256) = 55
AT_TRACE_GZ: constant(uint256) = 1279
AT_COMP_Z: constant(uint256) = 2503
AT_DEEP_NONCE: constant(uint256) = 2695
AT_FRI_ROOTS: constant(uint256) = 2703
AT_COMMIT_NONCES: constant(uint256) = 2753
AT_LAST: constant(uint256) = 2769
AT_QUERY_NONCE: constant(uint256) = 4305
AT_OPENINGS: constant(uint256) = 4313
