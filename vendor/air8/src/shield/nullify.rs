// NONOS Operating System (AGPL-3.0-or-later)

//! Each input's nullifier and each output's commitment.

use super::layout::*;
use super::limbs;
use crate::shield::expr::{Rules, E};
use crate::shield::program::{absorb, cm_lane7, digest, input, k, nf_tag, output_is, start, Win};

/// Input `lane`'s nullifier: H_NF(nk, cm, pos), or for a dummy
/// H_NF_DUMMY(seed, 0, 0, 0, 0, 0), the seed in the witness lanes.
pub fn nullifier(r: &mut Rules, lane: usize, words: &[u64]) {
    let d = E::Cur(DUMMY[lane]);
    let real = |e: E| k(1).minus(d.clone()).times(e);
    let win = |c| Win { lane, c };
    let c = NF_BLOCK;
    let first: [E; 4] =
        core::array::from_fn(|i| E::select(d.clone(), E::Cur(NK + i), win(c).w(lane, i)));
    start(r, &win(c), nf_tag(d.clone()), 9, first);
    absorb(
        r,
        &win(c + 1),
        core::array::from_fn(|i| real(E::Cur(CMI[lane] + i))),
    );
    // The position is the path's accumulator, held from the last level
    // across these two load rows to the one that absorbs it.
    for b in [c, c + 1] {
        r.at(win(b).row(), E::Next(ACC[lane]).minus(E::Cur(ACC[lane])));
    }
    absorb(r, &win(c + 2), [real(E::Cur(ACC[lane])), k(0), k(0), k(0)]);
    output_is(r, lane, c + 2, digest(words, public::NF[lane]), None);
}

/// Output j's commitment on `lane` from block c: its owner tag from the
/// witness lanes, its value from its register, the asset from the words
/// (outputs 0 and 1 in the transfer asset, output 2 in ETH).
pub fn commit(r: &mut Rules, lane: usize, c: usize, j: usize, words: &[u64]) {
    let win = |b| Win { lane, c: b };
    // compress(t ‖ v, a0, a1, a2 + CM · 2^48), t witnessed.
    let [a0, a1, a2] = limbs(words, j < 2);
    let t = |i| win(c).w(lane, i);
    input(
        r,
        &win(c),
        [
            t(0),
            t(1),
            t(2),
            t(3),
            E::Cur(V + 2 + j),
            a0,
            a1,
            cm_lane7(a2),
        ],
    );
    output_is(r, lane, c, digest(words, public::CM[j]), None);
}
