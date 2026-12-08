// NONOS Operating System (AGPL-3.0-or-later)

//! What is refused before any proving: a transfer whose paths do not
//! rebuild the roots it names (a wrong path, or a wrong key, which changes
//! every commitment it owns), whose insert path does not rebuild the root
//! before, that spends a nullifier named spent, a position past its bound,
//! values that do not balance as `values::values` states it, or a public
//! word past the range a proof carries. `wipe` clears the secrets of a
//! witness once it is no longer needed.

use super::input::Transfer;
use super::layout::{public, DEPTH, INSERT_DEPTH, SUB_HEIGHT, VALUE_LIMIT};
use super::tree::walk;
pub use super::wipe::wipe;

/// Why a transfer is refused. `code` is its number in the wasm export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Not NPW1 at depth 26 (`input::parse`).
    Format,
    /// Input i: its path does not rebuild the note root.
    Path(usize),
    /// The insert path does not rebuild the root before the insert.
    Insert,
    /// Input i: its nullifier is named spent.
    Spent(usize),
    /// Input i: its position is past 8n + 3, or past the tree.
    Position(usize),
    /// The values do not balance.
    Values,
    /// A public amount at or past 2^61, or an asset limb past its bits: a
    /// public word no proof carries.
    Range,
}

impl Refusal {
    pub fn code(self) -> u32 {
        match self {
            Refusal::Format => 1,
            Refusal::Path(i) => 2 + i as u32,
            Refusal::Insert => 4,
            Refusal::Spent(i) => 5 + i as u32,
            Refusal::Position(i) => 7 + i as u32,
            Refusal::Values => 9,
            Refusal::Range => 11,
        }
    }
}

/// Ok if `t` may be proved, or why not.
pub fn check(t: &Transfer) -> Result<(), Refusal> {
    let w = &t.w;
    if w.n >= 1 << INSERT_DEPTH {
        return Err(Refusal::Insert);
    }
    for (i, x) in w.inputs.iter().enumerate() {
        // Both checks run for a dummy too, so its time is the time of a
        // note; only the outcome is ignored for it.
        let far = (x.pos >= 1 << DEPTH) | (x.pos > 8 * w.n + 3);
        let off = walk(w.cm_in(i), x.pos, &x.siblings) != t.root;
        if !x.dummy & far {
            return Err(Refusal::Position(i));
        }
        if !x.dummy & off {
            return Err(Refusal::Path(i));
        }
    }
    let empty = stark8::poseidon2::zeros(SUB_HEIGHT)[SUB_HEIGHT];
    if walk(empty, w.n, &w.insert_siblings) != t.root_old {
        return Err(Refusal::Insert);
    }
    for i in 0..2 {
        if t.spent.contains(&w.nf(i)) {
            return Err(Refusal::Spent(i));
        }
    }
    let v = |i: usize| w.inputs[i].v as i128;
    let o = |j: usize| w.outputs[j].v as i128;
    let a = v(0) + w.amount_in as i128 - o(0) - o(1) - w.amount_out as i128;
    let b = v(1) - o(2) - w.fee as i128 - w.tip as i128;
    let token = w.asset.iter().any(|x| x.value() != 0);
    let balanced = if token { a == 0 && b == 0 } else { a + b == 0 };
    if !balanced || w.bound.iter().any(|&(i, _)| i >= public::WORDS) {
        return Err(Refusal::Values);
    }
    if !in_range(&w.words()) {
        return Err(Refusal::Range);
    }
    Ok(())
}

/// Whether the public words are in the range a proof carries: each amount
/// below 2^61, each asset limb within its bits (`TransferAir::new`).
fn in_range(words: &[u64]) -> bool {
    let amounts = [
        public::FEE,
        public::TIP,
        public::AMOUNT_IN,
        public::AMOUNT_OUT,
    ];
    amounts.iter().all(|&i| words[i] < VALUE_LIMIT)
        && (0..3).all(|i| words[public::ASSET + i] >> public::ASSET_BITS[i] == 0)
}
