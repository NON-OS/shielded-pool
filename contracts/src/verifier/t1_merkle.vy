# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
"""
@title The T1 transfer verifier's Merkle multiproofs
@notice Checks a compact proof's trees (trace, composition, each FRI
        layer) against their roots in the head (stark8/src/multiproof):
        per tree, each distinct opened leaf once, ascending, then the
        multiproof, walked as one queue of nodes by heap index; where a
        node's sibling is not itself queued, the next digest is that sibling. A leaf's digest is Keccak-256 of its wire bytes (salt, then
        values, big-endian), a node's of its two children's 32-byte digests,
        each cut to 25 bytes. Refuses a wrong root, a short proof, and bytes
        left over. Returns, per tree and query, the offset of the query's leaf,
        then each tree's first leaf's offset.
"""

import t1_consts as C
import t1_sort as S

MAX_PROOF: constant(uint256) = 70000
# The top 25 bytes of a word: a digest cut to 25 bytes.
CUT: constant(uint256) = ((1 << 200) - 1) << 56
IDX: constant(uint256) = (1 << 56) - 1
Q: constant(uint256) = C.QUERIES
TREES: constant(uint256) = 2 + C.FOLDS
OUT: constant(uint256) = Q * TREES + TREES
RING: constant(uint256) = 32


@external
@view
def check(proof: Bytes[MAX_PROOF], pos: uint256[Q]) -> uint256[OUT]:
    at: uint256 = C.AT_OPENINGS
    plen: uint256 = len(proof)
    # Bound: offsets below 2^17 and counts below 2^5, so no unchecked sum or
    # product here overflows.
    out: uint256[OUT] = empty(uint256[OUT])
    keys: uint256[Q] = empty(uint256[Q])
    ring: uint256[RING] = empty(uint256[RING])
    pd: uint256 = 0
    for t: uint256 in range(TREES):
        # Trace and composition at depth log_l; FRI layer l at log_l - 3 (l + 1).
        d: uint256 = C.LOG_L
        w: uint256 = 16 + 8 * C.WIDTH
        r: uint256 = C.AT_ROOTS
        if t == 1:
            w = 16 + 24 * C.CHUNKS + 24
            r = C.AT_ROOTS + C.DIG
        elif t >= 2:
            d = unsafe_sub(C.LOG_L, unsafe_mul(3, unsafe_sub(t, 1)))
            w = 208
            r = unsafe_add(C.AT_FRI_ROOTS, unsafe_mul(C.DIG, unsafe_sub(t, 2)))
        # Each query's index with the query below it, sorted: the distinct
        # indices ascending, and each query's rank among them. A tree as deep
        # as the one before has its keys.
        if d != pd:
            for k: uint256 in range(Q):
                keys[k] = ((pos[k] & ((1 << d) - 1)) << 5) | k
            keys = S.sort_keys(keys)
            pd = d
        out[unsafe_add(Q * TREES, t)] = at
        # The queue, a ring of RING nodes: each a 25-byte digest in the top 200
        # bits over its heap index (2^d + i) in the low 56; a level ascending,
        # then the level above, so a node's sibling, if queued, is next. At most
        # Q + 1 nodes are live; a slot left from earlier in this tree never
        # holds a node's sibling, and the ring is cleared between trees.
        ring = empty(uint256[RING])
        qw: uint256 = 0
        prev: uint256 = max_value(uint256)
        for k: uint256 in range(Q):
            v: uint256 = keys[k] >> 5
            if v != prev:
                ring[qw] = (convert(keccak256(slice(proof, at, w)), uint256) & CUT) | ((1 << d) | v)
                qw = unsafe_add(qw, 1)
                at = unsafe_add(at, w)
                prev = v
            out[unsafe_add(unsafe_mul(Q, t), keys[k] & 31)] = unsafe_sub(at, w)
        # Pop a node; its sibling is the next node or the wire's next digest;
        # push the parent; until heap index 1, the root.
        qr: uint256 = 0
        e: uint256 = ring[0]
        for _: uint256 in range(Q * C.LOG_L):
            i: uint256 = e & IDX
            if i == 1:
                break
            nxt: uint256 = ring[unsafe_add(qr, 1) & (RING - 1)]
            sib: uint256 = nxt & CUT
            if nxt & IDX == i ^ 1:
                qr = unsafe_add(qr, 2)
            else:
                # A 25-byte digest; extract32 reads past it but for the last.
                if unsafe_add(at, 32) <= plen:
                    sib = convert(extract32(proof, at), uint256) & CUT
                else:
                    sib = convert(convert(slice(proof, at, C.DIG), bytes25), uint256) << 56
                at = unsafe_add(at, C.DIG)
                qr = unsafe_add(qr, 1)
            h: uint256 = e & CUT
            if i & 1 == 0:
                ring[qw & (RING - 1)] = (convert(keccak256(abi_encode(h, sib)), uint256) & CUT) | (i >> 1)
            else:
                ring[qw & (RING - 1)] = (convert(keccak256(abi_encode(sib, h)), uint256) & CUT) | (i >> 1)
            qw = unsafe_add(qw, 1)
            e = ring[qr & (RING - 1)]
        root: uint256 = convert(convert(slice(proof, r, C.DIG), bytes25), uint256) << 56
        assert e & IDX == 1 and e & CUT == root, "root"
    assert at == len(proof), "length"
    return out
