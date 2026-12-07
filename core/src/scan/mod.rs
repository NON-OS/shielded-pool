// SPDX-License-Identifier: AGPL-3.0-or-later

//! The pool as one wallet sees it, rebuilt from public chain data in order.
//!
//! Two kinds of event make the pool's history. A `Pay(index, cm, payment hash)`
//! log queues a commitment; its call carries the asset and the payment
//! ciphertext. A `Transfer(index, record hash)` log settles a record; its call
//! (`settle`, or `handleOps` for an ERC-4337 withdrawal) carries the record and
//! k, the queued leaves it inserts. The shell reads the calls, checks each
//! carried byte string against its logged keccak256 hash, and hands the core
//! the [`Event`]s in chain order.
//!
//! From them the view keeps the note tree, the queue, every note this wallet
//! holds (payments sealed to its X-Wing key, and its own change, found through
//! its outgoing seals), the nullifiers the pool has spent, and the wallet's own
//! sent history. Each record's new root is checked against the tree, so a view
//! that disagrees with the chain is refused rather than proved against. Every
//! wallet reads the same data, so scanning reveals nothing; a seed alone
//! recovers everything ([`View::recover`]).

mod read;

use std::collections::BTreeSet;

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
    /// The asset, from the call.
    pub asset: Asset,
    /// The payment ciphertext, from the call.
    pub payment: Vec<u8>,
}

/// A settled transfer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settled {
    /// The 1,506-byte record, from the call.
    pub record: Vec<u8>,
    /// The queued leaves it inserted, from the call.
    pub k: usize,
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
    queue: Vec<Word>,
    head: u64,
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

    /// Queued leaves not yet inserted, up to the four a transfer takes.
    pub fn ready(&self) -> usize {
        let waiting = u64::try_from(self.queue.len()).unwrap_or(u64::MAX).saturating_sub(self.head);
        usize::try_from(waiting).unwrap_or(QUEUE).min(QUEUE)
    }

    /// The four queue words the next transfer inserts when it takes `k`.
    pub fn window(&self, k: usize) -> Option<[Word; QUEUE]> {
        let head = usize::try_from(self.head).ok()?;
        let taken = self.queue.get(head..head.checked_add(k)?)?;
        let mut out = [[0u8; 32]; QUEUE];
        for (slot, q) in out.iter_mut().zip(taken) {
            *slot = *q;
        }
        (k <= QUEUE).then_some(out)
    }

    /// The notes the next transfer may spend when it takes `k` queued leaves: every
    /// unspent note in the tree, and this wallet's payments among those leaves.
    pub fn spendable(&self, k: usize) -> Vec<Spend> {
        let mut out: Vec<Spend> =
            self.unspent().map(|o| Spend { note: o.note.clone(), position: o.position }).collect();
        let base = self.tree.count().saturating_mul(LEAVES as u64);
        let end = self.head.saturating_add(u64::try_from(k).unwrap_or(0));
        for (index, note) in self.pending.iter().filter(|(i, _)| (self.head..end).contains(i)) {
            let position = base.saturating_add(index.saturating_sub(self.head));
            out.push(Spend { note: note.clone(), position });
        }
        out
    }

    /// The notes this wallet holds in the tree that no settled record has spent.
    pub fn unspent(&self) -> impl Iterator<Item = &Owned> {
        self.owned.iter().filter(|o| !self.spent.contains(&o.nullifier))
    }

    /// This wallet's payments still in the queue, with their queue indices.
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
