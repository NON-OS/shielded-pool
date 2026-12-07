// NONOS Operating System (AGPL-3.0-or-later)

//! The DEEP polynomial FRI tests, with coefficients γ_c shared by both
//! points, γ''_j for the chunks and one more challenge δ:
//!
//!   D(x) = (Σ_c γ_c (t_c(x) - t_c(z)) + Σ_j γ''_j (H_j(x) - H_j(z))) / (x - z)
//!        + δ Σ_c γ_c (t_c(x) - t_c(gz)) / (x - gz),
//!
//! a line in δ through two γ-batches; its soundness, two lines' error
//! after the DEEP grind instead of one, is docs/03-soundness.md, section 3.4.
//!
//! of degree below n exactly when every claimed value at z and gz is right,
//! plus the committed mask G (`zk`), which is of degree below n itself and
//! makes every FRI opening an opening of a uniform polynomial.
//! The prover evaluates it on L coset by coset; the verifier at each query.

use super::domain::{Domains, SHIFT};
use crate::fp::Fp;
use crate::fp3::Fp3;
use super::rows::Lde;
use alloc::vec;
use alloc::vec::Vec;

/// What the DEEP sum reads besides the point: the claims and the coefficients.
pub struct Claims<'a> {
    pub z: Fp3,
    pub gz: Fp3,
    pub trace_z: &'a [Fp3],
    pub trace_gz: &'a [Fp3],
    pub comp_z: &'a [Fp3],
    pub gammas: &'a [Fp3],
}

/// How many coefficients DEEP draws: γ for each column, γ'' for each
/// chunk, then δ.
pub fn count(width: usize, chunks: usize) -> usize {
    width + chunks + 1
}

/// Inverses of nonzero F_p³ elements with one inversion.
pub fn batch_inv3(xs: &[Fp3]) -> Vec<Fp3> {
    let mut acc = Vec::with_capacity(xs.len());
    let mut p = Fp3::ONE;
    for &x in xs {
        acc.push(p);
        p = p * x;
    }
    let mut inv = p.inv();
    let mut out = vec![Fp3::ZERO; xs.len()];
    for i in (0..xs.len()).rev() {
        out[i] = acc[i] * inv;
        inv = inv * xs[i];
    }
    out
}

/// D at one point, from that point's trace row and its composition row (3
/// coordinates a chunk, then G's 3), given 1/(x - z) and 1/(x - gz).
pub fn at(c: &Claims, trace: &[Fp], comp: &[Fp], inv_z: Fp3, inv_gz: Fp3) -> Fp3 {
    let w = trace.len();
    let (g1, rest) = c.gammas.split_at(w);
    let (g3, delta) = rest.split_at(rest.len().saturating_sub(1));
    let delta = delta.first().copied().unwrap_or(Fp3::ZERO);
    let (mut a, mut b) = (Fp3::ZERO, Fp3::ZERO);
    for (i, &t) in trace.iter().enumerate() {
        let t = Fp3::from_base(t);
        a = a + g1[i] * (t - c.trace_z[i]);
        b = b + g1[i] * (t - c.trace_gz[i]);
    }
    let coords = comp.as_chunks::<3>().0;
    let (chunks, mask) = coords.split_at(coords.len().saturating_sub(1));
    for (j, [h0, h1, h2]) in chunks.iter().enumerate() {
        a = a + g3[j] * (Fp3::new(*h0, *h1, *h2) - c.comp_z[j]);
    }
    let g = mask
        .first()
        .map_or(Fp3::ZERO, |[x, y, w]| Fp3::new(*x, *y, *w));
    a * inv_z + delta * b * inv_gz + g
}

/// D over L in natural order, extending the columns one coset at a time.
/// `at` with its constants folded, for every point of L. Each trace column's
/// two quotients share `γ_i t_i`: with `S = Σ γ_i t_i`, the numerators are
/// `S - Σ γ_i t_i(z)` and `S - Σ γ_i t_i(gz)`, so a point costs one base-field
/// scaling a column; likewise `Σ γ_j (H_j - H_j(z)) = Σ γ_j H_j - Σ γ_j H_j(z)`.
/// The value is `at`'s exactly: the same field elements, regrouped.
struct Prepared<'a> {
    /// The trace gammas by coordinate, for `Fp::dot`.
    g1c: [Vec<Fp>; 3],
    g3: &'a [Fp3],
    delta: Fp3,
    a0: Fp3,
    b0: Fp3,
}

impl<'a> Prepared<'a> {
    fn new(c: &'a Claims, w: usize) -> Prepared<'a> {
        let (g1, rest) = c.gammas.split_at(w);
        let (g3, delta) = rest.split_at(rest.len().saturating_sub(1));
        let dot = |g: &[Fp3], v: &[Fp3]| g.iter().zip(v).fold(Fp3::ZERO, |s, (&x, &y)| s + x * y);
        Prepared {
            g1c: core::array::from_fn(|c| g1.iter().map(|g| g.c[c]).collect()),
            g3,
            delta: delta.first().copied().unwrap_or(Fp3::ZERO),
            a0: dot(g1, c.trace_z) + dot(g3, c.comp_z),
            b0: dot(g1, c.trace_gz),
        }
    }

    fn at(&self, trace: &[Fp], comp: &[Fp], inv_z: Fp3, inv_gz: Fp3) -> Fp3 {
        let s = Fp3::new(
            Fp::dot(&self.g1c[0], trace),
            Fp::dot(&self.g1c[1], trace),
            Fp::dot(&self.g1c[2], trace),
        );
        let coords = comp.as_chunks::<3>().0;
        let (chunks, mask) = coords.split_at(coords.len().saturating_sub(1));
        let mut h = Fp3::ZERO;
        for (g, [h0, h1, h2]) in self.g3.iter().zip(chunks) {
            h = h + *g * Fp3::new(*h0, *h1, *h2);
        }
        let g = mask
            .first()
            .map_or(Fp3::ZERO, |[x, y, w]| Fp3::new(*x, *y, *w));
        (s + h - self.a0) * inv_z + self.delta * (s - self.b0) * inv_gz + g
    }
}

pub fn over_l(c: &Claims, trace: &Lde, comp: &Lde, d: &Domains) -> Vec<Fp3> {
    let (n, bl) = (d.n(), 1usize << d.log_blowup);
    let w_l = Fp::root_of_unity(d.log_l());
    let prep = Prepared::new(c, trace.width);
    let g = d.g();
    // Each coset on its own, in parallel (`crate::par`).
    let cosets = crate::par::map(bl, |j| {
        let sigma = SHIFT * w_l.pow(j as u64);
        let mut xs = Vec::with_capacity(n);
        let mut x = sigma;
        for _ in 0..n {
            xs.push(x);
            x = x * g;
        }
        let iz = batch_inv3(
            &xs.iter()
                .map(|&x| Fp3::from_base(x) - c.z)
                .collect::<Vec<_>>(),
        );
        let igz = batch_inv3(
            &xs.iter()
                .map(|&x| Fp3::from_base(x) - c.gz)
                .collect::<Vec<_>>(),
        );
        (0..n)
            .map(|k| prep.at(trace.row(j, k), comp.row(j, k), iz[k], igz[k]))
            .collect::<Vec<_>>()
    });
    let mut out = vec![Fp3::ZERO; n * bl];
    for (j, vals) in cosets.into_iter().enumerate() {
        for (k, v) in vals.into_iter().enumerate() {
            out[j + bl * k] = v;
        }
    }
    out
}
