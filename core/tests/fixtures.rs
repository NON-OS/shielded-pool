// SPDX-License-Identifier: AGPL-3.0-or-later

//! The two pinned T1 settlements the real pool accepts (`spec/vectors/settle_t1`
//! and `withdraw_t1`), rebuilt with the core: the tree and its paths, the record,
//! the 80 public words, and the proof, byte for byte under the fixture's
//! deterministic entropy.
//!
//! Both spend two notes at positions 5 and 9 of a tree of two subtrees under the
//! spend key [1, 2, 3, 4], and insert their outputs as subtree 2. The settlement
//! takes two queued payments with a relay of 10 and a tip of 5; the withdrawal
//! pays 37,000,000 units to 0xbebe..be through the EntryPoint.

// A test indexes, unwraps and does plain arithmetic on its own constants.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::integer_division,
    clippy::modulo_arithmetic
)]

mod common;

use air8::shield::witness::{Input, Output, Witness};
use common::{arr, bytes, limbs, nums, vector};
use shielded_pool_core::field::{from_word, Limbs};
use shielded_pool_core::keys::Keys;
use shielded_pool_core::note::hash::{commit, nullifier};
use shielded_pool_core::note::{Note, ETH};
use shielded_pool_core::pool::Pool;
use shielded_pool_core::record::Record;
use shielded_pool_core::transfer::prove_witness;
use shielded_pool_core::tree::Tree;
use shielded_pool_core::words::{words, Context};
use stark8::keccak::keccak256;
use stark8::Fp;
use zeroize::Zeroizing;

fn d(x: &Limbs) -> [Fp; 4] {
    x.map(Fp::new)
}

fn notes() -> Vec<u8> {
    let mut out = Vec::new();
    let mut h = keccak256(b"v4 settle fixture notes");
    while out.len() < 1234 {
        out.extend_from_slice(&h);
        h = keccak256(&h);
    }
    out.truncate(1234);
    out
}

/// Rebuilds the fixture in `dir`; returns its words and its proof.
fn rebuild(dir: &str, withdraw: bool) -> (Vec<u64>, Vec<u64>, Vec<u8>, Vec<u8>) {
    let fx = vector(&format!("{dir}/settle.json"));
    let keys = Keys::from_parts(Zeroizing::new([1, 2, 3, 4]), &Zeroizing::new([7u8; 32])).unwrap();
    let values = if withdraw { [100_000_000, 1_000] } else { [500, 300] };
    let spent = [(5u64, values[0]), (9, values[1])]
        .map(|(pos, value)| (pos, Note { asset: ETH, value, r: [pos, 1, 2, 3] }));
    let mut tree = Tree::default();
    for (pos, note) in &spent {
        let mut leaves = [[0u8; 32]; 8];
        leaves[(pos % 8) as usize] = note.commitment(keys.pk());
        tree.insert(&leaves, true).unwrap();
    }
    let paid: Vec<[u8; 32]> = fx["pays"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| commit(&limbs(&p["t"]), p["units"].as_u64().unwrap(), &ETH))
        .collect();
    let mut queue = [[0u8; 32]; 4];
    queue[..paid.len()].copy_from_slice(&paid);
    let outs: [([u64; 4], u64); 3] = if withdraw {
        [([20, 21, 22, 23], 200), ([40, 41, 42, 43], 300), ([60, 61, 62, 63], 500)]
    } else {
        [([20, 21, 22, 23], 200), ([40, 41, 42, 43], 300), ([60, 61, 62, 63], 285)]
    };
    let cm = outs.map(|(t, v)| commit(&t, v, &ETH));
    let r_old = tree.root();
    let mut after = tree.clone();
    let leaves = [queue[0], queue[1], queue[2], queue[3], cm[0], cm[1], cm[2], [0; 32]];
    let new_root = after.insert(&leaves, true).unwrap();
    let rec = Record {
        insert_index: 2,
        root_index: 2,
        new_root,
        nf: spent.each_ref().map(|(pos, n)| nullifier(keys.nk(), &n.commitment(keys.pk()), *pos)),
        cm,
        relay: if withdraw { 63_000_000 } else { 10 },
        tip: if withdraw { 0 } else { 5 },
        asset: ETH,
        amount_in: 0,
        amount_out: if withdraw { 37_000_000 } else { 0 },
        counterparty: if withdraw { [0xbe; 20] } else { [0; 20] },
        notes: notes(),
    };
    let raw = rec.encode().unwrap();
    let pool = Pool { chain_id: 1, address: arr(fx["pool"].as_str().unwrap()) };
    let payee = arr(fx["payee"].as_str().unwrap());
    let w = words(&rec, &Context { pool, payee, r_old, r_mem: r_old, queue });
    let witness = Witness {
        sk: d(&[1, 2, 3, 4]),
        asset: [Fp::ZERO; 3],
        inputs: spent.each_ref().map(|(pos, n)| Input {
            dummy: false,
            v: n.value,
            r: d(&n.r),
            pos: *pos,
            siblings: tree.path(*pos).unwrap().iter().map(d).collect(),
            seed: [Fp::ZERO; 4],
        }),
        outputs: outs.map(|(t, v)| Output { t: d(&t), v }),
        n: 2,
        insert_siblings: tree.insert_siblings().iter().map(d).collect(),
        queue: queue.map(|q| d(&from_word(&q))),
        bound: (0..11).chain(51..64).map(|i| (i, w[i])).collect(),
        fee: rec.relay,
        tip: rec.tip,
        amount_in: 0,
        amount_out: rec.amount_out,
    };
    assert_eq!(witness.words(), w, "the witness's words are the record's");
    let proof = prove_witness(&witness, b"v4 settle fixture", &|_| {}).unwrap();
    (w, nums(&fx["words"]), proof, raw)
}

#[test]
fn the_settlement_fixture_is_reproduced_word_for_word_and_byte_for_byte() {
    let (words, pinned, proof, raw) = rebuild("settle_t1", false);
    assert_eq!(words, pinned);
    assert_eq!(&raw[1506 - 1234..], notes().as_slice());
    assert_eq!(proof, bytes("settle_t1/proof.bin"));
}

#[test]
fn the_withdrawal_fixture_is_reproduced_word_for_word_and_byte_for_byte() {
    let (words, pinned, proof, _) = rebuild("withdraw_t1", true);
    assert_eq!(words, pinned);
    assert_eq!(proof, bytes("withdraw_t1/proof.bin"));
}
