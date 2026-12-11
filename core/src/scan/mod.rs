// SPDX-License-Identifier: AGPL-3.0-or-later

//! The pool as one wallet sees it, rebuilt from public chain data in order.
//!
//! Two kinds of event make the pool's history. A `Pay(index, cm, asset,
//! payment)` log queues a commitment at its queue index and carries the asset
//! and the payment ciphertext. A `Transfer(index, record, idx)` log settles a
//! record and carries it whole, with idx, the queue indices of the pending
//! notes it inserts, in the order of its leaves. The logs carry the bytes
//! themselves, so a wallet needs no transaction input: a call that reaches the
//! pool through another contract reads the same. The shell reads the logs of
//! the pool address and hands the core the [`Event`]s in chain order.
//!
//! From them the view keeps the note tree, the pending notes by queue index
//! (a set: any transfer inserts any of them), every note this wallet
//! holds (payments sealed to its X-Wing key, and its own change, found through
//! its outgoing seals), the nullifiers the pool has spent, and the wallet's own
//! sent history. Each record's new root is checked against the tree, so a view
//! that disagrees with the chain is refused rather than proved against. Every
//! wallet reads the same data, so scanning reveals nothing; a seed alone
//! recovers everything ([`View::recover`]).

mod read;
mod slots;

use std::collections::{BTreeMap, BTreeSet};

use crate::field::Word;
use crate::note::{Asset, Note};
use crate::transfer::{Spend, QUEUE};
use crate::tree::{Tree, LEAVES};

/// A public payment queued by `pay`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paid {
    /// The queue index, from the `Pay` log.
    pub index: u64,
    /// The commitment the pool computed, from the `Pay` log.
    pub cm: Word,
    /// The asset, from the `Pay` log.
    pub asset: Asset,
    /// The payment ciphertext, from the `Pay` log.
    pub payment: Vec<u8>,
}

/// A settled transfer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settled {
    /// The 1,506-byte record, from the `Transfer` log.
    pub record: Vec<u8>,
    /// The queue indices of the notes it inserted, in the order of its
    /// leaves q0..q3, from the `Transfer` log.
    pub idx: Vec<u64>,
}

/// One event of the pool's history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// A queued payment.
    Paid(Paid),
    /// A settled transfer.
    Settled(Settled),
}

/// A note this wallet holds in the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owned {
    /// The note.
    pub note: Note,
    /// Its leaf position.
    pub position: u64,
    /// The nullifier that spends it.
    pub nullifier: Word,
}

/// One transfer this wallet made, from its outgoing seal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    /// The transfer's insert index.
    pub index: u32,
    /// The transfer asset.
    pub asset: Asset,
    /// The three output values: the payment, the change, the ETH change.
    pub values: [u64; 3],
    /// The relay and tip paid.
    pub fees: [u64; 2],
    /// The public deposit and payout.
    pub amounts: [u64; 2],
    /// Their public account.
    pub counterparty: [u8; 20],
}

/// The pool as this wallet sees it.
#[derive(Debug, Clone, Default)]
pub struct View {
    tree: Tree,
    queue: BTreeMap<u64, Word>,
    paid: u64,
    owned: Vec<Owned>,
    pending: Vec<(u64, Note)>,
    spent: BTreeSet<Word>,
    sent: Vec<Sent>,
}

impl View {
    /// The note tree.
    pub fn tree(&self) -> &Tree {
        &self.tree
    }

    /// The queue index of every paid note not yet inserted, lowest first:
    /// those of this wallet and of every other.
    pub fn waiting(&self) -> Vec<u64> {
        self.queue.keys().copied().collect()
    }

    /// The four leaves q0..q3 of a transfer that inserts the pending notes at
    /// `idx`, in that order, zero past the last; None unless `idx` names at
    /// most four distinct pending indices, as the pool requires.
    pub fn window(&self, idx: &[u64]) -> Option<[Word; QUEUE]> {
        let mut out = [[0u8; 32]; QUEUE];
        if idx.len() > QUEUE {
            return None;
        }
        for (j, i) in idx.iter().enumerate() {
            if idx.get(..j)?.contains(i) {
                return None;
            }
            *out.get_mut(j)? = *self.queue.get(i)?;
        }
        Some(out)
    }

    /// The notes of this wallet among the pending ones at `idx`, each at the leaf
    /// position the next transfer gives it when it inserts `idx`: 8n + j for
    /// the j-th index named.
    pub fn inserting(&self, idx: &[u64]) -> Vec<Spend> {
        let base = self.tree.count().saturating_mul(LEAVES as u64);
        let at = |i: &u64| idx.iter().position(|x| x == i);
        let mine = self.pending.iter().filter_map(|(i, n)| at(i).map(|j| (j, n)));
        mine.map(|(j, note)| Spend { note: note.clone(), position: base.saturating_add(j as u64) })
            .collect()
    }

    /// The notes the next transfer may spend when it inserts `idx`: every
    /// unspent note in the tree, and the notes of this wallet among those it
    /// inserts. Spending one of the latter links its payment to the spend
    /// ([`crate::transfer::Speed::Fast`]).
    pub fn spendable(&self, idx: &[u64]) -> Vec<Spend> {
        let mut out: Vec<Spend> =
            self.unspent().map(|o| Spend { note: o.note.clone(), position: o.position }).collect();
        out.extend(self.inserting(idx));
        out
    }

    /// The notes this wallet holds in the tree that no settled record has spent.
    pub fn unspent(&self) -> impl Iterator<Item = &Owned> {
        self.owned.iter().filter(|o| !self.spent.contains(&o.nullifier))
    }

    /// The payments to this wallet not yet inserted, with their queue indices.
    pub fn queued(&self) -> &[(u64, Note)] {
        &self.pending
    }

    /// The total of unspent and queued notes in `asset`.
    pub fn balance(&self, asset: &Asset) -> u128 {
        let held = self.unspent().map(|o| &o.note).chain(self.pending.iter().map(|(_, n)| n));
        held.filter(|n| n.asset == *asset)
            .map(|n| u128::from(n.value))
            .fold(0, u128::saturating_add)
    }

    /// The transfers this wallet made, oldest first.
    pub fn sent(&self) -> &[Sent] {
        &self.sent
    }
}
