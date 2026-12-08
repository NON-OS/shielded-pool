// SPDX-License-Identifier: AGPL-3.0-or-later

//! What carries a note to its holder.
//!
//! A public `pay` carries one payment ciphertext ([`xwing`], 1,186 bytes) with
//! the three-lane blinding and the value of the note. The record of a transfer
//! carries the notes block, 1,234 bytes: the payment ciphertext of output 0 to its recipient,
//! then the outgoing seal ([`seal`], 48 bytes) of all three output values to the
//! sender. Outputs 1 and 2 are the sender's change; their blindings derive from
//! the sender's outgoing key and the record, so they need no ciphertext. The
//! pool hashes the notes block into the public words and never reads it.

mod pay;
pub mod seal;
pub mod xwing;

pub use pay::{pay, Pay};
pub use seal::SEAL;
pub use xwing::{Opening, Refusal, PAYMENT};

use crate::field::Word;
use crate::keys::Keys;
use crate::note::{Asset, Note};

/// Bytes in a record's notes block.
pub const NOTES: usize = PAYMENT + SEAL;

/// The note in a payment ciphertext, if it is one to these keys: it opens, and
/// its blinding and value recompute, under this wallet's public key, to the
/// commitment `cm` of `asset`. Anything else is another wallet's or no note.
pub fn find(blob: &[u8], keys: &Keys, cm: &Word, asset: &Asset) -> Option<Note> {
    // The commitment is computed whether the payment opens or not, so the
    // time of a refusal and of a match are the same work (NKA-2026-174).
    let opening = xwing::open(blob, keys.receive(), cm);
    let opened = opening.is_ok();
    let (value, r) = opening.map(|o| (o.value, o.r)).unwrap_or((0, [0; 3]));
    let note = Note { asset: *asset, value, r };
    let matches = note.commitment(keys.pk()) == *cm;
    (opened & matches).then_some(note)
}

/// The payment ciphertext and the outgoing seal of a notes block.
pub fn split(notes: &[u8]) -> Option<(&[u8], &[u8])> {
    (notes.len() == NOTES).then(|| notes.split_at(PAYMENT))
}
