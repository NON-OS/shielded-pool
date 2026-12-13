// NONOS Operating System (AGPL-3.0-or-later)

//! W over messages given word by word, eight a permutation
//! (`super::wide`): the prover leaves, read from the rows in place.

use super::join;
use crate::keccak::{permute_many, WAYS};
use crate::merkle::Digest;
use alloc::vec::Vec;

/// W of `count` messages of `words` 8-byte words, word w of message m given
/// as its lane (`lane(m, w)`), eight a permutation: the full blocks once, the
/// last block twice, once a tag.
pub fn wide_lanes_many(
    count: usize,
    words: usize,
    lane: impl Fn(usize, usize) -> u64,
) -> Vec<Digest> {
    const R: usize = 17;
    let mut out = Vec::with_capacity(count);
    for base in (0..count).step_by(WAYS) {
        let at = |j: usize, w: usize| {
            if base + j < count {
                lane(base + j, w)
            } else {
                0
            }
        };
        let mut s = [[0u64; WAYS]; 25];
        let mut w = 0;
        // The message and its tag byte: the full blocks before the last.
        while words - w >= R {
            for (i, row) in s.iter_mut().take(R).enumerate() {
                row.iter_mut()
                    .enumerate()
                    .for_each(|(j, x)| *x ^= at(j, w + i));
            }
            permute_many(&mut s);
            w += R;
        }
        let rest = words - w;
        for (i, row) in s.iter_mut().take(rest).enumerate() {
            row.iter_mut()
                .enumerate()
                .for_each(|(j, x)| *x ^= at(j, w + i));
        }
        let mut halves = [s, s];
        for (t, h) in halves.iter_mut().enumerate() {
            // The tag byte, then the padding 0x01 and its closing 0x80.
            h[rest] = core::array::from_fn(|j| h[rest][j] ^ (t as u64 | 0x01 << 8));
            h[R - 1] = core::array::from_fn(|j| h[R - 1][j] ^ (0x80u64 << 56));
            permute_many(h);
        }
        for j in 0..WAYS.min(count - base) {
            let half = |h: &[[u64; WAYS]; 25]| -> [u8; 32] {
                let mut d = [0u8; 32];
                (0..4).for_each(|i| d[8 * i..8 * i + 8].copy_from_slice(&h[i][j].to_le_bytes()));
                d
            };
            out.push(join(&half(&halves[0]), &half(&halves[1])));
        }
    }
    out
}
