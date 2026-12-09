// SPDX-License-Identifier: AGPL-3.0-or-later

//! The six pinned T1 settlements the real pool accepts (`spec/vectors/settle_t1`,
//! `withdraw_t1`, `self_insert_t1`, `deposit_t1`, `window_t1` and `reserve_t1`), rebuilt with the core
//! (`common/scenario.rs`): the tree and its paths, the record, the 80 public
//! words, the proof and `settle.json`, byte for byte under the deterministic
//! entropy of the fixture, and the copies the pool tests read in
//! `contracts/test/vectors` the same bytes. The reserve fixture takes minutes to
//! build, so it is held to its pinned SHA-256; `examples/fixtures.rs reserve`
//! rebuilds it.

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
use scenario::Which;

fn text(name: &str) -> String {
    let path = format!("{}/../spec/vectors/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn the_settlement_fixture_is_reproduced_word_for_word_and_byte_for_byte() {
    let fx = scenario::build(Which::Settle);
    assert_eq!(fx.words, nums(&vector("settle_t1/settle.json")["words"]));
    assert_eq!(&fx.record[1506 - 1234..], scenario::notes().as_slice());
    assert_eq!(fx.json, text("settle_t1/settle.json"));
    assert_eq!(fx.proof, bytes("settle_t1/proof.bin"));
}

#[test]
fn the_withdrawal_fixture_is_reproduced_word_for_word_and_byte_for_byte() {
    let fx = scenario::build(Which::Withdraw);
    assert_eq!(fx.words, nums(&vector("withdraw_t1/settle.json")["words"]));
    assert_eq!(fx.json, text("withdraw_t1/settle.json"));
    assert_eq!(fx.proof, bytes("withdraw_t1/proof.bin"));
}

#[test]
fn the_self_insert_fixture_is_reproduced_word_for_word_and_byte_for_byte() {
    assert_eq!(Which::parse("self_insert"), Some(Which::SelfInsert));
    let fx = scenario::build(Which::SelfInsert);
    assert_eq!(fx.words, nums(&vector("self_insert_t1/settle.json")["words"]));
    assert_eq!(fx.json, text("self_insert_t1/settle.json"));
    assert_eq!(fx.proof, bytes("self_insert_t1/proof.bin"));
    // The pool tests read the same bytes.
    let pool = format!("{}/../contracts/test/vectors/self_insert", env!("CARGO_MANIFEST_DIR"));
    assert_eq!(std::fs::read_to_string(format!("{pool}/settle.json")).unwrap(), fx.json);
    assert_eq!(std::fs::read(format!("{pool}/proof.bin")).unwrap(), fx.proof);
    // Input 0 is the paid note, inserted at position 0 and spent against R'.
    assert_eq!((fx.words[23], &fx.words[15..19]), (0, &fx.words[19..23]));
    assert!(fx.words[64..68].iter().any(|&x| x != 0) && fx.words[68..80].iter().all(|&x| x == 0));
}

#[test]
fn the_deposit_fixture_is_reproduced_word_for_word_and_byte_for_byte() {
    assert_eq!(Which::parse("deposit"), Some(Which::Deposit));
    let fx = scenario::build(Which::Deposit);
    assert_eq!(fx.words, nums(&vector("deposit_t1/settle.json")["words"]));
    assert_eq!(fx.json, text("deposit_t1/settle.json"));
    assert_eq!(fx.proof, bytes("deposit_t1/proof.bin"));
    let pool = format!("{}/../contracts/test/vectors/deposit", env!("CARGO_MANIFEST_DIR"));
    assert_eq!(std::fs::read(format!("{pool}/proof.bin")).unwrap(), fx.proof);
}

#[test]
fn the_window_fixture_is_reproduced_word_for_word_and_byte_for_byte() {
    assert_eq!(Which::parse("window"), Some(Which::Window));
    let fx = scenario::build(Which::Window);
    assert_eq!(fx.words, nums(&vector("window_t1/settle.json")["words"]));
    assert_eq!(fx.json, text("window_t1/settle.json"));
    assert_eq!(fx.proof, bytes("window_t1/proof.bin"));
    // n = 8,194, R_mem (words 15..19) the root at index 3, not R_old (11..15).
    assert_eq!(fx.words[23], 8194);
    assert_ne!(&fx.words[11..15], &fx.words[15..19]);
    let pool = format!("{}/../contracts/test/vectors/window", env!("CARGO_MANIFEST_DIR"));
    assert_eq!(std::fs::read(format!("{pool}/proof.bin")).unwrap(), fx.proof);
}

#[test]
fn the_reserve_fixture_is_its_pinned_bytes() {
    use sha2::{Digest, Sha256};
    assert_eq!(Which::parse("reserve"), Some(Which::Reserve));
    let hex = |b: &[u8]| Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect::<String>();
    let proof = bytes("reserve_t1/proof.bin");
    assert_eq!(hex(&proof), "b5528a678bce7a0d26648431543906d197755896a6263bc099e486000b5fc5d5");
    let json = text("reserve_t1/settle.json");
    assert_eq!(
        hex(json.as_bytes()),
        "077b3dc2349553b7f446f73f6cd88c421874d1b2066339858a21c5dbc7146f98"
    );
    // n = 2^23 - 2^20, the first count of the reserve band; 100 units out.
    let words = nums(&vector("reserve_t1/settle.json")["words"]);
    assert_eq!((words[23], words[47]), ((1 << 23) - (1 << 20), 100));
    let pool = format!("{}/../contracts/test/vectors/reserve", env!("CARGO_MANIFEST_DIR"));
    assert_eq!(std::fs::read(format!("{pool}/proof.bin")).unwrap(), proof);
}
