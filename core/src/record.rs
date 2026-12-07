// SPDX-License-Identifier: AGPL-3.0-or-later

//! A transfer's record: the fixed 1,506 bytes the pool reads.
//!
//! A 272-byte header of fourteen packed big-endian fields, then the 1,234-byte
//! notes block. No byte is padding, so the header has one encoding:
//!
//! | field | bytes | | field | bytes |
//! |---|---|---|---|---|
//! | insert index n | 4 | | relay | 8 |
//! | root index | 4 | | tip | 8 |
//! | new root R' | 32 | | asset | 20 |
//! | nf0, nf1 | 32 each | | amount in | 8 |
//! | cm0, cm1, cm2 | 32 each | | amount out | 8 |
//! | | | | counterparty | 20 |
//!
//! Indices are below [`INDEX_LIMIT`], values below 2^61 units, digests canonical words, and
//! a record deposits or pays out, never both. `decode` refuses every byte string
//! the pool refuses for its shape, and `encode` is its inverse.

use crate::field::{canonical, Word};
use crate::note::Asset;
use crate::payment::NOTES;
use crate::pool::VALUE_LIMIT;
use crate::Error;

/// Bytes in the packed header.
pub const HEADER: usize = 272;
/// Bytes in a record.
pub const RECORD: usize = HEADER + NOTES;
/// Every index is below the number of 8-leaf subtrees in the tree,
/// [`crate::tree::SUBTREES`].
pub const INDEX_LIMIT: u32 = 1 << crate::tree::INSERT_DEPTH;

/// A record's fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// The index n of the 8-leaf subtree the transfer inserts: the pool's count.
    pub insert_index: u32,
    /// The ring index of the root its memberships use, or n + 1 for its own R'.
    pub root_index: u32,
    /// The root after the insert.
    pub new_root: Word,
    /// The two nullifiers.
    pub nf: [Word; 2],
    /// The three output commitments.
    pub cm: [Word; 3],
    /// The relay fee, paid to the payee (the submitter).
    pub relay: u64,
    /// The tip, paid to the payee with the relay.
    pub tip: u64,
    /// The transfer asset.
    pub asset: Asset,
    /// The public deposit, taken from the counterparty.
    pub amount_in: u64,
    /// The public payout, paid to the counterparty.
    pub amount_out: u64,
    /// The public account a deposit comes from or a payout goes to.
    pub counterparty: [u8; 20],
    /// The notes block: the payment ciphertext, then the outgoing seal.
    pub notes: Vec<u8>,
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        let (head, rest) = self.0.split_at_checked(N).ok_or(Error::Record)?;
        self.0 = rest;
        head.try_into().map_err(|_| Error::Record)
    }
    fn index(&mut self) -> Result<u32, Error> {
        let v = u32::from_be_bytes(self.take()?);
        (v < INDEX_LIMIT).then_some(v).ok_or(Error::Record)
    }
    fn value(&mut self) -> Result<u64, Error> {
        let v = u64::from_be_bytes(self.take()?);
        (v < VALUE_LIMIT).then_some(v).ok_or(Error::Record)
    }
    fn word(&mut self) -> Result<Word, Error> {
        let w: Word = self.take()?;
        canonical(&w).then_some(w).ok_or(Error::Record)
    }
}

impl Record {
    /// The fields of a record, refused as the pool refuses it.
    pub fn decode(raw: &[u8]) -> Result<Record, Error> {
        if raw.len() != RECORD {
            return Err(Error::Record);
        }
        let mut r = Reader(raw);
        let rec = Record {
            insert_index: r.index()?,
            root_index: r.index()?,
            new_root: r.word()?,
            nf: [r.word()?, r.word()?],
            cm: [r.word()?, r.word()?, r.word()?],
            relay: r.value()?,
            tip: r.value()?,
            asset: r.take()?,
            amount_in: r.value()?,
            amount_out: r.value()?,
            counterparty: r.take()?,
            notes: r.0.to_vec(),
        };
        if rec.amount_in != 0 && rec.amount_out != 0 {
            return Err(Error::Record);
        }
        Ok(rec)
    }

    /// The bytes the pool reads; refused when `decode` would refuse them.
    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        let mut out = Vec::with_capacity(RECORD);
        out.extend_from_slice(&self.insert_index.to_be_bytes());
        out.extend_from_slice(&self.root_index.to_be_bytes());
        for w in [&self.new_root, &self.nf[0], &self.nf[1], &self.cm[0], &self.cm[1], &self.cm[2]] {
            out.extend_from_slice(w);
        }
        out.extend_from_slice(&self.relay.to_be_bytes());
        out.extend_from_slice(&self.tip.to_be_bytes());
        out.extend_from_slice(&self.asset);
        out.extend_from_slice(&self.amount_in.to_be_bytes());
        out.extend_from_slice(&self.amount_out.to_be_bytes());
        out.extend_from_slice(&self.counterparty);
        out.extend_from_slice(&self.notes);
        Record::decode(&out)?;
        Ok(out)
    }

    /// The packed header of an encoded record.
    pub fn header(raw: &[u8]) -> Result<[u8; HEADER], Error> {
        raw.get(..HEADER).and_then(|h| h.try_into().ok()).ok_or(Error::Record)
    }
}
