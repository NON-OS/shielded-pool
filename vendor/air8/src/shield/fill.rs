// NONOS Operating System (AGPL-3.0-or-later)

//! The trace after the spends: the outputs' commitments, the subtree with
//! its carried half, the insert, every unused block (a permutation of zero,
//! so each lane's step holds everywhere), the registers, the accumulators
//! and the range check, the position bounds' segments included.

use super::hash::{Digest, ETH};
use super::layout::*;
use super::trace::value_chunk;
use super::values::gap;
use super::witness::Witness;
use crate::shield::trace::{level, lo, st, State, T};
use alloc::vec::Vec;
use stark8::Fp;

fn commit(t: &mut T, w: &Witness, lane: usize, c: usize, j: usize) {
    let o = &w.outputs[j];
    let asset = if j < 2 { w.asset } else { ETH };
    t.wit(lane, c, &o.t, None);
    t.block(lane, c, st(o.t, value_chunk(o.v, &asset)));
}

pub(super) fn rest(t: &mut T, w: &Witness, acc: &mut [Vec<(usize, Fp, Fp)>; 2], log_rows: u32) {
    let blocks = 1usize << (log_rows - 5);
    let mut used = [alloc::vec![false; blocks], alloc::vec![false; blocks]];
    let mut mark = |lane: usize, c: usize| used[lane][c] = true;
    for c in 0..SPEND {
        mark(0, c);
        mark(1, c);
    }
    for (j, &(lane, c)) in [(0, OUT_BLOCKS[0]), (0, OUT_BLOCKS[1]), (1, OUT_BLOCKS[2])]
        .iter()
        .enumerate()
    {
        commit(t, w, lane, c, j);
        mark(lane, c);
    }
    let (q, z): (&[Digest; 4], Digest) = (&w.queue, [Fp::ZERO; 4]);
    let s = SUB_BLOCK;
    let x01 = lo(&t.block(1, s, st(q[0], q[1])));
    let x23 = lo(&t.block(0, s + 1, st(q[2], q[3])));
    let c01 = lo(&t.block(1, s + 1, st(w.cm_out(0), w.cm_out(1))));
    let left = lo(&t.block(0, s + 2, st(x01, x23)));
    let c2 = lo(&t.block(1, s + 2, st(w.cm_out(2), z)));
    let right = lo(&t.block(1, s + 3, st(c01, c2)));
    let mut nb: State = t.block(1, s + 4, st(left, right));
    for (lane, c) in [
        (1, s),
        (0, s + 1),
        (1, s + 1),
        (0, s + 2),
        (1, s + 2),
        (1, s + 3),
        (1, s + 4),
    ] {
        mark(lane, c);
    }
    // The carry columns: node(q0, q1) through block s + 1, node(o0, o1)
    // through s + 2, the left half through s + 3.
    for (c, v) in [(s + 1, x01), (s + 2, c01), (s + 3, left)] {
        acc[0].push((input_row(c), v[0], v[1]));
        acc[1].push((input_row(c), v[2], v[3]));
    }
    let mut na = stark8::poseidon2::zeros(SUB_HEIGHT)[SUB_HEIGHT];
    let (mut ac, mut wt) = (Fp::ZERO, Fp::ONE);
    for l in 0..INSERT_DEPTH {
        let (c, bit) = (INSERT_BLOCK + l, w.n >> l & 1 == 1);
        let sib = w.insert_siblings[l];
        t.wit(0, c, &sib, Some(bit));
        (ac, wt) = (ac + if bit { wt } else { Fp::ZERO }, wt + wt);
        acc[0].push((input_row(c), ac, wt));
        na = lo(&t.block(0, c, level(na, sib, bit)));
        nb = t.block(1, c, level(lo(&nb), sib, bit));
        mark(0, c);
        mark(1, c);
    }
    for (lane, u) in used.iter().enumerate() {
        for (c, &done) in u.iter().enumerate() {
            if !done {
                t.block(lane, c, [Fp::ZERO; 8]);
            }
        }
    }
    registers(t, w, acc, log_rows);
}

/// Registers on every row, accumulators held between their records, and
/// each range-checked value's 61 bits, highest first, in its segment.
fn registers(t: &mut T, w: &Witness, acc: &[Vec<(usize, Fp, Fp)>; 2], log_rows: u32) {
    let n = 1usize << log_rows;
    let vals = [
        w.inputs[0].v,
        w.inputs[1].v,
        w.outputs[0].v,
        w.outputs[1].v,
        w.outputs[2].v,
    ];
    let digests = [(NK, w.nk()), (CMI[0], w.cm_in(0)), (CMI[1], w.cm_in(1))];
    for row in 0..n {
        for (col, d) in digests {
            d.iter()
                .enumerate()
                .for_each(|(i, &x)| t.set(col + i, row, x));
        }
        for (j, &v) in vals.iter().enumerate() {
            t.set(V + j, row, Fp::new(v));
        }
        for (&col, x) in DUMMY.iter().zip(&w.inputs) {
            t.set(col, row, Fp::new(x.dummy as u64));
        }
    }
    for (lane, recs) in acc.iter().enumerate() {
        for (k, &(from, a, wt)) in recs.iter().enumerate() {
            let to = recs.get(k + 1).map_or(n, |r| r.0);
            for row in from..to {
                t.set(ACC[lane], row, a);
                t.set(WT[lane], row, wt);
            }
        }
    }
    let mut segs: Vec<(usize, u64)> = vals.iter().copied().enumerate().collect();
    for (lane, &seg) in BOUND_SEGMENTS.iter().enumerate() {
        let x = &w.inputs[lane];
        segs.push((seg, gap(w.n, x.pos, x.dummy)));
    }
    for (seg, v) in segs {
        let mut racc = Fp::ZERO;
        for k in 3..64 {
            let bit = Fp::new(v >> (63 - k) & 1);
            racc = racc + racc + bit;
            t.set(RBIT, 64 * seg + k, bit);
            t.set(RACC, 64 * seg + k, racc);
        }
    }
}
