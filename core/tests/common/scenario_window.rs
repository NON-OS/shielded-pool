// SPDX-License-Identifier: AGPL-3.0-or-later

//! The window and reserve fixtures of `scenario.rs`: the two notes of the
//! settlement spent at a far count n against the root at n - 8,191, the oldest
//! root the ring of 8,192 still holds at that count.

use super::json::{bytes20, settle_json};
use super::{notes, Fixture};
use air8::shield::witness::{Input, Output, Witness};
use shielded_pool_core::field::{from_word, Limbs};
use shielded_pool_core::keys::Keys;
use shielded_pool_core::note::hash::{commit, nullifier};
use shielded_pool_core::note::{Note, ETH};
use shielded_pool_core::pool::Pool;
use shielded_pool_core::record::Record;
use shielded_pool_core::transfer::prove_witness;
use shielded_pool_core::tree::Tree;
use shielded_pool_core::words::{words, Context};
use stark8::Fp;
use zeroize::Zeroizing;

/// The window fixture: n = 8,194, against the oldest root in the window.
pub fn window() -> Fixture {
    spend_at(Spot {
        pool: "5e1d00000000000000000000000000000000c0d8",
        n: 8194,
        out: 0,
        to: [0; 20],
    })
}

/// The reserve fixture: the first count of the reserve band, 2^23 - 2^20, a
/// withdrawal of 100 units to 0xbe..be, the one kind of transfer it settles.
pub fn reserve() -> Fixture {
    let n = (1 << 23) - (1 << 20);
    spend_at(Spot { pool: "5e1d00000000000000000000000000000000c0d9", n, out: 100, to: [0xbe; 20] })
}

/// Where and what a transfer of the two notes settles.
struct Spot {
    pool: &'static str,
    n: u32,
    out: u64,
    to: [u8; 20],
}

/// The two notes spent at `spot.n` against the root at n - 8,191, the oldest
/// root in the window; one leaf in subtree n - 1 moves R_old past it.
fn spend_at(spot: Spot) -> Fixture {
    let (pool_hex, n, root_index) = (spot.pool, spot.n, spot.n - 8191);
    let payee_hex = "70".repeat(20);
    let keys = Keys::from_parts(Zeroizing::new([1, 2, 3, 4]), &Zeroizing::new([7u8; 32])).unwrap();
    let spent = [(5u64, 500u64), (9, 300)]
        .map(|(pos, value)| (pos, Note { asset: ETH, value, r: [pos, 1, 2] }));
    let mut tree = Tree::default();
    for (pos, note) in &spent {
        let mut leaves = [[0u8; 32]; 8];
        leaves[(pos % 8) as usize] = note.commitment(keys.pk());
        tree.insert(&leaves, true).unwrap();
    }
    while tree.count() < u64::from(root_index) {
        tree.insert(&[[0u8; 32]; 8], false).unwrap();
    }
    let member = tree.clone();
    let mut filler = [[0u8; 32]; 8];
    filler[0][31] = 1;
    while tree.count() < u64::from(n) - 1 {
        tree.insert(&[[0u8; 32]; 8], false).unwrap();
    }
    tree.insert(&filler, false).unwrap();
    let queue = [[0u8; 32]; 4];
    let outs: [(Limbs, u64); 3] =
        [([20, 21, 22, 23], 200), ([40, 41, 42, 43], 300), ([60, 61, 62, 63], 285 - spot.out)];
    let cm = outs.map(|(t, v)| commit(&t, v, &ETH));
    let (r_old, r_mem) = (tree.root(), member.root());
    let leaves = [queue[0], queue[1], queue[2], queue[3], cm[0], cm[1], cm[2], [0; 32]];
    let new_root = tree.clone().insert(&leaves, true).unwrap();
    let rec = Record {
        insert_index: n,
        root_index,
        new_root,
        nf: spent.each_ref().map(|(pos, n)| nullifier(keys.nk(), &n.commitment(keys.pk()), *pos)),
        cm,
        relay: 10,
        tip: 5,
        asset: ETH,
        amount_in: 0,
        amount_out: spot.out,
        counterparty: spot.to,
        notes: notes(),
    };
    let record = rec.encode().unwrap();
    let pool = Pool { chain_id: 1, address: bytes20(pool_hex) };
    let w = words(&rec, &Context { pool, payee: bytes20(&payee_hex), r_old, r_mem, queue });
    let witness = Witness {
        sk: [1, 2, 3, 4].map(Fp::new),
        asset: [Fp::ZERO; 3],
        inputs: spent.each_ref().map(|(pos, n)| Input {
            dummy: false,
            v: n.value,
            r: n.r.map(Fp::new),
            pos: *pos,
            siblings: member.path(*pos).unwrap().iter().map(|s| s.map(Fp::new)).collect(),
            seed: [Fp::ZERO; 4],
        }),
        outputs: outs.map(|(t, v)| Output { t: t.map(Fp::new), v }),
        n: u64::from(n),
        insert_siblings: tree.insert_siblings().iter().map(|s| s.map(Fp::new)).collect(),
        queue: queue.map(|q| from_word(&q).map(Fp::new)),
        bound: (0..11).chain(51..64).map(|i| (i, w[i])).collect(),
        fee: rec.relay,
        tip: rec.tip,
        amount_in: rec.amount_in,
        amount_out: rec.amount_out,
    };
    assert_eq!(witness.words(), w, "the words of the witness are those of the record");
    let proof = prove_witness(&witness, b"v4 spend-at fixture", &|_| {}).unwrap();
    let json = settle_json(pool_hex, &payee_hex, &rec, &[], &w);
    Fixture { json, words: w, record, proof }
}
