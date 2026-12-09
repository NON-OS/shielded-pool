// SPDX-License-Identifier: AGPL-3.0-or-later

//! The self-insert of `scenario.rs`: one payment of an empty pool, inserted
//! and spent by the transfer that names it.

use super::json::{bytes20, settle_json};
use super::{notes, Fixture};
use air8::shield::witness::{Input, Output, Witness};
use shielded_pool_core::field::{from_word, Limbs};
use shielded_pool_core::keys::Keys;
use shielded_pool_core::note::hash::{commit, dummy_nullifier, nullifier, tag};
use shielded_pool_core::note::{Note, ETH};
use shielded_pool_core::pool::Pool;
use shielded_pool_core::record::Record;
use shielded_pool_core::transfer::prove_witness;
use shielded_pool_core::tree::{Tree, DEPTH};
use shielded_pool_core::words::{words, Context};
use stark8::Fp;
use zeroize::Zeroizing;

/// The self-insert fixture: a recipient alone inserts its one pending note
/// and spends it in the same transfer.
pub fn self_insert() -> Fixture {
    let pool_hex = "5e1d00000000000000000000000000000000c0d5";
    let payee_hex = "70".repeat(20);
    let keys = Keys::from_parts(Zeroizing::new([1, 2, 3, 4]), &Zeroizing::new([7u8; 32])).unwrap();
    let paid = Note { asset: ETH, value: 1_000, r: [0, 1, 2] };
    let t = tag(keys.pk(), &paid.r);
    let cm_paid = commit(&t, paid.value, &ETH);
    assert_eq!(cm_paid, paid.commitment(keys.pk()));
    let queue = [cm_paid, [0; 32], [0; 32], [0; 32]];
    let outs: [(Limbs, u64); 3] =
        [([20, 21, 22, 23], 600), ([40, 41, 42, 43], 385), ([60, 61, 62, 63], 0)];
    let cm = outs.map(|(t, v)| commit(&t, v, &ETH));
    let tree = Tree::default();
    let mut after = tree.clone();
    let leaves = [queue[0], queue[1], queue[2], queue[3], cm[0], cm[1], cm[2], [0; 32]];
    let new_root = after.insert(&leaves, true).unwrap();
    let seed: Limbs = [9, 8, 7, 6];
    let rec = Record {
        insert_index: 0,
        root_index: 1,
        new_root,
        nf: [nullifier(keys.nk(), &cm_paid, 0), dummy_nullifier(&seed)],
        cm,
        relay: 10,
        tip: 5,
        asset: ETH,
        amount_in: 0,
        amount_out: 0,
        counterparty: [0; 20],
        notes: notes(),
    };
    let record = rec.encode().unwrap();
    let pool = Pool { chain_id: 1, address: bytes20(pool_hex) };
    let ctx =
        Context { pool, payee: bytes20(&payee_hex), r_old: tree.root(), r_mem: new_root, queue };
    let w = words(&rec, &ctx);
    let spent = Input {
        dummy: false,
        v: paid.value,
        r: paid.r.map(Fp::new),
        pos: 0,
        siblings: after.path(0).unwrap().iter().map(|s| s.map(Fp::new)).collect(),
        seed: [Fp::ZERO; 4],
    };
    let dummy = Input {
        dummy: true,
        v: 0,
        r: [Fp::ZERO; 3],
        pos: 0,
        siblings: vec![[Fp::ZERO; 4]; DEPTH],
        seed: seed.map(Fp::new),
    };
    let witness = Witness {
        sk: [1, 2, 3, 4].map(Fp::new),
        asset: [Fp::ZERO; 3],
        inputs: [spent, dummy],
        outputs: outs.map(|(t, v)| Output { t: t.map(Fp::new), v }),
        n: 0,
        insert_siblings: tree.insert_siblings().iter().map(|s| s.map(Fp::new)).collect(),
        queue: queue.map(|q| from_word(&q).map(Fp::new)),
        bound: (0..11).chain(51..64).map(|i| (i, w[i])).collect(),
        fee: rec.relay,
        tip: rec.tip,
        amount_in: 0,
        amount_out: 0,
    };
    assert_eq!(witness.words(), w, "the words of the witness are those of the record");
    let proof = prove_witness(&witness, b"v4 self-insert fixture", &|_| {}).unwrap();
    let json = settle_json(pool_hex, &payee_hex, &rec, &[(t, paid.value)], &w);
    Fixture { json, words: w, record, proof }
}
