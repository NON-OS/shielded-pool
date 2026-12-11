// SPDX-License-Identifier: AGPL-3.0-or-later

//! `fill`: every wallet moved to a later count of the pool.
//!
//! The transfers that fill the gap spend nothing and pay no one: each is a
//! record with three random outputs whose new root is the tree after its
//! insert, as the pool would have recorded it. The script sets the count and
//! the root of the pool on the local node to match, so a transfer can be
//! settled where the ring of 8,192 roots has turned over, without eight
//! thousand proofs.

use serde_json::{json, Value};
use shielded_pool_core::field::{random_limbs, to_word, Word};
use shielded_pool_core::note::ETH;
use shielded_pool_core::payment::NOTES;
use shielded_pool_core::record::Record;
use shielded_pool_core::scan::{Event, Settled};

use crate::json::{e, hex, num};
use crate::state::State;

pub const ZERO: Word = [0u8; 32];

fn random_word() -> Result<Word, String> {
    Ok(to_word(&e(random_limbs())?))
}

/// A record of `count` that moves no value, with these outputs and new root.
pub fn record(
    count: u64,
    root_index: u64,
    new_root: Word,
    cm: [Word; 3],
) -> Result<Record, String> {
    let (n, i) = (e(u32::try_from(count))?, e(u32::try_from(root_index))?);
    let nf = [random_word()?, random_word()?];
    let notes = vec![0u8; NOTES];
    let none = (0, 0, ETH, 0, 0, [0u8; 20]);
    let (relay, tip, asset, amount_in, amount_out, counterparty) = none;
    let (insert_index, root_index) = (n, i);
    Ok(Record {
        insert_index,
        root_index,
        new_root,
        nf,
        cm,
        notes,
        relay,
        tip,
        asset,
        amount_in,
        amount_out,
        counterparty,
    })
}

pub fn fill(state: &mut State, req: &Value) -> Result<Value, String> {
    let to = num(req, "to")?;
    let first = state.wallets.values().next().ok_or("no wallet")?;
    let mut tree = first.view.tree().clone();
    while tree.count() < to {
        let n = tree.count();
        let cm = [random_word()?, random_word()?, random_word()?];
        let leaves = [ZERO, ZERO, ZERO, ZERO, cm[0], cm[1], cm[2], ZERO];
        let new_root = tree.insert(&leaves, false).ok_or("the tree is full")?;
        let filler = e(record(n, n, new_root, cm)?.encode())?;
        state.read(Event::Settled(Settled { record: filler, idx: vec![] }))?;
    }
    Ok(json!({ "count": tree.count(), "root": hex(&tree.root()) }))
}
