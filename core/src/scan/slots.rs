//! The seven notes a settled transfer may hold for this wallet, each worked
//! out whether or not it is there: the payment output, the two change
//! outputs and the four inserted queue leaves. Every slot costs one
//! commitment and one nullifier, and the result is kept under a mask, so the
//! time of reading a transfer does not say which of its notes the wallet
//! holds (NKA-2026-174).

use super::View;
use crate::field::Word;
use crate::keys::Keys;
use crate::note::{hash, Note, ETH};
use crate::record::Record;
use crate::transfer::QUEUE;
use crate::tree::LEAVES;

const _: () = assert!(QUEUE == 4);

/// A candidate note: the note (a zero note when absent), its position, its
/// commitment, its nullifier, and whether the wallet holds it.
pub(super) struct Slot {
    pub note: Note,
    pub position: u64,
    pub nullifier: Word,
    pub mine: bool,
}

fn zero() -> Note {
    Note { asset: ETH, value: 0, r: [0; 3] }
}

fn slot(keys: &Keys, note: Option<Note>, position: u64, cm: Option<Word>, check: bool) -> Slot {
    let found = note.is_some();
    let note = note.unwrap_or_else(zero);
    let own = note.commitment(keys.pk());
    let cm = cm.unwrap_or(own);
    let mine = found & (!check | (own == cm));
    Slot { nullifier: hash::nullifier(keys.nk(), &cm, position), note, position, mine }
}

impl View {
    /// The seven slots of a settled transfer: `paid` the note `find` opened
    /// from its payment, `values` the opened outgoing seal (None when it does
    /// not open). Its subtree starts at leaf 8n, its outputs at 8n + 4.
    pub(super) fn slots(
        &self,
        keys: &Keys,
        rec: &Record,
        idx: &[u64],
        paid: Option<Note>,
        values: Option<[u64; 3]>,
    ) -> [Slot; 7] {
        let base = u64::from(rec.insert_index).saturating_mul(LEAVES as u64);
        let outputs = base.saturating_add(QUEUE as u64);
        let blind = keys.outgoing().blindings(&rec.nf[0], &rec.nf[1], &rec.cm[0]);
        let [_, v1, v2] = values.unwrap_or([0; 3]);
        let [r1, r2] = blind.unwrap_or([[0; 3]; 2]);
        let ok = values.is_some() & blind.is_some();
        let change = |asset, value, r| ok.then_some(Note { asset, value, r });
        // The whole pending list is read for each index, a match or not.
        let pending = |j: usize| {
            let i = idx.get(j);
            self.pending.iter().fold(None, |acc, (p, n)| {
                let c = Some(n.clone());
                if Some(p) == i {
                    c
                } else {
                    acc
                }
            })
        };
        let at = |k: u64| outputs.saturating_add(k);
        let q = |j: usize| slot(keys, pending(j), base.saturating_add(j as u64), None, false);
        [
            slot(keys, paid, outputs, Some(rec.cm[0]), false),
            slot(keys, change(rec.asset, v1, r1), at(1), Some(rec.cm[1]), true),
            slot(keys, change(ETH, v2, r2), at(2), Some(rec.cm[2]), true),
            q(0),
            q(1),
            q(2),
            q(3),
        ]
    }
}
