// NONOS Operating System (AGPL-3.0-or-later)

//! Spending one input: nk, pk, the owner tag, the note's commitment, the
//! 26-level path to R_mem (skipped for a dummy), the position, and the
//! nullifier.

use super::hash::{NK as TAG_NK, PK as TAG_PK, T as TAG_T};
use super::layout::*;
use super::limbs;
use crate::shield::expr::{Rules, E};
use crate::shield::program::{
    accumulate, cm_lane7, digest, input, k, level, output_is, reg4, start, Win,
};

/// Spending input `lane`: nk, pk, t, cm, the path to R_mem, nf.
pub fn spend(r: &mut Rules, lane: usize, words: &[u64]) {
    let win = |c| Win { lane, c };
    let w = |c, i| win(c).w(lane, i);
    let o = |c: usize, i| win(c).out(lane, i);
    start(
        r,
        &win(NK_BLOCK),
        k(TAG_NK),
        4,
        core::array::from_fn(|i| w(NK_BLOCK, i)),
    );
    output_is(r, lane, NK_BLOCK, reg4(NK), None);
    start(
        r,
        &win(PK_BLOCK),
        k(TAG_PK),
        4,
        core::array::from_fn(|i| o(PK_BLOCK, i)),
    );
    // t = compress(pk ‖ r0, r1, r2, T): pk from the permutation that
    // computed it, r witnessed.
    let t = T_BLOCK;
    input(
        r,
        &win(t),
        [
            o(t, 0),
            o(t, 1),
            o(t, 2),
            o(t, 3),
            w(t, 0),
            w(t, 1),
            w(t, 2),
            k(TAG_T),
        ],
    );
    // cm = compress(t ‖ v, a0, a1, a2 + CM · 2^48): input 0 in the transfer
    // asset, input 1 in ETH.
    let c = CM_BLOCK;
    let [a0, a1, a2] = limbs(words, lane == 0);
    input(
        r,
        &win(c),
        [
            o(c, 0),
            o(c, 1),
            o(c, 2),
            o(c, 3),
            E::Cur(V + lane),
            a0,
            a1,
            cm_lane7(a2),
        ],
    );
    output_is(r, lane, c, reg4(CMI[lane]), None);
    for l in 0..DEPTH {
        let c = PATH_BLOCK + l;
        level(r, &win(c), core::array::from_fn(|i| o(c, i)), lane);
        accumulate(r, &win(c), lane, l == 0);
    }
    let last = PATH_BLOCK + DEPTH - 1;
    let d = E::Cur(DUMMY[lane]);
    output_is(
        r,
        lane,
        last,
        digest(words, public::R_MEM),
        Some(k(1).minus(d)),
    );
    super::nullify::nullifier(r, lane, words);
}
