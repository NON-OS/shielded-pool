// SPDX-License-Identifier: AGPL-3.0-or-later

//! The two pinned T1 settlements the real pool accepts (`spec/vectors/settle_t1`
//! and `withdraw_t1`), rebuilt with the core (`common/scenario.rs`): the tree and
//! its paths, the record, the 80 public words, the proof and `settle.json`, byte
//! for byte under the deterministic entropy of the fixture.

// A test indexes, unwraps and does plain arithmetic on its own constants.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::arithmetic_side_effects,
    clippy::integer_division,
    clippy::modulo_arithmetic
)]

mod common;
#[path = "common/scenario.rs"]
mod scenario;

use common::{bytes, nums, vector};

fn text(name: &str) -> String {
    let path = format!("{}/../spec/vectors/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn the_settlement_fixture_is_reproduced_word_for_word_and_byte_for_byte() {
    let fx = scenario::build(false);
    assert_eq!(fx.words, nums(&vector("settle_t1/settle.json")["words"]));
    assert_eq!(&fx.record[1506 - 1234..], scenario::notes().as_slice());
    assert_eq!(fx.json, text("settle_t1/settle.json"));
    assert_eq!(fx.proof, bytes("settle_t1/proof.bin"));
}

#[test]
fn the_withdrawal_fixture_is_reproduced_word_for_word_and_byte_for_byte() {
    let fx = scenario::build(true);
    assert_eq!(fx.words, nums(&vector("withdraw_t1/settle.json")["words"]));
    assert_eq!(fx.json, text("withdraw_t1/settle.json"));
    assert_eq!(fx.proof, bytes("withdraw_t1/proof.bin"));
}
