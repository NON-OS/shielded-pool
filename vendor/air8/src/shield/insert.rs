// NONOS Operating System (AGPL-3.0-or-later)

//! The 8-leaf subtree [q0, q1, q2, q3, o0, o1, o2, 0] and the insert.
//!
//! The rule of a block sees only the two outputs of the previous block, so a node
//! needed two blocks later rides in the carry columns: set on one load row,
//! held through the block, read on the next load row. Every leaf is a
//! public word, so the subtree starts beside the last output commitment, on
//! lane B, which is free there.
//!
//! | block | lane A | lane B | carry |
//! |---|---|---|---|
//! | s | output 1 | node(q0, q1) | |
//! | s + 1 | node(q2, q3) | node(o0, o1) | node(q0, q1) |
//! | s + 2 | Q = node(carry, A) | node(o2, 0) | node(o0, o1) |
//! | s + 3 | | R = node(carry, B) | Q |
//! | s + 4 | | node(Q, R), the subtree root | |
//!
//! Then A walks the empty subtree to R_old and B the subtree root to R′,
//! on A's siblings and bits, whose weighted sum is n.

use super::layout::*;
use crate::shield::expr::{Rules, E};
use crate::shield::program::{accumulate, digest, input, k, level, output_is, Win};

fn cat(a: [E; 4], b: [E; 4]) -> [E; 8] {
    let [a0, a1, a2, a3] = a;
    let [b0, b1, b2, b3] = b;
    [a0, a1, a2, a3, b0, b1, b2, b3]
}

pub fn insert(r: &mut Rules, words: &[u64]) {
    let q = |j: usize| digest(words, public::Q[j]);
    let cm = |j: usize| digest(words, public::CM[j]);
    let zero = || [k(0), k(0), k(0), k(0)];
    let win = |lane, c| Win { lane, c };
    let s = SUB_BLOCK;
    let carry = || core::array::from_fn(|i| E::Cur(CARRY[i]));
    // Set the carry on the load row of block c to the output of lane `lane`.
    let set = |r: &mut Rules, c: usize, lane: usize| {
        for (i, &col) in CARRY.iter().enumerate() {
            r.at(win(0, c).row(), E::Next(col).minus(win(0, c).out(lane, i)));
        }
    };
    input(r, &win(1, s), cat(q(0), q(1)));
    input(r, &win(0, s + 1), cat(q(2), q(3)));
    input(r, &win(1, s + 1), cat(cm(0), cm(1)));
    set(r, s + 1, 1);
    input(
        r,
        &win(0, s + 2),
        cat(carry(), core::array::from_fn(|i| win(0, s + 2).out(0, i))),
    );
    input(r, &win(1, s + 2), cat(cm(2), zero()));
    set(r, s + 2, 1);
    input(
        r,
        &win(1, s + 3),
        cat(carry(), core::array::from_fn(|i| win(1, s + 3).out(1, i))),
    );
    set(r, s + 3, 0);
    input(
        r,
        &win(1, s + 4),
        cat(carry(), core::array::from_fn(|i| win(1, s + 4).out(1, i))),
    );
    let empty = stark8::poseidon2::zeros(SUB_HEIGHT)[SUB_HEIGHT];
    for l in 0..INSERT_DEPTH {
        let c = INSERT_BLOCK + l;
        let (wa, wb) = (win(0, c), win(1, c));
        let old: [E; 4] = match l {
            0 => empty.map(E::c),
            _ => core::array::from_fn(|i| wa.out(0, i)),
        };
        level(r, &wa, old, 0);
        level(r, &wb, core::array::from_fn(|i| wb.out(1, i)), 0);
        accumulate(r, &wa, 0, l == 0);
    }
    let last = INSERT_BLOCK + INSERT_DEPTH - 1;
    output_is(r, 0, last, digest(words, public::R_OLD), None);
    output_is(r, 1, last, digest(words, public::R_NEW), None);
    r.at(output_row(last), E::Cur(ACC[0]).minus(k(words[public::N])));
}
