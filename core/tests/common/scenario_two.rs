// SPDX-License-Identifier: AGPL-3.0-or-later

//! The settlement, the withdrawal and the deposit of `scenario.rs`: two
//! notes spent, their outputs inserted as subtree 2.

use super::json::{bytes20, hex, settle_json};
use super::{notes, Fixture, Which};
use air8::shield::witness::{Input, Output, Witness};
use shielded_pool_core::account::Gas;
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

/// The settlement, the withdrawal or the deposit fixture.
pub fn spend_two(which: Which) -> Fixture {
    let withdraw = which == Which::Withdraw;
    let (pool_hex, last, to, a_in) = match which {
        Which::Withdraw => ("5e1d00000000000000000000000000000000c0de", 500, [0xbe; 20], 0),
        Which::Deposit => ("5e1d00000000000000000000000000000000c0d6", 385, [0xde; 20], 100),
        _ => ("5e1d00000000000000000000000000000000c0d4", 285, [0; 20], 0),
    };
    // A withdrawal names the payee its gas fields give (Gas::payee); a
    // deposit, which its payer sends, pays relay and tip to that payer.
    let gas = Gas::withdrawal(8_000_000_000, 8_000_000_000);
    let payee_hex = match which {
        Which::Withdraw => hex(&gas.payee()),
        Which::Deposit => "de".repeat(20),
        _ => "70".repeat(20),
    };
    let pays: Vec<(Limbs, u64)> =
        if withdraw { vec![] } else { vec![([101, 102, 103, 104], 7), ([201, 202, 203, 204], 9)] };
    let keys = Keys::from_parts(Zeroizing::new([1, 2, 3, 4]), &Zeroizing::new([7u8; 32])).unwrap();
    let values = if withdraw { [100_000_000, 1_000] } else { [500, 300] };
    let spent = [(5u64, values[0]), (9, values[1])]
        .map(|(pos, value)| (pos, Note { asset: ETH, value, r: [pos, 1, 2] }));
    let mut tree = Tree::default();
    for (pos, note) in &spent {
        let mut leaves = [[0u8; 32]; 8];
        leaves[(pos % 8) as usize] = note.commitment(keys.pk());
        tree.insert(&leaves, true).unwrap();
    }
    let mut queue = [[0u8; 32]; 4];
    for (q, (t, units)) in queue.iter_mut().zip(&pays) {
        *q = commit(t, *units, &ETH);
    }
    let outs: [(Limbs, u64); 3] =
        [([20, 21, 22, 23], 200), ([40, 41, 42, 43], 300), ([60, 61, 62, 63], last)];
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
        amount_in: a_in,
        amount_out: if withdraw { 37_000_000 } else { 0 },
        counterparty: to,
        notes: notes(),
    };
    let record = rec.encode().unwrap();
    let pool = Pool { chain_id: 1, address: bytes20(pool_hex) };
    let w = words(&rec, &Context { pool, payee: bytes20(&payee_hex), r_old, r_mem: r_old, queue });
    let witness = Witness {
        sk: [1, 2, 3, 4].map(Fp::new),
        asset: [Fp::ZERO; 3],
        inputs: spent.each_ref().map(|(pos, n)| Input {
            dummy: false,
            v: n.value,
            r: n.r.map(Fp::new),
            pos: *pos,
            siblings: tree.path(*pos).unwrap().iter().map(|s| s.map(Fp::new)).collect(),
            seed: [Fp::ZERO; 4],
        }),
        outputs: outs.map(|(t, v)| Output { t: t.map(Fp::new), v }),
        n: 2,
        insert_siblings: tree.insert_siblings().iter().map(|s| s.map(Fp::new)).collect(),
        queue: queue.map(|q| from_word(&q).map(Fp::new)),
        bound: (0..11).chain(51..64).map(|i| (i, w[i])).collect(),
        fee: rec.relay,
        tip: rec.tip,
        amount_in: rec.amount_in,
        amount_out: rec.amount_out,
    };
    assert_eq!(witness.words(), w, "the words of the witness are those of the record");
    let proof = prove_witness(&witness, b"v4 settle fixture", &|_| {}).unwrap();
    let json = settle_json(pool_hex, &payee_hex, &rec, &pays, &w);
    Fixture { json, words: w, record, proof }
}
