// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reading the pool's events into a view, in chain order.

use super::{Event, Owned, Paid, Sent, Settled, View};
use crate::field::Word;
use crate::keys::Keys;
use crate::note::{hash, Note, ETH};
use crate::payment::{find, seal, split};
use crate::record::Record;
use crate::transfer::QUEUE;
use crate::tree::LEAVES;
use crate::Error;

/// Slot of output 0 in a transfer's subtree; outputs 1 and 2 follow it.
const OUTPUT_AT: u64 = QUEUE as u64;

impl View {
    /// The view of a wallet that reads the pool's whole history with these keys.
    pub fn recover(keys: &Keys, events: impl IntoIterator<Item = Event>) -> Result<View, Error> {
        let mut view = View::default();
        for event in events {
            view.read(keys, &event)?;
        }
        Ok(view)
    }

    /// Reads the next event. An event out of order, or a record whose new root
    /// is not the tree's after its insert, is refused and leaves the view as it was.
    pub fn read(&mut self, keys: &Keys, event: &Event) -> Result<(), Error> {
        match event {
            Event::Paid(p) => self.read_paid(keys, p),
            Event::Settled(s) => self.read_settled(keys, s),
        }
    }

    fn read_paid(&mut self, keys: &Keys, paid: &Paid) -> Result<(), Error> {
        if usize::try_from(paid.index).ok() != Some(self.queue.len()) {
            return Err(Error::History);
        }
        self.queue.push(paid.cm);
        if let Some(note) = find(&paid.payment, keys, &paid.cm, &paid.asset) {
            if note.value > 0 {
                self.pending.push((paid.index, note));
            }
        }
        Ok(())
    }

    fn read_settled(&mut self, keys: &Keys, settled: &Settled) -> Result<(), Error> {
        let rec = Record::decode(&settled.record)?;
        let n = self.tree.count();
        if u64::from(rec.insert_index) != n || settled.k > QUEUE {
            return Err(Error::History);
        }
        let q = self.window(settled.k).ok_or(Error::History)?;
        let base = n.checked_mul(LEAVES as u64).ok_or(Error::History)?;
        let outputs = base.checked_add(OUTPUT_AT).ok_or(Error::History)?;
        let mut found: Vec<(Note, u64, Word)> = Vec::new();
        let (payment, sealed) = split(&rec.notes).ok_or(Error::History)?;
        if let Some(note) = find(payment, keys, &rec.cm[0], &rec.asset) {
            found.push((note, outputs, rec.cm[0]));
        }
        let header = Record::header(&settled.record)?;
        let key = keys.outgoing().seal_key(&header).ok_or(Error::Derive)?;
        let mut sent = None;
        if let Some(values) = seal::open(&key, sealed) {
            let (change, entry) = change(keys, &rec, values, outputs);
            found.extend(change);
            sent = entry;
        }
        let k = u64::try_from(settled.k).map_err(|_| Error::History)?;
        let end = self.head.checked_add(k).ok_or(Error::History)?;
        let inserted = |i: &u64| (self.head..end).contains(i);
        for (i, note) in self.pending.iter().filter(|(i, _)| inserted(i)) {
            let position = base.checked_add(i.saturating_sub(self.head)).ok_or(Error::History)?;
            found.push((note.clone(), position, note.commitment(keys.pk())));
        }
        let [q0, q1, q2, q3] = q;
        let leaves = [q0, q1, q2, q3, rec.cm[0], rec.cm[1], rec.cm[2], [0u8; 32]];
        let mut tree = self.tree.clone();
        if tree.insert(&leaves, !found.is_empty()) != Some(rec.new_root) {
            return Err(Error::History);
        }
        self.tree = tree;
        self.pending.retain(|(i, _)| !(self.head..end).contains(i));
        self.head = end;
        self.sent.extend(sent);
        self.spent.extend(rec.nf);
        for (note, position, cm) in found.into_iter().filter(|(n, _, _)| n.value > 0) {
            let nullifier = hash::nullifier(keys.nk(), &cm, position);
            if !self.owned.iter().any(|o| o.nullifier == nullifier) {
                self.owned.push(Owned { note, position, nullifier });
            }
        }
        Ok(())
    }
}

/// The change of a record whose outgoing seal opened to `values`, kept only
/// where it recomputes to the record's commitments, and the history entry.
fn change(
    keys: &Keys,
    rec: &Record,
    values: [u64; 3],
    at: u64,
) -> (Vec<(Note, u64, Word)>, Option<Sent>) {
    let [_, v1, v2] = values;
    let Some([r1, r2]) = keys.outgoing().blindings(&rec.nf[0], &rec.nf[1], &rec.cm[0]) else {
        return (Vec::new(), None);
    };
    let sent = Sent {
        index: rec.insert_index,
        asset: rec.asset,
        values,
        fees: [rec.relay, rec.tip],
        amounts: [rec.amount_in, rec.amount_out],
        counterparty: rec.counterparty,
    };
    let change = [(rec.asset, v1, r1, rec.cm[1], 1u64), (ETH, v2, r2, rec.cm[2], 2)];
    let notes = change
        .into_iter()
        .map(|(asset, value, r, cm, slot)| (Note { asset, value, r }, at.saturating_add(slot), cm))
        .filter(|(note, _, cm)| note.commitment(keys.pk()) == *cm)
        .collect();
    (notes, Some(sent))
}
