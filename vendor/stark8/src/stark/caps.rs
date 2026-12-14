// NONOS Operating System (AGPL-3.0-or-later)

//! The format 8 parameter set and the caps on an AIR it admits, as in
//! `spec/format8/params.txt`. The soundness statement covers every AIR within
//! the caps at once, so a verifier refuses an AIR beyond them rather than
//! check a proof the statement says nothing about.

use super::domain::Domains;
use super::Params;
use crate::air::Air;
use alloc::vec::Vec;

/// Rate 2^-3, 54 queries, every grind 20 bits, a final layer of degree below 8.
pub const FORMAT8: Params = Params {
    log_blowup: 3,
    queries: 54,
    query_grind: 20,
    commit_grind: 20,
    deep_grind: 20,
    final_log: 3,
    log_arity: 1,
    zk_margin: 2,
    pair_gammas: false,
};

/// The T1 transfer set: rate 2^-7, 23 queries, every grind 20 bits, a final
/// layer of degree below 64, 2q + 7 random trace rows (`zk`); 100.24 proven bits (`lean/Shield/T1.lean`).
pub const T1: Params = Params {
    log_blowup: 7,
    queries: 23,
    query_grind: 20,
    commit_grind: 20,
    deep_grind: 20,
    final_log: 6,
    log_arity: 1,
    zk_margin: 7,
    pair_gammas: false,
};

/// The T2 transfer set, under Keccak35 (35-byte digests and transcript):
/// rate 2^-9, 27 queries, every grind 24 bits, a final layer of degree below
/// 256, 2q + 7 random trace rows, a DEEP coefficient for every column at
/// each point; 141.4 summed bits (`lean/Shield/T2.lean`).
pub const T2: Params = Params {
    log_blowup: 9,
    queries: 27,
    query_grind: 24,
    commit_grind: 24,
    deep_grind: 24,
    final_log: 8,
    log_arity: 1,
    zk_margin: 7,
    pair_gammas: true,
};

impl Params {
    /// The bytes that name this set in the transcript: seven big-endian
    /// words, the random-row margin unless 2 (format 8), then the word 1 when
    /// DEEP pairs its coefficients (T2): another set diverges at once.
    pub fn identity(&self) -> Vec<u8> {
        let v = [
            self.log_blowup,
            self.queries as u32,
            self.query_grind,
            self.commit_grind,
            self.deep_grind,
            self.final_log,
            self.log_arity,
        ];
        let mut b: Vec<u8> = v.iter().flat_map(|x| x.to_be_bytes()).collect();
        if self.zk_margin != 2 || self.pair_gammas {
            b.extend_from_slice(&self.zk_margin.to_be_bytes());
        }
        if self.pair_gammas {
            b.extend_from_slice(&1u32.to_be_bytes());
        }
        b
    }
}

/// The largest trace: 2^19 rows.
pub const MAX_LOG_ROWS: u32 = 19;
/// The largest commitment and FRI domain: 2^22 points.
pub const MAX_LOG_DOMAIN: u32 = 22;
/// The highest constraint degree.
pub const MAX_DEGREE: usize = 16;
/// Transition constraints, row constraints and boundaries together: the
/// powers of α.
pub const MAX_CONSTRAINTS: usize = 1024;

/// Rows over every row set together: what the verifier's `Z_S(z)` costs, one
/// multiplication a row.
pub const MAX_ROW_SET_ROWS: usize = 4096;

/// Whether `air` under `p` is within the caps.
pub fn admits<A: Air>(air: &A, p: &Params) -> bool {
    air.log_rows() >= 1
        && air.log_rows() <= MAX_LOG_ROWS
        && air.log_rows() + p.log_blowup <= MAX_LOG_DOMAIN
        && (1..=MAX_DEGREE).contains(&air.max_degree())
        && air.constraints() + air.row_constraints().len() + air.boundaries().len()
            <= MAX_CONSTRAINTS
        && air.row_sets().iter().map(|s| s.len()).sum::<usize>() <= MAX_ROW_SET_ROWS
}

/// The domains of `air` under `p`, if format 8 admits it: within the caps,
/// periodic columns that fit, and no boundary on a random row.
pub(crate) fn domains_of<A: Air>(air: &A, p: &Params) -> Option<Domains> {
    let d = Domains::new(air.log_rows(), air.max_degree(), p.log_blowup, p.queries, p.zk_margin)?;
    let real = d.exempt().start;
    let ok = admits(air, p)
        && super::rowsets::admitted(air, &d)
        && super::periodic::fits(&air.periodic(), d.n())
        && air
            .boundaries()
            .iter()
            .all(|b| b.row <= real && b.column < air.width());
    ok.then_some(d)
}
