// SPDX-License-Identifier: AGPL-3.0-or-later

//! Building a planned transfer: the record the pool reads and the witness the
//! prover proves.
//!
//! The order follows the dependencies. Each input's nullifier comes first (a
//! dummy's from a fresh seed); then output 0 under a fresh blinding, the change
//! blindings from the outgoing key and `nf0 || nf1 || cm0`, and the subtree
//! `[q0..q3, cm0, cm1, cm2, 0]`, q0..q3 the pending notes the plan names; then
//! the paths, in the tree after the insert when an input is a note this
//! transfer inserts (the record then names root index n + 1, which only a
//! [`super::Speed::Fast`] plan does); then the header, the outgoing seal under
//! the key of the header,
//! and the payment ciphertext. The build refuses unless the record's public
//! words are exactly the witness's.

use air8::shield::witness::{Input, Output, Witness};
use stark8::Fp;

use super::{Plan, Recipient};
use crate::field::{digest, random_blind, random_limbs, Limbs, Word};
use crate::keys::Keys;
use crate::note::{asset_limbs, hash, ETH};
use crate::payment::{seal, xwing, Opening, NOTES};
use crate::pool::Pool;
use crate::record::Record;
use crate::scan::View;
use crate::tree::{Tree, DEPTH, LEAVES};
use crate::words::{words, Context};
use crate::Error;

/// A built transfer, ready to prove. The witness's secrets are overwritten on drop.
pub struct Built {
    /// The 1,506-byte record.
    pub record: Vec<u8>,
    /// Its 80 public words, which the witness gives too.
    pub words: Vec<u64>,
    /// The queue indices of the pending notes the settlement inserts.
    pub idx: Vec<u64>,
    /// The account the relay and tip go to.
    pub payee: [u8; 20],
    pub(super) witness: Witness,
}

impl Drop for Built {
    fn drop(&mut self) {
        let w = &mut self.witness;
        w.sk = [Fp::ZERO; 4];
        w.inputs.iter_mut().for_each(|x| (x.r, x.seed) = ([Fp::ZERO; 3], [Fp::ZERO; 4]));
        core::hint::black_box(&mut self.witness);
    }
}

/// Input `slot` for the prover, its path read from `tree`.
fn input(plan: &Plan, slot: usize, seed: &Limbs, tree: &Tree) -> Result<Input, Error> {
    let Some(spend) = plan.inputs.get(slot).and_then(Option::as_ref) else {
        let siblings = vec![[Fp::ZERO; 4]; DEPTH];
        return Ok(Input {
            dummy: true,
            v: 0,
            r: [Fp::ZERO; 3],
            pos: 0,
            siblings,
            seed: digest(seed),
        });
    };
    let path = tree.path(spend.position).ok_or(Error::Path)?;
    Ok(Input {
        dummy: false,
        v: spend.note.value,
        r: spend.note.r.map(Fp::new),
        pos: spend.position,
        siblings: path.iter().map(digest).collect(),
        seed: [Fp::ZERO; 4],
    })
}

/// Input `slot`'s nullifier, and the seed a dummy's is made from.
fn nullifier(keys: &Keys, plan: &Plan, slot: usize) -> Result<(Word, Limbs), Error> {
    let Some(spend) = plan.inputs.get(slot).and_then(Option::as_ref) else {
        let seed = random_limbs()?;
        return Ok((hash::dummy_nullifier(&seed), seed));
    };
    if spend.note.asset != if slot == 0 { plan.asset } else { ETH } {
        return Err(Error::Shape);
    }
    let cm = spend.note.commitment(keys.pk());
    Ok((hash::nullifier(keys.nk(), &cm, spend.position), [0; 4]))
}

