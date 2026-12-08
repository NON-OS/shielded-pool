# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
"""
@title The T1 transfer verifier
@notice Verifies a compact transfer proof at the T1 set (spec/t1) for its
        public words, as stark8/src/stark/verify.rs does: the transcript, the
        five trees' multiproofs, DEEP and FRI per query, and the composition
        identity at z, H(z) = sum_j C_j(z) z^(stride j). The parts are
        separate contracts for the size limit; their addresses are fixed at
        deployment, and nothing here holds or changes state.
"""

import f3
import t1_consts as C

P: constant(uint256) = 18446744069414584321
M: constant(uint256) = 18446744073709551615
STRIDE: constant(uint256) = C.STRIDE


# The shape's sizes (t1_consts): the head, the offsets t1_merkle returns
# (each query's leaf per tree, then each tree's first), each region handed
# to a part (a tree's leaves and 8 bytes more), the last layer's bytes.
HEAD: constant(uint256) = C.AT_OPENINGS
TREES: constant(uint256) = 2 + C.FOLDS
FIRST: constant(uint256) = C.QUERIES * TREES
OFFS: constant(uint256) = FIRST + TREES
TRACE_R: constant(uint256) = C.QUERIES * (16 + 8 * C.WIDTH) + 8
COMP_R: constant(uint256) = C.QUERIES * (40 + 24 * C.CHUNKS) + 8
FRI_R: constant(uint256) = C.QUERIES * 208 + 8
LAST_R: constant(uint256) = 24 * C.LAST + 8


interface Replay:
    def replay(proof: Bytes[HEAD], words: uint256[C.WORDS]) -> (uint256[3], uint256[3], uint256[3 * C.GAMMAS], uint256[3 * C.FOLDS], uint256[C.QUERIES]): view
interface Merkle:
    def check(proof: Bytes[70000], pos: uint256[C.QUERIES]) -> uint256[OFFS]: view
interface Rows:
    def rows(trace: Bytes[TRACE_R], comp: Bytes[COMP_R], offs: uint256[OFFS], gammas: uint256[3 * C.GAMMAS]) -> uint256[9 * C.QUERIES]: view
interface Deep:
    def deep(proof: Bytes[HEAD], pos: uint256[C.QUERIES], z: uint256[3], gammas: uint256[3 * C.GAMMAS], rows: uint256[9 * C.QUERIES]) -> (uint256[3 * C.QUERIES], uint256[153], uint256[153]): view
interface Fri:
    def fri(layers: Bytes[C.FOLDS * FRI_R], offs: uint256[OFFS], pos: uint256[C.QUERIES], es: uint256[3 * C.QUERIES], betas: uint256[3 * C.FOLDS]) -> uint256[3 * C.QUERIES]: view
interface Last:
    def last(last: Bytes[LAST_R], pos: uint256[C.QUERIES], fs: uint256[3 * C.QUERIES]) -> bool: view
interface Periodic:
    def periodic(z: uint256[3]) -> uint256[42]: view
interface Lane:
    def lane(tz: uint256[153], tgz: uint256[153], per: uint256[42]) -> uint256[24]: view
interface Transitions:
    def transitions(lane0: uint256[24], lane1: uint256[24], per: uint256[42], tz: uint256[153], tgz: uint256[153], alpha: uint256[3]) -> (uint256[3], uint256[3]): view
interface Part:
    def part(tz: uint256[153], tgz: uint256[153], words: uint256[C.WORDS], alpha: uint256[3], pw0: uint256[3], sets0: uint256[3 * C.SETS]) -> (uint256[3 * C.SETS], uint256[3]): view
interface Inverses1:
    def inverses(z: uint256[3]) -> uint256[C.INV1]: view
interface Inverses2:
    def inverses(z: uint256[3]) -> uint256[C.INV2]: view
interface Rest:
    def rest(z: uint256[3], tz: uint256[153], acc: uint256[3], sets: uint256[3 * C.SETS], pw: uint256[3], inv1: uint256[C.INV1], inv2: uint256[C.INV2]) -> uint256[3]: view


# replay, merkle, rows, deep, fri, last, periodic, two lanes, transitions,
# four rule parts, two inverse halves, rest.
PARTS: public(immutable(address[17]))


