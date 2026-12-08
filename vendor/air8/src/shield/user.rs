// NONOS Operating System (AGPL-3.0-or-later)

//! A user transfer, for the NPW1 golden vectors (spec/t1-user) and the
//! tests that a proof from user input verifies everywhere: unlike the
//! pinned example, its key, notes, tree and insert are its own. Two notes at
//! positions 37 (the token, 1000) and 66 (ETH, 400) in a tree with three
//! more notes; outputs of 600 and 400 in the token and 390 in ETH; a fee of
//! 7 and a tip of 3; the insert at subtree 9; two unrelated nullifiers
//! named spent.

use super::fixture::{d, place};
use super::input::Transfer;
use super::layout::SUB_HEIGHT;
use super::tree::walk;
use super::witness::{Input, Output, Witness};
use alloc::vec::Vec;
use stark8::Fp;

/// The user transfer, its paths, roots and insert siblings filled.
pub fn transfer() -> Transfer {
    let out = |s: u64, v| Output {
        t: d([s, 3 * s, 5 * s, 7 * s]),
        v,
    };
    let mut w = Witness {
        sk: d([0x5eed_0001, 0x5eed_0002, 0x5eed_0003, 0x5eed_0004]),
        asset: [3u64, 1, 4].map(Fp::new),
        inputs: [(37u64, 1000u64, 71u64), (66, 400, 89)].map(|(pos, v, r)| Input {
            dummy: false,
            v,
            r: [r, r + 2, r + 4].map(Fp::new),
            pos,
            siblings: Vec::new(),
            seed: d([0; 4]),
        }),
        outputs: [out(301, 600), out(401, 400), out(501, 390)],
        n: 9,
        insert_siblings: Vec::new(),
        queue: [
            d([811, 812, 813, 814]),
            d([911, 912, 913, 914]),
            d([0; 4]),
            d([0; 4]),
        ],
        bound: alloc::vec![(0, 11_155_111)],
        fee: 7,
        tip: 3,
        amount_in: 0,
        amount_out: 0,
    };
    let others = [
        (3u64, d([31, 32, 33, 34])),
        (12, d([121, 122, 123, 124])),
        (50, d([501, 502, 503, 504])),
    ];
    let mut leaves: Vec<_> = others.to_vec();
    leaves.push((w.inputs[0].pos, w.cm_in(0)));
    leaves.push((w.inputs[1].pos, w.cm_in(1)));
    place(&mut w, &leaves, &[]);
    let root = walk(w.cm_in(0), w.inputs[0].pos, &w.inputs[0].siblings);
    let empty = stark8::poseidon2::zeros(SUB_HEIGHT)[SUB_HEIGHT];
    let root_old = walk(empty, w.n, &w.insert_siblings);
    let spent = alloc::vec![d([7001, 7002, 7003, 7004]), d([7101, 7102, 7103, 7104])];
    Transfer {
        w,
        root,
        root_old,
        spent,
    }
}