/// The record and witness of `plan`, settled at the view's next index on `pool`
/// with its relay and tip paid to `payee`.
pub fn build(
    keys: &Keys,
    view: &View,
    plan: &Plan,
    pool: Pool,
    payee: [u8; 20],
) -> Result<Built, Error> {
    if !plan.balanced() || (plan.amount_in > 0 && plan.amount_out > 0) {
        return Err(Error::Unbalanced);
    }
    let tree = view.tree();
    let n = tree.count();
    let queue = view.window(&plan.idx).ok_or(Error::Shape)?;
    let (nf0, seed0) = nullifier(keys, plan, 0)?;
    let (nf1, seed1) = nullifier(keys, plan, 1)?;
    let to = match &plan.recipient {
        Recipient::Own => keys.address()?,
        Recipient::To(a) => a.clone(),
    };
    let [v0, v1, v2] = plan.values;
    let opening = Opening { r: random_blind()?, value: v0 };
    let t0 = hash::tag(&to.pk, &opening.r);
    let cm0 = hash::commit(&t0, v0, &plan.asset);
    let [rho1, rho2] = keys.outgoing().blindings(&nf0, &nf1, &cm0).ok_or(Error::Seal)?;
    let (t1, t2) = (hash::tag(keys.pk(), &rho1), hash::tag(keys.pk(), &rho2));
    let cm = [cm0, hash::commit(&t1, v1, &plan.asset), hash::commit(&t2, v2, &ETH)];
    let [q0, q1, q2, q3] = queue;
    let mut after = tree.clone();
    let new_root = after.insert(&[q0, q1, q2, q3, cm[0], cm[1], cm[2], [0; 32]], true);
    let new_root = new_root.ok_or(Error::Range)?;
    let first = n.checked_mul(LEAVES as u64).ok_or(Error::Range)?;
    let fresh = plan.inputs.iter().flatten().any(|s| s.position >= first);
    let index = u32::try_from(n).map_err(|_| Error::Range)?;
    let mut rec = Record {
        insert_index: index,
        root_index: if fresh { index.checked_add(1).ok_or(Error::Range)? } else { index },
        new_root,
        nf: [nf0, nf1],
        cm,
        relay: plan.relay,
        tip: plan.tip,
        asset: plan.asset,
        amount_in: plan.amount_in,
        amount_out: plan.amount_out,
        counterparty: plan.counterparty,
        notes: vec![0u8; NOTES],
    };
    let header = Record::header(&rec.encode()?)?;
    let key = keys.outgoing().seal_key(&header).ok_or(Error::Seal)?;
    let sealed = seal::seal(&key, &plan.values).ok_or(Error::Seal)?;
    rec.notes = xwing::seal(&opening, &to.encapsulation_key()?, &cm0)?;
    rec.notes.extend_from_slice(&sealed);
    let record = rec.encode()?;
    let r_mem = if fresh { new_root } else { tree.root() };
    let ctx = Context { pool, payee, r_old: tree.root(), r_mem, queue };
    let words = words(&rec, &ctx);
    let paths = if fresh { &after } else { tree };
    let both_dummy = plan.inputs.iter().all(Option::is_none);
    // The words the circuit only binds; R_mem too when no path reads it.
    let free = (0..11).chain(51..64).chain(if both_dummy { 15..19 } else { 0..0 });
    let witness = Witness {
        sk: digest(keys.sk()),
        asset: asset_limbs(&plan.asset).map(Fp::new),
        inputs: [input(plan, 0, &seed0, paths)?, input(plan, 1, &seed1, paths)?],
        outputs: [(t0, v0), (t1, v1), (t2, v2)].map(|(t, v)| Output { t: digest(&t), v }),
        n,
        insert_siblings: tree.insert_siblings().iter().map(digest).collect(),
        queue: queue.map(|q| digest(&crate::field::from_word(&q))),
        bound: free.filter_map(|i| words.get(i).map(|&w| (i, w))).collect(),
        fee: plan.relay,
        tip: plan.tip,
        amount_in: plan.amount_in,
        amount_out: plan.amount_out,
    };
    if !crate::words::same(&witness.words(), &words) {
        return Err(Error::Words);
    }
    Ok(Built { record, words, idx: plan.idx.clone(), payee, witness })
}
