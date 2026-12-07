// NONOS Operating System (AGPL-3.0-or-later)

//! Columns held as coefficients, committed and opened row by row.
//!
//! A committed matrix is a set of base-field polynomials of degree below n.
//! `extend` evaluates them on L once, coset by coset in parallel, and keeps
//! the result (`Lde`): committing hashes its rows, the quotient reads the
//! cosets of L that make up E, DEEP reads every point, and an opening reads
//! its row. The transfer's two matrices take about 164 MB.

use super::domain::{Domains, SHIFT};
use super::salt::{salted, Salts};
use crate::fp::Fp;
use crate::merkle::Tree;
use alloc::vec;
use alloc::vec::Vec;

/// Every column on every coset of L. Coset j is `s ω_L^j <ω_n>`, the points
/// `j + 2^b k` of L; `cosets[j][k w .. (k + 1) w]` is its row k.
pub struct Lde {
    pub width: usize,
    pub cosets: Vec<Vec<Fp>>,
}

impl Lde {
    /// Row k of coset j.
    pub fn row(&self, j: usize, k: usize) -> &[Fp] {
        &self.cosets[j][k * self.width..(k + 1) * self.width]
    }

    /// L's point i, which is row `i >> b` of coset `i mod 2^b`.
    pub fn point(&self, i: usize) -> &[Fp] {
        let b = self.cosets.len();
        self.row(i % b, i / b)
    }
}

/// The columns on L.
pub fn extend(cols: &[Vec<Fp>], d: &Domains) -> Lde {
    let (n, b, w) = (d.n(), 1usize << d.log_blowup, cols.len());
    let w_l = Fp::root_of_unity(d.log_l());
    let tw = crate::ntt::twiddles(n, false);
    let cosets = crate::par::map(b, |j| crate::ntt::coset_rows(cols, SHIFT * w_l.pow(j as u64), n, &tw));
    Lde { width: w, cosets }
}

/// Evaluate every column at x.
pub fn row_at(cols: &[Vec<Fp>], x: Fp) -> Vec<Fp> {
    cols.iter()
        .map(|c| c.iter().rev().fold(Fp::ZERO, |acc, &a| acc * x + a))
        .collect()
}

/// The tree over L whose leaf i hashes every column's value at L's i-th point.
/// Coset j of L is `s ω_L^j <ω_n>`, the points `j + 2^b k`.
pub fn commit<H: crate::hash::Hash>(
    lde: &Lde,
    d: &Domains,
    log_arity: u32,
    salts: &Salts,
    tree: u8,
) -> Tree {
    let (n, b) = (d.n(), 1usize << d.log_blowup);
    // Each coset's leaves on its own, in parallel (`crate::par`).
    let cosets = crate::par::map(b, |j| {
        let idx: Vec<usize> = (0..n).map(|k| j + b * k).collect();
        let rows: Vec<Vec<Fp>> = salts
            .salts(tree, &idx)
            .iter()
            .enumerate()
            .map(|(k, s)| salted(s, lde.row(j, k)))
            .collect();
        H::leaves(&rows.iter().map(|r| r.as_slice()).collect::<Vec<_>>())
    });
    let mut leaves = vec![[0u8; 32]; n * b];
    for (j, c) in cosets.into_iter().enumerate() {
        for (k, leaf) in c.into_iter().enumerate() {
            leaves[j + b * k] = leaf;
        }
    }
    Tree::new_with(leaves, log_arity, H::nodes)
}

/// One opened row: the values and the path, at a query's position in L.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowOpening {
    /// The leaf's salt, opened with it.
    pub salt: [Fp; 2],
    pub values: Vec<Fp>,
    pub path: Vec<crate::merkle::Digest>,
}

pub fn open(lde: &Lde, tree: &Tree, i: usize, salts: &Salts, id: u8) -> RowOpening {
    RowOpening {
        salt: salts.salt(id, i),
        values: lde.point(i).to_vec(),
        path: tree.path(i),
    }
}
