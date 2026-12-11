// SPDX-License-Identifier: AGPL-3.0-or-later

//! `far`: a spend from the far side of the root ring.
//!
//! The pool keeps the last 8,192 roots. After `fill` has moved the count, `far`
//! spends the ETH note of a wallet whole, as a withdrawal, against the root of
//! the view `save` kept: the oldest root the ring still holds when the count
//! is 8,191 past it. The planner never names an old root, so the witness is
//! written out here, as the window fixture of the core tests writes it.

use air8::shield::witness::{Input, Output, Witness};
use serde_json::Value;
use shielded_pool_core::field::{random_blind, random_bytes, random_limbs, Limbs};
use shielded_pool_core::note::hash::{commit, dummy_nullifier, tag};
use shielded_pool_core::note::ETH;
use shielded_pool_core::transfer::{prove_witness, Proved};
use shielded_pool_core::tree::DEPTH;
use shielded_pool_core::words::{words, Context};
use stark8::Fp;

use crate::fill::{record, ZERO};
use crate::json::{e, fixed, num};
use crate::state::State;
use crate::transfer::proved_json;

fn fp(limbs: &Limbs) -> [Fp; 4] {
    limbs.map(Fp::new)
}

pub fn spend(state: &State, req: &Value) -> Result<Value, String> {
    let (w, pool) = (state.wallet(req)?, state.pool()?);
    let sk = w.sk.as_ref().ok_or("the wallet was not made from a raw spend key")?;
    let member = w.saved.as_ref().ok_or("no saved view")?.tree();
    let (tree, pk) = (w.view.tree(), w.keys.pk());
    let own = w.view.unspent().find(|o| o.note.asset == ETH).ok_or("no ETH note in the tree")?;
    let (relay, payee) = (num(req, "relay")?, fixed(req, "payee")?);
    let out = own.note.value.checked_sub(relay).ok_or("the relay is above the note")?;
    let seed = e(random_limbs())?;
    let t = [e(random_blind())?, e(random_blind())?, e(random_blind())?].map(|r| tag(pk, &r));
    let cm = t.map(|t| commit(&t, 0, &ETH));
    let leaves = [ZERO, ZERO, ZERO, ZERO, cm[0], cm[1], cm[2], ZERO];
    let new_root = tree.clone().insert(&leaves, false).ok_or("the tree is full")?;
    let mut rec = record(tree.count(), member.count(), new_root, cm)?;
    rec.nf = [own.nullifier, dummy_nullifier(&seed)];
    (rec.relay, rec.amount_out, rec.counterparty) = (relay, out, fixed(req, "to")?);
    let ctx = Context { pool, payee, r_old: tree.root(), r_mem: member.root(), queue: [ZERO; 4] };
    let public = words(&rec, &ctx);
    let path = member.path(own.position).ok_or("the saved view keeps no path to the note")?;
    let real = Input {
        dummy: false,
        v: own.note.value,
        r: own.note.r.map(Fp::new),
        pos: own.position,
        siblings: path.iter().map(fp).collect(),
        seed: [Fp::ZERO; 4],
    };
    let dummy = Input {
        dummy: true,
        v: 0,
        r: [Fp::ZERO; 3],
        pos: 0,
        siblings: vec![[Fp::ZERO; 4]; DEPTH],
        seed: fp(&seed),
    };
    let witness = Witness {
        sk: fp(sk),
        asset: [Fp::ZERO; 3],
        inputs: [real, dummy],
        outputs: t.map(|t| Output { t: fp(&t), v: 0 }),
        n: tree.count(),
        insert_siblings: tree.insert_siblings().iter().map(fp).collect(),
        queue: [[Fp::ZERO; 4]; 4],
        bound: (0..11).chain(51..64).filter_map(|i| public.get(i).map(|&x| (i, x))).collect(),
        fee: relay,
        tip: 0,
        amount_in: 0,
        amount_out: out,
    };
    if witness.words() != public {
        return Err(String::from("the words of the witness are not those of the record"));
    }
    let proof = e(prove_witness(&witness, &e(random_bytes::<32>())?, &|_| {}))?;
    let proved = Proved { record: e(rec.encode())?, proof, idx: vec![], payee, words: public };
    Ok(proved_json(&proved, 0))
}
