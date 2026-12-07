// SPDX-License-Identifier: AGPL-3.0-or-later

//! The NØNOS Shielded Pool wallet core.
//!
//! The NØNOS Shielded Pool keeps private balances in ETH and any ERC-20 in one on-chain pool. A
//! transfer spends up to two notes and creates three, and its transparent STARK
//! proof (format 8, the T1 parameter set) is verified by the pool in the same
//! transaction. Anyone pays a private address with the pool's public `pay`; the
//! pool computes the commitment of that note and queues it at the next queue index,
//! and each proved transfer inserts up to four pending notes, named by queue
//! index, with its own three outputs as one 8-leaf subtree.
//!
//! The modules follow the life of a note:
//!
//! - [`keys`]: the seed phrase, the spend key and its derived keys, the X-Wing
//!   receiving key, the outgoing key and the address text;
//! - [`note`]: owner tags, commitments, nullifiers, assets and value units;
//! - [`payment`]: the payment ciphertext a recipient opens and the sender's
//!   outgoing seal, which together are a record's notes block;
//! - [`tree`]: the note tree, its roots and the paths a spend proves;
//! - [`record`] and [`words`]: the bytes the pool reads and the 80 public words
//!   its verifier checks;
//! - [`transfer`]: planning, building and proving a transfer;
//! - [`account`]: the ERC-4337 operation that submits a withdrawal gaslessly;
//! - [`scan`]: finding this wallet's notes in the pool's history, and recovery
//!   from the seed alone.
//!
//! The core opens no connection: it builds bytes and request bodies, and the
//! shell around it sends them.

// Tests index, unwrap and do plain arithmetic on their own constants; the
// library build is held to the full lint set.
#![cfg_attr(
    test,
    allow(
        clippy::arithmetic_side_effects,
        clippy::indexing_slicing,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::integer_division,
        clippy::modulo_arithmetic
    )
)]

pub mod account;
mod error;
pub mod field;
pub mod keys;
pub mod note;
pub mod payment;
pub mod pool;
pub mod record;
pub mod scan;
pub mod transfer;
pub mod tree;
pub mod words;

pub use error::Error;
