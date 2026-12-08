// SPDX-License-Identifier: AGPL-3.0-or-later

//! One tree depth everywhere: the contract (`tree.vy`), the transfer
//! statement the verifier checks (`air8`), the wallet core, the NPW1 input
//! of the browser prover (its header carries the depth, and the prover
//! refuses any other), and the Lean model of the contract (`Contract.lean`).

use std::path::Path;

fn read(rel: &str) -> Result<String, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(rel);
    std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The number after `prefix` on the line that starts with it.
fn constant(text: &str, prefix: &str) -> Result<usize, String> {
    text.lines()
        .find_map(|l| l.strip_prefix(prefix))
        .and_then(|rest| rest.trim().parse().ok())
        .ok_or_else(|| format!("no line `{prefix} <n>`"))
}

#[test]
fn every_part_has_the_same_tree_depth() -> Result<(), String> {
    let vy = constant(&read("contracts/src/tree.vy")?, "DEPTH: constant(uint256) =")?;
    let lean = constant(&read("formal/ShieldedPool/Contract.lean")?, "def DEPTH : Nat :=")?;
    let air = air8::shield::layout::DEPTH;
    let core = shielded_pool_core::tree::DEPTH;
    let npw = air8::shield::encode::encode(&air8::shield::user::transfer());
    let wasm = npw.get(6).copied().map(usize::from).ok_or("an NPW1 header")?;
    let all =
        [("tree.vy", vy), ("Contract.lean", lean), ("air8", air), ("core", core), ("NPW1", wasm)];
    if all.iter().any(|&(_, d)| d != 26) {
        return Err(format!("the depths differ: {all:?}"));
    }
    let insert = air8::shield::layout::INSERT_DEPTH;
    if shielded_pool_core::tree::INSERT_DEPTH != insert || insert != 26 - 3 {
        return Err(format!("the insert depth is not 23: {insert}"));
    }
    Ok(())
}
