// SPDX-License-Identifier: AGPL-3.0-or-later

// A fixture writer unwraps and indexes its own constants and stops on a bad
// argument, so those lints are off here only.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::modulo_arithmetic
)]

//! Writes one of the six pinned T1 settlements (`tests/common/scenario.rs`)
//! into each directory named: `settle.json` and `proof.bin`, the same bytes on
//! every run and at any thread count. `contracts/test/vectors/{settle,withdraw,
//! self_insert,deposit,window,reserve}` and
//! `spec/vectors/{settle,withdraw,self_insert,deposit,window,reserve}_t1`
//! are its output; one command writes both copies of a fixture:
//!
//!     cargo run --release --example fixtures -- <settle|withdraw|self_insert|deposit|window|reserve> <dir>...
//!     cargo run --release --example fixtures -- self_insert \
//!         contracts/test/vectors/self_insert spec/vectors/self_insert_t1
//!
//! `reserve` builds a tree of 2^23 - 2^20 subtrees first: minutes and about
//! half a gigabyte.

#[path = "../tests/common/scenario.rs"]
mod scenario;

const USAGE: &str = "usage: fixtures <settle|withdraw|self_insert|deposit|window|reserve> <dir>...";

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let which = args.get(1).and_then(|w| scenario::Which::parse(w)).expect(USAGE);
    let dirs = args.get(2..).filter(|d| !d.is_empty()).expect(USAGE);
    let fx = scenario::build(which);
    let (w, r, p) = (fx.words.len(), fx.record.len(), fx.proof.len());
    for dir in dirs {
        std::fs::create_dir_all(dir).expect("directory");
        std::fs::write(format!("{dir}/settle.json"), &fx.json).expect("settle.json");
        std::fs::write(format!("{dir}/proof.bin"), &fx.proof).expect("proof.bin");
        println!("{}: {w} words, {r}-byte record, {p}-byte proof, written to {dir}", args[1]);
    }
}