@deploy
def __init__(parts: address[17]):
    PARTS = parts


@external
@view
def verify(proof: Bytes[70000], words: uint256[C.WORDS]) -> bool:
    alpha: uint256[3] = empty(uint256[3])
    z: uint256[3] = empty(uint256[3])
    gammas: uint256[3 * C.GAMMAS] = empty(uint256[3 * C.GAMMAS])
    betas: uint256[3 * C.FOLDS] = empty(uint256[3 * C.FOLDS])
    pos: uint256[C.QUERIES] = empty(uint256[C.QUERIES])
    # Each part gets the region it reads: the head, the trace and
    # composition leaves, the FRI leaves, the last layer; a read past a
    # region's last leaf stays within the proof, its multiproof following.
    assert len(proof) > HEAD, "length"
    head: Bytes[HEAD] = slice(proof, 0, HEAD)
    alpha, z, gammas, betas, pos = staticcall Replay(PARTS[0]).replay(head, words)
    offs: uint256[OFFS] = staticcall Merkle(PARTS[1]).check(proof, pos)
    rows: uint256[9 * C.QUERIES] = staticcall Rows(PARTS[2]).rows(slice(proof, offs[FIRST], TRACE_R), slice(proof, offs[FIRST + 1], COMP_R), offs, gammas)
    es: uint256[3 * C.QUERIES] = empty(uint256[3 * C.QUERIES])
    tz: uint256[153] = empty(uint256[153])
    tgz: uint256[153] = empty(uint256[153])
    es, tz, tgz = staticcall Deep(PARTS[3]).deep(head, pos, z, gammas, rows)
    # Two FRI layers: the concatenation's type is two regions, so a set with
    # another count does not compile.
    layers: Bytes[C.FOLDS * FRI_R] = concat(slice(proof, offs[FIRST + 2], FRI_R), slice(proof, offs[FIRST + 3], FRI_R))
    fs: uint256[3 * C.QUERIES] = staticcall Fri(PARTS[4]).fri(layers, offs, pos, es, betas)
    assert staticcall Last(PARTS[5]).last(slice(proof, C.AT_LAST, LAST_R), pos, fs), "last"
    # The composition identity at z.
    per: uint256[42] = staticcall Periodic(PARTS[6]).periodic(z)
    acc: uint256[3] = empty(uint256[3])
    pw: uint256[3] = empty(uint256[3])
    acc, pw = staticcall Transitions(PARTS[9]).transitions(staticcall Lane(PARTS[7]).lane(tz, tgz, per), staticcall Lane(PARTS[8]).lane(tz, tgz, per), per, tz, tgz, alpha)
    sets: uint256[3 * C.SETS] = empty(uint256[3 * C.SETS])
    for k: uint256 in range(4):
        sets, pw = staticcall Part(PARTS[10 + k]).part(tz, tgz, words, alpha, pw, sets)
    hz: uint256[3] = staticcall Rest(PARTS[16]).rest(z, tz, acc, sets, pw, staticcall Inverses1(PARTS[14]).inverses(z), staticcall Inverses2(PARTS[15]).inverses(z))
    # sum_j C_j(z) (z^stride)^j, by Horner from the last chunk.
    zs: uint256[3] = [1, 0, 0]
    for b: uint256 in range(12):
        zs[0], zs[1], zs[2] = f3.mul3(zs[0], zs[1], zs[2], zs[0], zs[1], zs[2])
        if (STRIDE >> (11 - b)) & 1 == 1:
            zs[0], zs[1], zs[2] = f3.mul3(zs[0], zs[1], zs[2], z[0], z[1], z[2])
    c: uint256[3] = empty(uint256[3])
    for j: uint256 in range(C.CHUNKS):
        t: uint256 = convert(extract32(proof, C.AT_COMP_Z + 24 * (C.CHUNKS - 1 - j)), uint256)
        c[0], c[1], c[2] = f3.mul3(c[0], c[1], c[2], zs[0], zs[1], zs[2])
        c = [(c[0] + (t >> 192)) % P, (c[1] + ((t >> 128) & M)) % P, (c[2] + ((t >> 64) & M)) % P]
    assert c[0] == hz[0] and c[1] == hz[1] and c[2] == hz[2], "out of domain"
    return True
