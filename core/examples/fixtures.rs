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

//! Writes one of the two pinned T1 settlements (`tests/common/scenario.rs`) into
//! a directory: `settle.json` and `proof.bin`, the same bytes on every run.
//! `contracts/test/vectors/{settle,withdraw}` and
//! `spec/vectors/{settle_t1,withdraw_t1}` are its output.
//!
//!     cargo run --release --example fixtures -- <settle|withdraw> <dir>

#[path = "../tests/common/scenario.rs"]
mod scenario;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (Some(which), Some(dir)) = (args.get(1), args.get(2)) else {
        panic!("usage: fixtures <settle|withdraw> <dir>");
    };
    let withdraw = match which.as_str() {
        "settle" => false,
        "withdraw" => true,
        _ => panic!("usage: fixtures <settle|withdraw> <dir>"),
    };
    let fx = scenario::build(withdraw);
    std::fs::create_dir_all(dir).expect("directory");
    std::fs::write(format!("{dir}/settle.json"), &fx.json).expect("settle.json");
    std::fs::write(format!("{dir}/proof.bin"), &fx.proof).expect("proof.bin");
    let (w, r, p) = (fx.words.len(), fx.record.len(), fx.proof.len());
    println!("{which}: {w} words, {r}-byte record, {p}-byte proof, written to {dir}");
}
