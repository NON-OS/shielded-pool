// NONOS Operating System (AGPL-3.0-or-later)

//! The v4 transfer AIR: v3's transitions on every row (each lane's
//! Poseidon2 step, the registers held, the accumulators held off load rows,
//! every bit boolean, a dummy's value zero, the range check's doubling) and
//! the v4 row rules.

use super::layout::*;
use crate::p2::{self, LOAD};

/// The periodic columns after p2's: the last row of a 64-row segment, and
/// its first three rows (whose bits are zero, so a value is below 2^61).
const LAST: usize = p2::PERIODIC;
const HEAD: usize = p2::PERIODIC + 1;
use alloc::vec::Vec;
use stark8::air::{Air, Boundary};
use stark8::field::Field;
use stark8::Fp;

pub struct TransferAir {
    pub words: Vec<u64>,
    /// The row rules, compiled once (`expr::Program`).
    program: super::expr::Program,
    sets: Vec<Vec<usize>>,
    which: Vec<usize>,
    log_rows: u32,
}

impl TransferAir {
    /// `new` on 2^log_rows rows (`layout::log_rows_for`).
    pub fn with_log_rows(words: &[u64], log_rows: u32) -> Option<TransferAir> {
        let mut air = TransferAir::new(words)?;
        if log_rows < LOG_ROWS || BLOCKS > 1 << (log_rows - 5) {
            return None;
        }
        air.log_rows = log_rows;
        Some(air)
    }

    /// The AIR for the 80 public words; None if any is not below p, the fee,
    /// tip or a public amount is not below 2^61 (`VALUE_LIMIT`), an asset
    /// limb is not below its width (so the limbs of the address are unique), or
    /// the two nullifiers are equal: one note spent as both inputs.
    pub fn new(words: &[u64]) -> Option<TransferAir> {
        let amounts = [public::FEE, public::TIP, public::AMOUNT_IN, public::AMOUNT_OUT];
        let limbs = (0..3).all(|i| {
            words
                .get(public::ASSET + i)
                .is_some_and(|&x| x >> public::ASSET_BITS[i] == 0)
        });
        let ok = words.len() == public::WORDS
            && words.iter().all(|&w| w < stark8::fp::P)
            && amounts.iter().all(|&i| words[i] < VALUE_LIMIT)
            && limbs
            && words.get(public::NF[0]..public::NF[1]) != words.get(public::NF[1]..public::CM[0]);
        if !ok {
            return None;
        }
        let (exprs, sets, which) = super::instantiate(words);
        Some(TransferAir {
            words: words.to_vec(),
            program: super::expr::Program::new(&exprs),
            sets,
            which,
            log_rows: LOG_ROWS,
        })
    }
}

impl Air for TransferAir {
    fn width(&self) -> usize {
        COLUMNS
    }
    fn log_rows(&self) -> u32 {
        self.log_rows
    }
    fn max_degree(&self) -> usize {
        8
    }
    fn constraints(&self) -> usize {
        TRANSITIONS
    }
    fn eval<F: Field>(&self, cur: &[F], next: &[F], per: &[F], out: &mut [F]) {
        transitions(cur, next, per, out)
    }
    fn periodic(&self) -> Vec<Vec<Fp>> {
        periodic()
    }
    fn row_sets(&self) -> Vec<Vec<usize>> {
        self.sets.clone()
    }
    fn row_constraints(&self) -> Vec<usize> {
        self.which.clone()
    }
    fn eval_rows<F: Field>(&self, cur: &[F], next: &[F], _: &[F], out: &mut [F]) {
        self.program.eval(cur, next, out);
    }
    fn boundaries(&self) -> Vec<Boundary> {
        boundaries()
    }
    fn statement(&self) -> Vec<u8> {
        let mut s = b"NONOS-TRANSFER-8-V4".to_vec();
        s.extend(self.words.iter().flat_map(|w| w.to_be_bytes()));
        s
    }
}

/// The transitions on every row: each lane's Poseidon2 step, the registers held, the accumulators held off load rows, every bit
/// boolean, a dummy's value zero, the range check's doubling.
pub const TRANSITIONS: usize = 16 + REGISTERS.len() + 4 + 5 + 2 + 3;

pub fn transitions<F: Field>(cur: &[F], next: &[F], per: &[F], out: &mut [F]) {
    for (l, &at) in LANE.iter().enumerate() {
        p2::constraints(&cur[at..], &next[at..], per, &mut out[8 * l..8 * l + 8]);
    }
    let mut o = 16;
    for &c in &REGISTERS {
        out[o] = next[c] - cur[c];
        o += 1;
    }
    let held = F::ONE - per[LOAD];
    for c in [ACC[0], WT[0], ACC[1], WT[1]] {
        out[o] = held * (next[c] - cur[c]);
        o += 1;
    }
    for c in [BIT[0], BIT[1], DUMMY[0], DUMMY[1], RBIT] {
        out[o] = cur[c] * (cur[c] - F::ONE);
        o += 1;
    }
    out[o] = cur[DUMMY[0]] * cur[V];
    out[o + 1] = cur[DUMMY[1]] * cur[V + 1];
    let (last, two) = (per[LAST], cur[RACC] + cur[RACC]);
    out[o + 2] = (F::ONE - last) * (next[RACC] - two - next[RBIT]);
    out[o + 3] = last * (next[RACC] - next[RBIT]);
    out[o + 4] = per[HEAD] * cur[RBIT];
}

/// p2's periodic columns, then the range check's two.
pub fn periodic() -> Vec<Vec<Fp>> {
    let mut cols = p2::periodic();
    let one = |b: bool| if b { Fp::ONE } else { Fp::ZERO };
    cols.push((0..64).map(|r| one(r == 63)).collect());
    cols.push((0..64).map(|r| one(r < 3)).collect());
    cols
}

/// The range check's accumulator starts at zero.
pub fn boundaries() -> Vec<Boundary> {
    alloc::vec![Boundary {
        column: RACC,
        row: 0,
        value: Fp::ZERO
    }]
}
