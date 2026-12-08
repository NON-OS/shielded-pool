// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reading the pool's events into a view, in chain order.

use super::{Event, Owned, Paid, Sent, Settled, View};
use crate::keys::Keys;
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
        if paid.index != self.paid || paid.cm == [0u8; 32] {
            return Err(Error::History);
        }
        self.paid = paid.index.checked_add(1).ok_or(Error::History)?;
        self.queue.insert(paid.index, paid.cm);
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
        if u64::from(rec.insert_index) != n {
            return Err(Error::History);
        }
        let q = self.window(&settled.idx).ok_or(Error::History)?;
        // Its leaves, 8n .. 8n + 7, fit a u64 (slots.rs reads them).
        n.checked_mul(LEAVES as u64)
            .and_then(|b| b.checked_add(OUTPUT_AT))
            .ok_or(Error::History)?;
        let (payment, sealed) = split(&rec.notes).ok_or(Error::History)?;
        // The same work for every transfer, its notes of the wallet or not:
        // the payment and the outgoing seal are opened, and all seven slots
        // are worked out (slots.rs); only the keeping below is under `mine`.
        let paid = find(payment, keys, &rec.cm[0], &rec.asset);
        let header = Record::header(&settled.record)?;
        let key = keys.outgoing().seal_key(&header).ok_or(Error::Derive)?;
        let values = seal::open(&key, sealed);
        let slots = self.slots(keys, &rec, &settled.idx, paid, values);
        let found = slots.iter().fold(false, |a, s| a | s.mine);
        let [q0, q1, q2, q3] = q;
        let leaves = [q0, q1, q2, q3, rec.cm[0], rec.cm[1], rec.cm[2], [0u8; 32]];
        let mut tree = self.tree.clone();
        if tree.insert(&leaves, found) != Some(rec.new_root) {
            return Err(Error::History);
        }
        self.tree = tree;
        self.pending.retain(|(i, _)| !settled.idx.contains(i));
        self.queue.retain(|i, _| !settled.idx.contains(i));
        // Room for one entry either way, so only an opened seal writes it.
        self.sent.reserve(1);
        self.sent.extend(values.map(|values| sent(&rec, values)));
        self.spent.extend(rec.nf);
        // Room for every slot, so a push never allocates on its own path.
        self.owned.reserve(slots.len());
        for s in slots {
            let fresh = !self.owned.iter().fold(false, |a, o| a | (o.nullifier == s.nullifier));
            if s.mine & (s.note.value > 0) & fresh {
                self.owned.push(Owned {
                    note: s.note,
                    position: s.position,
                    nullifier: s.nullifier,
                });
            }
        }
        Ok(())
    }
}

/// What the wallet sent in a transfer whose outgoing seal it opened.
fn sent(rec: &Record, values: [u64; 3]) -> Sent {
    Sent {
        index: rec.insert_index,
        asset: rec.asset,
        values,
        fees: [rec.relay, rec.tip],
        amounts: [rec.amount_in, rec.amount_out],
        counterparty: rec.counterparty,
    }
}
