// SPDX-License-Identifier: AGPL-3.0-or-later

//! The 80 public words a transfer's proof is checked against, built exactly as
//! the pool builds them from a record and its own state:
//!
//! | words | what |
//! |---|---|
//! | 0 | chain id |
//! | 1..6, 6..11 | the pool, the payee: five 32-bit limbs each |
//! | 11..15, 15..19, 19..23 | R_old, R_mem, R': four 64-bit limbs each |
//! | 23 | the insert index n |
//! | 24..44 | nf0, nf1, cm0, cm1, cm2 |
//! | 44..48 | relay, tip, amount in, amount out |
//! | 48..51 | the asset: 56, 56 and 48 bits |
//! | 51..56 | the counterparty: five 32-bit limbs |
//! | 56..64 | c = keccak256 of the notes block: eight 32-bit limbs |
//! | 64..80 | the leaves q0..q3 of the pending notes the transfer inserts, zero past the last |
//!
//! Every limb is low first, and every word is below p as it stands.

use stark8::keccak::keccak256;

use crate::field::{from_word, Word};
use crate::note::asset_limbs;
use crate::pool::Pool;
use crate::record::Record;
use crate::transfer::QUEUE;

/// The number of public words.
pub const WORDS: usize = 80;

/// What the pool adds to a record's fields: its own identity, the payee it is
/// called with, the two roots it reads from its ring and the queued leaves it
/// takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Context {
    /// The pool and its chain.
    pub pool: Pool,
    /// The account the relay and tip are paid to.
    pub payee: [u8; 20],
    /// The root at the insert index: the tree before the transfer.
    pub r_old: Word,
    /// The root the memberships are proved against.
    pub r_mem: Word,
    /// The leaves of the pending notes inserted, in the order named, zero
    /// words past the last.
    pub queue: [Word; QUEUE],
}

/// `bytes` as `K` 32-bit limbs, low first.
fn limbs32<const K: usize>(bytes: &[u8]) -> [u64; K] {
    let mut out = [0u64; K];
    for (limb, chunk) in out.iter_mut().zip(bytes.rchunks(4)) {
        let mut b = [0u8; 4];
        b.iter_mut().rev().zip(chunk.iter().rev()).for_each(|(d, s)| *d = *s);
        *limb = u64::from(u32::from_be_bytes(b));
    }
    out
}

/// The public words of `rec` settled under `ctx`.
pub fn words(rec: &Record, ctx: &Context) -> Vec<u64> {
    let mut w = Vec::with_capacity(WORDS);
    w.push(ctx.pool.chain_id);
    w.extend(limbs32::<5>(&ctx.pool.address));
    w.extend(limbs32::<5>(&ctx.payee));
    for d in [&ctx.r_old, &ctx.r_mem, &rec.new_root] {
        w.extend(from_word(d));
    }
    w.push(u64::from(rec.insert_index));
    for d in rec.nf.iter().chain(rec.cm.iter()) {
        w.extend(from_word(d));
    }
    w.extend([rec.relay, rec.tip, rec.amount_in, rec.amount_out]);
    w.extend(asset_limbs(&rec.asset));
    w.extend(limbs32::<5>(&rec.counterparty));
    w.extend(limbs32::<8>(&keccak256(&rec.notes)));
    for q in &ctx.queue {
        w.extend(from_word(q));
    }
    w
}

/// The address in five 32-bit limbs of the words, low first.
pub fn address_at(words: &[u64], at: usize) -> Option<[u8; 20]> {
    let mut out = [0u8; 20];
    for (chunk, i) in out.rchunks_mut(4).zip(at..) {
        let limb = u32::try_from(*words.get(i)?).ok()?;
        chunk.copy_from_slice(&limb.to_be_bytes());
    }
    Some(out)
}

/// The 32-byte word of four 64-bit limbs of the words, low first.
pub fn word_at(words: &[u64], at: usize) -> Option<Word> {
    let mut out = [0u8; 32];
    for (chunk, i) in out.rchunks_mut(8).zip(at..) {
        chunk.copy_from_slice(&words.get(i)?.to_be_bytes());
    }
    Some(out)
}

/// Whether two lists of words are equal, read to the end whatever the first
/// difference. The words are public; reading them all keeps the time of a
/// build the same on every secret, which `ci/ct_build.py` checks.
pub fn same(a: &[u64], b: &[u64]) -> bool {
    let diff = a.iter().zip(b).fold(0u64, |d, (x, y)| d | (x ^ y));
    a.len() == b.len() && core::hint::black_box(diff) == 0
}
