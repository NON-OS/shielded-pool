// NONOS Operating System (AGPL-3.0-or-later)

//! What is refused before any proving: a transfer whose paths do not
//! rebuild the roots it names (a wrong path, or a wrong key, which changes
//! every commitment it owns), whose insert path does not rebuild the root
//! before, that spends a nullifier named spent, a position past its bound,
//! or values that do not balance as `values::values` states it. `wipe`
//! clears the secrets of a witness once it is no longer needed.

use super::input::Transfer;
use super::layout::{public, DEPTH, INSERT_DEPTH, SUB_HEIGHT};
use super::tree::walk;
use super::witness::Witness;
use stark8::Fp;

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
        if x.dummy {
            continue;
        }
        if x.pos >= 1 << DEPTH || x.pos > 8 * w.n + 3 {
            return Err(Refusal::Position(i));
        }
        if walk(w.cm_in(i), x.pos, &x.siblings) != t.root {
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
    Ok(())
}

fn clear(d: &mut [Fp]) {
    for x in d.iter_mut() {
        // SAFETY: `x` is a valid, aligned, exclusive reference; a volatile
        // write keeps the compiler from dropping the store as dead.
        unsafe { core::ptr::write_volatile(x, Fp::ZERO) };
    }
}

/// Clears the spending key, each blinding and seed, and each value of `w`.
pub fn wipe(w: &mut Witness) {
    clear(&mut w.sk);
    for x in w.inputs.iter_mut() {
        clear(&mut x.r);
        clear(&mut x.seed);
        // SAFETY: as in `clear`, for one u64.
        unsafe { core::ptr::write_volatile(&mut x.v, 0) };
    }
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
}
